//! obs-websocket client for the livestream computer.
//!
//! [`ObsClient`] is sync. Connecting, the scene list, and the five-second retry run on a
//! private thread with a current-thread Tokio runtime, so a missing OBS cannot stall the
//! operator window. [`commands_for`] turns a video moment into the calls that thread sends.
//! It never creates a source.

#![forbid(unsafe_code)]

mod client;
mod playback;
mod settings;
mod status;

pub use client::{ObsClient, ObsCommand, ObsMediaAction, ObsScene};
pub use playback::{ObsPlayback, ObsVideoEnd, VideoMoment, commands_for};
pub use settings::{DEFAULT_PORT, ObsSettings};
pub use status::{FAIL_NOT_FOUND, FAIL_TIMEOUT, FAIL_WRONG_PASSWORD, ObsStatus, failure_reason};
