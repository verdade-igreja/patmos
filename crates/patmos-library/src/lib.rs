//! The church's songs, events, media, templates, timings, paired remotes and the operator's last
//! position, stored in one SQLite file.
//! No UI.
//!
//! A song is stored as its song-file text. `match_key` is [`normalise`] of the title, a unit
//! separator, and [`normalise`] of the artist, and is how import decides two files are the same
//! song. Item arrangements are stored as the `arrangement:` header syntax (`NULL` means the
//! song's own arrangement, `""` means deliberately empty). A timing is
//! `patmos_core::timing::write` text: one row for the song (`item_id` NULL) and one for an item.

mod announcement;
mod backup;
mod convert;
mod emet_run;
mod error;
mod fixed;
mod generated;
mod media;
mod normalise;
mod playlist;
mod run_capture;
mod run_manage;
mod run_template;
mod search;
mod template;
mod timing;
mod used;

pub use announcement::Announcement;
pub use backup::{BackupError, Progress, apply_pending_restore, stage_restore, write_backup};
pub use emet_run::EmetRun;
pub use error::LibraryError;
pub use fixed::FixedSection;
pub use generated::{
    Recipe, STILL_HEIGHT, STILL_WIDTH, paint_png, paint_rgb, recipe_by_id, recipes, shown_name,
};
pub use media::{
    Media, MediaId, MediaKind, SongBackground, THUMB_BOX, make_thumbnail, sha256_hex, thumbnail_in,
};
pub use normalise::normalise;
pub use patmos_core::Encaixe;
pub use playlist::{Playlist, PlaylistCapture, PlaylistId};
pub use run_capture::RunCapture;
pub use run_template::{RunTemplate, RunTemplateId, next_occurrence};
pub use search::{FoundLine, SongHit, SongIndex, find_in, fold_search};
pub use template::TemplateId;
pub use used::LastUsed;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chrono::NaiveDate;
use patmos_core::{Clear, Position, SlideRule, Song, SongError, Step};
use rusqlite::{Connection, OptionalExtension, params};

use error::sqlite;

/// Row id of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SongId(pub i64);

/// Row id of a song version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VersionId(pub i64);

/// Name of the version every song starts with.
pub const ORIGINAL_VERSION: &str = "Original";

/// Row id of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EventId(pub i64);

/// Row id of a run-order item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub i64);

/// Where the ids of files and decks outside the run order start, far from any song's.
const OUTSIDE_MEDIA: i64 = 1 << 40;
const OUTSIDE_DECK: i64 = 1 << 41;

impl ItemId {
    /// The id a song on air has while it is not in the run order. Row ids start at 1, so a
    /// negative id is never a row.
    pub fn outside(song: SongId) -> Self {
        Self(-song.0)
    }

    /// The id an image or a video has while it is opened from the library, outside the run
    /// order.
    pub fn outside_media(media: MediaId) -> Self {
        Self(-(OUTSIDE_MEDIA + media.0))
    }

    /// As [`Self::outside_media`], for a deck.
    pub fn outside_deck(deck: DeckId) -> Self {
        Self(-(OUTSIDE_DECK + deck.0))
    }

    /// The song of an [`Self::outside`] id. `None` for anything else.
    pub fn outside_song(self) -> Option<SongId> {
        (self.0 < 0 && self.0 > -OUTSIDE_MEDIA).then_some(SongId(-self.0))
    }

    /// An image, a video or a deck outside the run order. Nothing about it is stored.
    pub fn is_outside_file(self) -> bool {
        self.0 <= -OUTSIDE_MEDIA
    }

    /// Anything outside the run order.
    pub fn is_outside(self) -> bool {
        self.0 < 0
    }
}

/// Row id of a library deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeckId(pub i64);

/// Row id of a paired remote.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RemoteId(pub i64);

/// What a paired remote is allowed to do. Phones are [`Self::Control`]. The OBS link is
/// [`Self::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteScope {
    Control,
    Read,
}

/// Name of the single OBS link row. A new link deletes the previous one.
pub const OBS_LINK_NAME: &str = "OBS";

/// One paired remote as the operator list shows it. The token hash is not included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    pub id: RemoteId,
    pub name: String,
    /// Unix seconds when the remote was stored.
    pub created_at: i64,
    /// Unix seconds when the remote was last seen, or `None` until then.
    pub last_seen: Option<i64>,
    pub scope: RemoteScope,
}

/// One song as the library list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongSummary {
    pub id: SongId,
    pub title: String,
    pub artist: String,
    pub has_lyrics: bool,
    pub unsynced: bool,
}

/// One version of a song: its own text and slide rule under a name that is unique per song.
///
/// A song always has at least one. The first by `position` is the song's main version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongVersion {
    pub id: VersionId,
    pub song: SongId,
    pub name: String,
    pub rule: SlideRule,
    /// Whether `rule` was chosen for this version. Without one, the song's text model decides the
    /// lines per slide. A rule that differs from [`SlideRule::default`] counts as chosen.
    pub own_rule: bool,
    pub position: usize,
}

/// One occasion. Several events may share a date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: EventId,
    pub date: String,
    /// `HH:MM`, or empty when the run order has no time.
    pub time: String,
    pub name: String,
}

/// One item of a run order's checklist. Not a run-order row: a locked run order still takes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventCheck {
    pub position: usize,
    pub label: String,
    pub done: bool,
}

/// One song in an event's run order.
///
/// `arrangement` is `None` when the item uses the arrangement of its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: ItemId,
    pub song: SongId,
    /// `None` is the song's first version.
    pub version: Option<VersionId>,
    /// `None` is the song's own arrangement. `Some` empty is deliberately empty.
    pub arrangement: Option<Vec<Step>>,
}

/// What a video item does when it finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoEnd {
    /// Stay live and show the background chain, with no text.
    Background,
    /// Play again from the start.
    Loop,
    /// Keep the last frame.
    Hold,
}

/// A video in the run order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoItem {
    pub id: ItemId,
    pub media: MediaId,
    pub end: VideoEnd,
    /// This video's own level, 0 to 100. The global volume and mute apply on top of it.
    pub volume: u8,
}

/// Images in order (announcements…).
///
/// `interval_ms` is the auto-mode time per image (`None` means no automatic timing).
/// `looping` means that after the last image, auto mode goes back to the first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckItem {
    pub id: ItemId,
    /// The library deck this item points to.
    pub deck: DeckId,
    pub name: String,
    /// Images in run order.
    pub images: Vec<MediaId>,
    /// How each of [`Self::images`] meets the frame, in the same order. It belongs to the image
    /// in this deck: the file keeps its own for every other use.
    pub fits: Vec<Encaixe>,
    pub interval_ms: Option<u32>,
    pub looping: bool,
}

/// A deck as the library lists it. See [`Library::decks`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckEntry {
    pub id: DeckId,
    pub name: String,
    pub images: Vec<MediaId>,
}

/// A library deck and the run-order items that pointed at it, for undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckCapture {
    id: DeckId,
    name: String,
    images: Vec<MediaId>,
    fits: Vec<Encaixe>,
    items: Vec<CapturedDeckItem>,
}

impl DeckCapture {
    /// The deck's name when it was captured.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The deck's images when it was captured.
    pub fn images(&self) -> &[MediaId] {
        &self.images
    }

    /// How each of those images met the frame.
    pub fn fits(&self) -> &[Encaixe] {
        &self.fits
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CapturedDeckItem {
    id: i64,
    /// `None` for an item of a fixed section.
    event_id: Option<i64>,
    fixed_id: Option<i64>,
    position: i64,
    background_media: Option<i64>,
    template_id: Option<i64>,
    deck_interval_ms: Option<i64>,
    deck_loop: i64,
}

/// One image in the run order. It goes live like a deck of one image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageItem {
    pub id: ItemId,
    pub media: MediaId,
}

/// A section header. It owns the rows after it, up to the next section. It is never live.
///
/// `auto` is the section's autoplay settings as JSON (written when a section's autoplay is set); the
/// library stores it and does not read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionItem {
    pub id: ItemId,
    pub name: String,
    pub auto: Option<String>,
    /// The "Anúncios" section that [`Library::add_announcement_to_run`] fills. It has no
    /// autoplay.
    pub special: bool,
    /// In every run order: the same section, with the same items, in each that holds it.
    pub fixed: bool,
}

/// A library announcement placed in the run order. `announcement` is the id of an
/// [`Announcement`] (see [`Library::announcements`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnnouncementItem {
    pub id: ItemId,
    pub announcement: i64,
}

/// One row of an event's run order, in position order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunItem {
    Song(Item),
    Video(VideoItem),
    Deck(DeckItem),
    Image(ImageItem),
    Section(SectionItem),
    Announcement(AnnouncementItem),
}

impl RunItem {
    /// The row id, whichever kind this entry is.
    pub fn id(&self) -> ItemId {
        match self {
            RunItem::Song(item) => item.id,
            RunItem::Video(item) => item.id,
            RunItem::Deck(item) => item.id,
            RunItem::Image(item) => item.id,
            RunItem::Section(item) => item.id,
            RunItem::Announcement(item) => item.id,
        }
    }

    /// True for a section header.
    pub fn is_section(&self) -> bool {
        matches!(self, RunItem::Section(_))
    }

    /// The song row, when this entry is a song.
    pub fn as_song(&self) -> Option<&Item> {
        match self {
            RunItem::Song(item) => Some(item),
            _ => None,
        }
    }
}

/// What to do when an imported file matches a song already stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportMode {
    SkipExisting,
    ReplaceExisting,
}

/// How many files [`Library::import_folder`] added, replaced, skipped or rejected.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ImportReport {
    pub added: usize,
    pub replaced: usize,
    pub skipped: usize,
    pub failed: Vec<(PathBuf, ImportProblem)>,
}

/// Why a file of [`Library::import_folder`] did not become a song.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportProblem {
    /// The file could not be read, in the system's words.
    Unreadable(String),
    /// More than [`MAX_SONG_FILE`] bytes: not a song.
    TooLarge,
    /// The text was read and is not a song. It is kept so the operator can fix it.
    NotASong {
        text: String,
        error: patmos_core::SongFileError,
    },
}

/// The largest text file read as a song.
pub const MAX_SONG_FILE: u64 = 1024 * 1024;

/// What was on screen, saved so a restart can continue the event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionState {
    pub event: EventId,
    pub live_item: Option<ItemId>,
    pub position: Position,
    pub clear: Clear,
    pub preview_mode: bool,
    /// Media shown ahead of the item, event and template. `None` follows that chain.
    /// Switching to another event stores `None`.
    pub background_override: Option<MediaId>,
}

/// `user_version` of the migration that creates `templates` and inserts "Padrão".
///
/// Append-only: this is the third entry in [`MIGRATIONS`]. The row is inserted from
/// [`template::insert_standard`] in the same transaction, because its text is
/// `Template::standard` written by `patmos_core::template::write`.
const TEMPLATES_VERSION: i64 = 3;

/// `user_version` of the migration that gives decks their own library rows.
const DECKS_VERSION: i64 = 21;

/// One schema step.
///
/// `foreign_keys_off` runs `PRAGMA foreign_keys=OFF` before the transaction and `ON` after it,
/// including when the step fails. SQLite ignores that pragma inside a transaction, and dropping
/// `items` would otherwise cascade into `timings`.
struct Migration {
    sql: &'static str,
    foreign_keys_off: bool,
}

/// Schema migrations, in order. Each entry runs once, in one transaction, with `user_version`
/// set to its 1-based index before that transaction commits.
const MIGRATIONS: &[Migration] = &[
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE songs (
      id INTEGER PRIMARY KEY, title TEXT NOT NULL, artist TEXT NOT NULL,
      match_key TEXT NOT NULL, file TEXT NOT NULL, has_lyrics INTEGER NOT NULL,
      unsynced INTEGER NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL);
    CREATE TABLE events (id INTEGER PRIMARY KEY, date TEXT NOT NULL, name TEXT NOT NULL);
    CREATE TABLE items (
      id INTEGER PRIMARY KEY, event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
      position INTEGER NOT NULL, song_id INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
      arrangement TEXT);
    CREATE TABLE state (
      id INTEGER PRIMARY KEY CHECK (id = 1), event_id INTEGER NOT NULL,
      live_item INTEGER, pos_kind TEXT NOT NULL CHECK (pos_kind IN ('row','detour')),
      pos_row INTEGER NOT NULL, pos_section INTEGER NOT NULL, pos_slide INTEGER NOT NULL,
      black INTEGER NOT NULL, clear_text INTEGER NOT NULL, clear_background INTEGER NOT NULL,
      preview_mode INTEGER NOT NULL);
    ",
    },
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE media (
      id INTEGER PRIMARY KEY, kind TEXT NOT NULL CHECK (kind IN ('image', 'video')),
      name TEXT NOT NULL, file TEXT NOT NULL,
      width INTEGER, height INTEGER, duration_ms INTEGER, sha256 TEXT NOT NULL UNIQUE,
      added_at INTEGER NOT NULL);
    ALTER TABLE events ADD COLUMN background_media INTEGER REFERENCES media(id) ON DELETE SET NULL;
    ALTER TABLE items ADD COLUMN background_media INTEGER REFERENCES media(id) ON DELETE SET NULL;
    ",
    },
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE templates (
      id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, data TEXT NOT NULL,
      builtin INTEGER NOT NULL DEFAULT 0);
    ALTER TABLE events ADD COLUMN template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL;
    ALTER TABLE items ADD COLUMN template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL;
    ",
    },
    // `item_id` NULL is the song's own arrangement. IFNULL makes that scope unique: a plain
    // UNIQUE(song_id, item_id) would allow many NULL item ids.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE timings (id INTEGER PRIMARY KEY,
      song_id INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
      item_id INTEGER REFERENCES items(id) ON DELETE CASCADE,
      data TEXT NOT NULL);
    CREATE UNIQUE INDEX timings_scope ON timings(song_id, IFNULL(item_id, 0));
    ",
    },
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE remotes (
      id INTEGER PRIMARY KEY, name TEXT NOT NULL, token_hash TEXT NOT NULL UNIQUE,
      created_at INTEGER NOT NULL, last_seen INTEGER);
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    ",
    },
    // Rebuild `items` so a row can be a song, a video or a deck. Foreign keys are off for this
    // step: `DROP TABLE items` would otherwise delete per-item `timings`. Indexes on `items` are
    // recreated after the rename. `deck_images` is created once `items` has its new name.
    Migration {
        foreign_keys_off: true,
        sql: "
    CREATE TABLE items_new (
      id INTEGER PRIMARY KEY,
      event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      kind TEXT NOT NULL DEFAULT 'song' CHECK (kind IN ('song','video','deck')),
      song_id INTEGER REFERENCES songs(id) ON DELETE CASCADE,
      media_id INTEGER REFERENCES media(id) ON DELETE CASCADE,
      video_end TEXT NOT NULL DEFAULT 'background' CHECK (video_end IN ('background','loop','hold')),
      arrangement TEXT,
      background_media INTEGER REFERENCES media(id) ON DELETE SET NULL,
      template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL,
      deck_name TEXT,
      deck_interval_ms INTEGER,
      deck_loop INTEGER NOT NULL DEFAULT 0,
      CHECK ((kind = 'song' AND song_id IS NOT NULL) OR (kind = 'video' AND media_id IS NOT NULL)
          OR (kind = 'deck' AND deck_name IS NOT NULL)));
    INSERT INTO items_new (
      id, event_id, position, song_id, arrangement, background_media, template_id
    )
    SELECT id, event_id, position, song_id, arrangement, background_media, template_id FROM items;
    DROP TABLE items;
    ALTER TABLE items_new RENAME TO items;
    CREATE TABLE deck_images (
      item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
      PRIMARY KEY (item_id, position));
    ",
    },
    // One media in front of every item. `ON DELETE SET NULL` clears it with the file.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE state ADD COLUMN background_override INTEGER REFERENCES media(id) ON DELETE SET NULL;
    ",
    },
    // Phones stay `control`. The OBS link is a `read` row named "OBS".
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE remotes ADD COLUMN scope TEXT NOT NULL DEFAULT 'control'
      CHECK (scope IN ('control', 'read'));
    ",
    },
    // Song text moves from `songs.file` to `song_versions.file`. Every song gets one version
    // "Original" holding its current text. `items.version_id` NULL is the song's first version
    // (lowest `position`, then `id`). `split` and `max_lines` mirror the rule stored in the
    // version's file; old files carry no rule, so they take the default (2 lines per slide).
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE song_versions (
      id INTEGER PRIMARY KEY,
      song_id INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
      name TEXT NOT NULL, file TEXT NOT NULL,
      split TEXT NOT NULL DEFAULT 'lines' CHECK (split IN ('paragraph', 'lines')),
      max_lines INTEGER NOT NULL DEFAULT 2,
      position INTEGER NOT NULL,
      UNIQUE (song_id, name));
    INSERT INTO song_versions (song_id, name, file, position)
      SELECT id, 'Original', file, 0 FROM songs;
    ALTER TABLE songs DROP COLUMN file;
    ALTER TABLE items ADD COLUMN version_id INTEGER REFERENCES song_versions(id) ON DELETE SET NULL;
    ",
    },
    // A song's default text model: `songs.template_id` (NULL follows the run order's, then
    // "Padrão"). `song_versions.own_rule` tells a version whose rule was chosen from one that
    // takes the model's lines per slide. A version stored with a non-default rule already has
    // its own; every other version follows the model.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE songs ADD COLUMN template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL;
    ALTER TABLE song_versions ADD COLUMN own_rule INTEGER NOT NULL DEFAULT 0;
    UPDATE song_versions SET own_rule = 1 WHERE split <> 'lines' OR max_lines <> 2;
    ",
    },
    // Rebuild `items` so a row can also be a section header, an image or an announcement.
    // `announcement_id` has no foreign key (see the announcements migration).
    // `section_auto` holds the section's autoplay settings as JSON.
    Migration {
        foreign_keys_off: true,
        sql: "
    CREATE TABLE items_new (
      id INTEGER PRIMARY KEY,
      event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      kind TEXT NOT NULL DEFAULT 'song'
        CHECK (kind IN ('song','video','deck','image','section','announcement')),
      song_id INTEGER REFERENCES songs(id) ON DELETE CASCADE,
      media_id INTEGER REFERENCES media(id) ON DELETE CASCADE,
      video_end TEXT NOT NULL DEFAULT 'background' CHECK (video_end IN ('background','loop','hold')),
      arrangement TEXT,
      background_media INTEGER REFERENCES media(id) ON DELETE SET NULL,
      template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL,
      deck_name TEXT,
      deck_interval_ms INTEGER,
      deck_loop INTEGER NOT NULL DEFAULT 0,
      version_id INTEGER REFERENCES song_versions(id) ON DELETE SET NULL,
      section_name TEXT,
      section_auto TEXT,
      announcement_id INTEGER,
      CHECK ((kind = 'song' AND song_id IS NOT NULL) OR (kind = 'video' AND media_id IS NOT NULL)
          OR (kind = 'deck' AND deck_name IS NOT NULL)
          OR (kind = 'image' AND media_id IS NOT NULL)
          OR (kind = 'section' AND section_name IS NOT NULL)
          OR (kind = 'announcement' AND announcement_id IS NOT NULL)));
    INSERT INTO items_new (
      id, event_id, position, kind, song_id, media_id, video_end, arrangement, background_media,
      template_id, deck_name, deck_interval_ms, deck_loop, version_id
    )
    SELECT id, event_id, position, kind, song_id, media_id, video_end, arrangement,
      background_media, template_id, deck_name, deck_interval_ms, deck_loop, version_id
    FROM items;
    DROP TABLE items;
    ALTER TABLE items_new RENAME TO items;
    ",
    },
    // The announcement library. A run-order item of kind `announcement` refers to a row by
    // `items.announcement_id`. There is no foreign key (the column came first, and
    // SQLite cannot add one without rebuilding `items`), so [`Library::delete_announcement`]
    // removes the items itself. `last_used` is milliseconds since the epoch, kept strictly
    // increasing, so the latest used sorts first.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE announcements (
      id INTEGER PRIMARY KEY,
      name TEXT NOT NULL UNIQUE,
      text TEXT NOT NULL DEFAULT '',
      last_used INTEGER NOT NULL DEFAULT 0);
    ",
    },    // Playlists of media (the backgrounds panel picks from them). A file can be in many.
    // `builtin` marks "Fundos", which cannot be deleted. Deleting a media or a playlist removes
    // its memberships.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE playlists (
      id INTEGER PRIMARY KEY,
      name TEXT NOT NULL UNIQUE,
      position INTEGER NOT NULL,
      builtin INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE playlist_media (
      playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
      media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      PRIMARY KEY (playlist_id, media_id));
    INSERT INTO playlists (name, position, builtin) VALUES ('Fundos', 0, 1);
    ",
    },
    // Run-order lock and checklist. `events.run_template_id` is the template the run order came
    // from; it has no foreign key because the run-order templates table comes later.
    // Checklist positions are `0..n` within an event.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE events ADD COLUMN locked INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE events ADD COLUMN run_template_id INTEGER;
    CREATE TABLE event_checks (
      event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      label TEXT NOT NULL,
      done INTEGER NOT NULL DEFAULT 0,
      PRIMARY KEY (event_id, position));
    ",
    },
    // Run-order templates ("modelos de roteiro"). `events.run_template_id` (added above, with no
    // foreign key) refers to `run_templates`; deleting a template clears it in code.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE run_templates (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
    CREATE TABLE run_template_slots (
      template_id INTEGER NOT NULL REFERENCES run_templates(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      name TEXT NOT NULL,
      PRIMARY KEY (template_id, position));
    CREATE TABLE run_template_times (
      template_id INTEGER NOT NULL REFERENCES run_templates(id) ON DELETE CASCADE,
      time TEXT NOT NULL,
      PRIMARY KEY (template_id, time));
    CREATE TABLE run_template_checks (
      template_id INTEGER NOT NULL REFERENCES run_templates(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      label TEXT NOT NULL,
      PRIMARY KEY (template_id, position));
    ",
    },
    // The special "Anúncios" section: `section_special = 1` marks the one section of a run order
    // that announcements go into. It is kept when a run order is copied, and a section made by
    // hand never has it.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE items ADD COLUMN section_special INTEGER NOT NULL DEFAULT 0;
    ",
    },
    // A video's own volume (percent). Old videos keep playing at the global level.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE items ADD COLUMN video_volume INTEGER NOT NULL DEFAULT 100;
    ",
    },
    // One encaixe per media file. Existing rows letterbox (`fit`) until the operator chooses.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE media ADD COLUMN encaixe TEXT NOT NULL DEFAULT 'fit'
      CHECK (encaixe IN ('fill', 'fit', 'stretch', 'original'));
    ",
    },
    // A run order's time of day (`HH:MM`), so two services on one day tell apart. Old run
    // orders have none.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE events ADD COLUMN time TEXT NOT NULL DEFAULT '';
    ",
    },
    // Shipped stills: which recipe painted a file, and which recipes this library has
    // already been given. A deleted file leaves the recipe row, so it is not painted again.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE media ADD COLUMN recipe TEXT;
    CREATE TABLE generated_stills (
      recipe TEXT PRIMARY KEY,
      media_id INTEGER REFERENCES media(id) ON DELETE SET NULL);
    ",
    },
    // Decks live in the library. A run-order item points at one. The fill that groups today's
    // Slides entries runs in the same transaction; `deck_images` is dropped after that fill.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE decks (
      id INTEGER PRIMARY KEY,
      name TEXT NOT NULL);
    CREATE TABLE deck_slides (
      deck_id INTEGER NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
      PRIMARY KEY (deck_id, position));
    ALTER TABLE items ADD COLUMN deck_id INTEGER REFERENCES decks(id) ON DELETE CASCADE;
    ",
    },
    // A deck's image has its own encaixe. Each starts as its file's, so no deck looks different.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE deck_slides ADD COLUMN encaixe TEXT NOT NULL DEFAULT 'fit'
      CHECK (encaixe IN ('fill', 'fit', 'stretch', 'original'));
    UPDATE deck_slides
      SET encaixe = (SELECT media.encaixe FROM media WHERE media.id = deck_slides.media_id);
    ",
    },
    // A deleted run order stays until the next start, so "Desfazer" brings it back whole.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE events ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0;
    ",
    },
    // Fixed sections (in every run order). Their rows have no `event_id`; a row of kind
    // `fixed` keeps a section's place in one run order. `fixed_id` has no foreign key: the
    // code removes those rows, and undo rewrites a section without losing its places.
    // Every row of `items` is copied as it was.
    Migration {
        foreign_keys_off: true,
        sql: "
    CREATE TABLE items_new (
      id INTEGER PRIMARY KEY,
      event_id INTEGER REFERENCES events(id) ON DELETE CASCADE,
      position INTEGER NOT NULL,
      kind TEXT NOT NULL DEFAULT 'song'
        CHECK (kind IN ('song','video','deck','image','section','announcement','fixed')),
      song_id INTEGER REFERENCES songs(id) ON DELETE CASCADE,
      media_id INTEGER REFERENCES media(id) ON DELETE CASCADE,
      video_end TEXT NOT NULL DEFAULT 'background' CHECK (video_end IN ('background','loop','hold')),
      arrangement TEXT,
      background_media INTEGER REFERENCES media(id) ON DELETE SET NULL,
      template_id INTEGER REFERENCES templates(id) ON DELETE SET NULL,
      deck_name TEXT,
      deck_interval_ms INTEGER,
      deck_loop INTEGER NOT NULL DEFAULT 0,
      version_id INTEGER REFERENCES song_versions(id) ON DELETE SET NULL,
      section_name TEXT,
      section_auto TEXT,
      announcement_id INTEGER,
      section_special INTEGER NOT NULL DEFAULT 0,
      video_volume INTEGER NOT NULL DEFAULT 100,
      deck_id INTEGER REFERENCES decks(id) ON DELETE CASCADE,
      fixed_id INTEGER,
      CHECK ((kind = 'song' AND song_id IS NOT NULL) OR (kind = 'video' AND media_id IS NOT NULL)
          OR (kind = 'deck' AND deck_name IS NOT NULL)
          OR (kind = 'image' AND media_id IS NOT NULL)
          OR (kind = 'section' AND section_name IS NOT NULL)
          OR (kind = 'announcement' AND announcement_id IS NOT NULL)
          OR (kind = 'fixed' AND fixed_id IS NOT NULL AND event_id IS NOT NULL)));
    INSERT INTO items_new (
      id, event_id, position, kind, song_id, media_id, video_end, arrangement, background_media,
      template_id, deck_name, deck_interval_ms, deck_loop, version_id, section_name, section_auto,
      announcement_id, section_special, video_volume, deck_id
    )
    SELECT id, event_id, position, kind, song_id, media_id, video_end, arrangement,
      background_media, template_id, deck_name, deck_interval_ms, deck_loop, version_id,
      section_name, section_auto, announcement_id, section_special, video_volume, deck_id
    FROM items;
    DROP TABLE items;
    ALTER TABLE items_new RENAME TO items;
    ",
    },
    // Which run order came from which Emet service, and the songs the service had when it was
    // last brought in (ids, comma separated): a later update adds only the new ones.
    Migration {
        foreign_keys_off: false,
        sql: "
    CREATE TABLE emet_runs (
      event_id INTEGER PRIMARY KEY REFERENCES events(id) ON DELETE CASCADE,
      service_id TEXT NOT NULL,
      songs TEXT NOT NULL DEFAULT '');
    ",
    },
    // A song's own background, a file or a saved fundo animado, at most one of the two. It is
    // part of the song: `forget_backgrounds` leaves it.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE songs ADD COLUMN background_media INTEGER REFERENCES media(id) ON DELETE SET NULL;
    ALTER TABLE songs ADD COLUMN background_look INTEGER;
    ",
    },
    // The fundo animado a file was made from, by its number. It is not deleted with the fundo,
    // so there is no foreign key.
    Migration {
        foreign_keys_off: false,
        sql: "
    ALTER TABLE media ADD COLUMN made_from INTEGER;
    ",
    },
];

/// SQLite library: songs, events, the run order, media, templates, timings, paired remotes and
/// the last session.
pub struct Library {
    conn: Connection,
    /// See [`Library::songs_revision`]. SQLite's update hook writes it.
    songs_revision: Arc<AtomicU64>,
    /// Directory that contains the database file. [`Library::open_in_memory`] uses a temporary
    /// directory instead. The media folder is `dir/media`.
    dir: PathBuf,
    // Keeps the `open_in_memory` directory until this library is dropped. Dropped after `conn`.
    _scratch: Option<tempfile::TempDir>,
}

impl Library {
    /// Creates parent directories, the file and the schema, migrates, and takes an exclusive lock.
    ///
    /// A second Patmos opening the same file gets [`LibraryError::Locked`].
    pub fn open(path: &Path) -> Result<Library, LibraryError> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(LibraryError::Io)?;
        }
        let conn = Connection::open(path).map_err(sqlite)?;
        finish_open(conn, database_dir(path), None, Some(path))
    }

    /// An empty database that is not a file. Tests use this.
    ///
    /// The media folder lives in a temporary directory this library owns. Dropping the library
    /// removes that directory and anything imported into it.
    pub fn open_in_memory() -> Result<Library, LibraryError> {
        let scratch = tempfile::TempDir::new().map_err(LibraryError::Io)?;
        let dir = scratch.path().to_path_buf();
        let conn = Connection::open_in_memory().map_err(sqlite)?;
        finish_open(conn, dir, Some(scratch), None)
    }

    /// The folder that holds the database file and its media. For [`Self::open_in_memory`],
    /// the temporary folder this library owns.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `data_local_dir()/patmos.db` for `ProjectDirs::from("org", "verdade-igreja", "patmos")`.
    ///
    /// Linux: `~/.local/share/patmos/patmos.db`. macOS:
    /// `~/Library/Application Support/org.verdade-igreja.patmos/patmos.db`. Windows:
    /// `%LOCALAPPDATA%\verdade-igreja\patmos\data\patmos.db`. `None` when the home directory
    /// cannot be found.
    pub fn default_path() -> Option<PathBuf> {
        directories::ProjectDirs::from("org", "verdade-igreja", "patmos")
            .map(|dirs| dirs.data_local_dir().join("patmos.db"))
    }

    /// Validates `song` and stores it. `unsynced` is false.
    pub fn add_song(&mut self, song: &Song) -> Result<SongId, LibraryError> {
        song.validate().map_err(LibraryError::Invalid)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let id = insert_song(&tx, song)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// The song's first version.
    pub fn get_song(&self, id: SongId) -> Result<Song, LibraryError> {
        load_song_at(&self.conn, id, None)
    }

    /// Validates like [`Self::add_song`] and writes the song's first version.
    ///
    /// Title and artist are the song's, so they are written from `song`. When the section labels
    /// change, every stored arrangement of an item on that version is rewritten in the same
    /// transaction: each label is resolved to its index in the old text and written as the new
    /// text's label at that index. A step whose index no longer exists is dropped. An
    /// arrangement that is `NULL` (the version's own) is left alone.
    pub fn update_song(
        &mut self,
        id: SongId,
        song: &Song,
        unsynced: bool,
    ) -> Result<(), LibraryError> {
        self.update_song_at(id, None, song, unsynced)
    }

    /// Like [`Self::get_song`] for one version of the song. `None` is the first version. A
    /// version of another song is [`LibraryError::NotFound`].
    pub fn get_song_at(
        &self,
        id: SongId,
        version: Option<VersionId>,
    ) -> Result<Song, LibraryError> {
        load_song_at(&self.conn, id, version)
    }

    /// Like [`Self::update_song`] for one version of the song. `None` is the first version.
    ///
    /// Writing the first version also writes the song's title, artist and match key. Another
    /// version keeps the song's title and artist. Either way the song becomes `unsynced` as
    /// given.
    pub fn update_song_at(
        &mut self,
        id: SongId,
        version: Option<VersionId>,
        song: &Song,
        unsynced: bool,
    ) -> Result<(), LibraryError> {
        song.validate().map_err(LibraryError::Invalid)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let version = resolve_version(&tx, id, version)?;
        write_version(&tx, id, version, song, unsynced)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The song text of one version, with the song's title and artist.
    pub fn get_version_song(&self, version: VersionId) -> Result<Song, LibraryError> {
        let song = version_song_id(&self.conn, version)?;
        load_song_at(&self.conn, song, Some(version))
    }

    /// The song a version belongs to. A missing version is [`LibraryError::NotFound`].
    pub fn song_of_version(&self, version: VersionId) -> Result<SongId, LibraryError> {
        version_song_id(&self.conn, version)
    }

    /// The song's versions in order; the first is the main one.
    pub fn versions(&self, song: SongId) -> Result<Vec<SongVersion>, LibraryError> {
        require_song(&self.conn, song)?;
        list_versions(&self.conn, song)
    }

    /// Stores `text` as a new last version named `name`.
    ///
    /// The name is trimmed. An empty name is [`LibraryError::EmptyName`]; one the song already
    /// has is [`LibraryError::Duplicate`]. Title and artist are the song's, whatever `text`
    /// says. A missing song is [`LibraryError::NotFound`].
    pub fn create_version(
        &mut self,
        song: SongId,
        name: &str,
        text: &Song,
    ) -> Result<VersionId, LibraryError> {
        text.validate().map_err(LibraryError::Invalid)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_song(&tx, song)?;
        let name = checked_version_name(&tx, song, None, name)?;
        let text = with_song_header(&tx, song, text)?;
        let id = insert_version(&tx, song, &name, &text)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// A new last version named `name` that starts as a copy of `from`, text and slide rule.
    pub fn copy_version(&mut self, from: VersionId, name: &str) -> Result<VersionId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song = version_song_id(&tx, from)?;
        let name = checked_version_name(&tx, song, None, name)?;
        let text = load_song_at(&tx, song, Some(from))?;
        let id = insert_version(&tx, song, &name, &text)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Writes the text of one version. Same rules as [`Self::update_song_at`].
    pub fn update_version(
        &mut self,
        version: VersionId,
        text: &Song,
        unsynced: bool,
    ) -> Result<(), LibraryError> {
        let song = version_song_id(&self.conn, version)?;
        self.update_song_at(song, Some(version), text, unsynced)
    }

    /// Renames a version. The name is trimmed and stays unique within the song; keeping the
    /// version's own name is allowed.
    pub fn rename_version(&mut self, version: VersionId, name: &str) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song = version_song_id(&tx, version)?;
        let name = checked_version_name(&tx, song, Some(version), name)?;
        tx.execute(
            "UPDATE song_versions SET name = ?1 WHERE id = ?2",
            params![name, version.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Chooses the slide rule of a version, or with `None` takes it back to the song's text
    /// model: the stored rule becomes [`SlideRule::default`] and the version has no rule of its
    /// own. `Some(SlideRule::default())` is a chosen rule that happens to equal the default.
    pub fn set_version_rule(
        &mut self,
        version: VersionId,
        rule: Option<SlideRule>,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song = version_song_id(&tx, version)?;
        let mut text = load_song_at(&tx, song, Some(version))?;
        text.slide_rule = rule.unwrap_or_default();
        set_version_text(&tx, version.0, &text)?;
        tx.execute(
            "UPDATE song_versions SET own_rule = ?1 WHERE id = ?2",
            params![i64::from(rule.is_some()), version.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The song a song item plays. A video or deck item is [`LibraryError::NotSong`]; a missing
    /// item is [`LibraryError::NotFound`].
    pub fn song_of_item(&self, item: ItemId) -> Result<SongId, LibraryError> {
        item_song(&self.conn, item)
    }

    /// The rule the item's version chose for itself, or `None` when the version follows the
    /// text model. A video or deck item is [`LibraryError::NotSong`]; a missing item is
    /// [`LibraryError::NotFound`].
    pub fn item_own_rule(&self, item: ItemId) -> Result<Option<SlideRule>, LibraryError> {
        let song = item_song(&self.conn, item)?;
        let version: Option<i64> = self
            .conn
            .query_row(
                "SELECT version_id FROM items WHERE id = ?1",
                [item.0],
                |row| row.get(0),
            )
            .map_err(row_err)?;
        let version = resolve_version(&self.conn, song, version.map(VersionId))?;
        let (split, max_lines, own): (String, i64, i64) = self
            .conn
            .query_row(
                "SELECT split, max_lines, own_rule FROM song_versions WHERE id = ?1",
                [version],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(row_err)?;
        Ok((own != 0).then(|| rule_from_columns(&split, max_lines)))
    }

    /// Deletes a version. The last version of a song is [`LibraryError::LastVersion`].
    ///
    /// Run-order items on it (and, when it is the first version, items with no version) move to
    /// the song's first remaining version. They also lose their own arrangement and item
    /// timing, since both name sections of the deleted text.
    pub fn delete_version(&mut self, version: VersionId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song = version_song_id(&tx, version)?;
        let first = resolve_version(&tx, song, None)?;
        let remaining: Option<i64> = tx
            .query_row(
                "SELECT id FROM song_versions WHERE song_id = ?1 AND id <> ?2
                 ORDER BY position ASC, id ASC LIMIT 1",
                params![song.0, version.0],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?;
        let Some(target) = remaining else {
            return Err(LibraryError::LastVersion);
        };
        let moved = items_on_version(&tx, song, version.0, first == version.0)?;
        for item in moved {
            tx.execute(
                "UPDATE items SET version_id = ?1, arrangement = NULL WHERE id = ?2",
                params![target, item],
            )
            .map_err(sqlite)?;
            tx.execute("DELETE FROM timings WHERE item_id = ?1", [item])
                .map_err(sqlite)?;
        }
        tx.execute("DELETE FROM song_versions WHERE id = ?1", [version.0])
            .map_err(sqlite)?;
        if first == version.0 {
            refresh_has_lyrics(&tx, song)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// How many run-order items, in any event, play this version. Items with no version count for
    /// the song's first version.
    pub fn version_run_order_uses(&self, version: VersionId) -> Result<usize, LibraryError> {
        let song = version_song_id(&self.conn, version)?;
        let first = resolve_version(&self.conn, song, None)?;
        Ok(items_on_version(&self.conn, song, version.0, first == version.0)?.len())
    }

    /// Appends `song` to the event's run order on one of its versions. `None` is the first.
    pub fn add_item_version(
        &mut self,
        event: EventId,
        song: SongId,
        version: Option<VersionId>,
    ) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_song(&tx, song)?;
        if let Some(version) = version {
            resolve_version(&tx, song, Some(version))?;
        }
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, song_id, version_id, arrangement)
             VALUES (?1, ?2, 'song', ?3, ?4, NULL)",
            params![event.0, position, song.0, version.map(|v| v.0)],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Moves a song item to another version of its song (`None` is the first). The item's own
    /// arrangement is dropped, since it names sections of the old text.
    pub fn set_item_version(
        &mut self,
        item: ItemId,
        version: Option<VersionId>,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song = item_song(&tx, item)?;
        if let Some(version) = version {
            resolve_version(&tx, song, Some(version))?;
        }
        tx.execute(
            "UPDATE items SET version_id = ?1, arrangement = NULL WHERE id = ?2",
            params![version.map(|v| v.0), item.0],
        )
        .map_err(sqlite)?;
        tx.execute("DELETE FROM timings WHERE item_id = ?1", [item.0])
            .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Deletes the song, its versions, its run-order items and its timings, in one transaction.
    pub fn delete_song(&mut self, id: SongId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute("DELETE FROM songs WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The song whose title and artist fold to the same key, if there is one.
    ///
    /// The key is the one import uses, so a file and an Emet lyric for the same
    /// title and artist are one song.
    pub fn find_song(&self, title: &str, artist: &str) -> Result<Option<SongId>, LibraryError> {
        let probe = Song {
            title: title.to_owned(),
            artist: artist.to_owned(),
            ..Song::default()
        };
        let key = match_key(&probe);
        self.conn
            .query_row(
                "SELECT id FROM songs WHERE match_key = ?1 ORDER BY id LIMIT 1",
                [key],
                |row| row.get(0).map(SongId),
            )
            .optional()
            .map_err(sqlite)
    }

    /// Whether this song is marked "não enviado". A missing song is [`LibraryError::NotFound`].
    pub fn song_unsynced(&self, id: SongId) -> Result<bool, LibraryError> {
        self.conn
            .query_row("SELECT unsynced FROM songs WHERE id = ?1", [id.0], |row| {
                row.get::<_, i64>(0).map(|value| value != 0)
            })
            .optional()
            .map_err(sqlite)?
            .ok_or(LibraryError::NotFound)
    }

    /// Every song, in no particular order. Search them with [`SongIndex`].
    pub fn summaries(&self) -> Result<Vec<SongSummary>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, artist, has_lyrics, unsynced FROM songs")
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(SongSummary {
                    id: SongId(row.get(0)?),
                    title: row.get(1)?,
                    artist: row.get(2)?,
                    has_lyrics: row.get::<_, i64>(3)? != 0,
                    unsynced: row.get::<_, i64>(4)? != 0,
                })
            })
            .map_err(sqlite)?;
        let mut summaries = Vec::new();
        for row in rows {
            summaries.push(row.map_err(sqlite)?);
        }
        Ok(summaries)
    }

    /// The stored text of every version of `songs`, main version first.
    pub(crate) fn song_files(
        &self,
        songs: &[SongId],
    ) -> Result<std::collections::HashMap<SongId, Vec<String>>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare_cached(
                "SELECT file FROM song_versions WHERE song_id = ?1 ORDER BY position ASC, id ASC",
            )
            .map_err(sqlite)?;
        songs
            .iter()
            .map(|song| {
                let files = stmt
                    .query_map([song.0], |row| row.get(0))
                    .and_then(Iterator::collect)
                    .map_err(sqlite)?;
                Ok((*song, files))
            })
            .collect()
    }

    /// Changes whenever a song or one of its versions is written, so a reader knows that its
    /// copy is old without reading anything.
    #[must_use]
    pub fn songs_revision(&self) -> u64 {
        self.songs_revision.load(Ordering::Relaxed)
    }

    /// Imports every regular `.txt` file in `dir` (ASCII case-insensitive), sorted by file name.
    ///
    /// Not recursive. A file is Patmos's own or plain lyrics ([`patmos_core::read_song`]);
    /// `verse` names a stanza with no name. Each file is parsed and written in its own transaction. A file that does
    /// not parse is listed in [`ImportReport::failed`] and the rest continue. An existing
    /// `match_key` is skipped or replaced in place (same [`SongId`], items kept, `unsynced`
    /// false). Only a directory that cannot be read returns `Err`.
    pub fn import_folder(
        &mut self,
        dir: &Path,
        mode: ImportMode,
        verse: &str,
    ) -> Result<ImportReport, LibraryError> {
        let every = |_: usize, _: usize, _: &Path| true;
        import_songs(&[dir.to_path_buf()], mode, verse, every, |song, mode| {
            store_song(&mut self.conn, song, mode)
        })
    }

    /// [`Library::import_folder`] for a library other threads use, from files and folders: they
    /// are read and parsed without the lock, which is taken for one song's write at a time.
    pub fn import_song_files_shared(
        library: &Mutex<Library>,
        paths: &[PathBuf],
        mode: ImportMode,
        verse: &str,
    ) -> Result<ImportReport, LibraryError> {
        Self::import_song_files_watched(library, paths, mode, verse, |_, _, _| true)
    }

    /// [`Library::import_song_files_shared`] that reports each file before it is read, as
    /// `(its number from 1, the number of files, its path)`. `false` stops before that file:
    /// the songs already stored stay, and the report counts only them.
    pub fn import_song_files_watched(
        library: &Mutex<Library>,
        paths: &[PathBuf],
        mode: ImportMode,
        verse: &str,
        step: impl FnMut(usize, usize, &Path) -> bool,
    ) -> Result<ImportReport, LibraryError> {
        import_songs(paths, mode, verse, step, |song, mode| {
            let mut library = library
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            store_song(&mut library.conn, song, mode)
        })
    }

    /// Writes the song's file to `path`.
    pub fn export_song(&self, id: SongId, path: &Path) -> Result<(), LibraryError> {
        let song = self.get_song(id)?;
        std::fs::write(path, patmos_core::write(&song)).map_err(LibraryError::Io)?;
        Ok(())
    }

    /// `date` must be a real calendar day written `YYYY-MM-DD`.
    pub fn create_event(&mut self, date: &str, name: &str) -> Result<EventId, LibraryError> {
        validate_date(date)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        tx.execute(
            "INSERT INTO events (date, name) VALUES (?1, ?2)",
            params![date, name],
        )
        .map_err(sqlite)?;
        let id = EventId(tx.last_insert_rowid());
        fixed::add_all(&tx, id)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Newest date first. Events on the same date keep creation order.
    pub fn events(&self) -> Result<Vec<Event>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, date, time, name FROM events WHERE deleted = 0
                 ORDER BY date DESC, id ASC",
            )
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Event {
                    id: EventId(row.get(0)?),
                    date: row.get(1)?,
                    time: row.get(2)?,
                    name: row.get(3)?,
                })
            })
            .map_err(sqlite)?;
        collect_rows(rows)
    }

    pub fn event(&self, id: EventId) -> Result<Event, LibraryError> {
        self.conn
            .query_row(
                "SELECT id, date, time, name FROM events WHERE id = ?1",
                [id.0],
                |row| {
                    Ok(Event {
                        id: EventId(row.get(0)?),
                        date: row.get(1)?,
                        time: row.get(2)?,
                        name: row.get(3)?,
                    })
                },
            )
            .map_err(row_err)
    }

    /// Whether the event's run order is locked. A missing event is [`LibraryError::NotFound`].
    pub fn event_locked(&self, event: EventId) -> Result<bool, LibraryError> {
        self.conn
            .query_row(
                "SELECT locked FROM events WHERE id = ?1",
                [event.0],
                |row| row.get::<_, i64>(0),
            )
            .map(|locked| locked != 0)
            .map_err(row_err)
    }

    /// Locks or unlocks the run order. While locked, every call that adds, removes, moves or
    /// renames a row returns [`LibraryError::EventLocked`] and changes nothing. The checklist
    /// is not affected.
    pub fn set_event_locked(&mut self, event: EventId, locked: bool) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute(
                "UPDATE events SET locked = ?1 WHERE id = ?2",
                params![i64::from(locked), event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// The id of the template the run order came from, if any. The run-order templates table it
    /// refers to.
    pub fn event_run_template(&self, event: EventId) -> Result<Option<i64>, LibraryError> {
        self.conn
            .query_row(
                "SELECT run_template_id FROM events WHERE id = ?1",
                [event.0],
                |row| row.get(0),
            )
            .map_err(row_err)
    }

    /// Sets the run order's time of day: `HH:MM`, or empty for none. Another text is
    /// [`LibraryError::BadTime`]; a missing event is [`LibraryError::NotFound`].
    pub fn set_event_time(&mut self, event: EventId, time: &str) -> Result<(), LibraryError> {
        if !time.is_empty() {
            run_template::parse_time(time)?;
        }
        let changed = self
            .conn
            .execute(
                "UPDATE events SET time = ?1 WHERE id = ?2",
                params![time, event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// Records the template the run order came from (`None` clears it).
    pub fn set_event_run_template(
        &mut self,
        event: EventId,
        template: Option<i64>,
    ) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute(
                "UPDATE events SET run_template_id = ?1 WHERE id = ?2",
                params![template, event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// The run order's checklist, in order.
    pub fn event_checks(&self, event: EventId) -> Result<Vec<EventCheck>, LibraryError> {
        require_event(&self.conn, event)?;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT position, label, done FROM event_checks
                 WHERE event_id = ?1 ORDER BY position ASC",
            )
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([event.0], |row| {
                Ok(EventCheck {
                    position: row.get::<_, i64>(0)? as usize,
                    label: row.get(1)?,
                    done: row.get::<_, i64>(2)? != 0,
                })
            })
            .map_err(sqlite)?;
        collect_rows(rows)
    }

    /// Appends an unticked checklist item. The label is trimmed and must not be empty
    /// ([`LibraryError::EmptyLabel`]). Works while the run order is locked. Returns its position.
    pub fn add_event_check(&mut self, event: EventId, label: &str) -> Result<usize, LibraryError> {
        let label = label.trim();
        if label.is_empty() {
            return Err(LibraryError::EmptyLabel);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        let position: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM event_checks WHERE event_id = ?1",
                [event.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        tx.execute(
            "INSERT INTO event_checks (event_id, position, label, done) VALUES (?1, ?2, ?3, 0)",
            params![event.0, position, label],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(position as usize)
    }

    /// Flips the item at `position` and returns its new state. A missing item is
    /// [`LibraryError::NotFound`].
    pub fn toggle_event_check(
        &mut self,
        event: EventId,
        position: usize,
    ) -> Result<bool, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let done: i64 = tx
            .query_row(
                "SELECT done FROM event_checks WHERE event_id = ?1 AND position = ?2",
                params![event.0, position as i64],
                |row| row.get(0),
            )
            .map_err(row_err)?;
        let now = i64::from(done == 0);
        tx.execute(
            "UPDATE event_checks SET done = ?1 WHERE event_id = ?2 AND position = ?3",
            params![now, event.0, position as i64],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(now != 0)
    }

    /// Removes the item at `position`; the ones after it move up so positions stay `0..n`.
    /// A missing item is [`LibraryError::NotFound`].
    pub fn remove_event_check(
        &mut self,
        event: EventId,
        position: usize,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "DELETE FROM event_checks WHERE event_id = ?1 AND position = ?2",
                params![event.0, position as i64],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.execute(
            "UPDATE event_checks SET position = position - 1
             WHERE event_id = ?1 AND position > ?2",
            params![event.0, position as i64],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The event's run order, in position order.
    ///
    /// A missing event is [`LibraryError::NotFound`].
    pub fn run_order(&self, event: EventId) -> Result<Vec<RunItem>, LibraryError> {
        self.event(event)?;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT items.id, items.kind, items.song_id, items.arrangement,
                        (SELECT v.file FROM song_versions v WHERE v.id = COALESCE(
                            items.version_id,
                            (SELECT f.id FROM song_versions f WHERE f.song_id = items.song_id
                             ORDER BY f.position ASC, f.id ASC LIMIT 1))),
                        items.media_id, items.video_end,
                        COALESCE(decks.name, items.deck_name),
                        items.deck_interval_ms, items.deck_loop, items.version_id,
                        items.section_name, items.section_auto, items.announcement_id,
                        items.section_special, items.video_volume, items.deck_id,
                        items.event_id IS NULL
                 FROM items
                 LEFT JOIN decks ON decks.id = items.deck_id
                 WHERE items.id = ?1",
            )
            .map_err(sqlite)?;
        let mut items = Vec::new();
        for id in fixed::flat_ids(&self.conn, event)? {
            let row = stmt
                .query_row([id], |row| {
                    Ok(RunRow {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        song_id: row.get(2)?,
                        arrangement: row.get(3)?,
                        file: row.get(4)?,
                        media_id: row.get(5)?,
                        video_end: row.get(6)?,
                        deck_name: row.get(7)?,
                        deck_interval_ms: row.get(8)?,
                        deck_loop: row.get(9)?,
                        version_id: row.get(10)?,
                        section_name: row.get(11)?,
                        section_auto: row.get(12)?,
                        announcement_id: row.get(13)?,
                        section_special: row.get::<_, i64>(14)? != 0,
                        video_volume: row.get(15)?,
                        deck_id: row.get(16)?,
                        fixed: row.get(17)?,
                    })
                })
                .map_err(sqlite)?;
            items.push(decode_run_item(&self.conn, row)?);
        }
        Ok(items)
    }

    /// Appends `song` to the event's run order, using the song's own arrangement.
    pub fn add_item(&mut self, event: EventId, song: SongId) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_song(&tx, song)?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, song_id, arrangement)
             VALUES (?1, ?2, 'song', ?3, NULL)",
            params![event.0, position, song.0],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Appends a video to the event's run order. It ends by returning to the background.
    ///
    /// An image is [`LibraryError::WrongMediaKind`]. A missing event or media id is
    /// [`LibraryError::NotFound`].
    pub fn add_video_item(
        &mut self,
        event: EventId,
        media: MediaId,
    ) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_video(&tx, media)?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, media_id) VALUES (?1, ?2, 'video', ?3)",
            params![event.0, position, media.0],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Sets what the video item does when it finishes.
    ///
    /// A missing id, or an item that is not a video, is [`LibraryError::NotFound`].
    pub fn set_video_end(&mut self, item: ItemId, end: VideoEnd) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE items SET video_end = ?1 WHERE id = ?2 AND kind = 'video'",
                params![video_end_label(end), item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Sets the video item's own volume, 0 to 100 (more is kept at 100).
    ///
    /// A missing id, or an item that is not a video, is [`LibraryError::NotFound`].
    pub fn set_video_volume(&mut self, item: ItemId, volume: u8) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE items SET video_volume = ?1 WHERE id = ?2 AND kind = 'video'",
                params![i64::from(volume.min(100)), item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Appends a deck of images to the event's run order.
    ///
    /// An empty list is [`LibraryError::EmptyDeck`]. A video in `images` is
    /// [`LibraryError::WrongMediaKind`]. A missing event or media id is [`LibraryError::NotFound`].
    pub fn add_deck_item(
        &mut self,
        event: EventId,
        name: &str,
        images: &[MediaId],
    ) -> Result<ItemId, LibraryError> {
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_images(&tx, images)?;
        let deck = match matching_deck(&tx, name, images)? {
            Some(id) => id,
            None => insert_deck(&tx, name, images, &[])?,
        };
        let id = insert_deck_item(&tx, event, deck, name)?;
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// A deck in the library alone, in no run order. The same name and images as a stored deck
    /// give that one back.
    pub fn create_deck(&mut self, name: &str, images: &[MediaId]) -> Result<DeckId, LibraryError> {
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_images(&tx, images)?;
        let deck = match matching_deck(&tx, name, images)? {
            Some(id) => id,
            None => insert_deck(&tx, name, images, &[])?,
        };
        tx.commit().map_err(sqlite)?;
        Ok(deck)
    }

    /// Appends a run-order item that points at library deck `deck`.
    pub fn add_library_deck(
        &mut self,
        event: EventId,
        deck: DeckId,
    ) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        let name = deck_name(&tx, deck)?;
        let id = insert_deck_item(&tx, event, deck, &name)?;
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// The library decks, newest first. A deck stays listed after it leaves every run order.
    pub fn decks(&self) -> Result<Vec<DeckEntry>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM decks ORDER BY id DESC")
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        let mut decks = Vec::new();
        for (id, name) in rows {
            let images = deck_slide_ids(&self.conn, DeckId(id))?;
            if images.is_empty() {
                continue;
            }
            decks.push(DeckEntry {
                id: DeckId(id),
                name,
                images,
            });
        }
        Ok(decks)
    }

    /// How many run orders have an item that points at `deck`.
    pub fn deck_run_orders(&self, deck: DeckId) -> Result<usize, LibraryError> {
        let count: i64 = self
            .conn
            .query_row(
                // A fixed section counts once, however many run orders hold it.
                "SELECT COUNT(DISTINCT event_id) + COUNT(DISTINCT fixed_id)
                 FROM items WHERE deck_id = ?1",
                [deck.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        usize::try_from(count).map_err(|_| LibraryError::NotFound)
    }

    /// Replaces a deck's name, images, their encaixes, auto-mode interval and loop flag.
    ///
    /// `fits` goes with `images`, in the same order. An image without one is [`Encaixe::Fit`].
    /// An empty list is [`LibraryError::EmptyDeck`]. A video in `images` is
    /// [`LibraryError::WrongMediaKind`]. A missing id, or an item that is not a deck, is
    /// [`LibraryError::NotFound`]. A missing media id is [`LibraryError::NotFound`].
    pub fn update_deck(
        &mut self,
        item: ItemId,
        name: &str,
        images: &[MediaId],
        fits: &[Encaixe],
        interval_ms: Option<u32>,
        looping: bool,
    ) -> Result<(), LibraryError> {
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let event = item_event(&tx, item)?;
        require_unlocked(&tx, event)?;
        require_images(&tx, images)?;
        let deck = item_deck(&tx, item)?;
        tx.execute(
            "UPDATE decks SET name = ?1 WHERE id = ?2",
            params![name, deck.0],
        )
        .map_err(sqlite)?;
        tx.execute("DELETE FROM deck_slides WHERE deck_id = ?1", [deck.0])
            .map_err(sqlite)?;
        write_deck_slides(&tx, deck, images, fits)?;
        tx.execute(
            "UPDATE items SET deck_name = ?1 WHERE deck_id = ?2",
            params![name, deck.0],
        )
        .map_err(sqlite)?;
        let interval = interval_ms.map(i64::from);
        let changed = tx
            .execute(
                "UPDATE items
                 SET deck_interval_ms = ?1, deck_loop = ?2
                 WHERE id = ?3 AND kind = 'deck'",
                params![interval, i64::from(looping), item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The images of a library deck, in order, and how each meets the frame. Refused while a
    /// locked run order holds the deck.
    pub fn set_deck_slides(
        &mut self,
        deck: DeckId,
        images: &[MediaId],
        fits: &[Encaixe],
    ) -> Result<(), LibraryError> {
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        deck_name(&tx, deck)?;
        require_images(&tx, images)?;
        let locked: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM items JOIN events ON events.id = items.event_id
                 WHERE items.deck_id = ?1 AND events.locked != 0",
                [deck.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if locked != 0 {
            return Err(LibraryError::EventLocked);
        }
        tx.execute("DELETE FROM deck_slides WHERE deck_id = ?1", [deck.0])
            .map_err(sqlite)?;
        write_deck_slides(&tx, deck, images, fits)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// How images of a deck meet the frame: those at `slides`, or every one when it is `None`.
    ///
    /// A run order that is locked for the service still allows it: the picture on the output is
    /// what needs the change. An index past the last image is ignored.
    pub fn set_deck_fit(
        &mut self,
        deck: DeckId,
        slides: Option<&[usize]>,
        fit: Encaixe,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        deck_name(&tx, deck)?;
        // A deleted file leaves a gap in the stored positions, so an index is not a position.
        let positions = {
            let mut stmt = tx
                .prepare(
                    "SELECT position FROM deck_slides WHERE deck_id = ?1 ORDER BY position ASC",
                )
                .map_err(sqlite)?;
            stmt.query_map([deck.0], |row| row.get::<_, i64>(0))
                .map_err(sqlite)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sqlite)?
        };
        for (index, position) in positions.iter().enumerate() {
            if slides.is_some_and(|slides| !slides.contains(&index)) {
                continue;
            }
            tx.execute(
                "UPDATE deck_slides SET encaixe = ?1 WHERE deck_id = ?2 AND position = ?3",
                params![fit.as_str(), deck.0, position],
            )
            .map_err(sqlite)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// This item keeps the deck as it is now. The deck other run orders use goes back to
    /// what `before` holds.
    pub fn copy_deck_for_item(
        &mut self,
        item: ItemId,
        before: &DeckCapture,
    ) -> Result<DeckId, LibraryError> {
        let DeckCapture {
            name, images, fits, ..
        } = before;
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let event = item_event(&tx, item)?;
        require_unlocked(&tx, event)?;
        require_images(&tx, images)?;
        let deck = item_deck(&tx, item)?;
        let current_name = deck_name(&tx, deck)?;
        let current_images = deck_slide_ids(&tx, deck)?;
        let current_fits = deck_fits(&tx, deck)?;
        tx.execute(
            "UPDATE decks SET name = ?1 WHERE id = ?2",
            params![name, deck.0],
        )
        .map_err(sqlite)?;
        tx.execute("DELETE FROM deck_slides WHERE deck_id = ?1", [deck.0])
            .map_err(sqlite)?;
        write_deck_slides(&tx, deck, images, fits)?;
        tx.execute(
            "UPDATE items SET deck_name = ?1 WHERE deck_id = ?2",
            params![name, deck.0],
        )
        .map_err(sqlite)?;
        let copy = insert_deck(&tx, &current_name, &current_images, &current_fits)?;
        tx.execute(
            "UPDATE items SET deck_id = ?1, deck_name = ?2 WHERE id = ?3",
            params![copy.0, current_name, item.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(copy)
    }

    /// Renames a library deck. Every run-order item that points at it shows the new name.
    pub fn rename_deck(&mut self, deck: DeckId, name: &str) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE decks SET name = ?1 WHERE id = ?2",
                params![name, deck.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.execute(
            "UPDATE items SET deck_name = ?1 WHERE deck_id = ?2",
            params![name, deck.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// A new library deck with the same name and images. It is not in any run order.
    pub fn duplicate_deck(&mut self, deck: DeckId) -> Result<DeckId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let name = deck_name(&tx, deck)?;
        let images = deck_slide_ids(&tx, deck)?;
        if images.is_empty() {
            return Err(LibraryError::EmptyDeck);
        }
        let copy = insert_deck(&tx, &name, &images, &deck_fits(&tx, deck)?)?;
        tx.commit().map_err(sqlite)?;
        Ok(copy)
    }

    /// The deck as stored, with the run-order items that point at it.
    pub fn capture_deck(&self, deck: DeckId) -> Result<DeckCapture, LibraryError> {
        let name = deck_name(&self.conn, deck)?;
        let images = deck_slide_ids(&self.conn, deck)?;
        let fits = deck_fits(&self.conn, deck)?;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, event_id, position, background_media, template_id,
                        deck_interval_ms, deck_loop, fixed_id
                 FROM items WHERE deck_id = ?1 ORDER BY event_id, position, id",
            )
            .map_err(sqlite)?;
        let items = stmt
            .query_map([deck.0], |row| {
                Ok(CapturedDeckItem {
                    id: row.get(0)?,
                    event_id: row.get(1)?,
                    position: row.get(2)?,
                    background_media: row.get(3)?,
                    template_id: row.get(4)?,
                    deck_interval_ms: row.get(5)?,
                    deck_loop: row.get(6)?,
                    fixed_id: row.get(7)?,
                })
            })
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(DeckCapture {
            id: deck,
            name,
            images,
            fits,
            items,
        })
    }

    /// Puts a captured deck back: its name, its images, and any run-order items that are gone.
    pub fn restore_deck(&mut self, capture: &DeckCapture) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let exists: Option<i64> = tx
            .query_row(
                "SELECT id FROM decks WHERE id = ?1",
                [capture.id.0],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?;
        if exists.is_none() {
            tx.execute(
                "INSERT INTO decks (id, name) VALUES (?1, ?2)",
                params![capture.id.0, capture.name],
            )
            .map_err(sqlite)?;
        } else {
            tx.execute(
                "UPDATE decks SET name = ?1 WHERE id = ?2",
                params![capture.name, capture.id.0],
            )
            .map_err(sqlite)?;
        }
        tx.execute("DELETE FROM deck_slides WHERE deck_id = ?1", [capture.id.0])
            .map_err(sqlite)?;
        let mut images = Vec::new();
        let mut fits = Vec::new();
        for (index, image) in capture.images.iter().enumerate() {
            let present: Option<i64> = tx
                .query_row("SELECT id FROM media WHERE id = ?1", [image.0], |row| {
                    row.get(0)
                })
                .optional()
                .map_err(sqlite)?;
            if present.is_some() {
                images.push(*image);
                fits.push(capture.fits.get(index).copied().unwrap_or_default());
            }
        }
        write_deck_slides(&tx, capture.id, &images, &fits)?;
        tx.execute(
            "UPDATE items SET deck_name = ?1 WHERE deck_id = ?2",
            params![capture.name, capture.id.0],
        )
        .map_err(sqlite)?;
        let mut touched = Vec::new();
        for item in &capture.items {
            // Its run order, or the fixed section it is in, must still be there.
            let home_there: bool = tx
                .query_row(
                    "SELECT EXISTS (SELECT 1 FROM events WHERE id = ?1)
                         OR EXISTS (SELECT 1 FROM items WHERE id = ?2 AND kind = 'section')",
                    params![item.event_id, item.fixed_id],
                    |row| row.get(0),
                )
                .map_err(sqlite)?;
            if !home_there || images.is_empty() {
                continue;
            }
            let present: Option<i64> = tx
                .query_row("SELECT id FROM items WHERE id = ?1", [item.id], |row| {
                    row.get(0)
                })
                .optional()
                .map_err(sqlite)?;
            if present.is_some() {
                continue;
            }
            let background = kept_media_or_none(&tx, item.background_media)?;
            let template = kept_template_or_none(&tx, item.template_id)?;
            tx.execute(
                "UPDATE items SET position = position + 1
                 WHERE event_id IS ?1 AND fixed_id IS ?3 AND position >= ?2",
                params![item.event_id, item.position, item.fixed_id],
            )
            .map_err(sqlite)?;
            tx.execute(
                "INSERT INTO items (
                    id, event_id, position, kind, deck_id, deck_name, deck_interval_ms, deck_loop,
                    background_media, template_id, fixed_id
                 ) VALUES (?1, ?2, ?3, 'deck', ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    item.id,
                    item.event_id,
                    item.position,
                    capture.id.0,
                    capture.name,
                    item.deck_interval_ms,
                    item.deck_loop,
                    background,
                    template,
                    item.fixed_id
                ],
            )
            .map_err(sqlite)?;
            touched.extend(item.event_id.map(EventId));
        }
        touched.sort_by_key(|event| event.0);
        touched.dedup();
        for event in touched {
            let ids = fixed::flat_ids(&tx, event)?;
            fixed::store_flat(&tx, event, &ids)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Deletes the library deck and every run-order item that points at it.
    pub fn delete_deck(&mut self, deck: DeckId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let events = {
            let mut stmt = tx
                .prepare(
                    "SELECT DISTINCT event_id FROM items
                     WHERE deck_id = ?1 AND event_id IS NOT NULL",
                )
                .map_err(sqlite)?;
            stmt.query_map([deck.0], |row| row.get::<_, i64>(0))
                .map_err(sqlite)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sqlite)?
        };
        tx.execute("DELETE FROM items WHERE deck_id = ?1", [deck.0])
            .map_err(sqlite)?;
        let changed = tx
            .execute("DELETE FROM decks WHERE id = ?1", [deck.0])
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        for event in events {
            let ids = fixed::flat_ids(&tx, EventId(event))?;
            fixed::store_flat(&tx, EventId(event), &ids)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Appends an image to the event's run order.
    ///
    /// A video is [`LibraryError::WrongMediaKind`]. A missing event or media id is
    /// [`LibraryError::NotFound`].
    pub fn add_image_item(
        &mut self,
        event: EventId,
        media: MediaId,
    ) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_images(&tx, &[media])?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, media_id) VALUES (?1, ?2, 'image', ?3)",
            params![event.0, position, media.0],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        fixed::settle_appended(&tx, event, id.0)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Appends a library announcement (by id) to the event's run order and moves it to the top of
    /// the library (the latest used first). The id is not checked here: the item shows the
    /// announcement's current name, so a renamed announcement is renamed in every run order.
    pub fn add_announcement_item(
        &mut self,
        event: EventId,
        announcement: i64,
    ) -> Result<ItemId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, announcement_id)
             VALUES (?1, ?2, 'announcement', ?3)",
            params![event.0, position, announcement],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        fixed::settle_appended(&tx, event, id.0)?;
        announcement::touch(&tx, announcement)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Puts a library announcement into the run order's special "Anúncios" section, at the end
    /// of that section, and moves the announcement to the top of the library. The section is
    /// made at the end of the run order, named `title`, the first time (and again after
    /// it was removed). A missing announcement is [`LibraryError::NotFound`].
    pub fn add_announcement_to_run(
        &mut self,
        event: EventId,
        announcement: i64,
        title: &str,
    ) -> Result<ItemId, LibraryError> {
        let title = section_name(title)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        if !announcement::touch(&tx, announcement)? {
            return Err(LibraryError::NotFound);
        }
        let rows: Vec<(i64, String, bool)> = {
            let mut stmt = tx
                .prepare("SELECT kind, section_special FROM items WHERE id = ?1")
                .map_err(sqlite)?;
            fixed::flat_ids(&tx, event)?
                .into_iter()
                .map(|id| {
                    stmt.query_row([id], |row| {
                        Ok((id, row.get(0)?, row.get::<_, i64>(1)? != 0))
                    })
                })
                .collect::<Result<_, _>>()
                .map_err(sqlite)?
        };
        let mut ids: Vec<i64> = rows.iter().map(|row| row.0).collect();
        let head = rows
            .iter()
            .position(|(_, kind, special)| kind == "section" && *special);
        let head = match head {
            Some(head) => head,
            None => {
                tx.execute(
                    "INSERT INTO items (event_id, position, kind, section_name, section_special)
                     VALUES (?1, ?2, 'section', ?3, 1)",
                    params![event.0, next_position(&tx, event)?, title],
                )
                .map_err(sqlite)?;
                ids.push(tx.last_insert_rowid());
                ids.len() - 1
            }
        };
        let end = rows
            .iter()
            .enumerate()
            .skip(head + 1)
            .find(|(_, (_, kind, _))| kind == "section")
            .map_or(ids.len(), |(index, _)| index);
        tx.execute(
            "INSERT INTO items (event_id, position, kind, announcement_id)
             VALUES (?1, ?2, 'announcement', ?3)",
            params![event.0, next_position(&tx, event)?, announcement],
        )
        .map_err(sqlite)?;
        let id = tx.last_insert_rowid();
        ids.insert(end, id);
        fixed::store_flat(&tx, event, &ids)?;
        tx.commit().map_err(sqlite)?;
        Ok(ItemId(id))
    }

    /// Adds a section header. `at` is its index in the run order (clamped to the end); `None`
    /// appends. The name is trimmed and must not be empty ([`LibraryError::EmptyName`]).
    pub fn add_section(
        &mut self,
        event: EventId,
        name: &str,
        at: Option<usize>,
    ) -> Result<ItemId, LibraryError> {
        let name = section_name(name)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "INSERT INTO items (event_id, position, kind, section_name)
             VALUES (?1, ?2, 'section', ?3)",
            params![event.0, position, name],
        )
        .map_err(sqlite)?;
        let id = ItemId(tx.last_insert_rowid());
        if let Some(at) = at {
            let mut ids = fixed::flat_ids(&tx, event)?;
            ids.retain(|candidate| *candidate != id.0);
            let before = fixed::owners(&tx, &ids)?;
            ids.insert(at.min(ids.len()), id.0);
            let ids = fixed::keep_fixed(&tx, &before, ids)?;
            fixed::store_flat(&tx, event, &ids)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Renames a section. A missing id, or an item that is not a section, is
    /// [`LibraryError::NotFound`]. An empty name is [`LibraryError::EmptyName`].
    pub fn rename_section(&mut self, item: ItemId, name: &str) -> Result<(), LibraryError> {
        let name = section_name(name)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let event = item_event(&tx, item)?;
        require_unlocked(&tx, event)?;
        let changed = tx
            .execute(
                "UPDATE items SET section_name = ?1 WHERE id = ?2 AND kind = 'section'",
                params![name, item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Stores a section's autoplay settings (JSON written by the app), or clears them with
    /// `None`. Allowed while the run order is locked: it is not a row edit. A missing id, or
    /// an item that is not a section, is [`LibraryError::NotFound`].
    pub fn set_section_auto(
        &mut self,
        item: ItemId,
        auto: Option<&str>,
    ) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute(
                "UPDATE items SET section_auto = ?1 WHERE id = ?2 AND kind = 'section'",
                params![auto, item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// The nearest section above the item, or `None` when the item is loose (or is a section
    /// itself with none above). A missing item is [`LibraryError::NotFound`].
    pub fn section_of(&self, item: ItemId) -> Result<Option<ItemId>, LibraryError> {
        let event = item_event(&self.conn, item)?;
        let mut current = None;
        for id in fixed::flat_ids(&self.conn, event)? {
            if id == item.0 {
                return Ok(current.map(ItemId));
            }
            let section: bool = self
                .conn
                .query_row(
                    "SELECT kind = 'section' FROM items WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .map_err(sqlite)?;
            if section {
                current = Some(id);
            }
        }
        Err(LibraryError::NotFound)
    }

    /// Moves the item to `to_index` within its event, clamping to the ends, and rewrites that
    /// event's positions as `0..n`.
    pub fn move_item(&mut self, item: ItemId, to_index: usize) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let event = item_event(&tx, item)?;
        require_unlocked(&tx, event)?;
        let ids = fixed::flat_ids(&tx, event)?;
        let Some(from) = ids.iter().position(|id| *id == item.0) else {
            return Err(LibraryError::NotFound);
        };
        let ids = fixed::moved(&tx, &ids, from, to_index)?;
        fixed::store_flat(&tx, event, &ids)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Writes the run order in this order. `ids` names every row of `event` once; anything else
    /// (a row added or removed meanwhile) is [`LibraryError::NotFound`] and changes nothing.
    pub fn reorder_items(&mut self, event: EventId, ids: &[ItemId]) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_unlocked(&tx, event)?;
        let mut ids: Vec<i64> = ids.iter().map(|id| id.0).collect();
        let now = fixed::flat_ids(&tx, event)?;
        let (mut given, mut stored) = (ids.clone(), now.clone());
        given.sort_unstable();
        stored.sort_unstable();
        if given != stored {
            return Err(LibraryError::NotFound);
        }
        // Headers that changed places take no row in or out of a fixed section.
        let before = fixed::owners(&tx, &now)?;
        let headers = |order: &[i64]| -> Result<Vec<i64>, LibraryError> {
            let mut found = Vec::new();
            for &id in order {
                let header: bool = tx
                    .query_row(
                        "SELECT kind = 'section' FROM items WHERE id = ?1",
                        [id],
                        |row| row.get(0),
                    )
                    .map_err(sqlite)?;
                if header {
                    found.push(id);
                }
            }
            Ok(found)
        };
        if headers(&now)? != headers(&ids)? {
            ids = fixed::keep_fixed(&tx, &before, ids)?;
        }
        fixed::store_flat(&tx, event, &ids)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Removes the item and rewrites its event's positions as `0..n`.
    ///
    /// A timing stored for this item is deleted with it. The song's own timing stays.
    pub fn remove_item(&mut self, item: ItemId) -> Result<(), LibraryError> {
        self.remove_items(&[item])
    }

    /// Removes every one of `items`, rows of one run order, or none of them.
    ///
    /// A fixed section's header leaves this run order only, whole. One of its items leaves
    /// every run order, since the section is one and the same.
    pub fn remove_items(&mut self, items: &[ItemId]) -> Result<(), LibraryError> {
        let Some(first) = items.first() else {
            return Ok(());
        };
        let tx = self.conn.transaction().map_err(sqlite)?;
        let event = item_event(&tx, *first)?;
        require_unlocked(&tx, event)?;
        fixed::remove(&tx, event, items)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// `None` stores `NULL` (the song's own arrangement). `Some` stores labels and `_`, and an
    /// empty slice stores `""`. A section index the song does not have is [`LibraryError::Invalid`].
    pub fn set_item_arrangement(
        &mut self,
        item: ItemId,
        arrangement: Option<&[Step]>,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let song_id = item_song(&tx, item)?;
        let version = item_version(&tx, item)?;
        let song = load_song_at(&tx, song_id, version)?;
        let stored = match arrangement {
            None => None,
            Some(steps) => Some(encode_arrangement(&song, steps)?),
        };
        let changed = tx
            .execute(
                "UPDATE items SET arrangement = ?1 WHERE id = ?2",
                params![stored, item.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// One statement. A stale event or item id is kept; startup decides what to do with it.
    pub fn save_state(&mut self, state: &SessionState) -> Result<(), LibraryError> {
        let (kind, row, section, slide) = encode_position(state.position);
        self.conn
            .execute(
                "INSERT INTO state (
                    id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                    black, clear_text, clear_background, preview_mode, background_override
                 ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(id) DO UPDATE SET
                    event_id = excluded.event_id,
                    live_item = excluded.live_item,
                    pos_kind = excluded.pos_kind,
                    pos_row = excluded.pos_row,
                    pos_section = excluded.pos_section,
                    pos_slide = excluded.pos_slide,
                    black = excluded.black,
                    clear_text = excluded.clear_text,
                    clear_background = excluded.clear_background,
                    preview_mode = excluded.preview_mode,
                    background_override = excluded.background_override",
                params![
                    state.event.0,
                    state.live_item.map(|id| id.0),
                    kind,
                    row,
                    section,
                    slide,
                    i64::from(state.clear.black),
                    i64::from(state.clear.text),
                    i64::from(state.clear.background),
                    i64::from(state.preview_mode),
                    state.background_override.map(|id| id.0),
                ],
            )
            .map_err(sqlite)?;
        Ok(())
    }

    /// `None` when nothing has been saved yet.
    pub fn load_state(&self) -> Result<Option<SessionState>, LibraryError> {
        let row = self
            .conn
            .query_row(
                "SELECT event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                        black, clear_text, clear_background, preview_mode, background_override
                 FROM state WHERE id = 1",
                [],
                |row| {
                    Ok(StateRow {
                        event_id: row.get(0)?,
                        live_item: row.get(1)?,
                        kind: row.get(2)?,
                        pos_row: row.get(3)?,
                        pos_section: row.get(4)?,
                        pos_slide: row.get(5)?,
                        black: row.get(6)?,
                        clear_text: row.get(7)?,
                        clear_background: row.get(8)?,
                        preview_mode: row.get(9)?,
                        background_override: row.get(10)?,
                    })
                },
            )
            .optional()
            .map_err(sqlite)?;
        row.map(decode_state).transpose()
    }

    /// The value stored for `key`, or `None` when that key has no row.
    pub fn setting(&self, key: &str) -> Result<Option<String>, LibraryError> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(sqlite)
    }

    /// Inserts `value` for `key`, replacing a value already stored for that key.
    pub fn set_setting(&mut self, key: &str, value: &str) -> Result<(), LibraryError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                params![key, value],
            )
            .map_err(sqlite)?;
        Ok(())
    }

    /// Stores a paired phone. The scope is [`RemoteScope::Control`].
    ///
    /// `token_hash` is stored as given; the caller hashes. A hash already stored is a SQLite
    /// unique-constraint error. The first row stays.
    pub fn add_remote(&mut self, name: &str, token_hash: &str) -> Result<RemoteId, LibraryError> {
        self.insert_remote(name, token_hash, RemoteScope::Control)
    }

    /// Replaces the OBS link. The previous read-only row named [`OBS_LINK_NAME`] is deleted in
    /// the same transaction, so its token stops authenticating the way a revoke does.
    ///
    /// A phone that happens to be named the same is left in place: only a `read` row is removed.
    pub fn replace_obs_link(&mut self, token_hash: &str) -> Result<RemoteId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        tx.execute(
            "DELETE FROM remotes WHERE name = ?1 AND scope = 'read'",
            [OBS_LINK_NAME],
        )
        .map_err(sqlite)?;
        let id = insert_remote_tx(&tx, OBS_LINK_NAME, token_hash, RemoteScope::Read)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// The OBS link, when one is stored.
    pub fn obs_link(&self) -> Result<Option<Remote>, LibraryError> {
        self.conn
            .query_row(
                "SELECT id, name, created_at, last_seen, scope FROM remotes
                 WHERE name = ?1 AND scope = 'read'
                 ORDER BY id DESC LIMIT 1",
                [OBS_LINK_NAME],
                remote_from_row,
            )
            .optional()
            .map_err(sqlite)
    }

    fn insert_remote(
        &mut self,
        name: &str,
        token_hash: &str,
        scope: RemoteScope,
    ) -> Result<RemoteId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let id = insert_remote_tx(&tx, name, token_hash, scope)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Paired remotes in id order, without token hashes.
    pub fn remotes(&self) -> Result<Vec<Remote>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, created_at, last_seen, scope FROM remotes ORDER BY id")
            .map_err(sqlite)?;
        let rows = stmt.query_map([], remote_from_row).map_err(sqlite)?;
        collect_rows(rows)
    }

    /// The remote that stores `hash`, with its scope, or `None` when no row has it.
    pub fn remote_auth(&self, hash: &str) -> Result<Option<(RemoteId, RemoteScope)>, LibraryError> {
        self.conn
            .query_row(
                "SELECT id, scope FROM remotes WHERE token_hash = ?1",
                [hash],
                |row| Ok((RemoteId(row.get(0)?), row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(sqlite)?
            .map(|(id, scope)| parse_scope(&scope).map(|scope| (id, scope)))
            .transpose()
    }

    /// The remote that stores `hash`, or `None` when no row has it.
    pub fn remote_by_token_hash(&self, hash: &str) -> Result<Option<RemoteId>, LibraryError> {
        self.conn
            .query_row(
                "SELECT id FROM remotes WHERE token_hash = ?1",
                [hash],
                |row| row.get(0),
            )
            .optional()
            .map(|id| id.map(RemoteId))
            .map_err(sqlite)
    }

    /// Sets this remote's `last_seen` to `now` (unix seconds).
    ///
    /// A missing id is [`LibraryError::NotFound`].
    pub fn touch_remote(&mut self, id: RemoteId, now: i64) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute(
                "UPDATE remotes SET last_seen = ?1 WHERE id = ?2",
                params![now, id.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// Deletes the remote.
    ///
    /// A missing id is [`LibraryError::NotFound`].
    pub fn revoke_remote(&mut self, id: RemoteId) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute("DELETE FROM remotes WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        ensure_changed(changed)
    }
}

struct StateRow {
    event_id: i64,
    live_item: Option<i64>,
    kind: String,
    pos_row: i64,
    pos_section: i64,
    pos_slide: i64,
    black: i64,
    clear_text: i64,
    clear_background: i64,
    preview_mode: i64,
    background_override: Option<i64>,
}

enum OneFile {
    Added,
    Replaced,
    Skipped,
}

struct StoredSong {
    title: String,
    artist: String,
    match_key: String,
    has_lyrics: i64,
    unsynced: i64,
    updated_at: i64,
}

fn insert_remote_tx(
    tx: &Connection,
    name: &str,
    token_hash: &str,
    scope: RemoteScope,
) -> Result<RemoteId, LibraryError> {
    tx.execute(
        "INSERT INTO remotes (name, token_hash, created_at, last_seen, scope)
         VALUES (?1, ?2, ?3, NULL, ?4)",
        params![name, token_hash, unix_secs(), scope_label(scope)],
    )
    .map_err(sqlite)?;
    Ok(RemoteId(tx.last_insert_rowid()))
}

fn remote_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Remote> {
    let scope: String = row.get(4)?;
    Ok(Remote {
        id: RemoteId(row.get(0)?),
        name: row.get(1)?,
        created_at: row.get(2)?,
        last_seen: row.get(3)?,
        scope: match scope.as_str() {
            "control" => RemoteScope::Control,
            "read" => RemoteScope::Read,
            _ => {
                return Err(rusqlite::Error::InvalidColumnType(
                    4,
                    "scope".to_owned(),
                    rusqlite::types::Type::Text,
                ));
            }
        },
    })
}

fn parse_scope(text: &str) -> Result<RemoteScope, LibraryError> {
    match text {
        "control" => Ok(RemoteScope::Control),
        "read" => Ok(RemoteScope::Read),
        other => Err(LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad remote scope {other}"),
        ))),
    }
}

fn scope_label(scope: RemoteScope) -> &'static str {
    match scope {
        RemoteScope::Control => "control",
        RemoteScope::Read => "read",
    }
}

/// The `user_version` this build writes.
fn schema_version() -> i64 {
    MIGRATIONS.len() as i64
}

fn finish_open(
    mut conn: Connection,
    dir: PathBuf,
    scratch: Option<tempfile::TempDir>,
    path: Option<&Path>,
) -> Result<Library, LibraryError> {
    configure(&conn)?;
    let stored: i64 = conn
        .pragma_query_one(None, "user_version")
        .map_err(sqlite)?;
    if stored > schema_version() {
        return Err(LibraryError::Newer);
    }
    if let Some(path) = path {
        copy_before_migration(&conn, path);
    }
    migrate(&mut conn)?;
    // A database that is already at this version does not write during migrate, so the exclusive
    // locking mode would only be holding a shared lock. This write upgrades it, and the mode keeps
    // the exclusive lock until the connection closes.
    conn.execute_batch("BEGIN EXCLUSIVE; COMMIT;")
        .map_err(sqlite)?;
    run_manage::purge_deleted(&conn)?;
    conn.execute_batch("CREATE TEMP TABLE open_run (event_id INTEGER NOT NULL)")
        .map_err(sqlite)?;
    let songs_revision = Arc::new(AtomicU64::new(0));
    let revision = Arc::clone(&songs_revision);
    conn.update_hook(Some(move |_, _: &str, table: &str, _| {
        if matches!(table, "songs" | "song_versions") {
            revision.fetch_add(1, Ordering::Relaxed);
        }
    }))
    .map_err(sqlite)?;
    Ok(Library {
        conn,
        songs_revision,
        dir,
        _scratch: scratch,
    })
}

/// Directory containing the database file. A bare file name uses the current directory.
fn database_dir(path: &Path) -> PathBuf {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

fn configure(conn: &Connection) -> Result<(), LibraryError> {
    // journal_mode before locking_mode: SQLite will not enter WAL while the lock is exclusive.
    // These pragmas return rows, so `execute` fails and `pragma_update` is the call that works.
    for (name, value) in [
        ("busy_timeout", "0"),
        ("foreign_keys", "ON"),
        ("journal_mode", "WAL"),
        ("synchronous", "NORMAL"),
        ("locking_mode", "EXCLUSIVE"),
    ] {
        conn.pragma_update(None, name, value).map_err(sqlite)?;
    }
    Ok(())
}

/// Before the first migration of an existing file, keep one consistent copy beside it.
/// A new file, an in-memory library, and a library already at this version are left alone.
/// A copy that cannot be written is logged and the migration still runs.
fn copy_before_migration(conn: &Connection, path: &Path) {
    let current: i64 = match conn.pragma_query_one(None, "user_version") {
        Ok(version) => version,
        Err(err) => {
            eprintln!("library copy before migration: {err}");
            return;
        }
    };
    let target = MIGRATIONS.len() as i64;
    if current <= 0 || current >= target {
        return;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return;
    };
    let dest = path.with_file_name(format!("{name}.before-{target}"));
    if dest.exists()
        && let Err(err) = std::fs::remove_file(&dest)
    {
        eprintln!("library copy before migration: {err}");
        return;
    }
    let escaped = dest.to_string_lossy().replace('\'', "''");
    if let Err(err) = conn.execute_batch(&format!("VACUUM INTO '{escaped}'")) {
        eprintln!("library copy before migration: {err}");
        let _ = std::fs::remove_file(&dest);
        return;
    }
    let prefix = format!("{name}.before-");
    let dir = database_dir(path);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let file = entry.file_name();
        let Some(file) = file.to_str() else {
            continue;
        };
        if file.starts_with(&prefix) && entry.path() != dest {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn kept_media_or_none(
    tx: &rusqlite::Transaction<'_>,
    id: Option<i64>,
) -> Result<Option<i64>, LibraryError> {
    kept_row(tx, "media", id)
}

fn kept_template_or_none(
    tx: &rusqlite::Transaction<'_>,
    id: Option<i64>,
) -> Result<Option<i64>, LibraryError> {
    kept_row(tx, "templates", id)
}

fn kept_row(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    id: Option<i64>,
) -> Result<Option<i64>, LibraryError> {
    let Some(id) = id else {
        return Ok(None);
    };
    tx.query_row(
        &format!("SELECT id FROM {table} WHERE id = ?1"),
        [id],
        |row| row.get(0),
    )
    .optional()
    .map_err(sqlite)
}

fn migrate(conn: &mut Connection) -> Result<(), LibraryError> {
    let current: i64 = conn
        .pragma_query_one(None, "user_version")
        .map_err(sqlite)?;
    for (offset, migration) in MIGRATIONS.iter().enumerate() {
        let version = (offset + 1) as i64;
        if current >= version {
            continue;
        }
        apply_migration(conn, migration, version)?;
    }
    Ok(())
}

/// Runs one migration. When `foreign_keys_off` is set, foreign keys are turned off before the
/// transaction and back on afterwards, including when the step returns an error. A failing
/// `foreign_key_check` rolls the transaction back, so `user_version` stays where it was.
fn apply_migration(
    conn: &mut Connection,
    migration: &Migration,
    version: i64,
) -> Result<(), LibraryError> {
    if migration.foreign_keys_off {
        conn.pragma_update(None, "foreign_keys", "OFF")
            .map_err(sqlite)?;
    }
    let applied = apply_migration_tx(conn, migration, version);
    if !migration.foreign_keys_off {
        return applied;
    }
    let restored = conn
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(sqlite);
    match (applied, restored) {
        (Err(err), _) => Err(err),
        (Ok(()), Err(err)) => Err(err),
        (Ok(()), Ok(())) => Ok(()),
    }
}

fn apply_migration_tx(
    conn: &mut Connection,
    migration: &Migration,
    version: i64,
) -> Result<(), LibraryError> {
    let tx = conn.transaction().map_err(sqlite)?;
    if migration.foreign_keys_off {
        // Snapshot before the rebuild drops `items` and the indexes that belong to it.
        let indexes = items_index_sql(&tx)?;
        tx.execute_batch(migration.sql).map_err(sqlite)?;
        for sql in &indexes {
            tx.execute_batch(sql).map_err(sqlite)?;
        }
        // Only these tables. An unrelated dangling reference must not block startup.
        check_foreign_keys(&tx, "items")?;
        check_foreign_keys(&tx, "timings")?;
        if version < DECKS_VERSION {
            check_foreign_keys(&tx, "deck_images")?;
        }
    } else {
        tx.execute_batch(migration.sql).map_err(sqlite)?;
    }
    if version == TEMPLATES_VERSION {
        template::insert_standard(&tx)?;
    }
    if version == DECKS_VERSION {
        fill_library_decks(&tx)?;
    }
    tx.pragma_update(None, "user_version", version)
        .map_err(sqlite)?;
    tx.commit().map_err(sqlite)?;
    Ok(())
}

/// One library deck per distinct Slides entry (name and image list). Every deck item points at
/// its deck. Run-order names, images, interval and loop stay as they were.
fn fill_library_decks(tx: &rusqlite::Transaction<'_>) -> Result<(), LibraryError> {
    let items = {
        let mut stmt = tx
            .prepare(
                "SELECT id, COALESCE(deck_name, '') FROM items WHERE kind = 'deck'
                 ORDER BY id ASC",
            )
            .map_err(sqlite)?;
        stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(sqlite)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite)?
    };
    let mut images_of = tx
        .prepare("SELECT media_id FROM deck_images WHERE item_id = ?1 ORDER BY position")
        .map_err(sqlite)?;
    let mut made: Vec<(String, Vec<i64>, i64)> = Vec::new();
    for (item, name) in items {
        let images = images_of
            .query_map([item], |row| row.get::<_, i64>(0))
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        let deck = if let Some((_, _, id)) = made
            .iter()
            .find(|(known, slides, _)| *known == name && *slides == images)
        {
            *id
        } else {
            tx.execute("INSERT INTO decks (name) VALUES (?1)", params![name])
                .map_err(sqlite)?;
            let id = tx.last_insert_rowid();
            for (position, media) in images.iter().enumerate() {
                tx.execute(
                    "INSERT INTO deck_slides (deck_id, position, media_id) VALUES (?1, ?2, ?3)",
                    params![id, position as i64, media],
                )
                .map_err(sqlite)?;
            }
            made.push((name, images, id));
            id
        };
        tx.execute(
            "UPDATE items SET deck_id = ?1 WHERE id = ?2",
            params![deck, item],
        )
        .map_err(sqlite)?;
    }
    drop(images_of);
    tx.execute_batch("DROP TABLE deck_images").map_err(sqlite)?;
    Ok(())
}

/// `CREATE INDEX` statements for `items`. Automatic primary-key indexes have no SQL.
fn items_index_sql(conn: &Connection) -> Result<Vec<String>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT sql FROM sqlite_master
             WHERE type = 'index' AND tbl_name = 'items' AND sql IS NOT NULL",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(sqlite)?;
    let mut sql = Vec::new();
    for row in rows {
        sql.push(row.map_err(sqlite)?);
    }
    Ok(sql)
}

/// `PRAGMA foreign_key_check` for one table. A row rolls the migration back.
fn check_foreign_keys(conn: &Connection, table: &str) -> Result<(), LibraryError> {
    let sql = match table {
        "items" => "PRAGMA foreign_key_check(items)",
        "timings" => "PRAGMA foreign_key_check(timings)",
        "deck_images" => "PRAGMA foreign_key_check(deck_images)",
        _ => {
            return Err(LibraryError::Migration(format!(
                "foreign key check is not limited to {table}"
            )));
        }
    };
    let mut stmt = conn.prepare(sql).map_err(sqlite)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(format!(
                "{table} row {} references {}",
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?
            ))
        })
        .map_err(sqlite)?;
    let mut problems = Vec::new();
    for row in rows {
        problems.push(row.map_err(sqlite)?);
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(LibraryError::Migration(format!(
            "foreign key check failed for {table}: {}",
            problems.join("; ")
        )))
    }
}

fn insert_song(conn: &Connection, song: &Song) -> Result<SongId, LibraryError> {
    let stored = stored_song(song, false);
    conn.execute(
        "INSERT INTO songs (title, artist, match_key, has_lyrics, unsynced, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            stored.title,
            stored.artist,
            stored.match_key,
            stored.has_lyrics,
            stored.unsynced,
            stored.updated_at,
        ],
    )
    .map_err(sqlite)?;
    let id = SongId(conn.last_insert_rowid());
    insert_version(conn, id, ORIGINAL_VERSION, song)?;
    Ok(id)
}

/// Replaces the song's row and the text of its first version. Arrangements are not rewritten.
fn update_song_columns(
    conn: &Connection,
    id: SongId,
    song: &Song,
    unsynced: bool,
) -> Result<(), LibraryError> {
    update_song_row(conn, id, song, unsynced)?;
    let first = resolve_version(conn, id, None)?;
    set_version_text(conn, first, song)
}

fn update_song_row(
    conn: &Connection,
    id: SongId,
    song: &Song,
    unsynced: bool,
) -> Result<(), LibraryError> {
    let stored = stored_song(song, unsynced);
    let changed = conn
        .execute(
            "UPDATE songs
             SET title = ?1, artist = ?2, match_key = ?3, has_lyrics = ?4,
                 unsynced = ?5, updated_at = ?6
             WHERE id = ?7",
            params![
                stored.title,
                stored.artist,
                stored.match_key,
                stored.has_lyrics,
                stored.unsynced,
                stored.updated_at,
                id.0,
            ],
        )
        .map_err(sqlite)?;
    ensure_changed(changed)
}

fn stored_song(song: &Song, unsynced: bool) -> StoredSong {
    StoredSong {
        title: song.title.clone(),
        artist: song.artist.clone(),
        match_key: match_key(song),
        has_lyrics: i64::from(song.has_lyrics()),
        unsynced: i64::from(unsynced),
        updated_at: unix_secs(),
    }
}

/// `split` and `max_lines` columns for a rule. `Paragraph` keeps the default line count.
fn rule_columns(rule: SlideRule) -> (&'static str, i64) {
    match rule {
        SlideRule::Paragraph => ("paragraph", 2),
        SlideRule::Lines(lines) => ("lines", to_i64(lines.max(1))),
    }
}

fn rule_from_columns(split: &str, max_lines: i64) -> SlideRule {
    if split == "paragraph" {
        SlideRule::Paragraph
    } else {
        SlideRule::Lines(to_usize(max_lines).max(1))
    }
}

fn insert_version(
    conn: &Connection,
    song: SongId,
    name: &str,
    text: &Song,
) -> Result<VersionId, LibraryError> {
    let (split, max_lines) = rule_columns(text.slide_rule);
    let position: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM song_versions WHERE song_id = ?1",
            [song.0],
            |row| row.get(0),
        )
        .map_err(sqlite)?;
    conn.execute(
        "INSERT INTO song_versions (song_id, name, file, split, max_lines, position, own_rule)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            song.0,
            name,
            patmos_core::write(text),
            split,
            max_lines,
            position,
            i64::from(text.slide_rule != SlideRule::default())
        ],
    )
    .map_err(sqlite)?;
    Ok(VersionId(conn.last_insert_rowid()))
}

fn set_version_text(conn: &Connection, version: i64, text: &Song) -> Result<(), LibraryError> {
    let (split, max_lines) = rule_columns(text.slide_rule);
    let changed = conn
        .execute(
            "UPDATE song_versions SET file = ?1, split = ?2, max_lines = ?3,
                 own_rule = CASE WHEN ?5 THEN 1 ELSE own_rule END
             WHERE id = ?4",
            params![
                patmos_core::write(text),
                split,
                max_lines,
                version,
                text.slide_rule != SlideRule::default()
            ],
        )
        .map_err(sqlite)?;
    ensure_changed(changed)
}

/// Song id that owns `version`.
fn version_song_id(conn: &Connection, version: VersionId) -> Result<SongId, LibraryError> {
    conn.query_row(
        "SELECT song_id FROM song_versions WHERE id = ?1",
        [version.0],
        |row| row.get(0),
    )
    .map(SongId)
    .map_err(row_err)
}

/// The version id to read or write: the first one for `None`, else `version` checked to belong
/// to `song`.
fn resolve_version(
    conn: &Connection,
    song: SongId,
    version: Option<VersionId>,
) -> Result<i64, LibraryError> {
    let found: Option<i64> = match version {
        None => conn.query_row(
            "SELECT id FROM song_versions WHERE song_id = ?1
             ORDER BY position ASC, id ASC LIMIT 1",
            [song.0],
            |row| row.get(0),
        ),
        Some(version) => conn.query_row(
            "SELECT id FROM song_versions WHERE id = ?1 AND song_id = ?2",
            params![version.0, song.0],
            |row| row.get(0),
        ),
    }
    .optional()
    .map_err(sqlite)?;
    found.ok_or(LibraryError::NotFound)
}

fn list_versions(conn: &Connection, song: SongId) -> Result<Vec<SongVersion>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, split, max_lines, position, own_rule FROM song_versions
             WHERE song_id = ?1 ORDER BY position ASC, id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([song.0], |row| {
            let split: String = row.get(2)?;
            Ok(SongVersion {
                id: VersionId(row.get(0)?),
                song,
                name: row.get(1)?,
                rule: rule_from_columns(&split, row.get(3)?),
                own_rule: row.get::<_, i64>(5)? != 0,
                position: to_usize(row.get(4)?),
            })
        })
        .map_err(sqlite)?;
    collect_rows(rows)
}

/// Trims `name` and rejects an empty one or one another version of the song already has.
/// `own` is the version being renamed, which may keep its name.
fn checked_version_name(
    conn: &Connection,
    song: SongId,
    own: Option<VersionId>,
    name: &str,
) -> Result<String, LibraryError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(LibraryError::EmptyName);
    }
    let taken: Option<i64> = conn
        .query_row(
            "SELECT id FROM song_versions WHERE song_id = ?1 AND name = ?2 AND id IS NOT ?3",
            params![song.0, name, own.map(|v| v.0)],
            |row| row.get(0),
        )
        .optional()
        .map_err(sqlite)?;
    if taken.is_some() {
        return Err(LibraryError::Duplicate(name.to_owned()));
    }
    Ok(name.to_owned())
}

/// `text` with the song's own title and artist.
fn with_song_header(conn: &Connection, song: SongId, text: &Song) -> Result<Song, LibraryError> {
    let (title, artist): (String, String) = conn
        .query_row(
            "SELECT title, artist FROM songs WHERE id = ?1",
            [song.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(row_err)?;
    let mut text = text.clone();
    text.title = title;
    text.artist = artist;
    Ok(text)
}

/// Writes `song` as the text of `version` (already resolved). The first version also writes the
/// song's row; its arrangements are rewritten when the section labels change.
fn write_version(
    conn: &Connection,
    id: SongId,
    version: i64,
    song: &Song,
    unsynced: bool,
) -> Result<(), LibraryError> {
    let first = resolve_version(conn, id, None)?;
    let old = load_song_at(conn, id, Some(VersionId(version)))?;
    let song = if version == first {
        song.clone()
    } else {
        with_song_header(conn, id, song)?
    };
    if labels_of(&old) != labels_of(&song) {
        rewrite_item_arrangements(conn, id, version, version == first, &old, &song)?;
    }
    if version == first {
        update_song_row(conn, id, &song, unsynced)?;
    } else {
        conn.execute(
            "UPDATE songs SET unsynced = ?1, updated_at = ?2 WHERE id = ?3",
            params![i64::from(unsynced), unix_secs(), id.0],
        )
        .map_err(sqlite)?;
    }
    set_version_text(conn, version, &song)
}

/// `has_lyrics` of the song's row follows its first version.
fn refresh_has_lyrics(conn: &Connection, id: SongId) -> Result<(), LibraryError> {
    let first = load_song_at(conn, id, None)?;
    conn.execute(
        "UPDATE songs SET has_lyrics = ?1 WHERE id = ?2",
        params![i64::from(first.has_lyrics()), id.0],
    )
    .map_err(sqlite)?;
    Ok(())
}

/// Ids of the song's items that read `version`. Items with no version read the first one.
fn items_on_version(
    conn: &Connection,
    song: SongId,
    version: i64,
    is_first: bool,
) -> Result<Vec<i64>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id FROM items
             WHERE song_id = ?1 AND (version_id = ?2 OR (?3 AND version_id IS NULL))",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map(params![song.0, version, is_first], |row| row.get(0))
        .map_err(sqlite)?;
    collect_rows(rows)
}

/// Stored version of a song item, `None` for the first.
fn item_version(conn: &Connection, item: ItemId) -> Result<Option<VersionId>, LibraryError> {
    conn.query_row(
        "SELECT version_id FROM items WHERE id = ?1",
        [item.0],
        |row| row.get::<_, Option<i64>>(0),
    )
    .map(|id| id.map(VersionId))
    .map_err(row_err)
}

fn match_key(song: &Song) -> String {
    format!(
        "{}\u{1F}{}",
        normalise(&song.title),
        normalise(&song.artist)
    )
}

/// The text of one version with the song's title and artist. `None` is the first version.
fn load_song_at(
    conn: &Connection,
    id: SongId,
    version: Option<VersionId>,
) -> Result<Song, LibraryError> {
    let version = resolve_version(conn, id, version)?;
    let file: String = conn
        .query_row(
            "SELECT file FROM song_versions WHERE id = ?1",
            [version],
            |row| row.get(0),
        )
        .map_err(row_err)?;
    let mut song = patmos_core::parse(&file).map_err(LibraryError::SongFile)?;
    let (title, artist): (String, String) = conn
        .query_row(
            "SELECT title, artist FROM songs WHERE id = ?1",
            [id.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(row_err)?;
    song.title = title;
    song.artist = artist;
    Ok(song)
}

fn labels_of(song: &Song) -> Vec<&str> {
    song.sections
        .iter()
        .map(|section| section.label.as_str())
        .collect()
}

fn rewrite_item_arrangements(
    conn: &Connection,
    id: SongId,
    version: i64,
    is_first: bool,
    old: &Song,
    new: &Song,
) -> Result<(), LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, arrangement FROM items
             WHERE song_id = ?1 AND arrangement IS NOT NULL
               AND (version_id = ?2 OR (?3 AND version_id IS NULL))",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map(params![id.0, version, is_first], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(sqlite)?;
    let mut updates = Vec::new();
    for row in rows {
        updates.push(row.map_err(sqlite)?);
    }
    drop(stmt);
    for (item_id, arrangement) in updates {
        let rewritten = rewrite_arrangement(old, new, &arrangement);
        conn.execute(
            "UPDATE items SET arrangement = ?1 WHERE id = ?2",
            params![rewritten, item_id],
        )
        .map_err(sqlite)?;
    }
    Ok(())
}

/// Resolve each stored label in `old`, then write `new`'s label at that index. `_` stays.
/// A label `old` does not have, or an index `new` does not have, is dropped.
fn rewrite_arrangement(old: &Song, new: &Song, stored: &str) -> String {
    let mut parts = Vec::new();
    for token in stored.split_whitespace() {
        if token == "_" {
            parts.push("_".to_owned());
            continue;
        }
        let Some(index) = old
            .sections
            .iter()
            .position(|section| section.label == token)
        else {
            continue;
        };
        let Some(section) = new.sections.get(index) else {
            continue;
        };
        parts.push(section.label.clone());
    }
    parts.join(" ")
}

fn encode_arrangement(song: &Song, arrangement: &[Step]) -> Result<String, LibraryError> {
    let mut parts = Vec::with_capacity(arrangement.len());
    for step in arrangement {
        match *step {
            Step::Instrumental => parts.push("_".to_owned()),
            Step::Section(index) => {
                let label = song
                    .sections
                    .get(index)
                    .map(|section| section.label.clone())
                    .ok_or(LibraryError::Invalid(SongError::MissingSection(index)))?;
                parts.push(label);
            }
        }
    }
    Ok(parts.join(" "))
}

fn decode_arrangement(song: &Song, stored: &str) -> Result<Vec<Step>, LibraryError> {
    let mut steps = Vec::new();
    for token in stored.split_whitespace() {
        if token == "_" {
            steps.push(Step::Instrumental);
            continue;
        }
        let Some(index) = song
            .sections
            .iter()
            .position(|section| section.label == token)
        else {
            return Err(LibraryError::Invalid(SongError::BadLabel(token.to_owned())));
        };
        steps.push(Step::Section(index));
    }
    Ok(steps)
}

fn list_song_files(dir: &Path) -> Result<Vec<PathBuf>, LibraryError> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(LibraryError::Io)? {
        let entry = entry.map_err(LibraryError::Io)?;
        if !entry.file_type().map_err(LibraryError::Io)?.is_file() {
            continue;
        }
        let path = entry.path();
        if is_txt(&path) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn is_txt(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
}

/// The song in a file, or why there is none.
fn read_song_file(path: &Path, verse: &str) -> Result<Song, ImportProblem> {
    let unreadable = |err: std::io::Error| ImportProblem::Unreadable(err.to_string());
    if std::fs::metadata(path).map_err(unreadable)?.len() > MAX_SONG_FILE {
        return Err(ImportProblem::TooLarge);
    }
    let text = patmos_core::decode(&std::fs::read(path).map_err(unreadable)?);
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    patmos_core::read_song(name.trim(), &text, verse)
        .map_err(|error| ImportProblem::NotASong { text, error })
}

fn import_songs(
    paths: &[PathBuf],
    mode: ImportMode,
    verse: &str,
    mut step: impl FnMut(usize, usize, &Path) -> bool,
    mut store: impl FnMut(&Song, ImportMode) -> Result<OneFile, LibraryError>,
) -> Result<ImportReport, LibraryError> {
    let mut report = ImportReport::default();
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            files.extend(list_song_files(path)?);
        } else {
            files.push(path.clone());
        }
    }
    let total = files.len();
    for (index, path) in files.into_iter().enumerate() {
        if !step(index + 1, total, &path) {
            break;
        }
        match read_song_file(&path, verse) {
            Err(problem) => report.failed.push((path, problem)),
            Ok(song) => match store(&song, mode)? {
                OneFile::Added => report.added += 1,
                OneFile::Replaced => report.replaced += 1,
                OneFile::Skipped => report.skipped += 1,
            },
        }
    }
    Ok(report)
}

fn store_song(
    conn: &mut Connection,
    song: &Song,
    mode: ImportMode,
) -> Result<OneFile, LibraryError> {
    let tx = conn.transaction().map_err(sqlite)?;
    let key = match_key(song);
    let existing: Option<i64> = tx
        .query_row(
            "SELECT id FROM songs WHERE match_key = ?1 ORDER BY id LIMIT 1",
            [&key],
            |row| row.get(0),
        )
        .optional()
        .map_err(sqlite)?;
    let outcome = if let Some(id) = existing {
        match mode {
            ImportMode::SkipExisting => OneFile::Skipped,
            ImportMode::ReplaceExisting => {
                update_song_columns(&tx, SongId(id), song, false)?;
                OneFile::Replaced
            }
        }
    } else {
        insert_song(&tx, song)?;
        OneFile::Added
    };
    tx.commit().map_err(sqlite)?;
    Ok(outcome)
}

fn validate_date(date: &str) -> Result<(), LibraryError> {
    let bytes = date.as_bytes();
    let shape = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[8..10].iter().all(u8::is_ascii_digit);
    if shape && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok() {
        Ok(())
    } else {
        Err(LibraryError::BadDate(date.to_owned()))
    }
}

fn require_event(conn: &Connection, id: EventId) -> Result<(), LibraryError> {
    let found: Option<i64> = conn
        .query_row("SELECT id FROM events WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sqlite)?;
    found.map(|_| ()).ok_or(LibraryError::NotFound)
}

/// [`LibraryError::EventLocked`] when the event's run order is locked.
fn require_unlocked(conn: &Connection, event: EventId) -> Result<(), LibraryError> {
    let locked: i64 = conn
        .query_row(
            "SELECT locked FROM events WHERE id = ?1",
            [event.0],
            |row| row.get(0),
        )
        .map_err(row_err)?;
    if locked != 0 {
        Err(LibraryError::EventLocked)
    } else {
        Ok(())
    }
}

fn require_song(conn: &Connection, id: SongId) -> Result<(), LibraryError> {
    let found: Option<i64> = conn
        .query_row("SELECT id FROM songs WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sqlite)?;
    found.map(|_| ()).ok_or(LibraryError::NotFound)
}

fn item_event(conn: &Connection, item: ItemId) -> Result<EventId, LibraryError> {
    let (event, section): (Option<i64>, i64) = conn
        .query_row(
            "SELECT event_id, COALESCE(fixed_id, id) FROM items WHERE id = ?1",
            [item.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(row_err)?;
    if let Some(event) = event {
        return Ok(EventId(event));
    }
    // A fixed section's row: the open run order when it holds the section, else the newest.
    conn.query_row(
        "SELECT event_id FROM items WHERE kind = 'fixed' AND fixed_id = ?1
         ORDER BY event_id IN (SELECT event_id FROM temp.open_run) DESC, event_id DESC LIMIT 1",
        [section],
        |row| row.get(0).map(EventId),
    )
    .map_err(row_err)
}

/// Song id of a song item. A video or deck item is [`LibraryError::NotSong`].
fn item_song(conn: &Connection, item: ItemId) -> Result<SongId, LibraryError> {
    let row: Option<(String, Option<i64>)> = conn
        .query_row(
            "SELECT kind, song_id FROM items WHERE id = ?1",
            [item.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(sqlite)?;
    match row {
        None => Err(LibraryError::NotFound),
        Some((kind, _)) if kind != "song" => Err(LibraryError::NotSong),
        Some((_, Some(id))) => Ok(SongId(id)),
        Some((_, None)) => Err(LibraryError::NotSong),
    }
}

fn section_name(name: &str) -> Result<&str, LibraryError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(LibraryError::EmptyName);
    }
    Ok(name)
}

fn next_position(conn: &Connection, event: EventId) -> Result<i64, LibraryError> {
    conn.query_row(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM items WHERE event_id = ?1",
        [event.0],
        |row| row.get(0),
    )
    .map_err(sqlite)
}

fn require_video(conn: &Connection, id: MediaId) -> Result<(), LibraryError> {
    match media_kind(conn, id)? {
        MediaKind::Video => Ok(()),
        MediaKind::Image => Err(LibraryError::WrongMediaKind),
    }
}

fn require_images(conn: &Connection, images: &[MediaId]) -> Result<(), LibraryError> {
    for id in images {
        match media_kind(conn, *id)? {
            MediaKind::Image => {}
            MediaKind::Video => return Err(LibraryError::WrongMediaKind),
        }
    }
    Ok(())
}

fn media_kind(conn: &Connection, id: MediaId) -> Result<MediaKind, LibraryError> {
    let kind: String = conn
        .query_row("SELECT kind FROM media WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })
        .map_err(row_err)?;
    match kind.as_str() {
        "image" => Ok(MediaKind::Image),
        "video" => Ok(MediaKind::Video),
        other => Err(LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad media kind {other}"),
        ))),
    }
}

fn write_deck_slides(
    conn: &Connection,
    deck: DeckId,
    images: &[MediaId],
    fits: &[Encaixe],
) -> Result<(), LibraryError> {
    for (position, media) in images.iter().enumerate() {
        // An image with no fit of its own in the deck starts as its file's.
        let fit = fits.get(position).map(|fit| fit.as_str());
        conn.execute(
            "INSERT INTO deck_slides (deck_id, position, media_id, encaixe)
             VALUES (?1, ?2, ?3, COALESCE(?4, (SELECT encaixe FROM media WHERE id = ?3)))",
            params![deck.0, position as i64, media.0, fit],
        )
        .map_err(sqlite)?;
    }
    Ok(())
}

fn insert_deck(
    conn: &Connection,
    name: &str,
    images: &[MediaId],
    fits: &[Encaixe],
) -> Result<DeckId, LibraryError> {
    conn.execute("INSERT INTO decks (name) VALUES (?1)", params![name])
        .map_err(sqlite)?;
    let deck = DeckId(conn.last_insert_rowid());
    write_deck_slides(conn, deck, images, fits)?;
    Ok(deck)
}

fn insert_deck_item(
    conn: &Connection,
    event: EventId,
    deck: DeckId,
    name: &str,
) -> Result<ItemId, LibraryError> {
    let position = next_position(conn, event)?;
    conn.execute(
        "INSERT INTO items (event_id, position, kind, deck_id, deck_name)
         VALUES (?1, ?2, 'deck', ?3, ?4)",
        params![event.0, position, deck.0, name],
    )
    .map_err(sqlite)?;
    Ok(ItemId(conn.last_insert_rowid()))
}

fn matching_deck(
    conn: &Connection,
    name: &str,
    images: &[MediaId],
) -> Result<Option<DeckId>, LibraryError> {
    let mut stmt = conn
        .prepare("SELECT id FROM decks WHERE name = ?1 ORDER BY id ASC")
        .map_err(sqlite)?;
    let ids = stmt
        .query_map([name], |row| row.get::<_, i64>(0))
        .map_err(sqlite)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite)?;
    for id in ids {
        if deck_slide_ids(conn, DeckId(id))? == images {
            return Ok(Some(DeckId(id)));
        }
    }
    Ok(None)
}

fn deck_name(conn: &Connection, deck: DeckId) -> Result<String, LibraryError> {
    conn.query_row("SELECT name FROM decks WHERE id = ?1", [deck.0], |row| {
        row.get(0)
    })
    .map_err(row_err)
}

fn item_deck(conn: &Connection, item: ItemId) -> Result<DeckId, LibraryError> {
    let id: Option<i64> = conn
        .query_row(
            "SELECT deck_id FROM items WHERE id = ?1 AND kind = 'deck'",
            [item.0],
            |row| row.get(0),
        )
        .map_err(row_err)?;
    id.map(DeckId).ok_or(LibraryError::NotFound)
}

/// Each image's encaixe, in the order [`deck_slide_ids`] gives the images.
fn deck_fits(conn: &Connection, deck: DeckId) -> Result<Vec<Encaixe>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT encaixe FROM deck_slides WHERE deck_id = ?1
             ORDER BY position ASC, media_id ASC",
        )
        .map_err(sqlite)?;
    stmt.query_map([deck.0], |row| row.get::<_, String>(0))
        .map_err(sqlite)?
        .map(|stored| stored.map(|stored| Encaixe::from_stored(&stored)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite)
}

fn deck_slide_ids(conn: &Connection, deck: DeckId) -> Result<Vec<MediaId>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT media_id FROM deck_slides WHERE deck_id = ?1
             ORDER BY position ASC, media_id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([deck.0], |row| row.get::<_, i64>(0))
        .map_err(sqlite)?;
    let mut images = Vec::new();
    for id in rows {
        images.push(MediaId(id.map_err(sqlite)?));
    }
    Ok(images)
}

struct RunRow {
    id: i64,
    kind: String,
    song_id: Option<i64>,
    arrangement: Option<String>,
    file: Option<String>,
    media_id: Option<i64>,
    video_end: String,
    deck_name: Option<String>,
    deck_interval_ms: Option<i64>,
    deck_loop: i64,
    version_id: Option<i64>,
    section_name: Option<String>,
    section_auto: Option<String>,
    announcement_id: Option<i64>,
    section_special: bool,
    video_volume: i64,
    deck_id: Option<i64>,
    fixed: bool,
}

fn decode_run_item(conn: &Connection, row: RunRow) -> Result<RunItem, LibraryError> {
    let id = ItemId(row.id);
    match row.kind.as_str() {
        "song" => {
            let song_id = row.song_id.ok_or(LibraryError::NotSong)?;
            let file = row.file.ok_or_else(|| {
                LibraryError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("song item {} has no song file", id.0),
                ))
            })?;
            let song = patmos_core::parse(&file).map_err(LibraryError::SongFile)?;
            let arrangement = match row.arrangement {
                None => None,
                Some(stored) => Some(decode_arrangement(&song, &stored)?),
            };
            Ok(RunItem::Song(Item {
                id,
                song: SongId(song_id),
                version: row.version_id.map(VersionId),
                arrangement,
            }))
        }
        "video" => {
            let media = row.media_id.ok_or(LibraryError::WrongMediaKind)?;
            Ok(RunItem::Video(VideoItem {
                id,
                media: MediaId(media),
                end: parse_video_end(&row.video_end)?,
                volume: u8::try_from(row.video_volume.clamp(0, 100)).unwrap_or(100),
            }))
        }
        "deck" => {
            let name = row.deck_name.ok_or(LibraryError::EmptyDeck)?;
            let deck = row.deck_id.map(DeckId).ok_or(LibraryError::NotFound)?;
            Ok(RunItem::Deck(DeckItem {
                id,
                deck,
                name,
                images: deck_slide_ids(conn, deck)?,
                fits: deck_fits(conn, deck)?,
                interval_ms: optional_u32(row.deck_interval_ms)?,
                looping: row.deck_loop != 0,
            }))
        }
        "image" => {
            let media = row.media_id.ok_or(LibraryError::WrongMediaKind)?;
            Ok(RunItem::Image(ImageItem {
                id,
                media: MediaId(media),
            }))
        }
        "section" => Ok(RunItem::Section(SectionItem {
            id,
            name: row.section_name.unwrap_or_default(),
            auto: row.section_auto,
            special: row.section_special,
            fixed: row.fixed,
        })),
        "announcement" => {
            let announcement = row.announcement_id.ok_or_else(|| {
                LibraryError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("announcement item {} has no announcement", id.0),
                ))
            })?;
            Ok(RunItem::Announcement(AnnouncementItem { id, announcement }))
        }
        other => Err(LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad item kind {other}"),
        ))),
    }
}

fn video_end_label(end: VideoEnd) -> &'static str {
    match end {
        VideoEnd::Background => "background",
        VideoEnd::Loop => "loop",
        VideoEnd::Hold => "hold",
    }
}

fn parse_video_end(value: &str) -> Result<VideoEnd, LibraryError> {
    match value {
        "background" => Ok(VideoEnd::Background),
        "loop" => Ok(VideoEnd::Loop),
        "hold" => Ok(VideoEnd::Hold),
        other => Err(LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad video end {other}"),
        ))),
    }
}

fn optional_u32(value: Option<i64>) -> Result<Option<u32>, LibraryError> {
    match value {
        None => Ok(None),
        Some(n) => u32::try_from(n).map(Some).map_err(|_| {
            LibraryError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("interval {n} is out of range"),
            ))
        }),
    }
}

fn encode_position(position: Position) -> (&'static str, i64, i64, i64) {
    match position {
        Position::Row(row) => ("row", to_i64(row), 0, 0),
        Position::Detour {
            section,
            slide,
            left,
        } => ("detour", to_i64(left), to_i64(section), to_i64(slide)),
    }
}

fn decode_state(row: StateRow) -> Result<SessionState, LibraryError> {
    let position = match row.kind.as_str() {
        "row" => Position::Row(to_usize(row.pos_row)),
        "detour" => Position::Detour {
            section: to_usize(row.pos_section),
            slide: to_usize(row.pos_slide),
            left: to_usize(row.pos_row),
        },
        _ => {
            return Err(LibraryError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("bad position kind {}", row.kind),
            )));
        }
    };
    Ok(SessionState {
        event: EventId(row.event_id),
        live_item: row.live_item.map(ItemId),
        position,
        clear: Clear {
            black: row.black != 0,
            text: row.clear_text != 0,
            background: row.clear_background != 0,
        },
        preview_mode: row.preview_mode != 0,
        background_override: row.background_override.map(MediaId),
    })
}

fn collect_rows<T, I>(rows: I) -> Result<Vec<T>, LibraryError>
where
    I: IntoIterator<Item = rusqlite::Result<T>>,
{
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(sqlite)?);
    }
    Ok(out)
}

fn row_err(err: rusqlite::Error) -> LibraryError {
    match err {
        rusqlite::Error::QueryReturnedNoRows => LibraryError::NotFound,
        other => sqlite(other),
    }
}

fn ensure_changed(changed: usize) -> Result<(), LibraryError> {
    if changed == 0 {
        Err(LibraryError::NotFound)
    } else {
        Ok(())
    }
}

fn unix_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn unix_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn to_i64(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn to_usize(value: i64) -> usize {
    usize::try_from(value).unwrap_or(0)
}

#[cfg(test)]
mod tests;
