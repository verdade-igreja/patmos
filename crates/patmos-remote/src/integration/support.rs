//! Server tests on `127.0.0.1` and an ephemeral port.

use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use patmos_core::{PatmosEvent, RemoteState};

use crate::{
    Authenticated, PairError, Pairing, RemoteCommand, RemoteFile, RemoteHost, RemoteServer,
    RemoteSong, ServerOptions, TokenScope,
};

pub(super) struct FakeHost {
    pub(super) pairing: Mutex<Pairing>,
    pub(super) state: Mutex<RemoteState>,
    pub(super) songs: Mutex<Vec<RemoteSong>>,
    pub(super) last_query: Mutex<String>,
    pub(super) seen_hash: Mutex<Option<String>>,
    pub(super) wakes: AtomicUsize,
    pub(super) applied: AtomicUsize,
    read_hashes: Mutex<HashMap<String, i64>>,
    files: Mutex<HashMap<i64, RemoteFile>>,
    next_read_id: Mutex<i64>,
}

impl FakeHost {
    fn new(revision: u64) -> Self {
        Self {
            pairing: Mutex::new(Pairing::new()),
            state: Mutex::new(sample_state(revision)),
            songs: Mutex::new(Vec::new()),
            last_query: Mutex::new(String::new()),
            seen_hash: Mutex::new(None),
            wakes: AtomicUsize::new(0),
            applied: AtomicUsize::new(0),
            read_hashes: Mutex::new(HashMap::new()),
            files: Mutex::new(HashMap::new()),
            next_read_id: Mutex::new(1_000),
        }
    }

    pub(super) fn issue(&self) -> String {
        self.pairing.lock().unwrap().issue(now_ms())
    }

    /// A read-scoped token, stored beside the paired phones.
    pub(super) fn issue_read(&self) -> String {
        let token = crate::new_token();
        let id = {
            let mut next = self.next_read_id.lock().unwrap();
            let id = *next;
            *next += 1;
            id
        };
        self.read_hashes
            .lock()
            .unwrap()
            .insert(crate::token_hash(&token), id);
        token
    }

    pub(super) fn revoke(&self, id: i64) {
        assert!(self.pairing.lock().unwrap().revoke(id));
    }

    pub(super) fn add_media(&self, id: i64, path: PathBuf, content_type: &str) {
        self.files.lock().unwrap().insert(
            id,
            RemoteFile {
                path,
                content_type: content_type.to_owned(),
            },
        );
    }
}

impl RemoteHost for FakeHost {
    fn authenticate(&self, token_hash: &str) -> Option<Authenticated> {
        *self.seen_hash.lock().unwrap() = Some(token_hash.to_owned());
        if let Some(id) = self.read_hashes.lock().unwrap().get(token_hash).copied() {
            return Some(Authenticated {
                id,
                scope: TokenScope::Read,
            });
        }
        self.pairing
            .lock()
            .unwrap()
            .authenticate(token_hash, now_ms())
            .map(|id| Authenticated {
                id,
                scope: TokenScope::Control,
            })
    }

    fn media_file(&self, id: i64) -> Option<RemoteFile> {
        self.files.lock().unwrap().get(&id).cloned()
    }

    fn pair(&self, code: &str, name: &str) -> Result<String, crate::PairError> {
        self.pairing.lock().unwrap().pair(code, name, now_ms())
    }

    fn songs(&self, query: &str) -> Vec<RemoteSong> {
        *self.last_query.lock().unwrap() = query.to_owned();
        self.songs
            .lock()
            .unwrap()
            .iter()
            .filter(|song| {
                query.is_empty() || song.title.contains(query) || song.artist.contains(query)
            })
            .cloned()
            .collect()
    }

    fn state(&self) -> RemoteState {
        self.state.lock().unwrap().clone()
    }

    fn wake(&self) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

pub(super) struct ExpiredHost;

impl RemoteHost for ExpiredHost {
    fn authenticate(&self, _: &str) -> Option<Authenticated> {
        None
    }
    fn pair(&self, _: &str, _: &str) -> Result<String, PairError> {
        Err(PairError::Expired)
    }
    fn songs(&self, _: &str) -> Vec<RemoteSong> {
        Vec::new()
    }
    fn state(&self) -> RemoteState {
        sample_state(0)
    }
    fn wake(&self) {}
}

pub(super) struct Running {
    server: RemoteServer,
    pub(super) host: Arc<FakeHost>,
    pub(super) events: Option<Sender<PatmosEvent>>,
    app: Option<JoinHandle<()>>,
}

impl Running {
    pub(super) fn start(options: ServerOptions) -> Self {
        let host = Arc::new(FakeHost::new(1));
        let (event_tx, event_rx) = mpsc::channel();
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let app_host = Arc::clone(&host);
        let app = thread::spawn(move || {
            while let Ok(command) = cmd_rx.recv() {
                if command == RemoteCommand::Next {
                    app_host.state.lock().unwrap().revision += 1;
                }
                app_host.applied.fetch_add(1, Ordering::SeqCst);
            }
        });
        let server = RemoteServer::start(
            Arc::clone(&host) as Arc<dyn RemoteHost>,
            event_rx,
            cmd_tx,
            options,
        )
        .expect("start server");
        Self {
            server,
            host,
            events: Some(event_tx),
            app: Some(app),
        }
    }

    pub(super) fn addr(&self) -> SocketAddr {
        self.server.local_addr()
    }

    pub(super) fn shutdown(&mut self) {
        self.server.shutdown();
        self.events.take();
        if let Some(app) = self.app.take() {
            let _ = app.join();
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(super) fn sample_state(revision: u64) -> RemoteState {
    RemoteState {
        event_name: "Culto".to_owned(),
        run_order: Vec::new(),
        live: None,
        preview_mode: false,
        revision,
        blocked: patmos_core::RemoteBlock::None,
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

pub(super) struct Reply {
    pub(super) status: u16,
    pub(super) header: String,
    pub(super) body: String,
}

impl Reply {
    pub(super) fn header_value(&self, name: &str) -> Option<&str> {
        for line in self.header.lines().skip(1) {
            let (key, value) = line.split_once(':')?;
            if key.eq_ignore_ascii_case(name) {
                return Some(value.trim());
            }
        }
        None
    }
}

pub(super) fn http(
    addr: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> Reply {
    http_extra(addr, method, path, token, body, &[])
}

pub(super) fn http_extra(
    addr: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
    extra: &[(&str, &str)],
) -> Reply {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|err| panic!("connect {addr}: {err}"));
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let body = body.unwrap_or("");
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    if let Some(token) = token {
        head.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    for (name, value) in extra {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    if !body.is_empty() {
        head.push_str("Content-Type: application/json\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    if !body.is_empty() {
        stream.write_all(body.as_bytes()).unwrap();
    }
    let bytes = read_http(&mut stream);
    parse_reply(&bytes)
}

fn read_http(stream: &mut TcpStream) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if http_complete(&buf) {
            return buf;
        }
        if Instant::now() >= deadline {
            panic!(
                "timed out reading HTTP response:\n{}",
                String::from_utf8_lossy(&buf)
            );
        }
        match stream.read(&mut tmp) {
            Ok(0) => return buf,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(err)
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut => {}
            Err(err) => panic!("read: {err}"),
        }
    }
}

fn http_complete(buf: &[u8]) -> bool {
    let Some(header_end) = find_slice(buf, b"\r\n\r\n") else {
        return false;
    };
    let header = String::from_utf8_lossy(&buf[..header_end]);
    if status_of(&header).is_some_and(|code| code == 204 || code == 304) {
        return true;
    }
    content_length(&header).is_some_and(|len| buf.len() >= header_end + 4 + len)
}

fn parse_reply(buf: &[u8]) -> Reply {
    let text = String::from_utf8_lossy(buf);
    let (header, body) = text
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("no header in {text}"));
    let status = status_of(header).unwrap_or_else(|| panic!("no status in {header}"));
    Reply {
        status,
        header: header.to_owned(),
        body: body.to_owned(),
    }
}

fn status_of(header: &str) -> Option<u16> {
    let mut parts = header.lines().next()?.split_whitespace();
    let _version = parts.next()?;
    parts.next()?.parse().ok()
}

fn content_length(header: &str) -> Option<usize> {
    for line in header.lines() {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("content-length") {
            return value.trim().parse().ok();
        }
    }
    None
}

fn find_slice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

pub(super) fn json_body(reply: &Reply) -> serde_json::Value {
    serde_json::from_str(&reply.body)
        .unwrap_or_else(|err| panic!("status {} body {}: {err}", reply.status, reply.body))
}

pub(super) fn pair_body(code: &str, name: &str) -> String {
    serde_json::json!({ "code": code, "name": name }).to_string()
}

pub(super) fn wait_until(what: &str, mut pred: impl FnMut() -> bool) {
    let start = Instant::now();
    while !pred() {
        if start.elapsed() > Duration::from_secs(3) {
            panic!("timed out waiting for {what}");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

pub(super) fn assert_loopback(addr: SocketAddr) {
    assert!(addr.ip().is_loopback(), "{addr}");
    assert!(!addr.ip().is_unspecified(), "{addr}");
    assert_ne!(addr.port(), 0);
}
