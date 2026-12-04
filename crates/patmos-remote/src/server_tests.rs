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
