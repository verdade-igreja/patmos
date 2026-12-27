//! Video playback through libmpv's software renderer.
//!
//! [`Video::open`] and [`probe`] block, so the app calls them on a worker thread.
//! Frames are tightly packed RGBA; give each buffer back with [`Video::recycle`], or take
//! them on the render thread with a [`FrameSink`].

mod ffi;
mod player;
mod probe;
mod tone;

pub use player::Video;
pub use probe::{Probe, audio_devices, probe};
pub use tone::play_tone;

/// Where the file's audio is played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioOutput {
    Default,
    /// An mpv `audio-device` name.
    Device(String),
    Null,
}

/// How a file is opened.
#[derive(Clone, Debug)]
pub struct VideoOptions {
    pub looping: bool,
    /// No sound at all: `aid=no` (the audio track is not decoded, no device is opened).
    pub silent: bool,
    /// `0.0`–`1.0`. mpv's `volume` is `100 × this`.
    pub volume: f32,
    pub audio: AudioOutput,
    /// Largest render size. The frame fits in this, in [`Video::set_render_size`], and in the
    /// video's own size, without changing the aspect ratio or scaling up.
    pub max_render: [u32; 2],
    /// Start paused, so nothing is heard until [`Video::set_paused`]`(false)`.
    pub paused: bool,
}

/// One rendered frame. `rgba` is `size[0] * size[1] * 4` bytes, alpha 255.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

/// Takes frames on the render thread, for [`Video::open_into`].
pub trait FrameSink: Send + Sync {
    /// One new frame of `size`: `rows` holds `size[1]` rows of `stride` bytes, each row
    /// starting with `size[0]` RGBA pixels, alpha 255. Called on the render thread; the
    /// next frame waits until this returns.
    fn frame(&self, size: [u32; 2], rows: &[u8], stride: usize);
}

/// Why opening or probing a file failed.
#[derive(Debug, PartialEq, Eq)]
pub enum VideoError {
    /// The loaded libmpv is older than client API 1.109. `found` is `(major, minor)`.
    TooOld {
        found: (u32, u32),
    },
    Open(String),
    Timeout,
}

impl std::fmt::Display for VideoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VideoError::TooOld { found } => write!(
                f,
                "libmpv client API {}.{}; need at least 1.109",
                found.0, found.1
            ),
            VideoError::Open(message) => f.write_str(message),
            VideoError::Timeout => f.write_str("timed out waiting for libmpv"),
        }
    }
}

impl std::error::Error for VideoError {}

/// One mpv audio device. `audio_devices` puts `"auto"` first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub name: String,
    pub description: String,
}
