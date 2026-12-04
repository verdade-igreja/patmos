//! The snapshot a remote follows, and the one event that carries it.
//!
//! [`PatmosEvent::State`] is the whole visible picture. The app builds it and fans it out;
//! this module only defines the values.

use serde::Serialize;

/// One message on the remote stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum PatmosEvent {
    /// The whole visible state. Sent on connect and after a change.
    State(RemoteState),
}

/// Everything a connected remote needs to draw the service.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteState {
    pub event_name: String,
    pub run_order: Vec<RemoteItem>,
    pub live: Option<RemoteLive>,
    pub preview_mode: bool,
    /// Identifies this snapshot. Increases when the contents change.
    pub revision: u64,
    /// What the operator's centre is busy with. Not sent to phones (the JSON does not change);
    /// the app and the command check read it. A change counts as a new snapshot.
    #[serde(skip)]
    pub blocked: RemoteBlock,
}

/// Whether the operator's centre blocks phone commands. `Editing` is an open editor (inline
/// slide editor, deck field, new song, arrangement, template); `Recording` is timing recording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteBlock {
    #[default]
    None,
    Editing,
    Recording,
}

/// What a run-order entry is. Serializes as `song`, `video`, `deck`, `image`, `section` or
/// `announcement`. The last three are additive: a section is a header, an image goes live like a
/// deck of one image, an announcement is listed but never goes live from the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteKind {
    Song,
    Video,
    Deck,
    Image,
    Section,
    Announcement,
}

/// One run-order entry as the phone lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteItem {
    pub id: i64,
    pub kind: RemoteKind,
    pub title: String,
    pub artist: String,
    /// This entry is the one on the output.
    pub live: bool,
}

/// One row of the live arrangement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteRow {
    /// Slide text with markup removed ([`crate::plain`]). Lines stay joined with `\n`.
    pub text: String,
    /// The section's label. `None` on an instrumental row.
    pub section_label: Option<String>,
    pub step: usize,
    /// First row of this arrangement step.
    pub first_of_step: bool,
}

/// One section of the live song, in section order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteSection {
    pub index: usize,
    /// Short label, such as `"V"` or `"C"`.
    pub label: String,
    /// Stored display name. Empty when the song has none.
    pub name: String,
}

/// Playhead of a live video. The phone counts on from `position_ms` while `playing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteVideo {
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
}

/// Whether a [`RemoteMedia`] file is an image or a video. Serializes as `image` or `video`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteMediaKind {
    Image,
    Video,
}

/// A media file the output is showing: the live video, or the deck's current image.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteMedia {
    pub id: i64,
    pub kind: RemoteMediaKind,
    pub name: String,
    pub sha256: String,
}

/// The item on the output: a song, a video, or a deck.
///
/// `on_screen_text` is the plain text the output shows now, including during a detour.
/// It is `None` when text is cleared, the output is black, or the item is not a song.
/// `media` is the live video, or the deck's current image. `next_media_id` is the deck
/// image after that one, when a page can preload it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemoteLive {
    pub item: i64,
    pub title: String,
    pub rows: Vec<RemoteRow>,
    pub sections: Vec<RemoteSection>,
    /// Index into [`Self::rows`]. `None` during a detour, and for a video.
    pub row: Option<usize>,
    /// `(section, slide)` while playback is off the arrangement. `None` on a row.
    pub detour: Option<(usize, usize)>,
    pub black: bool,
    pub clear_text: bool,
    pub clear_background: bool,
    pub auto_running: bool,
    /// Milliseconds left on the current slide when this snapshot was built.
    /// `None` when auto mode is stopped, the slide has no timing, or a video is live.
    pub remaining_ms: Option<u64>,
    /// Set while a video item is live. A song leaves this empty.
    pub video: Option<RemoteVideo>,
    pub kind: RemoteKind,
    /// Plain text on the output now. `None` when nothing is drawn.
    pub on_screen_text: Option<String>,
    /// The live video, or the deck image currently shown.
    pub media: Option<RemoteMedia>,
    /// The deck image after [`Self::media`], when one follows.
    ///
    /// `None` for a song or a video, on the last image of a deck that does not loop, and when
    /// that next file is missing. A looping deck names the first image after the last.
    pub next_media_id: Option<i64>,
}
