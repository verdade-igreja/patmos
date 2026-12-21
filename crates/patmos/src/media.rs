//! Media tab decisions, and thumbnails decoded off the UI thread.
//!
//! The menu and the "choose the event background" mode are pure so they can be tested without a
//! window. A [`ThumbnailPump`] turns image files, and probed video thumbnails, into RGBA no
//! larger than [`THUMB_PX`] on a worker thread. The UI thread only uploads the finished image.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use eframe::egui;
use patmos_library::MediaId;

/// Longest side of a thumbnail, in pixels. Smaller images stay their own size.
pub(crate) const THUMB_PX: u32 = 160;

/// Extensions the import dialog offers. The library accepts this same list.
pub(crate) const MEDIA_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "mp4", "mov", "mkv", "webm", "m4v",
];

/// `30_000` is `0:30`. Minutes are the whole duration; seconds are always two digits.
pub(crate) fn format_duration(ms: u64) -> String {
    let total_secs = ms / 1000;
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    format!("{minutes}:{seconds:02}")
}

/// One decoded thumbnail: RGBA bytes, at most [`THUMB_PX`] on the longest side.
pub(crate) struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decode `path` and fit it inside [`THUMB_PX`]×[`THUMB_PX`].
///
/// The aspect ratio stays. An image already smaller than that box is not enlarged. A side longer
/// than 8192 px is rejected, the same limit as a background file.
pub(crate) fn decode_thumbnail(path: &Path) -> Result<Thumbnail, String> {
    let file = image::ImageReader::open(path).map_err(|err| err.to_string())?;
    let mut reader = file.with_guessed_format().map_err(|err| err.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let image = reader.decode().map_err(|err| err.to_string())?;
    // `DynamicImage::thumbnail` fits the box even when that means enlarging. A thumbnail stays
    // at most THUMB_PX on a side, and a smaller file keeps its own pixels.
    let image = if image.width() > THUMB_PX || image.height() > THUMB_PX {
        image.thumbnail(THUMB_PX, THUMB_PX)
    } else {
        image
    };
    let rgba = image.to_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    if width == 0 || height == 0 || width > THUMB_PX || height > THUMB_PX {
        return Err(format!(
            "thumbnail is {width}×{height}, outside 1..={THUMB_PX}"
        ));
    }
    Ok(Thumbnail {
        width,
        height,
        rgba: rgba.into_raw(),
    })
}

struct ThumbJob {
    id: MediaId,
    path: PathBuf,
}

/// A finished thumbnail as an egui image, or `None` when the file could not be decoded.
pub(crate) struct ThumbDone {
    pub id: MediaId,
    pub image: Option<egui::ColorImage>,
}

/// Sends image paths to a worker and collects finished thumbnails.
///
/// Dropping the pump drops the job sender. The worker then leaves. Call [`Self::request`] for
/// each image that is not cached yet, then [`Self::poll`] once a frame.
pub(crate) struct ThumbnailPump {
    jobs: Sender<ThumbJob>,
    done: Receiver<ThumbDone>,
    pending: HashSet<MediaId>,
}

impl ThumbnailPump {
    /// Spawn the worker. A failed spawn still returns a pump: [`Self::request`] then fails and
    /// the caller can mark those images as undecoded.
    pub(crate) fn start() -> Self {
        let (jobs, job_rx) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        if let Err(err) = std::thread::Builder::new()
            .name("patmos-thumbs".to_owned())
            .spawn(move || thumb_worker(job_rx, done_tx))
        {
            log::error!("thumbnail thread: {err}");
        }
        Self {
            jobs,
            done,
            pending: HashSet::new(),
        }
    }

    /// Queue `path` unless this id is already queued. `false` means the worker is gone.
    pub(crate) fn request(&mut self, id: MediaId, path: &Path) -> bool {
        if self.pending.contains(&id) {
            return true;
        }
        if self
            .jobs
            .send(ThumbJob {
                id,
                path: path.to_path_buf(),
            })
            .is_err()
        {
            return false;
        }
        self.pending.insert(id);
        true
    }

    /// Thumbnails finished since the last poll. A dead worker clears the queue.
    pub(crate) fn poll(&mut self) -> Vec<ThumbDone> {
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

fn thumb_worker(jobs: Receiver<ThumbJob>, done: Sender<ThumbDone>) {
    while let Ok(job) = jobs.recv() {
        let image = match decode_thumbnail(&job.path) {
            Ok(thumb) => Some(crate::background::color_image(
                thumb.width,
                thumb.height,
                &thumb.rgba,
            )),
            Err(err) => {
                log::warn!("thumbnail {}: {err}", job.path.display());
                None
            }
        };
        if done.send(ThumbDone { id: job.id, image }).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn duration_badge_is_minutes_and_seconds() {
        assert_eq!(format_duration(30_000), "0:30");
        assert_eq!(format_duration(65_000), "1:05");
        assert_eq!(format_duration(3_661_000), "61:01");
    }

    #[test]
    fn thumbnail_fits_inside_160_px_and_does_not_upscale() {
        let wide = temp_png("wide", 400, 200);
        let thumb = decode_thumbnail(&wide).unwrap();
        let _ = std::fs::remove_file(&wide);
        assert_eq!((thumb.width, thumb.height), (160, 80));
        assert_eq!(thumb.rgba.len(), 160 * 80 * 4);

        let small = temp_png("small", 30, 10);
        let thumb = decode_thumbnail(&small).unwrap();
        let _ = std::fs::remove_file(&small);
        assert_eq!((thumb.width, thumb.height), (30, 10));
        assert_eq!(thumb.rgba.len(), 30 * 10 * 4);
    }

    #[test]
    fn the_worker_returns_a_160_px_thumbnail() {
        let path = temp_png("worker", 320, 320);
        let mut pump = ThumbnailPump::start();
        assert!(pump.request(MediaId(7), &path));
        let start = Instant::now();
        let mut got = None;
        while start.elapsed() < Duration::from_secs(2) {
            if let Some(done) = pump.poll().into_iter().next() {
                got = Some(done);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = std::fs::remove_file(&path);
        let done = got.expect("the worker finished within 2 s");
        assert_eq!(done.id, MediaId(7));
        let image = done.image.expect("the png decoded");
        assert_eq!(image.resolution(), [160, 160]);
        assert!(!pump.is_pending());
    }

    fn temp_png(name: &str, width: u32, height: u32) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "patmos-thumb-{name}-{}-{width}x{height}.png",
            std::process::id()
        ));
        image::RgbImage::from_pixel(width, height, image::Rgb([20, 40, 80]))
            .save(&path)
            .unwrap();
        path
    }
}
