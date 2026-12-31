//! The live video item's mpv handle.
//!
//! `App` owns the handle (and at most one fading out). Only textures go in [`Shared`], so the
//! deferred output viewport never touches mpv. [`Video::open`] runs on a worker thread.

use super::video_texture::{VideoTarget, frame_image};
use eframe::egui_wgpu::RenderState;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::Fade;
use patmos_library::{ItemId, VideoEnd};
use patmos_video::{AudioOutput, Video, VideoError, VideoOptions};

use super::live::VideoCommand;
use super::shared::{Shared, with_shared};

/// Largest frame a live video renders. Background videos stay at 1920×1080.
const MAX_RENDER: [u32; 2] = [3840, 2160];

/// How a restored or newly chosen video is opened.
///
/// `volume` is the handle level (the saved percent divided by 100, or 0 while muted).
/// `audio` is the saved device, or the system default. Background videos do not use this:
/// they open silent, at volume 0, on [`AudioOutput::Null`]. Tests open no device either
/// (`live_audio`).
pub(in crate::app) fn video_options(
    end: VideoEnd,
    paused: bool,
    volume: f32,
    audio: AudioOutput,
) -> VideoOptions {
    VideoOptions {
        looping: end == VideoEnd::Loop,
        silent: false,
        volume,
        audio,
        max_render: MAX_RENDER,
        paused,
    }
}

/// A crash-restored video starts paused at 0. A click starts playing.
pub(in crate::app) fn restored_video_starts_paused(restored_video: bool) -> bool {
    restored_video
}

struct Opened {
    item: ItemId,
    token: u64,
    result: Result<Video, VideoError>,
}

struct Opening {
    item: ItemId,
    token: u64,
    cancel: Arc<AtomicBool>,
    name: String,
    /// Failure puts the previous item back. Recovery leaves the video live.
    rollback: bool,
    target: Option<VideoTarget>,
}

struct Player {
    item: ItemId,
    name: String,
    video: Video,
    /// Black flag last applied to this handle.
    black: bool,
    /// Pause once the volume fade to silence has finished.
    pause_at: Option<Instant>,
    /// The operator asked for pause. Preto's own pause does not set this.
    was_paused: bool,
    noted_error: bool,
    /// Frames go straight to the GPU. `None` (no wgpu): they come through `take_frame`.
    target: Option<VideoTarget>,
}

enum Poll {
    Ready {
        item: ItemId,
        video: Video,
        target: Option<Box<VideoTarget>>,
    },
    Failed {
        item: ItemId,
        name: String,
        rollback: bool,
        error: String,
    },
}

pub(in crate::app) struct LiveVideos {
    tx: Sender<Opened>,
    rx: Receiver<Opened>,
    opening: Option<Opening>,
    next_token: u64,
    player: Option<Player>,
    /// An open that failed for this item. A click clears it and tries again.
    failed: Option<ItemId>,
    /// When the one fading-out handle will be gone. A second leave stops at once.
    fading_until: Option<Instant>,
    /// Keep painting after a seek or a pause, so the new frame and the button catch up.
    wake_until: Option<Instant>,
    /// Level the handle returns to after mute is off, black ends, or a duck ends.
    /// Mute stores 0 here. The persisted percent stays on the sound settings.
    audible: f32,
    /// The GPU the frames go to, set by the first frame. Without it frames go through the CPU.
    gpu: Option<RenderState>,
}

impl LiveVideos {
    pub(in crate::app) fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            opening: None,
            next_token: 1,
            player: None,
            gpu: None,
            failed: None,
            fading_until: None,
            wake_until: None,
            audible: 1.0,
        }
    }

    /// Remember the level a live video should play at, and apply it when one is open.
    ///
    /// Black and the duck fade keep a positive level off the handle until they finish.
    /// Mute passes `volume` 0, so the handle goes quiet at once and the stored percent
    /// (kept by the caller) is what unmuting plays.
    pub(in crate::app) fn apply_sound(&mut self, volume: f32, audio: &AudioOutput) {
        self.audible = volume.clamp(0.0, 1.0);
        let Some(player) = &self.player else {
            return;
        };
        player.video.set_audio(audio);
        let holding_silence = player.black || player.pause_at.is_some();
        if holding_silence && self.audible > 0.0 {
            return;
        }
        player.video.set_volume(self.audible);
    }

    /// Playhead for the right-column seek bar. `None` when this item has no handle yet.
    pub(in crate::app) fn transport(&self, item: ItemId) -> Option<VideoTransport> {
        let player = self.player.as_ref()?;
        if player.item != item {
            return None;
        }
        Some(VideoTransport {
            paused: player.video.is_paused(),
            position_ms: player.video.position_ms().unwrap_or(0),
            duration_ms: player.video.duration_ms().unwrap_or(0),
        })
    }

    /// Looping follows the end action. Safe on the UI thread: it only posts to the event thread.
    pub(in crate::app) fn set_looping(&self, item: ItemId, looping: bool) {
        if let Some(player) = &self.player
            && player.item == item
        {
            player.video.set_looping(looping);
        }
    }

    pub(in crate::app) fn has_player(&self, item: ItemId) -> bool {
        self.player
            .as_ref()
            .is_some_and(|player| player.item == item)
    }

    /// The live handle's volume, for tests that check silence after Preto.
    #[cfg(test)]
    pub(in crate::app) fn live_volume(&self) -> Option<f32> {
        self.player.as_ref().map(|player| player.video.volume())
    }

    /// A file was repaired: the video that could not open may be tried again.
    pub(in crate::app) fn forget_failure(&mut self) {
        self.failed = None;
    }

    pub(in crate::app) fn is_opening(&self) -> bool {
        self.opening.is_some()
    }

    pub(in crate::app) fn is_opening_item(&self, item: ItemId) -> bool {
        self.opening.as_ref().is_some_and(|job| job.item == item)
    }

    fn cancel_opening(&mut self) {
        if let Some(job) = self.opening.take() {
            job.cancel.store(true, Ordering::Release);
        }
    }

    /// Fade the playing handle to silence and pause it, so a new open does not talk over it.
    ///
    /// Returns whether it was playing and should resume if the open fails.
    pub(in crate::app) fn duck(&mut self) -> bool {
        let Some(player) = &mut self.player else {
            return false;
        };
        if player.black || player.video.is_paused() {
            return false;
        }
        player.video.fade_volume(0.0, Fade::DURATION);
        player.pause_at = Some(Instant::now() + Fade::DURATION);
        true
    }

    pub(in crate::app) fn unduck(&mut self) {
        let Some(player) = &mut self.player else {
            return;
        };
        player.pause_at = None;
        player.video.set_paused(false);
        player.video.fade_volume(self.audible, Fade::DURATION);
    }

    /// Drop the in-flight open and fade the handle out. At most one fade runs.
    pub(in crate::app) fn leave(&mut self) {
        self.cancel_opening();
        self.failed = None;
        if let Some(player) = self.player.take() {
            self.fade_out(player.video);
        }
    }

    fn fade_out(&mut self, video: Video) {
        let now = Instant::now();
        if self.fading_until.is_some_and(|until| until > now) {
            drop(video);
            return;
        }
        self.fading_until = Some(now + Fade::DURATION);
        video.fade_out(Fade::DURATION);
    }

    /// Gives new players the GPU, so their frames skip the UI thread.
    pub(in crate::app) fn use_gpu(&mut self, gpu: &RenderState) {
        self.gpu = Some(gpu.clone());
    }

    pub(in crate::app) fn spawn(
        &mut self,
        item: ItemId,
        path: PathBuf,
        options: VideoOptions,
        name: String,
        rollback: bool,
        wake: Box<dyn Fn() + Send + Sync>,
    ) -> bool {
        self.cancel_opening();
        self.failed = None;
        let token = self.next_token;
        self.next_token = self.next_token.wrapping_add(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_worker = Arc::clone(&cancel);
        let tx = self.tx.clone();
        let target = self
            .gpu
            .as_ref()
            .map(|gpu| VideoTarget::new(gpu, format!("live-video-{}", item.0)));
        let sink = target.as_ref().map(VideoTarget::sink);
        // `open` blocks, so it never runs on the UI thread. A cancel drops the handle here.
        std::thread::spawn(move || {
            let result = match sink {
                Some(sink) => Video::open_into(&path, options, wake, sink),
                None => Video::open(&path, options, wake),
            };
            if cancel_worker.load(Ordering::Acquire) {
                drop(result);
                return;
            }
            let _ = tx.send(Opened {
                item,
                token,
                result,
            });
        });
        self.opening = Some(Opening {
            item,
            token,
            cancel,
            name,
            rollback,
            target,
        });
        true
    }

    fn poll(&mut self) -> Option<Poll> {
        while let Ok(opened) = self.rx.try_recv() {
            let matches = self
                .opening
                .as_ref()
                .is_some_and(|job| job.token == opened.token && job.item == opened.item);
            if !matches {
                drop(opened.result);
                continue;
            }
            let job = self.opening.take().expect("matched opening");
            return Some(match opened.result {
                Ok(video) => Poll::Ready {
                    item: job.item,
                    video,
                    target: job.target.map(Box::new),
                },
                Err(err) => Poll::Failed {
                    item: job.item,
                    name: job.name,
                    rollback: job.rollback,
                    error: err.to_string(),
                },
            });
        }
        None
    }

    fn attach(
        &mut self,
        item: ItemId,
        name: String,
        video: Video,
        black: bool,
        target: Option<VideoTarget>,
    ) {
        if let Some(old) = self.player.take() {
            self.fade_out(old.video);
        }
        let was_paused = video.is_paused();
        if black {
            video.set_volume(0.0);
            video.set_paused(true);
        }
        self.player = Some(Player {
            item,
            name,
            video,
            black,
            pause_at: None,
            was_paused,
            noted_error: false,
            target,
        });
        self.failed = None;
    }

    fn player_is_current(&self, item: ItemId) -> bool {
        self.has_player(item)
    }

    fn apply_black(&mut self, black: bool) {
        let Some(player) = &mut self.player else {
            return;
        };
        if player.black == black {
            return;
        }
        player.black = black;
        if black {
            player.was_paused = player.video.is_paused();
            player.video.fade_volume(0.0, Fade::DURATION);
            player.pause_at = Some(Instant::now() + Fade::DURATION);
        } else {
            player.pause_at = None;
            if player.was_paused {
                player.video.set_volume(self.audible);
                player.video.set_paused(true);
            } else {
                player.video.set_paused(false);
                player.video.fade_volume(self.audible, Fade::DURATION);
            }
        }
    }

    fn drive_pause(&mut self, now: Instant) -> Option<Duration> {
        let player = self.player.as_mut()?;
        let at = player.pause_at?;
        if now >= at {
            player.video.set_paused(true);
            player.pause_at = None;
            None
        } else {
            Some(at.saturating_duration_since(now))
        }
    }

    fn take_error(&mut self) -> Option<String> {
        let player = self.player.as_mut()?;
        if player.noted_error {
            return None;
        }
        let error = player.video.error()?;
        player.noted_error = true;
        log::warn!("live video {}: {error}", player.item.0);
        player.video.set_paused(true);
        Some(player.name.clone())
    }

    /// The handle is open, has no error and is not at the end: it plays, or was restarted.
    fn playing_again(&self) -> bool {
        self.player.as_ref().is_some_and(|player| {
            !player.noted_error && player.video.error().is_none() && !player.video.ended()
        })
    }

    fn ended(&self) -> bool {
        self.player
            .as_ref()
            .is_some_and(|player| player.video.ended())
    }

    fn apply_commands(&mut self, commands: Vec<VideoCommand>) {
        if self.player.is_none() || commands.is_empty() {
            return;
        }
        self.wake_until = Some(Instant::now() + Duration::from_millis(400));
        let Some(player) = &mut self.player else {
            return;
        };
        for command in commands {
            if command == VideoCommand::PlayPause && player.black {
                player.was_paused = !player.was_paused;
                player.video.set_paused(true);
                player.video.set_volume(0.0);
            } else {
                apply_video_command(&player.video, command);
                if command == VideoCommand::PlayPause {
                    player.was_paused = player.video.is_paused();
                }
            }
        }
    }

    fn take_frame(&mut self) -> Option<(ItemId, patmos_video::Frame)> {
        let player = self.player.as_mut()?;
        let frame = player.video.take_frame()?;
        Some((player.item, frame))
    }

    /// The current player's GPU target and item, when its frames go straight to the GPU.
    fn target(&mut self) -> Option<(ItemId, &mut VideoTarget)> {
        let player = self.player.as_mut()?;
        let item = player.item;
        player.target.as_mut().map(|target| (item, target))
    }

    fn recycle(&self, frame: patmos_video::Frame) {
        if let Some(player) = &self.player {
            player.video.recycle(frame);
        }
    }

    fn set_render_size(&self, size: [u32; 2]) {
        if let Some(player) = &self.player {
            player.video.set_render_size(size);
        }
    }

    pub(in crate::app) fn wants_repaint(&self) -> bool {
        if self.opening.is_some() {
            return true;
        }
        if self.wake_until.is_some_and(|until| Instant::now() < until) {
            return true;
        }
        let Some(player) = &self.player else {
            return false;
        };
        player.pause_at.is_some()
    }

    fn is_playing(&self) -> bool {
        self.player.as_ref().is_some_and(|player| {
            !player.video.is_paused() && player.video.error().is_none() && !player.video.ended()
        })
    }
}

fn apply_video_command(video: &Video, command: VideoCommand) {
    match command {
        VideoCommand::PlayPause => video.set_paused(!video.is_paused()),
        VideoCommand::Restart => video.restart(),
        VideoCommand::SeekBy(delta) => {
            let position = video.position_ms().unwrap_or(0) as i64;
            let next = position + delta;
            video.seek_ms(next.max(0) as u64);
        }
        VideoCommand::SeekTo(position) => video.seek_ms(position),
    }
}

/// What the right column draws for one video item.
pub(in crate::app) struct VideoControls {
    pub(in crate::app) item: ItemId,
    pub(in crate::app) end: VideoEnd,
    /// The video's own level, 0 to 100.
    pub(in crate::app) volume: u8,
    /// This item is the one on the output.
    pub(in crate::app) live: bool,
    pub(in crate::app) paused: bool,
    pub(in crate::app) position_ms: u64,
    pub(in crate::app) duration_ms: u64,
    /// A handle is open, so play, seek and restart reach it.
    pub(in crate::app) ready: bool,
}

/// Playhead copied off the handle for one frame of the seek bar.
pub(in crate::app) struct VideoTransport {
    pub(in crate::app) paused: bool,
    pub(in crate::app) position_ms: u64,
    pub(in crate::app) duration_ms: u64,
}

/// The previous item, held aside until the new video's open succeeds or fails.
pub(in crate::app) struct ParkedLive {
    pub(in crate::app) item: Option<ItemId>,
    pub(in crate::app) song: Option<patmos_core::Song>,
    pub(in crate::app) lines: usize,
    pub(in crate::app) state: super::live::Live,
    pub(in crate::app) resume: bool,
}

/// How often the window looks at a playing video that sent no frame.
const PLAYING_CHECK: Duration = Duration::from_millis(33);

impl super::PatmosApp {
    /// The sound output of the live video.
    ///
    /// Tests play on mpv's null output. Opening the machine's real one held mpv for seconds when
    /// many tests did it at once, and every command to the player waited for it, so Preto and
    /// pause tests failed by their time limits.
    fn live_audio(&self) -> AudioOutput {
        if cfg!(test) {
            AudioOutput::Null
        } else {
            self.sound.audio_output()
        }
    }

    pub(in crate::app) fn pump_live_video(&mut self, ctx: &egui::Context) {
        self.obs_pump_test(ctx);
        let now = Instant::now();
        if let Some(left) = self.live_videos.drive_pause(now) {
            ctx.request_repaint_after(left);
            ctx.request_repaint_of(self.output_id);
        }
        if let Some(polled) = self.live_videos.poll() {
            match polled {
                Poll::Ready {
                    item,
                    video,
                    target,
                } => self.attach_opened_video(ctx, item, video, target.map(|target| *target)),
                Poll::Failed {
                    item,
                    name,
                    rollback,
                    error,
                } => self.fail_opened_video(ctx, item, &name, rollback, &error),
            }
        }
        self.note_video_end(ctx);
        self.sync_video_black();
        self.drain_video_commands();
        self.render_live_video();
        self.upload_live_frame(ctx);
        self.reap_video_frames();
        self.ensure_restored_video(ctx);
        if self.live_videos.is_playing() {
            // Each new frame wakes both windows by itself. This turn is for what no frame
            // tells: the end of the file, or an error.
            ctx.request_repaint_after(PLAYING_CHECK);
        }
        if self.live_videos.wants_repaint() {
            ctx.request_repaint_after(Duration::from_millis(16));
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(self.output_id);
        }
    }

    fn attach_opened_video(
        &mut self,
        ctx: &egui::Context,
        item: ItemId,
        video: Video,
        target: Option<VideoTarget>,
    ) {
        let wanted = with_shared(&self.shared, |shared| {
            matches!(
                &shared.live,
                Some(super::live::Live::Video { item: live, .. }) if *live == item
            )
        });
        if !wanted {
            drop(video);
            self.parked = None;
            return;
        }
        let name = self.live_media_name();
        let black = with_shared(&self.shared, |shared| {
            matches!(
                &shared.live,
                Some(super::live::Live::Video { black: true, .. })
            )
        });
        self.live_videos.attach(item, name, video, black, target);
        let volume = self.video_level(item);
        let audio = self.live_audio();
        self.live_videos.apply_sound(volume, &audio);
        self.parked = None;
        self.restore_paused = false;
        with_shared(&self.shared, |shared| {
            if shared.auto.is_running() {
                shared.auto.toggle(Instant::now());
            }
        });
        self.persist();
        ctx.request_repaint();
        ctx.request_repaint_of(self.output_id);
    }

    fn fail_opened_video(
        &mut self,
        ctx: &egui::Context,
        item: ItemId,
        name: &str,
        rollback: bool,
        error: &str,
    ) {
        log::warn!("live video {}: {error}", item.0);
        self.notice_video_open_failed(name);
        if rollback {
            self.rollback_live(ctx);
            return;
        }
        self.live_videos.failed = Some(item);
    }

    fn note_video_end(&mut self, ctx: &egui::Context) {
        let Some(item) = self.live else {
            return;
        };
        if !self.live_videos.player_is_current(item) {
            return;
        }
        if let Some(name) = self.live_videos.take_error() {
            self.notice_video_open_failed(&name);
            self.mark_video_ended(ctx);
            return;
        }
        if self.live_videos.ended() {
            self.mark_video_ended(ctx);
        } else if self.live_videos.playing_again() {
            self.mark_video_playing_again(ctx);
        }
    }

    /// A restart or a seek took an ended video off its last frame: bring the picture back.
    fn mark_video_playing_again(&mut self, ctx: &egui::Context) {
        let output_id = self.output_id;
        let changed = with_shared(&self.shared, |shared| {
            let live = shared.live.as_mut()?;
            let before = live.output();
            if !live.clear_ended() {
                return None;
            }
            let after = live.output();
            shared.remote_dirty = true;
            if before != after {
                super::shared::retarget(shared, after);
            }
            Some(())
        });
        if changed.is_some() {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
    }

    fn mark_video_ended(&mut self, ctx: &egui::Context) {
        let output_id = self.output_id;
        let ended = with_shared(&self.shared, |shared| {
            let (before, after, end) = {
                let live = shared.live.as_mut()?;
                let before = live.output();
                let end = live.video_end()?;
                if !live.set_ended() {
                    return None;
                }
                (before, live.output(), end)
            };
            // End publishes even when the picture stays (hold last frame).
            shared.remote_dirty = true;
            let picture_changed = before != after;
            if picture_changed {
                super::shared::retarget(shared, after);
            }
            Some((end, picture_changed))
        });
        let Some((end, picture_changed)) = ended else {
            return;
        };
        if picture_changed {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
        self.obs_video_ended(end);
    }

    fn sync_video_black(&mut self) {
        let black = with_shared(&self.shared, |shared| match &shared.live {
            Some(super::live::Live::Video { item, black, .. }) => Some((*item, *black)),
            _ => None,
        });
        let Some((item, black)) = black else {
            return;
        };
        if self.live_videos.player_is_current(item) {
            self.live_videos.apply_black(black);
        }
    }

    fn drain_video_commands(&mut self) {
        let commands = take_video_commands(&self.shared);
        if commands.is_empty() {
            return;
        }
        let Some(item) = self
            .live
            .filter(|item| self.live_videos.player_is_current(*item))
        else {
            return;
        };
        let sent = commands.clone();
        self.live_videos.apply_commands(commands);
        if let Some(transport) = self.live_videos.transport(item) {
            self.obs_mirror_transport(&sent, transport.paused, transport.position_ms);
        }
        // Play, pause and seek publish one snapshot. The moving playhead does not:
        // the phone counts on from the position in that snapshot.
        with_shared(&self.shared, |shared| shared.remote_dirty = true);
    }

    fn render_live_video(&mut self) {
        let Some(item) = self.live else {
            return;
        };
        if !self.live_videos.player_is_current(item) {
            return;
        }
        let size = with_shared(&self.shared, |shared| shared.output_size).unwrap_or(MAX_RENDER);
        let fitted = [size[0].min(MAX_RENDER[0]), size[1].min(MAX_RENDER[1])];
        self.live_videos.set_render_size(fitted);
    }

    fn upload_live_frame(&mut self, ctx: &egui::Context) {
        // A frozen output holds the last picture of a video too: no new frame reaches it.
        let frozen = with_shared(&self.shared, |shared| shared.frozen);
        if let Some((item, target)) = self.live_videos.target() {
            target.hold(frozen);
            if frozen {
                return;
            }
            let Some(texture) = target.texture(ctx).cloned() else {
                return;
            };
            with_shared(&self.shared, |shared| {
                let current = shared.video_frames.get(&item.0).map(|old| old.id());
                if current != Some(texture.id()) {
                    shared.video_frames.insert(item.0, texture);
                }
            });
            return;
        }
        let Some((item, frame)) = self.live_videos.take_frame() else {
            return;
        };
        if frozen {
            self.live_videos.recycle(frame);
            return;
        }
        let image = frame_image(&frame);
        let key = item.0;
        let existing = with_shared(&self.shared, |shared| {
            shared.video_frames.get(&key).cloned()
        });
        if let Some(mut texture) = existing {
            texture.set(image, egui::TextureOptions::LINEAR);
        } else {
            let texture = ctx.load_texture(
                format!("live-video-{key}"),
                image,
                egui::TextureOptions::LINEAR,
            );
            with_shared(&self.shared, |shared| {
                shared.video_frames.insert(key, texture);
            });
        }
        self.live_videos.recycle(frame);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(self.output_id);
    }

    /// A texture stays while the picture shows its item, or a running fade still leaves it.
    fn reap_video_frames(&mut self) {
        let keep = with_shared(&self.shared, |shared| {
            let mut ids = video_items_in_fade(&shared.fade, Instant::now());
            if let Some(super::live::Live::Video { item, .. }) = &shared.live {
                ids.push(item.0);
            }
            ids
        });
        with_shared(&self.shared, |shared| {
            shared.video_frames.retain(|item, _| keep.contains(item));
        });
    }

    fn ensure_restored_video(&mut self, ctx: &egui::Context) {
        let Some(item) = self.live else {
            return;
        };
        let Some(video) = self.video_item(item).cloned() else {
            return;
        };
        if self.live_videos.has_player(video.id) || self.live_videos.is_opening() {
            return;
        }
        if self.live_videos.failed == Some(video.id) {
            return;
        }
        let Some(media) = self
            .media
            .iter()
            .find(|media| media.id == video.media)
            .cloned()
        else {
            self.notice_video_open_failed(&self.tr.t("run-item-video"));
            self.live_videos.failed = Some(video.id);
            return;
        };
        if !media.path.is_file() {
            self.notice_video_open_failed(&media.name);
            self.live_videos.failed = Some(video.id);
            return;
        }
        let paused = self.restore_paused;
        let wake = Box::new(self.picture_wake(ctx));
        let options = self.video_open_options(&video, paused);
        if !self
            .live_videos
            .spawn(video.id, media.path, options, media.name, false, wake)
        {
            self.notice_video_open_failed(&self.media_name_for_item(video.id));
            self.live_videos.failed = Some(video.id);
        }
    }

    pub(in crate::app) fn go_live_video(
        &mut self,
        video: patmos_library::VideoItem,
        ctx: &egui::Context,
    ) {
        self.start_video(video, false, ctx);
    }

    /// Puts a video on air from the start. `paused` holds it on its first picture.
    pub(in crate::app) fn start_video(
        &mut self,
        video: patmos_library::VideoItem,
        paused: bool,
        ctx: &egui::Context,
    ) {
        self.drop_crash_offer();
        self.settle_slide_edit(ctx);
        self.select_item(video.id);
        // A click plays from 0. Preview never opens the file. A restored open is paused;
        // cancel it and start again.
        if self.live_videos.is_opening_item(video.id) && !self.restore_paused {
            return;
        }
        if self.live == Some(video.id) && self.live_videos.has_player(video.id) {
            return;
        }
        let Some(media) = self
            .media
            .iter()
            .find(|media| media.id == video.media)
            .cloned()
        else {
            self.notice_video_open_failed(&self.tr.t("run-item-video"));
            return;
        };
        if !media.path.is_file() {
            self.notice_video_open_failed(&media.name);
            return;
        }
        let already = self.live == Some(video.id);
        if !already {
            self.drop_reset_undo();
            self.park_current();
            self.install_video_live(&video, ctx);
        }
        self.restore_paused = false;
        let wake = Box::new(self.picture_wake(ctx));
        let name = media.name.clone();
        let options = self.video_open_options(&video, paused);
        if !self
            .live_videos
            .spawn(video.id, media.path, options, media.name, !already, wake)
        {
            self.notice_video_open_failed(&name);
            if !already {
                self.rollback_live(ctx);
            } else {
                self.live_videos.failed = Some(video.id);
            }
        }
    }

    fn park_current(&mut self) {
        if self.parked.is_some() {
            return;
        }
        let state = with_shared(&self.shared, |shared| {
            let blacked = super::shared::output_blacked(shared);
            let state = shared.live.take();
            if blacked {
                // The live item held Preto. Keep it until the next `show_live`.
                shared.idle_black = true;
            }
            state
        });
        let Some(state) = state else {
            return;
        };
        let resume = self.live_videos.duck();
        self.parked = Some(ParkedLive {
            item: self.live,
            song: self.live_song.clone(),
            lines: self.live_lines,
            state,
            resume,
        });
    }

    fn install_video_live(&mut self, video: &patmos_library::VideoItem, ctx: &egui::Context) {
        let resolved = self.templates.resolve(Some(video.id));
        let background = self.resolution_for(Some(video.id)).key;
        let live = super::live::Live::video(
            video.id,
            video.media,
            video.end,
            false,
            background,
            resolved.key,
        );
        self.live = Some(video.id);
        self.live_song = None;
        self.live_lines = resolved.template.max_lines;
        super::show_live(&self.shared, live, ctx, self.output_id);
        // Same frame as the projector. OBS restarts on its own clock; the round trip is logged.
        self.obs_video_went_live(video.media, video.end);
    }

    fn rollback_live(&mut self, ctx: &egui::Context) {
        if shared_is_video(&self.shared) {
            self.obs_video_left();
        }
        let Some(parked) = self.parked.take() else {
            self.end_live(ctx);
            return;
        };
        if parked.item.is_some_and(|id| self.row_of(id).is_none()) {
            self.live_videos.leave();
            self.live = None;
            self.live_song = None;
            clear_shared_live(&self.shared, ctx, self.output_id);
            self.persist();
            return;
        }
        if parked.resume {
            self.live_videos.unduck();
        }
        self.live = parked.item;
        self.live_song = parked.song;
        self.live_lines = parked.lines;
        super::show_live(&self.shared, parked.state, ctx, self.output_id);
        with_shared(&self.shared, |shared| {
            shared.auto.resync(Instant::now());
        });
        self.persist();
    }

    pub(in crate::app) fn commit_leave_video(&mut self) {
        let was_video = shared_is_video(&self.shared);
        self.parked = None;
        self.restore_paused = false;
        self.live_videos.leave();
        if was_video {
            self.obs_video_left();
        }
    }

    fn notice_video_open_failed(&mut self, name: &str) {
        self.notice.problem(
            self.tr
                .t_args("notice-video-open-failed", &[("name", name.to_owned())]),
        );
    }

    fn live_media_name(&self) -> String {
        let media = with_shared(&self.shared, |shared| {
            shared.live.as_ref().and_then(super::live::Live::media)
        });
        let Some(media) = media else {
            return self.tr.t("run-item-video");
        };
        self.media
            .iter()
            .find(|item| item.id == media)
            .map(|item| item.name.clone())
            .unwrap_or_else(|| self.tr.t("run-item-video"))
    }

    pub(in crate::app) fn media_name_for_item(&self, item: ItemId) -> String {
        let Some(video) = self.video_item(item) else {
            return self.tr.t("run-item-video");
        };
        self.media
            .iter()
            .find(|media| media.id == video.media)
            .map(|media| media.name.clone())
            .unwrap_or_else(|| self.tr.t("run-item-video"))
    }

    pub(in crate::app) fn video_item(&self, id: ItemId) -> Option<&patmos_library::VideoItem> {
        self.rows().find_map(|item| match item {
            patmos_library::RunItem::Video(video) if video.id == id => Some(video),
            _ => None,
        })
    }

    /// The selected video, or the live one when the selection is a song, a deck, or nothing.
    pub(in crate::app) fn video_controls(&self) -> Option<VideoControls> {
        let live = with_shared(&self.shared, |shared| match &shared.live {
            Some(super::live::Live::Video { item, .. }) => Some(*item),
            _ => None,
        });
        let id = super::view::target_id(self.video_selected(), live)?;
        self.controls_of(id, live)
    }

    /// The live video's controls, whatever the centre shows.
    pub(in crate::app) fn live_video_controls(&self) -> Option<VideoControls> {
        let live = with_shared(&self.shared, |shared| match &shared.live {
            Some(super::live::Live::Video { item, .. }) => Some(*item),
            _ => None,
        })?;
        self.controls_of(live, Some(live))
    }

    fn controls_of(&self, id: ItemId, live: Option<ItemId>) -> Option<VideoControls> {
        let video = self.video_item(id)?.clone();
        let is_live = live.is_some_and(|id| id == video.id);
        let transport = is_live
            .then(|| self.live_videos.transport(video.id))
            .flatten();
        let probed = self
            .media
            .iter()
            .find(|media| media.id == video.media)
            .and_then(|media| media.duration_ms)
            .unwrap_or(0);
        let duration = transport
            .as_ref()
            .map(|status| status.duration_ms)
            .filter(|ms| *ms > 0)
            .unwrap_or(probed);
        Some(VideoControls {
            item: video.id,
            end: video.end,
            volume: video.volume.min(100),
            live: is_live,
            paused: transport.as_ref().is_none_or(|status| status.paused),
            position_ms: transport
                .as_ref()
                .map(|status| status.position_ms)
                .unwrap_or(0),
            duration_ms: duration,
            ready: transport.is_some(),
        })
    }

    fn video_selected(&self) -> super::view::VideoSelected {
        match self.selection {
            None => super::view::VideoSelected::None,
            Some(crate::session::Selection::Song(_)) => super::view::VideoSelected::Song,
            Some(crate::session::Selection::Item(id)) => match self.row_of(id) {
                Some(patmos_library::RunItem::Video(_)) => super::view::VideoSelected::Video(id),
                Some(
                    patmos_library::RunItem::Deck(_)
                    | patmos_library::RunItem::Image(_)
                    | patmos_library::RunItem::Section(_)
                    | patmos_library::RunItem::Announcement(_),
                ) => super::view::VideoSelected::Deck,
                Some(patmos_library::RunItem::Song(_)) => super::view::VideoSelected::Song,
                None => super::view::VideoSelected::None,
            },
        }
    }

    /// Writes the end action. The library lock is not held while the handle is updated.
    pub(in crate::app) fn set_item_video_end(
        &mut self,
        item: ItemId,
        end: VideoEnd,
        ctx: &egui::Context,
    ) {
        if let Some(patmos_library::RunItem::Video(video)) = self.outside_row_mut(item) {
            video.end = end;
        } else {
            self.remember_run();
            let saved = super::lock_library(&self.library).set_video_end(item, end);
            if saved.is_err() {
                self.forget_run();
            }
            if let Err(err) = saved {
                self.notice.problem(super::library_notice(&self.tr, &err));
                return;
            }
            if let Some(patmos_library::RunItem::Video(video)) =
                self.items.iter_mut().find(|row| row.id() == item)
            {
                video.end = end;
            }
        }
        if self.live != Some(item) {
            return;
        }
        let output_id = self.output_id;
        let changed = with_shared(&self.shared, |shared| {
            let Some(live) = shared.live.as_mut() else {
                return false;
            };
            let before = live.output();
            if !live.set_end(end) {
                return false;
            }
            let after = live.output();
            if before != after {
                super::shared::retarget(shared, after);
            }
            true
        });
        self.live_videos.set_looping(item, end == VideoEnd::Loop);
        if changed {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
    }
}

fn clear_shared_live(
    shared: &std::sync::Mutex<Shared>,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) {
    use patmos_core::OutputState;

    use super::shared::{current_output, retarget};
    with_shared(shared, |shared| {
        let before = current_output(shared);
        shared.live = None;
        if before != OutputState::Black {
            retarget(shared, OutputState::Black);
        }
    });
    ctx.request_repaint_of(egui::ViewportId::ROOT);
    ctx.request_repaint_of(output_id);
}

fn video_items_in_fade(fade: &Fade, now: Instant) -> Vec<i64> {
    let mut ids = Vec::new();
    push_video(&mut ids, &fade.to);
    if fade.is_running(now) {
        push_video(&mut ids, &fade.from);
    }
    ids
}

fn push_video(ids: &mut Vec<i64>, state: &patmos_core::OutputState) {
    if let patmos_core::OutputState::Video { item } = state
        && !ids.contains(item)
    {
        ids.push(*item);
    }
}

impl super::PatmosApp {
    fn video_open_options(&self, video: &patmos_library::VideoItem, paused: bool) -> VideoOptions {
        video_options(
            video.end,
            paused,
            self.video_level(video.id),
            self.live_audio(),
        )
    }

    /// The level a video plays at: the global level (zero while muted) times the video's own.
    pub(in crate::app) fn video_level(&self, item: ItemId) -> f32 {
        let own = self
            .video_item(item)
            .map_or(100, |video| video.volume.min(100));
        self.sound.audible_volume() * f32::from(own) / 100.0
    }

    /// Pushes the live video's level to its handle.
    pub(in crate::app) fn apply_live_sound(&mut self) {
        let level = self.live.map_or_else(
            || self.sound.audible_volume(),
            |item| self.video_level(item),
        );
        let audio = self.live_audio();
        self.live_videos.apply_sound(level, &audio);
    }

    /// Changes a video's own volume now: the list, and the handle when that video is live. The
    /// library row is written by [`Self::flush_video_volume`], so a drag of the slider does not
    /// write every frame.
    pub(in crate::app) fn set_item_video_volume(&mut self, item: ItemId, percent: u8) {
        let percent = percent.min(100);
        let Some(patmos_library::RunItem::Video(video)) = self
            .items
            .iter_mut()
            .chain(&mut self.outside_rows)
            .find(|row| row.id() == item)
        else {
            return;
        };
        if video.volume == percent {
            return;
        }
        video.volume = percent;
        if !item.is_outside() {
            self.video_volume_dirty = Some(item);
        }
        if self.live == Some(item) {
            self.apply_live_sound();
        }
    }

    /// Writes the video volume that changed, once the pointer is up.
    pub(in crate::app) fn flush_video_volume(&mut self, pointer_down: bool) {
        if pointer_down {
            return;
        }
        let Some(item) = self.video_volume_dirty.take() else {
            return;
        };
        let Some(percent) = self.video_item(item).map(|video| video.volume) else {
            return;
        };
        self.remember_run();
        let saved = super::lock_library(&self.library).set_video_volume(item, percent);
        if saved.is_err() {
            self.forget_run();
        }
        if let Err(err) = saved {
            self.notice.problem(super::library_notice(&self.tr, &err));
        }
    }
}

fn shared_is_video(shared: &std::sync::Mutex<Shared>) -> bool {
    with_shared(shared, |shared| {
        matches!(shared.live, Some(super::live::Live::Video { .. }))
    })
}

/// Drain [`Shared::video_commands`]. Tests push; the frame loop is what takes them.
pub(in crate::app) fn take_video_commands(shared: &std::sync::Mutex<Shared>) -> Vec<VideoCommand> {
    with_shared(shared, |shared| std::mem::take(&mut shared.video_commands))
}

/// Queue one transport command. The next [`super::PatmosApp::pump_live_video`] applies it.
pub(in crate::app) fn push_video_command(shared: &std::sync::Mutex<Shared>, command: VideoCommand) {
    with_shared(shared, |shared| shared.video_commands.push(command));
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

    use patmos_library::VideoEnd;
    use patmos_video::AudioOutput;

    use super::{restored_video_starts_paused, take_video_commands, video_options};
    use crate::app::live::VideoCommand;
    use crate::app::shared::{test_shared, with_shared};

    #[test]
    fn a_restored_video_opens_paused_at_zero_with_sound() {
        assert!(restored_video_starts_paused(true));
        assert!(!restored_video_starts_paused(false));
        let restored = video_options(VideoEnd::Hold, true, 1.0, AudioOutput::Default);
        assert!(restored.paused);
        assert!(!restored.looping);
        assert!(!restored.silent);
        assert!((restored.volume - 1.0).abs() < f32::EPSILON);
        assert_eq!(restored.audio, AudioOutput::Default);
        assert_eq!(restored.max_render, [3840, 2160]);

        let playing = video_options(VideoEnd::Loop, false, 1.0, AudioOutput::Default);
        assert!(!playing.paused);
        assert!(playing.looping);
        let once = video_options(VideoEnd::Background, false, 1.0, AudioOutput::Default);
        assert!(!once.looping);
        assert_eq!(once.max_render, [3840, 2160]);

        let quiet = video_options(
            VideoEnd::Hold,
            false,
            0.0,
            AudioOutput::Device("hdmi".to_owned()),
        );
        assert!(!quiet.silent);
        assert!((quiet.volume).abs() < f32::EPSILON);
        assert_eq!(quiet.audio, AudioOutput::Device("hdmi".to_owned()));
    }

    #[test]
    fn update_drains_video_commands_in_order() {
        let shared = Mutex::new(test_shared());
        with_shared(&shared, |shared| {
            shared.video_commands.extend([
                VideoCommand::PlayPause,
                VideoCommand::Restart,
                VideoCommand::SeekBy(-5_000),
                VideoCommand::SeekBy(5_000),
            ]);
        });
        let drained = take_video_commands(&shared);
        assert_eq!(
            drained,
            vec![
                VideoCommand::PlayPause,
                VideoCommand::Restart,
                VideoCommand::SeekBy(-5_000),
                VideoCommand::SeekBy(5_000),
            ]
        );
        assert!(take_video_commands(&shared).is_empty());
    }

    #[test]
    fn the_black_pause_waits_three_tenths() {
        assert_eq!(patmos_core::Fade::DURATION, Duration::from_millis(300));
    }
}
