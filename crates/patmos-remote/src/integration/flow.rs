//! HTTP behaviour of the remote server, on loopback.

use std::time::Duration;

use super::support::{Running, assert_loopback, http, json_body, pair_body, wait_until};
use crate::{ServerOptions, token_hash};
use std::net::TcpStream;
use std::sync::atomic::Ordering;

#[test]
fn integration_pair_state_next_and_dead_token() {
    let mut running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    assert_loopback(addr);

    let page = http(addr, "GET", "/", None, None);
    assert_eq!(page.status, 200);
    assert!(page.body.contains("Patmos"));
    assert!(page.body.contains("lang=\"pt-BR\""));
    let paired_url = http(addr, "GET", "/?pair=ABCD2345", None, None);
    assert_eq!(paired_url.status, 200);
    assert!(paired_url.body.contains("Patmos"));
    let script = http(addr, "GET", "/app.js", None, None);
    assert_eq!(script.status, 200);
    assert!(script.body.contains("navigator.vibrate"));
    let style = http(addr, "GET", "/style.css", None, None);
    assert_eq!(style.status, 200);
    assert!(style.body.contains("#0e1014"));
    let icon = http(addr, "GET", "/icon.png", None, None);
    assert_eq!(icon.status, 200);
    assert_eq!(icon.header_value("Content-Type"), Some("image/png"));
    let portuguese = http(addr, "GET", "/i18n/pt-BR.json", None, None);
    assert_eq!(portuguese.status, 200);
    assert!(portuguese.body.contains("Próximo"));
    let english = http(addr, "GET", "/i18n/en.json", None, None);
    assert_eq!(english.status, 200);
    assert!(english.body.contains("Previous"));
    let font = http(addr, "GET", "/fonts/Inter-Regular.ttf", None, None);
    assert_eq!(font.status, 200);
    assert!(font.body.len() > 1000);
    let license = http(addr, "GET", "/fonts/Inter-LICENSE.txt", None, None);
    assert_eq!(license.status, 200);
    assert!(license.body.contains("SIL OPEN FONT LICENSE"));

    let missing = http(addr, "GET", "/api/state", None, None);
    assert_eq!(missing.status, 401);
    assert_eq!(json_body(&missing)["error"], "unauthorized");

    let bad_code = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body("NOPE2345", "phone")),
    );
    assert_eq!(bad_code.status, 403);
    assert_eq!(json_body(&bad_code)["error"], "invalid_code");

    let code = running.host.issue();
    assert_eq!(code.len(), 8);
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "Celular do Lucas")),
    );
    assert_eq!(paired.status, 200);
    let token = json_body(&paired)["token"].as_str().unwrap().to_owned();
    assert_eq!(token.len(), 64);
    assert!(
        token
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
    );
    let again = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "Celular do Lucas")),
    );
    assert_eq!(again.status, 403);
    assert_eq!(json_body(&again)["error"], "invalid_code");

    let dead = http(addr, "GET", "/api/state", Some(&"ab".repeat(32)), None);
    assert_eq!(dead.status, 401);
    assert_eq!(json_body(&dead)["error"], "unauthorized");
    let events = http(addr, "GET", "/api/events", Some("not-a-token"), None);
    assert_eq!(events.status, 401);

    let state = http(addr, "GET", "/api/state", Some(&token), None);
    assert_eq!(state.status, 200);
    assert_eq!(json_body(&state)["revision"], 1);
    assert_eq!(
        running.host.seen_hash.lock().unwrap().as_deref(),
        Some(token_hash(&token).as_str())
    );
    let stored = running
        .host
        .pairing
        .lock()
        .unwrap()
        .token_hash_of(1)
        .unwrap()
        .to_owned();
    assert_eq!(stored, token_hash(&token));
    assert_ne!(stored, token);

    let broken = http(addr, "POST", "/api/command", Some(&token), Some("nope"));
    assert_eq!(broken.status, 400);
    assert_eq!(json_body(&broken)["error"], "malformed_json");
    let unknown = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"fly"}"#),
    );
    assert_eq!(unknown.status, 400);
    assert_eq!(json_body(&unknown)["error"], "unknown_command");
    assert_eq!(running.host.wakes.load(Ordering::SeqCst), 0);
    assert_eq!(running.host.applied.load(Ordering::SeqCst), 0);

    let next = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"next"}"#),
    );
    assert_eq!(next.status, 204);
    wait_until("app applied next", || {
        running.host.applied.load(Ordering::SeqCst) >= 1
    });
    assert!(running.host.wakes.load(Ordering::SeqCst) >= 1);
    let moved = http(addr, "GET", "/api/state", Some(&token), None);
    assert_eq!(json_body(&moved)["revision"], 2);

    let unknown_path = http(addr, "GET", "/api/missing", Some(&token), None);
    assert_eq!(unknown_path.status, 404);
    assert_eq!(json_body(&unknown_path)["error"], "not_found");

    running.shutdown();
    let refused = TcpStream::connect_timeout(&addr, Duration::from_millis(500));
    assert!(refused.is_err(), "listener still accepts {addr}");
}
