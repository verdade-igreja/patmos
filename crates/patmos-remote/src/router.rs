//! HTTP routes. Public pages, `GET /api/version` and `POST /api/pair` skip the bearer token.
//! `GET` routes also accept the token as `?t=`. A read token may open state, events, media
//! files, `/obs/lyrics` and `/obs/media`. Those stylesheets and scripts are public, like the
//! phone page. Commands and pairing answer 403.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use tiny_http::{Header, Method, Request, Response, ResponseBox, StatusCode};

use crate::command::parse_command;
use crate::host::{PairError, TokenScope};
use crate::pairing::token_hash;
use crate::server::Shared;
use crate::sse::{SseSession, frame_state};
use crate::sync::lock;

/// The app icon, for the browser tab and the phone's home screen.
const ICON_PNG: &[u8] = include_bytes!("../../patmos/assets/icon/patmos-256.png");
const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const STYLE_CSS: &str = include_str!("../web/style.css");
const I18N_PT: &str = include_str!("../web/i18n/pt-BR.json");
const I18N_EN: &str = include_str!("../web/i18n/en.json");
const FONT_LICENSE: &str = include_str!("../web/fonts/Inter-LICENSE.txt");
const FONT_TTF: &[u8] = include_bytes!("../web/fonts/Inter-Regular.ttf");
const FONT_SEMIBOLD: &[u8] = include_bytes!("../web/fonts/Inter-SemiBold.ttf");
const LYRICS_HTML: &str = include_str!("../web/lyrics.html");
const LYRICS_CSS: &str = include_str!("../web/lyrics.css");
const LYRICS_JS: &str = include_str!("../web/lyrics.js");
const MEDIA_HTML: &str = include_str!("../web/media.html");
const MEDIA_CSS: &str = include_str!("../web/media.css");
const MEDIA_JS: &str = include_str!("../web/media.js");

const LANG_TOKEN: &str = "{{lang}}";

const SONG_CAP: usize = 50;
const MAX_BODY: usize = 64 * 1024;

enum Auth<'a> {
    Absent,
    Bearer(&'a str),
    Bad,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verb {
    Get,
    Post,
    Other,
}

enum Action {
    Respond(ResponseBox),
    Events(SseSession),
}

pub(crate) fn handle(shared: Arc<Shared>, mut request: Request) {
    match dispatch(&shared, &mut request) {
        Action::Respond(response) => {
            let _ = request.respond(response);
        }
        Action::Events(session) => crate::sse::serve(request, session),
    }
}

fn dispatch(shared: &Shared, request: &mut Request) -> Action {
    let verb = verb(request.method());
    let (path, query) = split_url(request.url());
    let path = path.to_owned();
    let query = query.to_owned();
    match (verb, path.as_str()) {
        (Verb::Get, "/" | "/index.html") => return Action::Respond(page(shared, request)),
        (Verb::Get, "/app.js") => {
            return Action::Respond(asset(APP_JS, b"text/javascript; charset=utf-8"));
        }
        (Verb::Get, "/icon.png") => {
            return Action::Respond(asset_bytes(ICON_PNG, b"image/png"));
        }
        (Verb::Get, "/style.css") => {
            return Action::Respond(asset(STYLE_CSS, b"text/css; charset=utf-8"));
        }
        (Verb::Get, "/i18n/pt-BR.json") => {
            return Action::Respond(asset(I18N_PT, b"application/json; charset=utf-8"));
        }
        (Verb::Get, "/i18n/en.json") => {
            return Action::Respond(asset(I18N_EN, b"application/json; charset=utf-8"));
        }
        (Verb::Get, "/fonts/Inter-Regular.ttf") => {
            return Action::Respond(asset_bytes(FONT_TTF, b"font/ttf"));
        }
        (Verb::Get, "/fonts/Inter-SemiBold.ttf") => {
            return Action::Respond(asset_bytes(FONT_SEMIBOLD, b"font/ttf"));
        }
        (Verb::Get, "/fonts/Inter-LICENSE.txt") => {
            return Action::Respond(asset(FONT_LICENSE, b"text/plain; charset=utf-8"));
        }
        (Verb::Get, "/obs/lyrics.css") => {
            return Action::Respond(asset(LYRICS_CSS, b"text/css; charset=utf-8"));
        }
        (Verb::Get, "/obs/lyrics.js") => {
            return Action::Respond(asset(LYRICS_JS, b"text/javascript; charset=utf-8"));
        }
        (Verb::Get, "/obs/media.css") => {
            return Action::Respond(asset(MEDIA_CSS, b"text/css; charset=utf-8"));
        }
        (Verb::Get, "/obs/media.js") => {
            return Action::Respond(asset(MEDIA_JS, b"text/javascript; charset=utf-8"));
        }
        (Verb::Get, "/api/version") => return Action::Respond(api_version()),
        (Verb::Post, "/api/pair") => return Action::Respond(post_pair(shared, request, &query)),
        _ => {}
    }
    let allow_query = verb == Verb::Get;
    let Some(token) = bearer(request, &query, allow_query) else {
        return Action::Respond(error(401, "unauthorized"));
    };
    let hash = token_hash(&token);
    let Some(auth) = shared.host.authenticate(&hash) else {
        return Action::Respond(error(401, "unauthorized"));
    };
    if let Some(id) = media_id(&path) {
        if verb != Verb::Get {
            return Action::Respond(error(404, "not_found"));
        }
        return Action::Respond(media_file(shared, request, id));
    }
    let route = match (verb, path.as_str()) {
        (Verb::Get, "/api/state" | "/api/v1/state") => ApiRoute::State,
        (Verb::Get, "/api/events" | "/api/v1/events") => ApiRoute::Events,
        (Verb::Get, "/api/songs") => ApiRoute::Songs,
        (Verb::Get, "/obs/lyrics") => ApiRoute::Lyrics,
        (Verb::Get, "/obs/media") => ApiRoute::Media,
        (Verb::Post, "/api/command") => ApiRoute::Command,
        _ => return Action::Respond(error(404, "not_found")),
    };
    match route {
        ApiRoute::State => Action::Respond(json_state(&shared.host.state())),
        ApiRoute::Events => Action::Events(event_stream(shared, hash)),
        ApiRoute::Songs => Action::Respond(song_list(shared, &query)),
        ApiRoute::Lyrics => Action::Respond(asset(LYRICS_HTML, b"text/html; charset=utf-8")),
        ApiRoute::Media => Action::Respond(asset(MEDIA_HTML, b"text/html; charset=utf-8")),
        ApiRoute::Command if auth.scope == TokenScope::Read => {
            let _ = read_body(request);
            Action::Respond(error(403, "forbidden"))
        }
        ApiRoute::Command => Action::Respond(post_command(shared, request, &hash)),
    }
}

enum ApiRoute {
    State,
    Events,
    Songs,
    Command,
    Lyrics,
    Media,
}

fn api_version() -> ResponseBox {
    json_body(
        200,
        serde_json::json!({
            "api": 1,
            "patmos": env!("CARGO_PKG_VERSION"),
        })
        .to_string(),
    )
}

fn verb(method: &Method) -> Verb {
    match method {
        Method::Get => Verb::Get,
        Method::Post => Verb::Post,
        _ => Verb::Other,
    }
}

fn post_pair(shared: &Shared, request: &mut Request, query: &str) -> ResponseBox {
    if read_token(shared, request, query) {
        let _ = read_body(request);
        return error(403, "forbidden");
    }
    let body = match read_body(request) {
        Ok(body) => body,
        Err(false) => return error(400, "malformed_json"),
        Err(true) => return error(400, "body_too_large"),
    };
    let ip = client_ip(request);
    if !lock(&shared.limiter).allow_pair(&ip) {
        return error(429, "rate_limited");
    }
    let parsed: PairBody = match serde_json::from_slice(&body) {
        Ok(parsed) => parsed,
        Err(_) => return error(400, "malformed_json"),
    };
    match shared.host.pair(&parsed.code, &parsed.name) {
        Ok(token) => json_body(200, serde_json::json!({ "token": token }).to_string()),
        Err(PairError::InvalidCode) => error(403, "invalid_code"),
        Err(PairError::Expired) => error(403, "expired"),
    }
}

#[derive(serde::Deserialize)]
struct PairBody {
    code: String,
    name: String,
}

fn post_command(shared: &Shared, request: &mut Request, hash: &str) -> ResponseBox {
    let body = match read_body(request) {
        Ok(body) => body,
        Err(false) => return error(400, "malformed_json"),
        Err(true) => return error(400, "body_too_large"),
    };
    if !lock(&shared.limiter).allow_command(hash) {
        return error(429, "rate_limited");
    }
    let command = match parse_command(&body) {
        Ok(command) => command,
        Err(err) => return error(400, err.reason()),
    };
    // A live video refuses song transport. An id missing from the run order is still 404.
    if let Some(refusal) = crate::command::command_refusal(&command, &shared.host.state()) {
        return error(refusal.status, refusal.reason);
    }
    let queued = lock(&shared.commands)
        .as_ref()
        .is_some_and(|sender| sender.send(command).is_ok());
    if !queued {
        return error(503, "unavailable");
    }
    shared.host.wake();
    Response::empty(StatusCode(204)).boxed()
}

/// A read token presented as a bearer or as `?t=`. An unknown token is not a read token.
fn read_token(shared: &Shared, request: &Request, query: &str) -> bool {
    let Some(token) = bearer(request, query, true) else {
        return false;
    };
    matches!(
        shared.host.authenticate(&token_hash(&token)),
        Some(auth) if auth.scope == TokenScope::Read
    )
}

/// `/api/v1/media/<id>/file`. The id is digits only, so the request cannot name a path.
fn media_id(path: &str) -> Option<i64> {
    let rest = path.strip_prefix("/api/v1/media/")?;
    let (raw, tail) = rest.split_once('/')?;
    if tail != "file" || raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let id = raw.parse().ok()?;
    (id > 0).then_some(id)
}

fn media_file(shared: &Shared, request: &Request, id: i64) -> ResponseBox {
    let Some(file) = shared.host.media_file(id) else {
        return error(404, "not_found");
    };
    let mut opened = match File::open(&file.path) {
        Ok(opened) => opened,
        Err(_) => return error(404, "not_found"),
    };
    let len = match opened.metadata() {
        Ok(meta) => meta.len(),
        Err(_) => return error(404, "not_found"),
    };
    let range = header_value(request, "Range");
    match resolve_range(range.as_deref(), len) {
        ResolvedRange::Full => file_body(opened, 200, &file.content_type, len, None),
        ResolvedRange::Span { start, end } => {
            if opened.seek(SeekFrom::Start(start)).is_err() {
                return error(404, "not_found");
            }
            let span = end - start + 1;
            let Some(span) = usize::try_from(span).ok() else {
                return error(416, "bad_range");
            };
            file_body(
                opened.take(span as u64),
                206,
                &file.content_type,
                span as u64,
                Some(format!("bytes {start}-{end}/{len}")),
            )
        }
        ResolvedRange::Unsatisfiable => unsatisfiable(len),
    }
}

fn file_body(
    reader: impl Read + Send + 'static,
    status: u16,
    content_type: &str,
    len: u64,
    content_range: Option<String>,
) -> ResponseBox {
    let Some(len) = usize::try_from(len).ok() else {
        return error(500, "unavailable");
    };
    let mut response = Response::empty(StatusCode(status))
        .with_data(reader, Some(len))
        .with_header(header_str("Content-Type", content_type))
        .with_header(header(b"Accept-Ranges", b"bytes"))
        .with_header(header(b"Cache-Control", b"no-store"));
    if let Some(value) = content_range {
        response = response.with_header(header_str("Content-Range", &value));
    }
    response.boxed()
}

fn unsatisfiable(len: u64) -> ResponseBox {
    Response::empty(StatusCode(416))
        .with_header(header_str("Content-Range", &format!("bytes */{len}")))
        .with_header(header(b"Accept-Ranges", b"bytes"))
        .with_header(header(b"Cache-Control", b"no-store"))
        .boxed()
}

fn header_value(request: &Request, name: &str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|item| item.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|item| item.value.as_str().to_owned())
}

enum ResolvedRange {
    Full,
    /// Inclusive byte indexes.
    Span {
        start: u64,
        end: u64,
    },
    Unsatisfiable,
}

/// One `bytes` range. A missing header is the whole file. Anything else that is not a single
/// satisfiable range is [`ResolvedRange::Unsatisfiable`] (416).
fn resolve_range(header: Option<&str>, len: u64) -> ResolvedRange {
    let Some(header) = header else {
        return ResolvedRange::Full;
    };
    let Some(spec) = bytes_spec(header) else {
        return ResolvedRange::Unsatisfiable;
    };
    if spec.is_empty() || spec.contains(',') {
        return ResolvedRange::Unsatisfiable;
    }
    let Some((start, end)) = spec.split_once('-') else {
        return ResolvedRange::Unsatisfiable;
    };
    if start.is_empty() {
        return suffix_range(end, len);
    }
    let Ok(start) = start.parse::<u64>() else {
        return ResolvedRange::Unsatisfiable;
    };
    if start >= len {
        return ResolvedRange::Unsatisfiable;
    }
    let end = if end.is_empty() {
        len - 1
    } else {
        match end.parse::<u64>() {
            Ok(end) => end.min(len - 1),
            Err(_) => return ResolvedRange::Unsatisfiable,
        }
    };
    if end < start {
        return ResolvedRange::Unsatisfiable;
    }
    ResolvedRange::Span { start, end }
}

fn suffix_range(digits: &str, len: u64) -> ResolvedRange {
    let Ok(want) = digits.parse::<u64>() else {
        return ResolvedRange::Unsatisfiable;
    };
    if want == 0 || len == 0 {
        return ResolvedRange::Unsatisfiable;
    }
    let start = len.saturating_sub(want);
    ResolvedRange::Span {
        start,
        end: len - 1,
    }
}

fn bytes_spec(header: &str) -> Option<&str> {
    let (unit, rest) = header.trim().split_once('=')?;
    unit.trim()
        .eq_ignore_ascii_case("bytes")
        .then_some(rest.trim())
}

fn song_list(shared: &Shared, query: &str) -> ResponseBox {
    let text = match query_param(query, "q") {
        Ok(value) => value.unwrap_or_default(),
        Err(()) => return error(400, "bad_query"),
    };
    let mut songs = shared.host.songs(&text);
    songs.truncate(SONG_CAP);
    json_state_raw(&songs)
}

fn json_state(state: &patmos_core::RemoteState) -> ResponseBox {
    json_state_raw(state)
}

fn json_state_raw(value: &impl serde::Serialize) -> ResponseBox {
    match serde_json::to_string(value) {
        Ok(body) => json_body(200, body),
        Err(_) => error(500, "unavailable"),
    }
}

fn event_stream(shared: &Shared, token_hash: String) -> SseSession {
    let rx = shared.hub.subscribe();
    let initial = frame_state(&shared.host.state());
    SseSession::new(
        rx,
        initial,
        Arc::clone(&shared.host),
        token_hash,
        shared.reauth_every,
        shared.ping_every,
        Arc::clone(&shared.shutdown),
    )
}

fn bearer(request: &Request, query: &str, allow_query: bool) -> Option<String> {
    match authorization(request) {
        Auth::Bearer(token) => return Some(token.to_owned()),
        Auth::Bad => return None,
        Auth::Absent => {}
    }
    if !allow_query {
        return None;
    }
    match query_param(query, "t") {
        Ok(Some(token)) if !token.is_empty() => Some(token),
        _ => None,
    }
}

fn authorization(request: &Request) -> Auth<'_> {
    let Some(header) = request
        .headers()
        .iter()
        .find(|header| header.field.equiv("Authorization"))
    else {
        return Auth::Absent;
    };
    let value = header.value.as_str();
    let mut parts = value.split_whitespace();
    let Some(scheme) = parts.next() else {
        return Auth::Bad;
    };
    let Some(token) = parts.next() else {
        return Auth::Bad;
    };
    if parts.next().is_some() || !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() {
        return Auth::Bad;
    }
    Auth::Bearer(token)
}

fn client_ip(request: &Request) -> String {
    request
        .remote_addr()
        .map(|addr| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn split_url(url: &str) -> (&str, &str) {
    url.split_once('?').unwrap_or((url, ""))
}

/// `Err(true)` is too large. `Err(false)` is a read failure.
fn read_body(request: &mut Request) -> Result<Vec<u8>, bool> {
    if request.body_length().is_some_and(|len| len > MAX_BODY) {
        return Err(true);
    }
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let target = request.body_length().unwrap_or(MAX_BODY);
    while buf.len() < target {
        let want = (target - buf.len()).min(tmp.len());
        let read = request
            .as_reader()
            .read(&mut tmp[..want])
            .map_err(|_| false)?;
        if read == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..read]);
    }
    if request.body_length().is_none() && buf.len() >= MAX_BODY {
        return Err(true);
    }
    Ok(buf)
}

fn query_param(query: &str, key: &str) -> Result<Option<String>, ()> {
    if query.is_empty() {
        return Ok(None);
    }
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(raw_key)? == key {
            return Ok(Some(percent_decode(raw_value)?));
        }
    }
    Ok(None)
}

fn percent_decode(input: &str) -> Result<String, ()> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' => {
                if index + 2 >= bytes.len() {
                    return Err(());
                }
                let high = hex_val(bytes[index + 1]).ok_or(())?;
                let low = hex_val(bytes[index + 2]).ok_or(())?;
                out.push((high << 4) | low);
                index += 3;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| ())
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn page(shared: &Shared, request: &Request) -> ResponseBox {
    let accept = request
        .headers()
        .iter()
        .find(|item| item.field.equiv("Accept-Language"))
        .map(|item| item.value.as_str());
    let lang = page_language(shared.language, accept);
    let html = INDEX_HTML.replace(LANG_TOKEN, lang);
    Response::from_data(html.into_bytes())
        .with_header(header(b"Content-Type", b"text/html; charset=utf-8"))
        .with_header(header(b"Cache-Control", b"no-cache"))
        .with_header(header(b"Content-Language", lang.as_bytes()))
        .boxed()
}

/// The app's language when it has one; otherwise the browser's `Accept-Language`.
fn page_language(app: Option<&'static str>, accept: Option<&str>) -> &'static str {
    app.unwrap_or_else(|| accept.map_or("pt-BR", pick_language))
}

/// Highest-q `pt` or `en` tag. Anything else, including an empty header, is pt-BR.
fn pick_language(header: &str) -> &'static str {
    let mut best_q = 0u16;
    let mut best: Option<&'static str> = None;
    for part in header.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (tag, params) = part.split_once(';').unwrap_or((part, ""));
        let Some(lang) = language_tag(tag) else {
            continue;
        };
        let Some(q) = quality(params) else {
            continue;
        };
        if q > best_q {
            best_q = q;
            best = Some(lang);
        }
    }
    best.unwrap_or("pt-BR")
}

fn language_tag(tag: &str) -> Option<&'static str> {
    let primary = tag.trim().split(['-', '_']).next().unwrap_or("");
    if primary.eq_ignore_ascii_case("pt") {
        Some("pt-BR")
    } else if primary.eq_ignore_ascii_case("en") {
        Some("en")
    } else {
        None
    }
}

fn quality(params: &str) -> Option<u16> {
    let mut parsed = None;
    for param in params.split(';') {
        let Some(rest) = param.trim().strip_prefix("q=") else {
            continue;
        };
        parsed = Some(q_millis(rest)?);
    }
    Some(parsed.unwrap_or(1000))
}

/// `q` as thousandths. `1` is 1000. Missing or empty is refused by the caller.
fn q_millis(text: &str) -> Option<u16> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    if whole.len() != 1 || frac.len() > 3 {
        return None;
    }
    let whole = whole.parse::<u16>().ok()?;
    if whole > 1 {
        return None;
    }
    let mut value = 0u16;
    let mut place = 100u16;
    for ch in frac.chars() {
        let digit = ch.to_digit(10)? as u16;
        value += digit * place;
        place /= 10;
    }
    if whole == 1 {
        (value == 0).then_some(1000)
    } else {
        Some(value)
    }
}

fn asset(body: &'static str, content_type: &'static [u8]) -> ResponseBox {
    asset_bytes(body.as_bytes(), content_type)
}

fn asset_bytes(body: &'static [u8], content_type: &'static [u8]) -> ResponseBox {
    Response::from_data(body.to_vec())
        .with_header(header(b"Content-Type", content_type))
        .with_header(header(b"Cache-Control", b"no-cache"))
        .boxed()
}

fn json_body(status: u16, body: String) -> ResponseBox {
    Response::from_data(body.into_bytes())
        .with_status_code(StatusCode(status))
        .with_header(header(b"Content-Type", b"application/json"))
        .with_header(header(b"Cache-Control", b"no-store"))
        .boxed()
}

fn error(status: u16, reason: &str) -> ResponseBox {
    json_body(status, serde_json::json!({ "error": reason }).to_string())
}

fn header(name: &[u8], value: &[u8]) -> Header {
    Header::from_bytes(name, value).expect("static header")
}

fn header_str(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("header bytes")
}

#[cfg(test)]
mod tests {
    use super::{page_language, pick_language};

    #[test]
    fn the_page_follows_the_app_language_over_the_browser() {
        assert_eq!(page_language(Some("en"), Some("pt-BR")), "en");
        assert_eq!(page_language(Some("pt-BR"), Some("en-US")), "pt-BR");
        assert_eq!(page_language(Some("en"), None), "en");
        assert_eq!(page_language(None, Some("en-US")), "en");
        assert_eq!(page_language(None, None), "pt-BR");
    }

    #[test]
    fn accept_language_picks_pt_or_en() {
        assert_eq!(pick_language(""), "pt-BR");
        assert_eq!(pick_language("pt-BR"), "pt-BR");
        assert_eq!(pick_language("pt"), "pt-BR");
        assert_eq!(pick_language("en-US,en;q=0.9"), "en");
        assert_eq!(pick_language("fr-FR,fr;q=0.9,en;q=0.8"), "en");
        assert_eq!(pick_language("en;q=0.5, pt-BR;q=0.9"), "pt-BR");
        assert_eq!(pick_language("en;q=0.8, pt;q=0.8"), "en");
        assert_eq!(pick_language("de"), "pt-BR");
        assert_eq!(pick_language("en-GB;q=0,pt;q=0.8"), "pt-BR");
        assert_eq!(pick_language("*"), "pt-BR");
    }

    #[test]
    fn media_ids_are_digits_and_ranges_are_one_span() {
        assert_eq!(super::media_id("/api/v1/media/12/file"), Some(12));
        assert_eq!(super::media_id("/api/v1/media/0/file"), None);
        assert_eq!(super::media_id("/api/v1/media/../file"), None);
        assert_eq!(super::media_id("/api/v1/media/12/file/extra"), None);
        assert_eq!(super::media_id("/api/v1/media/%2e%2e/file"), None);
        assert_eq!(super::media_id("/api/media/12/file"), None);

        assert!(matches!(
            super::resolve_range(None, 10),
            super::ResolvedRange::Full
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=0-4"), 10),
            super::ResolvedRange::Span { start: 0, end: 4 }
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=0-"), 10),
            super::ResolvedRange::Span { start: 0, end: 9 }
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=0-99"), 10),
            super::ResolvedRange::Span { start: 0, end: 9 }
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=-2"), 10),
            super::ResolvedRange::Span { start: 8, end: 9 }
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=10-10"), 10),
            super::ResolvedRange::Unsatisfiable
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=0-1,2-3"), 10),
            super::ResolvedRange::Unsatisfiable
        ));
        assert!(matches!(
            super::resolve_range(Some("bytes=4-2"), 10),
            super::ResolvedRange::Unsatisfiable
        ));
        assert!(matches!(
            super::resolve_range(Some("items=0-1"), 10),
            super::ResolvedRange::Unsatisfiable
        ));
    }
}
