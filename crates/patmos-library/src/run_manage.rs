//! Renaming, moving and deleting whole run orders.
//!
//! A deleted run order is only marked: it is listed nowhere, and [`Library::undelete_event`]
//! brings it back with every row, timing and check line. The next [`Library::open`] removes it.
//! The songs, media and decks it showed stay in the library.

use rusqlite::{Connection, params};

use crate::error::sqlite;
use crate::{EventId, Library, LibraryError, ensure_changed, validate_date};

impl Library {
    /// Gives a run order another name. An empty one is [`LibraryError::EmptyName`].
    pub fn rename_event(&mut self, event: EventId, name: &str) -> Result<(), LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let changed = self
            .conn
            .execute(
                "UPDATE events SET name = ?1 WHERE id = ?2",
                params![name, event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// Moves a run order to another day (`YYYY-MM-DD`).
    pub fn set_event_date(&mut self, event: EventId, date: &str) -> Result<(), LibraryError> {
        validate_date(date)?;
        let changed = self
            .conn
            .execute(
                "UPDATE events SET date = ?1 WHERE id = ?2",
                params![date, event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }

    /// Takes a run order out of every list. A missing one is [`LibraryError::NotFound`].
    pub fn delete_event(&mut self, event: EventId) -> Result<(), LibraryError> {
        self.mark_deleted(event, true)
    }

    /// Brings back a run order deleted since the library was opened.
    pub fn undelete_event(&mut self, event: EventId) -> Result<(), LibraryError> {
        self.mark_deleted(event, false)
    }

    fn mark_deleted(&mut self, event: EventId, deleted: bool) -> Result<(), LibraryError> {
        let changed = self
            .conn
            .execute(
                "UPDATE events SET deleted = ?1 WHERE id = ?2 AND deleted <> ?1",
                params![i64::from(deleted), event.0],
            )
            .map_err(sqlite)?;
        ensure_changed(changed)
    }
}

/// Removes the run orders deleted before this start.
pub(crate) fn purge_deleted(conn: &Connection) -> Result<(), LibraryError> {
    conn.execute("DELETE FROM events WHERE deleted = 1", [])
        .map_err(sqlite)?;
    Ok(())
}
