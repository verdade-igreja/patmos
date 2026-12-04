//! Which ports the listener tries. Tests pass loopback; production scans up to [`PORT_CEILING`].

use std::io;
use std::net::{IpAddr, SocketAddr, TcpListener};

use tiny_http::ListenAddr;

use crate::server::{PORT_CEILING, StartError};

pub(crate) fn candidate_ports(port: u16, ceiling: Option<u16>) -> impl Iterator<Item = u16> {
    let last = match ceiling {
        Some(ceiling) if port != 0 && port <= ceiling => ceiling,
        _ => port,
    };
    port..=last
}

pub(crate) fn bind(
    ip: IpAddr,
    port: u16,
    ceiling: Option<u16>,
) -> Result<(tiny_http::Server, SocketAddr), StartError> {
    let ports: Vec<u16> = candidate_ports(port, ceiling).collect();
    let start = ports[0];
    let end = *ports.last().unwrap_or(&start);
    let mut last_error = None;
    for candidate in ports {
        let addr = SocketAddr::new(ip, candidate);
        match TcpListener::bind(addr) {
            Ok(listener) => match serve(listener) {
                Ok(bound) => return Ok(bound),
                Err(err) => last_error = Some(err),
            },
            Err(err) => last_error = Some(StartError::from_io(err)),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        StartError::from_io(io::Error::other(format!(
            "no port from {start} through {end} on {ip} (ceiling {PORT_CEILING})"
        )))
    }))
}

fn serve(listener: TcpListener) -> Result<(tiny_http::Server, SocketAddr), StartError> {
    // Read before `from_listener` takes the socket. Only the unix mismatch path uses it,
    // and that arm is compiled out on Windows, so the binding is unix-only too.
    #[cfg(unix)]
    let local = listener.local_addr().map_err(StartError::from_io)?;
    let server = tiny_http::Server::from_listener(listener, None).map_err(StartError::Bind)?;
    match server.server_addr() {
        ListenAddr::IP(addr) => Ok((server, addr)),
        #[cfg(unix)]
        ListenAddr::Unix(_) => Err(StartError::from_io(io::Error::other(format!(
            "listener reported {local}, then a unix socket"
        )))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_scan_stops_at_the_ceiling_and_zero_is_exact() {
        assert_eq!(
            candidate_ports(7171, Some(7180)).collect::<Vec<_>>(),
            (7171..=7180).collect::<Vec<_>>()
        );
        assert_eq!(candidate_ports(0, Some(7180)).collect::<Vec<_>>(), vec![0]);
        assert_eq!(candidate_ports(7171, None).collect::<Vec<_>>(), vec![7171]);
        assert_eq!(
            candidate_ports(7181, Some(7180)).collect::<Vec<_>>(),
            vec![7181]
        );
    }
}
