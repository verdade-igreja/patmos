//! Which background the output shows, and the full-size images behind the text.
//!
//! The chain is the override, then the live item, then the event, then the template, then the
//! `--background` file, then solid black. A video is a background like an image: the output plays
//! it, and the preview shows its thumbnail. Images are decoded on a worker, down to the step-1
//! limits, and the UI thread keeps at most eight of them.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use eframe::egui;
use patmos_core::{BackgroundKey, Encaixe};
use patmos_library::MediaId;

use crate::app::still_texture::{GpuPicture, Uploader};

/// Longest side the decoder will open. A larger file is rejected, as in step 1.
pub(crate) const MAX_BACKGROUND_SIDE: u32 = 8192;
/// Fit inside this box. The painter crops to fill the output.
pub(crate) const MAX_BACKGROUND_WIDTH: u32 = 3840;
pub(crate) const MAX_BACKGROUND_HEIGHT: u32 = 2160;
/// Decoded textures kept at once. The oldest is dropped.
pub(crate) const CACHE_MAX: usize = 8;

/// `--background`. Not a library id: those start at [`BackgroundKey`] 1.
pub(crate) const FLAG_BACKGROUND: BackgroundKey = BackgroundKey(u64::MAX);

/// The background the output paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackgroundResolution {
    pub key: BackgroundKey,
}

/// `MediaId(n)` is `BackgroundKey(n as u64 + 1)`. Zero is solid black.
pub(crate) fn media_background_key(id: MediaId) -> BackgroundKey {
    BackgroundKey(id.0.cast_unsigned() + 1)
}

/// The library id stored in `key`, when `key` is a media image.
pub(crate) fn media_id_from_key(key: BackgroundKey) -> Option<MediaId> {
    if key == BackgroundKey::BUILT_IN || key == FLAG_BACKGROUND {
        return None;
    }
    i64::try_from(key.0.wrapping_sub(1)).ok().map(MediaId)
}

/// Override, then item, then event, then the template, then the `--background` flag, then
/// solid black.
///
/// An image and a video both stop the chain. `override_media` is the operator's choice for every
/// item; it does not change the item, the event or the template. `flag` is the `--background`
/// file having been passed on the command line. A template [`patmos_core::MediaKey`]`(n)` is the
/// same integer as [`MediaId`]`(n)`, so its picture is [`media_background_key`] of that id.
///
/// A deck or a live video still paints its own picture. This function only chooses the background
/// key; the live kind decides what is on the output.
pub(crate) fn resolve_background(
    override_media: Option<MediaId>,
    item: Option<MediaId>,
    event: Option<MediaId>,
    template: Option<MediaId>,
    flag: bool,
) -> BackgroundResolution {
    if let Some(id) = [override_media, item, event, template]
        .into_iter()
        .flatten()
        .next()
    {
        return BackgroundResolution {
            key: media_background_key(id),
        };
    }
    if flag {
        return BackgroundResolution {
            key: FLAG_BACKGROUND,
        };
    }
    BackgroundResolution {
        key: BackgroundKey::BUILT_IN,
    }
}

/// Why a background file was not turned into pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackgroundDecodeError {
    Failed(String),
    TooLarge { width: u32, height: u32 },
}

/// RGBA bytes that fit inside [`MAX_BACKGROUND_WIDTH`]×[`MAX_BACKGROUND_HEIGHT`].
#[derive(Debug)]
pub(crate) struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decode `path` with the step-1 limits.
///
/// A side longer than [`MAX_BACKGROUND_SIDE`] is refused before the pixels are read. A picture
/// that fits that limit but not 3840×2160 is scaled down, keeping its aspect. A smaller picture
/// is left alone.
pub(crate) fn decode_background_file(path: &Path) -> Result<DecodedImage, BackgroundDecodeError> {
    let (width, height) = image::ImageReader::open(path)
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?
        .with_guessed_format()
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?
        .into_dimensions()
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?;
    if width > MAX_BACKGROUND_SIDE || height > MAX_BACKGROUND_SIDE {
        return Err(BackgroundDecodeError::TooLarge { width, height });
    }

    let mut reader = image::ImageReader::open(path)
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?
        .with_guessed_format()
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_BACKGROUND_SIDE);
    limits.max_image_height = Some(MAX_BACKGROUND_SIDE);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|err| BackgroundDecodeError::Failed(err.to_string()))?;
    let image = if image.width() > MAX_BACKGROUND_WIDTH || image.height() > MAX_BACKGROUND_HEIGHT {
        image.resize(
            MAX_BACKGROUND_WIDTH,
            MAX_BACKGROUND_HEIGHT,
            image::imageops::FilterType::Triangle,
        )
    } else {
        image
    };
    let rgba = image.to_rgba8();
    Ok(DecodedImage {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}

/// `order` is oldest first. `id` becomes the newest. Ids past [`CACHE_MAX`] are the ones to drop.
pub(crate) fn remember(order: &mut Vec<MediaId>, id: MediaId) -> Vec<MediaId> {
    order.retain(|stored| *stored != id);
    order.push(id);
    let overflow = order.len().saturating_sub(CACHE_MAX);
    order.drain(0..overflow).collect()
}

/// Which surface is asking for a background texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PictureWatch {
    /// The projector.
    Output,
    /// Ao vivo, the operator's live monitor.
    LiveMonitor,
    /// A slide that is not on the output: the song preview and its thumbnails.
    SlidePreview,
}

/// The texture `watch` paints for a background.
///
/// A video on the output or the live monitor is `frame`, or `black` until the first frame
/// arrives. It is not `still`. The slide preview keeps `still`, which for a video is the probe
/// thumbnail. An image is `still` on every surface. When a video has no black stand-in yet,
/// `still` is the fallback, the same as before that texture exists.
pub(crate) fn shown_picture<'a, T>(
    watch: PictureWatch,
    is_video: bool,
    frame: Option<&'a T>,
    black: Option<&'a T>,
    still: Option<&'a T>,
) -> Option<&'a T> {
    let playing = matches!(watch, PictureWatch::Output | PictureWatch::LiveMonitor);
    if is_video
        && playing
        && let Some(black) = black
    {
        return Some(frame.unwrap_or(black));
    }
    still
}

/// The texture for `key`. Built-in black, a missing media image, or a failed flag file is
/// `None`; the painter paints black.
pub(crate) fn lookup_texture<'a>(
    key: BackgroundKey,
    flag: Option<&'a egui::TextureHandle>,
    media: impl Fn(MediaId) -> Option<&'a egui::TextureHandle>,
) -> Option<&'a egui::TextureHandle> {
    if key == BackgroundKey::BUILT_IN {
        return None;
    }
    if key == FLAG_BACKGROUND {
        return flag;
    }
    media_id_from_key(key).and_then(media)
}

/// Textures the output viewport can paint without borrowing the operator window.
pub(crate) struct BackgroundSnapshot {
    pub flag: Option<egui::TextureHandle>,
    pub media: Vec<(MediaId, egui::TextureHandle)>,
    /// Videos paint a frame, or [`Self::black`] until the first one. Never the thumbnail.
    pub video_ids: Vec<MediaId>,
    pub frames: Vec<(MediaId, egui::TextureHandle)>,
    pub black: Option<egui::TextureHandle>,
    /// Encaixe and stored pixel size of each media file. A missing size is `[0, 0]`.
    pub fits: Vec<(MediaId, Encaixe, [u32; 2])>,
    /// Run-order item id to the media file a live video or image paints.
    pub item_media: Vec<(i64, MediaId)>,
}

impl BackgroundSnapshot {
    pub(crate) fn fit_of_media(&self, id: MediaId) -> (Encaixe, [u32; 2]) {
        self.fits
            .iter()
            .find(|(stored, _, _)| *stored == id)
            .map(|(_, encaixe, pixels)| (*encaixe, *pixels))
            .unwrap_or((Encaixe::Fit, [0, 0]))
    }

    pub(crate) fn fit_of_key(&self, key: BackgroundKey) -> (Encaixe, [u32; 2]) {
        media_id_from_key(key)
            .map(|id| self.fit_of_media(id))
            .unwrap_or((Encaixe::Fit, [0, 0]))
    }

    pub(crate) fn fit_of_item(&self, item: i64) -> (Encaixe, [u32; 2]) {
        self.item_media
            .iter()
            .find(|(stored, _)| *stored == item)
            .map(|(_, id)| self.fit_of_media(*id))
            .unwrap_or((Encaixe::Fit, [0, 0]))
    }
}

impl BackgroundSnapshot {
    pub(crate) fn get(&self, key: BackgroundKey) -> Option<&egui::TextureHandle> {
        let id = media_id_from_key(key);
        let is_video = id.is_some_and(|id| self.video_ids.contains(&id));
        let frame = id.and_then(|id| {
            self.frames
                .iter()
                .find(|(stored, _)| *stored == id)
                .map(|(_, texture)| texture)
        });
        let still = lookup_texture(key, self.flag.as_ref(), |id| {
            self.media
                .iter()
                .find(|(stored, _)| *stored == id)
                .map(|(_, texture)| texture)
        });
        shown_picture(
            PictureWatch::Output,
            is_video,
            frame,
            self.black.as_ref(),
            still,
        )
    }
}

/// At most [`CACHE_MAX`] decoded backgrounds. The oldest is dropped.
pub(crate) struct BackgroundCache {
    order: Vec<MediaId>,
    textures: HashMap<MediaId, egui::TextureHandle>,
}

impl BackgroundCache {
    pub(crate) fn new() -> Self {
        Self {
            order: Vec::new(),
            textures: HashMap::new(),
        }
    }

    pub(crate) fn get(&self, id: MediaId) -> Option<&egui::TextureHandle> {
        self.textures.get(&id)
    }

    /// Keep `id` if it is cached. A cache miss does nothing, so a request can touch first.
    pub(crate) fn touch(&mut self, id: MediaId) {
        if self.textures.contains_key(&id) {
            let _ = remember(&mut self.order, id);
        }
    }

    pub(crate) fn insert(&mut self, id: MediaId, texture: egui::TextureHandle) {
        self.textures.insert(id, texture);
        for dropped in remember(&mut self.order, id) {
            self.textures.remove(&dropped);
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (MediaId, &egui::TextureHandle)> + '_ {
        self.order
            .iter()
            .filter_map(|id| self.textures.get(id).map(|texture| (*id, texture)))
    }
}

struct BackgroundJob {
    id: MediaId,
    path: PathBuf,
    gpu: Option<Uploader>,
}

/// A finished decode, or `None` when the file could not be read.
///
/// The worker did every per-pixel pass, and wrote a large picture to the GPU.
pub(crate) struct BackgroundDone {
    pub id: MediaId,
    pub picture: Option<Picture>,
}

pub(crate) enum Picture {
    /// Small, or there is no GPU (tests): egui uploads it.
    Image(egui::ColorImage),
    OnGpu(GpuPicture),
}

/// RGBA bytes as an egui image. Runs on a worker: a 4K picture is about 8 M pixels to convert.
pub(crate) fn color_image(width: u32, height: u32, rgba: &[u8]) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba)
}

/// Sends image paths to a worker and collects finished backgrounds.
///
/// Dropping the pump drops the job sender. The worker then leaves. Call [`Self::request`] for
/// an image that is not cached yet, then [`Self::poll`] once a frame.
pub(crate) struct BackgroundPump {
    jobs: Sender<BackgroundJob>,
    done: Receiver<BackgroundDone>,
    pending: HashSet<MediaId>,
}

impl BackgroundPump {
    /// Spawn the worker. A failed spawn still returns a pump: [`Self::request`] then fails.
    pub(crate) fn start() -> Self {
        let (jobs, job_rx) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        if let Err(err) = std::thread::Builder::new()
            .name("patmos-backgrounds".to_owned())
            .spawn(move || background_worker(job_rx, done_tx))
        {
            log::error!("background thread: {err}");
        }
        Self {
            jobs,
            done,
            pending: HashSet::new(),
        }
    }

    /// Queue `path` unless this id is already queued. `false` means the worker is gone.
    pub(crate) fn request(&mut self, id: MediaId, path: &Path, gpu: Option<Uploader>) -> bool {
        if self.pending.contains(&id) {
            return true;
        }
        if self
            .jobs
            .send(BackgroundJob {
                id,
                path: path.to_path_buf(),
                gpu,
            })
            .is_err()
        {
            return false;
        }
        self.pending.insert(id);
        true
    }

    /// Backgrounds finished since the last poll. A dead worker clears the queue.
    pub(crate) fn poll(&mut self) -> Vec<BackgroundDone> {
        let mut ready = Vec::new();
        loop {
            match self.done.try_recv() {
                Ok(done) => {
                    self.pending.remove(&done.id);
                    ready.push(done);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.pending.clear();
                    break;
                }
            }
        }
        ready
    }

    pub(crate) fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }
}

fn background_worker(jobs: Receiver<BackgroundJob>, done: Sender<BackgroundDone>) {
    while let Ok(job) = jobs.recv() {
        let picture = match decode_background_file(&job.path) {
            Ok(image) => {
                let image = color_image(image.width, image.height, &image.rgba);
                Some(match &job.gpu {
                    Some(gpu) => gpu
                        .upload(image)
                        .map_or_else(Picture::Image, Picture::OnGpu),
                    None => Picture::Image(image),
                })
            }
            Err(err) => {
                log::warn!("background {}: {err}", job.path.display());
                None
            }
        };
        if done
            .send(BackgroundDone {
                id: job.id,
                picture,
            })
            .is_err()
        {
            break;
        }
    }
}

impl std::fmt::Display for BackgroundDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed(error) => f.write_str(error),
            Self::TooLarge { width, height } => {
                write!(
                    f,
                    "larger than {MAX_BACKGROUND_SIDE} px on a side ({width}x{height})"
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(
        item: Option<MediaId>,
        event: Option<MediaId>,
        template: Option<MediaId>,
        flag: bool,
    ) -> BackgroundResolution {
        resolve_background(None, item, event, template, flag)
    }

    #[test]
    fn an_item_image_wins_over_the_event_and_the_flag() {
        let resolved = chain(Some(MediaId(4)), Some(MediaId(2)), Some(MediaId(6)), true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(5),
            }
        );
    }

    #[test]
    fn the_event_image_is_used_when_the_item_has_none() {
        let resolved = chain(None, Some(MediaId(2)), None, true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(3),
            }
        );
    }

    #[test]
    fn the_flag_is_used_when_no_library_image_is_set() {
        let resolved = chain(None, None, None, true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(u64::MAX),
            }
        );
    }

    #[test]
    fn nothing_set_uses_black() {
        let resolved = chain(None, None, None, false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey::BUILT_IN,
            }
        );
        assert_eq!(BackgroundKey::BUILT_IN, BackgroundKey(0));
        assert!(lookup_texture(BackgroundKey::BUILT_IN, None, |_| None).is_none());
    }

    #[test]
    fn a_video_is_the_background() {
        let video = MediaId(9);
        let image = MediaId(2);

        let resolved = chain(Some(video), Some(image), None, true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(10),
            }
        );

        let resolved = chain(Some(video), Some(MediaId(8)), None, true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(10),
            }
        );

        let resolved = chain(Some(video), None, None, false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(10),
            }
        );

        // The item image wins, so the event video is never reached.
        let resolved = chain(Some(image), Some(video), None, false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(3),
            }
        );
    }

    #[test]
    fn the_template_background_is_used_after_the_item_and_the_event() {
        let template = MediaId(6);
        // MediaKey(6) is the same integer as MediaId(6): BackgroundKey(7).
        assert_eq!(media_background_key(MediaId(6)), BackgroundKey(7));

        let resolved = chain(None, None, Some(template), true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(7),
            }
        );

        let resolved = chain(Some(MediaId(4)), None, Some(template), false);
        assert_eq!(resolved.key, BackgroundKey(5));

        let resolved = chain(None, Some(MediaId(2)), Some(template), true);
        assert_eq!(resolved.key, BackgroundKey(3));

        let resolved = chain(None, None, Some(MediaId(6)), true);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(7),
            }
        );

        let resolved = chain(None, None, Some(MediaId(6)), false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(7),
            }
        );

        // The item video wins over the template image.
        let resolved = chain(Some(MediaId(9)), None, Some(template), false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(10),
            }
        );
    }

    #[test]
    fn an_override_wins_over_the_item_the_template_and_the_flag() {
        let override_media = MediaId(11);
        let resolved = resolve_background(
            Some(override_media),
            Some(MediaId(4)),
            Some(MediaId(2)),
            Some(MediaId(6)),
            true,
        );
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(12),
            }
        );

        // Nothing else is set, so the override still beats `--background`.
        let resolved = resolve_background(Some(override_media), None, None, None, true);
        assert_eq!(resolved.key, BackgroundKey(12));

        // Clearing the override falls through to the flag, then to black.
        let resolved = resolve_background(None, None, None, None, true);
        assert_eq!(resolved.key, FLAG_BACKGROUND);
        let resolved = resolve_background(None, None, None, None, false);
        assert_eq!(resolved.key, BackgroundKey::BUILT_IN);
    }

    #[test]
    fn an_override_on_a_deck_or_video_item_is_still_the_resolution() {
        // The item argument is that item's own background. A deck or a live video paints its
        // picture instead; the key resolved here is what lyrics show when the output comes back.
        let override_media = MediaId(11);
        let video = MediaId(9);
        let resolved = resolve_background(Some(override_media), Some(video), None, None, false);
        assert_eq!(
            resolved,
            BackgroundResolution {
                key: BackgroundKey(12),
            }
        );
        assert_ne!(resolved.key, media_background_key(video));
    }

    #[test]
    fn the_output_and_the_live_monitor_paint_the_playing_frame_not_the_thumbnail() {
        let frame = "playing";
        let thumb = "thumbnail";
        for watch in [PictureWatch::Output, PictureWatch::LiveMonitor] {
            let got = shown_picture(watch, true, Some(&frame), Some(&"black"), Some(&thumb));
            assert_eq!(got, Some(&frame));
        }
    }

    #[test]
    fn a_video_with_no_frame_yet_is_black_not_the_thumbnail() {
        let got = shown_picture(
            PictureWatch::LiveMonitor,
            true,
            None,
            Some(&"black"),
            Some(&"thumbnail"),
        );
        assert_eq!(got, Some(&"black"));
        let got = shown_picture(
            PictureWatch::Output,
            true,
            None,
            Some(&"black"),
            Some(&"thumbnail"),
        );
        assert_eq!(got, Some(&"black"));
    }

    #[test]
    fn the_slide_preview_keeps_the_thumbnail_even_when_a_frame_is_ready() {
        let got = shown_picture(
            PictureWatch::SlidePreview,
            true,
            Some(&"playing"),
            Some(&"black"),
            Some(&"thumbnail"),
        );
        assert_eq!(got, Some(&"thumbnail"));
    }

    #[test]
    fn an_image_is_the_still_on_the_output_and_the_preview() {
        let got = shown_picture(
            PictureWatch::Output,
            false,
            Some(&"playing"),
            Some(&"black"),
            Some(&"image"),
        );
        assert_eq!(got, Some(&"image"));
        let got = shown_picture(
            PictureWatch::SlidePreview,
            false,
            None,
            None,
            Some(&"image"),
        );
        assert_eq!(got, Some(&"image"));
    }

    #[test]
    fn a_media_key_points_back_at_its_id() {
        assert_eq!(media_background_key(MediaId(4)), BackgroundKey(5));
        assert_eq!(media_id_from_key(BackgroundKey(5)), Some(MediaId(4)));
        assert_eq!(media_id_from_key(BackgroundKey::BUILT_IN), None);
        assert_eq!(media_id_from_key(BackgroundKey(u64::MAX)), None);
    }

    #[test]
    fn the_cache_keeps_eight_and_forgets_the_oldest() {
        assert_eq!(CACHE_MAX, 8);
        let mut order = Vec::new();
        for id in 1..=8 {
            assert!(remember(&mut order, MediaId(id)).is_empty());
        }
        assert_eq!(order, (1..=8).map(MediaId).collect::<Vec<_>>());

        assert_eq!(remember(&mut order, MediaId(9)), vec![MediaId(1)]);
        assert_eq!(order.first().copied(), Some(MediaId(2)));
        assert_eq!(order.last().copied(), Some(MediaId(9)));
        assert_eq!(order.len(), 8);

        assert!(remember(&mut order, MediaId(2)).is_empty());
        assert_eq!(order.last().copied(), Some(MediaId(2)));
        assert_eq!(remember(&mut order, MediaId(10)), vec![MediaId(3)]);
    }

    #[test]
    fn decode_keeps_a_small_image_and_fits_a_wide_one_inside_4k() {
        let small = temp_png("small", 20, 10);
        let decoded = decode_background_file(&small).unwrap();
        let _ = std::fs::remove_file(&small);
        assert_eq!((decoded.width, decoded.height), (20, 10));
        assert_eq!(decoded.rgba.len(), 20 * 10 * 4);

        let wide = temp_png("wide", 4000, 100);
        let decoded = decode_background_file(&wide).unwrap();
        let _ = std::fs::remove_file(&wide);
        assert_eq!((decoded.width, decoded.height), (3840, 96));
        assert_eq!(decoded.rgba.len(), 3840 * 96 * 4);
    }

    #[test]
    fn decode_rejects_a_side_longer_than_8192_and_scales_the_limit() {
        let over = temp_png("over", 8193, 2);
        let err = decode_background_file(&over).unwrap_err();
        let _ = std::fs::remove_file(&over);
        assert_eq!(
            err,
            BackgroundDecodeError::TooLarge {
                width: 8193,
                height: 2,
            }
        );

        let edge = temp_png("edge", 8192, 2);
        let decoded = decode_background_file(&edge).unwrap();
        let _ = std::fs::remove_file(&edge);
        assert!(decoded.width <= MAX_BACKGROUND_WIDTH);
        assert!(decoded.height <= MAX_BACKGROUND_HEIGHT);
        assert!(decoded.width >= 1 && decoded.height >= 1);
        assert!(decoded.width < 8192);
    }

    #[test]
    fn the_worker_returns_the_decoded_image() {
        let path = temp_png("worker", 30, 20);
        let mut pump = BackgroundPump::start();
        assert!(pump.request(MediaId(7), &path, None));
        let start = std::time::Instant::now();
        let mut got = None;
        while start.elapsed() < std::time::Duration::from_secs(2) {
            if let Some(done) = pump.poll().into_iter().next() {
                got = Some(done);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = std::fs::remove_file(&path);
        let done = got.expect("the worker finished within 2 s");
        assert_eq!(done.id, MediaId(7));
        let Some(Picture::Image(image)) = done.picture else {
            panic!("the png decoded");
        };
        assert_eq!(image.resolution(), [30, 20]);
        assert!(!pump.is_pending());
    }

    fn temp_png(name: &str, width: u32, height: u32) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "patmos-bg-{name}-{}-{width}x{height}.png",
            std::process::id()
        ));
        image::RgbImage::from_pixel(width, height, image::Rgb([20, 40, 80]))
            .save(&path)
            .unwrap();
        path
    }
}
