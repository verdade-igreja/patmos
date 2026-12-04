//! The thread that owns the socket.
//!
//! The operator window calls in through a channel. This thread is the only place that
//! awaits, so a five-second connect budget never blocks a frame.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use obws::Client;
use obws::client::ConnectConfig;
use obws::common::MediaAction;
use obws::requests::EventSubscription;
use obws::requests::custom::source_settings::{ColorRange, FfmpegSource};
use obws::requests::inputs::{InputId, SetSettings};
use obws::requests::scenes::SceneId;
use obws::responses::StatusCode;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::time::{Instant, sleep_until};

use crate::settings::ObsSettings;
use crate::status::{FAIL_NOT_FOUND, ObsStatus, error_chain, failure_reason};

/// How long a failed attempt stays on screen before the next dial.
const RECONNECT_AFTER: Duration = Duration::from_secs(5);
/// While the socket is up, a cheap version request notices OBS closing.
const HEARTBEAT_EVERY: Duration = Duration::from_secs(2);
/// Shorter than obws's 30 s default, so a black-holed host becomes [`FAIL_TIMEOUT`]
/// and the panel can retry on the same five-second rhythm.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// A scene name from the last successful connect. Order is OBS's scene index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObsScene {
    pub name: String,
}

/// Play, pause, restart, or stop one media input. Volume is never one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsMediaAction {
    Play,
    Pause,
    Restart,
    Stop,
}

/// Something to do once the socket is up.
///
/// [`ObsCommand::SetSource`] only changes an input that already exists. A missing name
/// stays missing; the panel reads it from [`ObsClient::missing_input`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsCommand {
    /// Fetch scenes again. Does not change the program scene.
    RefreshScenes,
    /// Program scene. The name comes from the last scene list.
    SwitchScene(String),
    /// Point a media source at a remote file. Does not create the source.
    SetSource {
        input: String,
        url: String,
        looping: bool,
    },
    /// `looping` on a source that is already showing a file.
    SetLooping { input: String, looping: bool },
    Media {
        input: String,
        action: ObsMediaAction,
    },
    /// Absolute cursor in milliseconds. OBS receives [`time::Duration`].
    Seek { input: String, cursor_ms: u64 },
}

#[derive(Debug)]
enum Note {
    Settings(ObsSettings),
    Command(ObsCommand),
    Stop,
}

struct Shared {
    status: ObsStatus,
    scenes: Vec<ObsScene>,
    /// Set when OBS answers 600 for a named input. Cleared by the next successful
    /// [`ObsCommand::SetSource`], and when the socket drops.
    missing_input: Option<String>,
}

struct Live {
    client: Client,
    next_heartbeat: Instant,
}

struct Session {
    settings: ObsSettings,
    live: Option<Live>,
    /// Set after a failed dial. Cleared when OBS drops, so the panel goes back to Connecting.
    failure: Option<String>,
    wait_until: Option<Instant>,
}

/// Sync handle. [`Self::start`] spawns the thread; [`Drop`] stops it.
pub struct ObsClient {
    tx: UnboundedSender<Note>,
    shared: Arc<Mutex<Shared>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl ObsClient {
    /// `settings.enabled` starts a connect. Otherwise the status stays [`ObsStatus::Off`]
    /// until [`Self::configure`].
    pub fn start(settings: ObsSettings) -> Self {
        let status = if settings.enabled {
            ObsStatus::Connecting
        } else {
            ObsStatus::Off
        };
        let shared = Arc::new(Mutex::new(Shared {
            status,
            scenes: Vec::new(),
            missing_input: None,
        }));
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let worker_shared = Arc::clone(&shared);
        let spawned = std::thread::Builder::new()
            .name("patmos-obs".to_owned())
            .spawn(move || worker_main(settings, worker_shared, rx));
        let thread = match spawned {
            Ok(handle) => Some(handle),
            Err(err) => {
                log::error!("obs thread did not start: {err}");
                set_status(&shared, ObsStatus::Failed(err.to_string()));
                None
            }
        };
        Self {
            tx,
            shared,
            thread: Mutex::new(thread),
        }
    }

    pub fn status(&self) -> ObsStatus {
        lock(&self.shared).status.clone()
    }

    /// Queue `command`. The thread drops it, and logs that, when OBS is not connected.
    /// A stopped client does the same here, because the thread is already gone.
    pub fn send(&self, command: ObsCommand) {
        if let Err(err) = self.tx.send(Note::Command(command)) {
            log::info!("obs command dropped, not connected: {:?}", err.0);
        }
    }

    /// Scenes from the last connect, in OBS's index order. Empty when not connected.
    pub fn list_scenes(&self) -> Vec<ObsScene> {
        lock(&self.shared).scenes.clone()
    }

    /// The media-source name OBS said it does not have. `None` after a later set works.
    pub fn missing_input(&self) -> Option<String> {
        lock(&self.shared).missing_input.clone()
    }

    /// Replace the saved host, port, password, or switch. A change drops the socket and
    /// dials again at once. Turning the switch off does not wait for the retry.
    pub fn configure(&self, settings: ObsSettings) {
        let _ = self.tx.send(Note::Settings(settings));
    }

    /// Ask the thread to exit and wait for it. A second call does nothing.
    pub fn stop(&self) {
        let _ = self.tx.send(Note::Stop);
        if let Some(handle) = lock(&self.thread).take()
            && let Err(err) = handle.join()
        {
            log::error!("obs thread panicked: {err:?}");
        }
    }
}

impl Drop for ObsClient {
    fn drop(&mut self) {
        self.stop();
    }
}

fn worker_main(settings: ObsSettings, shared: Arc<Mutex<Shared>>, rx: UnboundedReceiver<Note>) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            log::error!("obs runtime: {err}");
            set_status(&shared, ObsStatus::Failed(err.to_string()));
            return;
        }
    };
    runtime.block_on(run(settings, shared, rx));
}

async fn run(settings: ObsSettings, shared: Arc<Mutex<Shared>>, mut rx: UnboundedReceiver<Note>) {
    let mut session = Session {
        settings,
        live: None,
        failure: None,
        wait_until: None,
    };
    loop {
        let keep_going = if !session.settings.enabled {
            on_note(&mut session, &shared, rx.recv().await).await
        } else if session.live.is_some() {
            beat(&mut session, &shared, &mut rx).await
        } else if session
            .wait_until
            .is_some_and(|until| Instant::now() < until)
        {
            wait(&mut session, &shared, &mut rx).await
        } else {
            dial(&mut session, &shared, &mut rx).await
        };
        if !keep_going {
            break;
        }
    }
}

/// `true` keeps the loop. A command while the socket is down is logged and ignored,
/// and does not cancel a dial that is already in flight.
async fn on_note(session: &mut Session, shared: &Mutex<Shared>, note: Option<Note>) -> bool {
    match note {
        None | Some(Note::Stop) => {
            shutdown(session, shared);
            false
        }
        Some(Note::Settings(settings)) => {
            apply_settings(session, shared, settings);
            true
        }
        Some(Note::Command(command)) => {
            dispatch(session, shared, command).await;
            true
        }
    }
}

async fn wait(
    session: &mut Session,
    shared: &Mutex<Shared>,
    rx: &mut UnboundedReceiver<Note>,
) -> bool {
    let Some(until) = session.wait_until else {
        return true;
    };
    loop {
        tokio::select! {
            biased;
            note = rx.recv() => {
                match note {
                    Some(Note::Command(command)) => drop_command(command),
                    other => return on_note(session, shared, other).await,
                }
            }
            _ = sleep_until(until) => {
                session.wait_until = None;
                return true;
            }
        }
    }
}

async fn dial(
    session: &mut Session,
    shared: &Mutex<Shared>,
    rx: &mut UnboundedReceiver<Note>,
) -> bool {
    // A retry after a wrong password keeps that sentence up. The first attempt, and the
    // wait after OBS itself closed, have no failure stored, so the panel says Connecting.
    if session.failure.is_none() {
        set_status(shared, ObsStatus::Connecting);
    }
    let settings = session.settings.clone();
    let attempt = connect(&settings);
    tokio::pin!(attempt);
    loop {
        tokio::select! {
            biased;
            note = rx.recv() => {
                match note {
                    Some(Note::Command(command)) => drop_command(command),
                    other => return on_note(session, shared, other).await,
                }
            }
            result = &mut attempt => {
                apply_dial(session, shared, result);
                return true;
            }
        }
    }
}

async fn beat(
    session: &mut Session,
    shared: &Mutex<Shared>,
    rx: &mut UnboundedReceiver<Note>,
) -> bool {
    let Some(deadline) = session.live.as_ref().map(|live| live.next_heartbeat) else {
        return true;
    };
    loop {
        tokio::select! {
            biased;
            note = rx.recv() => {
                match note {
                    Some(Note::Command(command)) => {
                        if !dispatch(session, shared, command).await {
                            return true;
                        }
                    }
                    other => return on_note(session, shared, other).await,
                }
            }
            _ = sleep_until(deadline) => return heartbeat(session, shared).await,
        }
    }
}

async fn heartbeat(session: &mut Session, shared: &Mutex<Shared>) -> bool {
    let result = if let Some(live) = session.live.as_ref() {
        // A half-open socket would otherwise sit on Connected until the OS gave up.
        tokio::time::timeout(HEARTBEAT_EVERY, live.client.general().version()).await
    } else {
        return true;
    };
    match result {
        Ok(Ok(_)) => {
            if let Some(live) = session.live.as_mut() {
                live.next_heartbeat = Instant::now() + HEARTBEAT_EVERY;
            }
        }
        Ok(Err(err)) => note_lost(session, shared, &error_chain(&err)),
        Err(_) => note_lost(session, shared, "version request timed out"),
    }
    true
}

/// Closing OBS on the other computer lands here. Connecting, then the five-second wait,
/// then another dial: the panel must not stay on Connected.
fn note_lost(session: &mut Session, shared: &Mutex<Shared>, detail: &str) {
    log::info!("obs connection lost: {detail}");
    drop_link(
        session,
        shared,
        ObsStatus::Connecting,
        None,
        Some(Instant::now() + RECONNECT_AFTER),
    );
}

fn apply_dial(session: &mut Session, shared: &Mutex<Shared>, result: Result<Link, DialError>) {
    match result {
        Ok(link) => {
            log::info!(
                "obs connected {} at {}:{}",
                link.version,
                session.settings.host,
                session.settings.port
            );
            let version = link.version;
            lock(shared).scenes = link.scenes;
            session.live = Some(Live {
                client: link.client,
                next_heartbeat: Instant::now() + HEARTBEAT_EVERY,
            });
            session.failure = None;
            session.wait_until = None;
            set_status(
                shared,
                ObsStatus::Connected {
                    obs_version: version,
                },
            );
        }
        Err(err) => {
            let reason = dial_reason(&err);
            if session.failure.as_deref() != Some(reason.as_str()) {
                log::info!(
                    "obs connect failed ({reason}) at {}:{}: {}",
                    session.settings.host,
                    session.settings.port,
                    dial_detail(&err)
                );
            }
            drop_link(
                session,
                shared,
                ObsStatus::Failed(reason.clone()),
                Some(reason),
                Some(Instant::now() + RECONNECT_AFTER),
            );
        }
    }
}

fn apply_settings(session: &mut Session, shared: &Mutex<Shared>, next: ObsSettings) {
    if next == session.settings {
        return;
    }
    let was_enabled = session.settings.enabled;
    let endpoint_changed = next.host != session.settings.host
        || next.port != session.settings.port
        || next.password != session.settings.password;
    session.settings = next;
    if !session.settings.enabled {
        drop_link(session, shared, ObsStatus::Off, None, None);
        return;
    }
    // A new host or a switch that just came on dials now. Repeating the same failure
    // every five seconds is the loop in `run`, not another settings message.
    if endpoint_changed || !was_enabled || session.live.is_some() {
        drop_link(session, shared, ObsStatus::Connecting, None, None);
    }
}

fn shutdown(session: &mut Session, shared: &Mutex<Shared>) {
    drop_link(session, shared, ObsStatus::Off, None, None);
}

fn drop_link(
    session: &mut Session,
    shared: &Mutex<Shared>,
    status: ObsStatus,
    failure: Option<String>,
    wait_until: Option<Instant>,
) {
    session.live = None;
    session.failure = failure;
    session.wait_until = wait_until;
    let mut shared = lock(shared);
    shared.scenes.clear();
    shared.missing_input = None;
    shared.status = status;
}

fn drop_command(command: ObsCommand) {
    log::info!("obs command dropped, not connected: {command:?}");
}

/// `false` when the socket died and the caller should leave the live phase.
async fn dispatch(session: &mut Session, shared: &Mutex<Shared>, command: ObsCommand) -> bool {
    if session.live.is_none() {
        drop_command(command);
        return true;
    }
    let restart = matches!(
        command,
        ObsCommand::Media {
            action: ObsMediaAction::Restart,
            ..
        }
    );
    let started = std::time::Instant::now();
    let result = apply(session, shared, &command).await;
    if restart {
        log::info!(
            "obs restart round trip {} ms",
            started.elapsed().as_millis()
        );
    }
    match result {
        Ok(()) => {
            if matches!(command, ObsCommand::SetSource { .. }) {
                lock(shared).missing_input = None;
            }
            true
        }
        Err(err) if connection_lost(&err) => {
            note_lost(session, shared, &error_chain(&err));
            false
        }
        Err(err) => {
            if missing_source(&err)
                && let Some(input) = command_input(&command)
            {
                lock(shared).missing_input = Some(input.to_owned());
            }
            log::warn!("obs command failed: {}", error_chain(&err));
            true
        }
    }
}

async fn apply(
    session: &mut Session,
    shared: &Mutex<Shared>,
    command: &ObsCommand,
) -> Result<(), obws::error::Error> {
    let live = session.live.as_ref().expect("live");
    match command {
        ObsCommand::RefreshScenes => refresh_scenes(live, shared).await,
        ObsCommand::SwitchScene(scene) => {
            live.client
                .scenes()
                .set_current_program_scene(SceneId::Name(scene))
                .await
        }
        ObsCommand::SetSource {
            input,
            url,
            looping,
        } => {
            let settings = remote_ffmpeg(url, *looping);
            live.client
                .inputs()
                .set_settings(SetSettings {
                    input: InputId::Name(input),
                    settings: &settings,
                    // On top of the source. A missing name is status 600, not a new input.
                    overlay: Some(true),
                })
                .await
        }
        ObsCommand::SetLooping { input, looping } => {
            live.client
                .inputs()
                .set_settings(SetSettings {
                    input: InputId::Name(input),
                    settings: &LoopFlag { looping: *looping },
                    overlay: Some(true),
                })
                .await
        }
        ObsCommand::Media { input, action } => {
            live.client
                .media_inputs()
                .trigger_action(InputId::Name(input), media_action(*action))
                .await
        }
        ObsCommand::Seek { input, cursor_ms } => {
            let ms = i64::try_from(*cursor_ms).unwrap_or(i64::MAX);
            live.client
                .media_inputs()
                .set_cursor(InputId::Name(input), time::Duration::milliseconds(ms))
                .await
        }
    }
}

/// The fields set on the Media Source. `looping` and
/// `restart_on_activate` are documented for local files; they are still sent
/// with `is_local_file` false.
fn remote_ffmpeg(url: &str, looping: bool) -> FfmpegSource<'_> {
    FfmpegSource {
        is_local_file: false,
        local_file: Path::new(""),
        looping,
        buffering_mb: 2,
        input: url,
        input_format: "",
        reconnect_delay_sec: 2,
        restart_on_activate: false,
        clear_on_media_end: false,
        close_when_inactive: true,
        speed_percent: 100,
        color_range: ColorRange::Auto,
        seekable: true,
    }
}

#[derive(serde::Serialize)]
struct LoopFlag {
    looping: bool,
}

fn media_action(action: ObsMediaAction) -> MediaAction {
    match action {
        ObsMediaAction::Play => MediaAction::Play,
        ObsMediaAction::Pause => MediaAction::Pause,
        ObsMediaAction::Restart => MediaAction::Restart,
        ObsMediaAction::Stop => MediaAction::Stop,
    }
}

fn command_input(command: &ObsCommand) -> Option<&str> {
    match command {
        ObsCommand::RefreshScenes | ObsCommand::SwitchScene(_) => None,
        ObsCommand::SetSource { input, .. }
        | ObsCommand::SetLooping { input, .. }
        | ObsCommand::Media { input, .. }
        | ObsCommand::Seek { input, .. } => Some(input),
    }
}

fn missing_source(err: &obws::error::Error) -> bool {
    matches!(
        err,
        obws::error::Error::Api {
            code: StatusCode::ResourceNotFound,
            ..
        }
    )
}

async fn refresh_scenes(live: &Live, shared: &Mutex<Shared>) -> Result<(), obws::error::Error> {
    let scenes = scene_names(live.client.scenes().list().await?);
    lock(shared).scenes = scenes;
    Ok(())
}

struct Link {
    client: Client,
    version: String,
    scenes: Vec<ObsScene>,
}

enum DialError {
    EmptyHost,
    Obs(obws::error::Error),
}

async fn connect(settings: &ObsSettings) -> Result<Link, DialError> {
    if settings.host.is_empty() {
        return Err(DialError::EmptyHost);
    }
    // An empty password means OBS has authentication off. Sending "" would still try to
    // answer a challenge and fail as a wrong password.
    let password = (!settings.password.is_empty()).then_some(settings.password.as_str());
    let client = Client::connect_with_config(ConnectConfig {
        host: settings.host.as_str(),
        port: settings.port,
        password,
        event_subscriptions: Some(EventSubscription::NONE),
        broadcast_capacity: obws::client::DEFAULT_BROADCAST_CAPACITY,
        connect_timeout: CONNECT_TIMEOUT,
        dangerous: None,
    })
    .await
    .map_err(DialError::Obs)?;
    let version = client.general().version().await.map_err(DialError::Obs)?;
    let scenes = match client.scenes().list().await {
        Ok(list) => scene_names(list),
        Err(err) => {
            log::warn!("obs scenes: {}", error_chain(&err));
            Vec::new()
        }
    };
    Ok(Link {
        client,
        version: studio_version(&version),
        scenes,
    })
}

fn scene_names(mut list: obws::responses::scenes::Scenes) -> Vec<ObsScene> {
    list.scenes.sort_by_key(|scene| scene.index);
    list.scenes
        .into_iter()
        .map(|scene| ObsScene {
            name: scene.id.name,
        })
        .collect()
}

/// `33.0.0` is shown as `33.0`. A patch other than zero stays, so 31.1.2 is not rounded off.
fn studio_version(version: &obws::responses::general::Version) -> String {
    let studio = &version.obs_studio_version;
    if studio.patch == 0 && studio.pre.is_empty() && studio.build.is_empty() {
        format!("{}.{}", studio.major, studio.minor)
    } else {
        studio.to_string()
    }
}

fn dial_reason(err: &DialError) -> String {
    match err {
        DialError::EmptyHost => FAIL_NOT_FOUND.to_owned(),
        DialError::Obs(err) => failure_reason(err),
    }
}

fn dial_detail(err: &DialError) -> String {
    match err {
        DialError::EmptyHost => "host is empty".to_owned(),
        DialError::Obs(err) => error_chain(err),
    }
}

fn connection_lost(err: &obws::error::Error) -> bool {
    matches!(
        err,
        obws::error::Error::Disconnected
            | obws::error::Error::Send(_)
            | obws::error::Error::ReceiveMessage(_)
            | obws::error::Error::Timeout
            | obws::error::Error::Connect(_)
    )
}

fn set_status(shared: &Mutex<Shared>, status: ObsStatus) {
    lock(shared).status = status;
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use std::sync::Once;
    use std::time::Duration;

    use super::*;

    struct MemLog;

    static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

    impl log::Log for MemLog {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            if let Ok(mut lines) = LINES.lock() {
                lines.push(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    fn install_log() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            let _ = log::set_logger(&MemLog);
            log::set_max_level(log::LevelFilter::Info);
        });
    }

    fn saw(fragment: &str) -> bool {
        LINES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .any(|line| line.contains(fragment))
    }

    fn wait_for(client: &ObsClient, want: ObsStatus) -> bool {
        for _ in 0..50 {
            if client.status() == want {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn a_disabled_client_drops_a_command_and_lists_no_scenes() {
        install_log();
        let client = ObsClient::start(ObsSettings::parse(None, None, None, None));
        assert_eq!(client.status(), ObsStatus::Off);
        assert!(client.list_scenes().is_empty());
        client.send(ObsCommand::RefreshScenes);
        client.stop();
        assert!(
            saw("not connected"),
            "expected a drop line, logs were {:?}",
            LINES.lock().map(|lines| lines.clone())
        );
        assert_eq!(client.status(), ObsStatus::Off);
    }

    #[test]
    fn an_empty_host_fails_closed_and_the_switch_turns_it_off() {
        let settings = ObsSettings {
            enabled: true,
            host: String::new(),
            port: 4455,
            password: String::new(),
        };
        let client = ObsClient::start(settings);
        assert!(
            wait_for(&client, ObsStatus::Failed(FAIL_NOT_FOUND.to_owned())),
            "status was {:?}",
            client.status()
        );
        client.configure(ObsSettings::parse(Some("0"), None, None, None));
        assert!(
            wait_for(&client, ObsStatus::Off),
            "status was {:?}",
            client.status()
        );
        client.stop();
    }

    #[test]
    fn a_remote_source_is_not_a_local_file() {
        let url = "http://192.168.0.8:9847/api/v1/media/4/file?t=abc";
        let source = remote_ffmpeg(url, true);
        assert!(!source.is_local_file);
        assert_eq!(source.input, url);
        assert!(source.looping);
        assert!(!source.restart_on_activate);
        assert!(source.close_when_inactive);
        assert!(source.seekable);
        assert!(!source.clear_on_media_end);
    }
}
