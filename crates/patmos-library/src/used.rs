//! When each thing of the library was last in a service, for the library's "Usados há pouco".

use std::collections::HashMap;

use crate::error::sqlite;
use crate::{DeckId, Library, LibraryError, MediaId, SongId};

/// The newest run-order date of each thing, not after the day asked for, and when each media
/// file came in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LastUsed {
    pub songs: HashMap<SongId, String>,
    pub media: HashMap<MediaId, String>,
    pub decks: HashMap<DeckId, String>,
    pub announcements: HashMap<i64, String>,
    /// `media.added_at`.
    pub added: HashMap<MediaId, i64>,
}

impl Library {
    /// `today` is `YYYY-MM-DD`: a run order dated after it was not used yet.
    pub fn last_used(&self, today: &str) -> Result<LastUsed, LibraryError> {
        let dates = |column: &str| -> Result<HashMap<i64, String>, LibraryError> {
            let mut stmt = self
                .conn
                .prepare(&format!(
                    "SELECT items.{column}, MAX(events.date) FROM items
                     JOIN events ON events.id = items.event_id
                     WHERE items.{column} IS NOT NULL AND events.date <= ?1
                     GROUP BY items.{column}"
                ))
                .map_err(sqlite)?;
            let rows = stmt
                .query_map([today], |row| Ok((row.get(0)?, row.get(1)?)))
                .map_err(sqlite)?;
            rows.collect::<Result<_, _>>().map_err(sqlite)
        };
        let mut added = self
            .conn
            .prepare("SELECT id, added_at FROM media")
            .map_err(sqlite)?;
        let added = added
            .query_map([], |row| Ok((MediaId(row.get(0)?), row.get(1)?)))
            .map_err(sqlite)?
            .collect::<Result<_, _>>()
            .map_err(sqlite)?;
        Ok(LastUsed {
            // A song item has no media, deck or announcement, and the others have no song.
            songs: dates("song_id")?
                .into_iter()
                .map(|(id, date)| (SongId(id), date))
                .collect(),
            media: dates("media_id")?
                .into_iter()
                .map(|(id, date)| (MediaId(id), date))
                .collect(),
            decks: dates("deck_id")?
                .into_iter()
                .map(|(id, date)| (DeckId(id), date))
                .collect(),
            announcements: dates("announcement_id")?,
            added,
        })
    }
}
