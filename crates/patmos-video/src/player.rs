//! One libmpv core, an event thread, and a render thread.
//!
//! The event thread is the only caller of the client API. The render thread is the
//! only caller of `mpv_render_*`. The update callback only wakes that thread.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::ffi::{self, MpvHandle, MpvRenderContext};
use crate::{AudioOutput, Frame, FrameSink, VideoError, VideoOptions};

const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
const LOOP_WAIT_SECS: f64 = 0.02;
const POOL_LIMIT: usize = 3;
/// How long the process waits at exit for closing videos.
const EXIT_WAIT: Duration = Duration::from_secs(5);

static NUMERIC_LOCALE: Once = Once::new();

pub struct Video {
    core: Core,
    render: RenderCore,
    shared: Arc<Shared>,
    commands: Sender<Command>,
    threads: Option<Threads>,
}

struct Threads {
    event: JoinHandle<()>,
    render: JoinHandle<()>,
}

/// Client-API pointer. Client calls stay on the event thread; other threads only
/// use [`ffi::mpv_wakeup`], which libmpv documents as safe from any thread.
#[derive(Clone, Copy)]
struct Core(*mut MpvHandle);
// SAFETY: see the struct comment. `Video` and the event thread both hold this
// pointer, and `Drop` frees it only after that thread has been joined.
unsafe impl Send for Core {}
// SAFETY: concurrent use is `mpv_wakeup` against the event thread's client calls.
// libmpv allows `mpv_wakeup` from any thread, including during `mpv_wait_event`.
unsafe impl Sync for Core {}

/// Render-API pointer. The render thread is its only user until `Drop` joins
/// that thread and frees the context.
#[derive(Clone, Copy)]
struct RenderCore(*mut MpvRenderContext);
// SAFETY: moved to the render thread. `Drop` joins that thread before
// `mpv_render_context_free`, so the pointer is not used from two threads at once.
unsafe impl Send for RenderCore {}
// SAFETY: `Video`'s shared methods never touch this pointer. `Drop` uses it only
// after the render thread has exited.
unsafe impl Sync for RenderCore {}

struct Shared {
    stop: AtomicBool,
    render_wake: Wake,
    force_render: AtomicBool,
    frame_epoch: AtomicU64,
    frame_gen: AtomicU64,
    fitted: AtomicU64,
    frames: Mutex<Frames>,
    playback: Mutex<Playback>,
    on_frame: Box<dyn Fn() + Send + Sync>,
    /// Takes each frame on the render thread. `None`: frames wait in `frames.ready`.
    sink: Option<Arc<dyn FrameSink>>,
}

struct Frames {
    ready: Option<Frame>,
    spare: Vec<Vec<u8>>,
}

struct Playback {
    position_ms: Option<u64>,
    duration_ms: Option<u64>,
    /// What was last asked for, or what mpv says when nothing asked is still on its way.
    paused: bool,
    /// `SetPaused` commands sent and not applied yet.
    pauses_sent: u32,
    ended: bool,
    error: Option<String>,
    video_size: [u32; 2],
    render_size: [u32; 2],
    max_render: [u32; 2],
    volume: f32,
}

impl Playback {
    /// Takes mpv's own answer, unless a newer request is still on its way to it.
    fn note_paused(&mut self, paused: bool) {
        if self.pauses_sent == 0 {
            self.paused = paused;
        }
    }
}

enum Command {
    SetPaused(bool),
    Restart,
    Seek(u64),
    SetVolume(f32),
    FadeVolume { to: f32, duration: Duration },
    SetLooping(bool),
    SetAudio(AudioOutput),
}

struct Fade {
    from: f32,
    to: f32,
    started: Instant,
    duration: Duration,
}

enum LoadOutcome {
    Ready,
    Failed(String),
}

#[derive(Clone, Copy)]
enum Startup {
    File,
    Meta,
    Seek { saw_seek: bool },
    Frame { mark: u64 },
    Done,
}

impl Video {
    /// Loads `path` and returns once mpv reports `FILE_LOADED`.
    ///
    /// `Err(Open)` is an mpv load error. `Err(Timeout)` means 5 s passed first.
    /// Playback is running unless `options.paused`. `wake` runs after each new frame.
    pub fn open(
        path: &Path,
        options: VideoOptions,
        wake: Box<dyn Fn() + Send + Sync>,
    ) -> Result<Video, VideoError> {
        open_until(
            path,
            options,
            wake,
            None,
            false,
            Instant::now() + OPEN_TIMEOUT,
        )
    }

    /// Like [`Video::open`], but every frame goes to `sink` on the render thread and
    /// [`Video::take_frame`] stays `None`. `wake` runs after `sink` has the frame.
    pub fn open_into(
        path: &Path,
        options: VideoOptions,
        wake: Box<dyn Fn() + Send + Sync>,
        sink: Arc<dyn FrameSink>,
    ) -> Result<Video, VideoError> {
        open_until(
            path,
            options,
            wake,
            Some(sink),
            false,
            Instant::now() + OPEN_TIMEOUT,
        )
    }

    pub fn set_render_size(&self, size: [u32; 2]) {
        let fitted = {
            let mut playback = lock(&self.shared.playback);
            playback.render_size = size;
            fit_frame(
                playback.video_size,
                playback.max_render,
                playback.render_size,
            )
        };
        store_fitted(&self.shared, fitted);
    }

    /// The newest frame since the last call, or `None`.
    pub fn take_frame(&self) -> Option<Frame> {
        lock(&self.shared.frames).ready.take()
    }

    /// Gives a frame's buffer back so the render thread can reuse it.
    pub fn recycle(&self, frame: Frame) {
        let mut frames = lock(&self.shared.frames);
        retain(&mut frames, frame.rgba);
    }

    /// `is_paused` answers with `paused` from this call on, before mpv has done it: a play/pause
    /// right after another one must not turn it around twice.
    pub fn set_paused(&self, paused: bool) {
        {
            let mut playback = lock(&self.shared.playback);
            playback.paused = paused;
            playback.pauses_sent += 1;
        }
        self.send(Command::SetPaused(paused));
    }

    pub fn is_paused(&self) -> bool {
        lock(&self.shared.playback).paused
    }

    pub fn restart(&self) {
        self.send(Command::Restart);
    }

    pub fn seek_ms(&self, position: u64) {
        self.send(Command::Seek(position));
    }

    pub fn position_ms(&self) -> Option<u64> {
        lock(&self.shared.playback).position_ms
    }

    pub fn duration_ms(&self) -> Option<u64> {
        lock(&self.shared.playback).duration_ms
    }

    pub fn set_volume(&self, volume: f32) {
        self.send(Command::SetVolume(volume));
    }

    /// The handle's current level, 0 to 1.
    pub fn volume(&self) -> f32 {
        lock(&self.shared.playback).volume
    }

    /// Ramps `volume` from its current value to `to` over `duration` on the event thread.
    /// A new call replaces a running ramp.
    pub fn fade_volume(&self, to: f32, duration: Duration) {
        self.send(Command::FadeVolume { to, duration });
    }

    pub fn set_looping(&self, looping: bool) {
        self.send(Command::SetLooping(looping));
    }

    pub fn set_audio(&self, audio: &AudioOutput) {
        self.send(Command::SetAudio(audio.clone()));
    }

    /// End of file while not looping. `keep-open=yes`, so the last frame stays.
    pub fn ended(&self) -> bool {
        lock(&self.shared.playback).ended
    }

    /// A playback error after `open` (mpv `END_FILE` with an error).
    pub fn error(&self) -> Option<String> {
        lock(&self.shared.playback).error.clone()
    }

    /// Width, height, and duration once the event thread has read them.
    pub(crate) fn media_info(&self) -> Option<([u32; 2], u64)> {
        let playback = lock(&self.shared.playback);
        let duration_ms = playback.duration_ms?;
        let size = playback.video_size;
        (size[0] > 0 && size[1] > 0).then_some((size, duration_ms))
    }

    /// Fades the volume to 0 over `duration` on a background thread, then stops mpv.
    pub fn fade_out(self, duration: Duration) {
        let _ = std::thread::Builder::new()
            .name("patmos-video-fade".to_string())
            .spawn(move || {
                self.fade_volume(0.0, duration);
                std::thread::sleep(duration);
            });
    }

    /// Asks both threads to stop and takes over what they use. `None` when already taken.
    fn stop(&mut self) -> Option<Teardown> {
        if self.core.0.is_null() {
            return None;
        }
        self.shared.stop.store(true, Ordering::Release);
        self.shared.render_wake.poke();
        // SAFETY: same contract as `Video::send`. This runs before either thread is joined,
        // so the core is still alive, and the teardown frees it only after both joins.
        unsafe { ffi::mpv_wakeup(self.core.0) };
        Some(Teardown {
            core: std::mem::replace(&mut self.core, Core(std::ptr::null_mut())),
            render: std::mem::replace(&mut self.render, RenderCore(std::ptr::null_mut())),
            threads: self.threads.take(),
            _shared: Arc::clone(&self.shared),
        })
    }

    fn send(&self, command: Command) {
        if self.commands.send(command).is_ok() {
            // SAFETY: `core` stays allocated until `Drop` joins the event thread and then
            // calls `mpv_terminate_destroy`. `mpv_wakeup` only interrupts `mpv_wait_event`
            // and is safe from any thread.
            unsafe { ffi::mpv_wakeup(self.core.0) };
        }
    }
}

impl Drop for Video {
    /// Asks both threads to stop and returns at once. Joining them and freeing the core can
    /// take hundreds of milliseconds (more on Windows), so that part runs on the reaper
    /// thread: the UI thread, which also paints the projector, never waits for it.
    fn drop(&mut self) {
        if let Some(teardown) = self.stop() {
            reap(teardown);
        }
    }
}

/// What is left of a dropped [`Video`]: the stopping threads and the pointers they use.
struct Teardown {
    core: Core,
    render: RenderCore,
    threads: Option<Threads>,
    /// mpv calls [`on_update`] with a pointer into this until the callback is cleared, which
    /// is after both threads, the other owners, have gone. Fields drop after `Drop::drop`.
    _shared: Arc<Shared>,
}

impl Drop for Teardown {
    fn drop(&mut self) {
        if let Some(threads) = self.threads.take() {
            let _ = threads.render.join();
            let _ = threads.event.join();
        }
        // SAFETY: both threads have been joined, so nothing is inside `mpv_render_*` or
        // `mpv_wait_event`. The callback is cleared before the render context, and the
        // render context is freed before the core, which is the order `render.h` requires.
        unsafe {
            if !self.render.0.is_null() {
                ffi::mpv_render_context_set_update_callback(
                    self.render.0,
                    None,
                    std::ptr::null_mut(),
                );
                ffi::mpv_render_context_free(self.render.0);
                self.render.0 = std::ptr::null_mut();
            }
            if !self.core.0.is_null() {
                ffi::mpv_terminate_destroy(self.core.0);
                self.core.0 = std::ptr::null_mut();
            }
        }
    }
}

/// Teardowns that have not finished yet.
static CLOSING: Mutex<usize> = Mutex::new(0);
static CLOSED: Condvar = Condvar::new();

/// Waits until every dropped video has been freed. `false` when `limit` passed first.
fn wait_closed(limit: Duration) -> bool {
    let (closing, _) = CLOSED
        .wait_timeout_while(lock(&CLOSING), limit, |closing| *closing > 0)
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *closing == 0
}

/// Exiting unloads the video driver. mpv must have let go of it, or it crashes in the driver.
extern "C" fn wait_closed_at_exit() {
    wait_closed(EXIT_WAIT);
}

fn close(teardown: Teardown) {
    drop(teardown);
    *lock(&CLOSING) -= 1;
    CLOSED.notify_all();
}

/// Hands a teardown to the one `patmos-video-reaper` thread, started on first use.
/// If that thread cannot start or has gone, the teardown runs here instead.
fn reap(teardown: Teardown) {
    *lock(&CLOSING) += 1;
    // Once per video, not once per process: exit handlers run newest first, and this one has
    // to run before those of the driver that this video loaded.
    // SAFETY: the handler is a plain function that only waits on a condition variable. The
    // reaper is still running when it is called. A failed registration only skips the wait.
    unsafe { ffi::atexit(wait_closed_at_exit) };
    static REAPER: OnceLock<Option<Sender<Teardown>>> = OnceLock::new();
    let sender = REAPER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<Teardown>();
        std::thread::Builder::new()
            .name("patmos-video-reaper".into())
            .spawn(move || {
                for teardown in receiver {
                    close(teardown);
                }
            })
            .ok()
            .map(|_| sender)
    });
    match sender {
        Some(sender) => {
            if let Err(mpsc::SendError(teardown)) = sender.send(teardown) {
                close(teardown);
            }
        }
        None => close(teardown),
    }
}

pub(crate) fn open_until(
    path: &Path,
    options: VideoOptions,
    wake: Box<dyn Fn() + Send + Sync>,
    sink: Option<Arc<dyn FrameSink>>,
    thumbnail: bool,
    deadline: Instant,
) -> Result<Video, VideoError> {
    ensure_runtime()?;
    let path_c = path_cstring(path).map_err(VideoError::Open)?;
    let mut guard = CoreGuard::create().map_err(VideoError::Open)?;
    configure(guard.core, &options).map_err(VideoError::Open)?;
    initialize(guard.core).map_err(VideoError::Open)?;
    guard.render = create_render(guard.core).map_err(VideoError::Open)?;

    let user_paused = options.paused;
    let looping = options.looping;
    let shared = Arc::new(Shared::new(options, wake, sink));
    let render = RenderCore(guard.render);
    let core = Core(guard.core);
    // The threads own these pointers from here. `Drop` for `Video` frees them.
    guard.core = std::ptr::null_mut();
    guard.render = std::ptr::null_mut();

    let render_shared = Arc::clone(&shared);
    let render_thread = std::thread::Builder::new()
        .name("patmos-video-render".to_string())
        .spawn(move || render_loop(render, render_shared))
        .map_err(|err| VideoError::Open(format!("render thread: {err}")))?;

    let wake_ptr = Arc::as_ptr(&shared).cast_mut().cast::<c_void>();
    // SAFETY: `render` is the live context. `on_update` only pokes `Shared::render_wake`;
    // it does not call libmpv, which this callback is forbidden to do. `Video`, then its
    // `Teardown`, keeps `shared` alive until the callback has been cleared.
    // libmpv invokes the callback once from this call, which only sets the wake flag.
    unsafe {
        ffi::mpv_render_context_set_update_callback(render.0, Some(on_update), wake_ptr);
    }

    let (commands_tx, commands_rx) = mpsc::channel();
    let (load_tx, load_rx) = mpsc::channel();
    let event_shared = Arc::clone(&shared);
    let event_path = path_c;
    let event_thread = match std::thread::Builder::new()
        .name("patmos-video-events".to_string())
        .spawn(move || {
            event_loop(
                core,
                event_shared,
                commands_rx,
                event_path,
                thumbnail,
                load_tx,
                user_paused,
                looping,
            );
        }) {
        Ok(thread) => thread,
        Err(err) => {
            shared.stop.store(true, Ordering::Release);
            shared.render_wake.poke();
            let _ = render_thread.join();
            // SAFETY: the render thread has been joined and the event thread never started.
            // Clearing the callback and freeing the context before the core matches `render.h`.
            unsafe {
                ffi::mpv_render_context_set_update_callback(render.0, None, std::ptr::null_mut());
                ffi::mpv_render_context_free(render.0);
                ffi::mpv_terminate_destroy(core.0);
            }
            return Err(VideoError::Open(format!("event thread: {err}")));
        }
    };

    let video = Video {
        core,
        render,
        shared,
        commands: commands_tx,
        threads: Some(Threads {
            event: event_thread,
            render: render_thread,
        }),
    };

    let remaining = deadline.saturating_duration_since(Instant::now());
    match load_rx.recv_timeout(remaining) {
        Ok(LoadOutcome::Ready) => Ok(video),
        Ok(LoadOutcome::Failed(message)) => {
            drop(video);
            Err(VideoError::Open(message))
        }
        Err(_) => {
            drop(video);
            Err(VideoError::Timeout)
        }
    }
}

struct CoreGuard {
    core: *mut MpvHandle,
    render: *mut MpvRenderContext,
}

impl CoreGuard {
    fn create() -> Result<Self, String> {
        // SAFETY: a new core. On the failure paths below, `Drop` is the freer via
        // `mpv_terminate_destroy`. Nothing else aliases this pointer yet.
        let core = unsafe { ffi::mpv_create() };
        if core.is_null() {
            return Err("mpv_create returned null".to_string());
        }
        Ok(Self {
            core,
            render: std::ptr::null_mut(),
        })
    }
}

impl Drop for CoreGuard {
    fn drop(&mut self) {
        // SAFETY: this guard only drops while setup failed, before either worker
        // thread exists. The render context is freed before the core.
        unsafe {
            if !self.render.is_null() {
                ffi::mpv_render_context_free(self.render);
                self.render = std::ptr::null_mut();
            }
            if !self.core.is_null() {
                ffi::mpv_terminate_destroy(self.core);
                self.core = std::ptr::null_mut();
            }
        }
    }
}

pub(crate) fn ensure_runtime() -> Result<(), VideoError> {
    NUMERIC_LOCALE.call_once(|| {
        // SAFETY: `LC_NUMERIC` is the numeric locale category and `"C"` is a permanent
        // locale name. libmpv requires this category to stay C for the life of the
        // process. The previous locale pointer is intentionally ignored.
        unsafe {
            ffi::setlocale(ffi::LC_NUMERIC, c"C".as_ptr());
        }
    });
    let found = ffi::client_version();
    if found.0 > 1 || (found.0 == 1 && found.1 >= 109) {
        Ok(())
    } else {
        Err(VideoError::TooOld { found })
    }
}

fn configure(core: *mut MpvHandle, options: &VideoOptions) -> Result<(), String> {
    for (name, value) in [
        ("config", "no"),
        ("load-scripts", "no"),
        ("vo", "libmpv"),
        ("terminal", "no"),
        ("input-default-bindings", "no"),
        ("input-vo-keyboard", "no"),
        ("osc", "no"),
        ("osd-level", "0"),
        ("sid", "no"),
        ("audio-display", "no"),
        ("idle", "yes"),
        ("keep-open", "yes"),
        ("force-window", "no"),
        ("pause", if options.paused { "yes" } else { "no" }),
        ("loop-file", if options.looping { "inf" } else { "no" }),
        ("volume", &volume_option(options.volume)),
    ] {
        set_option(core, name, value)?;
    }
    // `load-scripts` leaves out only the user's scripts: mpv still starts a Lua thread for
    // each built-in one and a youtube-dl hook, per player. None is of use here. These options
    // came with different mpv releases, so an older libmpv that lacks one keeps that script.
    for name in [
        "ytdl",
        "load-stats-overlay",
        "load-console",
        "load-select",
        "load-positioning",
        "load-commands",
        "load-context-menu",
        "load-auto-profiles",
    ] {
        let _ = set_option(core, name, "no");
    }
    // The GPU decodes and copies the frame back for the software renderer, which frees the
    // CPU the UI and the output share. "safe" keeps to decoders mpv trusts, and mpv falls
    // back to software when none fits the file. An older libmpv without the value decodes in
    // software.
    if set_option(core, "hwdec", "auto-copy-safe").is_err() {
        set_option(core, "hwdec", "no")?;
    }
    if options.silent {
        set_option(core, "aid", "no")?;
    }
    match &options.audio {
        AudioOutput::Null => set_option(core, "ao", "null")?,
        AudioOutput::Device(name) => set_option(core, "audio-device", name)?,
        AudioOutput::Default => {}
    }
    Ok(())
}

fn initialize(core: *mut MpvHandle) -> Result<(), String> {
    // SAFETY: options are set and the core has not been initialized. No file is loaded
    // yet (`idle=yes`), so this does not start playback.
    let code = unsafe { ffi::mpv_initialize(core) };
    mpv_ok(code)
}

fn create_render(core: *mut MpvHandle) -> Result<*mut MpvRenderContext, String> {
    let mut params = [
        ffi::MpvRenderParam {
            kind: ffi::MPV_RENDER_PARAM_API_TYPE,
            data: ffi::RENDER_API_SW.as_ptr().cast_mut().cast(),
        },
        ffi::MpvRenderParam {
            kind: ffi::MPV_RENDER_PARAM_INVALID,
            data: std::ptr::null_mut(),
        },
    ];
    let mut render = std::ptr::null_mut();
    // SAFETY: `core` is initialized. `params` is terminated with `MPV_RENDER_PARAM_INVALID`
    // and the API-type string is the static C string `"sw"`. On success the caller frees
    // `render` before the core.
    let code =
        unsafe { ffi::mpv_render_context_create(&raw mut render, core, params.as_mut_ptr()) };
    if code < 0 {
        return Err(format!(
            "mpv_render_context_create: {}",
            ffi::error_to_string(code)
        ));
    }
    if render.is_null() {
        return Err("mpv_render_context_create returned a null context".to_string());
    }
    Ok(render)
}

#[allow(clippy::too_many_arguments)]
fn event_loop(
    core: Core,
    shared: Arc<Shared>,
    commands: Receiver<Command>,
    path: CString,
    thumbnail: bool,
    load_tx: Sender<LoadOutcome>,
    mut user_paused: bool,
    mut looping: bool,
) {
    let mut load_tx = Some(load_tx);
    if let Err(err) = load_file(core, &path) {
        let _ = load_tx.take().map(|tx| tx.send(LoadOutcome::Failed(err)));
        return;
    }

    let mut startup = Startup::File;
    let mut fade: Option<Fade> = None;
    loop {
        if shared.stop.load(Ordering::Acquire) {
            break;
        }
        while let Ok(command) = commands.try_recv() {
            apply_command(
                core,
                &shared,
                command,
                &mut user_paused,
                &mut looping,
                &mut fade,
            );
        }
        tick_fade(core, &shared, &mut fade);
        refresh(core, &shared, looping);
        advance_thumbnail(core, &shared, thumbnail, &mut startup, &mut load_tx);

        // SAFETY: this thread is the only caller of `mpv_wait_event` on `core`. The
        // event stays valid until the next wait and is fully read before then.
        let event = unsafe { ffi::mpv_wait_event(core.0, LOOP_WAIT_SECS) };
        if event.is_null() {
            continue;
        }
        // SAFETY: `mpv_wait_event` returned a non-null `mpv_event`. For `END_FILE`,
        // `data` is an `mpv_event_end_file` until the next wait.
        let (id, end) = unsafe {
            let event = &*event;
            let end = if event.event_id == ffi::MPV_EVENT_END_FILE && !event.data.is_null() {
                let end = &*event.data.cast::<ffi::MpvEventEndFile>();
                Some((end.reason, end.error))
            } else {
                None
            };
            (event.event_id, end)
        };

        match id {
            ffi::MPV_EVENT_NONE => {}
            ffi::MPV_EVENT_SHUTDOWN => {
                signal(
                    &mut load_tx,
                    LoadOutcome::Failed("mpv shut down before the file loaded".to_string()),
                );
                break;
            }
            ffi::MPV_EVENT_FILE_LOADED => {
                refresh(core, &shared, looping);
                if thumbnail {
                    startup = Startup::Meta;
                } else {
                    signal(&mut load_tx, LoadOutcome::Ready);
                    startup = Startup::Done;
                }
            }
            ffi::MPV_EVENT_END_FILE => {
                if let Some((reason, error)) = end
                    && reason == ffi::MPV_END_FILE_REASON_ERROR
                {
                    let message = ffi::error_to_string(error);
                    lock(&shared.playback).error = Some(message.clone());
                    if !matches!(startup, Startup::Done) {
                        signal(&mut load_tx, LoadOutcome::Failed(message));
                        return;
                    }
                } else if let Some((reason, _)) = end
                    && reason == ffi::MPV_END_FILE_REASON_EOF
                    && !looping
                {
                    lock(&shared.playback).ended = true;
                }
            }
            ffi::MPV_EVENT_VIDEO_RECONFIG => refresh(core, &shared, looping),
            ffi::MPV_EVENT_SEEK => {
                if let Startup::Seek { saw_seek } = &mut startup {
                    *saw_seek = true;
                }
            }
            ffi::MPV_EVENT_PLAYBACK_RESTART => {
                if let Startup::Seek { saw_seek: true } = startup {
                    let mark = arm_frame(&shared);
                    startup = Startup::Frame { mark };
                }
            }
            _ => {}
        }
        advance_thumbnail(core, &shared, thumbnail, &mut startup, &mut load_tx);
    }
}

fn advance_thumbnail(
    core: Core,
    shared: &Shared,
    thumbnail: bool,
    startup: &mut Startup,
    load_tx: &mut Option<Sender<LoadOutcome>>,
) {
    if !thumbnail {
        return;
    }
    match *startup {
        Startup::Meta => {
            let (size, duration) = {
                let playback = lock(&shared.playback);
                (playback.video_size, playback.duration_ms)
            };
            if size[0] == 0 || size[1] == 0 {
                return;
            }
            let Some(duration_ms) = duration else {
                return;
            };
            let at_ms = (duration_ms / 10).min(1_000);
            if seek_to(core, at_ms).is_err() {
                signal(
                    load_tx,
                    LoadOutcome::Failed("could not seek to the thumbnail position".to_string()),
                );
                *startup = Startup::Done;
                return;
            }
            *startup = Startup::Seek { saw_seek: false };
        }
        Startup::Frame { mark } => {
            if shared.frame_gen.load(Ordering::Acquire) > mark {
                signal(load_tx, LoadOutcome::Ready);
                *startup = Startup::Done;
            }
        }
        Startup::File | Startup::Seek { .. } | Startup::Done => {}
    }
}

fn signal(load_tx: &mut Option<Sender<LoadOutcome>>, outcome: LoadOutcome) {
    if let Some(tx) = load_tx.take() {
        let _ = tx.send(outcome);
    }
}

fn apply_command(
    core: Core,
    shared: &Shared,
    command: Command,
    user_paused: &mut bool,
    looping: &mut bool,
    fade: &mut Option<Fade>,
) {
    match command {
        Command::SetPaused(paused) => {
            *user_paused = paused;
            let _ = set_flag(core, c"pause", paused);
            // `paused` is not written here: a later `set_paused` may already have changed it.
            let mut playback = lock(&shared.playback);
            playback.pauses_sent = playback.pauses_sent.saturating_sub(1);
        }
        Command::Restart => {
            let _ = set_flag(core, c"pause", *user_paused);
            {
                let mut playback = lock(&shared.playback);
                playback.note_paused(*user_paused);
                playback.ended = false;
            }
            let _ = seek_to(core, 0);
        }
        Command::Seek(position) => {
            lock(&shared.playback).ended = false;
            let _ = seek_to(core, position);
        }
        Command::SetVolume(volume) => {
            *fade = None;
            let volume = unit_volume(volume);
            let _ = write_volume(core, volume);
            lock(&shared.playback).volume = volume;
        }
        Command::FadeVolume { to, duration } => {
            let from = lock(&shared.playback).volume;
            *fade = Some(Fade {
                from,
                to: unit_volume(to),
                started: Instant::now(),
                duration,
            });
            tick_fade(core, shared, fade);
        }
        Command::SetLooping(value) => {
            *looping = value;
            let _ = set_property_string(core, "loop-file", if value { "inf" } else { "no" });
        }
        Command::SetAudio(audio) => apply_audio(core, &audio),
    }
}

fn apply_audio(core: Core, audio: &AudioOutput) {
    match audio {
        AudioOutput::Null => {
            let _ = set_property_string(core, "ao", "null");
        }
        AudioOutput::Default => {
            let _ = set_property_string(core, "ao", "");
            let _ = set_property_string(core, "audio-device", "auto");
        }
        AudioOutput::Device(name) => {
            let _ = set_property_string(core, "ao", "");
            let _ = set_property_string(core, "audio-device", name);
        }
    }
}

fn tick_fade(core: Core, shared: &Shared, fade: &mut Option<Fade>) {
    let Some(ramp) = fade.as_ref() else {
        return;
    };
    let level = fade_level(ramp.from, ramp.to, ramp.started.elapsed(), ramp.duration);
    let done = ramp.duration.is_zero() || ramp.started.elapsed() >= ramp.duration;
    let _ = write_volume(core, level);
    lock(&shared.playback).volume = level;
    if done {
        *fade = None;
    }
}

fn refresh(core: Core, shared: &Shared, looping: bool) {
    let position_ms = property_f64(core, c"time-pos").and_then(seconds_to_ms);
    let duration_ms = property_f64(core, c"duration").and_then(seconds_to_ms);
    let paused = property_flag(core, c"pause");
    let eof = property_flag(core, c"eof-reached");
    let width = property_u32(core, c"width").or_else(|| property_u32(core, c"dwidth"));
    let height = property_u32(core, c"height").or_else(|| property_u32(core, c"dheight"));

    let mut playback = lock(&shared.playback);
    if let Some(position_ms) = position_ms {
        playback.position_ms = Some(position_ms);
    }
    if let Some(duration_ms) = duration_ms {
        playback.duration_ms = Some(duration_ms);
    }
    if let Some(paused) = paused {
        playback.note_paused(paused);
    }
    if let Some(eof) = eof {
        playback.ended = eof && !looping;
    }
    if let (Some(width), Some(height)) = (width, height) {
        playback.video_size = [width, height];
    }
    let fitted = fit_frame(
        playback.video_size,
        playback.max_render,
        playback.render_size,
    );
    drop(playback);
    store_fitted(shared, fitted);
}

fn arm_frame(shared: &Shared) -> u64 {
    shared.frame_epoch.fetch_add(1, Ordering::AcqRel);
    {
        let mut frames = lock(&shared.frames);
        if let Some(old) = frames.ready.take() {
            retain(&mut frames, old.rgba);
        }
    }
    let mark = shared.frame_gen.load(Ordering::Acquire);
    shared.force_render.store(true, Ordering::Release);
    shared.render_wake.poke();
    mark
}

fn load_file(core: Core, path: &CStr) -> Result<(), String> {
    command(core, &[c"loadfile", path, c"replace"])
}

fn seek_to(core: Core, position_ms: u64) -> Result<(), String> {
    let text = CString::new(format_ms(position_ms)).map_err(|_| "seek position".to_string())?;
    command(core, &[c"seek", text.as_c_str(), c"absolute+exact"])
}

fn command(core: Core, args: &[&CStr]) -> Result<(), String> {
    let mut ptrs: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
    ptrs.push(std::ptr::null());
    // SAFETY: `core` is initialized and this thread is the only client-API caller.
    // `ptrs` is a null-terminated list of C strings that live for the call. mpv copies them.
    let code = unsafe { ffi::mpv_command(core.0, ptrs.as_ptr()) };
    mpv_ok(code)
}

fn render_loop(render: RenderCore, shared: Arc<Shared>) {
    let mut scratch = Scratch::new();
    let mut rendered = [0u32, 0];
    let mut saw_frame = false;
    loop {
        shared.render_wake.wait();
        if shared.stop.load(Ordering::Acquire) {
            break;
        }
        let force = shared.force_render.swap(false, Ordering::AcqRel);
        let (width, height) = unpack_size(shared.fitted.load(Ordering::Acquire));
        if width == 0 || height == 0 {
            if force {
                shared.force_render.store(true, Ordering::Release);
            }
            continue;
        }
        // SAFETY: this thread is the only `mpv_render_*` caller. `Drop` joins it before
        // freeing the context, so `render.0` is live here.
        let flags = unsafe { ffi::mpv_render_context_update(render.0) };
        let new_frame = flags & ffi::MPV_RENDER_UPDATE_FRAME != 0;
        let size_changed = [width, height] != rendered;
        // A size change before the first real frame would copy an empty buffer.
        if !new_frame && !force && !(size_changed && saw_frame) {
            continue;
        }
        scratch.ensure(width, height);
        let epoch = shared.frame_epoch.load(Ordering::Acquire);
        let code = scratch.render(render.0);
        if code < 0 {
            if force {
                shared.force_render.store(true, Ordering::Release);
            }
            continue;
        }
        if shared.frame_epoch.load(Ordering::Acquire) != epoch {
            if force {
                shared.force_render.store(true, Ordering::Release);
                shared.render_wake.poke();
            }
            continue;
        }
        rendered = [width, height];
        if new_frame || force {
            saw_frame = true;
        }
        if let Some(sink) = &shared.sink {
            let stride = scratch.stride;
            sink.frame([width, height], scratch.opaque_rows(), stride);
            shared.frame_gen.fetch_add(1, Ordering::Release);
            (shared.on_frame)();
            continue;
        }
        let mut rgba = {
            let mut frames = lock(&shared.frames);
            take_spare(&mut frames, scratch.tight_len())
        };
        scratch.copy_rgba(&mut rgba);
        {
            let frame = Frame {
                size: [width, height],
                rgba,
            };
            let mut frames = lock(&shared.frames);
            if let Some(old) = frames.ready.replace(frame) {
                retain(&mut frames, old.rgba);
            }
        }
        shared.frame_gen.fetch_add(1, Ordering::Release);
        (shared.on_frame)();
    }
}

extern "C" fn on_update(ctx: *mut c_void) {
    if ctx.is_null() {
        return;
    }
    // SAFETY: `ctx` is `Arc<Shared>::as_ptr()` from `open_until`. That `Arc` stays
    // alive in `Video`, then in `Teardown`, which clears this callback before letting go.
    // The callback must not call libmpv; `poke` only signals a condition variable.
    let shared = unsafe { &*ctx.cast::<Shared>() };
    shared.render_wake.poke();
}

fn store_fitted(shared: &Shared, fitted: [u32; 2]) {
    let packed = pack_size(fitted[0], fitted[1]);
    let previous = shared.fitted.swap(packed, Ordering::AcqRel);
    if previous != packed {
        shared.render_wake.poke();
    }
}

impl Shared {
    fn new(
        options: VideoOptions,
        on_frame: Box<dyn Fn() + Send + Sync>,
        sink: Option<Arc<dyn FrameSink>>,
    ) -> Self {
        Self {
            stop: AtomicBool::new(false),
            render_wake: Wake::new(),
            force_render: AtomicBool::new(false),
            frame_epoch: AtomicU64::new(0),
            frame_gen: AtomicU64::new(0),
            fitted: AtomicU64::new(0),
            frames: Mutex::new(Frames {
                ready: None,
                spare: Vec::new(),
            }),
            playback: Mutex::new(Playback {
                position_ms: None,
                duration_ms: None,
                paused: options.paused,
                pauses_sent: 0,
                ended: false,
                error: None,
                video_size: [0, 0],
                render_size: [u32::MAX, u32::MAX],
                max_render: options.max_render,
                volume: unit_volume(options.volume),
            }),
            on_frame,
            sink,
        }
    }
}

struct Wake {
    ready: Mutex<bool>,
    cv: Condvar,
}

impl Wake {
    fn new() -> Self {
        Self {
            ready: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    fn poke(&self) {
        *lock(&self.ready) = true;
        self.cv.notify_one();
    }

    fn wait(&self) {
        let mut ready = lock(&self.ready);
        while !*ready {
            ready = self
                .cv
                .wait(ready)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        *ready = false;
    }
}

fn retain(frames: &mut Frames, mut rgba: Vec<u8>) {
    if frames.spare.len() >= POOL_LIMIT {
        return;
    }
    rgba.clear();
    frames.spare.push(rgba);
}

fn take_spare(frames: &mut Frames, len: usize) -> Vec<u8> {
    let mut buf = frames.spare.pop().unwrap_or_default();
    buf.resize(len, 0);
    buf
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn pack_size(width: u32, height: u32) -> u64 {
    (u64::from(width) << 32) | u64::from(height)
}

fn unpack_size(packed: u64) -> (u32, u32) {
    ((packed >> 32) as u32, packed as u32)
}

/// Fits `video` inside both caps without scaling up.
fn fit_frame(video: [u32; 2], max_render: [u32; 2], render_size: [u32; 2]) -> [u32; 2] {
    fit_into(fit_into(video, max_render), render_size)
}

fn fit_into(video: [u32; 2], cap: [u32; 2]) -> [u32; 2] {
    if video[0] == 0 || video[1] == 0 || cap[0] == 0 || cap[1] == 0 {
        return [0, 0];
    }
    if video[0] <= cap[0] && video[1] <= cap[1] {
        return video;
    }
    let by_width = u64::from(cap[0]) * u64::from(video[1]);
    let by_height = u64::from(cap[1]) * u64::from(video[0]);
    if by_width <= by_height {
        let height = u32::try_from(by_width / u64::from(video[0])).unwrap_or(1);
        [cap[0].max(1), height.max(1)]
    } else {
        let width = u32::try_from(by_height / u64::from(video[1])).unwrap_or(1);
        [width.max(1), cap[1].max(1)]
    }
}

fn fade_level(from: f32, to: f32, elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() || elapsed >= duration {
        return to;
    }
    let t = elapsed.as_secs_f64() / duration.as_secs_f64();
    let level = from + (to - from) * t as f32;
    unit_volume(level)
}

fn unit_volume(volume: f32) -> f32 {
    if volume.is_finite() {
        volume.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(crate) fn volume_option(volume: f32) -> String {
    format!("{:.3}", f64::from(unit_volume(volume)) * 100.0)
}

fn format_ms(position_ms: u64) -> String {
    format!("{}.{:03}", position_ms / 1000, position_ms % 1000)
}

fn seconds_to_ms(seconds: f64) -> Option<u64> {
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    Some((seconds * 1000.0).round() as u64)
}

fn path_cstring(path: &Path) -> Result<CString, String> {
    #[cfg(unix)]
    let bytes = {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes().to_vec()
    };
    #[cfg(not(unix))]
    let bytes = path
        .to_str()
        .ok_or_else(|| "path is not Unicode".to_string())?
        .as_bytes()
        .to_vec();
    CString::new(bytes).map_err(|_| "path contains an interior nul".to_string())
}

pub(crate) fn set_option(core: *mut MpvHandle, name: &str, value: &str) -> Result<(), String> {
    let name_c = CString::new(name).map_err(|_| format!("{name} contains a nul"))?;
    let value_c = CString::new(value).map_err(|_| format!("{name} value contains a nul"))?;
    // SAFETY: the core exists and is not initialized, which is when
    // `mpv_set_option_string` takes effect. Both strings outlive the call and mpv copies them.
    let code = unsafe { ffi::mpv_set_option_string(core, name_c.as_ptr(), value_c.as_ptr()) };
    if code < 0 {
        Err(format!("{name}={value}: {}", ffi::error_to_string(code)))
    } else {
        Ok(())
    }
}

fn set_property_string(core: Core, name: &str, value: &str) -> Result<(), String> {
    let name_c = CString::new(name).map_err(|_| format!("{name} contains a nul"))?;
    let value_c = CString::new(value).map_err(|_| format!("{name} value contains a nul"))?;
    // SAFETY: the event thread owns `core`. Both strings outlive the call and mpv copies them.
    let code = unsafe { ffi::mpv_set_property_string(core.0, name_c.as_ptr(), value_c.as_ptr()) };
    if code < 0 {
        Err(format!("{name}: {}", ffi::error_to_string(code)))
    } else {
        Ok(())
    }
}

fn set_flag(core: Core, name: &CStr, on: bool) -> Result<(), String> {
    let mut value: c_int = i32::from(on);
    // SAFETY: the event thread owns `core`. `name` is a C string. `value` is a writable
    // `c_int`, which is what `MPV_FORMAT_FLAG` writes. mpv does not keep the pointer.
    let code = unsafe {
        ffi::mpv_set_property(
            core.0,
            name.as_ptr(),
            ffi::MPV_FORMAT_FLAG,
            (&raw mut value).cast(),
        )
    };
    mpv_ok(code)
}

fn write_volume(core: Core, volume: f32) -> Result<(), String> {
    let mut value = f64::from(unit_volume(volume)) * 100.0;
    // SAFETY: same contract as `set_flag`, for `MPV_FORMAT_DOUBLE`.
    let code = unsafe {
        ffi::mpv_set_property(
            core.0,
            c"volume".as_ptr(),
            ffi::MPV_FORMAT_DOUBLE,
            (&raw mut value).cast(),
        )
    };
    mpv_ok(code)
}

fn property_f64(core: Core, name: &CStr) -> Option<f64> {
    let mut value = 0.0f64;
    // SAFETY: the event thread owns `core`. `name` is a C string. `value` is a writable
    // `f64`, which is what `MPV_FORMAT_DOUBLE` writes. mpv does not keep the pointer.
    let code = unsafe {
        ffi::mpv_get_property(
            core.0,
            name.as_ptr(),
            ffi::MPV_FORMAT_DOUBLE,
            (&raw mut value).cast(),
        )
    };
    (code >= 0).then_some(value)
}

fn property_flag(core: Core, name: &CStr) -> Option<bool> {
    let mut value: c_int = 0;
    // SAFETY: same contract as `property_f64`, for `MPV_FORMAT_FLAG`.
    let code = unsafe {
        ffi::mpv_get_property(
            core.0,
            name.as_ptr(),
            ffi::MPV_FORMAT_FLAG,
            (&raw mut value).cast(),
        )
    };
    (code >= 0).then_some(value != 0)
}

fn property_u32(core: Core, name: &CStr) -> Option<u32> {
    let mut value = 0i64;
    // SAFETY: same contract as `property_f64`, for `MPV_FORMAT_INT64`.
    let code = unsafe {
        ffi::mpv_get_property(
            core.0,
            name.as_ptr(),
            ffi::MPV_FORMAT_INT64,
            (&raw mut value).cast(),
        )
    };
    if code < 0 {
        return None;
    }
    u32::try_from(value).ok().filter(|value| *value > 0)
}

fn mpv_ok(code: c_int) -> Result<(), String> {
    if code < 0 {
        Err(ffi::error_to_string(code))
    } else {
        Ok(())
    }
}

struct Scratch {
    storage: Vec<u8>,
    offset: usize,
    stride: usize,
    width: u32,
    height: u32,
}

impl Scratch {
    fn new() -> Self {
        Self {
            storage: Vec::new(),
            offset: 0,
            stride: 0,
            width: 0,
            height: 0,
        }
    }

    fn ensure(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height && !self.storage.is_empty() {
            return;
        }
        let stride = (width as usize).saturating_mul(4).next_multiple_of(64);
        let bytes = stride.saturating_mul(height as usize).saturating_add(64);
        self.storage = vec![0; bytes];
        let addr = self.storage.as_ptr() as usize;
        self.offset = addr.wrapping_neg() & 63;
        self.stride = stride;
        self.width = width;
        self.height = height;
    }

    fn tight_len(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }

    fn pixels(&mut self) -> *mut u8 {
        let offset = self.offset;
        // SAFETY: `ensure` allocated `stride * height + 64` bytes and `offset` is at most 63,
        // so the address is inside the allocation and 64-byte aligned.
        unsafe { self.storage.as_mut_ptr().add(offset) }
    }

    fn render(&mut self, ctx: *mut MpvRenderContext) -> c_int {
        let (Ok(width), Ok(height)) = (i32::try_from(self.width), i32::try_from(self.height))
        else {
            return -1;
        };
        let mut size = [width, height];
        let mut stride = self.stride;
        let pixels = self.pixels();
        let mut params = [
            ffi::MpvRenderParam {
                kind: ffi::MPV_RENDER_PARAM_SW_SIZE,
                data: size.as_mut_ptr().cast(),
            },
            ffi::MpvRenderParam {
                kind: ffi::MPV_RENDER_PARAM_SW_FORMAT,
                data: ffi::SW_FORMAT_RGB0.as_ptr().cast_mut().cast(),
            },
            ffi::MpvRenderParam {
                kind: ffi::MPV_RENDER_PARAM_SW_STRIDE,
                data: (&raw mut stride).cast(),
            },
            ffi::MpvRenderParam {
                kind: ffi::MPV_RENDER_PARAM_SW_POINTER,
                data: pixels.cast(),
            },
            ffi::MpvRenderParam {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        // SAFETY: `ctx` is the live render context of this thread. `size` and `stride` are
        // locals, the format is the static C string `"rgb0"`, and `pixels` is 64-byte aligned
        // inside `storage`. libmpv only uses them for the duration of the call. The unused
        // fourth byte of `"rgb0"` is set to 255 in `copy_rgba`.
        unsafe { ffi::mpv_render_context_render(ctx, params.as_mut_ptr()) }
    }

    /// The rendered rows with each fourth byte set to 255: `height` rows of `stride` bytes.
    fn opaque_rows(&mut self) -> &[u8] {
        let len = self.stride * self.height as usize;
        let rows = &mut self.storage[self.offset..self.offset + len];
        let (pixels, _) = rows.as_chunks_mut::<4>();
        for pixel in pixels {
            pixel[3] = 255;
        }
        rows
    }

    fn copy_rgba(&self, dest: &mut [u8]) {
        let width = self.width as usize;
        let row = width * 4;
        for y in 0..self.height as usize {
            let src = self.offset + y * self.stride;
            let dst = y * row;
            dest[dst..dst + row].copy_from_slice(&self.storage[src..src + row]);
        }
        let (pixels, _) = dest.as_chunks_mut::<4>();
        for pixel in pixels {
            pixel[3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EXIT_WAIT, Scratch, Video, fade_level, fit_frame, wait_closed};
    use crate::{AudioOutput, VideoOptions};
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Duration;

    fn playing_clip() -> Video {
        let clip = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/tiny.mp4");
        let options = VideoOptions {
            looping: true,
            silent: true,
            volume: 0.0,
            audio: AudioOutput::Null,
            max_render: [320, 180],
            paused: false,
        };
        Video::open(&clip, options, Box::new(|| {})).expect("open")
    }

    #[test]
    fn a_closing_video_keeps_its_state_until_mpv_can_no_longer_call_back() {
        let mut video = playing_clip();
        let shared = Arc::downgrade(&video.shared);
        let mut teardown = video.stop().expect("first stop");
        drop(video);
        let threads = teardown.threads.take().expect("threads");
        threads.render.join().expect("render thread");
        threads.event.join().expect("event thread");
        // The update callback is still set here, and points into the shared state.
        assert!(shared.upgrade().is_some());
        drop(teardown);
        assert!(shared.upgrade().is_none());
    }

    #[test]
    fn waiting_at_exit_ends_when_the_dropped_video_is_freed() {
        let video = playing_clip();
        let shared = Arc::downgrade(&video.shared);
        drop(video);
        assert!(wait_closed(EXIT_WAIT));
        assert!(shared.upgrade().is_none());
    }

    #[test]
    fn a_pause_is_known_at_once_and_an_older_answer_does_not_undo_it() {
        let video = playing_clip();
        for paused in [true, false, true, false, true] {
            video.set_paused(paused);
            assert_eq!(video.is_paused(), paused);
        }
        // Across many rounds of the event thread, which reads the state from mpv in each.
        let until = std::time::Instant::now() + Duration::from_millis(400);
        while std::time::Instant::now() < until {
            assert!(video.is_paused(), "the last request holds");
        }
    }

    #[test]
    fn opaque_rows_give_every_pixel_full_alpha() {
        // mpv writes `rgb0`: the fourth byte of each pixel is undefined.
        let mut scratch = Scratch::new();
        scratch.ensure(3, 2);
        let stride = scratch.stride;
        let rows = scratch.opaque_rows();
        assert_eq!(rows.len(), stride * 2);
        assert!(rows.chunks(4).all(|pixel| pixel[3] == 255));
        assert!(rows.chunks(4).all(|pixel| pixel[..3] == [0, 0, 0]));
    }

    #[test]
    fn fit_keeps_aspect_and_does_not_scale_up() {
        assert_eq!(
            fit_frame([160, 90], [320, 180], [u32::MAX, u32::MAX]),
            [160, 90]
        );
        assert_eq!(
            fit_frame([1920, 1080], [320, 180], [u32::MAX, u32::MAX]),
            [320, 180]
        );
        assert_eq!(fit_frame([1920, 1080], [100, 100], [50, 40]), [50, 28]);
    }

    #[test]
    fn fade_reaches_the_target_at_the_end_of_the_ramp() {
        assert_eq!(
            fade_level(1.0, 0.0, Duration::ZERO, Duration::from_millis(300)),
            1.0
        );
        let mid = fade_level(
            1.0,
            0.0,
            Duration::from_millis(150),
            Duration::from_millis(300),
        );
        assert!((mid - 0.5).abs() < 0.02, "{mid}");
        assert_eq!(
            fade_level(
                1.0,
                0.0,
                Duration::from_millis(300),
                Duration::from_millis(300)
            ),
            0.0
        );
    }
}
