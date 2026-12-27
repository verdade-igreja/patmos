//! Core types for Patmos: songs, playback, timing, recording, auto mode, what the output
//! shows, how its text is laid out, the named look of a slide, and the remote event stream.
//! No UI.
//!
//! [`template::parse`] and [`template::write`] stay on that module, as do [`timing::parse`] and
//! [`timing::write`]. [`parse`] and [`write()`] here are the song file.

mod encaixe;
mod fade;
mod frame_stats;
mod lyrics;
mod lyrics_file;
mod playback;
mod song;
mod song_file;
mod song_text;
mod text_layout;

pub mod announce;
pub mod auto_mode;
pub mod events;
pub mod markup;
pub mod recording;
pub mod template;
pub mod timing;

pub use encaixe::{Encaixe, Gesture, Pick, Placement, PxRect, UvRect, pick, place, thumbnail_size};
pub use events::{
    PatmosEvent, RemoteBlock, RemoteItem, RemoteKind, RemoteLive, RemoteMedia, RemoteMediaKind,
    RemoteRow, RemoteSection, RemoteState, RemoteVideo,
};
pub use fade::Fade;
pub use frame_stats::FrameStats;
pub use lyrics::{lyrics_text, with_lyrics};
pub use lyrics_file::{decode, read_song};
pub use markup::{Marked, MarkerKind, Span, plain, spans, wrap_selection, wrap_text};
pub use playback::{BackgroundKey, Clear, Command, OutputState, Playback, Position, Row, rows};
pub use song::{
    DEFAULT_MAX_LINES, FirstLines, PasteHead, Section, SlideRule, SlideText, Song, SongError, Step,
};
pub use song_file::{SongFileError, SongFileErrorKind, parse, write};
pub use song_text::{TextError, TextErrorKind, from_text, plain_text, to_text};
pub use template::{
    Align, FontFamily, INTER_LINE_HEIGHT, MediaKey, Rgba, Template, TemplateError, TemplateKey,
    VerticalPosition,
};
pub use text_layout::{
    TextBox, TextLayout, base_font_size, fit_font_size, text_box, text_layout, wrap_width,
};
pub use timing::{Timing, TimingError};
