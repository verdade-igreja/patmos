//! "Cópia de segurança": one file, a zip, with the database and the media folder.
//!
//! Keys and paired phones never go in it. A restore is written beside the library first and
//! takes its place when Patmos next opens, so a cut file or a cancel changes nothing.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::{Library, LibraryError};

/// The database's name inside the file, whatever it is called on disk.
const DATABASE: &str = "patmos.db";
const MEDIA: &str = "media";
/// A staged restore, waiting for the next start.
const PENDING: &str = "restore-pending";
/// A restore still being written; a crash or a cancel leaves only this.
const STAGING: &str = "restore-staging";
/// Settings that hold a password or an access key.
const SECRETS: [&str; 2] = ["emet_token", "obs_password"];
const CHUNK: usize = 1 << 20;

#[derive(Debug)]
pub enum BackupError {
    Cancelled,
    /// Not a copy of a Patmos library, or a cut one.
    Damaged,
    /// Made by a newer Patmos.
    Newer,
    Io(io::Error),
    Database(rusqlite::Error),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => f.write_str("cancelled"),
            Self::Damaged => f.write_str("the file is not a whole copy of a library"),
            Self::Newer => f.write_str("the copy was made by a newer version"),
            Self::Io(err) => err.fmt(f),
            Self::Database(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for BackupError {}

impl From<io::Error> for BackupError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<rusqlite::Error> for BackupError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err)
    }
}

/// Bytes done and in all. Returning `false` cancels.
pub type Progress<'a> = &'a mut dyn FnMut(u64, u64) -> bool;

impl Library {
    /// Writes a consistent copy of the database to `to`, which must not exist, without keys or
    /// paired phones.
    pub fn snapshot(&self, to: &Path) -> Result<(), BackupError> {
        let target = to.to_str().ok_or(BackupError::Damaged)?;
        self.conn.execute("VACUUM INTO ?1", [target])?;
        let copy = Connection::open(to)?;
        forget_secrets(&copy)?;
        // The deleted rows leave no trace in the free pages.
        copy.execute_batch("VACUUM")?;
        Ok(())
    }
}

fn forget_secrets(database: &Connection) -> Result<(), rusqlite::Error> {
    for key in SECRETS {
        database.execute("DELETE FROM settings WHERE key = ?1", [key])?;
    }
    database.execute("DELETE FROM remotes", [])?;
    Ok(())
}

/// Every file under `dir`, as (its path, its name inside the copy).
fn files_under(dir: &Path, name: &str, into: &mut Vec<(PathBuf, String)>) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    for entry in entries {
        let entry = entry?;
        let inside = format!("{name}/{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            files_under(&entry.path(), &inside, into)?;
        } else if kind.is_file() {
            into.push((entry.path(), inside));
        }
    }
    Ok(())
}

fn copy_watched(
    from: &mut dyn Read,
    to: &mut dyn Write,
    done: &mut u64,
    total: u64,
    progress: Progress<'_>,
) -> Result<(), BackupError> {
    let mut chunk = vec![0; CHUNK];
    loop {
        // A short read of a cut or altered file fails here.
        let read = from.read(&mut chunk)?;
        if read == 0 {
            return Ok(());
        }
        to.write_all(&chunk[..read])?;
        *done += read as u64;
        if !progress(*done, total) {
            return Err(BackupError::Cancelled);
        }
    }
}

/// Writes `database` (from [`Library::snapshot`]) and the files of `media` to `to`. The file is
/// written under another name and renamed when whole.
pub fn write_backup(
    database: &Path,
    media: &Path,
    to: &Path,
    progress: Progress<'_>,
) -> Result<(), BackupError> {
    let mut files = vec![(database.to_path_buf(), DATABASE.to_owned())];
    files_under(media, MEDIA, &mut files)?;
    let total = files
        .iter()
        .map(|(path, _)| fs::metadata(path).map(|meta| meta.len()))
        .sum::<io::Result<u64>>()?;
    let mut part = to.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let written = (|| {
        let mut zip = ZipWriter::new(File::create(&part)?);
        let mut done = 0;
        for (path, name) in &files {
            // Photos and videos are compressed already.
            let method = if name == DATABASE {
                CompressionMethod::Deflated
            } else {
                CompressionMethod::Stored
            };
            let options = SimpleFileOptions::default()
                .compression_method(method)
                .large_file(true);
            zip.start_file(name.as_str(), options)
                .map_err(io::Error::other)?;
            copy_watched(&mut File::open(path)?, &mut zip, &mut done, total, progress)?;
        }
        zip.finish().map_err(io::Error::other)?.sync_all()?;
        fs::rename(&part, to)?;
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written
}

/// Reads the copy at `from` into the library's folder `dir`, checked and whole, for
/// [`apply_pending_restore`] to put in place. The library is not touched.
pub fn stage_restore(from: &Path, dir: &Path, progress: Progress<'_>) -> Result<(), BackupError> {
    let staging = dir.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    let staged = unpack(from, &staging, progress).and_then(|()| {
        let pending = dir.join(PENDING);
        let _ = fs::remove_dir_all(&pending);
        fs::rename(&staging, pending)?;
        Ok(())
    });
    if staged.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    staged
}

fn unpack(from: &Path, into: &Path, progress: Progress<'_>) -> Result<(), BackupError> {
    let mut zip = ZipArchive::new(File::open(from)?).map_err(|_| BackupError::Damaged)?;
    let mut total = 0;
    for at in 0..zip.len() {
        total += zip
            .by_index_raw(at)
            .map_err(|_| BackupError::Damaged)?
            .size();
    }
    fs::create_dir_all(into.join(MEDIA))?;
    let mut done = 0;
    for at in 0..zip.len() {
        let mut entry = zip.by_index(at).map_err(|_| BackupError::Damaged)?;
        // Nothing may land outside the folder.
        let name = entry
            .enclosed_name()
            .filter(|name| name == Path::new(DATABASE) || name.starts_with(MEDIA))
            .ok_or(BackupError::Damaged)?;
        let target = into.join(name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = File::create(target)?;
        copy_watched(&mut entry, &mut file, &mut done, total, progress).map_err(
            |err| match err {
                BackupError::Io(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                    ) || err.to_string().contains("checksum") =>
                {
                    BackupError::Damaged
                }
                other => other,
            },
        )?;
        file.sync_all()?;
    }
    check_database(&into.join(DATABASE))
}

fn check_database(path: &Path) -> Result<(), BackupError> {
    if !path.is_file() {
        return Err(BackupError::Damaged);
    }
    let database = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|_| BackupError::Damaged)?;
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| BackupError::Damaged)?;
    if version > crate::schema_version() {
        return Err(BackupError::Newer);
    }
    let whole: String = database
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|_| BackupError::Damaged)?;
    if whole != "ok" || version == 0 {
        return Err(BackupError::Damaged);
    }
    // A file from elsewhere brings no keys either.
    forget_secrets(&database).map_err(|_| BackupError::Damaged)
}

/// Puts a staged restore in place of the library at `database`. Call before opening it. The
/// library that was there is moved to a folder beside it, named with `stamp`, and returned.
pub fn apply_pending_restore(database: &Path, stamp: &str) -> io::Result<Option<PathBuf>> {
    let Some(dir) = database.parent() else {
        return Ok(None);
    };
    let pending = dir.join(PENDING);
    if !pending.join(DATABASE).is_file() {
        return Ok(None);
    }
    // A Patmos that is already open keeps its library: the restore waits for the next start.
    if database.exists() && matches!(Library::open(database), Err(LibraryError::Locked)) {
        return Ok(None);
    }
    let kept = (1..)
        .map(|n| match n {
            1 => dir.join(format!("before-restore-{stamp}")),
            n => dir.join(format!("before-restore-{stamp}-{n}")),
        })
        .find(|path| !path.exists())
        .unwrap_or_else(|| dir.join("before-restore"));
    fs::create_dir_all(&kept)?;
    for suffix in ["", "-wal", "-shm"] {
        let mut name = database.as_os_str().to_owned();
        name.push(suffix);
        let from = PathBuf::from(name);
        if let Some(file) = from.file_name().filter(|_| from.exists()) {
            fs::rename(&from, kept.join(file))?;
        }
    }
    let media = dir.join(MEDIA);
    if media.exists() {
        fs::rename(&media, kept.join(MEDIA))?;
    }
    if pending.join(MEDIA).exists() {
        fs::rename(pending.join(MEDIA), media)?;
    }
    // Last: while this file is here the restore is still to do, and a second try finishes it.
    fs::rename(pending.join(DATABASE), database)?;
    let _ = fs::remove_dir_all(pending);
    Ok(Some(kept))
}

#[cfg(test)]
mod tests {
    use patmos_core::Song;

    use super::*;

    fn all(_: u64, _: u64) -> bool {
        true
    }

    fn library(dir: &Path) -> Library {
        Library::open(&dir.join(DATABASE)).expect("open")
    }

    /// A library with a song, a run order, a photo and every secret, copied to a file.
    fn copied(dir: &Path) -> PathBuf {
        let mut from = library(&dir.join("one"));
        let song = from
            .add_song(&Song::from_pasted("Casa aberta", "Uma linha\noutra linha"))
            .expect("song");
        let event = from.create_event("2026-12-31", "Culto").expect("event");
        from.add_item(event, song).expect("item");
        let photo = dir.join("foto.png");
        image::RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3]))
            .save(&photo)
            .expect("png");
        from.import_media(&photo).expect("media");
        from.set_setting("emet_token", "chave-secreta-emet")
            .expect("token");
        from.set_setting("obs_password", "senha-secreta-obs")
            .expect("password");
        from.add_remote("Celular", "hash-do-celular")
            .expect("remote");
        let snapshot = dir.join("snapshot.db");
        from.snapshot(&snapshot).expect("snapshot");
        let file = dir.join("copia.patmos");
        write_backup(&snapshot, &from.media_dir(), &file, &mut all).expect("write");
        file
    }

    #[test]
    fn a_copy_restored_in_an_empty_folder_is_the_same_library_without_keys() {
        let dir = tempfile::tempdir().expect("dir");
        let file = copied(dir.path());
        let bytes = fs::read(dir.path().join("snapshot.db")).expect("read");
        for secret in ["chave-secreta-emet", "senha-secreta-obs", "hash-do-celular"] {
            assert!(
                !bytes.windows(secret.len()).any(|w| w == secret.as_bytes()),
                "{secret}"
            );
        }
        let two = dir.path().join("two");
        fs::create_dir_all(&two).expect("two");
        stage_restore(&file, &two, &mut all).expect("stage");
        let kept = apply_pending_restore(&two.join(DATABASE), "x").expect("apply");
        assert!(kept.is_some());
        let restored = library(&two);
        // The first library was dropped with `copied`, so it opens again.
        let one = library(&dir.path().join("one"));
        assert_eq!(
            restored.summaries().expect("songs"),
            one.summaries().expect("songs")
        );
        let events = one.events().expect("events");
        assert_eq!(restored.events().expect("events"), events);
        for event in &events {
            assert_eq!(
                restored.run_order(event.id).expect("items"),
                one.run_order(event.id).expect("items")
            );
        }
        let media = restored.media().expect("media");
        assert_eq!(media.len(), 1);
        assert!(media[0].path.is_file() && media[0].path.starts_with(&two));
        assert_eq!(restored.setting("obs_password").expect("setting"), None);
        assert!(restored.remotes().expect("remotes").is_empty());
        assert_eq!(
            apply_pending_restore(&two.join(DATABASE), "y").expect("none"),
            None
        );
    }

    #[test]
    fn a_cut_or_foreign_file_and_a_cancel_change_nothing() {
        let dir = tempfile::tempdir().expect("dir");
        let file = copied(dir.path());
        let bytes = fs::read(&file).expect("read");
        let two = dir.path().join("two");
        fs::create_dir_all(&two).expect("two");
        let cut = dir.path().join("cut");
        for bad in [&bytes[..bytes.len() / 2], &b"not a copy"[..]] {
            fs::write(&cut, bad).expect("write");
            assert!(matches!(
                stage_restore(&cut, &two, &mut all),
                Err(BackupError::Damaged)
            ));
        }
        assert!(matches!(
            stage_restore(&file, &two, &mut |_, _| false),
            Err(BackupError::Cancelled)
        ));
        assert_eq!(fs::read_dir(&two).expect("two").count(), 0);
        let again = dir.path().join("again.patmos");
        assert!(matches!(
            write_backup(
                &dir.path().join("snapshot.db"),
                &dir.path().join("one").join(MEDIA),
                &again,
                &mut |_, _| false
            ),
            Err(BackupError::Cancelled)
        ));
        assert!(!again.exists());
        assert!(!dir.path().join("again.patmos.part").exists());
    }
}
