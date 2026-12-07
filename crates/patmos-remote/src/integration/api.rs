//! API v1, read scope, and ranged media files.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use super::support::{Running, http, http_extra, json_body, pair_body};
use crate::ServerOptions;

#[test]
fn version_is_public_and_v1_aliases_the_current_routes() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let version = http(addr, "GET", "/api/version", None, None);
    assert_eq!(version.status, 200);
    let body = json_body(&version);
    assert_eq!(body["api"], 1);
    assert_eq!(body["patmos"], env!("CARGO_PKG_VERSION"));

    let code = running.host.issue();
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    let body = json_body(&paired);
    let token = body["token"].as_str().unwrap();
    let alias = http(addr, "GET", "/api/state", Some(token), None);
    let versioned = http(addr, "GET", &format!("/api/v1/state?t={token}"), None, None);
    assert_eq!(alias.status, 200);
    assert_eq!(versioned.status, 200);
    assert_eq!(
        json_body(&alias)["revision"],
        json_body(&versioned)["revision"]
    );
}

#[test]
fn a_read_token_may_read_and_is_refused_on_commands_and_pairing() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let read = running.host.issue_read();
    let code = running.host.issue();

    let command = http(
        addr,
        "POST",
        "/api/command",
        Some(&read),
        Some(r#"{"command":"next"}"#),
    );
    assert_eq!(command.status, 403);
    assert_eq!(json_body(&command)["error"], "forbidden");
    assert_eq!(
        running
            .host
            .applied
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );

    let state = http(addr, "GET", &format!("/api/v1/state?t={read}"), None, None);
    assert_eq!(state.status, 200);
    let events = read_until_headers(addr, &format!("/api/v1/events?t={read}"));
    assert_eq!(events.0, 200);
    assert!(
        events.1.to_ascii_lowercase().contains("text/event-stream"),
        "{}",
        events.1
    );

    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("clip.mp4");
    std::fs::write(&path, b"0123456789").unwrap();
    running.host.add_media(4, path, "video/mp4");
    let media = http(
        addr,
        "GET",
        &format!("/api/v1/media/4/file?t={read}"),
        None,
        None,
    );
    assert_eq!(media.status, 200);
    assert_eq!(media.body, "0123456789");

    let refused = http(
        addr,
        "POST",
        "/api/pair",
        Some(&read),
        Some(&pair_body(&code, "OBS")),
    );
    assert_eq!(refused.status, 403);
    assert_eq!(json_body(&refused)["error"], "forbidden");
    let still = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    assert_eq!(
        still.status, 200,
        "a refused read token must not spend the code"
    );
}

#[test]
fn media_file_answers_full_partial_and_a_bad_range() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let token = running.host.issue_read();
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("slide.png");
    std::fs::write(&path, b"abcdefghij").unwrap();
    running.host.add_media(8, path, "image/png");
    let url = format!("/api/v1/media/8/file?t={token}");

    let full = http(addr, "GET", &url, None, None);
    assert_eq!(full.status, 200);
    assert_eq!(full.body, "abcdefghij");
    assert_eq!(full.header_value("Content-Type"), Some("image/png"));
    assert_eq!(full.header_value("Content-Length"), Some("10"));

    let part = http_extra(addr, "GET", &url, None, None, &[("Range", "bytes=2-5")]);
    assert_eq!(part.status, 206);
    assert_eq!(part.body, "cdef");
    assert_eq!(part.header_value("Content-Type"), Some("image/png"));
    assert_eq!(part.header_value("Content-Length"), Some("4"));
    assert_eq!(part.header_value("Content-Range"), Some("bytes 2-5/10"));

    let bad = http_extra(addr, "GET", &url, None, None, &[("Range", "bytes=20-30")]);
    assert_eq!(bad.status, 416);
    assert_eq!(bad.header_value("Content-Range"), Some("bytes */10"));

    let missing = http(
        addr,
        "GET",
        &format!("/api/v1/media/9/file?t={token}"),
        None,
        None,
    );
    assert_eq!(missing.status, 404);
    let sneaky = http(
        addr,
        "GET",
        &format!("/api/v1/media/../file?t={token}"),
        None,
        None,
    );
    assert_eq!(sneaky.status, 404);
}

#[test]
fn lyrics_page_is_served_for_a_read_token_and_refused_without_one() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let read = running.host.issue_read();

    let page = http(addr, "GET", &format!("/obs/lyrics?t={read}"), None, None);
    assert_eq!(page.status, 200);
    assert_eq!(
        page.header_value("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    assert!(page.body.contains("html, body { background: transparent }"));
    assert!(page.body.contains("/obs/lyrics.js"));

    let css = http(addr, "GET", "/obs/lyrics.css", None, None);
    assert_eq!(css.status, 200);
    assert!(css.body.contains("background: transparent"));
    assert!(css.body.contains("100ms"));
    assert!(css.body.contains(".layer.is-on"));
    assert!(
        !css.body.contains("300ms"),
        "a lyric leg is not the 300 ms picture crossfade"
    );
    let script = http(addr, "GET", "/obs/lyrics.js", None, None);
    assert_eq!(script.status, 200);
    assert!(
        script
            .body
            .contains("new EventSource(\"/api/v1/events?t=\"")
    );
    assert!(script.body.contains("on_screen_text"));
    assert!(script.body.contains("DEFAULT_LEG_MS = 100"));
    assert!(script.body.contains("get(\"fade\")"));

    let missing = http(addr, "GET", "/obs/lyrics", None, None);
    assert_eq!(missing.status, 401);
    assert_eq!(json_body(&missing)["error"], "unauthorized");
}

#[test]
fn media_page_is_served_for_a_read_token_and_refused_without_one() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let read = running.host.issue_read();

    let page = http(addr, "GET", &format!("/obs/media?t={read}"), None, None);
    assert_eq!(page.status, 200);
    assert_eq!(
        page.header_value("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    assert!(page.body.contains("html, body { background: transparent }"));
    assert!(page.body.contains("/obs/media.js"));

    let css = http(addr, "GET", "/obs/media.css", None, None);
    assert_eq!(css.status, 200);
    assert!(css.body.contains("background: transparent"));
    assert!(css.body.contains("object-fit: contain"));
    assert!(css.body.contains("300ms"));
    let script = http(addr, "GET", "/obs/media.js", None, None);
    assert_eq!(script.status, 200);
    assert!(
        script
            .body
            .contains("new EventSource(\"/api/v1/events?t=\"")
    );
    assert!(script.body.contains("/api/v1/media/"));
    assert!(script.body.contains("next_media_id"));
    assert!(script.body.contains("live.black"));
    assert!(script.body.contains("bg"));

    let missing = http(addr, "GET", "/obs/media", None, None);
    assert_eq!(missing.status, 401);
    assert_eq!(json_body(&missing)["error"], "unauthorized");
}

/// Status line and headers. Enough for an event stream, which has no content length.
fn read_until_headers(addr: std::net::SocketAddr, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            Err(err)
                if err.kind() == std::io::ErrorKind::WouldBlock
                    || err.kind() == std::io::ErrorKind::TimedOut =>
            {
                if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            Err(err) => panic!("read headers: {err}"),
        }
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or_else(|| panic!("no status in {text}"));
    (status, text)
}
