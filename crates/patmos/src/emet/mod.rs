//! Read songs and lyrics from Emet and store them in the library.
//!
//! Patmos only sends GET. A lyric that is not here yet is added. One that Emet
//! has changed since the last download replaces the Original version. Any other
//! version the operator made stays.

mod client;
mod token;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use patmos_core::Song;
use patmos_library::{Library, LibraryError, MediaId, SongId};

pub(crate) use client::{Client, Error, Whoami};
pub(crate) use token::TokenStore;

/// One song as Emet sent it. Empty lyrics are allowed: the title still lands
/// on the roteiro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lyric {
    pub title: String,
    pub artist: String,
    pub lyrics: String,
    pub link: String,
    pub updated_at: String,
}

/// One image or video prepared for a service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MediaFile {
    pub variant_id: String,
    pub name: String,
    pub file_name: String,
}

/// One nearby service and its songs, in running order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Service {
    pub id: String,
    pub name: String,
    pub starts_at: String,
    pub songs: Vec<Lyric>,
}

/// What one lyric did to the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Added(SongId),
    Updated(SongId),
    Unchanged(SongId),
}

/// How a batch of lyrics landed. `ids` keeps the order, and skips a lyric that
/// could not be stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SyncReport {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub failed: usize,
    pub ids: Vec<SongId>,
}

static TEMP: AtomicU64 = AtomicU64::new(0);

const STAMP: &str = "emet_updated";
const LINK: &str = "emet_link";

/// Locks the library for one step. A panic elsewhere does not stop a download.
fn lock(library: &Mutex<Library>) -> MutexGuard<'_, Library> {
    library
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Stores each lyric. It runs on the download's worker and locks the library for one
/// lyric at a time, so the window and the projector keep drawing between them. A library
/// failure stops the batch; one bad lyric does not.
pub(crate) fn sync_lyrics(
    library: &Mutex<Library>,
    lyrics: &[Lyric],
) -> Result<SyncReport, LibraryError> {
    let mut report = SyncReport {
        added: 0,
        updated: 0,
        unchanged: 0,
        failed: 0,
        ids: Vec::new(),
    };
    for lyric in lyrics {
        let Some(incoming) = prepare(lyric) else {
            report.failed += 1;
            continue;
        };
        match store_one(&mut lock(library), incoming)? {
            Change::Added(id) => {
                report.added += 1;
                report.ids.push(id);
            }
            Change::Updated(id) => {
                report.updated += 1;
                report.ids.push(id);
            }
            Change::Unchanged(id) => {
                report.unchanged += 1;
                report.ids.push(id);
            }
        }
    }
    Ok(report)
}

fn store_one(library: &mut Library, incoming: Song) -> Result<Change, LibraryError> {
    let Some(id) = library.find_song(&incoming.title, &incoming.artist)? else {
        let id = library.add_song(&incoming)?;
        return Ok(Change::Added(id));
    };
    let existing = library.get_song(id)?;
    if !should_replace(&existing, &incoming) {
        return Ok(Change::Unchanged(id));
    }
    let mut song = incoming;
    song.slide_rule = existing.slide_rule;
    song.key = existing.key.clone();
    song.extra = kept_headers(&existing, &song.extra);
    library.update_song(id, &song, false)?;
    Ok(Change::Updated(id))
}

/// A newer stamp replaces the lyric, the Emet link and the Emet stamp.
/// Any other header, such as the moment, stays.
fn kept_headers(existing: &Song, incoming: &[(String, String)]) -> Vec<(String, String)> {
    let mut extra: Vec<_> = existing
        .extra
        .iter()
        .filter(|(key, _)| key != STAMP && key != LINK)
        .cloned()
        .collect();
    extra.extend(incoming.iter().cloned());
    extra
}

/// One screen file Emet sent, not yet stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Downloaded {
    pub name: String,
    pub file_name: String,
    pub bytes: Vec<u8>,
}

/// How a batch of screen files landed in the media folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MediaReport {
    pub added: usize,
    pub unchanged: usize,
    pub failed: usize,
}

/// Puts screen files in the media folder one at a time, as they download, so a batch of
/// videos is never all in memory. The same bytes are kept once. A type Patmos cannot store
/// counts as failed and does not stop the batch. The scratch folder goes when this does.
pub(crate) struct MediaStore {
    dir: PathBuf,
    known: HashSet<MediaId>,
    count: usize,
    pub report: MediaReport,
}

impl MediaStore {
    pub(crate) fn new(library: &Mutex<Library>) -> Result<Self, LibraryError> {
        let known = lock(library)
            .media()?
            .into_iter()
            .map(|row| row.id)
            .collect();
        let n = TEMP.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("patmos-emet-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(LibraryError::Io)?;
        Ok(Self {
            dir,
            known,
            count: 0,
            report: MediaReport {
                added: 0,
                unchanged: 0,
                failed: 0,
            },
        })
    }

    /// A file that could not be downloaded or stored.
    pub(crate) fn fail(&mut self) {
        self.report.failed += 1;
    }

    /// Writes the file to the scratch folder without the lock, then imports it, which
    /// locks the library only for its short steps.
    pub(crate) fn store(
        &mut self,
        library: &Mutex<Library>,
        file: &Downloaded,
    ) -> Result<(), LibraryError> {
        let Some(stored) = stored_name(&file.name, &file.file_name) else {
            self.fail();
            return Ok(());
        };
        let folder = self.dir.join(self.count.to_string());
        self.count += 1;
        let path = folder.join(&stored);
        if std::fs::create_dir_all(&folder).is_err() || std::fs::write(&path, &file.bytes).is_err()
        {
            self.fail();
            return Ok(());
        }
        let imported = Library::import_media_shared(library, &path);
        let _ = std::fs::remove_file(&path);
        match imported {
            Ok(id) => {
                if self.known.insert(id) {
                    self.report.added += 1;
                } else {
                    self.report.unchanged += 1;
                }
                Ok(())
            }
            Err(LibraryError::UnsupportedMedia) => {
                self.fail();
                Ok(())
            }
            // image_size reports a file it cannot decode as invalid data. That one file
            // is skipped; a later file in the batch is still stored.
            Err(LibraryError::Io(err)) if err.kind() == std::io::ErrorKind::InvalidData => {
                self.fail();
                Ok(())
            }
            Err(err) => Err(err),
        }
    }
}

impl Drop for MediaStore {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Names Windows keeps for devices. A file with one as its stem cannot be written there.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// `name` plus the extension of `file_name`. The extension decides the kind. The name is
/// made safe for every system Patmos runs on, Windows included.
fn stored_name(name: &str, file_name: &str) -> Option<String> {
    let ext = std::path::Path::new(file_name).extension()?.to_str()?;
    if ext.len() > 8 || !ext.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return None;
    }
    let fallback = std::path::Path::new(file_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("")
        .trim();
    let stem = if name.trim().is_empty() {
        fallback
    } else {
        name.trim()
    };
    let stem: String = stem
        .chars()
        .map(|ch| match ch {
            '/' | '\\' | ':' | '"' | '<' | '>' | '|' | '?' | '*' => '_',
            other if other.is_control() => '_',
            other => other,
        })
        .collect();
    let stem = stem.trim().trim_matches('.').trim();
    if stem.is_empty() || stem.chars().count() > 180 {
        return None;
    }
    let device = stem.split('.').next().unwrap_or(stem).trim();
    let prefix = if RESERVED
        .iter()
        .any(|word| word.eq_ignore_ascii_case(device))
    {
        "_"
    } else {
        ""
    };
    Some(format!("{prefix}{stem}.{}", ext.to_ascii_lowercase()))
}

/// Songs in `incoming` whose id is not already in `present`, in that order.
/// A repeated id is kept once.
pub(crate) fn ids_to_append(present: &[SongId], incoming: &[SongId]) -> Vec<SongId> {
    let mut seen: std::collections::HashSet<SongId> = present.iter().copied().collect();
    let mut out = Vec::new();
    for id in incoming {
        if seen.insert(*id) {
            out.push(*id);
        }
    }
    out
}

fn prepare(lyric: &Lyric) -> Option<Song> {
    let title = lyric.title.trim();
    let stamp = lyric.updated_at.trim();
    if title.is_empty() || DateTime::parse_from_rfc3339(stamp).is_err() {
        return None;
    }
    let mut song = Song::from_pasted(title, &lyric.lyrics);
    song.artist = lyric.artist.trim().to_owned();
    let link = lyric.link.trim();
    if !link.is_empty() && !link.contains(['\n', '\r']) {
        song.extra.push((LINK.to_owned(), link.to_owned()));
    }
    song.extra.push((STAMP.to_owned(), stamp.to_owned()));
    song.validate().ok()?;
    Some(song)
}

/// A newer Emet stamp replaces Original. With no stamp, only a different lyric does.
fn should_replace(existing: &Song, incoming: &Song) -> bool {
    let Some(stored) = extra(existing, STAMP).and_then(parse_stamp) else {
        return !same_lyrics(existing, incoming);
    };
    let Some(next) = extra(incoming, STAMP).and_then(parse_stamp) else {
        return false;
    };
    next > stored
}

fn same_lyrics(existing: &Song, incoming: &Song) -> bool {
    existing.title == incoming.title
        && existing.artist == incoming.artist
        && lyric_text(existing) == lyric_text(incoming)
}

fn lyric_text(song: &Song) -> String {
    song.sections
        .iter()
        .map(|section| section.lines.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn extra<'a>(song: &'a Song, name: &str) -> Option<&'a str> {
    song.extra
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn parse_stamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|stamp| stamp.with_timezone(&Utc))
}

/// A 1×1 PNG, for the store tests.
#[cfg(test)]
pub(crate) const SAMPLE_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xB5, 0x1C, 0x0C,
    0x02, 0x00, 0x00, 0x00, 0x0B, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0x64, 0xF8, 0x0F, 0x00,
    0x01, 0x05, 0x01, 0x01, 0x27, 0x18, 0xE3, 0x66, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44,
    0xAE, 0x42, 0x60, 0x82,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lyric(title: &str, text: &str, stamp: &str) -> Lyric {
        Lyric {
            title: title.to_owned(),
            artist: "Adhemar".to_owned(),
            lyrics: text.to_owned(),
            link: "https://letra.example".to_owned(),
            updated_at: stamp.to_owned(),
        }
    }

    fn library() -> Mutex<Library> {
        Mutex::new(Library::open_in_memory().expect("library"))
    }

    fn store_files(library: &Mutex<Library>, files: &[Downloaded]) -> MediaReport {
        let mut store = MediaStore::new(library).expect("store");
        for file in files {
            store.store(library, file).expect("stored");
        }
        store.report
    }

    #[test]
    fn a_missing_lyric_is_added_and_an_older_one_stays() {
        let library = library();
        let first = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(first.added, 1);
        let stored = lock(&library).get_song(first.ids[0]).expect("song");
        assert_eq!(lyric_text(&stored), "antiga");
        assert_eq!(extra(&stored, LINK), Some("https://letra.example"));

        let again = sync_lyrics(
            &library,
            &[lyric("grande e o senhor", "nova", "2026-11-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(again.unchanged, 1);
        assert_eq!(again.ids, first.ids);
        assert_eq!(
            lyric_text(&lock(&library).get_song(first.ids[0]).expect("song")),
            "antiga"
        );
    }

    #[test]
    fn a_newer_stamp_replaces_original_and_keeps_another_version() {
        let library = library();
        let added = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        let id = added.ids[0];
        let mut local = Song::from_pasted("Grande é o Senhor", "ensaio");
        local.artist = "Adhemar".to_owned();
        let version = lock(&library)
            .create_version(id, "Ensaio", &local)
            .expect("version");

        let updated = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "nova", "2026-12-10T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(updated.updated, 1);
        assert_eq!(
            lyric_text(&lock(&library).get_song(id).expect("original")),
            "nova"
        );
        assert_eq!(
            lyric_text(
                &lock(&library)
                    .get_song_at(id, Some(version))
                    .expect("ensaio")
            ),
            "ensaio"
        );
    }

    #[test]
    fn a_newer_stamp_keeps_a_header_that_is_not_emets_and_replaces_the_link() {
        let library = library();
        let added = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        let id = added.ids[0];
        let mut stored = lock(&library).get_song(id).expect("song");
        stored
            .extra
            .push(("moment".to_owned(), "Celebração".to_owned()));
        lock(&library)
            .update_song(id, &stored, false)
            .expect("header");

        let mut newer = lyric("Grande é o Senhor", "nova", "2026-12-10T12:00:00Z");
        newer.link.clear();
        sync_lyrics(&library, &[newer]).expect("sync");
        let song = lock(&library).get_song(id).expect("song");
        assert_eq!(lyric_text(&song), "nova");
        assert_eq!(extra(&song, "moment"), Some("Celebração"));
        assert!(extra(&song, LINK).is_none());
        assert!(extra(&song, STAMP).is_some());
    }

    #[test]
    fn without_a_stamp_a_different_lyric_is_taken_and_the_same_one_is_left() {
        let library = library();
        let mut pasted = Song::from_pasted("Grande é o Senhor", "antiga");
        pasted.artist = "Adhemar".to_owned();
        let id = lock(&library).add_song(&pasted).expect("add");

        let same = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(same.unchanged, 1);
        assert!(extra(&lock(&library).get_song(id).expect("song"), STAMP).is_none());

        let changed = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", "nova", "2026-12-02T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(changed.updated, 1);
        assert_eq!(
            lyric_text(&lock(&library).get_song(id).expect("song")),
            "nova"
        );
    }

    #[test]
    fn an_empty_lyric_is_stored_and_a_blank_title_is_skipped() {
        let library = library();
        let report = sync_lyrics(
            &library,
            &[
                lyric("Sem letra", "", "2026-12-01T12:00:00Z"),
                lyric("  ", "texto", "2026-12-01T12:00:00Z"),
                lyric("Ruim", "texto", "ontem"),
            ],
        )
        .expect("sync");
        assert_eq!(report.added, 1);
        assert_eq!(report.failed, 2);
        assert!(
            !lock(&library)
                .get_song(report.ids[0])
                .expect("song")
                .has_lyrics()
        );
    }

    #[test]
    fn append_keeps_songs_already_on_the_plan_and_the_service_order() {
        let present = [SongId(2), SongId(9)];
        let incoming = [SongId(1), SongId(2), SongId(3), SongId(1)];
        assert_eq!(
            ids_to_append(&present, &incoming),
            vec![SongId(1), SongId(3)]
        );
    }

    #[test]
    fn a_screen_file_is_stored_once_and_a_document_is_skipped() {
        let library = library();
        let file = Downloaded {
            name: "Dízimos".to_owned(),
            file_name: "final.PNG".to_owned(),
            bytes: super::SAMPLE_PNG.to_vec(),
        };
        let first = store_files(&library, std::slice::from_ref(&file));
        assert_eq!(first.added, 1);
        assert_eq!(
            lock(&library).media().expect("media")[0].name,
            "Dízimos.png"
        );
        let again = store_files(&library, &[file]);
        assert_eq!(again.unchanged, 1);
        assert_eq!(lock(&library).media().expect("media").len(), 1);
        let skipped = store_files(
            &library,
            &[Downloaded {
                name: "Roteiro".to_owned(),
                file_name: "roteiro.pdf".to_owned(),
                bytes: b"%PDF".to_vec(),
            }],
        );
        assert_eq!(skipped.failed, 1);
        assert_eq!(lock(&library).media().expect("media").len(), 1);
    }

    #[test]
    fn a_file_that_is_not_an_image_is_skipped_and_the_next_one_is_stored() {
        let library = library();
        let mut store = MediaStore::new(&library).expect("store");
        store
            .store(
                &library,
                &Downloaded {
                    name: "Ruim".to_owned(),
                    file_name: "ruim.png".to_owned(),
                    bytes: b"not a png".to_vec(),
                },
            )
            .expect("skipped");
        store
            .store(
                &library,
                &Downloaded {
                    name: "Boa".to_owned(),
                    file_name: "boa.png".to_owned(),
                    bytes: SAMPLE_PNG.to_vec(),
                },
            )
            .expect("stored");
        assert_eq!(store.report.failed, 1);
        assert_eq!(store.report.added, 1);
        assert_eq!(lock(&library).media().expect("media").len(), 1);
    }

    #[test]
    fn a_stored_name_is_safe_on_windows() {
        assert_eq!(
            stored_name("Avisos? <hoje>|*", "a.png").as_deref(),
            Some("Avisos_ _hoje___.png")
        );
        assert_eq!(stored_name("con", "a.mp4").as_deref(), Some("_con.mp4"));
        assert_eq!(
            stored_name("Nul.final", "a.jpg").as_deref(),
            Some("_Nul.final.jpg")
        );
        assert_eq!(
            stored_name("Consagração", "a.jpg").as_deref(),
            Some("Consagração.jpg")
        );
        assert_eq!(
            stored_name("", "abertura.MOV").as_deref(),
            Some("abertura.mov")
        );
        assert_eq!(stored_name("Sem tipo", "roteiro"), None);
    }
}
