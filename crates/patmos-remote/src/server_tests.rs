use super::*;
use crate::{PairError, RemoteHost, RemoteSong};
use patmos_core::RemoteState;
use std::net::{IpAddr, TcpListener};

struct IdleHost;

impl RemoteHost for IdleHost {
    fn authenticate(&self, _: &str) -> Option<crate::Authenticated> {
        None
    }
    fn pair(&self, _: &str, _: &str) -> Result<String, PairError> {
        Err(PairError::InvalidCode)
    }
    fn songs(&self, _: &str) -> Vec<RemoteSong> {
        Vec::new()
    }
    fn state(&self) -> RemoteState {
        RemoteState {
            event_name: String::new(),
            run_order: Vec::new(),
            live: None,
            preview_mode: false,
            revision: 0,
            blocked: patmos_core::RemoteBlock::None,
        }
    }
    fn wake(&self) {}
}

fn started(options: ServerOptions) -> RemoteServer {
    let (events_tx, events_rx) = mpsc::channel();
    let (commands_tx, _commands_rx) = mpsc::channel();
    let server =
        RemoteServer::start(Arc::new(IdleHost), events_rx, commands_tx, options).expect("bind");
    drop(events_tx);
    server
}

#[test]
fn production_options_listen_on_all_interfaces_through_7180() {
    let options = ServerOptions::production(DEFAULT_PORT);
    assert_eq!(
        options.listen_addr(),
        SocketAddr::from((Ipv4Addr::UNSPECIFIED, 7171))
    );
    assert!(options.listen_addr().ip().is_unspecified());
    assert_eq!(options.port_ceiling(), Some(PORT_CEILING));
    assert_eq!(options.reauth_every(), Duration::from_secs(2));
}

#[test]
fn ephemeral_loopback_bind_is_not_unspecified() {
    let server = started(ServerOptions::loopback_ephemeral());
    let addr = server.local_addr();
    assert_eq!(addr.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_ne!(addr.port(), 0);
    server.stop();
}

#[test]
fn skips_a_busy_loopback_port_when_the_platform_refuses_it() {
    let held = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).unwrap();
    let busy = held.local_addr().unwrap().port();
    let refuses = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, busy))).is_err();
    let ceiling = busy.saturating_add(4);
    let server = started(ServerOptions::loopback(busy).with_port_ceiling(ceiling));
    let bound = server.local_addr();
    assert_eq!(bound.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    if refuses {
        assert_ne!(bound.port(), busy);
        assert!(bound.port() <= ceiling);
    }
    server.stop();
}

/// Phones connecting and dropping, and the server started and stopped, many times over.
#[test]
#[ignore = "a measurement: scripts/soak.sh"]
fn many_phones() {
    use std::io::{Read, Write};
    let held = || {
        let status = std::fs::read_to_string("/proc/self/status").expect("Linux");
        let field = |name: &str| {
            status
                .lines()
                .find_map(|line| line.strip_prefix(name))
                .and_then(|rest| rest.split_whitespace().next())
                .map(str::to_owned)
                .expect("a field")
        };
        let files = std::fs::read_dir("/proc/self/fd").expect("fd").count();
        format!(
            "{} kB, {} threads, {files} open files",
            field("VmRSS:"),
            field("Threads:")
        )
    };
    println!("before: {}", held());
    for round in 1..=100 {
        let server = started(ServerOptions::loopback_ephemeral());
        for phone in 0..20 {
            let mut stream = std::net::TcpStream::connect(server.local_addr()).expect("connect");
            // Half of them go without a word.
            if phone % 2 == 0 {
                stream
                    .write_all(b"GET / HTTP/1.1\r\nHost: patmos\r\nConnection: close\r\n\r\n")
                    .expect("ask");
                let mut answer = Vec::new();
                stream.read_to_end(&mut answer).expect("answer");
            }
        }
        server.stop();
        if round % 20 == 0 {
            println!("after {} phones: {}", round * 20, held());
        }
    }
    // The web server's spare threads end after a few quiet seconds.
    std::thread::sleep(Duration::from_secs(20));
    println!("20 s later: {}", held());
}
