//! Images and videos moved into the media folder next to the database.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use patmos_core::Encaixe;
use rusqlite::{OptionalExtension, params};

use crate::LibraryError;
use crate::error::sqlite;

use super::Library;

/// Row id of a media file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaId(pub i64);

/// A song's own background: a file or a saved fundo animado. Unlike a run order's, it is kept
/// when Patmos closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongBackground {
    Media(MediaId),
    Look(u64),
}

/// Whether a media file is an image or a video.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Video,
}

/// One image or video in the media folder.
///
/// `name` is the original file name. `path` is the file in [`Library::media_dir`].
/// A video's `width`, `height` and `duration_ms` stay empty until the app probes the file.
/// `sha256` is the hex digest of the stored bytes. `encaixe` is how the file meets the output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    pub id: MediaId,
    pub kind: MediaKind,
    pub name: String,
    pub path: PathBuf,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_ms: Option<u64>,
    pub sha256: String,
    pub encaixe: Encaixe,
    /// The recipe that painted this file, when it is a shipped still.
    pub recipe: Option<String>,
}

/// A thumbnail fits inside this box (width, height): 16:9.
pub const THUMB_BOX: (u32, u32) = (320, 180);

struct MediaRow {
    id: i64,
    kind: String,
    name: String,
    file: String,
    width: Option<i64>,
    height: Option<i64>,
    duration_ms: Option<i64>,
    sha256: String,
    encaixe: String,
    recipe: Option<String>,
}

impl Library {
    /// The media folder: `<database dir>/media/`, created on demand.
    pub fn media_dir(&self) -> PathBuf {
        self.dir.join("media")
    }

    /// Moves `source` into the media folder and stores it.
    ///
    /// The stored file name is `<sha256-prefix-12>-<original name>`. Image width and height
    /// come from the `image` crate. A video's size and duration stay empty until
    /// [`Library::set_media_details`]. A new image's encaixe is
    /// [`Encaixe::Fill`], so one of another shape leaves no black bars; a video's is
    /// [`Encaixe::Fit`].
    /// The same bytes from another path return the existing [`MediaId`], write no second file,
    /// and remove that path. The path that is already the stored file is left in place.
    ///
    /// The source is removed only after the stored file and the row both exist. On the same
    /// filesystem that is a rename into the stored name, then the row (a failed row moves the
    /// file back). Across filesystems it is a copy, then the row, then deletion of the source.
    /// If that deletion fails, the new row and the new file are removed and the add fails.
    /// A missing or unreadable source, a failure while the stored file is created, or an
    /// unsupported type adds nothing and leaves the source where it is.
    ///
    /// The extension, compared ASCII case-insensitively, decides the kind. Images are `png`,
    /// `jpg`, `jpeg` and `webp`. Videos are `mp4`, `mov`, `mkv`, `webm`, `m4v` and `avi`.
    /// `heic` and `heif` are stored as JPEG, `bmp` as PNG, a still `gif` as PNG and a moving one
    /// as a video; a converted file's source is left where it is. A JPEG stored sideways is
    /// rewritten upright, the same way. Anything else is [`LibraryError::UnsupportedMedia`].
    pub fn import_media(&mut self, source: &Path) -> Result<MediaId, LibraryError> {
        store_media(&mut Held(self), source)
    }

    /// [`Library::import_media`] for a library other threads use.
    ///
    /// Reading, hashing, copying and making the thumbnail happen without the lock. It is taken
    /// only for the lookup and for the row.
    pub fn import_media_shared(
        library: &Mutex<Library>,
        source: &Path,
    ) -> Result<MediaId, LibraryError> {
        store_media(&mut Locked(library), source)
    }

    /// The chosen file takes the place of a file that is gone or does not open: every run order,
    /// deck, background and playlist that used `id` uses it. Returns the id used from now on.
    ///
    /// The bytes are read and moved without the lock.
    pub fn replace_media_shared(
        library: &Mutex<Library>,
        id: MediaId,
        source: &Path,
    ) -> Result<MediaId, LibraryError> {
        replace_media(&mut Locked(library), id, source)
    }

    /// Everything that refers to `old` refers to `new`, and the row of `old` goes away. The fit
    /// chosen for the old file is kept.
    fn point_at(&mut self, old: MediaId, new: MediaId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let mut columns = Vec::new();
        {
            let mut stmt = tx
                .prepare(
                    "SELECT tables.name, keys.\"from\"
                     FROM sqlite_master AS tables, pragma_foreign_key_list(tables.name) AS keys
                     WHERE tables.type = 'table' AND keys.\"table\" = 'media'",
                )
                .map_err(sqlite)?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(sqlite)?;
            for row in rows {
                columns.push(row.map_err(sqlite)?);
            }
        }
        for (table, column) in columns {
            // A playlist that already holds the new file keeps that row; the old one goes with
            // its media.
            tx.execute(
                &format!(
                    "UPDATE OR IGNORE \"{table}\" SET \"{column}\" = ?1 WHERE \"{column}\" = ?2"
                ),
                params![new.0, old.0],
            )
            .map_err(sqlite)?;
        }
        tx.execute(
            "UPDATE media SET encaixe = (SELECT encaixe FROM media WHERE id = ?2) WHERE id = ?1",
            params![new.0, old.0],
        )
        .map_err(sqlite)?;
        tx.execute("DELETE FROM media WHERE id = ?1", [old.0])
            .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Writes the encaixe of one file. A value outside the four is [`LibraryError::InvalidEncaixe`]
    /// and is not stored. A missing id is [`LibraryError::NotFound`].
    pub fn set_encaixe(&mut self, id: MediaId, encaixe: &str) -> Result<(), LibraryError> {
        let encaixe = Encaixe::parse(encaixe).ok_or(LibraryError::InvalidEncaixe)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE media SET encaixe = ?1 WHERE id = ?2",
                params![encaixe.as_str(), id.0],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// One media row. A missing id is [`LibraryError::NotFound`].
    pub fn get_media(&self, id: MediaId) -> Result<Media, LibraryError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, kind, name, file, width, height, duration_ms, sha256, encaixe, recipe
                 FROM media WHERE id = ?1",
                [id.0],
                read_media_row,
            )
            .map_err(super::row_err)?;
        media_from_row(row, &self.media_dir())
    }

    /// The stored file for `id` when it is inside the media folder.
    ///
    /// `Ok(None)` when the id is missing, the file is gone, or the path leaves the folder
    /// (including through a symlink). The request never chooses this path.
    pub fn media_file(&self, id: MediaId) -> Result<Option<PathBuf>, LibraryError> {
        let media = match self.get_media(id) {
            Ok(media) => media,
            Err(LibraryError::NotFound) => return Ok(None),
            Err(err) => return Err(err),
        };
        Ok(contained_media_path(&self.media_dir(), &media.path))
    }

    /// Keeps the fundo animado that `media` was made from.
    pub fn set_made_from(&mut self, media: MediaId, look: u64) -> Result<(), LibraryError> {
        let look = i64::try_from(look).map_err(|_| LibraryError::NotFound)?;
        let changed = self
            .conn
            .execute(
                "UPDATE media SET made_from = ?1 WHERE id = ?2",
                params![look, media.0],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)
    }

    /// The fundo animado of each file that was made from one. The fundo may be gone.
    pub fn made_from(&self) -> Result<HashMap<MediaId, u64>, LibraryError> {
        let mut statement = self
            .conn
            .prepare("SELECT id, made_from FROM media WHERE made_from IS NOT NULL")
            .map_err(sqlite)?;
        let rows = statement
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
            .map_err(sqlite)?;
        let mut made = HashMap::new();
        for row in rows {
            let (id, look) = row.map_err(sqlite)?;
            if let Ok(look) = u64::try_from(look) {
                made.insert(MediaId(id), look);
            }
        }
        Ok(made)
    }

    /// Every media row, newest first. The same `added_at` second keeps the higher id first.
    pub fn media(&self) -> Result<Vec<Media>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, name, file, width, height, duration_ms, sha256, encaixe, recipe
                 FROM media
                 ORDER BY added_at DESC, id DESC",
            )
            .map_err(sqlite)?;
        let rows = stmt.query_map([], read_media_row).map_err(sqlite)?;
        let dir = self.media_dir();
        let mut media = Vec::new();
        for row in rows {
            media.push(media_from_row(row.map_err(sqlite)?, &dir)?);
        }
        Ok(media)
    }

    /// `<media_dir>/thumbs/<sha256-prefix-12>.png`. The name follows the bytes, so a reused id
    /// never shows an older thumbnail.
    pub fn thumbnail_path(&self, media: &Media) -> PathBuf {
        thumbnail_in(&self.media_dir(), media)
    }

    /// The thumbnail file of `id`, made when it is missing and the media is an image.
    ///
    /// The thumbnail is a PNG that fits [`THUMB_BOX`] (16:9), keeps the picture's aspect ratio
    /// and is never enlarged. It lives in `<media_dir>/thumbs/` next to the media, so it stays
    /// with the file when the library is reopened. A video's thumbnail is its first frame,
    /// written by the app when it probes the file: `Ok(None)` until that file exists.
    /// A missing id is [`LibraryError::NotFound`].
    pub fn ensure_thumbnail(&self, id: MediaId) -> Result<Option<PathBuf>, LibraryError> {
        keep_thumbnail(&self.media_dir(), &self.get_media(id)?)
    }

    /// Sets the display name. The stored file is left as it is.
    ///
    /// The name is trimmed. An empty name is [`LibraryError::EmptyName`]. A missing id is
    /// [`LibraryError::NotFound`].
    pub fn rename_media(&mut self, id: MediaId, name: &str) -> Result<(), LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE media SET name = ?1 WHERE id = ?2",
                params![name, id.0],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Stores a video's size and duration after the app has probed the file.
    ///
    /// A missing id is [`LibraryError::NotFound`].
    pub fn set_media_details(
        &mut self,
        id: MediaId,
        width: u32,
        height: u32,
        duration_ms: u64,
    ) -> Result<(), LibraryError> {
        let duration = i64::try_from(duration_ms).map_err(|_| {
            LibraryError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("duration {duration_ms} is out of range"),
            ))
        })?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute(
                "UPDATE media SET width = ?1, height = ?2, duration_ms = ?3 WHERE id = ?4",
                params![i64::from(width), i64::from(height), duration, id.0],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// How many run-order items use `id` and will be removed with it.
    ///
    /// A video or image item that shows it, and a deck that would have no images left. A deck that still
    /// has other images keeps the item and only loses this image. Backgrounds are cleared, not
    /// counted. A missing id counts as zero.
    pub fn media_run_order_uses(&self, id: MediaId) -> Result<usize, LibraryError> {
        let count: i64 = self
            .conn
            .query_row(
                "SELECT (
                    SELECT COUNT(*) FROM items WHERE kind IN ('video', 'image') AND media_id = ?1
                 ) + (
                    SELECT COUNT(*) FROM items
                    WHERE kind = 'deck'
                      AND EXISTS (
                        SELECT 1 FROM deck_slides
                        WHERE deck_id = items.deck_id AND media_id = ?1
                      )
                      AND NOT EXISTS (
                        SELECT 1 FROM deck_slides
                        WHERE deck_id = items.deck_id AND media_id != ?1
                      )
                 )",
                [id.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        usize::try_from(count).map_err(|_| {
            LibraryError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("run-order use count {count} is out of range"),
            ))
        })
    }

    /// Deletes the file, then its thumbnail, then the row.
    ///
    /// Event and item backgrounds, and the state's background override, that pointed at it
    /// become none (`ON DELETE SET NULL`).
    /// A video item that played it is removed with the row. A deck left with no images is
    /// removed in the same transaction, and that event's positions are rewritten as `0..n`.
    /// A missing id is [`LibraryError::NotFound`]. A file or thumbnail that is already gone is
    /// not an error. If deleting the file fails for any other reason, the thumbnail and the row
    /// stay and the error is returned.
    pub fn delete_media(&mut self, id: MediaId) -> Result<(), LibraryError> {
        let (file, sha256): (String, String) = self
            .conn
            .query_row(
                "SELECT file, sha256 FROM media WHERE id = ?1",
                [id.0],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(super::row_err)?;
        let dir = self.media_dir();
        let path = dir.join(&file);
        let thumb = thumbnail_file(&dir, &sha256);
        remove_media_file(&path)?;
        remove_media_file(&thumb)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        let changed = tx
            .execute("DELETE FROM media WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        delete_empty_decks(&tx)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Sets the event's background. `None` clears it.
    ///
    /// A missing event or media id is [`LibraryError::NotFound`].
    pub fn set_event_background(
        &mut self,
        event: super::EventId,
        media: Option<MediaId>,
    ) -> Result<(), LibraryError> {
        self.assign_background(
            |conn| super::require_event(conn, event),
            "UPDATE events SET background_media = ?1 WHERE id = ?2",
            event.0,
            media,
        )
    }

    /// Sets the item's background. `None` clears it.
    ///
    /// A missing item or media id is [`LibraryError::NotFound`].
    pub fn set_item_background(
        &mut self,
        item: super::ItemId,
        media: Option<MediaId>,
    ) -> Result<(), LibraryError> {
        self.assign_background(
            |conn| {
                super::item_event(conn, item)?;
                Ok(())
            },
            "UPDATE items SET background_media = ?1 WHERE id = ?2",
            item.0,
            media,
        )
    }

    /// Gives a song a background of its own, or none. Every run order shows the song on it.
    ///
    /// A missing song or file is [`LibraryError::NotFound`].
    pub fn set_song_background(
        &mut self,
        song: super::SongId,
        background: Option<SongBackground>,
    ) -> Result<(), LibraryError> {
        let (media, look) = match background {
            Some(SongBackground::Media(media)) => {
                self.get_media(media)?;
                (Some(media.0), None)
            }
            Some(SongBackground::Look(look)) => (None, Some(look.cast_signed())),
            None => (None, None),
        };
        let changed = self
            .conn
            .execute(
                "UPDATE songs SET background_media = ?1, background_look = ?2 WHERE id = ?3",
                rusqlite::params![media, look, song.0],
            )
            .map_err(sqlite)?;
        crate::ensure_changed(changed)
    }

    /// Every song that has a background of its own.
    pub fn song_backgrounds(&self) -> Result<HashMap<super::SongId, SongBackground>, LibraryError> {
        let mut statement = self
            .conn
            .prepare(
                "SELECT id, background_media, background_look FROM songs
                 WHERE background_media IS NOT NULL OR background_look IS NOT NULL",
            )
            .map_err(sqlite)?;
        let rows = statement
            .query_map([], |row| {
                let background = match row.get::<_, Option<i64>>(1)? {
                    Some(media) => SongBackground::Media(MediaId(media)),
                    None => SongBackground::Look(row.get::<_, i64>(2)?.cast_unsigned()),
                };
                Ok((super::SongId(row.get(0)?), background))
            })
            .map_err(sqlite)?;
        rows.collect::<Result<_, _>>().map_err(sqlite)
    }

    /// Drops every saved background: the override, each event's and item's, and each look's.
    ///
    /// A background lives only while Patmos is open, so this runs when the session is loaded.
    /// The media files stay.
    pub fn forget_backgrounds(&mut self) -> Result<(), LibraryError> {
        self.conn
            .execute_batch(
                "BEGIN;
                 UPDATE events SET background_media = NULL;
                 UPDATE items SET background_media = NULL;
                 UPDATE state SET background_override = NULL;
                 COMMIT;",
            )
            .map_err(sqlite)?;
        for (id, mut template) in self.templates()? {
            if template.background.take().is_some() {
                self.update_template(id, &template)?;
            }
        }
        Ok(())
    }

    /// The event's background, or `None` when it has none.
    ///
    /// A missing event is [`LibraryError::NotFound`].
    pub fn event_background(&self, event: super::EventId) -> Result<Option<MediaId>, LibraryError> {
        self.background_of("SELECT background_media FROM events WHERE id = ?1", event.0)
    }

    /// The item's background, or `None` when it has none.
    ///
    /// A missing item is [`LibraryError::NotFound`].
    pub fn item_background(&self, item: super::ItemId) -> Result<Option<MediaId>, LibraryError> {
        self.background_of("SELECT background_media FROM items WHERE id = ?1", item.0)
    }

    fn media_by_hash(&self, sha: &str) -> Result<Option<MediaId>, LibraryError> {
        self.conn
            .query_row("SELECT id FROM media WHERE sha256 = ?1", [sha], |row| {
                row.get(0)
            })
            .optional()
            .map(|id| id.map(MediaId))
            .map_err(sqlite)
    }

    fn media_with_hash(&self, sha: &str) -> Result<Option<Media>, LibraryError> {
        self.media_by_hash(sha)?
            .map(|id| self.get_media(id))
            .transpose()
    }

    fn insert_media(
        &mut self,
        kind: MediaKind,
        name: &str,
        file: &str,
        width: Option<u32>,
        height: Option<u32>,
        sha: &str,
    ) -> Result<MediaId, LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let encaixe = match kind {
            MediaKind::Image => Encaixe::Fill,
            MediaKind::Video => Encaixe::Fit,
        };
        tx.execute(
            "INSERT INTO media
               (kind, name, file, width, height, duration_ms, sha256, added_at, encaixe)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, ?7, ?8)",
            params![
                kind_label(kind),
                name,
                file,
                width.map(i64::from),
                height.map(i64::from),
                sha,
                super::unix_secs(),
                encaixe.as_str(),
            ],
        )
        .map_err(sqlite)?;
        let id = MediaId(tx.last_insert_rowid());
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    fn assign_background(
        &mut self,
        owner_exists: impl FnOnce(&rusqlite::Connection) -> Result<(), LibraryError>,
        update: &str,
        owner: i64,
        media: Option<MediaId>,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        owner_exists(&tx)?;
        if let Some(id) = media {
            require_media(&tx, id)?;
        }
        let changed = tx
            .execute(update, params![media.map(|id| id.0), owner])
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    fn background_of(&self, sql: &str, id: i64) -> Result<Option<MediaId>, LibraryError> {
        self.conn
            .query_row(sql, [id], |row| row.get::<_, Option<i64>>(0))
            .map(|value| value.map(MediaId))
            .map_err(super::row_err)
    }
}

/// Writes the thumbnail of the picture `source` to `dest` when it is missing. `Ok(false)`: it
/// was already there.
///
/// Decodes the whole picture, so this belongs on a worker. It needs no library: `dest` comes
/// from [`thumbnail_in`].
pub fn make_thumbnail(source: &Path, dest: &Path) -> Result<bool, LibraryError> {
    if dest.is_file() {
        return Ok(false);
    }
    write_image_thumbnail(source, dest)?;
    Ok(true)
}

/// How an import reaches the library: held for the whole import, or locked for each short step.
trait Access {
    fn with<R>(&mut self, step: impl FnOnce(&mut Library) -> R) -> R;
}

struct Held<'a>(&'a mut Library);

impl Access for Held<'_> {
    fn with<R>(&mut self, step: impl FnOnce(&mut Library) -> R) -> R {
        step(self.0)
    }
}

struct Locked<'a>(&'a Mutex<Library>);

impl Access for Locked<'_> {
    fn with<R>(&mut self, step: impl FnOnce(&mut Library) -> R) -> R {
        let mut library = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        step(&mut library)
    }
}

/// What the library said when a file was ready for its row.
enum Row {
    Added(MediaId),
    /// Another import stored the same bytes while this one was reading or copying.
    Known(Media),
}

/// The whole import. File work is outside every [`Access::with`].
fn store_media(library: &mut impl Access, source: &Path) -> Result<MediaId, LibraryError> {
    let name = original_name(source)?;
    let dir = library.with(|library| library.media_dir());
    let incoming = crate::convert::prepare(source, name, &dir)?;
    let (source, name) = (incoming.path.as_path(), incoming.name.clone());
    let kind = if incoming.video {
        MediaKind::Video
    } else {
        MediaKind::Image
    };
    let sha = sha256_hex(source)?;
    let (dir, known) = library.with(|library| {
        let known = library.media_with_hash(&sha)?;
        Ok::<_, LibraryError>((library.media_dir(), known))
    })?;
    if let Some(media) = known {
        if !paths_are_the_same_file(source, &media.path) {
            if same_length(source, &media.path) {
                std::fs::remove_file(source).map_err(LibraryError::Io)?;
            } else {
                // The library's own copy is gone or cut short: this file takes its place.
                std::fs::create_dir_all(&dir).map_err(LibraryError::Io)?;
                move_into_storage(source, &media.path)?;
            }
        }
        let _ = keep_thumbnail(&dir, &media);
        return Ok(media.id);
    }
    let size = match kind {
        MediaKind::Image => Some(image_size(source)?),
        MediaKind::Video => None,
    };
    let stored = format!("{}-{name}", &sha[..12]);
    std::fs::create_dir_all(&dir).map_err(LibraryError::Io)?;
    let dest = dir.join(&stored);
    transfer_into_storage(source, &dest)?;
    let moved = !source.exists();
    let row = library.with(|library| match library.media_with_hash(&sha)? {
        Some(media) => Ok(Row::Known(media)),
        None => library
            .insert_media(
                kind,
                &name,
                &stored,
                size.map(|size| size.0),
                size.map(|size| size.1),
                &sha,
            )
            .map(Row::Added),
    });
    match row {
        Ok(Row::Added(id)) => {
            if source.exists()
                && let Err(err) = std::fs::remove_file(source)
            {
                let _ = library.with(|library| library.delete_media(id));
                return Err(LibraryError::Io(err));
            }
            if let Ok(media) = library.with(|library| library.get_media(id)) {
                let _ = keep_thumbnail(&dir, &media);
            }
            Ok(id)
        }
        Ok(Row::Known(media)) => {
            // The same name is the same stored file, which that row now owns.
            if media.path != dest {
                let _ = std::fs::remove_file(&dest);
            }
            if source.exists() {
                std::fs::remove_file(source).map_err(LibraryError::Io)?;
            }
            Ok(media.id)
        }
        Err(err) => {
            if moved {
                let _ = std::fs::rename(&dest, source);
            } else {
                let _ = std::fs::remove_file(&dest);
            }
            Err(err)
        }
    }
}

/// Both files are there with as many bytes. After an equal hash of `source` this tells a stored
/// copy that is still whole.
fn same_length(source: &Path, stored: &Path) -> bool {
    match (std::fs::metadata(source), std::fs::metadata(stored)) {
        (Ok(source), Ok(stored)) => source.len() == stored.len(),
        _ => false,
    }
}

/// [`transfer_into_storage`], and the source is gone also when it had to be copied.
fn move_into_storage(source: &Path, dest: &Path) -> Result<(), LibraryError> {
    transfer_into_storage(source, dest)?;
    if source.exists() {
        std::fs::remove_file(source).map_err(LibraryError::Io)?;
    }
    Ok(())
}

/// Puts the file `source` in the place of `id`, so all that used `id` uses it. Returns the id
/// that is used from now on: `id`, or the one of a file with the same bytes that the library
/// already had. A file of the other kind is [`LibraryError::UnsupportedMedia`].
fn replace_media(
    library: &mut impl Access,
    id: MediaId,
    source: &Path,
) -> Result<MediaId, LibraryError> {
    let old = library.with(|library| library.get_media(id))?;
    let name = original_name(source)?;
    let dir = library.with(|library| library.media_dir());
    // Converted only to learn its kind: the same bytes come out again when it is stored.
    if crate::convert::prepare(source, name, &dir)?.video != (old.kind == MediaKind::Video) {
        return Err(LibraryError::WrongMediaKind);
    }
    let new = store_media(library, source)?;
    if new != id {
        let dir = library.with(|library| {
            library.point_at(id, new)?;
            Ok::<_, LibraryError>(library.media_dir())
        })?;
        let used = library.with(|library| library.get_media(new))?;
        if used.path != old.path {
            remove_media_file(&old.path)?;
        }
        remove_media_file(&thumbnail_in(&dir, &old))?;
    }
    Ok(new)
}

/// The thumbnail file of `media`, made when it is missing and the media is an image.
fn keep_thumbnail(dir: &Path, media: &Media) -> Result<Option<PathBuf>, LibraryError> {
    let thumb = thumbnail_in(dir, media);
    if thumb.is_file() {
        return Ok(Some(thumb));
    }
    if media.kind == MediaKind::Video {
        return Ok(None);
    }
    make_thumbnail(&media.path, &thumb)?;
    Ok(Some(thumb))
}

/// Removes decks that have no images left, then rewrites those events' positions.
fn delete_empty_decks(conn: &rusqlite::Connection) -> Result<(), LibraryError> {
    let events = {
        let mut stmt = conn
            .prepare(
                "SELECT DISTINCT event_id FROM items
                 WHERE kind = 'deck' AND event_id IS NOT NULL
                   AND NOT EXISTS (
                     SELECT 1 FROM deck_slides WHERE deck_id = items.deck_id
                   )",
            )
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(sqlite)?;
        let mut events = Vec::new();
        for event in rows {
            events.push(super::EventId(event.map_err(sqlite)?));
        }
        events
    };
    conn.execute(
        "DELETE FROM items
         WHERE kind = 'deck'
           AND NOT EXISTS (
             SELECT 1 FROM deck_slides WHERE deck_id = items.deck_id
           )",
        [],
    )
    .map_err(sqlite)?;
    conn.execute(
        "DELETE FROM decks
         WHERE NOT EXISTS (SELECT 1 FROM deck_slides WHERE deck_id = decks.id)",
        [],
    )
    .map_err(sqlite)?;
    for event in events {
        let ids = super::fixed::flat_ids(conn, event)?;
        super::fixed::store_flat(conn, event, &ids)?;
    }
    Ok(())
}

pub(crate) fn require_media(conn: &rusqlite::Connection, id: MediaId) -> Result<(), LibraryError> {
    let found: Option<i64> = conn
        .query_row("SELECT id FROM media WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sqlite)?;
    found.map(|_| ()).ok_or(LibraryError::NotFound)
}

fn original_name(source: &Path) -> Result<String, LibraryError> {
    source
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| {
            LibraryError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("media path has no utf-8 file name: {}", source.display()),
            ))
        })
}

pub(crate) fn kind_label(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Image => "image",
        MediaKind::Video => "video",
    }
}

fn parse_kind(kind: &str) -> Result<MediaKind, LibraryError> {
    match kind {
        "image" => Ok(MediaKind::Image),
        "video" => Ok(MediaKind::Video),
        other => Err(LibraryError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad media kind {other}"),
        ))),
    }
}

fn read_media_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MediaRow> {
    Ok(MediaRow {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        file: row.get(3)?,
        width: row.get(4)?,
        height: row.get(5)?,
        duration_ms: row.get(6)?,
        sha256: row.get(7)?,
        encaixe: row.get(8)?,
        recipe: row.get(9)?,
    })
}

fn media_from_row(row: MediaRow, dir: &Path) -> Result<Media, LibraryError> {
    Ok(Media {
        id: MediaId(row.id),
        kind: parse_kind(&row.kind)?,
        name: row.name,
        path: dir.join(row.file),
        width: optional_u32(row.width)?,
        height: optional_u32(row.height)?,
        duration_ms: optional_u64(row.duration_ms)?,
        sha256: row.sha256,
        encaixe: Encaixe::from_stored(&row.encaixe),
        recipe: row.recipe,
    })
}

/// Rename on the same filesystem. Across filesystems, copy and leave the source for the caller
/// to remove once the row exists.
fn transfer_into_storage(source: &Path, dest: &Path) -> Result<(), LibraryError> {
    match std::fs::rename(source, dest) {
        Ok(()) => Ok(()),
        Err(err) if is_cross_device(&err) => {
            if let Err(copy_err) = std::fs::copy(source, dest) {
                let _ = std::fs::remove_file(dest);
                return Err(LibraryError::Io(copy_err));
            }
            Ok(())
        }
        Err(err) => Err(LibraryError::Io(err)),
    }
}

fn is_cross_device(err: &std::io::Error) -> bool {
    match err.raw_os_error() {
        Some(18) => true,                  // EXDEV
        Some(17) if cfg!(windows) => true, // ERROR_NOT_SAME_DEVICE
        _ => false,
    }
}

fn paths_are_the_same_file(source: &Path, stored: &Path) -> bool {
    match (std::fs::canonicalize(source), std::fs::canonicalize(stored)) {
        (Ok(source), Ok(stored)) => source == stored,
        _ => false,
    }
}

/// `stored` joined to `dir` when the canonical file is still inside `dir`.
///
/// Only the file name is used, so a stored value with `..` cannot leave the folder.
/// A symlink that points outside is refused.
fn contained_media_path(dir: &Path, stored: &Path) -> Option<PathBuf> {
    let name = stored.file_name()?;
    let dir = std::fs::canonicalize(dir).ok()?;
    let path = dir.join(name);
    let canon = std::fs::canonicalize(&path).ok()?;
    canon.starts_with(&dir).then_some(canon)
}

/// [`Library::thumbnail_path`] from a known media folder, without the library.
pub fn thumbnail_in(media_dir: &Path, media: &Media) -> PathBuf {
    thumbnail_file(media_dir, &media.sha256)
}

fn thumbnail_file(media_dir: &Path, sha256: &str) -> PathBuf {
    let prefix_len = sha256.len().min(12);
    media_dir
        .join("thumbs")
        .join(format!("{}.png", &sha256[..prefix_len]))
}

/// `NotFound` counts as gone. Any other error leaves the caller with nothing else changed.
fn remove_media_file(path: &Path) -> Result<(), LibraryError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(LibraryError::Io(err)),
    }
}

/// The digest of a file, as [`Media::sha256`] holds it.
pub fn sha256_hex(path: &Path) -> Result<String, LibraryError> {
    use sha2::Digest;
    let mut file = std::fs::File::open(path).map_err(LibraryError::Io)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buf).map_err(LibraryError::Io)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    let digest = hasher.finalize();
    debug_assert_eq!(digest.len(), 32);
    Ok(format!("{digest:x}"))
}

fn image_size(path: &Path) -> Result<(u32, u32), LibraryError> {
    image::ImageReader::open(path)
        .map_err(LibraryError::Io)?
        .with_guessed_format()
        .map_err(LibraryError::Io)?
        .into_dimensions()
        .map_err(image_err)
}

fn image_err(err: image::ImageError) -> LibraryError {
    LibraryError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
}

fn optional_u32(value: Option<i64>) -> Result<Option<u32>, LibraryError> {
    match value {
        None => Ok(None),
        Some(n) => u32::try_from(n)
            .map(Some)
            .map_err(|_| out_of_range("dimension", n)),
    }
}

fn optional_u64(value: Option<i64>) -> Result<Option<u64>, LibraryError> {
    match value {
        None => Ok(None),
        Some(n) => u64::try_from(n)
            .map(Some)
            .map_err(|_| out_of_range("duration", n)),
    }
}

fn out_of_range(what: &str, value: i64) -> LibraryError {
    LibraryError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("{what} {value} is out of range"),
    ))
}

/// Decodes `source`, fits it in [`THUMB_BOX`] without enlarging it, and writes a PNG to `dest`.
/// The file appears whole or not at all.
fn write_image_thumbnail(source: &Path, dest: &Path) -> Result<(), LibraryError> {
    let mut reader = image::ImageReader::open(source)
        .map_err(LibraryError::Io)?
        .with_guessed_format()
        .map_err(LibraryError::Io)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let picture = reader.decode().map_err(image_err)?;
    let picture = if picture.width() > THUMB_BOX.0 || picture.height() > THUMB_BOX.1 {
        picture.thumbnail(THUMB_BOX.0, THUMB_BOX.1)
    } else {
        picture
    };
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(LibraryError::Io)?;
    }
    // Two threads may make the same thumbnail: each writes its own file, the last rename wins.
    static PARTIAL: AtomicU64 = AtomicU64::new(0);
    let turn = PARTIAL.fetch_add(1, Ordering::Relaxed);
    let partial = dest.with_extension(format!("{turn}.part"));
    picture
        .to_rgba8()
        .save_with_format(&partial, image::ImageFormat::Png)
        .map_err(image_err)?;
    std::fs::rename(&partial, dest).map_err(LibraryError::Io)
}
