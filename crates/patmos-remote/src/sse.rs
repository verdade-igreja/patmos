//! Server-sent events.
//!
//! tiny_http buffers a chunked body until 8KB or the end of the response, so each
//! event is written with `Request::into_writer` and flushed.

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use patmos_core::RemoteState;
use tiny_http::{HTTPVersion, Request};

use crate::host::RemoteHost;
use crate::sync::lock;

pub(crate) enum SseMsg {
    State(Box<RemoteState>),
    Shutdown,
}

pub(crate) struct Hub {
    subs: Mutex<Vec<mpsc::Sender<SseMsg>>>,
}

impl Hub {
    pub(crate) fn new() -> Self {
        Self {
            subs: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn subscribe(&self) -> Receiver<SseMsg> {
        let (tx, rx) = mpsc::channel();
        lock(&self.subs).push(tx);
        rx
    }

    pub(crate) fn publish(&self, state: RemoteState) {
        lock(&self.subs).retain(|tx| tx.send(SseMsg::State(Box::new(state.clone()))).is_ok());
    }

    pub(crate) fn shutdown(&self) {
        for tx in lock(&self.subs).drain(..) {
            let _ = tx.send(SseMsg::Shutdown);
        }
    }
}

pub(crate) fn frame_state(state: &RemoteState) -> String {
    let json = serde_json::to_string(state).expect("remote state serializes");
    format!("event: state\ndata: {json}\n\n")
}

pub(crate) fn frame_ping() -> String {
    ": ping\n\n".to_owned()
}

pub(crate) struct SseSession {
    initial: Option<String>,
    rx: Receiver<SseMsg>,
    host: Arc<dyn RemoteHost>,
    token_hash: String,
    reauth_every: Duration,
    ping_every: Duration,
    last_auth: Instant,
    last_ping: Instant,
    shutdown: Arc<AtomicBool>,
}

impl SseSession {
    pub(crate) fn new(
        rx: Receiver<SseMsg>,
        initial: String,
        host: Arc<dyn RemoteHost>,
        token_hash: String,
        reauth_every: Duration,
        ping_every: Duration,
        shutdown: Arc<AtomicBool>,
    ) -> Self {
        let now = Instant::now();
        Self {
            initial: Some(initial),
            rx,
            host,
            token_hash,
            reauth_every,
            ping_every,
            last_auth: now,
            last_ping: now,
            shutdown,
        }
    }

    fn next_frame(&mut self) -> Option<String> {
        if let Some(frame) = self.initial.take() {
            return Some(frame);
        }
        loop {
            if self.shutdown.load(Ordering::SeqCst) {
                return None;
            }
            if self.last_auth.elapsed() >= self.reauth_every {
                self.last_auth = Instant::now();
                self.host.authenticate(&self.token_hash)?;
            }
            if self.last_ping.elapsed() >= self.ping_every {
                self.last_ping = Instant::now();
                return Some(frame_ping());
            }
            let wait = self
                .reauth_every
                .saturating_sub(self.last_auth.elapsed())
                .min(self.ping_every.saturating_sub(self.last_ping.elapsed()))
                .min(Duration::from_millis(200))
                .max(Duration::from_millis(1));
            match self.rx.recv_timeout(wait) {
                Ok(SseMsg::State(state)) => return Some(frame_state(&state)),
                Ok(SseMsg::Shutdown) => return None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

/// Write the event stream and flush every frame.
pub(crate) fn serve(request: Request, mut session: SseSession) {
    let version = request.http_version().clone();
    let mut writer = request.into_writer();
    let _ = write_stream(&mut writer, version, &mut session);
}

fn write_stream(
    writer: &mut dyn Write,
    version: HTTPVersion,
    session: &mut SseSession,
) -> io::Result<()> {
    let chunked = version >= HTTPVersion(1, 1);
    write!(writer, "HTTP/{version} 200 OK\r\n")?;
    writer.write_all(b"Content-Type: text/event-stream; charset=utf-8\r\n")?;
    writer.write_all(b"Cache-Control: no-cache\r\n")?;
    if chunked {
        writer.write_all(b"Transfer-Encoding: chunked\r\n")?;
    }
    writer.write_all(b"\r\n")?;
    writer.flush()?;
    while let Some(frame) = session.next_frame() {
        if chunked {
            write!(writer, "{:x}\r\n", frame.len())?;
        }
        writer.write_all(frame.as_bytes())?;
        if chunked {
            writer.write_all(b"\r\n")?;
        }
        writer.flush()?;
    }
    if chunked {
        writer.write_all(b"0\r\n\r\n")?;
        writer.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(revision: u64) -> RemoteState {
        RemoteState {
            event_name: "Culto".to_owned(),
            run_order: Vec::new(),
            live: None,
            preview_mode: false,
            revision,
            blocked: patmos_core::RemoteBlock::None,
        }
    }

    #[test]
    fn sse_framing() {
        let frame = frame_state(&state(7));
        assert!(frame.starts_with("event: state\n"), "{frame}");
        assert!(frame.ends_with("\n\n"), "{frame}");
        let data = frame
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .expect("data line");
        let value: serde_json::Value = serde_json::from_str(data).expect("data json");
        assert_eq!(value["revision"], 7);
        assert_eq!(value["event_name"], "Culto");
        assert!(value["live"].is_null());

        let ping = frame_ping();
        assert_eq!(ping, ": ping\n\n");
        assert!(!ping.contains("event:"));
    }
}
