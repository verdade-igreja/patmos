//! Operator control for the phone remote: the header popup, pairing, and publishing.
//!
//! The server thread only touches [`OperatorHost`]. Playback commands stay on the operator
//! thread and go through the same functions as keys and clicks, always on the output.

use patmos_kit::Theme;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui;
use patmos_core::{Clear, Command, Position, RemoteBlock, RemoteKind, Row, Song, Timing};
use patmos_core::{RemoteMedia, RemoteMediaKind};
use patmos_library::{
    EventId, ItemId, Library, MediaId, Remote, RemoteId, RemoteScope, RunItem, SongId,
};
use patmos_remote::{
    Authenticated, DEFAULT_PORT, PairError, Pairing, RemoteCommand, RemoteFile, RemoteHost,
    RemoteServer, RemoteSong, ServerOptions, StartError, TokenScope, media_content_type, new_token,
    token_hash,
};
use qrcode::QrCode;

use super::remote::{
    Broadcaster, ItemSummary, LiveView, VideoSample, VideoStamp, VideoStatus, next_revision,
    remote_state, video_anchor,
};
use super::shared::with_shared;
use super::{PatmosApp, keys, lock_library, view};

const SETTING_ENABLED: &str = "remote_enabled";
const SETTING_PORT: &str = "remote_port";
const SONG_LIMIT: usize = 50;
const CONNECTED_SECS: i64 = 6;
const PUBLISH_INTERVAL: Duration = Duration::from_millis(50);
const QR_TARGET: usize = 280;
/// How long the Celular page keeps saying who joined.
const JOINED_SHOWN: Duration = Duration::from_secs(60);
/// How often a phone's "last seen" is written to the library. The live count of phones
/// comes from memory, so this only keeps the date shown after a restart.
const TOUCH_EVERY_SECS: i64 = 5 * 60;
/// How long the song list a phone searches may be old. Each request then filters this
/// copy without taking the library lock.
const SONGS_TTL: Duration = Duration::from_secs(10);

/// How long to wait before another snapshot may be sent. `None` means send now.
fn publish_delay(last_sent: Option<Instant>, now: Instant) -> Option<Duration> {
    let sent = last_sent?;
    let elapsed = now.saturating_duration_since(sent);
    if elapsed >= PUBLISH_INTERVAL {
        None
    } else {
        Some(PUBLISH_INTERVAL - elapsed)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// The block for a screen: recording first, then a centre editor, then the floating panels.
fn classify_block(floating: view::Floating, recording: bool, centre_editor: bool) -> RemoteBlock {
    if recording {
        return RemoteBlock::Recording;
    }
    if centre_editor {
        return RemoteBlock::Editing;
    }
    floating.remote_block()
}

fn empty_state() -> patmos_core::RemoteState {
    patmos_core::RemoteState {
        event_name: String::new(),
        run_order: Vec::new(),
        live: None,
        preview_mode: false,
        revision: 0,
        blocked: patmos_core::RemoteBlock::None,
    }
}

/// When a remote last made a request, and when that was last written to the library.
#[derive(Clone, Copy)]
struct Seen {
    scope: RemoteScope,
    at: i64,
    stored: i64,
}

/// App side of [`RemoteHost`]. Pairing codes live here; tokens live in the library.
struct OperatorHost {
    library: Arc<Mutex<Library>>,
    pairing: Mutex<Pairing>,
    picture: Mutex<patmos_core::RemoteState>,
    ctx: Mutex<Option<egui::Context>>,
    /// Last request of each remote, in unix seconds. The operator reads this every frame
    /// for the count of phones, so it never queries the library for it.
    seen: Mutex<HashMap<RemoteId, Seen>>,
    /// The song list the phones search, and when it was read.
    songs: Mutex<Option<(Instant, Arc<patmos_library::SongIndex>)>>,
    /// How many times the song list was read from the library (for tests).
    song_reads: AtomicUsize,
    /// The last phone that paired, and when.
    joined: Mutex<Option<(String, Instant)>>,
}

impl OperatorHost {
    fn new(library: Arc<Mutex<Library>>) -> Self {
        Self {
            library,
            pairing: Mutex::new(Pairing::new()),
            picture: Mutex::new(empty_state()),
            ctx: Mutex::new(None),
            seen: Mutex::new(HashMap::new()),
            songs: Mutex::new(None),
            song_reads: AtomicUsize::new(0),
            joined: Mutex::new(None),
        }
    }

    /// Checks the token against the library every time, so a revoked remote is refused at
    /// once, but writes "last seen" at most once per [`TOUCH_EVERY_SECS`].
    fn authenticate_at(&self, token_hash: &str, now: i64) -> Option<Authenticated> {
        let mut library = lock_library(&self.library);
        let (id, scope) = match library.remote_auth(token_hash) {
            Ok(Some(found)) => found,
            Ok(None) => return None,
            Err(err) => {
                log::warn!("remote authenticate: {err}");
                return None;
            }
        };
        let mut seen = lock(&self.seen);
        let stored = seen
            .get(&id)
            .map(|known| known.stored)
            .filter(|stored| now.saturating_sub(*stored) < TOUCH_EVERY_SECS);
        let stored = match stored {
            Some(stored) => stored,
            None => {
                if let Err(err) = library.touch_remote(id, now) {
                    log::warn!("remote last seen: {err}");
                    return None;
                }
                now
            }
        };
        drop(library);
        seen.insert(
            id,
            Seen {
                scope,
                at: now,
                stored,
            },
        );
        Some(Authenticated {
            id: id.0,
            scope: match scope {
                RemoteScope::Control => TokenScope::Control,
                RemoteScope::Read => TokenScope::Read,
            },
        })
    }

    /// Phones (control remotes) that made a request in the last [`CONNECTED_SECS`].
    fn connected_at(&self, now: i64) -> usize {
        lock(&self.seen)
            .values()
            .filter(|seen| {
                seen.scope == RemoteScope::Control && now.saturating_sub(seen.at) <= CONNECTED_SECS
            })
            .count()
    }

    /// This remote's last request, if it made one since the app started.
    fn last_seen(&self, id: RemoteId) -> Option<i64> {
        lock(&self.seen).get(&id).map(|seen| seen.at)
    }

    fn forget(&self, id: RemoteId) {
        lock(&self.seen).remove(&id);
    }

    /// The songs with their lyrics, read from the library at most once per [`SONGS_TTL`]. This
    /// runs on the server's thread; only the lyrics that changed are folded again.
    fn song_list(&self, now: Instant) -> Option<Arc<patmos_library::SongIndex>> {
        let mut cached = lock(&self.songs);
        if let Some((read, list)) = cached.as_ref()
            && now.saturating_duration_since(*read) < SONGS_TTL
        {
            return Some(Arc::clone(list));
        }
        self.song_reads.fetch_add(1, Ordering::Relaxed);
        let summaries = lock_library(&self.library).summaries();
        let read = summaries.and_then(|summaries| {
            let before = cached.as_ref().map(|(_, list)| list.as_ref());
            patmos_library::SongIndex::new(&summaries, before).read_lyrics(&self.library)
        });
        let index = match read {
            Ok(index) => Arc::new(index),
            Err(err) => {
                log::warn!("remote songs: {err}");
                return None;
            }
        };
        *cached = Some((now, Arc::clone(&index)));
        Some(index)
    }

    fn songs_at(&self, query: &str, now: Instant) -> Vec<RemoteSong> {
        let Some(index) = self.song_list(now) else {
            return Vec::new();
        };
        index
            .search(query)
            .into_iter()
            .take(SONG_LIMIT)
            .filter_map(|hit| {
                let summary = index.song(hit.at)?;
                Some(RemoteSong {
                    id: summary.id.0,
                    title: summary.title.clone(),
                    artist: summary.artist.clone(),
                    has_lyrics: summary.has_lyrics,
                    line: hit
                        .by_lyrics
                        .then(|| index.line(hit.at, query))
                        .flatten()
                        .map(|line| line.text),
                })
            })
            .collect()
    }

    fn bind_context(&self, ctx: egui::Context) {
        *lock(&self.ctx) = Some(ctx);
    }

    fn set_state(&self, state: patmos_core::RemoteState) {
        *lock(&self.picture) = state;
    }

    fn issue_code(&self) -> String {
        self.issue_at(unix_ms())
    }

    fn issue_at(&self, now_ms: u64) -> String {
        lock(&self.pairing).issue(now_ms)
    }

    fn pair_at(&self, code: &str, name: &str, now_ms: u64) -> Result<String, PairError> {
        let token = lock(&self.pairing).pair(code, name, now_ms)?;
        let hash = token_hash(&token);
        let stored = lock_library(&self.library).add_remote(name, &hash);
        if let Err(err) = stored {
            log::error!("remote pair was not stored: {err}");
            return Err(PairError::InvalidCode);
        }
        *lock(&self.joined) = Some((name.to_owned(), Instant::now()));
        Ok(token)
    }

    fn code_live(&self, code: &str) -> bool {
        lock(&self.pairing).is_live(code, unix_ms())
    }

    /// The phone that paired within [`JOINED_SHOWN`].
    fn joined(&self, now: Instant) -> Option<String> {
        lock(&self.joined)
            .as_ref()
            .filter(|(_, at)| now.saturating_duration_since(*at) < JOINED_SHOWN)
            .map(|(name, _)| name.clone())
    }
}

impl RemoteHost for OperatorHost {
    fn authenticate(&self, token_hash: &str) -> Option<Authenticated> {
        self.authenticate_at(token_hash, unix_secs())
    }

    fn media_file(&self, id: i64) -> Option<RemoteFile> {
        let library = lock_library(&self.library);
        let media = match library.get_media(MediaId(id)) {
            Ok(media) => media,
            Err(patmos_library::LibraryError::NotFound) => return None,
            Err(err) => {
                log::warn!("remote media {id}: {err}");
                return None;
            }
        };
        let path = library.media_file(media.id).ok().flatten()?;
        Some(RemoteFile {
            path,
            content_type: media_content_type(&media.name).to_owned(),
        })
    }

    fn pair(&self, code: &str, name: &str) -> Result<String, PairError> {
        self.pair_at(code, name, unix_ms())
    }

    fn songs(&self, query: &str) -> Vec<RemoteSong> {
        self.songs_at(query, Instant::now())
    }

    fn state(&self) -> patmos_core::RemoteState {
        lock(&self.picture).clone()
    }

    fn wake(&self) {
        if let Some(ctx) = lock(&self.ctx).as_ref() {
            ctx.request_repaint();
        }
    }
}

/// Operator-side remote: the listener, the current code, and the last snapshot sent.
pub(in crate::app) struct RemoteDesk {
    server: Option<RemoteServer>,
    /// The thread stopping the last server. Stopping joins its threads and waits for the
    /// port to close (200 ms or more), so it runs here and not on the UI thread.
    stopping: Option<std::thread::JoinHandle<()>>,
    commands: Option<Receiver<RemoteCommand>>,
    broadcaster: Broadcaster,
    host: Arc<OperatorHost>,
    published: Option<patmos_core::RemoteState>,
    last_sent: Option<Instant>,
    pub(in crate::app) dirty: bool,
    booted: bool,
    enabled: bool,
    port: u16,
    code: Option<String>,
    chosen_ip: Option<Ipv4Addr>,
    /// "Não funcionou?" is open on the Celular page.
    help: bool,
    /// "Outro endereço" is open on the OBS page.
    obs_other: bool,
    qr_url: Option<String>,
    qr: Option<egui::TextureHandle>,
    paired: Vec<Remote>,
    stamp: Option<RemoteStamp>,
    /// Plain OBS token from the link generated in this session. A restart keeps the row
    /// and drops this, because only the hash is stored.
    obs_token: Option<String>,
    obs_id: Option<RemoteId>,
}

impl RemoteDesk {
    /// Read-token URL of one media file, on the address the panel is showing.
    ///
    /// `None` when this session has not generated the OBS link, or when the machine has
    /// no private IPv4. The path stays inside the API; the file path is not in it.
    pub(in crate::app) fn obs_media_url(&self, id: MediaId) -> Option<String> {
        let token = self.obs_token.as_deref()?;
        let ip = shown_address(self.chosen_ip, default_route_ip(), &lan_candidates())?;
        Some(format!(
            "http://{ip}:{port}/api/v1/media/{media}/file?t={token}",
            port = self.port,
            media = id.0,
        ))
    }
}

impl RemoteDesk {
    pub(in crate::app) fn new(library: Arc<Mutex<Library>>) -> Self {
        Self {
            server: None,
            stopping: None,
            commands: None,
            broadcaster: Broadcaster::new(),
            host: Arc::new(OperatorHost::new(library)),
            published: None,
            last_sent: None,
            dirty: false,
            booted: false,
            enabled: false,
            port: DEFAULT_PORT,
            code: None,
            chosen_ip: None,
            help: false,
            obs_other: false,
            qr_url: None,
            qr: None,
            paired: Vec::new(),
            stamp: None,
            obs_token: None,
            obs_id: None,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(in crate::app) struct RemoteStamp {
    event: EventId,
    event_name: String,
    rows: Vec<StampRow>,
    live: Option<ItemId>,
    live_song: Option<Song>,
    position: Option<Position>,
    clear: Clear,
    playback_rows: Vec<Row>,
    auto: bool,
    preview: bool,
    timing: Timing,
    /// Live video playhead. Absent when a song is live or nothing is.
    /// The anchor stays still while the file is playing, so the clock is not a stream.
    video: Option<VideoStamp>,
    /// What the centre blocks for phones. A change publishes at once.
    blocked: RemoteBlock,
}

#[derive(Clone, PartialEq, Eq)]
struct StampRow {
    id: ItemId,
    kind: RemoteKind,
    title: String,
    artist: String,
    song: Option<SongId>,
    arrangement: Option<Vec<patmos_core::Step>>,
}

fn saved_remote(library: &Library) -> (bool, u16) {
    let enabled = library.setting(SETTING_ENABLED).ok().flatten().as_deref() == Some("1");
    let port = library
        .setting(SETTING_PORT)
        .ok()
        .flatten()
        .and_then(|text| text.parse::<u16>().ok())
        .filter(|port| *port > 0)
        .unwrap_or(DEFAULT_PORT);
    (enabled, port)
}

/// Commands that still mean something while a video is on the output.
fn applies_to_live_video(command: &RemoteCommand) -> bool {
    matches!(
        command,
        RemoteCommand::Black
            | RemoteCommand::PlayPause
            | RemoteCommand::GoLive { .. }
            | RemoteCommand::AddSong { .. }
            | RemoteCommand::StopAnnouncements
    )
}

fn remote_command_name(command: &RemoteCommand) -> &'static str {
    match command {
        RemoteCommand::Next => "next",
        RemoteCommand::Previous => "previous",
        RemoteCommand::Goto { .. } => "goto",
        RemoteCommand::Section { .. } => "section",
        RemoteCommand::Black => "black",
        RemoteCommand::ClearText => "clear_text",
        RemoteCommand::ClearBackground => "clear_background",
        RemoteCommand::AutoToggle => "auto_toggle",
        RemoteCommand::AddSong { .. } => "add_song",
        RemoteCommand::GoLive { .. } => "go_live",
        RemoteCommand::PlayPause => "play_pause",
        RemoteCommand::StopAnnouncements => "stop_announcements",
    }
}

/// First private IPv4s from `if-addrs`: 10/8, 172.16/12, 192.168/16.
/// Loopback and link-local are left out. Order is the order the OS returned.
fn lan_candidates() -> Vec<Ipv4Addr> {
    let Ok(interfaces) = if_addrs::get_if_addrs() else {
        return Vec::new();
    };
    lan_ipv4s(
        interfaces
            .into_iter()
            .filter_map(|interface| match interface.addr {
                if_addrs::IfAddr::V4(addr) => Some(IpAddr::V4(addr.ip)),
                if_addrs::IfAddr::V6(_) => None,
            }),
    )
}

fn lan_ipv4s(addrs: impl IntoIterator<Item = IpAddr>) -> Vec<Ipv4Addr> {
    let mut found = Vec::new();
    for addr in addrs {
        let IpAddr::V4(ip) = addr else {
            continue;
        };
        if is_lan_ipv4(ip) && !found.contains(&ip) {
            found.push(ip);
        }
    }
    found
}

fn is_lan_ipv4(ip: Ipv4Addr) -> bool {
    if ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() {
        return false;
    }
    let [first, second, _, _] = ip.octets();
    match first {
        10 => true,
        172 => (16..32).contains(&second),
        192 => second == 168,
        _ => false,
    }
}

/// The address this computer would use to reach the internet, which is the one of the
/// default route. Connecting a UDP socket picks the route and sends nothing.
fn default_route_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 80)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

/// The address Patmos offers: the one the operator chose, else the default route's, else the
/// first. Only an address of this network counts.
fn shown_address(
    chosen: Option<Ipv4Addr>,
    route: Option<Ipv4Addr>,
    candidates: &[Ipv4Addr],
) -> Option<Ipv4Addr> {
    let listed = |ip: &Ipv4Addr| candidates.contains(ip);
    chosen
        .filter(listed)
        .or_else(|| route.filter(listed))
        .or_else(|| candidates.first().copied())
}

fn remote_url(ip: Ipv4Addr, port: u16, code: &str) -> String {
    format!("http://{ip}:{port}/?pair={code}")
}

/// One Browser Source page: the address Patmos picked, then the others that open it.
#[derive(Debug, PartialEq, Eq)]
struct ObsPage {
    /// Fluent id for the page name, shown before its address.
    label: &'static str,
    url: String,
    others: Vec<String>,
}

/// Lyrics, then the media page. The address is the picked one, or the computer name when
/// there is none; the name and the rest of the addresses are the others.
fn obs_link_urls(
    computer: Option<&str>,
    ip: Option<Ipv4Addr>,
    candidates: &[Ipv4Addr],
    port: u16,
    token: &str,
) -> Vec<ObsPage> {
    let name = computer.map(str::trim).filter(|name| host_ok(name));
    let hosts: Vec<String> = ip
        .map(|ip| ip.to_string())
        .into_iter()
        .chain(name.map(str::to_owned))
        .chain(
            candidates
                .iter()
                .filter(|other| Some(**other) != ip)
                .map(ToString::to_string),
        )
        .collect();
    [("/obs/lyrics", "obs-lyrics"), ("/obs/media", "obs-media")]
        .into_iter()
        .filter_map(|(path, label)| {
            let mut urls = hosts
                .iter()
                .map(|host| format!("http://{host}:{port}{path}?t={token}"));
            Some(ObsPage {
                label,
                url: urls.next()?,
                others: urls.collect(),
            })
        })
        .collect()
}

fn computer_name() -> Option<String> {
    let raw = hostname_raw()?;
    let name = raw.trim().trim_matches('\0');
    host_ok(name).then(|| name.to_owned())
}

fn hostname_raw() -> Option<String> {
    #[cfg(windows)]
    {
        std::env::var("COMPUTERNAME").ok()
    }
    #[cfg(target_os = "macos")]
    {
        // No `/proc`, and shells do not export `HOSTNAME`. Run once: this is called while
        // painting.
        static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        NAME.get_or_init(|| {
            let output = std::process::Command::new("/bin/hostname").output().ok()?;
            output
                .status
                .success()
                .then(|| String::from_utf8(output.stdout).ok())?
        })
        .clone()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        std::fs::read_to_string("/proc/sys/kernel/hostname")
            .ok()
            .or_else(|| std::env::var("HOSTNAME").ok())
    }
}

fn host_ok(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 253
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        && !name.starts_with('-')
        && !name.starts_with('.')
        && !name.ends_with('-')
        && !name.ends_with('.')
        && !name.contains("..")
}

/// `dark` is the colour of the dark modules; the quiet zone and light modules stay white.
pub(in crate::app) fn qr_image(url: &str, dark: egui::Color32) -> Option<egui::ColorImage> {
    let code = QrCode::new(url.as_bytes()).ok()?;
    let modules = code.width();
    let quiet = 4;
    let span = modules + quiet * 2;
    let scale = (QR_TARGET / span).clamp(4, 10);
    let side = span * scale;
    let mut pixels = vec![egui::Color32::WHITE; side * side];
    for y in 0..modules {
        for x in 0..modules {
            if code[(x, y)] != qrcode::Color::Dark {
                continue;
            }
            let origin_x = (x + quiet) * scale;
            let origin_y = (y + quiet) * scale;
            for dy in 0..scale {
                let row = (origin_y + dy) * side;
                for dx in 0..scale {
                    pixels[row + origin_x + dx] = dark;
                }
            }
        }
    }
    Some(egui::ColorImage::new([side, side], pixels))
}

fn last_seen_text(tr: &crate::i18n::Tr, seen: Option<i64>, now: i64) -> String {
    let Some(seen) = seen else {
        return tr.t("remote-seen-never");
    };
    let age = now.saturating_sub(seen).max(0);
    if age < 60 {
        return tr.t_args("remote-seen-seconds", &[("n", age.to_string())]);
    }
    if age < 3600 {
        return tr.t_args("remote-seen-minutes", &[("n", (age / 60).to_string())]);
    }
    tr.t_args("remote-seen-hours", &[("n", (age / 3600).to_string())])
}

impl PatmosApp {
    pub(in crate::app) fn boot_remote(&mut self, ctx: &egui::Context) {
        if self.remote.booted {
            return;
        }
        self.remote.booted = true;
        self.remote.host.bind_context(ctx.clone());
        let (enabled, port) = {
            let library = lock_library(&self.library);
            saved_remote(&library)
        };
        self.remote.port = port;
        if enabled {
            self.turn_remote_on(ctx);
        }
        self.remote.stamp = Some(self.remote_stamp());
    }

    pub(in crate::app) fn drain_remote_commands(&mut self, ctx: &egui::Context) {
        let mut pending = Vec::new();
        if let Some(commands) = self.remote.commands.as_ref() {
            while let Ok(command) = commands.try_recv() {
                pending.push(command);
            }
        }
        for command in pending {
            self.apply_remote_command(command, ctx);
        }
    }

    pub(in crate::app) fn sync_remote(&mut self, ctx: &egui::Context) {
        self.drain_remote_commands(ctx);
        let command = with_shared(&self.shared, |shared| {
            let dirty = shared.remote_dirty;
            shared.remote_dirty = false;
            dirty
        });
        let stamp = self.remote_stamp();
        if command || self.remote.stamp.as_ref() != Some(&stamp) {
            self.remote.dirty = true;
        }
        self.remote.stamp = Some(stamp);
        self.flush_remote(ctx);
        if self.remote.enabled {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    fn refresh_obs(&mut self) {
        match lock_library(&self.library).obs_link() {
            Ok(Some(link)) => {
                if self.remote.obs_id != Some(link.id) {
                    self.remote.obs_token = None;
                    self.remote.obs_id = Some(link.id);
                }
            }
            Ok(None) => {
                self.remote.obs_id = None;
                self.remote.obs_token = None;
            }
            Err(err) => log::warn!("obs link: {err}"),
        }
    }

    fn generate_obs_link(&mut self) {
        let token = new_token();
        let hash = token_hash(&token);
        match lock_library(&self.library).replace_obs_link(&hash) {
            Ok(id) => {
                log::info!("obs link replaced");
                self.remote.obs_token = Some(token);
                self.remote.obs_id = Some(id);
            }
            Err(err) => self.notice = Some(super::library_notice(&self.tr, &err)),
        }
    }

    fn ensure_qr(&mut self, ctx: &egui::Context, url: &str) {
        if self.remote.qr_url.as_deref() == Some(url) {
            return;
        }
        self.remote.qr = qr_image(url, Theme::of(ctx).surface.bg).map(|image| {
            ctx.load_texture("patmos-remote-qr", image, egui::TextureOptions::NEAREST)
        });
        self.remote.qr_url = Some(url.to_owned());
    }

    fn turn_remote_on(&mut self, ctx: &egui::Context) {
        if self.remote.server.is_some() {
            return;
        }
        self.remote.enabled = true;
        self.write_setting(SETTING_ENABLED, "1");
        if let Err(err) = self.start_server() {
            self.remote.enabled = false;
            self.write_setting(SETTING_ENABLED, "0");
            log::error!("remote failed to start: {err}");
            self.notice = Some({
                log::warn!("remote: {err}");
                self.tr.t("remote-bind-failed")
            });
            return;
        }
        self.remote.dirty = true;
        self.flush_remote(ctx);
        self.replace_remote_code();
    }

    fn turn_remote_off(&mut self) {
        self.stop_server();
        self.remote.enabled = false;
        self.remote.code = None;
        self.remote.qr = None;
        self.remote.qr_url = None;
        self.remote.help = false;
        *lock(&self.remote.host.joined) = None;
        self.write_setting(SETTING_ENABLED, "0");
    }

    fn start_server(&mut self) -> Result<(), StartError> {
        // A quick off-then-on waits for the old server to let go of the port, so the new one
        // binds the same port and not the fallback. Only that rare case waits.
        if let Some(stopping) = self.remote.stopping.take() {
            let _ = stopping.join();
        }
        let events = self.remote.broadcaster.subscribe();
        let (sender, receiver) = mpsc::channel();
        let host = Arc::clone(&self.remote.host);
        let host: Arc<dyn RemoteHost> = host;
        let server = RemoteServer::start(
            host,
            events,
            sender,
            ServerOptions::production(self.remote.port).with_language(self.tr.lang()),
        )?;
        let port = server.local_addr().port();
        log::info!("remote listening {port}");
        self.remote.port = port;
        // The port that actually bound is the one the next start asks for, so a fallback
        // (7172 when 7171 was busy) stays put.
        self.write_setting(SETTING_PORT, &port.to_string());
        self.remote.commands = Some(receiver);
        self.remote.server = Some(server);
        Ok(())
    }

    fn stop_server(&mut self) {
        if let Some(server) = self.remote.server.take() {
            let stopping = std::thread::Builder::new()
                .name("patmos-remote-stop".into())
                .spawn(move || server.stop());
            match stopping {
                Ok(handle) => self.remote.stopping = Some(handle),
                Err(err) => log::warn!("remote stop thread failed to start: {err}"),
            }
        }
        self.remote.commands = None;
    }

    fn replace_remote_code(&mut self) {
        let code = self.remote.host.issue_code();
        // The code is a credential for one pairing: it goes to the page, never to the log.
        log::info!("remote pair code issued");
        self.remote.code = Some(code);
        self.remote.qr = None;
        self.remote.qr_url = None;
    }

    pub(super) fn write_setting(&mut self, key: &str, value: &str) {
        if let Err(err) = lock_library(&self.library).set_setting(key, value) {
            self.notice = Some(super::library_notice(&self.tr, &err));
        }
    }

    fn refresh_paired(&mut self) {
        match lock_library(&self.library).remotes() {
            Ok(remotes) => {
                self.remote.paired = remotes
                    .into_iter()
                    .filter(|remote| remote.scope == RemoteScope::Control)
                    .collect();
            }
            Err(err) => log::warn!("remote list: {err}"),
        }
    }

    fn connected_count(&self) -> usize {
        self.remote.host.connected_at(unix_secs())
    }

    fn revoke_paired(&mut self, id: RemoteId) {
        if let Err(err) = lock_library(&self.library).revoke_remote(id) {
            self.notice = Some(super::library_notice(&self.tr, &err));
            return;
        }
        self.remote.paired.retain(|remote| remote.id != id);
        self.remote.host.forget(id);
    }

    pub(in crate::app) fn apply_remote_command(
        &mut self,
        command: RemoteCommand,
        ctx: &egui::Context,
    ) {
        self.sync_frozen_mark();
        // The published state can be 50 ms old: the centre may have become busy after the phone
        // checked. Dropped silently, before the log line.
        if patmos_remote::refused_while_blocked(
            &command,
            self.remote_block(),
            self.live.map(|id| id.0),
        ) {
            return;
        }
        log::info!("remote command applied {}", remote_command_name(&command));
        self.remote.dirty = true;
        if self.output_is_video() && !applies_to_live_video(&command) {
            return;
        }
        match command {
            RemoteCommand::Next => {
                keys::apply_command(&self.shared, Command::Next, ctx, self.output_id);
            }
            RemoteCommand::Previous => {
                keys::apply_command(&self.shared, Command::Previous, ctx, self.output_id);
            }
            RemoteCommand::Goto { row } => {
                if let Ok(row) = usize::try_from(row) {
                    keys::apply_command(&self.shared, Command::GoTo(row), ctx, self.output_id);
                }
            }
            RemoteCommand::Section { section } => {
                if let Ok(section) = usize::try_from(section) {
                    keys::apply_command(
                        &self.shared,
                        Command::GoToSection(section),
                        ctx,
                        self.output_id,
                    );
                }
            }
            RemoteCommand::Black => {
                keys::apply_command(&self.shared, Command::ToggleBlack, ctx, self.output_id);
            }
            RemoteCommand::ClearText => {
                keys::apply_command(&self.shared, Command::ToggleClearText, ctx, self.output_id);
            }
            RemoteCommand::ClearBackground => {
                keys::apply_command(
                    &self.shared,
                    Command::ToggleClearBackground,
                    ctx,
                    self.output_id,
                );
            }
            RemoteCommand::AutoToggle => self.toggle_auto_at(ctx, Instant::now()),
            RemoteCommand::AddSong { song } => {
                self.append_song(SongId(song));
            }
            RemoteCommand::PlayPause => {
                super::live_video::push_video_command(
                    &self.shared,
                    super::live::VideoCommand::PlayPause,
                );
                ctx.request_repaint();
                ctx.request_repaint_of(self.output_id);
            }
            RemoteCommand::StopAnnouncements => self.stop_announcements(ctx),
            RemoteCommand::GoLive { item, row } => {
                let id = ItemId(item);
                if self.video_item(id).is_some() {
                    if self.live == Some(id) && self.remote_block() != RemoteBlock::None {
                        // A move inside a live video: it has no row, and a re-send would select
                        // it and drop an open slide edit.
                        return;
                    }
                    // A video has no row. `go_live` opens it from the start.
                    self.go_live(id, 0, ctx);
                } else if self.items.iter().any(|item| item.id() == id)
                    && let Ok(row) = usize::try_from(row)
                {
                    // A song uses the row. A deck uses it as the image index.
                    self.go_live(id, row, ctx);
                }
            }
        }
    }

    fn output_is_video(&self) -> bool {
        with_shared(&self.shared, |shared| {
            matches!(shared.live, Some(super::live::Live::Video { .. }))
        })
    }

    fn flush_remote(&mut self, ctx: &egui::Context) {
        if !self.remote.dirty {
            return;
        }
        let now = Instant::now();
        if let Some(wait) = publish_delay(self.remote.last_sent, now) {
            ctx.request_repaint_after(wait);
            return;
        }
        let hint = self
            .remote
            .published
            .as_ref()
            .map(|state| state.revision)
            .unwrap_or(1);
        let mut candidate = self.build_remote_state(hint);
        candidate.revision = next_revision(self.remote.published.as_ref(), &candidate);
        self.remote.broadcaster.send(&candidate);
        self.remote.host.set_state(candidate.clone());
        self.remote.published = Some(candidate);
        self.remote.last_sent = Some(now);
        self.remote.dirty = false;
    }

    pub(in crate::app) fn build_remote_state(&self, revision: u64) -> patmos_core::RemoteState {
        let items = self.run_order_summaries();
        let event = self.event.clone();
        let preview = self.preview_mode;
        let timing = self.live_timing.clone();
        let song = self.live_song.clone();
        let song_item = self.live.and_then(|id| self.song_item(id).cloned());
        // A live image is a deck of one image on the output, so the phone sees it as one.
        let deck_item = self.live.and_then(|id| self.deck_or_image(id));
        let deck_names = deck_item.as_ref().map(|deck| self.deck_image_names(deck));
        let deck_images = deck_item
            .as_ref()
            .map(|deck| {
                deck.images
                    .iter()
                    .map(|id| self.remote_media(*id))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let video_media = self.live.and_then(|id| {
            self.items.iter().find_map(|row| match row {
                RunItem::Video(video) if video.id == id => self.remote_media(video.media),
                _ => None,
            })
        });
        // The handle is read outside the shared lock. `remote_state` only copies what it needs.
        let video = self.video_for_remote();
        let blocked = self.remote_block();
        let mut state = with_shared(&self.shared, |shared| {
            let live = match &shared.live {
                Some(super::live::Live::Song(playback)) => match (&song_item, &song) {
                    (Some(item), Some(song)) => Some(LiveView::Song {
                        item,
                        song,
                        playback,
                    }),
                    _ => None,
                },
                Some(super::live::Live::Video { item, black, .. }) => video
                    .as_ref()
                    .filter(|(id, _, _)| id == item)
                    .map(|(_, title, status)| LiveView::Video {
                        item: *item,
                        title,
                        black: *black,
                        status: *status,
                        media: video_media.clone(),
                    }),
                Some(super::live::Live::Deck(playback)) => {
                    deck_item.as_ref().map(|deck| LiveView::Deck {
                        deck,
                        playback,
                        names: deck_names.as_deref().unwrap_or(&[]),
                        images: &deck_images,
                    })
                }
                Some(super::live::Live::Background { .. }) | None => None,
            };
            let auto = match live {
                Some(LiveView::Song { .. } | LiveView::Deck { .. }) => {
                    Some((&shared.auto, &timing))
                }
                _ => None,
            };
            remote_state(
                &event,
                &items,
                live,
                auto,
                Instant::now(),
                preview,
                revision,
            )
        });
        state.blocked = blocked;
        // The phone lists the run order, and this song is not in it: the title says so.
        if self.live.is_some_and(|id| id.outside_song().is_some())
            && let (Some(live), Some(title)) = (&mut state.live, self.live_title())
        {
            live.title = title;
        }
        state
    }

    /// What the operator's screen blocks for the phone.
    ///
    /// The rule: recording timings is `Recording`; an editor in the centre (the
    /// inline slide editor, a deck prompt, an item rename) or a sheet that edits library data
    /// is `Editing`; a page that does not edit (settings, the library panels, the background
    /// preview player) is `None`. The floating panels are classified by [`view::Floating::remote_block`], a `match`
    /// with no wildcard arm, so a new sheet or topic must be given a block to compile. The
    /// editor option fields (song editor, arrangement, text models) are not read: they live
    /// only while their sheet is open.
    pub(in crate::app) fn remote_block(&self) -> RemoteBlock {
        classify_block(
            self.floating,
            self.recording.is_some(),
            self.slide_edit.is_some()
                || self.deck_prompt.is_some()
                || self.name_prompt.is_some()
                || self
                    .page
                    .is_some_and(|page| page.remote_block() == RemoteBlock::Editing),
        )
    }

    /// Run order in position order, including video and deck rows.
    ///
    /// A song with no summary is left out, as before. The library lock is not taken: names come
    /// from the lists already loaded on the app.
    fn run_order_summaries(&self) -> Vec<(RunItem, ItemSummary)> {
        self.items
            .clone()
            .into_iter()
            .filter_map(|item| self.item_summary(&item).map(|summary| (item, summary)))
            .collect()
    }

    fn item_summary(&self, item: &RunItem) -> Option<ItemSummary> {
        match item {
            RunItem::Song(song) => {
                let summary = self
                    .summaries
                    .iter()
                    .find(|summary| summary.id == song.song)?;
                Some(ItemSummary {
                    title: summary.title.clone(),
                    artist: summary.artist.clone(),
                })
            }
            RunItem::Video(video) => {
                let title = self
                    .media
                    .iter()
                    .find(|media| media.id == video.media)
                    .map(|media| media.name.clone())
                    .unwrap_or_else(|| self.tr.t("run-item-video"));
                Some(ItemSummary {
                    title,
                    artist: String::new(),
                })
            }
            RunItem::Deck(deck) => {
                let title = if deck.name.is_empty() {
                    self.tr.t("run-item-deck")
                } else {
                    deck.name.clone()
                };
                Some(ItemSummary {
                    title,
                    artist: String::new(),
                })
            }
            RunItem::Image(image) => {
                let title = self
                    .media
                    .iter()
                    .find(|media| media.id == image.media)
                    .map(|media| media.name.clone())
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| self.tr.t("run-item-image"));
                Some(ItemSummary {
                    title,
                    artist: String::new(),
                })
            }
            RunItem::Section(section) => Some(ItemSummary {
                title: section.name.clone(),
                artist: String::new(),
            }),
            RunItem::Announcement(row) => Some(ItemSummary {
                title: self
                    .announce
                    .name_of(row.announcement)
                    .map(str::to_owned)
                    .unwrap_or_else(|| self.tr.t("run-item-announcement")),
                artist: String::new(),
            }),
        }
    }

    fn remote_media(&self, id: MediaId) -> Option<RemoteMedia> {
        let media = self.media.iter().find(|media| media.id == id)?;
        Some(RemoteMedia {
            id: media.id.0,
            kind: match media.kind {
                patmos_library::MediaKind::Image => RemoteMediaKind::Image,
                patmos_library::MediaKind::Video => RemoteMediaKind::Video,
            },
            name: media.name.clone(),
            sha256: media.sha256.clone(),
        })
    }

    /// Media names in deck order. A missing row keeps a short stand-in so goto still has a line.
    fn deck_image_names(&self, deck: &patmos_library::DeckItem) -> Vec<String> {
        deck.images
            .iter()
            .map(|id| {
                self.media
                    .iter()
                    .find(|media| media.id == *id)
                    .map(|media| media.name.clone())
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| self.tr.t("run-item-deck"))
            })
            .collect()
    }

    /// Title and playhead of the live video, if that is what is on the output.
    ///
    /// `playing` is the handle's pause flag inverted. Position and duration come from the handle
    /// when it is open; otherwise the item is paused at 0 and the duration is the probed one.
    fn video_for_remote(&self) -> Option<(ItemId, String, VideoStatus)> {
        let item = with_shared(&self.shared, |shared| match &shared.live {
            Some(super::live::Live::Video { item, .. }) => Some(*item),
            _ => None,
        })?;
        let row = self.items.iter().find(|row| row.id() == item).cloned();
        let title = row
            .and_then(|row| self.item_summary(&row))
            .map(|summary| summary.title)
            .unwrap_or_else(|| self.tr.t("run-item-video"));
        Some((item, title, self.live_video_status(item)))
    }

    fn live_video_status(&self, item: ItemId) -> VideoStatus {
        if let Some(transport) = self.live_videos.transport(item) {
            return VideoStatus {
                playing: !transport.paused,
                position_ms: transport.position_ms,
                duration_ms: transport.duration_ms,
            };
        }
        let duration_ms = self
            .video_item(item)
            .and_then(|video| self.media.iter().find(|media| media.id == video.media))
            .and_then(|media| media.duration_ms)
            .unwrap_or(0);
        VideoStatus {
            playing: false,
            position_ms: 0,
            duration_ms,
        }
    }

    fn video_stamp(&self) -> Option<VideoStamp> {
        let (item, ended) = with_shared(&self.shared, |shared| match &shared.live {
            Some(super::live::Live::Video { item, ended, .. }) => Some((*item, *ended)),
            _ => None,
        })?;
        let status = self.live_video_status(item);
        let now = VideoSample {
            item,
            playing: status.playing,
            ended,
            position_ms: status.position_ms,
            duration_ms: status.duration_ms,
        };
        let previous = self
            .remote
            .stamp
            .as_ref()
            .and_then(|stamp| stamp.video.as_ref());
        Some(video_anchor(previous, &now))
    }

    pub(in crate::app) fn remote_stamp(&self) -> RemoteStamp {
        let (position, clear, playback_rows, auto) = with_shared(&self.shared, |shared| {
            let running = shared.auto.is_running();
            match &shared.live {
                Some(super::live::Live::Song(playback)) => (
                    Some(playback.position()),
                    playback.clear(),
                    playback.rows().to_vec(),
                    running,
                ),
                Some(live) => (Some(live.position()), live.clear(), Vec::new(), running),
                None => (None, Clear::default(), Vec::new(), running),
            }
        });
        // Runs every frame while the remote is on: read the run order, do not copy it.
        let rows = self
            .items
            .iter()
            .filter_map(|item| self.stamp_row(item))
            .collect();
        RemoteStamp {
            event: self.event.id,
            event_name: self.event.name.clone(),
            rows,
            live: self.live,
            live_song: self.live_song.clone(),
            position,
            clear,
            playback_rows,
            auto,
            preview: self.preview_mode,
            timing: self.live_timing.clone(),
            video: self.video_stamp(),
            blocked: self.remote_block(),
        }
    }

    fn stamp_row(&self, item: &RunItem) -> Option<StampRow> {
        let summary = self.item_summary(item)?;
        let (kind, song) = match item {
            RunItem::Song(song) => (RemoteKind::Song, Some(song.song)),
            RunItem::Video(_) => (RemoteKind::Video, None),
            RunItem::Deck(_) => (RemoteKind::Deck, None),
            RunItem::Image(_) => (RemoteKind::Image, None),
            RunItem::Section(_) => (RemoteKind::Section, None),
            RunItem::Announcement(_) => (RemoteKind::Announcement, None),
        };
        Some(StampRow {
            id: item.id(),
            kind,
            title: summary.title,
            artist: summary.artist,
            song,
            arrangement: item.as_song().and_then(|song| song.arrangement.clone()),
        })
    }
}

/// Settings pages and marks. The drawing is in `view/settings.rs`; these only
/// gather what it shows and apply what it asks for.
impl PatmosApp {
    /// The phone remote's mark in the Configurações menu: `Some(phones seen in the last 6 s)`
    /// while the remote is on.
    pub(in crate::app) fn phone_mark(&mut self) -> Option<usize> {
        if !self.remote.enabled {
            return None;
        }
        // Read every frame for the menu bar: memory only, no library query.
        Some(self.connected_count())
    }

    pub(in crate::app) fn phone_page(&mut self, ctx: &egui::Context) -> view::PhoneIn {
        self.refresh_paired();
        let seen = self.connected_count();
        let on = self.remote.enabled;
        let candidates = lan_candidates();
        let address = shown_address(self.remote.chosen_ip, default_route_ip(), &candidates);
        let port = self.remote.port;
        // A code pairs one phone and lasts a few minutes: the page always shows a live one.
        if on
            && !self
                .remote
                .code
                .as_deref()
                .is_some_and(|code| self.remote.host.code_live(code))
        {
            self.replace_remote_code();
        }
        let pairing_url = match (on, address, self.remote.code.clone()) {
            (true, Some(ip), Some(code)) => Some(remote_url(ip, port, &code)),
            _ => None,
        };
        if let Some(url) = &pairing_url {
            self.ensure_qr(ctx, url);
        }
        let now = unix_secs();
        view::PhoneIn {
            on,
            status: view::phone_status(&self.tr, on, seen),
            pairing_url,
            qr: self.remote.qr.clone(),
            addresses: candidates.iter().map(ToString::to_string).collect(),
            chosen: address.and_then(|ip| candidates.iter().position(|other| *other == ip)),
            no_address: candidates
                .is_empty()
                .then(|| self.tr.t("remote-no-network")),
            help: self.remote.help,
            joined: self
                .remote
                .host
                .joined(Instant::now())
                .map(|name| self.tr.t_args("remote-joined", &[("name", name)])),
            paired: self
                .remote
                .paired
                .iter()
                .map(|remote| {
                    let seen = self.remote.host.last_seen(remote.id);
                    let connected = seen.is_some_and(|at| now.saturating_sub(at) <= CONNECTED_SECS);
                    view::PairedPhone {
                        id: remote.id.0,
                        name: remote.name.clone(),
                        seen: if connected {
                            self.tr.t("remote-connected")
                        } else {
                            last_seen_text(&self.tr, remote.last_seen.max(seen), now)
                        },
                    }
                })
                .collect(),
        }
    }

    /// What the OBS page shows about the browser-source links.
    pub(in crate::app) fn obs_links_page(&mut self) -> view::ObsLinks {
        self.refresh_obs();
        let remote_on = self.remote.enabled;
        let has_link = self.remote.obs_id.is_some();
        let mut links = view::ObsLinks {
            remote_on,
            has_link,
            pages: Vec::new(),
            keep_note: false,
            no_address: None,
            other: self.remote.obs_other,
        };
        if !remote_on {
            return links;
        }
        let Some(token) = self.remote.obs_token.clone() else {
            links.keep_note = has_link;
            return links;
        };
        let candidates = lan_candidates();
        let address = shown_address(self.remote.chosen_ip, default_route_ip(), &candidates);
        let pages = obs_link_urls(
            computer_name().as_deref(),
            address,
            &candidates,
            self.remote.port,
            &token,
        );
        if pages.is_empty() {
            links.no_address = Some(
                self.tr
                    .t_args("remote-no-lan", &[("port", self.remote.port.to_string())]),
            );
        }
        links.pages = pages
            .into_iter()
            .map(|page| view::LinkPage {
                label: self.tr.t(page.label),
                url: page.url,
                others: page.others,
            })
            .collect();
        links
    }

    /// Applies an intent of the Celular page or of the OBS links. Returns whether it was one.
    pub(in crate::app) fn remote_intent(
        &mut self,
        ctx: &egui::Context,
        intent: &view::SettingsIntent,
    ) -> bool {
        use view::SettingsIntent as Intent;
        match intent {
            Intent::PhoneSwitch(true) | Intent::ObsRemoteOn => self.turn_remote_on(ctx),
            Intent::PhoneSwitch(false) => self.turn_remote_off(),
            Intent::PhoneHelp => self.remote.help = !self.remote.help,
            Intent::PhoneAddress(index) => {
                self.remote.chosen_ip = lan_candidates().get(*index).copied();
            }
            Intent::PhoneRevoke(id) => self.revoke_paired(RemoteId(*id)),
            Intent::ObsLink => self.generate_obs_link(),
            Intent::ObsOtherAddress => self.remote.obs_other = !self.remote.obs_other,
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;
    use std::time::{Duration, Instant};

    use patmos_core::{Section, Song, Step};
    use patmos_library::Library;
    use patmos_remote::{CODE_TTL, PairError, RemoteHost, TokenScope, token_hash};

    use eframe::egui;

    use patmos_core::RemoteBlock;

    use super::{
        OperatorHost, PUBLISH_INTERVAL, classify_block, is_lan_ipv4, lan_ipv4s, publish_delay,
        qr_image, remote_url, shown_address, unix_ms, view,
    };

    fn host() -> (std::sync::Arc<std::sync::Mutex<Library>>, OperatorHost) {
        let library = std::sync::Arc::new(std::sync::Mutex::new(
            Library::open_in_memory().expect("library"),
        ));
        let host = OperatorHost::new(std::sync::Arc::clone(&library));
        (library, host)
    }

    fn titled(title: &str, artist: &str, lyrics: bool) -> Song {
        let mut song = Song {
            title: title.to_owned(),
            artist: artist.to_owned(),
            ..Song::default()
        };
        if lyrics {
            song.sections = vec![Section {
                label: "V".to_owned(),
                name: String::new(),
                lines: vec!["linha".to_owned()],
            }];
            song.arrangement = vec![Step::Section(0)];
        }
        song
    }

    #[test]
    fn lan_addresses_keep_private_ipv4_in_order() {
        assert!(is_lan_ipv4(Ipv4Addr::new(10, 1, 2, 3)));
        assert!(is_lan_ipv4(Ipv4Addr::new(172, 16, 0, 1)));
        assert!(is_lan_ipv4(Ipv4Addr::new(172, 31, 255, 1)));
        assert!(is_lan_ipv4(Ipv4Addr::new(192, 168, 0, 9)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(172, 15, 0, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(172, 32, 0, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(192, 169, 0, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(127, 0, 0, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(169, 254, 1, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(8, 8, 8, 8)));
        assert!(!is_lan_ipv4(Ipv4Addr::UNSPECIFIED));

        let ips = lan_ipv4s([
            "192.168.1.20".parse().unwrap(),
            "127.0.0.1".parse().unwrap(),
            "::1".parse().unwrap(),
            "169.254.1.1".parse().unwrap(),
            "10.0.0.5".parse().unwrap(),
            "192.168.1.20".parse().unwrap(),
            "172.16.5.5".parse().unwrap(),
        ]);
        assert_eq!(
            ips,
            vec![
                Ipv4Addr::new(192, 168, 1, 20),
                Ipv4Addr::new(10, 0, 0, 5),
                Ipv4Addr::new(172, 16, 5, 5),
            ]
        );
        assert_eq!(
            remote_url(Ipv4Addr::new(192, 168, 1, 20), 7171, "ABCD2345"),
            "http://192.168.1.20:7171/?pair=ABCD2345"
        );
        let lan = [Ipv4Addr::new(192, 168, 1, 20), Ipv4Addr::new(10, 0, 0, 5)];
        let pages = super::obs_link_urls(Some("worship-pc"), Some(lan[1]), &lan, 7171, "ab");
        assert_eq!(
            pages[0],
            super::ObsPage {
                label: "obs-lyrics",
                url: "http://10.0.0.5:7171/obs/lyrics?t=ab".to_owned(),
                others: vec![
                    "http://worship-pc:7171/obs/lyrics?t=ab".to_owned(),
                    "http://192.168.1.20:7171/obs/lyrics?t=ab".to_owned(),
                ],
            }
        );
        assert_eq!(pages[1].url, "http://10.0.0.5:7171/obs/media?t=ab");
        let pages = super::obs_link_urls(Some("bad name"), Some(lan[0]), &lan[..1], 7172, "cd");
        assert_eq!(pages[0].url, "http://192.168.1.20:7172/obs/lyrics?t=cd");
        assert!(pages[0].others.is_empty());
        assert!(super::obs_link_urls(None, None, &[], 7171, "ef").is_empty());
    }

    #[test]
    fn the_address_shown_is_the_chosen_one_then_the_default_routes_then_the_first() {
        let first = Ipv4Addr::new(192, 168, 1, 20);
        let route = Ipv4Addr::new(10, 0, 0, 5);
        let other = Ipv4Addr::new(172, 16, 5, 5);
        let several = [first, route, other];
        let away = Some(Ipv4Addr::new(8, 8, 8, 8));
        assert_eq!(shown_address(None, Some(route), &several), Some(route));
        assert_eq!(
            shown_address(Some(other), Some(route), &several),
            Some(other)
        );
        assert_eq!(shown_address(away, away, &several), Some(first));
        assert_eq!(shown_address(None, None, &several), Some(first));
        assert_eq!(shown_address(None, Some(route), &[first]), Some(first));
        assert_eq!(shown_address(None, Some(route), &[]), None);
    }

    #[test]
    fn a_pairing_says_who_joined_for_a_minute() {
        let (_library, host) = host();
        let code = host.issue_code();
        assert!(host.code_live(&code));
        host.pair_at(&code, "Celular do louvor", unix_ms())
            .expect("pairs");
        assert!(!host.code_live(&code), "a code pairs one phone");
        let now = Instant::now();
        assert_eq!(host.joined(now).as_deref(), Some("Celular do louvor"));
        assert_eq!(host.joined(now + super::JOINED_SHOWN), None);
    }

    #[test]
    fn a_saved_port_is_what_the_next_start_uses() {
        let mut library = Library::open_in_memory().expect("library");
        assert_eq!(
            super::saved_remote(&library),
            (false, patmos_remote::DEFAULT_PORT)
        );
        library.set_setting("remote_enabled", "1").unwrap();
        library.set_setting("remote_port", "7174").unwrap();
        assert_eq!(super::saved_remote(&library), (true, 7174));
        library.set_setting("remote_port", "0").unwrap();
        assert_eq!(super::saved_remote(&library).1, patmos_remote::DEFAULT_PORT);
    }

    #[test]
    fn publish_waits_until_the_interval_has_passed() {
        let now = Instant::now();
        assert_eq!(publish_delay(None, now), None);
        assert_eq!(publish_delay(Some(now), now), Some(PUBLISH_INTERVAL));
        let earlier = now.checked_sub(PUBLISH_INTERVAL).unwrap();
        assert_eq!(publish_delay(Some(earlier), now), None);
        let recent = now.checked_sub(Duration::from_millis(10)).unwrap();
        assert_eq!(
            publish_delay(Some(recent), now),
            Some(Duration::from_millis(40))
        );
    }

    #[test]
    fn pairing_codes_are_single_use_and_tokens_live_in_the_library() {
        let (library, host) = host();
        let first = host.issue_at(0);
        let second = host.issue_at(1);
        assert_ne!(first, second);
        assert_eq!(host.pair_at(&first, "old", 1), Err(PairError::InvalidCode));

        let ttl = u64::try_from(CODE_TTL.as_millis()).unwrap();
        let code = host.issue_at(10);
        assert_eq!(
            host.pair_at(&code, "late", ttl + 10),
            Err(PairError::Expired)
        );
        let code = host.issue_at(10);
        let token = host.pair_at(&code, "Celular do Lucas", 10).unwrap();
        assert_eq!(
            host.pair_at(&code, "again", 11),
            Err(PairError::InvalidCode)
        );
        let hash = token_hash(&token);
        let id = {
            let library = library.lock().unwrap();
            let id = library.remote_by_token_hash(&hash).unwrap().unwrap();
            assert!(library.remote_by_token_hash(&token).unwrap().is_none());
            assert_eq!(library.remotes().unwrap()[0].name, "Celular do Lucas");
            assert!(library.remotes().unwrap()[0].last_seen.is_none());
            id
        };
        assert_eq!(
            host.authenticate(&hash),
            Some(patmos_remote::Authenticated {
                id: id.0,
                scope: TokenScope::Control,
            })
        );
        assert!(
            library.lock().unwrap().remotes().unwrap()[0]
                .last_seen
                .is_some()
        );
        library.lock().unwrap().revoke_remote(id).unwrap();
        assert_eq!(host.authenticate(&hash), None);
        assert_eq!(host.authenticate("nope"), None);
    }

    #[test]
    fn requests_write_last_seen_once_per_five_minutes() {
        let (library, host) = host();
        let id = library.lock().unwrap().add_remote("Ana", "hash-a").unwrap();
        let stored = || library.lock().unwrap().remotes().unwrap()[0].last_seen;

        assert!(host.authenticate_at("hash-a", 1_000).is_some());
        assert_eq!(stored(), Some(1_000), "the first request is written");
        for now in [1_001, 1_100, 1_000 + super::TOUCH_EVERY_SECS - 1] {
            assert!(host.authenticate_at("hash-a", now).is_some());
            assert_eq!(stored(), Some(1_000), "no write at {now}");
            assert_eq!(host.last_seen(id), Some(now), "memory follows each request");
        }
        let later = 1_000 + super::TOUCH_EVERY_SECS;
        assert!(host.authenticate_at("hash-a", later).is_some());
        assert_eq!(stored(), Some(later));
    }

    #[test]
    fn a_revoked_remote_is_refused_at_once() {
        let (library, host) = host();
        let id = library.lock().unwrap().add_remote("Ana", "hash-a").unwrap();
        assert!(host.authenticate_at("hash-a", 10).is_some());
        library.lock().unwrap().revoke_remote(id).unwrap();
        assert_eq!(host.authenticate_at("hash-a", 11), None);
    }

    #[test]
    fn only_phones_seen_in_the_last_six_seconds_count_as_connected() {
        let (library, host) = host();
        {
            let mut library = library.lock().unwrap();
            library.add_remote("Ana", "hash-a").unwrap();
            library.replace_obs_link("hash-obs").unwrap();
        }
        assert!(host.authenticate_at("hash-a", 100).is_some());
        assert!(host.authenticate_at("hash-obs", 100).is_some());
        assert_eq!(host.connected_at(100), 1, "OBS is not a phone");
        assert_eq!(host.connected_at(100 + super::CONNECTED_SECS), 1);
        assert_eq!(host.connected_at(101 + super::CONNECTED_SECS), 0);
    }

    #[test]
    fn songs_are_read_from_the_library_once_per_ttl() {
        let (library, host) = host();
        library
            .lock()
            .unwrap()
            .add_song(&titled("Graça", "Banda", true))
            .unwrap();
        let start = Instant::now();
        assert_eq!(host.songs_at("", start).len(), 1);
        library
            .lock()
            .unwrap()
            .add_song(&titled("Nova", "", false))
            .unwrap();
        assert_eq!(
            host.songs_at("graca", start + Duration::from_secs(1)).len(),
            1
        );
        assert_eq!(
            host.songs_at("", start + super::SONGS_TTL - Duration::from_millis(1))
                .len(),
            1,
            "still the copy read at the start"
        );
        assert_eq!(
            host.song_reads.load(std::sync::atomic::Ordering::Relaxed),
            1
        );
        assert_eq!(host.songs_at("", start + super::SONGS_TTL).len(), 2);
        assert_eq!(
            host.song_reads.load(std::sync::atomic::Ordering::Relaxed),
            2
        );
    }

    #[test]
    fn songs_use_the_library_filter_and_stop_at_fifty() {
        let (library, host) = host();
        {
            let mut library = library.lock().unwrap();
            library.add_song(&titled("Graça", "Banda", true)).unwrap();
            for index in 0..55 {
                library
                    .add_song(&titled(&format!("N{index:02}"), "", false))
                    .unwrap();
            }
        }
        let found = host.songs("graca");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Graça");
        assert!(found[0].has_lyrics);
        let page = host.songs("");
        assert_eq!(page.len(), 50);
        assert_eq!(page[0].title, "Graça");
        assert!(page.iter().all(|song| song.title != "N54"));
    }

    #[test]
    fn qr_image_is_a_square_with_dark_modules() {
        let image = qr_image(
            "http://192.168.1.20:7171/?pair=ABCD2345",
            patmos_kit::Theme::patmos().surface.bg,
        )
        .unwrap();
        assert_eq!(image.resolution()[0], image.resolution()[1]);
        assert!(image.resolution()[0] >= 200);
        assert!(image.pixels().contains(&egui::Color32::WHITE));
        assert!(
            image
                .pixels()
                .iter()
                .any(|pixel| *pixel != egui::Color32::WHITE)
        );
    }

    fn open(topic: Option<view::Topic>, sheet: Option<view::Sheet>) -> view::Floating {
        let mut floating = view::Floating::default();
        if let Some(topic) = topic {
            floating.open_topic(topic);
        }
        if let Some(sheet) = sheet {
            floating.open_sheet(sheet);
        }
        floating
    }

    #[test]
    fn nothing_open_blocks_nothing() {
        let block = classify_block(view::Floating::default(), false, false);
        assert_eq!(block, RemoteBlock::None);
    }

    #[test]
    fn a_centre_editor_blocks_as_editing() {
        let block = classify_block(view::Floating::default(), false, true);
        assert_eq!(block, RemoteBlock::Editing);
    }

    #[test]
    fn recording_blocks_as_recording_even_over_an_editor() {
        let block = classify_block(view::Floating::default(), true, true);
        assert_eq!(block, RemoteBlock::Recording);
    }

    #[test]
    fn a_sheet_blocks_as_editing() {
        let floating = open(None, Some(view::Sheet::RunTemplate));
        assert_eq!(classify_block(floating, false, false), RemoteBlock::Editing);
    }

    /// A page in the centre edits library data, so it counts as a centre editor.
    #[test]
    fn every_page_blocks_as_editing() {
        for page in view::Page::ALL {
            let expected = match page {
                view::Page::Song
                | view::Page::SongEditor
                | view::Page::Arrangement
                | view::Page::NewSong
                | view::Page::TextLook
                | view::Page::Compare => RemoteBlock::Editing,
                view::Page::Shortcuts => RemoteBlock::None,
            };
            assert_eq!(page.remote_block(), expected, "{page:?}");
        }
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _) = crate::app::tests::app_on(library);
        assert_eq!(app.remote_block(), RemoteBlock::None);
        app.open_page(view::Page::Arrangement);
        assert_eq!(app.remote_block(), RemoteBlock::Editing);
    }

    #[test]
    fn a_page_that_does_not_edit_blocks_nothing() {
        let floating = open(Some(view::Topic::Settings), None);
        assert_eq!(classify_block(floating, false, false), RemoteBlock::None);
    }

    #[test]
    fn a_sheet_over_a_topic_still_blocks() {
        let floating = open(Some(view::Topic::Songs), Some(view::Sheet::RunTemplate));
        assert_eq!(classify_block(floating, false, false), RemoteBlock::Editing);
    }

    /// Walks every sheet and topic. The `match`es have no wildcard arm, so a new variant fails to
    /// compile here until its block is written down.
    #[test]
    fn every_sheet_and_topic_has_the_block_the_rule_gives() {
        for sheet in view::Sheet::ALL {
            let expected = match sheet {
                view::Sheet::RunTemplate => RemoteBlock::Editing,
                view::Sheet::Fundo => RemoteBlock::None,
            };
            let floating = open(None, Some(sheet));
            assert_eq!(
                classify_block(floating, false, false),
                expected,
                "{sheet:?}"
            );
        }
        for topic in view::Topic::ALL {
            let expected = match topic {
                view::Topic::Event(_)
                | view::Topic::ChurchEvents
                | view::Topic::Library
                | view::Topic::Songs
                | view::Topic::Slides
                | view::Topic::Media
                | view::Topic::Announcements
                | view::Topic::Templates
                | view::Topic::Connections
                | view::Topic::Settings
                | view::Topic::Phone
                | view::Topic::Obs
                | view::Topic::Sound
                | view::Topic::Output
                | view::Topic::Language
                | view::Topic::Updates
                | view::Topic::Backup
                | view::Topic::Plugins
                | view::Topic::Emet => RemoteBlock::None,
            };
            let floating = open(Some(topic), None);
            assert_eq!(
                classify_block(floating, false, false),
                expected,
                "{topic:?}"
            );
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod macos_tests {
    use eframe::egui;
    use patmos_library::Library;

    #[test]
    fn the_computer_has_a_usable_name() {
        assert!(
            super::computer_name().is_some(),
            "{:?}",
            super::hostname_raw()
        );
    }
    fn settings_app() -> crate::app::PatmosApp {
        let (app, _) = crate::app::tests::app_on(Library::open_in_memory().expect("library"));
        app
    }

    #[test]
    fn the_phone_mark_counts_the_phones_seen_in_the_last_six_seconds() {
        let mut app = settings_app();
        assert_eq!(app.phone_mark(), None, "the remote is off");
        app.remote.enabled = true;
        assert_eq!(app.phone_mark(), Some(0), "on, and no phone paired");
        let (recent, stale) = {
            let mut library = crate::app::lock_library(&app.library);
            let recent = library.add_remote("Ana", "hash-a").expect("remote");
            let stale = library.add_remote("Beto", "hash-b").expect("remote");
            (recent, stale)
        };
        let now = super::unix_secs();
        assert!(app.remote.host.authenticate_at("hash-a", now).is_some());
        assert!(
            app.remote
                .host
                .authenticate_at("hash-b", now - 60)
                .is_some()
        );
        assert_eq!(app.phone_mark(), Some(1), "only Ana was seen just now");
        assert!(app.remote.host.authenticate_at("hash-b", now).is_some());
        assert_eq!(app.phone_mark(), Some(2), "Beto asked again");
        assert!(app.remote_intent(
            &egui::Context::default(),
            &crate::app::view::SettingsIntent::PhoneRevoke(stale.0)
        ));
        assert_eq!(app.phone_mark(), Some(1));
        let left = crate::app::lock_library(&app.library)
            .remotes()
            .expect("remotes");
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, recent);
    }

    #[test]
    fn no_status_shows_the_pairing_code_or_an_obs_token() {
        let ctx = egui::Context::default();
        let mut app = settings_app();
        app.remote.enabled = true;
        let code = app.remote.host.issue_code();
        app.remote.code = Some(code.clone());
        app.remote.obs_token = Some("tok-secret-77".to_owned());
        let phone = app.phone_page(&ctx);
        let links = app.obs_links_page();
        let obs_status = {
            app.floating.open_topic(crate::app::view::Topic::Obs);
            match app.settings_page(&ctx) {
                Some(crate::app::view::SettingsPage::Obs(page)) => page.status,
                _ => panic!("an obs page"),
            }
        };
        let marks = app.settings_marks();
        let menu = [
            crate::app::view::phone_status(&app.tr, true, marks.phone.unwrap_or(0)),
            app.tr.t("menubar-phone-on"),
            app.tr.t("menubar-obs-warning"),
        ];
        for line in [&phone.status, &obs_status].into_iter().chain(&menu) {
            assert!(
                !line.contains(&code) && !line.contains("tok-secret-77"),
                "{line}"
            );
        }
        // The page itself still offers the pairing address and the browser links (K2, K3).
        if let Some(url) = &phone.pairing_url {
            assert!(url.contains(&code));
        }
        for page in &links.pages {
            assert!(page.url.contains("tok-secret-77"));
            assert!(page.others.iter().all(|url| url.contains("tok-secret-77")));
        }
    }

    #[test]
    fn no_log_line_carries_the_pairing_code_or_a_token() {
        // Every `log::` call of the phone and OBS code, read from the sources. The code goes
        // to the pairing page and to the phone; the log file is plain text on disk.
        let sources = [
            include_str!("remote_panel.rs"),
            include_str!("remote.rs"),
            include_str!("obs.rs"),
        ];
        for source in sources {
            let mut lines = source.lines().peekable();
            while let Some(line) = lines.next() {
                if !line.contains("log::") {
                    continue;
                }
                // A call can run on to the next lines before its closing parenthesis.
                let mut call = line.to_owned();
                while !call.trim_end().ends_with(';') {
                    match lines.next() {
                        Some(next) => call.push_str(next),
                        None => break,
                    }
                }
                let lowered = call.to_lowercase();
                assert!(
                    !lowered.contains("{code}")
                        && !lowered.contains("{token}")
                        && !lowered.contains("{password}")
                        && !lowered.contains("pair code {"),
                    "a log line names a secret: {call}"
                );
            }
        }
    }
}
