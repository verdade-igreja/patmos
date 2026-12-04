//! Song and item timings stored in the `timings` table.
//!
//! `data` is `patmos_core::timing::write` text. `item_id` NULL is the song's own arrangement.
//! [`Library::set_timing`] deletes that scope's row and inserts the new text in one transaction,
//! so a second save replaces the first and leaves one row. Deleting a song or an item removes the
//! rows that reference it.

use patmos_core::Timing;
use rusqlite::{OptionalExtension, params};

use crate::LibraryError;
use crate::error::sqlite;

use super::{ItemId, Library, SongId};

impl Library {
    /// The timing stored for `song` and `item`, or an empty [`Timing`] when that scope has no row.
    ///
    /// `None` is the song's own arrangement. A missing song or item is [`LibraryError::NotFound`].
    /// A video or deck item is [`LibraryError::NotSong`]. Text that does not parse is
    /// [`LibraryError::InvalidTiming`].
    pub fn timing(&self, song: SongId, item: Option<ItemId>) -> Result<Timing, LibraryError> {
        require_scope(&self.conn, song, item)?;
        let data: Option<String> = self
            .conn
            .query_row(
                "SELECT data FROM timings WHERE song_id = ?1 AND item_id IS ?2",
                params![song.0, item.map(|id| id.0)],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?;
        match data {
            None => Ok(Timing::default()),
            Some(text) => patmos_core::timing::parse(&text).map_err(LibraryError::InvalidTiming),
        }
    }

    /// Replaces the timing for this scope: deletes its row, then inserts `timing`, in one
    /// transaction.
    ///
    /// `None` is the song's own arrangement. A missing song or item is [`LibraryError::NotFound`].
    /// A video or deck item is [`LibraryError::NotSong`]. An empty `timing` is still inserted; a
    /// scope that was never saved has no row and reads back empty as well.
    pub fn set_timing(
        &mut self,
        song: SongId,
        item: Option<ItemId>,
        timing: &Timing,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_scope(&tx, song, item)?;
        tx.execute(
            "DELETE FROM timings WHERE song_id = ?1 AND item_id IS ?2",
            params![song.0, item.map(|id| id.0)],
        )
        .map_err(sqlite)?;
        tx.execute(
            "INSERT INTO timings (song_id, item_id, data) VALUES (?1, ?2, ?3)",
            params![
                song.0,
                item.map(|id| id.0),
                patmos_core::timing::write(timing)
            ],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }
}

fn require_scope(
    conn: &rusqlite::Connection,
    song: SongId,
    item: Option<ItemId>,
) -> Result<(), LibraryError> {
    super::require_song(conn, song)?;
    if let Some(item) = item {
        super::item_song(conn, item).map(|_| ())?;
    }
    Ok(())
}
