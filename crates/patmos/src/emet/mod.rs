//! Read songs and lyrics from Emet and store them in the library.
//!
//! Patmos only sends GET. A lyric that is not here yet is added. One that Emet
//! has changed since the last download replaces the Original version, unless the
//! song was changed here: then the Patmos text stays and Emet's text is stored as
//! a version named "Emet". Any other version the operator made stays.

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Added(SongId),
    Updated(SongId),
    Unchanged(SongId),
    /// Both sides changed. The Patmos text stays; Emet's text is a version.
    Kept(SongId, String),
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
    /// Songs whose wall text was replaced. A live song is rebuilt only from this list.
    pub replaced: Vec<SongId>,
    /// Titles of songs changed here and in Emet. The Patmos text stayed.
    pub kept: Vec<String>,
}

static TEMP: AtomicU64 = AtomicU64::new(0);

const STAMP: &str = "emet_updated";
const LINK: &str = "emet_link";
/// Fingerprint of the title, artist, lyrics and arrangement Emet last sent.
const SENT: &str = "emet_sent";
const EMET_VERSION: &str = "Emet";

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
        replaced: Vec::new(),
        kept: Vec::new(),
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
                report.replaced.push(id);
            }
            Change::Unchanged(id) => {
                report.unchanged += 1;
                report.ids.push(id);
            }
            Change::Kept(id, title) => {
                report.unchanged += 1;
                report.ids.push(id);
                report.kept.push(title);
            }
        }
    }
    Ok(report)
}

/// What a lyric would do to the library, without doing it.
pub(crate) enum Effect {
    New,
    Same(SongId),
    /// Emet's text replaces the stored one.
    Changed(SongId),
    /// Both sides changed, so the Patmos text stays.
    Both(SongId),
}

/// `None` for a lyric that cannot be stored.
pub(crate) fn effect_of(library: &Library, lyric: &Lyric) -> Result<Option<Effect>, LibraryError> {
    match prepare(lyric) {
        Some(incoming) => Ok(Some(classify(library, &incoming)?)),
        None => Ok(None),
    }
}

fn classify(library: &Library, incoming: &Song) -> Result<Effect, LibraryError> {
    let Some(id) = library.find_song(&incoming.title, &incoming.artist)? else {
        return Ok(Effect::New);
    };
    let existing = library.get_song(id)?;
    if !emet_changed(&existing, incoming) {
        return Ok(Effect::Same(id));
    }
    let unsynced = song_unsynced(library, id)?;
    Ok(if changed_here(&existing, incoming, unsynced) {
        Effect::Both(id)
    } else {
        Effect::Changed(id)
    })
}

fn store_one(library: &mut Library, incoming: Song) -> Result<Change, LibraryError> {
    match classify(library, &incoming)? {
        Effect::New => Ok(Change::Added(library.add_song(&incoming)?)),
        Effect::Same(id) => Ok(Change::Unchanged(id)),
        Effect::Both(id) => {
            let existing = library.get_song(id)?;
            let unsynced = song_unsynced(library, id)?;
            keep_local(library, id, &existing, &incoming, unsynced)?;
            Ok(Change::Kept(id, existing.title))
        }
        Effect::Changed(id) => {
            let existing = library.get_song(id)?;
            let mut song = incoming;
            song.slide_rule = existing.slide_rule;
            song.key = existing.key.clone();
            song.extra = kept_headers(&existing, &song.extra);
            library.update_song(id, &song, false)?;
            Ok(Change::Updated(id))
        }
    }
}

fn song_unsynced(library: &Library, id: SongId) -> Result<bool, LibraryError> {
    library.song_unsynced(id)
}

/// The Patmos text stays. Emet's stamp, link and sent mark move forward, and
/// Emet's text is stored as the version named "Emet".
fn keep_local(
    library: &mut Library,
    id: SongId,
    existing: &Song,
    incoming: &Song,
    unsynced: bool,
) -> Result<(), LibraryError> {
    let previous = extra(existing, SENT).map(str::to_owned);
    let mut kept = existing.clone();
    kept.extra = kept_headers(existing, &incoming.extra);
    library.update_song(id, &kept, unsynced)?;
    store_emet_version(library, id, incoming, previous.as_deref(), unsynced)
}

fn store_emet_version(
    library: &mut Library,
    id: SongId,
    incoming: &Song,
    previous_sent: Option<&str>,
    unsynced: bool,
) -> Result<(), LibraryError> {
    let versions = library.versions(id)?;
    if let Some(previous) = previous_sent {
        for version in &versions {
            if !emet_version_name(&version.name) {
                continue;
            }
            let stored = library.get_song_at(id, Some(version.id))?;
            if sent_mark(&stored) == previous {
                return library.update_version(version.id, incoming, unsynced);
            }
        }
    }
    let name = free_emet_name(&versions);
    library.create_version(id, &name, incoming)?;
    Ok(())
}

pub(crate) fn emet_version_name(name: &str) -> bool {
    name == EMET_VERSION
        || name
            .strip_prefix("Emet ")
            .is_some_and(|rest| rest.parse::<u32>().is_ok())
}

fn free_emet_name(versions: &[patmos_library::SongVersion]) -> String {
    if !versions.iter().any(|row| row.name == EMET_VERSION) {
        return EMET_VERSION.to_owned();
    }
    let mut n = 2;
    loop {
        let name = format!("Emet {n}");
        if !versions.iter().any(|row| row.name == name) {
            return name;
        }
        n += 1;
    }
}

/// A newer stamp replaces the lyric, the Emet link, the Emet stamp and the sent mark.
/// Any other header, such as the moment, stays.
fn kept_headers(existing: &Song, incoming: &[(String, String)]) -> Vec<(String, String)> {
    let mut extra: Vec<_> = existing
        .extra
        .iter()
        .filter(|(key, _)| key != STAMP && key != LINK && key != SENT)
        .cloned()
        .collect();
    extra.extend(incoming.iter().cloned());
    extra
}

/// True when this song was edited in Patmos after Emet last sent it.
///
/// Songs stored before the sent mark count as changed here only with evidence:
/// "não enviado", or an arrangement that is not the one Emet's text gives.
fn changed_here(existing: &Song, incoming: &Song, unsynced: bool) -> bool {
    if let Some(mark) = extra(existing, SENT) {
        return mark != sent_mark(existing);
    }
    unsynced || (existing.arrangement != incoming.arrangement && !plain_arrangement(existing))
}

/// Every section once, in order. That is the arrangement Emet's text gives an untouched song.
fn plain_arrangement(song: &Song) -> bool {
    song.arrangement.len() == song.sections.len()
        && song
            .arrangement
            .iter()
            .enumerate()
            .all(|(index, step)| *step == patmos_core::Step::Section(index))
}

fn sent_mark(song: &Song) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    feed(song.title.as_bytes());
    feed(&[0]);
    feed(song.artist.as_bytes());
    feed(&[0]);
    feed(lyric_text(song).as_bytes());
    for step in &song.arrangement {
        match step {
            patmos_core::Step::Section(index) => {
                feed(&[1]);
                feed(&index.to_le_bytes());
            }
            patmos_core::Step::Instrumental => feed(&[2]),
        }
    }
    format!("{hash:016x}")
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
    let mark = sent_mark(&song);
    song.extra.push((SENT.to_owned(), mark));
    song.validate().ok()?;
    Some(song)
}

/// Emet changed this song since the last download.
///
/// A newer stamp is required when one is stored. When the last send was marked,
/// a stamp bump with the same lyrics and arrangement is not a change there.
fn emet_changed(existing: &Song, incoming: &Song) -> bool {
    if !should_replace(existing, incoming) {
        return false;
    }
    match extra(existing, SENT) {
        Some(mark) => mark != sent_mark(incoming),
        None => true,
    }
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

    fn two_stanzas() -> &'static str {
        "um\n\ndois"
    }

    fn song_of(library: &Mutex<Library>, id: SongId) -> Song {
        lock(library).get_song(id).expect("song")
    }

    fn unsynced_of(library: &Mutex<Library>, id: SongId) -> bool {
        lock(library)
            .summaries()
            .expect("summaries")
            .into_iter()
            .find(|row| row.id == id)
            .expect("song")
            .unsynced
    }

    fn version_named(library: &Mutex<Library>, id: SongId, name: &str) -> Option<Song> {
        let versions = lock(library).versions(id).expect("versions");
        let version = versions.into_iter().find(|row| row.name == name)?;
        Some(
            lock(library)
                .get_song_at(id, Some(version.id))
                .expect("version"),
        )
    }

    fn change_text(library: &Mutex<Library>, id: SongId, text: &str) {
        let mut song = song_of(library, id);
        song.sections[0].lines = vec![text.to_owned()];
        lock(library)
            .update_song(id, &song, true)
            .expect("local text");
    }

    fn change_arrangement(library: &Mutex<Library>, id: SongId) {
        let mut song = song_of(library, id);
        song.arrangement = vec![patmos_core::Step::Section(1), patmos_core::Step::Section(0)];
        let unsynced = unsynced_of(library, id);
        lock(library)
            .update_song(id, &song, unsynced)
            .expect("local arrangement");
    }

    fn drop_stamp(library: &Mutex<Library>, id: SongId) {
        let mut song = song_of(library, id);
        song.extra.retain(|(key, _)| key != STAMP);
        let unsynced = unsynced_of(library, id);
        lock(library)
            .update_song(id, &song, unsynced)
            .expect("drop stamp");
    }

    fn seed(stamp: Option<&str>) -> (Mutex<Library>, SongId) {
        let library = library();
        let stamp = stamp.unwrap_or("2026-12-01T12:00:00Z");
        let added = sync_lyrics(
            &library,
            &[lyric("Grande é o Senhor", two_stanzas(), stamp)],
        )
        .expect("sync");
        let id = added.ids[0];
        (library, id)
    }

    fn send(library: &Mutex<Library>, text: &str, stamp: &str) -> SyncReport {
        sync_lyrics(library, &[lyric("Grande é o Senhor", text, stamp)]).expect("sync")
    }

    #[test]
    fn text_and_arrangement_changed_only_here_stay_with_and_without_a_stamp() {
        for stamp in [true, false] {
            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            change_text(&library, id, "aqui");
            let newer = if stamp {
                "2026-12-10T12:00:00Z"
            } else {
                "2026-12-01T12:00:00Z"
            };
            let report = send(&library, two_stanzas(), newer);
            assert_eq!(
                lyric_text(&song_of(&library, id)),
                "aqui\n\ndois",
                "{stamp}"
            );
            assert!(version_named(&library, id, "Emet").is_none(), "{stamp}");
            assert_eq!(report.kept.len(), 0, "{stamp}");

            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            change_arrangement(&library, id);
            let before = song_of(&library, id).arrangement;
            send(&library, two_stanzas(), newer);
            assert_eq!(song_of(&library, id).arrangement, before, "{stamp}");
            assert!(version_named(&library, id, "Emet").is_none(), "{stamp}");
        }
    }

    #[test]
    fn text_and_arrangement_changed_only_there_update_with_and_without_a_stamp() {
        for stamp in [true, false] {
            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            let newer = if stamp {
                "2026-12-10T12:00:00Z"
            } else {
                "2026-12-01T12:00:00Z"
            };
            let report = send(&library, "nova\n\ndois", newer);
            assert_eq!(report.updated, 1, "{stamp}");
            assert_eq!(
                lyric_text(&song_of(&library, id)),
                "nova\n\ndois",
                "{stamp}"
            );
            assert!(version_named(&library, id, "Emet").is_none(), "{stamp}");

            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            let report = send(&library, "um\n\ndois\n\num", newer);
            if stamp {
                assert_eq!(report.updated, 1, "{stamp}");
                assert_eq!(
                    song_of(&library, id).arrangement,
                    vec![
                        patmos_core::Step::Section(0),
                        patmos_core::Step::Section(1),
                        patmos_core::Step::Section(0),
                    ],
                    "{stamp}"
                );
            } else {
                // Without a stamp only a different lyric is taken, as today.
                assert_eq!(
                    song_of(&library, id).arrangement,
                    vec![patmos_core::Step::Section(0), patmos_core::Step::Section(1),],
                    "{stamp}"
                );
            }
        }
    }

    #[test]
    fn text_and_arrangement_changed_on_both_sides_keep_patmos_and_store_emet() {
        for stamp in [true, false] {
            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            change_text(&library, id, "aqui");
            let newer = if stamp {
                "2026-12-10T12:00:00Z"
            } else {
                "2026-12-01T12:00:00Z"
            };
            let report = send(&library, "nova\n\ndois", newer);
            assert_eq!(
                lyric_text(&song_of(&library, id)),
                "aqui\n\ndois",
                "{stamp}"
            );
            assert_eq!(
                lyric_text(&version_named(&library, id, "Emet").expect("Emet")),
                "nova\n\ndois",
                "{stamp}"
            );
            assert_eq!(report.kept, vec!["Grande é o Senhor".to_owned()], "{stamp}");

            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            change_arrangement(&library, id);
            let local = song_of(&library, id).arrangement.clone();
            let report = send(&library, "um\n\ndois\n\num", newer);
            assert_eq!(song_of(&library, id).arrangement, local, "{stamp}");
            if stamp {
                assert_eq!(
                    version_named(&library, id, "Emet")
                        .expect("Emet")
                        .arrangement,
                    vec![
                        patmos_core::Step::Section(0),
                        patmos_core::Step::Section(1),
                        patmos_core::Step::Section(0),
                    ],
                    "{stamp}"
                );
                assert_eq!(report.kept, vec!["Grande é o Senhor".to_owned()], "{stamp}");
            }
        }
    }

    #[test]
    fn text_and_arrangement_changed_on_neither_side_stay_with_and_without_a_stamp() {
        for stamp in [true, false] {
            let (library, id) = seed(stamp.then_some("2026-12-01T12:00:00Z"));
            if !stamp {
                drop_stamp(&library, id);
            }
            let report = send(&library, two_stanzas(), "2026-12-01T12:00:00Z");
            assert_eq!(report.unchanged, 1, "{stamp}");
            assert_eq!(lyric_text(&song_of(&library, id)), "um\n\ndois", "{stamp}");
            assert_eq!(
                song_of(&library, id).arrangement,
                vec![patmos_core::Step::Section(0), patmos_core::Step::Section(1),],
                "{stamp}"
            );
            assert!(version_named(&library, id, "Emet").is_none(), "{stamp}");
        }
    }

    #[test]
    fn an_old_song_without_a_sent_mark_counts_as_changed_here_only_with_evidence() {
        let first = library();
        let added = sync_lyrics(
            &first,
            &[lyric(
                "Grande é o Senhor",
                two_stanzas(),
                "2026-12-01T12:00:00Z",
            )],
        )
        .expect("sync");
        let id = added.ids[0];
        let mut song = song_of(&first, id);
        song.extra.retain(|(key, _)| key != "emet_sent");
        lock(&first)
            .update_song(id, &song, false)
            .expect("old song");

        send(&first, "nova\n\ndois", "2026-12-10T12:00:00Z");
        assert_eq!(lyric_text(&song_of(&first, id)), "nova\n\ndois");
        assert!(version_named(&first, id, "Emet").is_none());

        let marked = library();
        let added = sync_lyrics(
            &marked,
            &[lyric(
                "Grande é o Senhor",
                two_stanzas(),
                "2026-12-01T12:00:00Z",
            )],
        )
        .expect("sync");
        let id = added.ids[0];
        change_text(&marked, id, "aqui");
        let mut song = song_of(&marked, id);
        song.extra.retain(|(key, _)| key != "emet_sent");
        lock(&marked)
            .update_song(id, &song, true)
            .expect("old unsynced");
        send(&marked, "nova\n\ndois", "2026-12-10T12:00:00Z");
        assert_eq!(lyric_text(&song_of(&marked, id)), "aqui\n\ndois");
        assert!(version_named(&marked, id, "Emet").is_some());

        let library = library();
        let added = sync_lyrics(
            &library,
            &[lyric(
                "Grande é o Senhor",
                two_stanzas(),
                "2026-12-01T12:00:00Z",
            )],
        )
        .expect("sync");
        let id = added.ids[0];
        change_arrangement(&library, id);
        let mut song = song_of(&library, id);
        song.extra.retain(|(key, _)| key != "emet_sent");
        lock(&library)
            .update_song(id, &song, false)
            .expect("old arrangement");
        send(&library, "nova\n\ndois", "2026-12-10T12:00:00Z");
        assert_eq!(
            song_of(&library, id).arrangement,
            vec![patmos_core::Step::Section(1), patmos_core::Step::Section(0),]
        );
        assert!(version_named(&library, id, "Emet").is_some());
    }

    #[test]
    fn an_edited_emet_version_is_kept_and_the_new_text_gets_a_free_name() {
        let (library, id) = seed(Some("2026-12-01T12:00:00Z"));
        change_text(&library, id, "aqui");
        send(&library, "nova\n\ndois", "2026-12-10T12:00:00Z");
        let emet = lock(&library)
            .versions(id)
            .expect("versions")
            .into_iter()
            .find(|row| row.name == "Emet")
            .expect("Emet");
        let mut edited = lock(&library)
            .get_song_at(id, Some(emet.id))
            .expect("emet text");
        edited.sections[0].lines = vec!["na versão".to_owned()];
        lock(&library)
            .update_version(emet.id, &edited, true)
            .expect("edit Emet");

        send(&library, "mais nova\n\ndois", "2026-12-20T12:00:00Z");
        assert_eq!(
            lyric_text(&version_named(&library, id, "Emet").expect("Emet")),
            "na versão\n\ndois"
        );
        assert_eq!(
            lyric_text(&version_named(&library, id, "Emet 2").expect("Emet 2")),
            "mais nova\n\ndois"
        );
        assert_eq!(lyric_text(&song_of(&library, id)), "aqui\n\ndois");
    }

    #[test]
    fn storing_the_emet_version_does_not_change_the_unsynced_mark() {
        let (library, id) = seed(Some("2026-12-01T12:00:00Z"));
        change_arrangement(&library, id);
        assert!(!unsynced_of(&library, id));
        send(&library, "nova\n\ndois", "2026-12-10T12:00:00Z");
        assert!(version_named(&library, id, "Emet").is_some());
        assert!(
            !unsynced_of(&library, id),
            "creating the Emet version must leave não enviado as it was"
        );

        send(&library, "mais nova\n\ndois", "2026-12-20T12:00:00Z");
        assert_eq!(
            lyric_text(&version_named(&library, id, "Emet").expect("Emet")),
            "mais nova\n\ndois"
        );
        assert!(
            !unsynced_of(&library, id),
            "updating the Emet version must leave não enviado as it was"
        );
    }

    #[test]
    fn an_untouched_old_song_takes_a_new_text_with_one_more_stanza() {
        let library = library();
        let added = sync_lyrics(
            &library,
            &[lyric(
                "Grande é o Senhor",
                two_stanzas(),
                "2026-12-01T12:00:00Z",
            )],
        )
        .expect("sync");
        let id = added.ids[0];
        let mut song = song_of(&library, id);
        song.extra.retain(|(key, _)| key != "emet_sent");
        lock(&library)
            .update_song(id, &song, false)
            .expect("old song");

        send(&library, "um\n\ndois\n\ntres", "2026-12-10T12:00:00Z");
        assert_eq!(lyric_text(&song_of(&library, id)), "um\n\ndois\n\ntres");
        assert!(version_named(&library, id, "Emet").is_none());
        assert!(!unsynced_of(&library, id));
    }
}
