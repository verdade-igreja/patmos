//! Playlists of media: named lists the backgrounds panel picks from.
//!
//! A file can be in many playlists. "Fundos" is created by the migration, comes first and
//! cannot be deleted. Files keep the order they were added in.

use rusqlite::params;

use crate::LibraryError;
use crate::error::sqlite;
use crate::media::{Media, MediaId, MediaKind};

use super::Library;

/// Row id of a playlist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlaylistId(pub i64);

/// One playlist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playlist {
    pub id: PlaylistId,
    pub name: String,
    pub position: i64,
    /// "Fundos": it cannot be deleted.
    pub builtin: bool,
}

impl Library {
    /// Every playlist in order. "Fundos" is first.
    pub fn playlists(&self) -> Result<Vec<Playlist>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, position, builtin FROM playlists ORDER BY position, id")
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Playlist {
                    id: PlaylistId(row.get(0)?),
                    name: row.get(1)?,
                    position: row.get(2)?,
                    builtin: row.get::<_, i64>(3)? != 0,
                })
            })
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(rows)
    }

    /// Creates a playlist after the others. The name is trimmed. An empty name is
    /// [`LibraryError::EmptyName`], a name already stored is [`LibraryError::Duplicate`].
    pub fn add_playlist(&mut self, name: &str) -> Result<PlaylistId, LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let taken: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM playlists WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if taken > 0 {
            return Err(LibraryError::Duplicate(name.to_owned()));
        }
        tx.execute(
            "INSERT INTO playlists (name, position, builtin)
             VALUES (?1, (SELECT COALESCE(MAX(position), -1) + 1 FROM playlists), 0)",
            [name],
        )
        .map_err(sqlite)?;
        let id = PlaylistId(tx.last_insert_rowid());
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Deletes a playlist and its memberships; the media files stay. "Fundos" is
    /// [`LibraryError::Protected`]; a missing id is [`LibraryError::NotFound`].
    pub fn delete_playlist(&mut self, id: PlaylistId) -> Result<(), LibraryError> {
        let builtin: i64 = self
            .conn
            .query_row(
                "SELECT builtin FROM playlists WHERE id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .map_err(super::row_err)?;
        if builtin != 0 {
            return Err(LibraryError::Protected);
        }
        self.conn
            .execute("DELETE FROM playlists WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        Ok(())
    }

    /// Renames a playlist. The name is trimmed: empty is [`LibraryError::EmptyName`], another
    /// playlist's is [`LibraryError::Duplicate`]. "Fundos" is [`LibraryError::Protected`].
    pub fn rename_playlist(&mut self, id: PlaylistId, name: &str) -> Result<(), LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let builtin: i64 = tx
            .query_row(
                "SELECT builtin FROM playlists WHERE id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .map_err(super::row_err)?;
        if builtin != 0 {
            return Err(LibraryError::Protected);
        }
        let taken: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM playlists WHERE name = ?1 AND id <> ?2",
                params![name, id.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if taken != 0 {
            return Err(LibraryError::Duplicate(name.to_owned()));
        }
        tx.execute(
            "UPDATE playlists SET name = ?1 WHERE id = ?2",
            params![name, id.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// What [`Self::delete_playlist`] would take away, for "Desfazer".
    pub fn capture_playlist(&self, id: PlaylistId) -> Result<PlaylistCapture, LibraryError> {
        let playlist = self
            .playlists()?
            .into_iter()
            .find(|list| list.id == id)
            .ok_or(LibraryError::NotFound)?;
        let mut stmt = self
            .conn
            .prepare("SELECT media_id, position FROM playlist_media WHERE playlist_id = ?1")
            .map_err(sqlite)?;
        let members = stmt
            .query_map([id.0], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(PlaylistCapture { playlist, members })
    }

    /// Puts a deleted playlist back where it was, with the files that still exist.
    pub fn restore_playlist(&mut self, kept: &PlaylistCapture) -> Result<(), LibraryError> {
        let Playlist {
            id, name, position, ..
        } = &kept.playlist;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let taken: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM playlists WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if taken != 0 {
            return Err(LibraryError::Duplicate(name.clone()));
        }
        tx.execute(
            "INSERT INTO playlists (id, name, position, builtin) VALUES (?1, ?2, ?3, 0)",
            params![id.0, name, position],
        )
        .map_err(sqlite)?;
        for (media, at) in &kept.members {
            tx.execute(
                "INSERT INTO playlist_media (playlist_id, media_id, position)
                 SELECT ?1, id, ?3 FROM media WHERE id = ?2",
                params![id.0, media, at],
            )
            .map_err(sqlite)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Puts a media file at the end of a playlist. Already in it: nothing changes.
    /// A missing playlist or media id is [`LibraryError::NotFound`].
    pub fn add_to_playlist(
        &mut self,
        playlist: PlaylistId,
        media: MediaId,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_playlist(&tx, playlist)?;
        super::media::require_media(&tx, media)?;
        tx.execute(
            "INSERT OR IGNORE INTO playlist_media (playlist_id, media_id, position)
             VALUES (?1, ?2,
               (SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_media WHERE playlist_id = ?1))",
            params![playlist.0, media.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Takes a media file out of a playlist. Not in it: nothing changes.
    /// A missing playlist or media id is [`LibraryError::NotFound`].
    pub fn remove_from_playlist(
        &mut self,
        playlist: PlaylistId,
        media: MediaId,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_playlist(&tx, playlist)?;
        super::media::require_media(&tx, media)?;
        tx.execute(
            "DELETE FROM playlist_media WHERE playlist_id = ?1 AND media_id = ?2",
            params![playlist.0, media.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The files of a playlist in the order they were added, all kinds or only `kind`.
    /// A missing playlist is [`LibraryError::NotFound`].
    pub fn playlist_media(
        &self,
        playlist: PlaylistId,
        kind: Option<MediaKind>,
    ) -> Result<Vec<Media>, LibraryError> {
        require_playlist(&self.conn, playlist)?;
        let ids = {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT pm.media_id FROM playlist_media pm
                     JOIN media m ON m.id = pm.media_id
                     WHERE pm.playlist_id = ?1 AND (?2 IS NULL OR m.kind = ?2)
                     ORDER BY pm.position, pm.media_id",
                )
                .map_err(sqlite)?;
            let kind = kind.map(crate::media::kind_label);
            stmt.query_map(params![playlist.0, kind], |row| row.get::<_, i64>(0))
                .map_err(sqlite)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sqlite)?
        };
        ids.into_iter()
            .map(|id| self.get_media(MediaId(id)))
            .collect()
    }

    /// The playlists a media file is in, in playlist order. A missing media id is
    /// [`LibraryError::NotFound`].
    pub fn media_playlists(&self, media: MediaId) -> Result<Vec<PlaylistId>, LibraryError> {
        super::media::require_media(&self.conn, media)?;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT p.id FROM playlists p
                 JOIN playlist_media pm ON pm.playlist_id = p.id
                 WHERE pm.media_id = ?1
                 ORDER BY p.position, p.id",
            )
            .map_err(sqlite)?;
        let ids = stmt
            .query_map([media.0], |row| Ok(PlaylistId(row.get(0)?)))
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(ids)
    }
}

/// A playlist and its files as they were.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistCapture {
    pub playlist: Playlist,
    /// Media id and position.
    members: Vec<(i64, i64)>,
}

fn require_playlist(conn: &rusqlite::Connection, id: PlaylistId) -> Result<(), LibraryError> {
    conn.query_row("SELECT id FROM playlists WHERE id = ?1", [id.0], |row| {
        row.get::<_, i64>(0)
    })
    .map(|_| ())
    .map_err(super::row_err)
}
