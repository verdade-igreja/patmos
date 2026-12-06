//! Accept loop, event fan-out, and stop.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use patmos_core::PatmosEvent;

use crate::Clock;
use crate::bind;
use crate::command::RemoteCommand;
use crate::host::RemoteHost;
use crate::rate_limit::{RateLimiter, SystemClock};
use crate::sse::Hub;
use crate::sync::lock;

/// First port production tries on `0.0.0.0`.
pub const DEFAULT_PORT: u16 = 7171;

/// Last port production tries when earlier ones are busy.
pub const PORT_CEILING: u16 = 7180;

/// How to listen. Production uses [`Self::production`]. Tests use [`Self::loopback_ephemeral`].
pub struct ServerOptions {
    listen: SocketAddr,
    port_ceiling: Option<u16>,
    reauth_every: Duration,
    ping_every: Duration,
    clock: Arc<dyn Clock>,
    language: Option<&'static str>,
}

impl ServerOptions {
    /// `0.0.0.0:port`, then the next free port up to [`PORT_CEILING`].
    pub fn production(port: u16) -> Self {
        Self {
            listen: SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)),
            port_ceiling: Some(PORT_CEILING),
            reauth_every: Duration::from_secs(2),
            ping_every: Duration::from_secs(15),
            clock: Arc::new(SystemClock::new()),
            language: None,
        }
    }

    /// `127.0.0.1:0`. One ephemeral port, no scan.
    pub fn loopback_ephemeral() -> Self {
        Self::loopback(0)
    }

    /// `127.0.0.1:port` exactly, unless [`Self::with_port_ceiling`] is set.
    pub fn loopback(port: u16) -> Self {
        Self {
            listen: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            port_ceiling: None,
            reauth_every: Duration::from_secs(2),
            ping_every: Duration::from_secs(15),
            clock: Arc::new(SystemClock::new()),
            language: None,
        }
    }

    pub fn with_port_ceiling(mut self, ceiling: u16) -> Self {
        self.port_ceiling = Some(ceiling);
        self
    }

    pub fn with_reauth_every(mut self, every: Duration) -> Self {
        self.reauth_every = every;
        self
    }

    pub fn with_ping_every(mut self, every: Duration) -> Self {
        self.ping_every = every;
        self
    }

    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// The language the phone page opens in (`en` or `pt-BR`), whatever the browser asks for.
    /// Without it the page follows the browser's `Accept-Language`. A choice the phone's user
    /// already saved on the page still wins.
    pub fn with_language(mut self, language: &str) -> Self {
        self.language = Some(if language == "en" { "en" } else { "pt-BR" });
        self
    }

    pub fn language(&self) -> Option<&'static str> {
        self.language
    }

    pub fn listen_addr(&self) -> SocketAddr {
        self.listen
    }

    pub fn port_ceiling(&self) -> Option<u16> {
        self.port_ceiling
    }

    pub fn reauth_every(&self) -> Duration {
        self.reauth_every
    }
}

/// The listener could not be opened.
#[derive(Debug)]
pub enum StartError {
    Bind(Box<dyn std::error::Error + Send + Sync>),
}

impl StartError {
    pub(crate) fn from_io(err: std::io::Error) -> Self {
        StartError::Bind(Box::new(err))
    }
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::Bind(err) => write!(f, "could not bind the remote server: {err}"),
        }
    }
}

impl std::error::Error for StartError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StartError::Bind(err) => Some(err.as_ref()),
        }
    }
}

pub(crate) struct Shared {
    pub(crate) host: Arc<dyn RemoteHost>,
    pub(crate) commands: Mutex<Option<Sender<RemoteCommand>>>,
    pub(crate) limiter: Mutex<RateLimiter>,
    pub(crate) hub: Arc<Hub>,
    pub(crate) shutdown: Arc<AtomicBool>,
    pub(crate) reauth_every: Duration,
    pub(crate) ping_every: Duration,
    pub(crate) language: Option<&'static str>,
}

/// Running remote server. [`Self::stop`] joins its threads and drops the socket.
pub struct RemoteServer {
    http: Option<Arc<tiny_http::Server>>,
    addr: SocketAddr,
    shared: Option<Arc<Shared>>,
    hub: Arc<Hub>,
    shutdown_flag: Arc<AtomicBool>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    accept: Option<JoinHandle<()>>,
    events: Option<JoinHandle<()>>,
    stopped: AtomicBool,
}

impl RemoteServer {
    /// Listen, then serve until [`Self::stop`].
    ///
    /// `events` is read on one thread and fanned out to SSE clients. Each accepted
    /// request runs on its own thread. A queued command is followed by [`RemoteHost::wake`].
    pub fn start(
        host: Arc<dyn RemoteHost>,
        events: Receiver<PatmosEvent>,
        commands: Sender<RemoteCommand>,
        options: ServerOptions,
    ) -> Result<Self, StartError> {
        #[cfg(test)]
        if options.listen.ip().is_unspecified() {
            return Err(StartError::from_io(std::io::Error::other(
                "tests must not bind 0.0.0.0",
            )));
        }
        let (http, addr) = bind::bind(
            options.listen.ip(),
            options.listen.port(),
            options.port_ceiling,
        )?;
        let http = Arc::new(http);
        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let hub = Arc::new(Hub::new());
        let workers = Arc::new(Mutex::new(Vec::new()));
        let shared = Arc::new(Shared {
            host,
            commands: Mutex::new(Some(commands)),
            limiter: Mutex::new(RateLimiter::new(options.clock)),
            hub: Arc::clone(&hub),
            shutdown: Arc::clone(&shutdown_flag),
            reauth_every: options.reauth_every,
            ping_every: options.ping_every,
            language: options.language,
        });
        let accept = {
            let http = Arc::clone(&http);
            let shared = Arc::clone(&shared);
            let workers = Arc::clone(&workers);
            let shutdown_flag = Arc::clone(&shutdown_flag);
            thread::Builder::new()
                .name("patmos-remote-accept".to_owned())
                .spawn(move || accept_loop(http, shared, workers, shutdown_flag))
                .expect("spawn accept thread")
        };
        let event_thread = {
            let hub = Arc::clone(&hub);
            let shutdown_flag = Arc::clone(&shutdown_flag);
            thread::Builder::new()
                .name("patmos-remote-events".to_owned())
                .spawn(move || event_loop(events, hub, shutdown_flag))
                .expect("spawn event thread")
        };
        Ok(Self {
            http: Some(http),
            addr,
            shared: Some(shared),
            hub,
            shutdown_flag,
            workers,
            accept: Some(accept),
            events: Some(event_thread),
            stopped: AtomicBool::new(false),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Join the accept thread, the event thread, and every request thread, then close the socket.
    pub fn stop(mut self) {
        self.shutdown();
    }

    pub(crate) fn shutdown(&mut self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        self.shutdown_flag.store(true, Ordering::SeqCst);
        self.hub.shutdown();
        if let Some(http) = self.http.as_ref() {
            http.unblock();
        }
        if let Some(thread) = self.accept.take() {
            let _ = thread.join();
        }
        if let Some(thread) = self.events.take() {
            let _ = thread.join();
        }
        let workers: Vec<_> = lock(&self.workers).drain(..).collect();
        for thread in workers {
            let _ = thread.join();
        }
        self.shared.take();
        // tiny_http's accept thread owns the socket and exits after this drop.
        self.http.take();
        wait_until_closed(self.addr);
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn accept_loop(
    http: Arc<tiny_http::Server>,
    shared: Arc<Shared>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    shutdown: Arc<AtomicBool>,
) {
    while !shutdown.load(Ordering::SeqCst) {
        match http.recv_timeout(Duration::from_millis(200)) {
            Ok(Some(request)) => {
                if shutdown.load(Ordering::SeqCst) {
                    let _ = request.respond(tiny_http::Response::empty(tiny_http::StatusCode(503)));
                    break;
                }
                reap(&workers);
                let shared = Arc::clone(&shared);
                let handle = thread::Builder::new()
                    .name("patmos-remote-request".to_owned())
                    .spawn(move || crate::router::handle(shared, request))
                    .expect("spawn request thread");
                lock(&workers).push(handle);
            }
            Ok(None) => {}
            Err(_) => break,
        }
    }
}

fn event_loop(events: Receiver<PatmosEvent>, hub: Arc<Hub>, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::SeqCst) {
        match events.recv_timeout(Duration::from_millis(200)) {
            Ok(PatmosEvent::State(state)) => hub.publish(state),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn wait_until_closed(addr: SocketAddr) {
    let target = if addr.ip().is_unspecified() {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), addr.port())
    } else {
        addr
    };
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if TcpStream::connect_timeout(&target, Duration::from_millis(50)).is_err() {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn reap(workers: &Mutex<Vec<JoinHandle<()>>>) {
    let mut guard = lock(workers);
    let mut live = Vec::new();
    for handle in guard.drain(..) {
        if handle.is_finished() {
            let _ = handle.join();
        } else {
            live.push(handle);
        }
    }
    *guard = live;
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;
