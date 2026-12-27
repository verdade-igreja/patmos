//! SSE, limits, expiry, and song search.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use patmos_core::PatmosEvent;

use super::support::{
    ExpiredHost, Running, assert_loopback, http, json_body, pair_body, sample_state, wait_until,
};
use crate::{
    COMMANDS_PER_SECOND, Clock, ManualClock, PAIR_ATTEMPTS_PER_MINUTE, RemoteCommand, RemoteHost,
    RemoteServer, RemoteSong, ServerOptions, token_hash,
};

#[test]
fn integration_revoked_token_sse_ends() {
    let mut running = Running::start(
        ServerOptions::loopback_ephemeral().with_reauth_every(Duration::from_millis(50)),
    );
    let addr = running.addr();
    assert_loopback(addr);
    let code = running.host.issue();
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    let token = json_body(&paired)["token"].as_str().unwrap().to_owned();
    let id = running
        .host
        .authenticate(&token_hash(&token))
        .expect("paired id")
        .id;

    let buf = Arc::new(Mutex::new(Vec::<u8>::new()));
    let reader_buf = Arc::clone(&buf);
    let token_for_reader = token.clone();
    let reader = thread::spawn(move || read_sse(addr, &token_for_reader, reader_buf));

    wait_until("sse started", || {
        String::from_utf8_lossy(&buf.lock().unwrap()).contains("event: state")
    });
    let mut updated = sample_state(99);
    updated.event_name = "Updated".to_owned();
    running
        .events
        .as_ref()
        .unwrap()
        .send(PatmosEvent::State(updated))
        .unwrap();
    wait_until("sse revision 99", || {
        String::from_utf8_lossy(&buf.lock().unwrap()).contains("\"revision\":99")
    });

    running.host.revoke(id);
    let ended = reader.join().expect("sse reader");
    ended.expect("revoked sse stream should end");
    let body = buf.lock().unwrap();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("event: state"), "{text}");
    running.shutdown();
}

fn read_sse(addr: SocketAddr, token: &str, buf: Arc<Mutex<Vec<u8>>>) -> Result<(), String> {
    let mut stream = TcpStream::connect(addr).map_err(|err| err.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|err| err.to_string())?;
    let request = format!(
        "GET /api/events?t={token} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nAccept: text/event-stream\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| err.to_string())?;
    let mut tmp = [0u8; 4096];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => return Ok(()),
            Ok(n) => buf.lock().unwrap().extend_from_slice(&tmp[..n]),
            Err(err)
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut =>
            {
                return Err(format!(
                    "sse read timed out after {} bytes",
                    buf.lock().unwrap().len()
                ));
            }
            Err(err) => return Err(err.to_string()),
        }
    }
}

#[test]
fn integration_command_rate_limit_uses_the_clock() {
    let clock = Arc::new(ManualClock::new(0));
    let running = Running::start(
        ServerOptions::loopback_ephemeral().with_clock(Arc::clone(&clock) as Arc<dyn Clock>),
    );
    let addr = running.addr();
    let code = running.host.issue();
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    let token = json_body(&paired)["token"].as_str().unwrap().to_owned();
    let mut accepted = 0;
    for _ in 0..COMMANDS_PER_SECOND {
        let reply = http(
            addr,
            "POST",
            "/api/command",
            Some(&token),
            Some(r#"{"command":"next"}"#),
        );
        assert_eq!(reply.status, 204);
        accepted += 1;
    }
    let limited = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"next"}"#),
    );
    assert_eq!(limited.status, 429);
    assert_eq!(json_body(&limited)["error"], "rate_limited");
    assert_eq!(accepted, COMMANDS_PER_SECOND);
    clock.advance(1_000);
    let again = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"next"}"#),
    );
    assert_eq!(again.status, 204);
}

#[test]
fn integration_pair_rate_limit_is_per_ip_and_does_not_consume_the_code() {
    let clock = Arc::new(ManualClock::new(0));
    let running = Running::start(
        ServerOptions::loopback_ephemeral().with_clock(Arc::clone(&clock) as Arc<dyn Clock>),
    );
    let addr = running.addr();
    let code = running.host.issue();
    for _ in 0..PAIR_ATTEMPTS_PER_MINUTE {
        let reply = http(
            addr,
            "POST",
            "/api/pair",
            None,
            Some(&pair_body("NOPE2345", "phone")),
        );
        assert_eq!(reply.status, 403, "{}", reply.body);
    }
    let blocked = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    assert_eq!(blocked.status, 429);
    assert_eq!(json_body(&blocked)["error"], "rate_limited");
    clock.advance(60_000);
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    assert_eq!(paired.status, 200, "{}", paired.body);
    assert_eq!(json_body(&paired)["token"].as_str().unwrap().len(), 64);
}

#[test]
fn integration_expired_code_is_403() {
    let (event_tx, event_rx) = mpsc::channel();
    let (cmd_tx, cmd_rx) = mpsc::channel::<RemoteCommand>();
    let server = RemoteServer::start(
        Arc::new(ExpiredHost),
        event_rx,
        cmd_tx,
        ServerOptions::loopback_ephemeral(),
    )
    .unwrap();
    let addr = server.local_addr();
    assert_loopback(addr);
    let reply = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body("ABCD2345", "phone")),
    );
    assert_eq!(reply.status, 403);
    assert_eq!(json_body(&reply)["error"], "expired");
    drop(event_tx);
    drop(cmd_rx);
    server.stop();
}

#[test]
fn integration_songs_query_and_cap() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    let code = running.host.issue();
    let token = json_body(&http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    ))["token"]
        .as_str()
        .unwrap()
        .to_owned();

    *running.host.songs.lock().unwrap() = vec![
        RemoteSong {
            id: 1,
            title: "Graça".to_owned(),
            artist: "A".to_owned(),
            has_lyrics: true,
            line: Some("graça maravilhosa".to_owned()),
        },
        RemoteSong {
            id: 2,
            title: "Rio".to_owned(),
            artist: "B".to_owned(),
            has_lyrics: false,
            line: None,
        },
    ];
    let found = http(addr, "GET", "/api/songs?q=Gra%C3%A7a", Some(&token), None);
    assert_eq!(found.status, 200);
    assert_eq!(running.host.last_query.lock().unwrap().as_str(), "Graça");
    let rows: Vec<serde_json::Value> = serde_json::from_str(&found.body).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], 1);
    assert_eq!(rows[0]["has_lyrics"], true);
    assert_eq!(rows[0]["line"], "graça maravilhosa");

    let bad = http(addr, "GET", "/api/songs?q=%ZZ", Some(&token), None);
    assert_eq!(bad.status, 400);
    assert_eq!(json_body(&bad)["error"], "bad_query");

    *running.host.songs.lock().unwrap() = (0..60)
        .map(|id| RemoteSong {
            id,
            title: format!("Song {id}"),
            artist: String::new(),
            has_lyrics: false,
            line: None,
        })
        .collect();
    let all = http(addr, "GET", "/api/songs", Some(&token), None);
    let rows: Vec<serde_json::Value> = serde_json::from_str(&all.body).unwrap();
    assert_eq!(rows.len(), 50);
    assert_eq!(running.host.last_query.lock().unwrap().as_str(), "");
}

#[test]
fn integration_go_live_on_an_unknown_item_is_404() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    assert_loopback(addr);
    let code = running.host.issue();
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    let token = json_body(&paired)["token"].as_str().unwrap().to_owned();
    running
        .host
        .state
        .lock()
        .unwrap()
        .run_order
        .push(patmos_core::RemoteItem {
            id: 4,
            kind: patmos_core::RemoteKind::Song,
            title: "Opening".to_owned(),
            artist: "Band".to_owned(),
            live: false,
        });
    let known = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"go_live","item":4,"row":0}"#),
    );
    assert_eq!(known.status, 204, "{}", known.body);
    let unknown = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"go_live","item":99,"row":0}"#),
    );
    assert_eq!(unknown.status, 404);
    assert_eq!(json_body(&unknown)["error"], "not_found");
}

#[test]
fn integration_live_video_refuses_song_commands() {
    let running = Running::start(ServerOptions::loopback_ephemeral());
    let addr = running.addr();
    assert_loopback(addr);
    let code = running.host.issue();
    let paired = http(
        addr,
        "POST",
        "/api/pair",
        None,
        Some(&pair_body(&code, "phone")),
    );
    let token = json_body(&paired)["token"].as_str().unwrap().to_owned();
    *running.host.state.lock().unwrap() = patmos_core::RemoteState {
        event_name: "Service".to_owned(),
        run_order: vec![patmos_core::RemoteItem {
            id: 30,
            kind: patmos_core::RemoteKind::Video,
            title: "Welcome".to_owned(),
            artist: String::new(),
            live: true,
        }],
        live: Some(patmos_core::RemoteLive {
            item: 30,
            title: "Welcome".to_owned(),
            rows: Vec::new(),
            sections: Vec::new(),
            row: None,
            detour: None,
            black: false,
            clear_text: false,
            clear_background: false,
            auto_running: false,
            remaining_ms: None,
            video: Some(patmos_core::RemoteVideo {
                playing: true,
                position_ms: 1_000,
                duration_ms: 30_000,
            }),
            kind: patmos_core::RemoteKind::Video,
            on_screen_text: None,
            media: None,
            next_media_id: None,
        }),
        preview_mode: false,
        revision: 2,
        blocked: patmos_core::RemoteBlock::None,
    };
    for body in [
        r#"{"command":"next"}"#,
        r#"{"command":"previous"}"#,
        r#"{"command":"goto","row":1}"#,
        r#"{"command":"section","section":0}"#,
        r#"{"command":"clear_text"}"#,
        r#"{"command":"clear_background"}"#,
        r#"{"command":"auto_toggle"}"#,
    ] {
        let reply = http(addr, "POST", "/api/command", Some(&token), Some(body));
        assert_eq!(reply.status, 400, "{body} {}", reply.body);
        assert_eq!(json_body(&reply)["error"], "not_applicable");
    }
    assert_eq!(
        running
            .host
            .applied
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );
    let black = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"black"}"#),
    );
    assert_eq!(black.status, 204, "{}", black.body);
    let pause = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"play_pause"}"#),
    );
    assert_eq!(pause.status, 204, "{}", pause.body);
    let go = http(
        addr,
        "POST",
        "/api/command",
        Some(&token),
        Some(r#"{"command":"go_live","item":30,"row":9}"#),
    );
    assert_eq!(go.status, 204, "{}", go.body);
}
