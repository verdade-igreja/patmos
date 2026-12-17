//! Read songs and lyrics from Emet and store them in the library.
//!
//! Patmos only sends GET. A lyric that is not here yet is added. One that Emet
//! has changed since the last download replaces the Original version. Any other
//! version the operator made stays.

mod client;

use chrono::{DateTime, Utc};
use patmos_core::Song;
use patmos_library::{Library, LibraryError, SongId};

pub(crate) use client::{Client, Error};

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
    Failed,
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

static TEMP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

const STAMP: &str = "emet_updated";
const LINK: &str = "emet_link";

/// Stores each lyric. A library failure stops the batch; one bad lyric does not.
pub(crate) fn sync_lyrics(
    library: &mut Library,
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
        match sync_one(library, lyric)? {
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
            Change::Failed => report.failed += 1,
        }
    }
    Ok(report)
}

fn sync_one(library: &mut Library, lyric: &Lyric) -> Result<Change, LibraryError> {
    let Some(incoming) = prepare(lyric) else {
        return Ok(Change::Failed);
    };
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
    song.key = existing.key;
    library.update_song(id, &song, false)?;
    Ok(Change::Updated(id))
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

/// Stores each file. The same bytes are kept once. A type Patmos cannot store
/// counts as failed and does not stop the batch.
pub(crate) fn store_files(
    library: &mut Library,
    files: &[Downloaded],
) -> Result<MediaReport, LibraryError> {
    let mut report = MediaReport {
        added: 0,
        unchanged: 0,
        failed: 0,
    };
    let mut known: std::collections::HashSet<_> =
        library.media()?.into_iter().map(|row| row.id).collect();
    let n = TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("patmos-emet-{n}"));
    std::fs::create_dir_all(&dir).map_err(LibraryError::Io)?;
    let result = store_into(library, files, &dir, &mut known, &mut report);
    let _ = std::fs::remove_dir_all(&dir);
    result?;
    Ok(report)
}

fn store_into(
    library: &mut Library,
    files: &[Downloaded],
    dir: &std::path::Path,
    known: &mut std::collections::HashSet<patmos_library::MediaId>,
    report: &mut MediaReport,
) -> Result<(), LibraryError> {
    for (index, file) in files.iter().enumerate() {
        let Some(stored) = stored_name(&file.name, &file.file_name) else {
            report.failed += 1;
            continue;
        };
        let folder = dir.join(index.to_string());
        if std::fs::create_dir_all(&folder).is_err() {
            report.failed += 1;
            continue;
        }
        let path = folder.join(&stored);
        if std::fs::write(&path, &file.bytes).is_err() {
            report.failed += 1;
            continue;
        }
        match library.import_media(&path) {
            Ok(id) => {
                let _ = std::fs::remove_file(&path);
                if known.insert(id) {
                    report.added += 1;
                } else {
                    report.unchanged += 1;
                }
            }
            Err(LibraryError::UnsupportedMedia) => {
                let _ = std::fs::remove_file(&path);
                report.failed += 1;
            }
            Err(err) => {
                let _ = std::fs::remove_file(&path);
                return Err(err);
            }
        }
    }
    Ok(())
}

/// `name` plus the extension of `file_name`. The extension decides the kind.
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
            '/' | '\\' | ':' | '"' => '_',
            other if other.is_control() => '_',
            other => other,
        })
        .collect();
    let stem = stem.trim().trim_matches('.').trim();
    if stem.is_empty() || stem.chars().count() > 180 {
        return None;
    }
    Some(format!("{stem}.{}", ext.to_ascii_lowercase()))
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

    fn library() -> Library {
        Library::open_in_memory().expect("library")
    }

    #[test]
    fn a_missing_lyric_is_added_and_an_older_one_stays() {
        let mut library = library();
        let first = sync_lyrics(
            &mut library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(first.added, 1);
        let stored = library.get_song(first.ids[0]).expect("song");
        assert_eq!(lyric_text(&stored), "antiga");
        assert_eq!(extra(&stored, LINK), Some("https://letra.example"));

        let again = sync_lyrics(
            &mut library,
            &[lyric("grande e o senhor", "nova", "2026-11-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(again.unchanged, 1);
        assert_eq!(again.ids, first.ids);
        assert_eq!(
            lyric_text(&library.get_song(first.ids[0]).expect("song")),
            "antiga"
        );
    }

    #[test]
    fn a_newer_stamp_replaces_original_and_keeps_another_version() {
        let mut library = library();
        let added = sync_lyrics(
            &mut library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        let id = added.ids[0];
        let mut local = Song::from_pasted("Grande é o Senhor", "ensaio");
        local.artist = "Adhemar".to_owned();
        let version = library
            .create_version(id, "Ensaio", &local)
            .expect("version");

        let updated = sync_lyrics(
            &mut library,
            &[lyric("Grande é o Senhor", "nova", "2026-12-10T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(updated.updated, 1);
        assert_eq!(lyric_text(&library.get_song(id).expect("original")), "nova");
        assert_eq!(
            lyric_text(&library.get_song_at(id, Some(version)).expect("ensaio")),
            "ensaio"
        );
    }

    #[test]
    fn without_a_stamp_a_different_lyric_is_taken_and_the_same_one_is_left() {
        let mut library = library();
        let mut pasted = Song::from_pasted("Grande é o Senhor", "antiga");
        pasted.artist = "Adhemar".to_owned();
        let id = library.add_song(&pasted).expect("add");

        let same = sync_lyrics(
            &mut library,
            &[lyric("Grande é o Senhor", "antiga", "2026-12-01T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(same.unchanged, 1);
        assert!(extra(&library.get_song(id).expect("song"), STAMP).is_none());

        let changed = sync_lyrics(
            &mut library,
            &[lyric("Grande é o Senhor", "nova", "2026-12-02T12:00:00Z")],
        )
        .expect("sync");
        assert_eq!(changed.updated, 1);
        assert_eq!(lyric_text(&library.get_song(id).expect("song")), "nova");
    }

    #[test]
    fn an_empty_lyric_is_stored_and_a_blank_title_is_skipped() {
        let mut library = library();
        let report = sync_lyrics(
            &mut library,
            &[
                lyric("Sem letra", "", "2026-12-01T12:00:00Z"),
                lyric("  ", "texto", "2026-12-01T12:00:00Z"),
                lyric("Ruim", "texto", "ontem"),
            ],
        )
        .expect("sync");
        assert_eq!(report.added, 1);
        assert_eq!(report.failed, 2);
        assert!(!library.get_song(report.ids[0]).expect("song").has_lyrics());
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
        let mut library = library();
        let file = Downloaded {
            name: "Dízimos".to_owned(),
            file_name: "final.PNG".to_owned(),
            bytes: super::SAMPLE_PNG.to_vec(),
        };
        let first = store_files(&mut library, std::slice::from_ref(&file)).expect("store");
        assert_eq!(first.added, 1);
        assert_eq!(library.media().expect("media")[0].name, "Dízimos.png");
        let again = store_files(&mut library, &[file]).expect("store");
        assert_eq!(again.unchanged, 1);
        assert_eq!(library.media().expect("media").len(), 1);
        let skipped = store_files(
            &mut library,
            &[Downloaded {
                name: "Roteiro".to_owned(),
                file_name: "roteiro.pdf".to_owned(),
                bytes: b"%PDF".to_vec(),
            }],
        )
        .expect("store");
        assert_eq!(skipped.failed, 1);
        assert_eq!(library.media().expect("media").len(), 1);
    }
}
