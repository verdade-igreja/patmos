//! Connect failures the panel can show without parsing obws text.

use obws::error::Error;

/// OBS rejected the password (websocket close 4009).
pub const FAIL_WRONG_PASSWORD: &str = "wrong_password";
/// Nothing accepted the socket: refused, unknown host, empty host, bad address.
pub const FAIL_NOT_FOUND: &str = "not_found";
/// The connect budget ran out before a handshake.
pub const FAIL_TIMEOUT: &str = "timeout";

/// What the operator window reads. `Failed` carries [`FAIL_WRONG_PASSWORD`],
/// [`FAIL_NOT_FOUND`], [`FAIL_TIMEOUT`], or the error's own text when it is none of those.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsStatus {
    Off,
    Connecting,
    Connected { obs_version: String },
    Failed(String),
}

/// The [`ObsStatus::Failed`] string for an `obws` connect error.
pub fn failure_reason(err: &Error) -> String {
    if wrong_password(err) {
        return FAIL_WRONG_PASSWORD.to_owned();
    }
    if timed_out(err) {
        return FAIL_TIMEOUT.to_owned();
    }
    if not_found(err) {
        return FAIL_NOT_FOUND.to_owned();
    }
    err.to_string()
}

fn wrong_password(err: &Error) -> bool {
    let Error::Handshake(obws::client::HandshakeError::ConnectionClosed(Some(details))) = err
    else {
        return false;
    };
    u16::from(details.code) == u16::from(obws::responses::WebSocketCloseCode::AuthenticationFailed)
        || details
            .reason
            .to_ascii_lowercase()
            .contains("authentication")
}

fn timed_out(err: &Error) -> bool {
    matches!(err, Error::Timeout) || chain_has(err, &["timed out", "timeout happened"])
}

fn not_found(err: &Error) -> bool {
    // A refused or unresolvable host is `Connect`. The timeout budget is its own variant,
    // checked first, so a black-holed address is not reported as missing.
    matches!(err, Error::Connect(_) | Error::InvalidUri(_))
}

fn chain_has(err: &dyn std::error::Error, needles: &[&str]) -> bool {
    let mut current = Some(err);
    while let Some(err) = current {
        let text = err.to_string().to_ascii_lowercase();
        if needles.iter().any(|needle| text.contains(needle)) {
            return true;
        }
        current = err.source();
    }
    false
}

/// One line for the log. The password is not part of an obws error.
pub(crate) fn error_chain(err: &dyn std::error::Error) -> String {
    let mut parts = vec![err.to_string()];
    let mut source = err.source();
    while let Some(inner) = source {
        parts.push(inner.to_string());
        source = inner.source();
    }
    parts.join(": ")
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::thread;
    use std::time::Duration;

    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("test runtime")
    }

    fn connect_err(host: &str, port: u16, password: Option<&str>) -> Error {
        runtime().block_on(async {
            let connected = obws::Client::connect_with_config(obws::client::ConnectConfig {
                host,
                port,
                password,
                event_subscriptions: Some(obws::requests::EventSubscription::NONE),
                broadcast_capacity: obws::client::DEFAULT_BROADCAST_CAPACITY,
                // Windows retries a refused local connect for about 2 s before failing it,
                // so a 2 s budget turned `a_refused_socket_is_not_found` into a timeout there.
                connect_timeout: Duration::from_secs(10),
                dangerous: None,
            })
            .await;
            let Err(err) = connected else {
                panic!("this address is not OBS");
            };
            err
        })
    }

    #[test]
    fn a_timeout_is_its_own_failure() {
        assert_eq!(failure_reason(&Error::Timeout), FAIL_TIMEOUT);
    }

    /// A refused port is a port nobody listens on, so it is free for anyone to bind. Two tests that
    /// pick ports must not run at once, or the fake server can take the port the other test
    /// expects to be closed.
    static PORTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn a_refused_socket_is_not_found() {
        let _ports = PORTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);
        let err = connect_err("127.0.0.1", port, None);
        assert_eq!(
            failure_reason(&err),
            FAIL_NOT_FOUND,
            "{}",
            error_chain(&err)
        );
    }

    #[test]
    fn a_rejected_password_is_wrong_password() {
        let _ports = PORTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        thread::spawn(move || auth_failure_server(tx));
        let port = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("server port");
        let err = connect_err("127.0.0.1", port, Some("nope"));
        assert_eq!(
            failure_reason(&err),
            FAIL_WRONG_PASSWORD,
            "{}",
            error_chain(&err)
        );
    }

    #[test]
    fn an_unknown_error_keeps_its_text() {
        let err = Error::Disconnected;
        assert_eq!(failure_reason(&err), err.to_string());
    }

    /// Speaks just enough websocket to make obws finish the HTTP upgrade, read Hello, and
    /// see close code 4009. That is the wrong-password path, without OBS.
    fn auth_failure_server(port_tx: std::sync::mpsc::Sender<u16>) {
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(_) => return,
        };
        let Ok(port) = listener.local_addr().map(|addr| addr.port()) else {
            return;
        };
        if port_tx.send(port).is_err() {
            return;
        }
        listener.set_nonblocking(true).expect("nonblocking listen");
        let started = std::time::Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    if started.elapsed() > Duration::from_secs(10) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => return,
            }
        };
        // On Windows an accepted socket inherits the listener's non-blocking mode, so a read
        // made before the client's bytes arrive fails with WouldBlock and the server hangs up
        // with data unread (os error 10053 on the client). Make the stream block again.
        stream.set_nonblocking(false).expect("blocking stream");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("read timeout");
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .expect("write timeout");
        let Some(request) = read_headers(&mut stream) else {
            return;
        };
        let Some(key) = header(&request, "sec-websocket-key") else {
            return;
        };
        let accept = accept_key(key);
        let switching = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        if stream.write_all(switching.as_bytes()).is_err() {
            return;
        }
        let hello = r#"{"op":0,"d":{"obsWebSocketVersion":"5.5.6","rpcVersion":1,"authentication":{"challenge":"challenge","salt":"salt"}}}"#;
        if write_frame(&mut stream, 0x1, hello.as_bytes()).is_err() {
            return;
        }
        // Like OBS, answer only after the Identify arrived. Closing a socket that still holds
        // unread bytes makes the OS send a reset, and Windows then drops the close frame the
        // client has not read yet (os error 10053).
        if read_client_frame(&mut stream).is_none() {
            return;
        }
        // 4009 AuthenticationFailed.
        let mut payload = vec![0x0F, 0xA9];
        payload.extend_from_slice(b"Authentication failed.");
        if write_frame(&mut stream, 0x8, &payload).is_err() {
            return;
        }
        // Close the way TCP means it: finish sending, then wait for the client to hang up,
        // so the close frame is never cut off by a reset.
        let _ = stream.shutdown(std::net::Shutdown::Write);
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
    }

    /// Reads one masked client frame and returns its payload.
    fn read_client_frame(stream: &mut TcpStream) -> Option<Vec<u8>> {
        let mut head = [0_u8; 2];
        stream.read_exact(&mut head).ok()?;
        let mut len = usize::from(head[1] & 0x7F);
        if len == 126 {
            let mut ext = [0_u8; 2];
            stream.read_exact(&mut ext).ok()?;
            len = usize::from(u16::from_be_bytes(ext));
        }
        let mut mask = [0_u8; 4];
        stream.read_exact(&mut mask).ok()?;
        let mut payload = vec![0_u8; len];
        stream.read_exact(&mut payload).ok()?;
        for (index, byte) in payload.iter_mut().enumerate() {
            *byte ^= mask[index % 4];
        }
        Some(payload)
    }

    fn read_headers(stream: &mut TcpStream) -> Option<String> {
        let mut received = Vec::new();
        let mut buf = [0_u8; 1024];
        loop {
            match stream.read(&mut buf) {
                Ok(0) => return None,
                Ok(n) => {
                    received.extend_from_slice(&buf[..n]);
                    if received.windows(4).any(|window| window == b"\r\n\r\n") {
                        return String::from_utf8(received).ok();
                    }
                }
                Err(_) => return None,
            }
        }
    }

    fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
        request.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }

    fn accept_key(key: &str) -> String {
        use sha1::{Digest, Sha1};
        const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
        b64(&Sha1::digest(format!("{key}{GUID}").as_bytes()))
    }

    fn b64(bytes: &[u8]) -> String {
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        let mut index = 0;
        while index + 3 <= bytes.len() {
            let chunk = ((bytes[index] as u32) << 16)
                | ((bytes[index + 1] as u32) << 8)
                | bytes[index + 2] as u32;
            out.push(TABLE[((chunk >> 18) & 63) as usize] as char);
            out.push(TABLE[((chunk >> 12) & 63) as usize] as char);
            out.push(TABLE[((chunk >> 6) & 63) as usize] as char);
            out.push(TABLE[(chunk & 63) as usize] as char);
            index += 3;
        }
        if index + 1 == bytes.len() {
            let chunk = (bytes[index] as u32) << 16;
            out.push(TABLE[((chunk >> 18) & 63) as usize] as char);
            out.push(TABLE[((chunk >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        } else if index + 2 == bytes.len() {
            let chunk = ((bytes[index] as u32) << 16) | ((bytes[index + 1] as u32) << 8);
            out.push(TABLE[((chunk >> 18) & 63) as usize] as char);
            out.push(TABLE[((chunk >> 12) & 63) as usize] as char);
            out.push(TABLE[((chunk >> 6) & 63) as usize] as char);
            out.push('=');
        }
        out
    }

    fn write_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) -> std::io::Result<()> {
        let mut frame = Vec::with_capacity(payload.len() + 4);
        frame.push(0x80 | opcode);
        if payload.len() < 126 {
            frame.push(u8::try_from(payload.len()).unwrap_or(125));
        } else {
            frame.push(126);
            let len = u16::try_from(payload.len()).unwrap_or(u16::MAX);
            frame.extend_from_slice(&len.to_be_bytes());
        }
        frame.extend_from_slice(payload);
        stream.write_all(&frame)?;
        stream.flush()
    }
}
