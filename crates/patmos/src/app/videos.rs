//! Background videos. At most two, opened off the UI thread, paused while not painted.
//!
//! The same key keeps its player: a lyric change does not open, seek, or pause. Ao vivo paints
//! the playing frame. The slide preview keeps the probed thumbnail and does not start a player.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use patmos_core::BackgroundKey;
use patmos_library::{Library, LibraryError, Media, MediaId, MediaKind, thumbnail_in};
use patmos_video::{AudioOutput, Video, VideoError, VideoOptions};

use crate::background::{media_background_key, media_id_from_key};
use crate::video_background::{
    BackgroundTransport, background_transport, painted_backgrounds, wanted_background_videos,
};

use super::shared::with_shared;
use super::video_texture::{VideoTarget, frame_image};

const MAX_RENDER: [u32; 2] = [1920, 1080];

struct ProbeDone {
    id: MediaId,
    result: Result<Probed, String>,
}

/// What the probe worker found. Either way the thumbnail file exists at `thumb`.
enum Probed {
    /// The video already had its details and its thumbnail.
    Known { thumb: PathBuf },
    /// The video was opened: its details are new and its thumbnail was just written.
    Fresh {
        thumb: PathBuf,
        details: (u32, u32, u64),
    },
}

/// One video for the probe worker, with what the UI already knows about it.
struct ProbeJob {
    id: MediaId,
    path: PathBuf,
    thumb: PathBuf,
    has_details: bool,
}

struct OpenResult {
    key: BackgroundKey,
    token: u64,
    opened: Result<Video, VideoError>,
}

struct Opening {
    key: BackgroundKey,
    token: u64,
    cancel: Arc<AtomicBool>,
    target: Option<VideoTarget>,
}

struct Player {
    key: BackgroundKey,
    media: MediaId,
    video: Video,
    paused: bool,
    /// Frames go straight to the GPU. `None` (no wgpu): they come through `take_frame`.
    target: Option<VideoTarget>,
}

pub(in crate::app) struct VideoBackgrounds {
    /// The library's media folder, where the video thumbnails live.
    media_dir: PathBuf,
    probe_tx: Sender<ProbeDone>,
    probes: Receiver<ProbeDone>,
    /// Videos handed to the probe worker. The UI never looks at their files again: the
    /// worker checks the thumbnail, so a frame does no file system call for them.
    probe_sent: HashSet<MediaId>,
    probe_inflight: HashSet<MediaId>,
    probe_failed: HashSet<MediaId>,
    /// Video thumbnails the worker found or wrote.
    thumbs: HashMap<MediaId, PathBuf>,
    open_tx: Sender<OpenResult>,
    opened: Receiver<OpenResult>,
    opening: Vec<Opening>,
    next_token: u64,
    failed: HashSet<BackgroundKey>,
    players: Vec<Player>,
    frames: HashMap<MediaId, egui::TextureHandle>,
    black: Option<egui::TextureHandle>,
    /// Set key seen on the previous pump.
    seen: Option<BackgroundKey>,
    /// Set key a running fade leaves. `None` once that fade has settled.
    outgoing: Option<BackgroundKey>,
}

impl VideoBackgrounds {
    pub(in crate::app) fn new(media_dir: PathBuf) -> Self {
        let (probe_tx, probes) = mpsc::channel();
        let (open_tx, opened) = mpsc::channel();
        Self {
            media_dir,
            probe_tx,
            probes,
            probe_sent: HashSet::new(),
            probe_inflight: HashSet::new(),
            probe_failed: HashSet::new(),
            thumbs: HashMap::new(),
            open_tx,
            opened,
            opening: Vec::new(),
            next_token: 1,
            failed: HashSet::new(),
            players: Vec::new(),
            frames: HashMap::new(),
            black: None,
            seen: None,
            outgoing: None,
        }
    }

    pub(in crate::app) fn frame_textures(&self) -> Vec<(MediaId, egui::TextureHandle)> {
        self.frames
            .iter()
            .map(|(id, texture)| (*id, texture.clone()))
            .collect()
    }

    pub(in crate::app) fn black_texture(&self) -> Option<egui::TextureHandle> {
        self.black.clone()
    }

    pub(in crate::app) fn playing_frame(&self, id: MediaId) -> Option<&egui::TextureHandle> {
        self.frames.get(&id)
    }

    pub(in crate::app) fn stand_in(&self) -> Option<&egui::TextureHandle> {
        self.black.as_ref()
    }

    /// Keys of background videos that are open or still opening.
    #[cfg(test)]
    pub(in crate::app) fn background_video_keys(&self) -> Vec<BackgroundKey> {
        let mut keys: Vec<BackgroundKey> = self
            .players
            .iter()
            .map(|player| player.key)
            .chain(self.opening.iter().map(|job| job.key))
            .collect();
        keys.sort();
        keys.dedup();
        keys
    }

    /// Whether a background video is still being opened on its worker.
    #[cfg(test)]
    pub(in crate::app) fn is_opening_background_video(&self) -> bool {
        !self.opening.is_empty()
    }

    /// Keys whose open failed and is not retried while they stay wanted.
    #[cfg(test)]
    pub(in crate::app) fn failed_background_video_keys(&self) -> Vec<BackgroundKey> {
        let mut keys: Vec<BackgroundKey> = self.failed.iter().copied().collect();
        keys.sort();
        keys
    }

    /// Open background videos that are currently playing.
    #[cfg(test)]
    pub(in crate::app) fn playing_background_video_keys(&self) -> Vec<BackgroundKey> {
        let mut keys: Vec<BackgroundKey> = self
            .players
            .iter()
            .filter(|player| !player.paused)
            .map(|player| player.key)
            .collect();
        keys.sort();
        keys
    }

    /// Drop any player using `id` before the file is deleted.
    pub(in crate::app) fn drop_media(&mut self, id: MediaId) {
        let key = media_background_key(id);
        self.players.retain(|player| player.media != id);
        self.cancel_openings(|opening| opening.key == key);
        self.frames.remove(&id);
        self.failed.remove(&key);
        self.probe_sent.remove(&id);
        self.probe_inflight.remove(&id);
        self.probe_failed.remove(&id);
        self.thumbs.remove(&id);
        if self.seen == Some(key) {
            self.seen = None;
        }
        if self.outgoing == Some(key) {
            self.outgoing = None;
        }
    }

    /// The thumbnail of a video, once the probe worker has found or written it.
    pub(in crate::app) fn thumbnail(&self, id: MediaId) -> Option<&Path> {
        self.thumbs.get(&id).map(PathBuf::as_path)
    }

    /// Hands each video not seen before to the probe worker. Runs every frame, so it only
    /// looks at ids in memory: no library lock and no file system call.
    pub(in crate::app) fn enqueue_probes(&mut self, media: &[Media]) {
        let jobs: Vec<ProbeJob> = media
            .iter()
            .filter(|item| item.kind == MediaKind::Video && !self.probe_sent.contains(&item.id))
            .map(|item| ProbeJob {
                id: item.id,
                path: item.path.clone(),
                thumb: thumbnail_in(&self.media_dir, item),
                has_details: item.width.is_some()
                    && item.height.is_some()
                    && item.duration_ms.is_some(),
            })
            .collect();
        if jobs.is_empty() {
            return;
        }
        let ids: Vec<MediaId> = jobs.iter().map(|job| job.id).collect();
        self.probe_sent.extend(ids.iter().copied());
        let tx = self.probe_tx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-video-check".to_owned())
            .spawn(move || check_videos(jobs, &tx));
        match spawned {
            Ok(_) => self.probe_inflight.extend(ids),
            Err(err) => {
                log::warn!("could not start the video check: {err}");
                self.probe_failed.extend(ids);
            }
        }
    }

    /// Takes the worker's answers. The library is locked only when new details arrive.
    pub(in crate::app) fn poll_probes(&mut self, library: &Mutex<Library>, media: &mut [Media]) {
        while let Ok(done) = self.probes.try_recv() {
            self.probe_inflight.remove(&done.id);
            match done.result {
                Ok(Probed::Known { thumb }) => {
                    self.thumbs.insert(done.id, thumb);
                }
                Ok(Probed::Fresh {
                    thumb,
                    details: (width, height, duration_ms),
                }) => {
                    self.thumbs.insert(done.id, thumb);
                    let mut library = super::lock_library(library);
                    self.store_details(&mut library, media, done.id, width, height, duration_ms);
                }
                Err(err) => {
                    log::warn!("video probe {}: {err}", done.id.0);
                    self.probe_failed.insert(done.id);
                }
            }
        }
    }

    /// Videos handed to the probe worker so far (for tests).
    #[cfg(test)]
    pub(in crate::app) fn probes_sent(&self) -> usize {
        self.probe_sent.len()
    }

    fn store_details(
        &mut self,
        library: &mut Library,
        media: &mut [Media],
        id: MediaId,
        width: u32,
        height: u32,
        duration_ms: u64,
    ) {
        match library.set_media_details(id, width, height, duration_ms) {
            Ok(()) => {
                if let Some(item) = media.iter_mut().find(|item| item.id == id) {
                    item.width = Some(width);
                    item.height = Some(height);
                    item.duration_ms = Some(duration_ms);
                }
            }
            Err(LibraryError::NotFound) => {}
            Err(err) => {
                log::warn!("video details {}: {err}", id.0);
                self.probe_failed.insert(id);
            }
        }
    }

    fn cancel_openings(&mut self, drop_job: impl Fn(&Opening) -> bool) {
        let mut kept = Vec::new();
        for job in self.opening.drain(..) {
            if drop_job(&job) {
                job.cancel.store(true, Ordering::Release);
            } else {
                kept.push(job);
            }
        }
        self.opening = kept;
    }
}

impl super::PatmosApp {
    pub(in crate::app) fn pump_videos(&mut self, ctx: &egui::Context) {
        if self
            .media
            .iter()
            .any(|media| media.kind == MediaKind::Video)
        {
            self.videos.ensure_black(ctx);
        }
        self.videos.enqueue_probes(&self.media);
        self.videos.poll_probes(&self.library, &mut self.media);

        let output_id = self.output_id;
        let (current, from, to, running, output_size) = with_shared(&self.shared, |shared| {
            let current = shared.live.as_ref().map(super::live::Live::background);
            let running = shared.fade.is_running(std::time::Instant::now());
            (
                current,
                shared.fade.from.clone(),
                shared.fade.to.clone(),
                running,
                shared.output_size,
            )
        });
        self.videos.note_keys(current, running);
        let painted = painted_backgrounds(&from, &to, running, self.backdrop.on);
        let is_video = |key: BackgroundKey| self.is_video_key(key);
        let wanted = wanted_background_videos(current, self.videos.outgoing, &painted, &is_video);

        self.videos.failed.retain(|key| wanted.contains_key(key));
        self.videos
            .players
            .retain(|player| wanted.contains_key(&player.key));
        let stale_frames: Vec<MediaId> = self
            .videos
            .frames
            .keys()
            .copied()
            .filter(|id| {
                !self.videos.players.iter().any(|player| player.media == *id)
                    && !wanted
                        .keys()
                        .any(|key| media_id_from_key(*key) == Some(*id))
            })
            .collect();
        for id in stale_frames {
            self.videos.frames.remove(&id);
        }
        self.videos
            .cancel_openings(|job| !wanted.contains_key(&job.key));
        self.videos.poll_opens(&wanted);

        let size = output_size.unwrap_or(MAX_RENDER);
        for (key, painted_now) in &wanted {
            let reserved = self.videos.players.iter().any(|player| player.key == *key)
                || self.videos.opening.iter().any(|job| job.key == *key)
                || self.videos.failed.contains(key);
            let BackgroundTransport::Open { paused } = background_transport(reserved, *painted_now)
            else {
                continue;
            };
            let Some(id) = media_id_from_key(*key) else {
                continue;
            };
            let Some(path) = self
                .media
                .iter()
                .find(|media| media.id == id)
                .map(|media| media.path.clone())
            else {
                continue;
            };
            let target = self
                .gpu
                .as_ref()
                .map(|gpu| VideoTarget::new(gpu, format!("video-background-{}", id.0)));
            self.videos
                .spawn_open(*key, path, paused, repaint_wake(ctx, output_id), target);
        }

        let mut taken = Vec::new();
        for player in &mut self.videos.players {
            let playing = wanted.get(&player.key).copied().unwrap_or(false);
            let BackgroundTransport::Keep { paused } = background_transport(true, playing) else {
                continue;
            };
            player.video.set_render_size(size);
            if player.paused != paused {
                player.paused = paused;
                player.video.set_paused(paused);
            }
            if let Some(target) = &mut player.target {
                if let Some(texture) = target.texture(ctx) {
                    let current = self.videos.frames.get(&player.media).map(|old| old.id());
                    if current != Some(texture.id()) {
                        self.videos.frames.insert(player.media, texture.clone());
                    }
                }
            } else if let Some(frame) = player.video.take_frame() {
                taken.push((player.media, frame));
            }
        }
        let mut uploaded = false;
        for (id, frame) in taken {
            upload_frame(ctx, &mut self.videos.frames, id, &frame);
            if let Some(player) = self.videos.players.iter().find(|player| player.media == id) {
                player.video.recycle(frame);
            }
            uploaded = true;
        }
        if uploaded {
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(output_id);
        }
        if !self.videos.opening.is_empty() || !self.videos.probe_inflight.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(32));
            ctx.request_repaint_of(output_id);
        }
    }

    fn is_video_key(&self, key: BackgroundKey) -> bool {
        media_id_from_key(key).is_some_and(|id| {
            self.media
                .iter()
                .any(|media| media.id == id && media.kind == MediaKind::Video)
        })
    }
}

impl VideoBackgrounds {
    fn ensure_black(&mut self, ctx: &egui::Context) {
        if self.black.is_some() {
            return;
        }
        let image = egui::ColorImage::filled([2, 2], egui::Color32::BLACK);
        self.black = Some(ctx.load_texture(
            "video-background-black",
            image,
            egui::TextureOptions::LINEAR,
        ));
    }

    fn note_keys(&mut self, current: Option<BackgroundKey>, fade_running: bool) {
        if current != self.seen {
            self.outgoing = if fade_running { self.seen } else { None };
            self.seen = current;
        } else if !fade_running {
            self.outgoing = None;
        }
    }

    fn poll_opens(&mut self, wanted: &std::collections::BTreeMap<BackgroundKey, bool>) {
        while let Ok(result) = self.opened.try_recv() {
            let known = self
                .opening
                .iter()
                .any(|job| job.token == result.token && job.key == result.key);
            let target = self
                .opening
                .iter_mut()
                .find(|job| job.token == result.token && job.key == result.key)
                .and_then(|job| job.target.take());
            self.opening
                .retain(|job| job.token != result.token || job.key != result.key);
            if !known || !wanted.contains_key(&result.key) {
                drop(result.opened);
                continue;
            }
            match result.opened {
                Ok(video) => {
                    let Some(media) = media_id_from_key(result.key) else {
                        drop(video);
                        continue;
                    };
                    let paused = !wanted.get(&result.key).copied().unwrap_or(false);
                    video.set_paused(paused);
                    self.players.push(Player {
                        key: result.key,
                        media,
                        video,
                        paused,
                        target,
                    });
                }
                Err(err) => {
                    log::warn!("background video {}: {err}", result.key.0);
                    self.failed.insert(result.key);
                }
            }
        }
    }

    fn spawn_open(
        &mut self,
        key: BackgroundKey,
        path: PathBuf,
        paused: bool,
        wake: Box<dyn Fn() + Send + Sync>,
        target: Option<VideoTarget>,
    ) {
        if self.players.len() + self.opening.len() >= 2 {
            return;
        }
        let token = self.next_token;
        self.next_token = self.next_token.wrapping_add(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_worker = Arc::clone(&cancel);
        let tx = self.open_tx.clone();
        let sink = target.as_ref().map(VideoTarget::sink);
        match std::thread::Builder::new()
            .name("patmos-video-open".to_owned())
            .spawn(move || {
                let options = VideoOptions {
                    looping: true,
                    silent: true,
                    volume: 0.0,
                    audio: AudioOutput::Null,
                    max_render: MAX_RENDER,
                    paused,
                };
                let opened = match sink {
                    Some(sink) => Video::open_into(&path, options, wake, sink),
                    None => Video::open(&path, options, wake),
                };
                if cancel_worker.load(Ordering::Acquire) {
                    drop(opened);
                    return;
                }
                let _ = tx.send(OpenResult { key, token, opened });
            }) {
            Ok(_) => self.opening.push(Opening {
                key,
                token,
                cancel,
                target,
            }),
            Err(err) => {
                log::warn!("could not open background video: {err}");
                self.failed.insert(key);
            }
        }
    }
}

fn repaint_wake(ctx: &egui::Context, output_id: egui::ViewportId) -> Box<dyn Fn() + Send + Sync> {
    let ctx = ctx.clone();
    Box::new(move || {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(output_id);
    })
}

fn upload_frame(
    ctx: &egui::Context,
    frames: &mut HashMap<MediaId, egui::TextureHandle>,
    id: MediaId,
    frame: &patmos_video::Frame,
) {
    let image = frame_image(frame);
    if let Some(texture) = frames.get_mut(&id) {
        texture.set(image, egui::TextureOptions::LINEAR);
        return;
    }
    let texture = ctx.load_texture(
        format!("video-background-{}", id.0),
        image,
        egui::TextureOptions::LINEAR,
    );
    frames.insert(id, texture);
}

/// Worker side: a video with its details and its thumbnail on disk needs nothing more.
/// Any other is opened on its own thread, as before, so one slow file does not hold up the rest.
fn check_videos(jobs: Vec<ProbeJob>, tx: &Sender<ProbeDone>) {
    for job in jobs {
        let id = job.id;
        if job.has_details && job.thumb.is_file() {
            let _ = tx.send(ProbeDone {
                id,
                result: Ok(Probed::Known { thumb: job.thumb }),
            });
            continue;
        }
        let worker_tx = tx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-video-probe".to_owned())
            .spawn(move || {
                let result = probe_file(&job.path, &job.thumb).map(|details| Probed::Fresh {
                    thumb: job.thumb,
                    details,
                });
                let _ = worker_tx.send(ProbeDone { id, result });
            });
        if let Err(err) = spawned {
            let _ = tx.send(ProbeDone {
                id,
                result: Err(format!("could not start the probe: {err}")),
            });
        }
    }
}

fn probe_file(video: &std::path::Path, thumb: &std::path::Path) -> Result<(u32, u32, u64), String> {
    let probed = patmos_video::probe(video).map_err(|err| err.to_string())?;
    let width = probed.thumbnail.size[0];
    let height = probed.thumbnail.size[1];
    let image = image::RgbaImage::from_raw(width, height, probed.thumbnail.rgba)
        .ok_or_else(|| "thumbnail size does not match its bytes".to_owned())?;
    if let Some(parent) = thumb.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    image.save(thumb).map_err(|err| err.to_string())?;
    Ok((probed.width, probed.height, probed.duration_ms))
}

#[cfg(test)]
mod probe_tests {
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use patmos_library::{Encaixe, Library, Media, MediaId, MediaKind};

    use super::VideoBackgrounds;

    fn video(id: i64, dir: &Path, sha: &str, details: bool) -> Media {
        Media {
            id: MediaId(id),
            kind: MediaKind::Video,
            name: format!("clip-{id}.mp4"),
            path: dir.join(format!("missing-{id}.mp4")),
            width: details.then_some(1920),
            height: details.then_some(1080),
            duration_ms: details.then_some(4_000),
            sha256: sha.to_owned(),
            encaixe: Encaixe::Fit,
        }
    }

    /// Polls until the worker has answered for every id sent.
    fn settle(videos: &mut VideoBackgrounds, media: &mut [Media]) {
        let library = Mutex::new(Library::open_in_memory().expect("library"));
        let deadline = Instant::now() + Duration::from_secs(10);
        while !videos.probe_inflight.is_empty() {
            assert!(Instant::now() < deadline, "the probe worker did not answer");
            videos.poll_probes(&library, media);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn an_unchanged_media_list_sends_nothing_new_and_a_new_video_is_picked_up() {
        let dir = tempfile::tempdir().expect("dir");
        let mut videos = VideoBackgrounds::new(dir.path().to_path_buf());
        let mut media = vec![
            video(1, dir.path(), "aaaaaaaaaaaaaaaa", false),
            video(2, dir.path(), "bbbbbbbbbbbbbbbb", false),
        ];
        videos.enqueue_probes(&media);
        assert_eq!(videos.probes_sent(), 2);
        for _ in 0..3 {
            videos.enqueue_probes(&media);
            assert_eq!(videos.probes_sent(), 2, "the same list sends nothing new");
        }
        settle(&mut videos, &mut media);
        assert_eq!(videos.probe_failed.len(), 2, "both files are missing");
        videos.enqueue_probes(&media);
        assert_eq!(videos.probes_sent(), 2, "a failed video is not tried again");

        media.push(video(3, dir.path(), "cccccccccccccccc", false));
        videos.enqueue_probes(&media);
        assert_eq!(videos.probes_sent(), 3, "a new video is sent once");
        settle(&mut videos, &mut media);
    }

    #[test]
    fn a_video_with_details_and_a_thumbnail_is_known_without_opening_it() {
        let dir = tempfile::tempdir().expect("dir");
        let sha = "0123456789abcdef";
        let thumb: PathBuf =
            patmos_library::thumbnail_in(dir.path(), &video(7, dir.path(), sha, true));
        std::fs::create_dir_all(thumb.parent().expect("thumbs dir")).expect("mkdir");
        std::fs::write(&thumb, b"png").expect("thumb");
        let mut videos = VideoBackgrounds::new(dir.path().to_path_buf());
        let mut media = vec![video(7, dir.path(), sha, true)];
        assert_eq!(videos.thumbnail(MediaId(7)), None);
        videos.enqueue_probes(&media);
        settle(&mut videos, &mut media);
        assert_eq!(videos.thumbnail(MediaId(7)), Some(thumb.as_path()));
        assert!(
            videos.probe_failed.is_empty(),
            "the missing video was never opened"
        );

        videos.drop_media(MediaId(7));
        assert_eq!(videos.thumbnail(MediaId(7)), None);
        videos.enqueue_probes(&media);
        assert_eq!(
            videos.probes_sent(),
            1,
            "a dropped id is checked again if it returns"
        );
        settle(&mut videos, &mut media);
    }
}
