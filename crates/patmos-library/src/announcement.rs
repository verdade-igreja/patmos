//! The announcement library: short texts the operator publishes over the output.
//!
//! A run-order item of kind `announcement` refers to a row here by id, and shows the row's
//! current name, so renaming an announcement renames it in every run order. The latest used
//! comes first: publishing or adding one to a run order moves it to the top.

use rusqlite::{Connection, OptionalExtension, params};

use crate::LibraryError;
use crate::error::sqlite;

use super::Library;

/// One library announcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub id: i64,
    pub name: String,
    pub text: String,
    /// Milliseconds since the epoch of the last use or creation, strictly increasing across
    /// rows.
    pub last_used: i64,
}

impl Library {
    /// Every announcement, the latest used first.
    pub fn announcements(&self) -> Result<Vec<Announcement>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, text, last_used FROM announcements
                 ORDER BY last_used DESC, id DESC",
            )
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], read_row)
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(rows)
    }

    /// One announcement. A missing id is [`LibraryError::NotFound`].
    pub fn announcement(&self, id: i64) -> Result<Announcement, LibraryError> {
        self.conn
            .query_row(
                "SELECT id, name, text, last_used FROM announcements WHERE id = ?1",
                [id],
                read_row,
            )
            .map_err(super::row_err)
    }

    /// Creates an announcement with an empty text, on top of the library. The name is trimmed.
    /// An empty name is [`LibraryError::EmptyName`], a name already stored is
    /// [`LibraryError::Duplicate`].
    pub fn add_announcement(&mut self, name: &str) -> Result<i64, LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        if named(&tx, name)?.is_some() {
            return Err(LibraryError::Duplicate(name.to_owned()));
        }
        let used = next_used(&tx)?;
        tx.execute(
            "INSERT INTO announcements (name, text, last_used) VALUES (?1, '', ?2)",
            params![name, used],
        )
        .map_err(sqlite)?;
        let id = tx.last_insert_rowid();
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Sets the name and the text. The name is trimmed; an empty one is
    /// [`LibraryError::EmptyName`], another row's name is [`LibraryError::Duplicate`], a missing
    /// id is [`LibraryError::NotFound`]. Run-order items follow the new name by themselves.
    pub fn update_announcement(
        &mut self,
        id: i64,
        name: &str,
        text: &str,
    ) -> Result<(), LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        if let Some(owner) = named(&tx, name)?
            && owner != id
        {
            return Err(LibraryError::Duplicate(name.to_owned()));
        }
        let changed = tx
            .execute(
                "UPDATE announcements SET name = ?1, text = ?2 WHERE id = ?3",
                params![name, text, id],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Moves the announcement to the top of the library (published or added to a run order).
    /// A missing id is [`LibraryError::NotFound`].
    pub fn mark_announcement_used(&mut self, id: i64) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        if !touch(&tx, id)? {
            return Err(LibraryError::NotFound);
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Deletes the announcement and every run-order item that refers to it. A missing id is
    /// [`LibraryError::NotFound`].
    pub fn delete_announcement(&mut self, id: i64) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute("DELETE FROM announcements WHERE id = ?1", [id])
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.execute(
            "DELETE FROM items WHERE kind = 'announcement' AND announcement_id = ?1",
            [id],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }
}

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Announcement> {
    Ok(Announcement {
        id: row.get(0)?,
        name: row.get(1)?,
        text: row.get(2)?,
        last_used: row.get(3)?,
    })
}

fn named(conn: &Connection, name: &str) -> Result<Option<i64>, LibraryError> {
    conn.query_row(
        "SELECT id FROM announcements WHERE name = ?1",
        [name],
        |row| row.get(0),
    )
    .optional()
    .map_err(sqlite)
}

/// A `last_used` value later than every stored one and not earlier than the clock.
fn next_used(conn: &Connection) -> Result<i64, LibraryError> {
    let newest: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(last_used), 0) FROM announcements",
            [],
            |row| row.get(0),
        )
        .map_err(sqlite)?;
    Ok(super::unix_millis().max(newest + 1))
}

/// Moves one announcement to the top. False when the id is not stored.
pub(crate) fn touch(conn: &Connection, id: i64) -> Result<bool, LibraryError> {
    let used = next_used(conn)?;
    let changed = conn
        .execute(
            "UPDATE announcements SET last_used = ?1 WHERE id = ?2",
            params![used, id],
        )
        .map_err(sqlite)?;
    Ok(changed > 0)
}
