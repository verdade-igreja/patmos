//! Failures from opening the library or changing what it stores.

use std::error::Error;
use std::fmt;
use std::io;

use patmos_core::{SongError, SongFileError, TemplateError, TimingError};

/// Why a library call failed.
#[derive(Debug)]
pub enum LibraryError {
    Sqlite(rusqlite::Error),
    Io(io::Error),
    SongFile(SongFileError),
    Invalid(SongError),
    NotFound,
    /// Another Patmos already holds this database file.
    Locked,
    /// `date` is not a real `YYYY-MM-DD` calendar day.
    BadDate(String),
    /// The file extension is not an image or a video Patmos stores.
    UnsupportedMedia,
    /// The built-in template or playlist cannot be deleted. A template can still be edited and renamed.
    Protected,
    /// A template with this name is already stored. Comparison is the text as stored.
    Duplicate(String),
    /// [`patmos_core::Template::validate`] rejected the template, or its stored text did not parse.
    InvalidTemplate(TemplateError),
    /// [`patmos_core::timing::parse`] rejected the stored timing text.
    InvalidTiming(TimingError),
    /// A migration rolled back. The database is unchanged. The string is the reason.
    Migration(String),
    /// A newer Patmos saved this database. Nothing is written to it.
    Newer,
    /// A song-only call was made on a video or deck item.
    NotSong,
    /// An image was given where a video is required, or a video where an image is required.
    WrongMediaKind,
    /// A deck needs at least one image.
    EmptyDeck,
    /// A song version needs a name.
    EmptyName,
    /// A song always keeps at least one version.
    LastVersion,
    /// The run order is locked: no row can be added, removed, moved or renamed until it is
    /// unlocked. (Not [`LibraryError::Locked`], which is the database file held by another Patmos.)
    EventLocked,
    /// A checklist item needs a label.
    EmptyLabel,
    /// A run-order template time is not `HH:MM`, or the template does not hold it.
    BadTime(String),
    /// An encaixe was not one of `fill`, `fit`, `stretch`, or `original`.
    InvalidEncaixe,
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LibraryError::Sqlite(err) => write!(f, "sqlite: {err}"),
            LibraryError::Io(err) => write!(f, "io: {err}"),
            LibraryError::SongFile(err) => write!(f, "{err}"),
            LibraryError::Invalid(err) => write!(f, "{err}"),
            LibraryError::NotFound => write!(f, "not found"),
            LibraryError::Locked => write!(f, "database is locked"),
            LibraryError::BadDate(date) => write!(f, "bad date {date}"),
            LibraryError::UnsupportedMedia => write!(f, "unsupported media"),
            LibraryError::Protected => write!(f, "built-in item cannot be deleted"),
            LibraryError::Duplicate(name) => write!(f, "duplicate name {name}"),
            LibraryError::InvalidTemplate(err) => write!(f, "{err}"),
            LibraryError::InvalidTiming(err) => write!(f, "{err}"),
            LibraryError::Migration(message) => write!(f, "migration: {message}"),
            LibraryError::Newer => write!(f, "saved by a newer version"),
            LibraryError::NotSong => write!(f, "not a song item"),
            LibraryError::WrongMediaKind => write!(f, "wrong media kind"),
            LibraryError::EmptyDeck => write!(f, "deck has no images"),
            LibraryError::EmptyName => write!(f, "name is empty"),
            LibraryError::LastVersion => write!(f, "a song keeps at least one version"),
            LibraryError::EventLocked => write!(f, "run order is locked"),
            LibraryError::EmptyLabel => write!(f, "checklist label is empty"),
            LibraryError::BadTime(time) => write!(f, "bad time {time}"),
            LibraryError::InvalidEncaixe => write!(f, "invalid encaixe"),
        }
    }
}

impl Error for LibraryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LibraryError::Sqlite(err) => Some(err),
            LibraryError::Io(err) => Some(err),
            LibraryError::SongFile(err) => Some(err),
            LibraryError::Invalid(err) => Some(err),
            LibraryError::InvalidTemplate(err) => Some(err),
            LibraryError::InvalidTiming(err) => Some(err),
            LibraryError::NotFound
            | LibraryError::Locked
            | LibraryError::BadDate(_)
            | LibraryError::UnsupportedMedia
            | LibraryError::Protected
            | LibraryError::Duplicate(_)
            | LibraryError::BadTime(_)
            | LibraryError::Migration(_)
            | LibraryError::Newer
            | LibraryError::NotSong
            | LibraryError::WrongMediaKind
            | LibraryError::EmptyDeck
            | LibraryError::EmptyName
            | LibraryError::LastVersion
            | LibraryError::EventLocked
            | LibraryError::EmptyLabel
            | LibraryError::InvalidEncaixe => None,
        }
    }
}

impl LibraryError {
    /// The database file itself is broken, or is not a database.
    #[must_use]
    pub fn is_damaged(&self) -> bool {
        matches!(
            self,
            LibraryError::Sqlite(rusqlite::Error::SqliteFailure(error, _))
                if matches!(
                    error.code,
                    rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt
                )
        )
    }
}

pub(crate) fn sqlite(err: rusqlite::Error) -> LibraryError {
    if is_busy(&err) {
        LibraryError::Locked
    } else {
        LibraryError::Sqlite(err)
    }
}

/// `busy_timeout = 0`, so a lock held by another Patmos comes back as busy at once.
fn is_busy(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(error, _) if error.code == rusqlite::ErrorCode::DatabaseBusy
    )
}
