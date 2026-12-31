use std::path::{Path, PathBuf};
use std::sync::Mutex;

use patmos_core::{
    Align, Clear, FontFamily, MediaKey, Position, Rgba, Section, Song, SongError, Step, Template,
    TemplateError, Timing, TimingError, VerticalPosition,
};

use super::{
    Encaixe, EventId, ImportMode, ImportProblem, ItemId, Library, LibraryError, MediaId, MediaKind,
    PlaylistId, RemoteId, RunItem, STILL_HEIGHT, STILL_WIDTH, SessionState, SongBackground, SongId,
    SongIndex, SongSummary, TemplateId, VersionId, VideoEnd, normalise, paint_png, paint_rgb,
    recipes,
};

fn memory() -> Library {
    Library::open_in_memory().expect("in-memory database")
}

/// Song rows of `event`, in run order. Panics when the read fails or a row is not a song.
fn song_rows(library: &Library, event: EventId) -> Vec<super::Item> {
    library
        .run_order(event)
        .unwrap_or_else(|err| panic!("run order: {err}"))
        .into_iter()
        .map(|item| match item {
            super::RunItem::Song(item) => item,
            other => panic!("expected a song row, got {other:?}"),
        })
        .collect()
}

fn pasted_song(title: &str, artist: &str, text: &str) -> Song {
    let mut built = Song::from_pasted(title, text);
    built.artist = artist.to_owned();
    built
}

fn titles(rows: &[super::SongSummary]) -> Vec<&str> {
    rows.iter().map(|summary| summary.title.as_str()).collect()
}

fn full_song() -> Song {
    let mut song = pasted_song(
        "Graça",
        "Cantor Exemplo",
        "linha um\nlinha dois\n\ncoro inventado\n\nlinha um\nlinha dois",
    );
    song.key = "D".to_owned();
    song.extra = vec![("moment".to_owned(), "Celebração".to_owned())];
    song
}

fn labeled_song() -> Song {
    Song {
        title: "Peça".to_owned(),
        artist: "Banda".to_owned(),
        key: String::new(),
        extra: Vec::new(),
        slide_rule: Default::default(),
        sections: vec![
            Section {
                label: "V1".to_owned(),
                name: "Verso".to_owned(),
                lines: vec!["verso".to_owned()],
            },
            Section {
                label: "C".to_owned(),
                name: "Coro".to_owned(),
                lines: vec!["coro".to_owned()],
            },
            Section {
                label: "B".to_owned(),
                name: "Ponte".to_owned(),
                lines: vec!["ponte".to_owned()],
            },
        ],
        arrangement: vec![Step::Section(0), Step::Section(1), Step::Section(2)],
    }
}

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/repertoire")
}

fn copy_fixtures(dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let entry = entry.unwrap();
        assert!(entry.file_type().unwrap().is_file());
        std::fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
    }
}

fn summary_title(library: &Library, title: &str) -> super::SongSummary {
    library
        .summaries()
        .unwrap()
        .into_iter()
        .find(|summary| summary.title == title)
        .unwrap_or_else(|| panic!("missing {title}"))
}

#[test]
fn add_get_update_delete_song_stores_unsynced_and_lyrics() {
    let mut library = memory();
    let song = full_song();
    let empty = pasted_song("Sem Letra", "Ninguém", "");
    assert!(!empty.has_lyrics());

    let id = library.add_song(&song).unwrap();
    let empty_id = library.add_song(&empty).unwrap();
    let again = library.add_song(&song).unwrap();
    assert_ne!(id, again);
    assert_eq!(library.get_song(id).unwrap(), song);

    let with_lyrics = summary_title(&library, "Graça");
    assert_eq!(with_lyrics.id, id);
    assert!(with_lyrics.has_lyrics);
    assert!(!with_lyrics.unsynced);
    let without = summary_title(&library, "Sem Letra");
    assert_eq!(without.id, empty_id);
    assert!(!without.has_lyrics);
    assert!(!without.unsynced);

    let dir = tempfile::tempdir().unwrap();
    let exported = dir.path().join("graca.txt");
    library.export_song(id, &exported).unwrap();
    let text = std::fs::read_to_string(&exported).unwrap();
    assert_eq!(patmos_core::parse(&text).unwrap(), song);

    let bad = pasted_song("", "Alguém", "linha");
    assert!(matches!(
        library.add_song(&bad),
        Err(LibraryError::Invalid(SongError::EmptyTitle))
    ));
    assert!(matches!(
        library.update_song(SongId(999), &song, true),
        Err(LibraryError::NotFound)
    ));

    let mut cleared = song.clone();
    cleared.sections.clear();
    cleared.arrangement.clear();
    library.update_song(id, &cleared, true).unwrap();
    assert_eq!(library.get_song(id).unwrap(), cleared);
    let updated = summary_title(&library, "Graça");
    assert!(!updated.has_lyrics);
    assert!(updated.unsynced);
    assert!(library.song_unsynced(id).unwrap());
    assert!(!library.song_unsynced(empty_id).unwrap());
    assert!(matches!(
        library.song_unsynced(SongId(999)),
        Err(LibraryError::NotFound)
    ));

    let event = library.create_event("2026-11-28", "Domingo").unwrap();
    let kept = library.add_item(event, empty_id).unwrap();
    library.add_item(event, id).unwrap();
    library.delete_song(id).unwrap();
    assert!(matches!(library.get_song(id), Err(LibraryError::NotFound)));
    assert_eq!(song_rows(&library, event).len(), 1);
    assert_eq!(song_rows(&library, event)[0].id, kept);
    assert!(library.event(event).is_ok());
    assert!(matches!(
        library.delete_song(id),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn filter_folds_accents_and_sorts() {
    assert_eq!(normalise("  Graça   Maior "), "graca maior");
    assert_eq!(normalise("Ã"), "a");
    assert_eq!(normalise("ã"), "a");
    assert_eq!(normalise("a\u{0303}"), "a");

    let mut library = memory();
    for (title, artist, text) in [
        ("Graça", "Zé", "um"),
        ("Noite", "Israel", "dois"),
        ("Ária", "B", "tres"),
        ("Sol", "Zé", "quatro"),
        ("Graça", "Ana", "cinco"),
        ("Eco", "Lu", "seis"),
        ("Eco", "Lu", "sete"),
    ] {
        library.add_song(&pasted_song(title, artist, text)).unwrap();
    }
    let summaries = library.summaries().unwrap();
    assert_eq!(summaries.len(), 7);

    let index = SongIndex::new(&summaries, None);
    let filter = |query: &str| -> Vec<SongSummary> {
        index
            .search(query)
            .into_iter()
            .map(|hit| index.song(hit.at).unwrap().clone())
            .collect()
    };

    let found = filter("graca");
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|summary| summary.title == "Graça"));

    let by_artist = filter("israel");
    assert_eq!(by_artist.len(), 1);
    assert_eq!(by_artist[0].title, "Noite");
    assert_eq!(by_artist[0].artist, "Israel");

    let all = filter("");
    assert_eq!(all.len(), summaries.len());
    let view: Vec<(&str, &str)> = all
        .iter()
        .map(|summary| (summary.title.as_str(), summary.artist.as_str()))
        .collect();
    assert_eq!(
        view,
        vec![
            ("Ária", "B"),
            ("Eco", "Lu"),
            ("Eco", "Lu"),
            ("Graça", "Ana"),
            ("Graça", "Zé"),
            ("Noite", "Israel"),
            ("Sol", "Zé"),
        ]
    );
    assert!(all[1].id < all[2].id);
    assert_eq!(filter("   ").len(), summaries.len());

    assert_eq!(titles(&filter("a")), titles(&filter("ã")));
    let folded_rows = filter("ã");
    let folded = titles(&folded_rows);
    assert!(folded.contains(&"Ária"));
    assert!(folded.contains(&"Graça"));
    assert!(!folded.contains(&"Sol"));
    assert!(!folded.contains(&"Eco"));
}

#[test]
fn update_song_renaming_a_label_rewrites_item_arrangements() {
    let mut library = memory();
    let original = labeled_song();
    let id = library.add_song(&original).unwrap();
    let other = pasted_song("Outra", "Zé", "linha");
    let other_id = library.add_song(&other).unwrap();
    let event = library.create_event("2026-11-28", "Domingo").unwrap();
    let custom = library.add_item(event, id).unwrap();
    let own = library.add_item(event, id).unwrap();
    let empty = library.add_item(event, id).unwrap();
    let untouched = library.add_item(event, other_id).unwrap();
    let steps = [
        Step::Section(0),
        Step::Section(1),
        Step::Instrumental,
        Step::Section(2),
    ];
    library.set_item_arrangement(custom, Some(&steps)).unwrap();
    library.set_item_arrangement(empty, Some(&[])).unwrap();
    library
        .set_item_arrangement(untouched, Some(&[Step::Section(0)]))
        .unwrap();

    let mut same_labels = original.clone();
    same_labels.sections[0].lines = vec!["verso novo".to_owned()];
    library.update_song(id, &same_labels, true).unwrap();
    let items = song_rows(&library, event);
    assert_eq!(items[0].arrangement.as_ref().unwrap(), &steps);
    assert_eq!(items[1].id, own);
    assert_eq!(items[1].arrangement, None);
    assert_eq!(items[2].arrangement, Some(vec![]));
    assert_eq!(items[3].arrangement, Some(vec![Step::Section(0)]));

    let mut renamed = same_labels;
    renamed.sections[1].label = "R".to_owned();
    renamed.sections.pop();
    renamed.arrangement = vec![Step::Section(0), Step::Section(1)];
    library.update_song(id, &renamed, true).unwrap();
    let items = song_rows(&library, event);
    assert_eq!(
        items[0].arrangement,
        Some(vec![Step::Section(0), Step::Section(1), Step::Instrumental,])
    );
    assert_eq!(items[1].arrangement, None);
    assert_eq!(items[2].arrangement, Some(vec![]));
    assert_eq!(items[3].id, untouched);
    assert_eq!(items[3].arrangement, Some(vec![Step::Section(0)]));
    assert_eq!(library.get_song(other_id).unwrap(), other);
}

#[test]
fn import_folder_counts_skips_and_replaces() {
    let bytes = std::fs::read(fixtures().join("04-rio.txt")).unwrap();
    assert!(bytes.windows(2).any(|pair| pair == b"\r\n"));
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            assert_eq!(bytes[index - 1], b'\r');
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("library");
    copy_fixtures(&root);
    std::fs::write(
        root.join("broken.txt"),
        "title: Quebrada\nsem dois pontos\n---\n",
    )
    .unwrap();
    std::fs::write(
        root.join("06-extra.TXT"),
        "\
title: Canção do Arquivo
artist: Teclas Maiúsculas
key: E
moment: Celebração
lyrics_source: made-up
multitrack: none
note: fixture
lyrics: fetched
---
Arquivo com a extensao em maiusculas
",
    )
    .unwrap();
    std::fs::write(root.join("ignore.md"), "title: Nao\n---\ntexto\n").unwrap();
    let nested = root.join("nested");
    std::fs::create_dir(&nested).unwrap();
    std::fs::write(
        nested.join("hidden.txt"),
        "title: Escondida\nartist: Ninguem\n---\nescondida\n",
    )
    .unwrap();

    let mut library = memory();
    let first = library
        .import_folder(&root, ImportMode::SkipExisting, "Verso")
        .unwrap();
    assert_eq!(first.added, 6);
    assert_eq!(first.skipped, 0);
    assert_eq!(first.replaced, 0);
    assert_eq!(first.failed.len(), 1);
    assert!(first.failed[0].0.ends_with("broken.txt"));
    assert!(matches!(
        &first.failed[0].1,
        ImportProblem::NotASong { error, .. } if error.line == 2
    ));
    assert_eq!(library.summaries().unwrap().len(), 6);
    assert!(!summary_title(&library, "Sem Letra").has_lyrics);
    assert!(summary_title(&library, "Graça Inventada").has_lyrics);
    assert!(!summary_title(&library, "Graça Inventada").unsynced);
    let rio = library
        .get_song(summary_title(&library, "Rio de Lanterna").id)
        .unwrap();
    assert!(rio.sections.iter().any(|section| {
        section
            .lines
            .iter()
            .any(|line| line == "Lampião de papel dobrado")
    }));
    assert!(
        library
            .summaries()
            .unwrap()
            .iter()
            .all(|summary| summary.title != "Escondida" && summary.title != "Nao")
    );

    let second = library
        .import_folder(&root, ImportMode::SkipExisting, "Verso")
        .unwrap();
    assert_eq!(second.added, 0);
    assert_eq!(second.skipped, 6);
    assert_eq!(second.replaced, 0);
    assert_eq!(second.failed.len(), 1);

    let id = summary_title(&library, "Graça Inventada").id;
    let event = library.create_event("2026-11-28", "Domingo").unwrap();
    let item = library.add_item(event, id).unwrap();
    let stored = library.get_song(id).unwrap();
    library.update_song(id, &stored, true).unwrap();
    assert!(summary_title(&library, "Graça Inventada").unsynced);

    let graca = root.join("01-graca.txt");
    let text = std::fs::read_to_string(&graca).unwrap();
    std::fs::write(
        &graca,
        text.replace(
            "Uma frase que ninguém cantou",
            "Uma frase reescrita no ensaio",
        ),
    )
    .unwrap();
    let skipped = library
        .import_folder(&root, ImportMode::SkipExisting, "Verso")
        .unwrap();
    assert_eq!(skipped.skipped, 6);
    assert!(
        library
            .get_song(id)
            .unwrap()
            .sections
            .iter()
            .any(|section| section
                .lines
                .iter()
                .any(|line| line == "Uma frase que ninguém cantou"))
    );

    let replaced = library
        .import_folder(&root, ImportMode::ReplaceExisting, "Verso")
        .unwrap();
    assert_eq!(replaced.added, 0);
    assert_eq!(replaced.skipped, 0);
    assert_eq!(replaced.replaced, 6);
    assert_eq!(replaced.failed.len(), 1);
    assert_eq!(summary_title(&library, "Graça Inventada").id, id);
    assert!(!summary_title(&library, "Graça Inventada").unsynced);
    let updated = library.get_song(id).unwrap();
    assert!(updated.sections.iter().any(|section| {
        section
            .lines
            .iter()
            .any(|line| line == "Uma frase reescrita no ensaio")
    }));
    assert_eq!(song_rows(&library, event)[0].id, item);
    assert_eq!(song_rows(&library, event)[0].song, id);
    assert_eq!(library.summaries().unwrap().len(), 6);
}

#[test]
fn match_key_folds_title_and_artist_and_keeps_them_apart() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("a.txt"),
        "title: Graça\nartist: Ana\n---\num\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("b.txt"),
        "title: GRACA\nartist: ana\n---\ndois\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("c.txt"),
        "title: A B\nartist: C\n---\ntres\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("d.txt"),
        "title: A\nartist: B C\n---\nquatro\n",
    )
    .unwrap();

    let mut library = memory();
    let first = library
        .import_folder(dir.path(), ImportMode::SkipExisting, "Verso")
        .unwrap();
    assert_eq!(first.added, 3);
    assert_eq!(first.skipped, 1);
    assert_eq!(first.failed.len(), 0);
    let id = summary_title(&library, "Graça").id;
    assert_eq!(library.summaries().unwrap().len(), 3);

    let replaced = library
        .import_folder(dir.path(), ImportMode::ReplaceExisting, "Verso")
        .unwrap();
    assert_eq!(replaced.replaced, 4);
    assert_eq!(replaced.added, 0);
    assert_eq!(summary_title(&library, "GRACA").id, id);
    let song = library.get_song(id).unwrap();
    assert_eq!(song.sections[0].lines, vec!["dois".to_owned()]);
    assert_eq!(library.summaries().unwrap().len(), 3);
}

#[test]
fn events_share_a_date_and_reject_a_bad_one() {
    let mut library = memory();
    let morning = library.create_event("2026-11-28", "Manhã").unwrap();
    let night = library.create_event("2026-11-28", "Noite").unwrap();
    let rehearsal = library.create_event("2026-11-27", "Ensaio").unwrap();
    assert!(library.create_event("2024-02-29", "Bissexto").is_ok());

    let events = library.events().unwrap();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].id, morning);
    assert_eq!(events[0].date, "2026-11-28");
    assert_eq!(events[0].name, "Manhã");
    assert_eq!(events[1].id, night);
    assert_eq!(events[1].date, "2026-11-28");
    assert_eq!(events[2].id, rehearsal);
    assert_eq!(events[2].date, "2026-11-27");
    assert_eq!(events[3].date, "2024-02-29");
    assert_eq!(library.event(night).unwrap().name, "Noite");
    assert!(matches!(
        library.event(EventId(999)),
        Err(LibraryError::NotFound)
    ));

    for date in [
        "28/11/2026",
        "2026-13-01",
        "2026-02-29",
        "2026-1-28",
        "2026-11-28 ",
        "",
    ] {
        assert!(
            matches!(library.create_event(date, "X"), Err(LibraryError::BadDate(ref got)) if got == date),
            "{date}"
        );
    }
}

#[test]
fn items_move_and_arrangement_round_trip() {
    let mut library = memory();
    let piece = pasted_song("Peça", "Banda", "verso\n\ncoro");
    let song_id = library.add_song(&piece).unwrap();
    let event = library.create_event("2026-11-28", "Domingo").unwrap();
    let mut ids = Vec::new();
    for (title, artist) in [("Um", "A"), ("Dois", "B"), ("Três", "C")] {
        let id = library
            .add_song(&pasted_song(title, artist, "linha"))
            .unwrap();
        ids.push(library.add_item(event, id).unwrap());
    }
    let (first, second, third) = (ids[0], ids[1], ids[2]);
    let order = |library: &Library| -> Vec<ItemId> {
        song_rows(library, event)
            .into_iter()
            .map(|item| item.id)
            .collect()
    };

    library.move_item(third, 0).unwrap();
    assert_eq!(order(&library), vec![third, first, second]);
    library.move_item(third, 100).unwrap();
    assert_eq!(order(&library), vec![first, second, third]);
    library.move_item(first, 2).unwrap();
    assert_eq!(order(&library), vec![second, third, first]);
    library.move_item(first, 0).unwrap();
    assert_eq!(order(&library), vec![first, second, third]);
    library.remove_item(second).unwrap();
    assert_eq!(order(&library), vec![first, third]);
    let appended = library.add_item(event, song_id).unwrap();
    assert_eq!(order(&library), vec![first, third, appended]);

    let item = library.add_item(event, song_id).unwrap();
    assert_eq!(
        song_rows(&library, event)
            .iter()
            .find(|item_row| item_row.id == item)
            .unwrap()
            .arrangement,
        None
    );
    library.set_item_arrangement(item, Some(&[])).unwrap();
    assert_eq!(arrangement_of(&library, event, item), Some(vec![]));
    let steps = vec![Step::Section(0), Step::Instrumental, Step::Section(1)];
    library.set_item_arrangement(item, Some(&steps)).unwrap();
    assert_eq!(arrangement_of(&library, event, item), Some(steps));
    assert!(matches!(
        library.set_item_arrangement(item, Some(&[Step::Section(9)])),
        Err(LibraryError::Invalid(SongError::MissingSection(9)))
    ));
    assert_eq!(
        arrangement_of(&library, event, item),
        Some(vec![Step::Section(0), Step::Instrumental, Step::Section(1)])
    );

    library
        .conn
        .execute("UPDATE items SET arrangement = 'Z' WHERE id = ?1", [item.0])
        .unwrap();
    assert!(matches!(
        library.run_order(event),
        Err(LibraryError::Invalid(SongError::BadLabel(ref label))) if label == "Z"
    ));
}

fn arrangement_of(library: &Library, event: EventId, item: ItemId) -> Option<Vec<Step>> {
    song_rows(library, event)
        .into_iter()
        .find(|row| row.id == item)
        .unwrap()
        .arrangement
}

#[test]
fn state_survives_reopening_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("patmos.db");
    let event;
    let item;
    {
        let mut library = Library::open(&path).unwrap();
        assert!(library.load_state().unwrap().is_none());
        event = library.create_event("2026-11-28", "Domingo").unwrap();
        let song_id = library.add_song(&full_song()).unwrap();
        item = library.add_item(event, song_id).unwrap();
        library
            .save_state(&SessionState {
                event,
                live_item: Some(item),
                position: Position::Row(3),
                clear: Clear {
                    black: true,
                    text: false,
                    background: true,
                },
                preview_mode: true,
                background_override: None,
            })
            .unwrap();
    }
    {
        let library = Library::open(&path).unwrap();
        let state = library.load_state().unwrap().unwrap();
        assert_eq!(state.event, event);
        assert_eq!(state.live_item, Some(item));
        assert_eq!(state.position, Position::Row(3));
        assert_eq!(
            state.clear,
            Clear {
                black: true,
                text: false,
                background: true,
            }
        );
        assert!(state.preview_mode);
        assert_eq!(state.background_override, None);
    }
    {
        let mut library = Library::open(&path).unwrap();
        library
            .save_state(&SessionState {
                event,
                live_item: None,
                position: Position::Detour {
                    section: 2,
                    slide: 4,
                    left: 1,
                },
                clear: Clear {
                    black: false,
                    text: true,
                    background: false,
                },
                preview_mode: false,
                background_override: None,
            })
            .unwrap();
    }
    {
        let library = Library::open(&path).unwrap();
        let state = library.load_state().unwrap().unwrap();
        assert_eq!(state.event, event);
        assert_eq!(state.live_item, None);
        assert_eq!(
            state.position,
            Position::Detour {
                section: 2,
                slide: 4,
                left: 1,
            }
        );
        assert_eq!(
            state.clear,
            Clear {
                black: false,
                text: true,
                background: false,
            }
        );
        assert!(!state.preview_mode);
        assert_eq!(state.background_override, None);
    }
}

#[test]
fn open_creates_parents_and_a_second_open_is_locked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a").join("b").join("patmos.db");
    let first = Library::open(&path).unwrap();
    assert!(path.is_file());
    assert!(matches!(Library::open(&path), Err(LibraryError::Locked)));
    drop(first);
    // Reopen after the schema is already current, so migration does not write. The lock still has
    // to be exclusive.
    let reopened = Library::open(&path).unwrap();
    assert!(matches!(Library::open(&path), Err(LibraryError::Locked)));
    drop(reopened);
    assert!(Library::open(&path).is_ok());
}

#[test]
fn reopening_the_current_schema_does_not_rerun_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("patmos.db");
    let song = full_song();
    let id = {
        let mut library = Library::open(&path).unwrap();
        library.add_song(&song).unwrap()
    };
    {
        let library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(id).unwrap(), song);
    }
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let mode: String = conn.pragma_query_one(None, "journal_mode").unwrap();
    assert_eq!(mode, "wal");
}

#[test]
fn default_path_follows_the_platform_directories() {
    let path = Library::default_path().expect("home directory");
    #[cfg(target_os = "linux")]
    assert!(path.ends_with("patmos/patmos.db"), "{path:?}");
    #[cfg(target_os = "macos")]
    assert!(
        path.ends_with("Library/Application Support/org.verdade-igreja.patmos/patmos.db"),
        "{path:?}"
    );
    #[cfg(target_os = "windows")]
    assert!(
        path.ends_with("verdade-igreja/patmos/data/patmos.db"),
        "{path:?}"
    );
}

fn write_rgb(path: &Path, width: u32, height: u32, color: [u8; 3]) {
    let image: image::RgbImage = image::ImageBuffer::from_pixel(width, height, image::Rgb(color));
    image.save(path).unwrap();
}

fn sha256_hex(path: &Path) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(std::fs::read(path).unwrap()))
}

fn assert_stored_name(stored: &Path, source: &Path) {
    let file_name = stored.file_name().unwrap().to_str().unwrap();
    let original = source.file_name().unwrap().to_str().unwrap();
    let prefix = file_name
        .strip_suffix(&format!("-{original}"))
        .unwrap_or_else(|| panic!("stored name {file_name} does not end with the original"));
    assert_eq!(prefix.len(), 12, "{file_name}");
    assert!(prefix.chars().all(|c| c.is_ascii_hexdigit()), "{prefix}");
    let sha = sha256_hex(stored);
    assert_eq!(prefix, &sha[..12]);
}

#[test]
fn import_png_and_jpg_records_image_size() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("patmos.db");
    let mut library = Library::open(&db).unwrap();
    assert_eq!(library.media_dir(), root.path().join("media"));
    assert!(!library.media_dir().exists());

    let png = root.path().join("slide.PNG");
    let jpg = root.path().join("Poster.JPG");
    let jpeg = root.path().join("frame.jpeg");
    let webp = root.path().join("icon.webp");
    write_rgb(&png, 2, 3, [11, 22, 33]);
    write_rgb(&jpg, 5, 4, [44, 55, 66]);
    write_rgb(&jpeg, 6, 7, [70, 80, 90]);
    write_rgb(&webp, 8, 1, [1, 2, 3]);

    let png_id = library.import_media(&png).unwrap();
    let jpg_id = library.import_media(&jpg).unwrap();
    assert_ne!(png_id, jpg_id);

    let listed = library.media().unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, jpg_id);
    assert_eq!(listed[0].kind, MediaKind::Image);
    assert_eq!(listed[0].name, "Poster.JPG");
    assert_eq!(listed[0].width, Some(5));
    assert_eq!(listed[0].height, Some(4));
    assert_eq!(listed[0].duration_ms, None);
    assert_eq!(listed[0].path.parent(), Some(library.media_dir().as_path()));
    assert_stored_name(&listed[0].path, &jpg);
    assert_eq!(listed[1].id, png_id);
    assert_eq!(listed[1].name, "slide.PNG");
    assert_eq!(listed[1].width, Some(2));
    assert_eq!(listed[1].height, Some(3));
    assert_eq!(listed[1].duration_ms, None);
    assert_stored_name(&listed[1].path, &png);

    let jpeg_id = library.import_media(&jpeg).unwrap();
    let webp_id = library.import_media(&webp).unwrap();
    let listed = library.media().unwrap();
    assert_eq!(listed[0].id, webp_id);
    assert_eq!(listed[0].kind, MediaKind::Image);
    assert_eq!(listed[0].name, "icon.webp");
    assert_eq!(listed[0].width, Some(8));
    assert_eq!(listed[0].height, Some(1));
    assert_eq!(listed[1].id, jpeg_id);
    assert_eq!(listed[1].width, Some(6));
    assert_eq!(listed[1].height, Some(7));

    let bad = root.path().join("bad.png");
    std::fs::write(&bad, b"not a png").unwrap();
    assert!(library.import_media(&bad).is_err());
    assert!(bad.is_file(), "a failed add leaves the source in place");
    assert_eq!(library.media().unwrap().len(), 4);
}

#[test]
fn importing_the_same_content_twice_returns_the_same_id() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [7, 8, 9]);
    std::fs::copy(&first, &second).unwrap();

    let media_dir = {
        let mut library = memory();
        let id_a = library.import_media(&first).unwrap();
        assert!(!first.exists(), "a successful add removes the source");
        let id_b = library.import_media(&second).unwrap();
        assert!(
            !second.exists(),
            "the same bytes from a second path are removed"
        );
        let stored = library.get_media(id_a).unwrap().path;
        let id_again = library.import_media(&stored).unwrap();
        assert!(
            stored.is_file(),
            "adding the stored file does not delete it"
        );
        assert_eq!(id_a, id_b);
        assert_eq!(id_a, id_again);

        let rows = library.media().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, id_a);
        assert_eq!(rows[0].name, "a.png");
        assert_eq!(rows[0].kind, MediaKind::Image);
        assert_stored_name(&rows[0].path, &first);
        // One stored copy; the `thumbs` folder holds the thumbnail, not a second copy.
        let copies = std::fs::read_dir(library.media_dir())
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_file())
            .count();
        assert_eq!(copies, 1);
        assert_eq!(
            std::fs::read_dir(library.media_dir().join("thumbs"))
                .unwrap()
                .count(),
            1
        );
        let dir = library.media_dir();
        assert!(dir.is_dir());
        dir
    };
    assert!(!media_dir.exists());
}

#[test]
fn video_extension_is_video_without_size() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    for name in ["clip.mp4", "clip.mov", "clip.mkv", "Clip.WEBM", "clip.m4v"] {
        let path = root.path().join(name);
        std::fs::write(&path, name.as_bytes()).unwrap();
        let id = library.import_media(&path).unwrap();
        let row = library
            .media()
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .unwrap();
        assert_eq!(row.kind, MediaKind::Video, "{name}");
        assert_eq!(row.name, name);
        assert_eq!(row.width, None);
        assert_eq!(row.height, None);
        assert_eq!(row.duration_ms, None);
        assert_stored_name(&row.path, &path);
    }
}

#[test]
fn unsupported_extension_is_rejected() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    for name in ["notes.txt", "arte.psd", "noext", "foto.avif"] {
        let path = root.path().join(name);
        std::fs::write(&path, b"x").unwrap();
        assert!(
            matches!(
                library.import_media(&path),
                Err(LibraryError::UnsupportedMedia)
            ),
            "{name}"
        );
        assert!(path.is_file());
    }
    assert!(library.media().unwrap().is_empty());
    assert!(!library.media_dir().exists());
}

#[test]
fn set_media_details_and_thumbnail_path_follow_the_hash() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("clip.mp4");
    std::fs::write(&src, b"not-a-real-video").unwrap();
    let mut library = memory();
    let id = library.import_media(&src).unwrap();
    let before = library.media().unwrap().into_iter().next().unwrap();
    assert_eq!(before.id, id);
    assert_eq!(before.width, None);
    assert_eq!(before.sha256.len(), 64);
    assert!(before.sha256.chars().all(|c| c.is_ascii_hexdigit()));
    let thumb = library.thumbnail_path(&before);
    assert_eq!(
        thumb,
        library
            .media_dir()
            .join("thumbs")
            .join(format!("{}.png", &before.sha256[..12]))
    );

    library.set_media_details(id, 1920, 1080, 30_000).unwrap();
    let after = library.media().unwrap().into_iter().next().unwrap();
    assert_eq!(after.width, Some(1920));
    assert_eq!(after.height, Some(1080));
    assert_eq!(after.duration_ms, Some(30_000));
    assert_eq!(after.sha256, before.sha256);

    assert!(matches!(
        library.set_media_details(MediaId(404), 1, 1, 1),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn delete_media_removes_the_file_then_the_thumbnail_then_the_row() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("gone.png");
    write_rgb(&src, 1, 1, [9, 9, 9]);
    let mut library = memory();
    let id = library.import_media(&src).unwrap();
    let stored = library.media().unwrap().into_iter().next().unwrap();
    let thumb = library.thumbnail_path(&stored);
    std::fs::create_dir_all(thumb.parent().unwrap()).unwrap();
    std::fs::write(&thumb, b"thumbnail").unwrap();

    library.delete_media(id).unwrap();
    assert!(!stored.path.exists());
    assert!(!thumb.exists());
    assert!(library.media().unwrap().is_empty());
}

#[test]
fn delete_media_keeps_the_row_when_the_file_cannot_be_removed() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("stuck.png");
    write_rgb(&src, 1, 1, [1, 2, 3]);
    let mut library = memory();
    let id = library.import_media(&src).unwrap();
    let stored = library.media().unwrap().into_iter().next().unwrap();
    let thumb = library.thumbnail_path(&stored);
    std::fs::create_dir_all(thumb.parent().unwrap()).unwrap();
    std::fs::write(&thumb, b"thumbnail").unwrap();
    std::fs::remove_file(&stored.path).unwrap();
    std::fs::create_dir(&stored.path).unwrap();

    assert!(library.delete_media(id).is_err());
    assert!(stored.path.is_dir());
    assert!(thumb.is_file());
    assert_eq!(library.media().unwrap().len(), 1);
}

#[test]
fn delete_media_removes_the_file() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("gone.png");
    write_rgb(&src, 1, 1, [9, 9, 9]);
    let mut library = memory();
    let id = library.import_media(&src).unwrap();
    let path = library.media().unwrap()[0].path.clone();
    assert!(path.is_file());
    library.delete_media(id).unwrap();
    assert!(!path.exists());
    assert!(library.media().unwrap().is_empty());
    assert!(matches!(
        library.delete_media(id),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.delete_media(MediaId(404)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn deleting_media_clears_event_and_item_backgrounds() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("fundo.png");
    write_rgb(&src, 1, 1, [1, 2, 3]);

    let mut library = memory();
    let event = library.create_event("2026-11-28", "Culto").unwrap();
    let song = library.add_song(&full_song()).unwrap();
    let item = library.add_item(event, song).unwrap();
    let media = library.import_media(&src).unwrap();

    assert_eq!(library.event_background(event).unwrap(), None);
    assert_eq!(library.item_background(item).unwrap(), None);

    library.set_event_background(event, Some(media)).unwrap();
    library.set_item_background(item, Some(media)).unwrap();
    assert_eq!(library.event_background(event).unwrap(), Some(media));
    assert_eq!(library.item_background(item).unwrap(), Some(media));

    library.set_event_background(event, None).unwrap();
    library.set_item_background(item, None).unwrap();
    assert_eq!(library.event_background(event).unwrap(), None);
    assert_eq!(library.item_background(item).unwrap(), None);

    library.set_event_background(event, Some(media)).unwrap();
    library.set_item_background(item, Some(media)).unwrap();
    library.delete_media(media).unwrap();
    assert_eq!(library.event_background(event).unwrap(), None);
    assert_eq!(library.item_background(item).unwrap(), None);
    assert!(library.media().unwrap().is_empty());

    assert!(matches!(
        library.set_event_background(EventId(999), None),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_event_background(event, Some(MediaId(999))),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_item_background(ItemId(999), Some(media)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.event_background(EventId(999)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.item_background(ItemId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn v1_database_migrates_to_v2_keeping_its_data() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = full_song();
    let file = patmos_core::write(&song);
    let song_id;
    let event_id;
    let item_id;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(super::MIGRATIONS[0].sql).unwrap();
        conn.pragma_update(None, "user_version", 1i64).unwrap();
        conn.execute(
            "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
             VALUES ('Graça', 'Cantor Exemplo', 'legacy', ?1, 1, 0, 0)",
            [&file],
        )
        .unwrap();
        song_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement) VALUES (?1, 0, ?2, NULL)",
            rusqlite::params![event_id, song_id],
        )
        .unwrap();
        item_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, NULL, 'row', 3, 0, 0, 1, 0, 1, 1)",
            [event_id],
        )
        .unwrap();
    }

    let media = {
        let mut library = Library::open(&path).unwrap();
        let songs = library.summaries().unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].id, SongId(song_id));
        assert_eq!(library.get_song(songs[0].id).unwrap(), song);
        let events = library.events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, EventId(event_id));
        assert_eq!(events[0].date, "2026-11-28");
        assert_eq!(events[0].name, "Culto");
        let items = song_rows(&library, events[0].id);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, ItemId(item_id));
        assert_eq!(items[0].song, songs[0].id);
        assert!(items[0].arrangement.is_none());
        let state = library.load_state().unwrap().unwrap();
        assert_eq!(state.event, events[0].id);
        assert_eq!(state.live_item, None);
        assert_eq!(state.position, Position::Row(3));
        assert_eq!(
            state.clear,
            Clear {
                black: true,
                text: false,
                background: true,
            }
        );
        assert!(state.preview_mode);
        assert!(library.media().unwrap().is_empty());
        assert_eq!(library.event_background(events[0].id).unwrap(), None);
        assert_eq!(library.item_background(items[0].id).unwrap(), None);

        let image = root.path().join("fundo.png");
        write_rgb(&image, 1, 1, [3, 4, 5]);
        let media = library.import_media(&image).unwrap();
        library
            .set_event_background(events[0].id, Some(media))
            .unwrap();
        library
            .set_item_background(items[0].id, Some(media))
            .unwrap();
        media
    };

    {
        let library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        assert_eq!(
            library.event_background(EventId(event_id)).unwrap(),
            Some(media)
        );
        assert_eq!(
            library.item_background(ItemId(item_id)).unwrap(),
            Some(media)
        );
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    // Open applies every migration after v1, through the current schema.
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

fn culto_template() -> Template {
    Template {
        name: "Culto".to_owned(),
        font: FontFamily::Serif,
        bold: false,
        uppercase: true,
        size: 0.12,
        wrap_chars: 28.5,
        color: Rgba([240, 240, 240, 255]),
        emphasis_color: Rgba([255, 214, 0, 200]),
        outline: Some((0.2, Rgba([20, 20, 20, 255]))),
        shadow: Some(([0.0, 0.05], 0.0, Rgba([0, 0, 0, 100]))),
        position: VerticalPosition::Bottom,
        align: Align::Left,
        margins: [0.05, 0.1, 0.05, 0.1],
        line_height: 1.15,
        max_lines: 4,
        background: Some(MediaKey(7)),
        dim: 0.25,
    }
}

fn named_template(name: &str) -> Template {
    let mut template = Template::standard();
    template.name = name.to_owned();
    template
}

fn template_names(library: &Library) -> Vec<String> {
    library
        .templates()
        .unwrap()
        .into_iter()
        .map(|(_, template)| template.name)
        .collect()
}

#[test]
fn template_crud_stores_the_look_and_rejects_an_invalid_one() {
    let mut library = memory();
    let stored = library.templates().unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].1, Template::standard());
    let builtin = stored[0].0;

    let mut culto = culto_template();
    let id = library.add_template(&culto).unwrap();
    assert_ne!(id, builtin);

    culto.name = "Culto da noite".to_owned();
    culto.size = 0.2;
    culto.dim = 0.0;
    library.update_template(id, &culto).unwrap();

    let stored = library.templates().unwrap();
    let found = stored
        .iter()
        .find(|(stored_id, _)| *stored_id == id)
        .unwrap();
    assert_eq!(found.1, culto);

    library.delete_template(id).unwrap();
    let left = library.templates().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].0, builtin);
    assert_eq!(left[0].1, Template::standard());

    let missing = TemplateId(999);
    assert!(matches!(
        library.update_template(missing, &culto),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.delete_template(missing),
        Err(LibraryError::NotFound)
    ));

    let mut invalid = Template::standard();
    invalid.name = String::new();
    assert!(matches!(
        library.add_template(&invalid),
        Err(LibraryError::InvalidTemplate(TemplateError::Name))
    ));
    invalid.name = "Valido".to_owned();
    invalid.size = 0.5;
    assert!(matches!(
        library.add_template(&invalid),
        Err(LibraryError::InvalidTemplate(TemplateError::Size))
    ));
    let mut broken = Template::standard();
    broken.max_lines = 0;
    assert!(matches!(
        library.update_template(builtin, &broken),
        Err(LibraryError::InvalidTemplate(TemplateError::MaxLines))
    ));
    assert_eq!(library.templates().unwrap()[0].1, Template::standard());
}

#[test]
fn builtin_template_can_be_edited_but_not_deleted() {
    let mut library = memory();
    let id = library.templates().unwrap()[0].0;
    assert!(library.template_is_builtin(id).unwrap());
    assert!(matches!(
        library.delete_template(id),
        Err(LibraryError::Protected)
    ));
    assert_eq!(library.templates().unwrap().len(), 1);

    let mut renamed = Template::standard();
    renamed.name = "Principal".to_owned();
    renamed.uppercase = true;
    library.update_template(id, &renamed).unwrap();
    assert!(matches!(
        library.delete_template(id),
        Err(LibraryError::Protected)
    ));
    let stored = library.templates().unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].0, id);
    assert_eq!(stored[0].1, renamed);

    let extra = library.add_template(&named_template("Extra")).unwrap();
    assert!(!library.template_is_builtin(extra).unwrap());
    assert!(library.template_is_builtin(id).unwrap());
    library.delete_template(extra).unwrap();
    assert!(matches!(
        library.delete_template(id),
        Err(LibraryError::Protected)
    ));
    assert!(matches!(
        library.template_is_builtin(TemplateId(999)),
        Err(LibraryError::NotFound)
    ));
    assert_eq!(library.templates().unwrap()[0].1.name, "Principal");
    assert!(matches!(
        library.delete_template(TemplateId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn template_names_are_unique() {
    let mut library = memory();
    let builtin = library.templates().unwrap()[0].0;
    let padrao = Template::standard();
    assert!(matches!(
        library.add_template(&padrao),
        Err(LibraryError::Duplicate(ref name)) if name == &padrao.name
    ));

    let noite = named_template("Noite");
    let noite_id = library.add_template(&noite).unwrap();
    assert!(matches!(
        library.add_template(&noite),
        Err(LibraryError::Duplicate(ref name)) if name == "Noite"
    ));
    // The unique index is SQLite's binary collation, so case differs.
    library.add_template(&named_template("noite")).unwrap();

    let manha = named_template("Manhã");
    let manha_id = library.add_template(&manha).unwrap();
    let mut taken = manha;
    taken.name = "Noite".to_owned();
    assert!(matches!(
        library.update_template(manha_id, &taken),
        Err(LibraryError::Duplicate(ref name)) if name == "Noite"
    ));
    let names = template_names(&library);
    assert!(names.contains(&"Manhã".to_owned()));
    assert_eq!(names.iter().filter(|name| *name == "Noite").count(), 1);

    library.update_template(noite_id, &noite).unwrap();

    let mut stolen = Template::standard();
    stolen.name = "Noite".to_owned();
    assert!(matches!(
        library.update_template(builtin, &stolen),
        Err(LibraryError::Duplicate(ref name)) if name == "Noite"
    ));
    assert_eq!(
        library.templates().unwrap()[0].1.name,
        Template::standard().name
    );
}

#[test]
fn event_and_item_templates_clear_when_the_template_is_deleted() {
    let mut library = memory();
    let event = library.create_event("2026-11-28", "Culto").unwrap();
    let song = library.add_song(&full_song()).unwrap();
    let item = library.add_item(event, song).unwrap();
    assert_eq!(library.event_template(event).unwrap(), None);
    assert_eq!(library.item_template(item).unwrap(), None);

    let template = library.add_template(&named_template("Noite")).unwrap();
    library.set_event_template(event, Some(template)).unwrap();
    library.set_item_template(item, Some(template)).unwrap();
    assert_eq!(library.event_template(event).unwrap(), Some(template));
    assert_eq!(library.item_template(item).unwrap(), Some(template));

    library.set_event_template(event, None).unwrap();
    library.set_item_template(item, None).unwrap();
    assert_eq!(library.event_template(event).unwrap(), None);
    assert_eq!(library.item_template(item).unwrap(), None);

    library.set_event_template(event, Some(template)).unwrap();
    library.set_item_template(item, Some(template)).unwrap();
    library.delete_template(template).unwrap();
    assert_eq!(library.event_template(event).unwrap(), None);
    assert_eq!(library.item_template(item).unwrap(), None);
    assert_eq!(library.event(event).unwrap().name, "Culto");
    assert_eq!(song_rows(&library, event)[0].id, item);
    assert_eq!(song_rows(&library, event)[0].song, song);

    let builtin = library.templates().unwrap()[0].0;
    library.set_event_template(event, Some(builtin)).unwrap();
    assert!(matches!(
        library.set_event_template(event, Some(TemplateId(999))),
        Err(LibraryError::NotFound)
    ));
    assert_eq!(library.event_template(event).unwrap(), Some(builtin));
    assert!(matches!(
        library.set_item_template(ItemId(999), Some(builtin)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_event_template(EventId(999), None),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.event_template(EventId(999)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.item_template(ItemId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn templates_list_the_standard_name_first_then_by_name() {
    let mut library = memory();
    let builtin = library.templates().unwrap()[0].0;
    let standard = Template::standard().name;
    library.add_template(&named_template("Zebra")).unwrap();
    library.add_template(&named_template("alpha")).unwrap();
    library.add_template(&named_template("Meio")).unwrap();
    assert_eq!(
        template_names(&library),
        vec![
            standard.clone(),
            "Meio".to_owned(),
            "Zebra".to_owned(),
            "alpha".to_owned(),
        ]
    );

    let mut renamed = Template::standard();
    renamed.name = "zzz".to_owned();
    library.update_template(builtin, &renamed).unwrap();
    library.add_template(&Template::standard()).unwrap();
    assert_eq!(
        template_names(&library),
        vec![
            standard,
            "Meio".to_owned(),
            "Zebra".to_owned(),
            "alpha".to_owned(),
            "zzz".to_owned(),
        ]
    );
    assert!(matches!(
        library.delete_template(builtin),
        Err(LibraryError::Protected)
    ));
}

#[test]
fn v2_database_migrates_to_v3_keeping_its_data() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = full_song();
    let file = patmos_core::write(&song);
    let song_id;
    let event_id;
    let item_id;
    let media_id;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(super::MIGRATIONS[0].sql).unwrap();
        conn.execute_batch(super::MIGRATIONS[1].sql).unwrap();
        conn.pragma_update(None, "user_version", 2i64).unwrap();
        conn.execute(
            "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
             VALUES ('Graça', 'Cantor Exemplo', 'legacy', ?1, 1, 0, 0)",
            [&file],
        )
        .unwrap();
        song_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement) VALUES (?1, 0, ?2, NULL)",
            rusqlite::params![event_id, song_id],
        )
        .unwrap();
        item_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO media (kind, name, file, width, height, duration_ms, sha256, added_at)
             VALUES ('image', 'fundo.png', 'abc-fundo.png', 2, 3, NULL, 'abc', 1)",
            [],
        )
        .unwrap();
        media_id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE events SET background_media = ?1 WHERE id = ?2",
            rusqlite::params![media_id, event_id],
        )
        .unwrap();
        conn.execute(
            "UPDATE items SET background_media = ?1 WHERE id = ?2",
            rusqlite::params![media_id, item_id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, ?2, 'detour', 4, 1, 2, 0, 1, 0, 0)",
            rusqlite::params![event_id, item_id],
        )
        .unwrap();
    }

    let (padrao, added) = {
        let mut library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        let events = library.events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, EventId(event_id));
        assert_eq!(events[0].date, "2026-11-28");
        assert_eq!(events[0].name, "Culto");
        let items = song_rows(&library, EventId(event_id));
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, ItemId(item_id));
        assert_eq!(items[0].song, SongId(song_id));
        assert!(items[0].arrangement.is_none());
        let media = library.media().unwrap();
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].id, MediaId(media_id));
        assert_eq!(media[0].kind, MediaKind::Image);
        assert_eq!(media[0].name, "fundo.png");
        assert_eq!(media[0].width, Some(2));
        assert_eq!(media[0].height, Some(3));
        assert_eq!(media[0].duration_ms, None);
        assert_eq!(
            library.event_background(EventId(event_id)).unwrap(),
            Some(MediaId(media_id))
        );
        assert_eq!(
            library.item_background(ItemId(item_id)).unwrap(),
            Some(MediaId(media_id))
        );
        let state = library.load_state().unwrap().unwrap();
        assert_eq!(state.event, EventId(event_id));
        assert_eq!(state.live_item, Some(ItemId(item_id)));
        assert_eq!(
            state.position,
            Position::Detour {
                section: 1,
                slide: 2,
                left: 4,
            }
        );
        assert_eq!(
            state.clear,
            Clear {
                black: false,
                text: true,
                background: false,
            }
        );
        assert!(!state.preview_mode);

        let templates = library.templates().unwrap();
        assert_eq!(templates.len(), 1);
        assert_eq!(templates[0].1, Template::standard());
        assert_eq!(library.event_template(EventId(event_id)).unwrap(), None);
        assert_eq!(library.item_template(ItemId(item_id)).unwrap(), None);

        let added = library.add_template(&named_template("Noite")).unwrap();
        library
            .set_event_template(EventId(event_id), Some(added))
            .unwrap();
        library
            .set_item_template(ItemId(item_id), Some(templates[0].0))
            .unwrap();
        (templates[0].0, added)
    };

    {
        let library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        assert_eq!(
            library.event_background(EventId(event_id)).unwrap(),
            Some(MediaId(media_id))
        );
        assert_eq!(
            library.item_background(ItemId(item_id)).unwrap(),
            Some(MediaId(media_id))
        );
        let templates = library.templates().unwrap();
        assert_eq!(templates.len(), 2);
        assert_eq!(templates[0].0, padrao);
        assert_eq!(templates[0].1, Template::standard());
        assert_eq!(templates[1].0, added);
        assert_eq!(templates[1].1.name, "Noite");
        assert_eq!(
            library.event_template(EventId(event_id)).unwrap(),
            Some(added)
        );
        assert_eq!(
            library.item_template(ItemId(item_id)).unwrap(),
            Some(padrao)
        );
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    // Open applies every later migration, through the current schema.
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

fn timing_of(
    slides: &[((usize, usize), u32)],
    overrides: &[((usize, usize), u32)],
    instrumentals: &[(usize, u32)],
) -> Timing {
    Timing {
        slides: slides.iter().copied().collect(),
        overrides: overrides.iter().copied().collect(),
        instrumentals: instrumentals.iter().copied().collect(),
    }
}

fn song_and_item(library: &mut Library) -> (SongId, ItemId) {
    let song = library.add_song(&full_song()).unwrap();
    let event = library.create_event("2026-11-28", "Culto").unwrap();
    let item = library.add_item(event, song).unwrap();
    (song, item)
}

fn timing_row_count(path: &Path) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row("SELECT COUNT(*) FROM timings", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn timing_round_trips_for_a_song_and_an_item() {
    let mut library = memory();
    let (song, item) = song_and_item(&mut library);
    let (other, _) = song_and_item(&mut library);
    // Stored integers, including ones `Timing::duration` would clamp. The library keeps the text.
    let song_timing = timing_of(
        &[((0, 0), 50), ((1, 2), 4_500)],
        &[((3, 1), 200_000)],
        &[(4, 800)],
    );
    let item_timing = timing_of(&[((0, 0), 3_000)], &[], &[(1, 5_000)]);
    let other_timing = timing_of(&[], &[((0, 0), 1_200)], &[]);

    library.set_timing(song, None, &song_timing).unwrap();
    library.set_timing(song, Some(item), &item_timing).unwrap();
    library.set_timing(other, None, &other_timing).unwrap();

    assert_eq!(library.timing(song, None).unwrap(), song_timing);
    assert_eq!(library.timing(song, Some(item)).unwrap(), item_timing);
    assert_eq!(library.timing(other, None).unwrap(), other_timing);
}

#[test]
fn set_timing_twice_keeps_one_row_including_the_null_scope() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let first = timing_of(&[((0, 0), 1_000)], &[], &[]);
    let second = timing_of(&[((0, 0), 1_800)], &[((1, 0), 2_400)], &[(2, 900)]);
    let first_item = timing_of(&[], &[], &[(0, 3_000)]);
    let second_item = timing_of(&[((1, 1), 4_000)], &[], &[]);
    let song;
    let item;
    {
        let mut library = Library::open(&path).unwrap();
        let created = song_and_item(&mut library);
        song = created.0;
        item = created.1;
        library.set_timing(song, None, &first).unwrap();
        library.set_timing(song, None, &second).unwrap();
        library.set_timing(song, Some(item), &first_item).unwrap();
        library.set_timing(song, Some(item), &second_item).unwrap();
        assert_eq!(library.timing(song, None).unwrap(), second);
        assert_eq!(library.timing(song, Some(item)).unwrap(), second_item);
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let null_rows: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM timings WHERE song_id = ?1 AND item_id IS NULL",
            [song.0],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(null_rows, 1);
    let item_rows: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM timings WHERE song_id = ?1 AND item_id = ?2",
            rusqlite::params![song.0, item.0],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(item_rows, 1);
    // A second NULL row for this song is rejected. UNIQUE(song_id, item_id) would allow it.
    let rejected = conn.execute(
        "INSERT INTO timings (song_id, item_id, data) VALUES (?1, NULL, 's 0 0 999')",
        [song.0],
    );
    let message = rejected.unwrap_err().to_string();
    assert!(message.contains("UNIQUE"), "{message}");
}

#[test]
fn timing_for_a_scope_with_no_row_is_empty() {
    let mut library = memory();
    let (song, item) = song_and_item(&mut library);
    let sample = timing_of(&[((0, 0), 1_000)], &[], &[]);

    assert_eq!(library.timing(song, None).unwrap(), Timing::default());
    assert_eq!(library.timing(song, Some(item)).unwrap(), Timing::default());
    assert!(matches!(
        library.timing(SongId(999), None),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.timing(song, Some(ItemId(999))),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_timing(SongId(999), None, &sample),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_timing(song, Some(ItemId(999)), &sample),
        Err(LibraryError::NotFound)
    ));
    assert_eq!(library.timing(song, None).unwrap(), Timing::default());

    library.set_timing(song, None, &sample).unwrap();
    assert_eq!(library.timing(song, Some(item)).unwrap(), Timing::default());
}

#[test]
fn deleting_a_song_or_item_cascades_its_timing() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song_timing = timing_of(&[((0, 0), 1_000)], &[], &[]);
    let item_timing = timing_of(&[], &[], &[(0, 2_000)]);
    let kept_timing = timing_of(&[((1, 0), 3_000)], &[((2, 1), 4_000)], &[(5, 5_000)]);
    let song;
    let item;
    let kept;
    {
        let mut library = Library::open(&path).unwrap();
        let created = song_and_item(&mut library);
        song = created.0;
        item = created.1;
        let (kept_song, _) = song_and_item(&mut library);
        kept = kept_song;
        library.set_timing(song, None, &song_timing).unwrap();
        library.set_timing(song, Some(item), &item_timing).unwrap();
        library.set_timing(kept, None, &kept_timing).unwrap();
        library.remove_item(item).unwrap();
    }
    // The item row is gone. The song's own timing and the other song's timing remain.
    assert_eq!(timing_row_count(&path), 2);
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        let item_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM timings WHERE item_id = ?1",
                [item.0],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(item_rows, 0);
    }
    {
        let mut library = Library::open(&path).unwrap();
        assert_eq!(library.timing(song, None).unwrap(), song_timing);
        assert!(matches!(
            library.timing(song, Some(item)),
            Err(LibraryError::NotFound)
        ));
        // Both of this song's rows go, including an item timing that is still stored.
        let doomed = song_and_item(&mut library);
        library.set_timing(doomed.0, None, &song_timing).unwrap();
        library
            .set_timing(doomed.0, Some(doomed.1), &item_timing)
            .unwrap();
        library.delete_song(doomed.0).unwrap();
        library.delete_song(song).unwrap();
        assert_eq!(library.timing(kept, None).unwrap(), kept_timing);
    }
    assert_eq!(timing_row_count(&path), 1);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let owner: i64 = conn
        .query_row("SELECT song_id FROM timings", [], |row| row.get(0))
        .unwrap();
    assert_eq!(owner, kept.0);
    let scope: Option<i64> = conn
        .query_row("SELECT item_id FROM timings", [], |row| row.get(0))
        .unwrap();
    assert_eq!(scope, None);
}

#[test]
fn stored_timing_that_does_not_parse_is_invalid() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = {
        let mut library = Library::open(&path).unwrap();
        library.add_song(&full_song()).unwrap()
    };
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO timings (song_id, item_id, data) VALUES (?1, NULL, 'nope')",
            [song.0],
        )
        .unwrap();
    }
    let library = Library::open(&path).unwrap();
    assert!(matches!(
        library.timing(song, None),
        Err(LibraryError::InvalidTiming(TimingError { line: 1 }))
    ));
}

#[test]
fn v3_database_migrates_to_v4_keeping_its_data() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = full_song();
    let file = patmos_core::write(&song);
    let night = named_template("Noite");
    let song_id;
    let event_id;
    let item_id;
    let media_id;
    let padrao;
    let added;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(super::MIGRATIONS[0].sql).unwrap();
        conn.execute_batch(super::MIGRATIONS[1].sql).unwrap();
        conn.execute_batch(super::MIGRATIONS[2].sql).unwrap();
        super::template::insert_standard(&conn).unwrap();
        padrao = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO templates (name, data, builtin) VALUES ('Noite', ?1, 0)",
            [patmos_core::template::write(&night)],
        )
        .unwrap();
        added = conn.last_insert_rowid();
        conn.pragma_update(None, "user_version", 3i64).unwrap();
        conn.execute(
            "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
             VALUES ('Graça', 'Cantor Exemplo', 'legacy', ?1, 1, 0, 0)",
            [&file],
        )
        .unwrap();
        song_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement) VALUES (?1, 0, ?2, NULL)",
            rusqlite::params![event_id, song_id],
        )
        .unwrap();
        item_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO media (kind, name, file, width, height, duration_ms, sha256, added_at)
             VALUES ('image', 'fundo.png', 'abc-fundo.png', 2, 3, NULL, 'abc', 1)",
            [],
        )
        .unwrap();
        media_id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE events SET background_media = ?1, template_id = ?2 WHERE id = ?3",
            rusqlite::params![media_id, added, event_id],
        )
        .unwrap();
        conn.execute(
            "UPDATE items SET background_media = ?1, template_id = ?2 WHERE id = ?3",
            rusqlite::params![media_id, padrao, item_id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, ?2, 'detour', 4, 1, 2, 0, 1, 0, 0)",
            rusqlite::params![event_id, item_id],
        )
        .unwrap();
    }

    let song_timing = timing_of(&[((0, 0), 1_000)], &[((1, 0), 2_500)], &[(2, 800)]);
    let item_timing = timing_of(&[((1, 0), 1_500)], &[], &[]);
    {
        let mut library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        let events = library.events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, EventId(event_id));
        assert_eq!(events[0].date, "2026-11-28");
        assert_eq!(events[0].name, "Culto");
        let items = song_rows(&library, EventId(event_id));
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, ItemId(item_id));
        assert_eq!(items[0].song, SongId(song_id));
        assert!(items[0].arrangement.is_none());
        let media = library.media().unwrap();
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].id, MediaId(media_id));
        assert_eq!(media[0].kind, MediaKind::Image);
        assert_eq!(media[0].name, "fundo.png");
        assert_eq!(
            library.event_background(EventId(event_id)).unwrap(),
            Some(MediaId(media_id))
        );
        assert_eq!(
            library.item_background(ItemId(item_id)).unwrap(),
            Some(MediaId(media_id))
        );
        let state = library.load_state().unwrap().unwrap();
        assert_eq!(state.event, EventId(event_id));
        assert_eq!(state.live_item, Some(ItemId(item_id)));
        assert_eq!(
            state.position,
            Position::Detour {
                section: 1,
                slide: 2,
                left: 4,
            }
        );
        assert_eq!(
            state.clear,
            Clear {
                black: false,
                text: true,
                background: false,
            }
        );
        assert!(!state.preview_mode);
        let templates = library.templates().unwrap();
        assert_eq!(templates.len(), 2);
        assert_eq!(templates[0].0, TemplateId(padrao));
        assert_eq!(templates[0].1, Template::standard());
        assert_eq!(templates[1].0, TemplateId(added));
        assert_eq!(templates[1].1, night);
        assert_eq!(
            library.event_template(EventId(event_id)).unwrap(),
            Some(TemplateId(added))
        );
        assert_eq!(
            library.item_template(ItemId(item_id)).unwrap(),
            Some(TemplateId(padrao))
        );
        assert_eq!(
            library.timing(SongId(song_id), None).unwrap(),
            Timing::default()
        );
        assert_eq!(
            library
                .timing(SongId(song_id), Some(ItemId(item_id)))
                .unwrap(),
            Timing::default()
        );

        library
            .set_timing(SongId(song_id), None, &song_timing)
            .unwrap();
        library
            .set_timing(SongId(song_id), Some(ItemId(item_id)), &item_timing)
            .unwrap();
    }

    {
        let library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        assert_eq!(library.timing(SongId(song_id), None).unwrap(), song_timing);
        assert_eq!(
            library
                .timing(SongId(song_id), Some(ItemId(item_id)))
                .unwrap(),
            item_timing
        );
        assert_eq!(
            library.event_template(EventId(event_id)).unwrap(),
            Some(TemplateId(added))
        );
        assert_eq!(library.templates().unwrap().len(), 2);
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let index: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'timings_scope'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(index, 1);
}

#[test]
fn remote_crud_and_setting_round_trip() {
    let mut library = memory();
    assert_eq!(library.setting("remote_enabled").unwrap(), None);
    library.set_setting("remote_enabled", "1").unwrap();
    assert_eq!(
        library.setting("remote_enabled").unwrap().as_deref(),
        Some("1")
    );
    library.set_setting("remote_enabled", "0").unwrap();
    assert_eq!(
        library.setting("remote_enabled").unwrap().as_deref(),
        Some("0")
    );
    library.set_setting("remote_port", "8094").unwrap();
    assert_eq!(
        library.setting("remote_port").unwrap().as_deref(),
        Some("8094")
    );
    assert_eq!(
        library.setting("remote_enabled").unwrap().as_deref(),
        Some("0")
    );

    let before = super::unix_secs();
    let id = library.add_remote("Celular do Lucas", "hash-1").unwrap();
    let after = super::unix_secs();
    let listed = library.remotes().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].name, "Celular do Lucas");
    assert!(listed[0].created_at >= before && listed[0].created_at <= after);
    assert_eq!(listed[0].last_seen, None);
    assert_eq!(listed[0].scope, super::RemoteScope::Control);
    assert_eq!(library.remote_by_token_hash("hash-1").unwrap(), Some(id));
    assert_eq!(library.remote_by_token_hash("missing").unwrap(), None);

    library.touch_remote(id, 1_700_000_000).unwrap();
    let seen = library.remotes().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].id, id);
    assert_eq!(seen[0].created_at, listed[0].created_at);
    assert_eq!(seen[0].last_seen, Some(1_700_000_000));

    library.revoke_remote(id).unwrap();
    assert!(library.remotes().unwrap().is_empty());
    assert_eq!(library.remote_by_token_hash("hash-1").unwrap(), None);
    assert!(matches!(
        library.touch_remote(id, 1),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.revoke_remote(id),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.touch_remote(RemoteId(99), 1),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.revoke_remote(RemoteId(99)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn duplicate_token_hash_is_rejected() {
    let mut library = memory();
    let first = library.add_remote("A", "same-hash").unwrap();
    let err = library.add_remote("B", "same-hash").unwrap_err();
    let message = err.to_string();
    assert!(message.contains("UNIQUE"), "{message}");
    let listed = library.remotes().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, first);
    assert_eq!(listed[0].name, "A");
    assert_eq!(
        library.remote_by_token_hash("same-hash").unwrap(),
        Some(first)
    );
}

#[test]
fn v4_database_migrates_to_v5_keeping_its_data() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = full_song();
    let file = patmos_core::write(&song);
    let song_id;
    let event_id;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(super::MIGRATIONS[0].sql).unwrap();
        conn.execute_batch(super::MIGRATIONS[1].sql).unwrap();
        conn.execute_batch(super::MIGRATIONS[2].sql).unwrap();
        super::template::insert_standard(&conn).unwrap();
        conn.execute_batch(super::MIGRATIONS[3].sql).unwrap();
        conn.pragma_update(None, "user_version", 4i64).unwrap();
        conn.execute(
            "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
             VALUES ('Graça', 'Cantor Exemplo', 'legacy', ?1, 1, 0, 0)",
            [&file],
        )
        .unwrap();
        song_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
    }

    {
        let mut library = Library::open(&path).unwrap();
        assert_eq!(library.get_song(SongId(song_id)).unwrap(), song);
        let events = library.events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, EventId(event_id));
        assert_eq!(events[0].date, "2026-11-28");
        assert_eq!(events[0].name, "Culto");

        let remote = library.add_remote("Celular", "abc123").unwrap();
        library.set_setting("remote_enabled", "1").unwrap();
        let remotes = library.remotes().unwrap();
        assert_eq!(remotes.len(), 1);
        assert_eq!(remotes[0].id, remote);
        assert_eq!(remotes[0].name, "Celular");
        assert_eq!(remotes[0].last_seen, None);
        assert_eq!(
            library.remote_by_token_hash("abc123").unwrap(),
            Some(remote)
        );
        assert_eq!(
            library.setting("remote_enabled").unwrap().as_deref(),
            Some("1")
        );
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name IN ('remotes', 'settings')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(tables, 2);
}

fn column_names(conn: &rusqlite::Connection, table: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .unwrap();
    stmt.query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .map(|name| name.unwrap())
        .collect()
}

/// Migrations through run-order kinds, which is `user_version` 6. The caller inserts rows.
fn build_v6(conn: &rusqlite::Connection) {
    build_v5(conn);
    conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
    conn.execute_batch(super::MIGRATIONS[5].sql).unwrap();
    conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    conn.pragma_update(None, "user_version", 6i64).unwrap();
}

/// Migrations through the background override, which is `user_version` 7.
fn build_v7(conn: &rusqlite::Connection) {
    build_v6(conn);
    conn.execute_batch(super::MIGRATIONS[6].sql).unwrap();
    conn.pragma_update(None, "user_version", 7i64).unwrap();
}

/// Migrations through remotes, which is `user_version` 5. The caller inserts rows.
fn build_v5(conn: &rusqlite::Connection) {
    conn.execute_batch(super::MIGRATIONS[0].sql).unwrap();
    conn.execute_batch(super::MIGRATIONS[1].sql).unwrap();
    conn.execute_batch(super::MIGRATIONS[2].sql).unwrap();
    super::template::insert_standard(conn).unwrap();
    conn.execute_batch(super::MIGRATIONS[3].sql).unwrap();
    conn.execute_batch(super::MIGRATIONS[4].sql).unwrap();
    conn.pragma_update(None, "user_version", 5i64).unwrap();
}

#[test]
fn v5_database_migrates_to_v6_keeping_rows_columns_timings_and_state() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let song = full_song();
    let file = patmos_core::write(&song);
    let before_columns;
    let song_id;
    let event_id;
    let first_id;
    let second_id;
    let media_id;
    let template_id;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v5(&conn);
        conn.execute(
            "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
             VALUES ('Graça', 'Cantor Exemplo', 'legacy', ?1, 1, 0, 0)",
            [&file],
        )
        .unwrap();
        song_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO templates (name, data, builtin) VALUES ('Noite', ?1, 0)",
            [patmos_core::template::write(&named_template("Noite"))],
        )
        .unwrap();
        template_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO media (kind, name, file, width, height, duration_ms, sha256, added_at)
             VALUES ('image', 'fundo.png', 'abc-fundo.png', 2, 3, NULL, 'abc', 1)",
            [],
        )
        .unwrap();
        media_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement)
             VALUES (?1, 0, ?2, NULL)",
            rusqlite::params![event_id, song_id],
        )
        .unwrap();
        first_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement)
             VALUES (?1, 1, ?2, '')",
            rusqlite::params![event_id, song_id],
        )
        .unwrap();
        second_id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE items SET background_media = ?1, template_id = ?2 WHERE id = ?3",
            rusqlite::params![media_id, template_id, first_id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO timings (song_id, item_id, data) VALUES (?1, ?2, 's 0 0 1000\n')",
            rusqlite::params![song_id, first_id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, ?2, 'row', 1, 0, 0, 1, 0, 0, 0)",
            rusqlite::params![event_id, first_id],
        )
        .unwrap();
        conn.execute_batch("CREATE INDEX items_event ON items(event_id)")
            .unwrap();
        before_columns = column_names(&conn, "items");
    }

    let library = Library::open(&path).unwrap();
    let items = song_rows(&library, EventId(event_id));
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, ItemId(first_id));
    assert_eq!(items[0].song, SongId(song_id));
    assert_eq!(items[0].arrangement, None);
    assert_eq!(items[1].id, ItemId(second_id));
    assert_eq!(items[1].arrangement, Some(vec![]));
    assert_eq!(
        library.item_background(ItemId(first_id)).unwrap(),
        Some(MediaId(media_id))
    );
    assert_eq!(
        library.item_template(ItemId(first_id)).unwrap(),
        Some(TemplateId(template_id))
    );
    let timing = library
        .timing(SongId(song_id), Some(ItemId(first_id)))
        .unwrap();
    assert_eq!(timing.slides.get(&(0, 0)), Some(&1000));
    let state = library.load_state().unwrap().unwrap();
    assert_eq!(state.event, EventId(event_id));
    assert_eq!(state.live_item, Some(ItemId(first_id)));
    assert_eq!(state.position, Position::Row(1));
    assert!(state.clear.black);
    assert_eq!(state.background_override, None);
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let after = column_names(&conn, "items");
    for name in &before_columns {
        assert!(after.contains(name), "lost column {name}; now {after:?}");
    }
    for name in [
        "kind",
        "media_id",
        "video_end",
        "deck_name",
        "deck_interval_ms",
        "deck_loop",
    ] {
        assert!(after.contains(&name.to_owned()), "missing {name}");
    }
    let kind: String = conn
        .query_row("SELECT kind FROM items WHERE id = ?1", [first_id], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(kind, "song");
    let index: String = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'items_event'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(index.contains("items"), "{index}");
    let decks: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'decks'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(decks, 1);
    let timing_item: i64 = conn
        .query_row(
            "SELECT item_id FROM timings WHERE song_id = ?1",
            [song_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(timing_item, first_id);
    let live: i64 = conn
        .query_row("SELECT live_item FROM state WHERE id = 1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(live, first_id);
}

#[test]
fn a_failing_foreign_key_check_rolls_v6_back_to_v5() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        // rusqlite enforces foreign keys; the dangling song id is the check we want v6 to catch.
        conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
        build_v5(&conn);
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        let event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, song_id, arrangement) VALUES (?1, 0, 42, NULL)",
            [event_id],
        )
        .unwrap();
        let item_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO timings (song_id, item_id, data) VALUES (42, ?1, 's 0 0 1000\n')",
            [item_id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, ?2, 'row', 0, 0, 0, 0, 0, 0, 0)",
            rusqlite::params![event_id, item_id],
        )
        .unwrap();
    }

    match Library::open(&path) {
        Err(LibraryError::Migration(_)) => {}
        Err(err) => panic!("expected a rolled-back migration, got {err}"),
        Ok(_) => panic!("a broken foreign key must not migrate"),
    }

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, 5);
    let columns = column_names(&conn, "items");
    assert!(!columns.iter().any(|name| name == "kind"));
    let songs: i64 = conn
        .query_row("SELECT song_id FROM items", [], |row| row.get(0))
        .unwrap();
    assert_eq!(songs, 42);
    let timings: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM timings WHERE item_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(timings, 1);
    let state_rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM state", [], |row| row.get(0))
        .unwrap();
    assert_eq!(state_rows, 1);
    let decks: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'deck_images'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(decks, 0);
}

#[test]
fn v6_database_opens_with_a_null_background_override() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let event_id;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v6(&conn);
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO state (
                id, event_id, live_item, pos_kind, pos_row, pos_section, pos_slide,
                black, clear_text, clear_background, preview_mode
             ) VALUES (1, ?1, NULL, 'row', 0, 0, 0, 0, 0, 0, 0)",
            [event_id],
        )
        .unwrap();
        let columns = column_names(&conn, "state");
        assert!(columns.iter().all(|name| name != "background_override"));
    }

    let mut library = Library::open(&path).unwrap();
    let mut state = library.load_state().unwrap().unwrap();
    assert_eq!(state.event, EventId(event_id));
    assert_eq!(state.background_override, None);

    let image = root.path().join("fundo.png");
    write_rgb(&image, 2, 2, [4, 5, 6]);
    let media = library.import_media(&image).unwrap();
    state.background_override = Some(media);
    library.save_state(&state).unwrap();
    assert_eq!(
        library.load_state().unwrap().unwrap().background_override,
        Some(media)
    );

    state.background_override = None;
    library.save_state(&state).unwrap();
    assert_eq!(
        library.load_state().unwrap().unwrap().background_override,
        None
    );

    state.background_override = Some(media);
    library.save_state(&state).unwrap();
    library.delete_media(media).unwrap();
    assert_eq!(
        library.load_state().unwrap().unwrap().background_override,
        None
    );
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let columns = column_names(&conn, "state");
    assert!(columns.iter().any(|name| name == "background_override"));
}

#[test]
fn run_order_stores_every_kind_and_refuses_the_wrong_one() {
    let root = tempfile::tempdir().unwrap();
    let image_path = root.path().join("slide.png");
    let other_path = root.path().join("other.png");
    let video_path = root.path().join("clip.mp4");
    write_rgb(&image_path, 2, 2, [1, 2, 3]);
    write_rgb(&other_path, 2, 2, [4, 5, 6]);
    std::fs::write(&video_path, b"not-a-real-video").unwrap();

    let mut library = memory();
    let event = library.create_event("2026-11-28", "Culto").unwrap();
    let song = library.add_song(&full_song()).unwrap();
    let image = library.import_media(&image_path).unwrap();
    let other = library.import_media(&other_path).unwrap();
    let video = library.import_media(&video_path).unwrap();

    let song_item = library.add_item(event, song).unwrap();
    assert!(matches!(
        library.add_video_item(event, image),
        Err(LibraryError::WrongMediaKind)
    ));
    let video_item = library.add_video_item(event, video).unwrap();
    library
        .set_video_end(video_item, super::VideoEnd::Loop)
        .unwrap();
    assert!(matches!(
        library.set_video_end(song_item, super::VideoEnd::Hold),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.add_deck_item(event, "Avisos", &[]),
        Err(LibraryError::EmptyDeck)
    ));
    assert!(matches!(
        library.add_deck_item(event, "Avisos", &[video]),
        Err(LibraryError::WrongMediaKind)
    ));
    let deck = library
        .add_deck_item(event, "Avisos", &[image, other])
        .unwrap();
    assert!(matches!(
        library.update_deck(deck, "Avisos", &[], &[], None, false),
        Err(LibraryError::EmptyDeck)
    ));
    library
        .update_deck(deck, "Avisos da noite", &[other], &[], Some(8_000), true)
        .unwrap();

    assert!(matches!(
        library.set_item_arrangement(video_item, None),
        Err(LibraryError::NotSong)
    ));
    assert!(matches!(
        library.timing(song, Some(video_item)),
        Err(LibraryError::NotSong)
    ));
    assert!(matches!(
        library.set_timing(song, Some(deck), &Timing::default()),
        Err(LibraryError::NotSong)
    ));
    assert!(matches!(
        library.item_template(deck),
        Err(LibraryError::NotSong)
    ));
    assert!(matches!(
        library.set_item_template(video_item, None),
        Err(LibraryError::NotSong)
    ));

    let order = library.run_order(event).unwrap();
    assert_eq!(order.len(), 3);
    assert!(matches!(
        &order[0],
        super::RunItem::Song(item) if item.id == song_item && item.song == song
    ));
    assert!(matches!(
        &order[1],
        super::RunItem::Video(item)
            if item.id == video_item && item.media == video && item.end == super::VideoEnd::Loop
    ));
    assert!(matches!(
        &order[2],
        super::RunItem::Deck(item)
            if item.id == deck
                && item.name == "Avisos da noite"
                && item.images == vec![other]
                && item.interval_ms == Some(8_000)
                && item.looping
    ));

    assert_eq!(library.media_run_order_uses(video).unwrap(), 1);
    assert_eq!(library.media_run_order_uses(other).unwrap(), 1);
    assert_eq!(library.media_run_order_uses(image).unwrap(), 0);

    library.delete_media(video).unwrap();
    let after_video = library.run_order(event).unwrap();
    assert_eq!(after_video.len(), 2);
    assert_eq!(after_video[0].id(), song_item);
    assert_eq!(after_video[1].id(), deck);

    library.delete_media(other).unwrap();
    let after_deck = library.run_order(event).unwrap();
    assert_eq!(after_deck.len(), 1);
    assert_eq!(after_deck[0].id(), song_item);

    write_rgb(&other_path, 2, 2, [4, 5, 6]);
    let again = library.import_media(&other_path).unwrap();
    let kept = library
        .add_deck_item(event, "Dois", &[image, again])
        .unwrap();
    assert_eq!(library.media_run_order_uses(image).unwrap(), 0);
    library.delete_media(image).unwrap();
    let left = library.run_order(event).unwrap();
    assert_eq!(left.len(), 2);
    assert!(matches!(
        &left[1],
        super::RunItem::Deck(item) if item.id == kept && item.images == vec![again]
    ));
}

#[test]
fn replacing_the_obs_link_deletes_the_previous_read_token() {
    let mut library = memory();
    let phone = library.add_remote("OBS", "phone-hash").unwrap();
    let _first = library.replace_obs_link("obs-hash").unwrap();
    let second = library.replace_obs_link("obs-hash-2").unwrap();

    assert_eq!(library.remote_by_token_hash("obs-hash").unwrap(), None);
    assert_eq!(
        library.remote_by_token_hash("obs-hash-2").unwrap(),
        Some(second)
    );
    assert_eq!(
        library.remote_by_token_hash("phone-hash").unwrap(),
        Some(phone)
    );

    let link = library.obs_link().unwrap().unwrap();
    assert_eq!(link.id, second);
    assert_eq!(link.name, super::OBS_LINK_NAME);
    assert_eq!(link.scope, super::RemoteScope::Read);
    let (id, scope) = library.remote_auth("obs-hash-2").unwrap().unwrap();
    assert_eq!(id, second);
    assert_eq!(scope, super::RemoteScope::Read);

    let listed = library.remotes().unwrap();
    assert_eq!(listed.len(), 2);
    assert!(
        listed
            .iter()
            .any(|remote| remote.id == phone && remote.scope == super::RemoteScope::Control)
    );
    assert!(
        listed
            .iter()
            .any(|remote| remote.id == second && remote.scope == super::RemoteScope::Read)
    );
}

#[test]
fn v7_database_gains_control_scope_on_existing_remotes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v7(&conn);
        conn.execute(
            "INSERT INTO remotes (name, token_hash, created_at, last_seen)
             VALUES ('Celular', 'legacy-hash', 10, NULL)",
            [],
        )
        .unwrap();
        let columns = column_names(&conn, "remotes");
        assert!(columns.iter().all(|name| name != "scope"));
    }

    let mut library = Library::open(&path).unwrap();
    let remotes = library.remotes().unwrap();
    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0].name, "Celular");
    assert_eq!(remotes[0].scope, super::RemoteScope::Control);
    assert_eq!(
        library.remote_by_token_hash("legacy-hash").unwrap(),
        Some(remotes[0].id)
    );
    let link = library.replace_obs_link("obs-hash").unwrap();
    assert_eq!(library.obs_link().unwrap().unwrap().id, link);
    assert!(
        library
            .remote_by_token_hash("legacy-hash")
            .unwrap()
            .is_some()
    );
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let scope: String = conn
        .query_row(
            "SELECT scope FROM remotes WHERE token_hash = 'legacy-hash'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(scope, "control");
}

#[test]
fn rename_media_sets_the_display_name_and_leaves_the_file() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("slide.png");
    write_rgb(&image, 2, 2, [9, 8, 7]);
    let bytes = std::fs::read(&image).unwrap();
    let mut library = memory();
    let id = library.import_media(&image).unwrap();
    let before = library.get_media(id).unwrap();

    assert!(matches!(
        library.rename_media(id, "   ").unwrap_err(),
        LibraryError::EmptyName
    ));
    assert!(matches!(
        library.rename_media(MediaId(9_001), "Culto").unwrap_err(),
        LibraryError::NotFound
    ));
    assert_eq!(library.get_media(id).unwrap(), before);

    library.rename_media(id, "  Culto  ").unwrap();
    let after = library.get_media(id).unwrap();
    assert_eq!(after.name, "Culto");
    assert_eq!(after.path, before.path);
    assert_eq!(std::fs::read(&after.path).unwrap(), bytes);
}

#[test]
fn media_file_stays_inside_the_media_folder() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("slide.png");
    write_rgb(&image, 2, 2, [1, 2, 3]);
    let bytes = std::fs::read(&image).unwrap();
    let mut library = memory();
    let id = library.import_media(&image).unwrap();
    let stored = library.get_media(id).unwrap();
    assert_eq!(stored.name, "slide.png");
    let path = library.media_file(id).unwrap().unwrap();
    assert!(path.starts_with(library.media_dir().canonicalize().unwrap()));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    let outside = root.path().join("secret.txt");
    std::fs::write(&outside, b"nope").unwrap();
    std::fs::remove_file(&stored.path).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, &stored.path).unwrap();
        assert_eq!(library.media_file(id).unwrap(), None);
    }
    assert_eq!(library.media_file(MediaId(99)).unwrap(), None);
}

/// Migrations through the remote scope, which is `user_version` 8. The caller inserts rows.
fn build_v8(conn: &rusqlite::Connection) {
    build_v7(conn);
    conn.execute_batch(super::MIGRATIONS[7].sql).unwrap();
    conn.pragma_update(None, "user_version", 8i64).unwrap();
}

#[test]
fn v8_database_gets_one_original_version_per_song() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let first = full_song();
    let second = labeled_song();
    let (first_id, second_id, event_id, item_id);
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v8(&conn);
        for (song, key) in [(&first, "one"), (&second, "two")] {
            conn.execute(
                "INSERT INTO songs (title, artist, match_key, file, has_lyrics, unsynced, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 1, 0, 0)",
                rusqlite::params![song.title, song.artist, key, patmos_core::write(song)],
            )
            .unwrap();
        }
        first_id = 1;
        second_id = 2;
        conn.execute(
            "INSERT INTO events (date, name) VALUES ('2026-11-28', 'Culto')",
            [],
        )
        .unwrap();
        event_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO items (event_id, position, kind, song_id, arrangement)
             VALUES (?1, 0, 'song', 2, 'C V1')",
            [event_id],
        )
        .unwrap();
        item_id = conn.last_insert_rowid();
        assert!(column_names(&conn, "songs").contains(&"file".to_owned()));
    }

    let library = Library::open(&path).unwrap();
    assert_eq!(library.get_song(SongId(first_id)).unwrap(), first);
    assert_eq!(library.get_song(SongId(second_id)).unwrap(), second);
    for id in [first_id, second_id] {
        let versions = library.versions(SongId(id)).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].name, "Original");
        assert_eq!(versions[0].position, 0);
    }
    let rows = song_rows(&library, EventId(event_id));
    assert_eq!(rows[0].id, ItemId(item_id));
    assert_eq!(rows[0].version, None);
    assert_eq!(
        rows[0].arrangement,
        Some(vec![Step::Section(1), Step::Section(0)])
    );
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    assert!(!column_names(&conn, "songs").contains(&"file".to_owned()));
}

fn song_with_two_versions() -> (Library, SongId, super::VersionId, super::VersionId) {
    let mut library = memory();
    let song = library.add_song(&labeled_song()).unwrap();
    let original = library.versions(song).unwrap()[0].id;
    let mut short = labeled_song();
    short.sections.pop();
    short.arrangement = vec![Step::Section(0), Step::Section(1)];
    let second = library.create_version(song, "Curta", &short).unwrap();
    (library, song, original, second)
}

#[test]
fn a_new_song_has_an_original_version() {
    let mut library = memory();
    let song = library.add_song(&labeled_song()).unwrap();
    let versions = library.versions(song).unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].name, super::ORIGINAL_VERSION);
    assert_eq!(versions[0].song, song);
    assert_eq!(library.get_song(song).unwrap(), labeled_song());
}

#[test]
fn a_version_knows_its_song() {
    let (library, song, original, second) = song_with_two_versions();
    assert_eq!(library.song_of_version(original).unwrap(), song);
    assert_eq!(library.song_of_version(second).unwrap(), song);
    assert!(matches!(
        library.song_of_version(super::VersionId(9999)),
        Err(super::LibraryError::NotFound)
    ));
}

#[test]
fn versions_are_created_and_listed_in_order_with_their_own_text() {
    let (library, song, original, second) = song_with_two_versions();
    let names: Vec<String> = library
        .versions(song)
        .unwrap()
        .into_iter()
        .map(|version| version.name)
        .collect();
    assert_eq!(names, ["Original", "Curta"]);
    assert_eq!(
        library.get_version_song(original).unwrap().sections.len(),
        3
    );
    assert_eq!(library.get_version_song(second).unwrap().sections.len(), 2);
    assert_eq!(library.get_song(song).unwrap().sections.len(), 3);
}

#[test]
fn a_version_keeps_the_songs_title_and_artist_and_its_slide_rule() {
    let mut library = memory();
    let song = library.add_song(&labeled_song()).unwrap();
    let mut text = labeled_song();
    text.title = "Outro".to_owned();
    text.artist = "Alguém".to_owned();
    text.slide_rule = patmos_core::SlideRule::Paragraph;
    let id = library.create_version(song, "Parágrafo", &text).unwrap();
    let read = library.get_version_song(id).unwrap();
    assert_eq!(read.title, "Peça");
    assert_eq!(read.artist, "Banda");
    assert_eq!(read.slide_rule, patmos_core::SlideRule::Paragraph);
    let listed = library.versions(song).unwrap();
    assert_eq!(listed[1].rule, patmos_core::SlideRule::Paragraph);
    assert_eq!(listed[0].rule, patmos_core::SlideRule::default());
}

#[test]
fn copying_a_version_copies_its_text() {
    let (mut library, song, _, second) = song_with_two_versions();
    let copy = library.copy_version(second, "Cópia").unwrap();
    assert_eq!(
        library.get_version_song(copy).unwrap(),
        library.get_version_song(second).unwrap()
    );
    assert_eq!(library.versions(song).unwrap().len(), 3);
    assert!(matches!(
        library.copy_version(second, "Cópia"),
        Err(LibraryError::Duplicate(_))
    ));
}

#[test]
fn version_names_are_unique_per_song_and_never_empty() {
    let (mut library, song, original, second) = song_with_two_versions();
    assert!(matches!(
        library.create_version(song, "Curta", &labeled_song()),
        Err(LibraryError::Duplicate(_))
    ));
    assert!(matches!(
        library.create_version(song, "  Original ", &labeled_song()),
        Err(LibraryError::Duplicate(_))
    ));
    assert!(matches!(
        library.create_version(song, "   ", &labeled_song()),
        Err(LibraryError::EmptyName)
    ));
    // Another song may reuse the name.
    let other = library.add_song(&full_song()).unwrap();
    library
        .create_version(other, "Curta", &full_song())
        .unwrap();
    assert_eq!(library.versions(song).unwrap().len(), 2);
    assert_eq!(
        library.get_version_song(original).unwrap().sections.len(),
        3
    );
    assert_eq!(library.get_version_song(second).unwrap().sections.len(), 2);
}

#[test]
fn renaming_a_version_keeps_the_name_unique() {
    let (mut library, song, original, second) = song_with_two_versions();
    assert!(matches!(
        library.rename_version(second, "Original"),
        Err(LibraryError::Duplicate(_))
    ));
    library.rename_version(second, " Acústica ").unwrap();
    library.rename_version(second, "Acústica").unwrap();
    library.rename_version(original, "Original").unwrap();
    assert!(matches!(
        library.rename_version(original, ""),
        Err(LibraryError::EmptyName)
    ));
    let names: Vec<String> = library
        .versions(song)
        .unwrap()
        .into_iter()
        .map(|version| version.name)
        .collect();
    assert_eq!(names, ["Original", "Acústica"]);
    assert!(matches!(
        library.rename_version(super::VersionId(999), "x"),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn an_item_with_and_without_a_version_shows_the_right_text() {
    let (mut library, song, _, second) = song_with_two_versions();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let plain = library.add_item(event, song).unwrap();
    let versioned = library.add_item_version(event, song, Some(second)).unwrap();
    let rows = song_rows(&library, event);
    assert_eq!(rows[0].id, plain);
    assert_eq!(rows[0].version, None);
    assert_eq!(rows[1].id, versioned);
    assert_eq!(rows[1].version, Some(second));
    let first_text = library.get_song_at(song, rows[0].version).unwrap();
    let second_text = library.get_song_at(song, rows[1].version).unwrap();
    assert_eq!(first_text.sections.len(), 3);
    assert_eq!(second_text.sections.len(), 2);

    // The item's own steps are read against its version.
    library
        .set_item_arrangement(versioned, Some(&[Step::Section(1), Step::Section(0)]))
        .unwrap();
    let rows = song_rows(&library, event);
    assert_eq!(
        rows[1].arrangement,
        Some(vec![Step::Section(1), Step::Section(0)])
    );
    assert!(matches!(
        library.set_item_arrangement(versioned, Some(&[Step::Section(2)])),
        Err(LibraryError::Invalid(_))
    ));

    // A version of another song is refused.
    let other = library.add_song(&full_song()).unwrap();
    assert!(matches!(
        library.add_item_version(event, other, Some(second)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.get_song_at(other, Some(second)),
        Err(LibraryError::NotFound)
    ));

    library.set_item_version(versioned, None).unwrap();
    let rows = song_rows(&library, event);
    assert_eq!(rows[1].version, None);
    assert_eq!(rows[1].arrangement, None);
}

#[test]
fn a_slide_edit_changes_only_its_version() {
    let (mut library, song, original, second) = song_with_two_versions();
    let mut edited = library.get_version_song(second).unwrap();
    edited.sections[0].lines = vec!["verso corrigido".to_owned()];
    library
        .update_song_at(song, Some(second), &edited, true)
        .unwrap();
    assert_eq!(
        library.get_version_song(second).unwrap().sections[0].lines,
        ["verso corrigido"]
    );
    assert_eq!(
        library.get_version_song(original).unwrap().sections[0].lines,
        ["verso"]
    );
    assert_eq!(library.get_song(song).unwrap().sections[0].lines, ["verso"]);
    let summary = &library.summaries().unwrap()[0];
    assert!(summary.unsynced);

    // The first version through `update_song` leaves the other alone too.
    let mut first = library.get_song(song).unwrap();
    first.sections[1].lines = vec!["coro novo".to_owned()];
    library.update_song(song, &first, true).unwrap();
    assert_eq!(
        library.get_version_song(second).unwrap().sections[1].lines,
        ["coro"]
    );

    // A version cannot rename the song through its header.
    let mut retitled = library.get_version_song(second).unwrap();
    retitled.title = "Mudou".to_owned();
    library.update_version(second, &retitled, true).unwrap();
    assert_eq!(library.summaries().unwrap()[0].title, "Peça");
    assert_eq!(library.get_version_song(second).unwrap().title, "Peça");
}

#[test]
fn editing_a_version_rewrites_only_arrangements_on_that_version() {
    let (mut library, song, _, second) = song_with_two_versions();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let on_first = library.add_item(event, song).unwrap();
    let on_second = library.add_item_version(event, song, Some(second)).unwrap();
    library
        .set_item_arrangement(on_first, Some(&[Step::Section(1), Step::Section(0)]))
        .unwrap();
    library
        .set_item_arrangement(on_second, Some(&[Step::Section(1), Step::Section(0)]))
        .unwrap();
    let mut renamed = library.get_version_song(second).unwrap();
    renamed.sections[1].label = "R".to_owned();
    renamed.arrangement = vec![Step::Section(0), Step::Section(1)];
    library.update_version(second, &renamed, true).unwrap();
    let rows = song_rows(&library, event);
    assert_eq!(
        rows[0].arrangement,
        Some(vec![Step::Section(1), Step::Section(0)])
    );
    assert_eq!(
        rows[1].arrangement,
        Some(vec![Step::Section(1), Step::Section(0)])
    );
    let stored: Vec<Option<String>> = {
        let mut stmt = library
            .conn
            .prepare("SELECT arrangement FROM items ORDER BY id")
            .unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .map(|row| row.unwrap())
            .collect()
    };
    assert_eq!(stored[0].as_deref(), Some("C V1"));
    assert_eq!(stored[1].as_deref(), Some("R V1"));
}

#[test]
fn deleting_a_version_moves_its_items_to_the_first_remaining_version() {
    let (mut library, song, original, second) = song_with_two_versions();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let plain = library.add_item(event, song).unwrap();
    let versioned = library.add_item_version(event, song, Some(second)).unwrap();
    library
        .set_item_arrangement(versioned, Some(&[Step::Section(1)]))
        .unwrap();
    library
        .set_timing(song, Some(versioned), &Timing::default())
        .unwrap();

    library.delete_version(second).unwrap();
    assert_eq!(library.versions(song).unwrap().len(), 1);
    let rows = song_rows(&library, event);
    assert_eq!(rows[0].id, plain);
    assert_eq!(rows[0].version, None);
    assert_eq!(rows[1].id, versioned);
    assert_eq!(rows[1].version, Some(original));
    assert_eq!(rows[1].arrangement, None);
    assert!(matches!(
        library.get_version_song(second),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn a_version_counts_the_run_order_items_that_play_it() {
    let (mut library, song, original, second) = song_with_two_versions();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let other = library.create_event("2026-12-11", "Outro").unwrap();
    assert_eq!(library.version_run_order_uses(second).unwrap(), 0);
    library.add_item(event, song).unwrap();
    library.add_item_version(event, song, Some(second)).unwrap();
    library.add_item_version(other, song, Some(second)).unwrap();
    // An item with no version plays the first version.
    assert_eq!(library.version_run_order_uses(original).unwrap(), 1);
    assert_eq!(library.version_run_order_uses(second).unwrap(), 2);
    assert!(matches!(
        library.version_run_order_uses(super::VersionId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn deleting_the_first_version_makes_the_next_one_the_song() {
    let (mut library, song, original, second) = song_with_two_versions();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let plain = library.add_item(event, song).unwrap();
    library
        .set_item_arrangement(plain, Some(&[Step::Section(2)]))
        .unwrap();
    library.delete_version(original).unwrap();
    let rows = song_rows(&library, event);
    assert_eq!(rows[0].version, Some(second));
    assert_eq!(rows[0].arrangement, None);
    assert_eq!(library.get_song(song).unwrap().sections.len(), 2);
    assert_eq!(library.versions(song).unwrap()[0].id, second);
}

#[test]
fn the_last_version_cannot_be_deleted() {
    let (mut library, song, original, second) = song_with_two_versions();
    library.delete_version(second).unwrap();
    assert!(matches!(
        library.delete_version(original),
        Err(LibraryError::LastVersion)
    ));
    assert_eq!(library.versions(song).unwrap().len(), 1);
    assert!(matches!(
        library.delete_version(super::VersionId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn deleting_a_song_deletes_its_versions() {
    let (mut library, song, original, second) = song_with_two_versions();
    let other = library.add_song(&full_song()).unwrap();
    library.delete_song(song).unwrap();
    for version in [original, second] {
        assert!(matches!(
            library.get_version_song(version),
            Err(LibraryError::NotFound)
        ));
    }
    let left: i64 = library
        .conn
        .query_row("SELECT COUNT(*) FROM song_versions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 1);
    assert_eq!(library.versions(other).unwrap().len(), 1);
}

#[test]
fn import_replace_writes_the_first_version_only() {
    let (mut library, song, _, second) = song_with_two_versions();
    let dir = tempfile::tempdir().unwrap();
    let mut replacement = labeled_song();
    replacement.sections[0].lines = vec!["trocado".to_owned()];
    std::fs::write(
        dir.path().join("peca.txt"),
        patmos_core::write(&replacement),
    )
    .unwrap();
    let report = library
        .import_folder(dir.path(), ImportMode::ReplaceExisting, "Verso")
        .unwrap();
    assert_eq!(report.replaced, 1);
    assert_eq!(
        library.get_song(song).unwrap().sections[0].lines,
        ["trocado"]
    );
    assert_eq!(
        library.get_version_song(second).unwrap().sections[0].lines,
        ["verso"]
    );
}

/// Migrations through the song versions, which is `user_version` 9. The caller inserts rows.
fn build_v9(conn: &rusqlite::Connection) {
    build_v8(conn);
    conn.execute_batch(super::MIGRATIONS[8].sql).unwrap();
    conn.pragma_update(None, "user_version", 9i64).unwrap();
}

#[test]
fn v9_database_gets_the_song_template_and_marks_chosen_rules() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v9(&conn);
        conn.execute_batch(
            "INSERT INTO songs (title, artist, match_key, has_lyrics, unsynced, updated_at)
               VALUES ('A', '', 'a', 1, 0, 0), ('B', '', 'b', 1, 0, 0), ('C', '', 'c', 1, 0, 0);
             INSERT INTO song_versions (song_id, name, file, split, max_lines, position)
               VALUES (1, 'Original', 'title: A\n---\nx\n', 'lines', 2, 0),
                      (2, 'Original', 'title: B\n---\nx\n', 'lines', 4, 0),
                      (3, 'Original', 'title: C\n---\nx\n', 'paragraph', 2, 0);",
        )
        .unwrap();
        assert!(!column_names(&conn, "songs").contains(&"template_id".to_owned()));
    }
    let mut library = Library::open(&path).unwrap();
    let own: Vec<bool> = (1..=3)
        .map(|id| library.versions(SongId(id)).unwrap()[0].own_rule)
        .collect();
    assert_eq!(own, vec![false, true, true]);
    for id in 1..=3 {
        assert_eq!(library.song_template(SongId(id)).unwrap(), None);
    }
    let template = library.add_template(&named_template("Noite")).unwrap();
    library
        .set_song_template(SongId(1), Some(template))
        .unwrap();
    assert_eq!(library.song_template(SongId(1)).unwrap(), Some(template));
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    assert!(column_names(&conn, "songs").contains(&"template_id".to_owned()));
}

#[test]
fn a_song_template_is_stored_cleared_and_unlinked_when_the_template_is_deleted() {
    let mut library = memory();
    let song = library.add_song(&full_song()).unwrap();
    let other = library.add_song(&labeled_song()).unwrap();
    assert_eq!(library.song_template(song).unwrap(), None);

    let template = library.add_template(&named_template("Noite")).unwrap();
    library.set_song_template(song, Some(template)).unwrap();
    assert_eq!(library.song_template(song).unwrap(), Some(template));
    assert_eq!(library.song_template(other).unwrap(), None);
    library.set_song_template(song, None).unwrap();
    assert_eq!(library.song_template(song).unwrap(), None);

    library.set_song_template(song, Some(template)).unwrap();
    library.set_song_template(other, Some(template)).unwrap();
    library.delete_template(template).unwrap();
    assert_eq!(library.song_template(song).unwrap(), None);
    assert_eq!(library.song_template(other).unwrap(), None);
    assert_eq!(library.get_song(song).unwrap(), full_song());

    let builtin = library.templates().unwrap()[0].0;
    assert!(matches!(
        library.set_song_template(song, Some(TemplateId(999))),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.set_song_template(SongId(999), Some(builtin)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.song_template(SongId(999)),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn a_version_has_its_own_rule_only_once_one_is_chosen() {
    let mut library = memory();
    let event = library.create_event("2026-11-28", "Culto").unwrap();
    let song = library.add_song(&labeled_song()).unwrap();
    let original = library.versions(song).unwrap()[0].id;
    let item = library.add_item(event, song).unwrap();
    assert!(!library.versions(song).unwrap()[0].own_rule);
    assert_eq!(library.item_own_rule(item).unwrap(), None);

    // Writing the text with the default rule does not choose one.
    library
        .update_version(original, &labeled_song(), false)
        .unwrap();
    assert_eq!(library.item_own_rule(item).unwrap(), None);

    library
        .set_version_rule(original, Some(patmos_core::SlideRule::Lines(4)))
        .unwrap();
    assert!(library.versions(song).unwrap()[0].own_rule);
    assert_eq!(
        library.item_own_rule(item).unwrap(),
        Some(patmos_core::SlideRule::Lines(4))
    );
    // The rule rides in the stored text too.
    assert_eq!(
        library.get_version_song(original).unwrap().slide_rule,
        patmos_core::SlideRule::Lines(4)
    );

    // Choosing the default value is still a choice, and a later text write keeps it.
    library
        .set_version_rule(original, Some(patmos_core::SlideRule::default()))
        .unwrap();
    library
        .update_version(original, &labeled_song(), false)
        .unwrap();
    assert!(library.versions(song).unwrap()[0].own_rule);
    assert_eq!(
        library.item_own_rule(item).unwrap(),
        Some(patmos_core::SlideRule::default())
    );

    library.set_version_rule(original, None).unwrap();
    assert!(!library.versions(song).unwrap()[0].own_rule);
    assert_eq!(library.item_own_rule(item).unwrap(), None);

    // A version created with a non-default rule has its own; the item's version decides.
    let mut paragraph = labeled_song();
    paragraph.slide_rule = patmos_core::SlideRule::Paragraph;
    let second = library.create_version(song, "Corrida", &paragraph).unwrap();
    assert!(library.versions(song).unwrap()[1].own_rule);
    assert_eq!(library.item_own_rule(item).unwrap(), None);
    library.set_item_version(item, Some(second)).unwrap();
    assert_eq!(
        library.item_own_rule(item).unwrap(),
        Some(patmos_core::SlideRule::Paragraph)
    );
}

/// Migrations through the song's text model, which is `user_version` 10.
fn build_v10(conn: &rusqlite::Connection) {
    build_v9(conn);
    conn.execute_batch(super::MIGRATIONS[9].sql).unwrap();
    conn.pragma_update(None, "user_version", 10i64).unwrap();
}

#[test]
fn v10_database_gets_section_image_and_announcement_kinds_and_keeps_every_item() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v10(&conn);
        conn.execute_batch(
            "INSERT INTO songs (title, artist, match_key, has_lyrics, unsynced, updated_at)
               VALUES ('A', '', 'a', 1, 0, 0);
             INSERT INTO song_versions (song_id, name, file, position)
               VALUES (1, 'Original', 'title: A\n---\nx\n', 0);
             INSERT INTO events (date, name) VALUES ('2026-12-04', 'Culto');
             INSERT INTO media (kind, name, file, sha256, added_at)
               VALUES ('image', 'a.png', 'a.png', 'h1', 0), ('video', 'v.mp4', 'v.mp4', 'h2', 0);
             INSERT INTO items (event_id, position, kind, song_id, version_id)
               VALUES (1, 0, 'song', 1, 1);
             INSERT INTO items (event_id, position, kind, media_id, video_end)
               VALUES (1, 1, 'video', 2, 'loop');
             INSERT INTO items (event_id, position, kind, deck_name, deck_interval_ms, deck_loop)
               VALUES (1, 2, 'deck', 'Palavra', 5000, 1);
             INSERT INTO deck_images (item_id, position, media_id) VALUES (3, 0, 1);
             INSERT INTO timings (song_id, item_id, data) VALUES (1, 1, 'x');",
        )
        .unwrap();
        let columns = column_names(&conn, "items");
        assert!(!columns.contains(&"section_name".to_owned()));
    }
    let mut library = Library::open(&path).unwrap();
    let event = EventId(1);
    let rows = library.run_order(event).unwrap();
    assert_eq!(rows.len(), 3);
    match &rows[0] {
        RunItem::Song(item) => {
            assert_eq!(item.song, SongId(1));
            assert_eq!(item.version, Some(VersionId(1)));
        }
        other => panic!("expected a song, got {other:?}"),
    }
    match &rows[1] {
        RunItem::Video(video) => {
            assert_eq!(video.media, MediaId(2));
            assert_eq!(video.end, VideoEnd::Loop);
        }
        other => panic!("expected a video, got {other:?}"),
    }
    match &rows[2] {
        RunItem::Deck(deck) => {
            assert_eq!(deck.name, "Palavra");
            assert_eq!(deck.images, vec![MediaId(1)]);
            assert_eq!(deck.interval_ms, Some(5000));
            assert!(deck.looping);
        }
        other => panic!("expected a deck, got {other:?}"),
    }
    // The new kinds are accepted by the rebuilt table.
    library.add_section(event, "Louvor", Some(0)).unwrap();
    library.add_image_item(event, MediaId(1)).unwrap();
    library.add_announcement_item(event, 7).unwrap();
    assert_eq!(library.run_order(event).unwrap().len(), 6);
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    let columns = column_names(&conn, "items");
    for column in ["section_name", "section_auto", "announcement_id"] {
        assert!(columns.contains(&column.to_owned()), "{column}");
    }
    let timings: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM timings WHERE item_id = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(timings, 1);
}

fn section_ids(library: &Library, event: EventId) -> Vec<(ItemId, &'static str)> {
    library
        .run_order(event)
        .unwrap()
        .iter()
        .map(|item| {
            let kind = match item {
                RunItem::Song(_) => "song",
                RunItem::Video(_) => "video",
                RunItem::Deck(_) => "deck",
                RunItem::Image(_) => "image",
                RunItem::Section(_) => "section",
                RunItem::Announcement(_) => "announcement",
            };
            (item.id(), kind)
        })
        .collect()
}

#[test]
fn sections_add_rename_move_and_remove_keeping_their_items() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let song = library.add_song(&full_song()).unwrap();
    let a = library.add_item(event, song).unwrap();
    let b = library.add_item(event, song).unwrap();
    let c = library.add_item(event, song).unwrap();
    // Loose rows have no section.
    assert_eq!(library.section_of(a).unwrap(), None);

    let louvor = library.add_section(event, "  Louvor ", Some(1)).unwrap();
    let palavra = library.add_section(event, "Palavra", None).unwrap();
    let order: Vec<ItemId> = section_ids(&library, event)
        .iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(order, vec![a, louvor, b, c, palavra]);
    match &library.run_order(event).unwrap()[1] {
        RunItem::Section(section) => {
            assert_eq!(section.name, "Louvor");
            assert_eq!(section.auto, None);
        }
        other => panic!("expected a section, got {other:?}"),
    }

    // section_of: the nearest section above.
    assert_eq!(library.section_of(a).unwrap(), None);
    assert_eq!(library.section_of(louvor).unwrap(), None);
    assert_eq!(library.section_of(b).unwrap(), Some(louvor));
    assert_eq!(library.section_of(c).unwrap(), Some(louvor));
    assert_eq!(library.section_of(palavra).unwrap(), Some(louvor));
    assert!(matches!(
        library.section_of(ItemId(999)),
        Err(LibraryError::NotFound)
    ));

    // Moving an item across a header changes its section.
    library.move_item(c, 4).unwrap();
    assert_eq!(library.section_of(c).unwrap(), Some(palavra));
    library.move_item(c, 0).unwrap();
    assert_eq!(library.section_of(c).unwrap(), None);
    library.move_item(c, 3).unwrap();
    assert_eq!(library.section_of(c).unwrap(), Some(louvor));
    // A section moves like any row, and takes the rows after it.
    library.move_item(palavra, 0).unwrap();
    assert_eq!(library.section_of(a).unwrap(), Some(palavra));
    assert_eq!(library.section_of(b).unwrap(), Some(louvor));

    library.rename_section(louvor, "Adoração").unwrap();
    match library
        .run_order(event)
        .unwrap()
        .iter()
        .find(|item| item.id() == louvor)
    {
        Some(RunItem::Section(section)) => assert_eq!(section.name, "Adoração"),
        other => panic!("expected a section, got {other:?}"),
    }
    assert!(matches!(
        library.rename_section(a, "x"),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.rename_section(louvor, "  "),
        Err(LibraryError::EmptyName)
    ));
    assert!(matches!(
        library.add_section(event, "", None),
        Err(LibraryError::EmptyName)
    ));

    // Removing a section keeps its items, now in the section above or loose.
    let before = section_ids(&library, event);
    assert_eq!(before.len(), 5);
    library.remove_item(louvor).unwrap();
    let after: Vec<ItemId> = section_ids(&library, event)
        .iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(after, vec![palavra, a, b, c]);
    assert_eq!(library.section_of(b).unwrap(), Some(palavra));
    assert_eq!(library.section_of(c).unwrap(), Some(palavra));
    library.remove_item(palavra).unwrap();
    assert_eq!(library.section_of(a).unwrap(), None);
    assert_eq!(library.run_order(event).unwrap().len(), 3);
}

#[test]
fn image_and_announcement_items_round_trip_and_an_image_is_counted_as_used() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let png = root.path().join("slide.png");
    write_rgb(&png, 2, 3, [11, 22, 33]);
    let image = library.import_media(&png).unwrap();

    let item = library.add_image_item(event, image).unwrap();
    let notice = library.add_announcement_item(event, 42).unwrap();
    let rows = library.run_order(event).unwrap();
    assert_eq!(
        rows,
        vec![
            RunItem::Image(super::ImageItem {
                id: item,
                media: image
            }),
            RunItem::Announcement(super::AnnouncementItem {
                id: notice,
                announcement: 42
            }),
        ]
    );
    assert_eq!(library.media_run_order_uses(image).unwrap(), 1);
    assert!(rows[0].as_song().is_none());
    assert!(matches!(
        library.add_image_item(event, MediaId(999)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.add_image_item(EventId(999), image),
        Err(LibraryError::NotFound)
    ));
}

/// Migrations through the run-order kinds, which is `user_version` 11.
fn build_v11(conn: &rusqlite::Connection) {
    build_v10(conn);
    conn.execute_batch(super::MIGRATIONS[10].sql).unwrap();
    conn.pragma_update(None, "user_version", 11i64).unwrap();
}

#[test]
fn v11_database_gets_the_announcements_table_and_keeps_its_announcement_items() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v11(&conn);
        conn.execute_batch(
            "INSERT INTO events (date, name) VALUES ('2026-12-04', 'Culto');
             INSERT INTO items (event_id, position, kind, announcement_id)
               VALUES (1, 0, 'announcement', 5);
             INSERT INTO items (event_id, position, kind, section_name)
               VALUES (1, 1, 'section', 'Louvor');",
        )
        .unwrap();
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'announcements'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 0);
    }
    let mut library = Library::open(&path).unwrap();
    assert!(library.announcements().unwrap().is_empty());
    let rows = library.run_order(EventId(1)).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(matches!(
        &rows[0],
        RunItem::Announcement(item) if item.announcement == 5
    ));
    let id = library.add_announcement("Luzes").unwrap();
    assert_eq!(library.announcement(id).unwrap().name, "Luzes");
    drop(library);

    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
    for column in ["id", "name", "text", "last_used"] {
        assert!(column_names(&conn, "announcements").contains(&column.to_owned()));
    }
}

#[test]
fn announcements_are_created_edited_and_listed_latest_used_first() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let lights = library.add_announcement("  Luzes  ").unwrap();
    let nursery = library.add_announcement("Berçário").unwrap();
    let names = |library: &Library| {
        library
            .announcements()
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&library), ["Berçário", "Luzes"]);
    assert_eq!(library.announcement(lights).unwrap().text, "");

    assert!(matches!(
        library.add_announcement("Luzes"),
        Err(LibraryError::Duplicate(_))
    ));
    assert!(matches!(
        library.add_announcement("   "),
        Err(LibraryError::EmptyName)
    ));
    library
        .update_announcement(lights, "Luzes do carro", "O carro está com as luzes acesas")
        .unwrap();
    let stored = library.announcement(lights).unwrap();
    assert_eq!(stored.name, "Luzes do carro");
    assert_eq!(stored.text, "O carro está com as luzes acesas");
    // Keeping its own name is not a clash; taking another's is.
    library
        .update_announcement(lights, "Luzes do carro", "texto")
        .unwrap();
    assert!(matches!(
        library.update_announcement(lights, "Berçário", "x"),
        Err(LibraryError::Duplicate(_))
    ));
    assert!(matches!(
        library.update_announcement(999, "Outro", "x"),
        Err(LibraryError::NotFound)
    ));

    // Publishing (mark used) or adding to a run order moves it to the top.
    library.mark_announcement_used(lights).unwrap();
    assert_eq!(names(&library), ["Luzes do carro", "Berçário"]);
    library.add_announcement_item(event, nursery).unwrap();
    assert_eq!(names(&library), ["Berçário", "Luzes do carro"]);
    assert!(matches!(
        library.mark_announcement_used(999),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn renaming_an_announcement_is_seen_by_every_run_order_that_uses_it() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let first = library.create_event("2026-12-04", "Culto").unwrap();
    let second = library.create_event("2026-12-11", "Culto").unwrap();
    let id = library.add_announcement("Luzes").unwrap();
    library.add_announcement_item(first, id).unwrap();
    library.add_announcement_item(second, id).unwrap();
    library
        .update_announcement(id, "Luzes acesas", "t")
        .unwrap();
    for event in [first, second] {
        let rows = library.run_order(event).unwrap();
        let RunItem::Announcement(item) = &rows[0] else {
            panic!("expected an announcement");
        };
        assert_eq!(
            library.announcement(item.announcement).unwrap().name,
            "Luzes acesas"
        );
    }
}

#[test]
fn deleting_an_announcement_removes_its_run_order_items() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let gone = library.add_announcement("Luzes").unwrap();
    let kept = library.add_announcement("Berçário").unwrap();
    library.add_section(event, "Louvor", None).unwrap();
    library.add_announcement_item(event, gone).unwrap();
    library.add_announcement_item(event, kept).unwrap();
    library.delete_announcement(gone).unwrap();
    let rows = library.run_order(event).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(matches!(
        &rows[1],
        RunItem::Announcement(item) if item.announcement == kept
    ));
    assert!(matches!(
        library.announcement(gone),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.delete_announcement(gone),
        Err(LibraryError::NotFound)
    ));
}

/// Migrations through the announcement library, which is `user_version` 12.
fn build_v12(conn: &rusqlite::Connection) {
    build_v11(conn);
    conn.execute_batch(super::MIGRATIONS[11].sql).unwrap();
    conn.pragma_update(None, "user_version", 12i64).unwrap();
}

#[test]
fn v12_database_gets_fundos_and_keeps_its_media() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v12(&conn);
        conn.execute_batch(
            "INSERT INTO media (kind, name, file, width, height, duration_ms, sha256, added_at)
             VALUES ('image', 'a.png', 'abc-a.png', 2, 3, NULL, 'abc', 1);",
        )
        .unwrap();
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'playlists'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 0);
    }
    let library = Library::open(&path).unwrap();
    assert_eq!(library.media().unwrap().len(), 1);
    let lists = library.playlists().unwrap();
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0].name, "Fundos");
    assert!(lists[0].builtin);
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

fn fundos(library: &Library) -> PlaylistId {
    library.playlists().unwrap()[0].id
}

fn import_png(library: &mut Library, dir: &Path, name: &str, color: u8) -> MediaId {
    let src = dir.join(name);
    write_rgb(&src, 640, 480, [color, 0, 0]);
    library.import_media(&src).unwrap()
}

fn import_fake_video(library: &mut Library, dir: &Path, name: &str) -> MediaId {
    let src = dir.join(name);
    std::fs::write(&src, name.as_bytes()).unwrap();
    library.import_media(&src).unwrap()
}

#[test]
fn fundos_exists_first_and_cannot_be_deleted() {
    let mut library = memory();
    let lists = library.playlists().unwrap();
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0].name, "Fundos");
    let extra = library.add_playlist("  Natal ").unwrap();
    let names: Vec<_> = library
        .playlists()
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["Fundos", "Natal"]);
    assert!(matches!(
        library.delete_playlist(lists[0].id),
        Err(LibraryError::Protected)
    ));
    library.delete_playlist(extra).unwrap();
    assert_eq!(library.playlists().unwrap().len(), 1);
    assert!(matches!(
        library.delete_playlist(extra),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.add_playlist("Fundos"),
        Err(LibraryError::Duplicate(_))
    ));
    assert!(matches!(
        library.add_playlist("   "),
        Err(LibraryError::EmptyName)
    ));
}

#[test]
fn add_and_remove_playlist_membership() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let media = import_png(&mut library, root.path(), "a.png", 1);
    let list = fundos(&library);
    library.add_to_playlist(list, media).unwrap();
    library.add_to_playlist(list, media).unwrap();
    assert_eq!(library.playlist_media(list, None).unwrap().len(), 1);
    assert_eq!(library.media_playlists(media).unwrap(), [list]);
    library.remove_from_playlist(list, media).unwrap();
    library.remove_from_playlist(list, media).unwrap();
    assert!(library.playlist_media(list, None).unwrap().is_empty());
    assert!(matches!(
        library.add_to_playlist(list, MediaId(404)),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.add_to_playlist(PlaylistId(404), media),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.playlist_media(PlaylistId(404), None),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn a_file_can_be_in_two_playlists_and_keeps_the_order_added() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let first = import_png(&mut library, root.path(), "a.png", 1);
    let second = import_png(&mut library, root.path(), "b.png", 2);
    let fundos = fundos(&library);
    let natal = library.add_playlist("Natal").unwrap();
    library.add_to_playlist(fundos, second).unwrap();
    library.add_to_playlist(fundos, first).unwrap();
    library.add_to_playlist(natal, first).unwrap();
    assert_eq!(library.media_playlists(first).unwrap(), [fundos, natal]);
    assert_eq!(library.media_playlists(second).unwrap(), [fundos]);
    let in_fundos: Vec<_> = library
        .playlist_media(fundos, None)
        .unwrap()
        .into_iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(in_fundos, [second, first]);
    library.remove_from_playlist(natal, first).unwrap();
    assert_eq!(library.media_playlists(first).unwrap(), [fundos]);
}

#[test]
fn deleting_media_removes_it_from_every_playlist_and_a_playlist_keeps_the_files() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let media = import_png(&mut library, root.path(), "a.png", 1);
    let other = import_png(&mut library, root.path(), "b.png", 2);
    let fundos = fundos(&library);
    let natal = library.add_playlist("Natal").unwrap();
    for list in [fundos, natal] {
        library.add_to_playlist(list, media).unwrap();
        library.add_to_playlist(list, other).unwrap();
    }
    library.delete_media(media).unwrap();
    for list in [fundos, natal] {
        let ids: Vec<_> = library
            .playlist_media(list, None)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, [other]);
    }
    library.delete_playlist(natal).unwrap();
    assert!(library.get_media(other).is_ok());
    assert_eq!(library.media_playlists(other).unwrap(), [fundos]);
}

#[test]
fn playlist_media_lists_by_kind() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let image = import_png(&mut library, root.path(), "a.png", 1);
    let video = import_fake_video(&mut library, root.path(), "b.mp4");
    let list = fundos(&library);
    library.add_to_playlist(list, image).unwrap();
    library.add_to_playlist(list, video).unwrap();
    let ids = |kind| -> Vec<MediaId> {
        library
            .playlist_media(list, kind)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect()
    };
    assert_eq!(ids(None), [image, video]);
    assert_eq!(ids(Some(MediaKind::Image)), [image]);
    assert_eq!(ids(Some(MediaKind::Video)), [video]);
}

#[test]
fn an_image_thumbnail_exists_after_import_and_after_reopening() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let src = root.path().join("wide.png");
    write_rgb(&src, 1920, 1080, [9, 9, 9]);
    let small = root.path().join("small.png");
    write_rgb(&small, 40, 30, [1, 2, 3]);
    let (wide_id, small_id, thumb);
    {
        let mut library = Library::open(&path).unwrap();
        wide_id = library.import_media(&src).unwrap();
        small_id = library.import_media(&small).unwrap();
        let media = library.get_media(wide_id).unwrap();
        thumb = library.thumbnail_path(&media);
        assert!(thumb.is_file());
        let (w, h) = image::image_dimensions(&thumb).unwrap();
        assert!(w <= super::THUMB_BOX.0 && h <= super::THUMB_BOX.1);
        assert_eq!((w, h), (320, 180));
        let small_thumb = library.thumbnail_path(&library.get_media(small_id).unwrap());
        assert_eq!(image::image_dimensions(&small_thumb).unwrap(), (40, 30));
    }
    let library = Library::open(&path).unwrap();
    assert!(thumb.is_file());
    assert_eq!(
        library.ensure_thumbnail(wide_id).unwrap(),
        Some(thumb.clone())
    );
    // A library from before thumbnails were kept gets them back.
    std::fs::remove_file(&thumb).unwrap();
    let source = library.get_media(wide_id).unwrap().path;
    assert!(super::make_thumbnail(&source, &thumb).unwrap());
    let made = std::fs::read(&thumb).unwrap();
    assert!(!super::make_thumbnail(&source, &thumb).unwrap());
    assert_eq!(std::fs::read(&thumb).unwrap(), made, "left as it is");
}

#[test]
fn a_shared_import_reads_and_copies_the_file_without_the_lock() {
    let root = tempfile::tempdir().unwrap();
    let library = Mutex::new(Library::open(&root.path().join("patmos.db")).unwrap());
    // A named pipe holds the import inside its read for as long as this test wants.
    #[cfg(unix)]
    {
        let pipe = root.path().join("clip.mp4");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap();
        assert!(made.success());
        std::thread::scope(|scope| {
            let import = scope.spawn(|| Library::import_media_shared(&library, &pipe));
            // Opening for writing returns once the import has the file open to read.
            let mut end = std::fs::File::create(&pipe).unwrap();
            let free = library.try_lock().is_ok();
            std::io::Write::write_all(&mut end, b"video").unwrap();
            drop(end);
            import.join().unwrap().unwrap();
            assert!(free, "the library is free while the file is read");
        });
    }
    let src = root.path().join("wide.png");
    write_rgb(&src, 640, 480, [9, 9, 9]);
    let id = Library::import_media_shared(&library, &src).unwrap();
    assert!(!src.exists(), "moved into the library");
    let library = library.into_inner().unwrap();
    let media = library.get_media(id).unwrap();
    assert_eq!((media.width, media.height), (Some(640), Some(480)));
    assert!(library.thumbnail_path(&media).is_file());
}

#[test]
fn two_shared_imports_of_the_same_bytes_store_one_file() {
    let root = tempfile::tempdir().unwrap();
    let library = Mutex::new(Library::open(&root.path().join("patmos.db")).unwrap());
    for round in 0..20_u8 {
        let paths = ["a.png", "b.png"].map(|name| root.path().join(name));
        for path in &paths {
            write_rgb(path, 8, 8, [round, 1, 2]);
        }
        let ids = std::thread::scope(|scope| {
            let library = &library;
            paths
                .each_ref()
                .map(|path| scope.spawn(move || Library::import_media_shared(library, path)))
                .map(|import| import.join().unwrap().unwrap())
        });
        assert_eq!(ids[0], ids[1]);
        assert!(paths.iter().all(|path| !path.exists()));
    }
    let library = library.into_inner().unwrap();
    let media = library.media().unwrap();
    assert_eq!(media.len(), 20);
    assert!(media.iter().all(|media| media.path.is_file()));
    let files = std::fs::read_dir(library.media_dir())
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().file_type().unwrap().is_file())
        .count();
    assert_eq!(files, 20, "no second copy is left behind");
}

#[test]
fn ordinary_lyrics_files_import_and_a_second_time_add_nothing() {
    let root = tempfile::tempdir().unwrap();
    let write = |name: &str, bytes: &[u8]| std::fs::write(root.path().join(name), bytes).unwrap();
    write(
        "Graça Antiga.txt",
        b"Gra\xE7a que me achou\nN\xE3o me deixou\n\nOutra estrofe\n",
    );
    write("02.txt", "Rio Manso\n\nCorre o rio\nSem parar\n".as_bytes());
    write(
        "copia.txt",
        "Rio Manso\n\nCorre o rio\nSem parar\n".as_bytes(),
    );
    write("vazio.txt", b"");
    let mut library = memory();
    let mut run = || {
        library
            .import_folder(root.path(), ImportMode::SkipExisting, "Verso")
            .unwrap()
    };
    let first = run();
    assert_eq!((first.added, first.skipped), (2, 1), "one is a duplicate");
    assert_eq!(first.failed.len(), 1);
    assert!(first.failed[0].0.ends_with("vazio.txt"));
    assert_eq!((run().added, run().skipped), (0, 3));
    let song = library
        .get_song(summary_title(&library, "Graça Antiga").id)
        .unwrap();
    assert_eq!(song.sections[0].name, "Verso 1");
    assert_eq!(song.sections[0].lines[1], "Não me deixou");
}

#[test]
fn a_shared_folder_import_reports_like_the_plain_one() {
    let root = tempfile::tempdir().unwrap();
    copy_fixtures(&root.path().join("songs"));
    std::fs::write(
        root.path().join("songs/broken.txt"),
        "title: Quebrada\nsem dois pontos\n---\n",
    )
    .unwrap();
    let dir = root.path().join("songs");
    let plain = memory()
        .import_folder(&dir, ImportMode::SkipExisting, "Verso")
        .unwrap();
    let library = Mutex::new(memory());
    let run = || {
        Library::import_song_files_shared(
            &library,
            std::slice::from_ref(&dir),
            ImportMode::SkipExisting,
            "Verso",
        )
        .unwrap()
    };
    let first = run();
    assert_eq!(first.added, plain.added);
    assert_eq!(first.failed, plain.failed);
    assert_eq!(first.failed.len(), 1);
    assert_eq!(run().skipped, plain.added);
}

#[test]
fn a_video_thumbnail_written_by_the_probe_is_kept_after_reopening() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let id;
    let thumb;
    {
        let mut library = Library::open(&path).unwrap();
        id = import_fake_video(&mut library, root.path(), "clip.mp4");
        // The library cannot decode video: the thumbnail is the app's probe, so none yet.
        assert_eq!(library.ensure_thumbnail(id).unwrap(), None);
        thumb = library.thumbnail_path(&library.get_media(id).unwrap());
        write_rgb(&thumb_with_dir(&thumb), 320, 180, [0, 0, 7]);
    }
    let library = Library::open(&path).unwrap();
    assert_eq!(library.ensure_thumbnail(id).unwrap(), Some(thumb));
}

fn thumb_with_dir(thumb: &Path) -> PathBuf {
    std::fs::create_dir_all(thumb.parent().unwrap()).unwrap();
    thumb.to_path_buf()
}

/// Migrations through the playlists, which is `user_version` 13.
fn build_v13(conn: &rusqlite::Connection) {
    build_v12(conn);
    conn.execute_batch(super::MIGRATIONS[12].sql).unwrap();
    conn.pragma_update(None, "user_version", 13i64).unwrap();
}

#[test]
fn v13_database_gets_lock_template_link_and_checklist_and_keeps_its_events() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v13(&conn);
        conn.execute_batch(
            "INSERT INTO events (id, date, name) VALUES (1, '2026-12-04', 'Culto');
             INSERT INTO items (event_id, position, kind, section_name)
             VALUES (1, 0, 'section', 'Louvor');",
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    let event = EventId(1);
    assert_eq!(library.event(event).unwrap().name, "Culto");
    assert_eq!(library.run_order(event).unwrap().len(), 1);
    assert!(!library.event_locked(event).unwrap());
    assert_eq!(library.event_run_template(event).unwrap(), None);
    assert!(library.event_checks(event).unwrap().is_empty());
    library.add_event_check(event, "Projetor").unwrap();
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

#[test]
fn every_row_changing_call_is_refused_while_locked_and_allowed_after_unlock() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let song = library
        .add_song(&pasted_song("A", "B", "[Verso]\numa linha\n"))
        .unwrap();
    let image = import_png(&mut library, root.path(), "a.png", 10);
    let video = import_fake_video(&mut library, root.path(), "v.mp4");
    let ann = library.add_announcement("Luzes").unwrap();
    let section = library.add_section(event, "Louvor", None).unwrap();
    let first = library.add_item(event, song).unwrap();
    let second = library.add_item(event, song).unwrap();
    let before = library.run_order(event).unwrap();

    library.set_event_locked(event, true).unwrap();
    assert!(library.event_locked(event).unwrap());
    let locked = |result: Result<(), LibraryError>| {
        assert!(
            matches!(result, Err(LibraryError::EventLocked)),
            "{result:?}"
        );
    };
    locked(library.add_item(event, song).map(|_| ()));
    locked(library.add_item_version(event, song, None).map(|_| ()));
    locked(library.add_video_item(event, video).map(|_| ()));
    locked(library.add_image_item(event, image).map(|_| ()));
    locked(
        library
            .add_deck_item(event, "Palavra", &[image])
            .map(|_| ()),
    );
    locked(library.add_announcement_item(event, ann).map(|_| ()));
    locked(library.add_section(event, "Outra", None).map(|_| ()));
    locked(library.rename_section(section, "Novo"));
    locked(library.move_item(second, 0));
    locked(library.remove_item(first));
    assert_eq!(library.run_order(event).unwrap(), before);

    library.set_event_locked(event, false).unwrap();
    library.add_item(event, song).unwrap();
    library.add_item_version(event, song, None).unwrap();
    library.add_video_item(event, video).unwrap();
    library.add_image_item(event, image).unwrap();
    library.add_deck_item(event, "Palavra", &[image]).unwrap();
    library.add_announcement_item(event, ann).unwrap();
    library.add_section(event, "Outra", None).unwrap();
    library.rename_section(section, "Novo").unwrap();
    library.move_item(second, 0).unwrap();
    library.remove_item(first).unwrap();
}

#[test]
fn the_checklist_works_while_locked_and_keeps_its_order() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    assert!(matches!(
        library.add_event_check(event, "   "),
        Err(LibraryError::EmptyLabel)
    ));
    library.set_event_locked(event, true).unwrap();
    assert_eq!(library.add_event_check(event, "  Projetor ").unwrap(), 0);
    assert_eq!(library.add_event_check(event, "Som").unwrap(), 1);
    assert_eq!(library.add_event_check(event, "Luzes").unwrap(), 2);
    assert!(library.toggle_event_check(event, 1).unwrap());
    let checks = library.event_checks(event).unwrap();
    let view: Vec<_> = checks.iter().map(|c| (c.label.as_str(), c.done)).collect();
    assert_eq!(view, [("Projetor", false), ("Som", true), ("Luzes", false)]);
    assert!(!library.toggle_event_check(event, 1).unwrap());
    library.remove_event_check(event, 0).unwrap();
    let checks = library.event_checks(event).unwrap();
    let view: Vec<_> = checks
        .iter()
        .map(|c| (c.position, c.label.as_str()))
        .collect();
    assert_eq!(view, [(0, "Som"), (1, "Luzes")]);
    assert!(matches!(
        library.remove_event_check(event, 5),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.toggle_event_check(event, 5),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn lock_template_link_and_checklist_survive_reopening() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let event;
    {
        let mut library = Library::open(&path).unwrap();
        event = library.create_event("2026-12-04", "Culto").unwrap();
        library.set_event_locked(event, true).unwrap();
        library.set_event_run_template(event, Some(7)).unwrap();
        library.add_event_check(event, "Projetor").unwrap();
        library.toggle_event_check(event, 0).unwrap();
    }
    let library = Library::open(&path).unwrap();
    assert!(library.event_locked(event).unwrap());
    assert_eq!(library.event_run_template(event).unwrap(), Some(7));
    let checks = library.event_checks(event).unwrap();
    assert_eq!(checks.len(), 1);
    assert!(checks[0].done);
}

/// Migrations through the run-order lock and checklist, which is `user_version` 14.
fn build_v14(conn: &rusqlite::Connection) {
    build_v13(conn);
    conn.execute_batch(super::MIGRATIONS[13].sql).unwrap();
    conn.pragma_update(None, "user_version", 14i64).unwrap();
}

#[test]
fn v14_database_gets_run_templates_and_keeps_its_events_checks_and_link() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v14(&conn);
        conn.execute_batch(
            "INSERT INTO events (id, date, name, locked, run_template_id)
             VALUES (1, '2026-12-04', 'Culto', 1, 9);
             INSERT INTO items (event_id, position, kind, section_name)
             VALUES (1, 0, 'section', 'Louvor');
             INSERT INTO event_checks (event_id, position, label, done)
             VALUES (1, 0, 'Projetor', 1);",
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    let event = EventId(1);
    assert_eq!(library.run_order(event).unwrap().len(), 1);
    assert!(library.event_locked(event).unwrap());
    assert_eq!(library.event_run_template(event).unwrap(), Some(9));
    assert!(library.event_checks(event).unwrap()[0].done);
    assert!(library.run_templates().unwrap().is_empty());
    let id = library
        .add_run_template("Culto", &strings(&["Louvor"]), &strings(&["09:00"]), &[])
        .unwrap();
    assert_eq!(library.run_template(id).unwrap().times, ["09:00"]);
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn at(date: &str, time: &str) -> chrono::NaiveDateTime {
    chrono::NaiveDateTime::parse_from_str(&format!("{date} {time}"), "%Y-%m-%d %H:%M:%S").unwrap()
}

fn sections_of(library: &Library, event: EventId) -> Vec<String> {
    library
        .run_order(event)
        .unwrap()
        .into_iter()
        .filter_map(|row| match row {
            RunItem::Section(section) => Some(section.name),
            _ => None,
        })
        .collect()
}

fn labels_of(library: &Library, event: EventId) -> Vec<(String, bool)> {
    library
        .event_checks(event)
        .unwrap()
        .into_iter()
        .map(|check| (check.label, check.done))
        .collect()
}

fn sunday_run_template(library: &mut Library) -> super::RunTemplateId {
    library
        .add_run_template(
            " Culto de domingo ",
            &strings(&["Louvor", "Palavra", "Avisos"]),
            &strings(&["18:30", "09:00"]),
            &strings(&["Projetor", "Som"]),
        )
        .unwrap()
}

#[test]
fn a_run_template_keeps_name_sections_times_and_checks_in_order() {
    let mut library = memory();
    let id = sunday_run_template(&mut library);
    let template = library.run_template(id).unwrap();
    assert_eq!(template.name, "Culto de domingo");
    assert_eq!(template.sections, ["Louvor", "Palavra", "Avisos"]);
    assert_eq!(template.times, ["09:00", "18:30"]);
    assert_eq!(template.checks, ["Projetor", "Som"]);
    assert_eq!(library.run_templates().unwrap(), [template]);

    library
        .update_run_template(id, "Culto", &strings(&["Palavra"]), &[], &[])
        .unwrap();
    let template = library.run_template(id).unwrap();
    assert_eq!(template.name, "Culto");
    assert_eq!(template.sections, ["Palavra"]);
    assert!(template.times.is_empty() && template.checks.is_empty());
}

#[test]
fn run_template_input_is_checked() {
    let mut library = memory();
    let add = |library: &mut Library, name: &str, s: &[&str], t: &[&str], c: &[&str]| {
        library.add_run_template(name, &strings(s), &strings(t), &strings(c))
    };
    assert!(matches!(
        add(&mut library, "  ", &[], &[], &[]),
        Err(LibraryError::EmptyName)
    ));
    assert!(matches!(
        add(&mut library, "A", &[" "], &[], &[]),
        Err(LibraryError::EmptyName)
    ));
    assert!(matches!(
        add(&mut library, "A", &[], &[], &["  "]),
        Err(LibraryError::EmptyLabel)
    ));
    for bad in ["9:00", "24:00", "09:60", "0900", "09-00", ""] {
        assert!(
            matches!(
                add(&mut library, "A", &[], &[bad], &[]),
                Err(LibraryError::BadTime(_))
            ),
            "{bad}"
        );
    }
    assert!(library.run_templates().unwrap().is_empty());
    // A repeated time is stored once.
    let id = add(&mut library, "A", &[], &["09:00", "09:00"], &[]).unwrap();
    assert_eq!(library.run_template(id).unwrap().times, ["09:00"]);
}

#[test]
fn run_template_names_are_unique() {
    let mut library = memory();
    let first = sunday_run_template(&mut library);
    assert!(matches!(
        library.add_run_template("Culto de domingo", &[], &[], &[]),
        Err(LibraryError::Duplicate(_))
    ));
    let second = library.add_run_template("Jovens", &[], &[], &[]).unwrap();
    assert!(matches!(
        library.update_run_template(second, " Culto de domingo", &[], &[], &[]),
        Err(LibraryError::Duplicate(_))
    ));
    // Keeping its own name is fine.
    library
        .update_run_template(first, "Culto de domingo", &[], &[], &[])
        .unwrap();
    assert_eq!(library.run_template(second).unwrap().name, "Jovens");
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    library.set_event_locked(event, true).unwrap();
    assert!(matches!(
        library.save_event_as_run_template(event, "Jovens"),
        Err(LibraryError::Duplicate(_))
    ));
}

#[test]
fn next_occurrence_is_today_before_and_at_the_time_and_tomorrow_after() {
    let day = |date: &str| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
    assert_eq!(
        super::next_occurrence("09:00", at("2026-12-04", "08:59:59")).unwrap(),
        day("2026-12-04")
    );
    assert_eq!(
        super::next_occurrence("09:00", at("2026-12-04", "09:00:00")).unwrap(),
        day("2026-12-04")
    );
    // Seconds inside the minute do not push it to tomorrow.
    assert_eq!(
        super::next_occurrence("09:00", at("2026-12-04", "09:00:30")).unwrap(),
        day("2026-12-04")
    );
    assert_eq!(
        super::next_occurrence("09:00", at("2026-12-04", "09:01:00")).unwrap(),
        day("2026-12-05")
    );
    // Month and year rollover.
    assert_eq!(
        super::next_occurrence("00:00", at("2026-12-31", "23:00:00")).unwrap(),
        day("2027-01-01")
    );
    assert!(matches!(
        super::next_occurrence("9", at("2026-12-04", "08:00:00")),
        Err(LibraryError::BadTime(_))
    ));
}

#[test]
fn a_run_order_from_a_template_has_its_sections_checklist_name_date_and_link() {
    let mut library = memory();
    let id = sunday_run_template(&mut library);
    let now = at("2026-12-04", "10:00:00");

    let tomorrow = library
        .create_event_from_run_template(id, "09:00", now)
        .unwrap();
    let event = library.event(tomorrow).unwrap();
    assert_eq!(event.date, "2026-12-05");
    assert_eq!(event.name, "Culto de domingo");
    assert_eq!(
        sections_of(&library, tomorrow),
        ["Louvor", "Palavra", "Avisos"]
    );
    assert_eq!(library.run_order(tomorrow).unwrap().len(), 3);
    assert_eq!(
        labels_of(&library, tomorrow),
        [("Projetor".to_owned(), false), ("Som".to_owned(), false)]
    );
    assert_eq!(library.event_run_template(tomorrow).unwrap(), Some(id.0));
    assert!(!library.event_locked(tomorrow).unwrap());

    let today = library
        .create_event_from_run_template(id, "18:30", now)
        .unwrap();
    assert_eq!(library.event(today).unwrap().date, "2026-12-04");

    // A time the template does not hold, or a missing template, makes nothing.
    let before = library.events().unwrap().len();
    assert!(matches!(
        library.create_event_from_run_template(id, "12:00", now),
        Err(LibraryError::BadTime(_))
    ));
    assert!(matches!(
        library.create_event_from_run_template(super::RunTemplateId(99), "09:00", now),
        Err(LibraryError::NotFound)
    ));
    assert_eq!(library.events().unwrap().len(), before);
}

#[test]
fn a_run_order_on_a_chosen_day_keeps_its_day_time_and_name() {
    let mut library = memory();
    let id = sunday_run_template(&mut library);

    let event = library
        .create_event_on_run_template(id, "2026-12-29", "19:30", "Culto especial")
        .unwrap();
    let found = library.event(event).unwrap();
    assert_eq!(
        (
            found.date.as_str(),
            found.time.as_str(),
            found.name.as_str()
        ),
        ("2026-12-29", "19:30", "Culto especial")
    );
    assert_eq!(
        sections_of(&library, event),
        ["Louvor", "Palavra", "Avisos"]
    );
    assert_eq!(library.event_run_template(event).unwrap(), Some(id.0));

    // Any time is fine here, not only the template's; a bad day or time makes nothing.
    let before = library.events().unwrap().len();
    assert!(matches!(
        library.create_event_on_run_template(id, "29/12", "09:00", "x"),
        Err(LibraryError::BadDate(_))
    ));
    assert!(matches!(
        library.create_event_on_run_template(id, "2026-12-29", "9h", "x"),
        Err(LibraryError::BadTime(_))
    ));
    assert_eq!(library.events().unwrap().len(), before);
}

#[test]
fn a_run_order_time_is_set_cleared_and_checked() {
    let mut library = memory();
    let event = library.create_event("2026-12-29", "Culto").unwrap();
    assert_eq!(library.event(event).unwrap().time, "");
    library.set_event_time(event, "18:00").unwrap();
    assert_eq!(library.events().unwrap()[0].time, "18:00");
    library.set_event_time(event, "").unwrap();
    assert_eq!(library.event(event).unwrap().time, "");
    assert!(matches!(
        library.set_event_time(event, "25:00"),
        Err(LibraryError::BadTime(_))
    ));
    assert!(matches!(
        library.set_event_time(EventId(99), "18:00"),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn a_blank_run_order_has_no_rows_checklist_or_link() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    assert!(library.run_order(event).unwrap().is_empty());
    assert!(library.event_checks(event).unwrap().is_empty());
    assert_eq!(library.event_run_template(event).unwrap(), None);
}

#[test]
fn a_copy_of_a_past_run_order_keeps_rows_data_link_and_unticks_the_checklist() {
    let root = tempfile::tempdir().unwrap();
    let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
    let template = sunday_run_template(&mut library);
    let song = library
        .add_song(&pasted_song("A", "B", "[Verso]\numa linha\n"))
        .unwrap();
    let image = import_png(&mut library, root.path(), "a.png", 10);
    let video = import_fake_video(&mut library, root.path(), "v.mp4");
    let ann = library.add_announcement("Luzes").unwrap();

    let past = library.create_event("2026-11-01", "Culto").unwrap();
    library
        .set_event_run_template(past, Some(template.0))
        .unwrap();
    library.set_event_background(past, Some(image)).unwrap();
    library.add_section(past, "Louvor", None).unwrap();
    let item = library.add_item(past, song).unwrap();
    library.set_item_arrangement(item, Some(&[])).unwrap();
    library.set_item_background(item, Some(image)).unwrap();
    let timing = timing_of(&[((0, 0), 4000)], &[], &[]);
    library.set_timing(song, Some(item), &timing).unwrap();
    let video_item = library.add_video_item(past, video).unwrap();
    library.set_video_end(video_item, VideoEnd::Loop).unwrap();
    library
        .add_deck_item(past, "Palavra", &[image, image])
        .unwrap();
    library.add_image_item(past, image).unwrap();
    library.add_announcement_item(past, ann).unwrap();
    library.add_event_check(past, "Projetor").unwrap();
    library.add_event_check(past, "Som").unwrap();
    library.toggle_event_check(past, 0).unwrap();
    library.set_event_locked(past, true).unwrap();

    let copy = library
        .copy_event(past, "2026-12-06", "Culto novo")
        .unwrap();
    let made = library.event(copy).unwrap();
    assert_eq!(
        (made.date.as_str(), made.name.as_str()),
        ("2026-12-06", "Culto novo")
    );
    assert_eq!(library.event_run_template(copy).unwrap(), Some(template.0));
    assert_eq!(library.event_background(copy).unwrap(), Some(image));
    assert!(!library.event_locked(copy).unwrap());
    assert_eq!(
        labels_of(&library, copy),
        [("Projetor".to_owned(), false), ("Som".to_owned(), false)]
    );
    // The source is untouched.
    assert_eq!(
        labels_of(&library, past),
        [("Projetor".to_owned(), true), ("Som".to_owned(), false)]
    );

    let old_rows = library.run_order(past).unwrap();
    let new_rows = library.run_order(copy).unwrap();
    assert_eq!(new_rows.len(), 6);
    assert!(matches!(&new_rows[0], RunItem::Section(s) if s.name == "Louvor"));
    let RunItem::Song(new_song) = &new_rows[1] else {
        panic!("song row expected");
    };
    assert_eq!(new_song.song, song);
    assert_eq!(new_song.arrangement, Some(Vec::new()));
    assert_eq!(library.item_background(new_song.id).unwrap(), Some(image));
    assert_eq!(library.timing(song, Some(new_song.id)).unwrap(), timing);
    assert!(
        matches!(&new_rows[2], RunItem::Video(v) if v.media == video && v.end == VideoEnd::Loop)
    );
    assert!(
        matches!(&new_rows[3], RunItem::Deck(d) if d.name == "Palavra" && d.images == [image, image])
    );
    assert!(matches!(&new_rows[4], RunItem::Image(i) if i.media == image));
    assert!(matches!(&new_rows[5], RunItem::Announcement(a) if a.announcement == ann));
    // Fresh row ids, so editing the copy leaves the source alone.
    for (old, new) in old_rows.iter().zip(&new_rows) {
        assert_ne!(old.id(), new.id());
    }
    library.remove_item(new_song.id).unwrap();
    assert_eq!(library.run_order(past).unwrap(), old_rows);
    assert_eq!(library.timing(song, Some(item)).unwrap(), timing);

    assert!(matches!(
        library.copy_event(past, "nope", "x"),
        Err(LibraryError::BadDate(_))
    ));
    assert!(matches!(
        library.copy_event(EventId(999), "2026-12-06", "x"),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn saving_a_run_order_as_a_template_takes_sections_and_checks_and_links_it() {
    let mut library = memory();
    let song = library
        .add_song(&pasted_song("A", "B", "[Verso]\numa linha\n"))
        .unwrap();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    library.add_section(event, "Louvor", None).unwrap();
    library.add_item(event, song).unwrap();
    library.add_section(event, "Palavra", None).unwrap();
    library.add_event_check(event, "Projetor").unwrap();
    library.toggle_event_check(event, 0).unwrap();
    library.set_event_locked(event, true).unwrap();

    let id = library.save_event_as_run_template(event, " Novo ").unwrap();
    let template = library.run_template(id).unwrap();
    assert_eq!(template.name, "Novo");
    assert_eq!(template.sections, ["Louvor", "Palavra"]);
    assert_eq!(template.checks, ["Projetor"]);
    assert!(template.times.is_empty());
    assert_eq!(library.event_run_template(event).unwrap(), Some(id.0));
    // Nothing of the run order changed, the tick included.
    assert_eq!(library.run_order(event).unwrap().len(), 3);
    assert_eq!(labels_of(&library, event), [("Projetor".to_owned(), true)]);

    assert!(matches!(
        library.save_event_as_run_template(event, "  "),
        Err(LibraryError::EmptyName)
    ));
    assert!(matches!(
        library.save_event_as_run_template(EventId(999), "Outro"),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn overwriting_the_linked_template_replaces_sections_and_checks_but_keeps_name_and_times() {
    let mut library = memory();
    let id = sunday_run_template(&mut library);
    let event = library
        .create_event_from_run_template(id, "09:00", at("2026-12-04", "08:00:00"))
        .unwrap();
    library.add_section(event, "Encerramento", None).unwrap();
    library.add_event_check(event, "Café").unwrap();

    library.overwrite_run_template(event).unwrap();
    let template = library.run_template(id).unwrap();
    assert_eq!(template.name, "Culto de domingo");
    assert_eq!(template.times, ["09:00", "18:30"]);
    assert_eq!(
        template.sections,
        ["Louvor", "Palavra", "Avisos", "Encerramento"]
    );
    assert_eq!(template.checks, ["Projetor", "Som", "Café"]);
    // Run orders made earlier are not rewritten by the template.
    let other = library
        .create_event_from_run_template(id, "09:00", at("2026-12-04", "08:00:00"))
        .unwrap();
    assert_eq!(sections_of(&library, other).len(), 4);

    let unlinked = library.create_event("2026-12-04", "Solto").unwrap();
    assert!(matches!(
        library.overwrite_run_template(unlinked),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn deleting_a_template_unlinks_its_run_orders_and_keeps_their_rows() {
    let mut library = memory();
    let id = sunday_run_template(&mut library);
    let other = library.add_run_template("Jovens", &[], &[], &[]).unwrap();
    let now = at("2026-12-04", "08:00:00");
    let first = library
        .create_event_from_run_template(id, "09:00", now)
        .unwrap();
    let second = library
        .create_event_from_run_template(id, "18:30", now)
        .unwrap();
    let kept = library.create_event("2026-12-04", "Outro").unwrap();
    library.set_event_run_template(kept, Some(other.0)).unwrap();

    library.delete_run_template(id).unwrap();
    assert_eq!(library.event_run_template(first).unwrap(), None);
    assert_eq!(library.event_run_template(second).unwrap(), None);
    assert_eq!(library.event_run_template(kept).unwrap(), Some(other.0));
    assert_eq!(sections_of(&library, first).len(), 3);
    assert_eq!(library.event_checks(first).unwrap().len(), 2);
    assert!(matches!(
        library.run_template(id),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.delete_run_template(id),
        Err(LibraryError::NotFound)
    ));
    assert!(matches!(
        library.overwrite_run_template(first),
        Err(LibraryError::NotFound)
    ));
    // The name is free again.
    library
        .add_run_template("Culto de domingo", &[], &[], &[])
        .unwrap();
}

#[test]
fn run_templates_survive_reopening() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let id;
    {
        let mut library = Library::open(&path).unwrap();
        id = sunday_run_template(&mut library);
    }
    let library = Library::open(&path).unwrap();
    assert_eq!(library.run_template(id).unwrap().sections.len(), 3);
}

/// Migrations through the run-order templates, which is `user_version` 15.
fn build_v15(conn: &rusqlite::Connection) {
    build_v14(conn);
    conn.execute_batch(super::MIGRATIONS[14].sql).unwrap();
    conn.pragma_update(None, "user_version", 15i64).unwrap();
}

#[test]
fn v15_database_gets_the_special_section_column_and_keeps_its_sections() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v15(&conn);
        conn.execute_batch(
            "INSERT INTO events (id, date, name) VALUES (1, '2026-12-04', 'Culto');
             INSERT INTO items (event_id, position, kind, section_name)
             VALUES (1, 0, 'section', 'Anúncios');
             INSERT INTO announcements (id, name, text, last_used) VALUES (3, 'Carro', 'x', 1);
             INSERT INTO items (event_id, position, kind, announcement_id)
             VALUES (1, 1, 'announcement', 3);",
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    let event = EventId(1);
    let rows = library.run_order(event).unwrap();
    assert_eq!(rows.len(), 2);
    match &rows[0] {
        RunItem::Section(section) => {
            assert_eq!(section.name, "Anúncios");
            assert!(!section.special, "an old section is never the special one");
        }
        other => panic!("{other:?}"),
    }
    // The old section named like the special one is not reused: a new special one is made.
    library
        .add_announcement_to_run(event, 3, "Anúncios")
        .unwrap();
    assert_eq!(sections_of(&library, event), ["Anúncios", "Anúncios"]);
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

/// Migrations through the special section, which is `user_version` 16.
fn build_v16(conn: &rusqlite::Connection) {
    build_v15(conn);
    conn.execute_batch(super::MIGRATIONS[15].sql).unwrap();
    conn.pragma_update(None, "user_version", 16i64).unwrap();
}

#[test]
fn v16_database_gets_the_video_volume_column_and_old_videos_keep_the_full_level() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v16(&conn);
        conn.execute_batch(
            "INSERT INTO events (id, date, name) VALUES (1, '2026-12-04', 'Culto');
             INSERT INTO media (id, kind, name, file, sha256, added_at)
             VALUES (5, 'video', 'Clip', 'clip.mp4', 'abc', 1);
             INSERT INTO items (event_id, position, kind, media_id, video_end)
             VALUES (1, 0, 'video', 5, 'loop');",
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    let rows = library.run_order(EventId(1)).unwrap();
    let id = match &rows[0] {
        RunItem::Video(video) => {
            assert_eq!(video.volume, 100);
            assert_eq!(video.end, VideoEnd::Loop);
            video.id
        }
        other => panic!("{other:?}"),
    };
    library.set_video_volume(id, 35).unwrap();
    library.set_video_volume(id, 250).unwrap();
    match &library.run_order(EventId(1)).unwrap()[0] {
        RunItem::Video(video) => assert_eq!(video.volume, 100),
        other => panic!("{other:?}"),
    }
    library.set_video_volume(id, 35).unwrap();
    assert!(matches!(
        library.set_video_volume(ItemId(999), 10),
        Err(LibraryError::NotFound)
    ));
    drop(library);
    let library = Library::open(&path).unwrap();
    match &library.run_order(EventId(1)).unwrap()[0] {
        RunItem::Video(video) => assert_eq!(video.volume, 35),
        other => panic!("{other:?}"),
    }
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

#[test]
fn a_new_image_is_fill_and_setting_a_mode_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("patmos.db");
    let src = root.path().join("a.png");
    write_rgb(&src, 2, 3, [1, 2, 3]);
    let id = {
        let mut library = Library::open(&db).unwrap();
        let id = library.import_media(&src).unwrap();
        assert_eq!(library.get_media(id).unwrap().encaixe, Encaixe::Fill);
        library.set_encaixe(id, "stretch").unwrap();
        assert!(matches!(
            library.set_encaixe(id, "cover"),
            Err(LibraryError::InvalidEncaixe)
        ));
        assert_eq!(library.get_media(id).unwrap().encaixe, Encaixe::Stretch);
        assert!(matches!(
            library.set_encaixe(MediaId(404), "fit"),
            Err(LibraryError::NotFound)
        ));
        id
    };
    let library = Library::open(&db).unwrap();
    assert_eq!(library.get_media(id).unwrap().encaixe, Encaixe::Stretch);
}

#[test]
fn an_existing_library_gains_encaixe_as_fit() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v17(&conn);
        conn.execute_batch(
            "INSERT INTO media (kind, name, file, width, height, sha256, added_at)
             VALUES ('image', 'a.png', 'abc-a.png', 2, 3, 'abc', 1);",
        )
        .unwrap();
    }
    let library = Library::open(&path).unwrap();
    let media = library.media().unwrap();
    assert_eq!(media.len(), 1);
    assert_eq!(media[0].encaixe, Encaixe::Fit);
    assert_eq!(media[0].width, Some(2));
    assert_eq!(media[0].height, Some(3));
}

/// Migrations through a video's volume, which is `user_version` 17. Encaixe is the next step.
fn build_v17(conn: &rusqlite::Connection) {
    build_v16(conn);
    conn.execute_batch(super::MIGRATIONS[16].sql).unwrap();
    conn.pragma_update(None, "user_version", 17i64).unwrap();
}

/// Migrations through encaixe, which is `user_version` 18.
fn build_v18(conn: &rusqlite::Connection) {
    build_v17(conn);
    conn.execute_batch(super::MIGRATIONS[17].sql).unwrap();
    conn.pragma_update(None, "user_version", 18i64).unwrap();
}

/// Migrations through a run order's time of day, which is `user_version` 19.
fn build_v19(conn: &rusqlite::Connection) {
    build_v18(conn);
    conn.execute_batch(super::MIGRATIONS[18].sql).unwrap();
    conn.pragma_update(None, "user_version", 19i64).unwrap();
}

#[test]
fn a_second_path_that_cannot_be_removed_keeps_the_row_and_the_path() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    let mut library = memory();
    let id = library.import_media(&first).unwrap();
    let held = root.path().join("held");
    std::fs::create_dir(&held).unwrap();
    let second = held.join("b.png");
    write_rgb(&second, 2, 2, [1, 2, 3]);
    let mut locked = std::fs::metadata(&held).unwrap().permissions();
    locked.set_readonly(true);
    std::fs::set_permissions(&held, locked).unwrap();
    // A readonly directory blocks the delete on Unix. Windows ignores that
    // flag on a directory, so the file is held open without delete sharing.
    #[cfg(windows)]
    let _deny_delete = {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        const FILE_SHARE_WRITE: u32 = 2;
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .open(&second)
            .unwrap()
    };
    let result = library.import_media(&second);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut open = std::fs::metadata(&held).unwrap().permissions();
        open.set_mode(0o755);
        std::fs::set_permissions(&held, open).unwrap();
    }
    assert!(
        result.is_err(),
        "the add fails when the source cannot be removed"
    );
    assert!(second.is_file());
    let rows = library.media().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
}

fn special_sections(library: &Library, event: EventId) -> Vec<ItemId> {
    library
        .run_order(event)
        .unwrap()
        .into_iter()
        .filter_map(|row| match row {
            RunItem::Section(section) if section.special => Some(section.id),
            _ => None,
        })
        .collect()
}

#[test]
fn an_announcement_goes_into_a_special_section_made_at_the_end_the_first_time() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let first = library.add_section(event, "Louvor", None).unwrap();
    let car = library.add_announcement("Carro").unwrap();
    let door = library.add_announcement("Porta").unwrap();

    let a = library
        .add_announcement_to_run(event, car, "Anúncios")
        .unwrap();
    let rows = library.run_order(event).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].id(), first);
    match &rows[1] {
        RunItem::Section(section) => {
            assert!(section.special);
            assert_eq!(section.name, "Anúncios");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(rows[2].id(), a);

    // The next one joins the same section, even when a section follows it.
    let last = library.add_section(event, "Palavra", None).unwrap();
    let b = library
        .add_announcement_to_run(event, door, "Anúncios")
        .unwrap();
    let ids: Vec<ItemId> = library
        .run_order(event)
        .unwrap()
        .iter()
        .map(RunItem::id)
        .collect();
    assert_eq!(ids[2..], [a, b, last]);
    assert_eq!(special_sections(&library, event).len(), 1);
    // The announcement moves to the top of the library.
    assert_eq!(library.announcements().unwrap()[0].id, door);
}

#[test]
fn removing_the_special_section_makes_the_next_announcement_make_it_again() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let car = library.add_announcement("Carro").unwrap();
    library
        .add_announcement_to_run(event, car, "Anúncios")
        .unwrap();
    let head = special_sections(&library, event)[0];
    library.remove_item(head).unwrap();
    assert!(special_sections(&library, event).is_empty());
    library
        .add_announcement_to_run(event, car, "Anúncios")
        .unwrap();
    let again = special_sections(&library, event);
    assert_eq!(again.len(), 1);
    assert_ne!(again[0], head);
}

#[test]
fn a_locked_run_order_refuses_an_announcement_and_an_unknown_one_is_not_found() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let car = library.add_announcement("Carro").unwrap();
    assert!(matches!(
        library.add_announcement_to_run(event, 999, "Anúncios"),
        Err(LibraryError::NotFound)
    ));
    assert!(library.run_order(event).unwrap().is_empty());
    library.set_event_locked(event, true).unwrap();
    assert!(matches!(
        library.add_announcement_to_run(event, car, "Anúncios"),
        Err(LibraryError::EventLocked)
    ));
    assert!(library.run_order(event).unwrap().is_empty());
}

#[test]
fn a_copied_run_order_keeps_the_special_section_and_a_template_leaves_it_out() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    library.add_section(event, "Louvor", None).unwrap();
    let car = library.add_announcement("Carro").unwrap();
    library
        .add_announcement_to_run(event, car, "Anúncios")
        .unwrap();
    let template = library
        .save_event_as_run_template(event, "Domingo")
        .unwrap();
    assert_eq!(library.run_template(template).unwrap().sections, ["Louvor"]);
    let copy = library.copy_event(event, "2026-12-11", "Copia").unwrap();
    assert_eq!(special_sections(&library, copy).len(), 1);
}

#[test]
fn section_autoplay_settings_are_stored_while_locked_and_only_on_a_section() {
    let mut library = memory();
    let event = library.create_event("2026-12-04", "Culto").unwrap();
    let song = library.add_song(&full_song()).unwrap();
    let row = library.add_item(event, song).unwrap();
    let section = library.add_section(event, "Louvor", None).unwrap();
    library.set_event_locked(event, true).unwrap();
    library
        .set_section_auto(section, Some(r#"{"secs":10}"#))
        .unwrap();
    let stored = |library: &Library| match &library.run_order(event).unwrap()[1] {
        RunItem::Section(section) => section.auto.clone(),
        other => panic!("expected a section, got {other:?}"),
    };
    assert_eq!(stored(&library).as_deref(), Some(r#"{"secs":10}"#));
    library.set_section_auto(section, None).unwrap();
    assert_eq!(stored(&library), None);
    assert!(matches!(
        library.set_section_auto(row, Some("{}")),
        Err(LibraryError::NotFound)
    ));
}

#[test]
fn the_deck_library_lists_each_deck_once_newest_first() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let mut library = memory();
    let one = library.create_event("2026-11-28", "Culto").unwrap();
    let two = library.create_event("2026-11-29", "Outro").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    assert!(library.decks().unwrap().is_empty());
    library.add_deck_item(one, "Avisos", &[a, b]).unwrap();
    library.add_deck_item(two, "Avisos", &[a, b]).unwrap();
    library.add_deck_item(two, "Palavra", &[b]).unwrap();
    let decks = library.decks().unwrap();
    assert_eq!(decks.len(), 2, "a repeated deck is one entry");
    assert_eq!(decks[0].name, "Palavra");
    assert_eq!(decks[1].images, vec![a, b]);
}

/// Migrations through shipped stills, which is `user_version` 20. The caller inserts rows.
fn build_v20(conn: &rusqlite::Connection) {
    build_v19(conn);
    conn.execute_batch(super::MIGRATIONS[19].sql).unwrap();
    conn.pragma_update(None, "user_version", 20i64).unwrap();
}

fn deck_row(library: &Library, event: EventId, index: usize) -> super::DeckItem {
    match &library.run_order(event).unwrap()[index] {
        super::RunItem::Deck(deck) => deck.clone(),
        other => panic!("expected a deck, got {other:?}"),
    }
}

#[test]
fn a_v20_library_gains_one_deck_per_slides_entry_and_keeps_every_run_order() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v20(&conn);
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        conn.execute_batch(
            "INSERT INTO events (date, name) VALUES ('2026-12-06', 'Manhã'), ('2026-12-06', 'Noite');
             INSERT INTO media (kind, name, file, sha256, added_at) VALUES
               ('image', 'a.png', 'a.png', 'ha', 1),
               ('image', 'b.png', 'b.png', 'hb', 2),
               ('image', 'c.png', 'c.png', 'hc', 3);
             INSERT INTO items (event_id, position, kind, deck_name, deck_interval_ms, deck_loop)
               VALUES (1, 0, 'deck', 'Avisos', 4000, 0);
             INSERT INTO deck_images (item_id, position, media_id) VALUES (1, 0, 1), (1, 1, 2);
             INSERT INTO items (event_id, position, kind, deck_name, deck_interval_ms, deck_loop)
               VALUES (2, 0, 'deck', 'Avisos', NULL, 1);
             INSERT INTO deck_images (item_id, position, media_id) VALUES (2, 0, 1), (2, 1, 2);
             INSERT INTO items (event_id, position, kind, deck_name, deck_interval_ms, deck_loop)
               VALUES (2, 1, 'deck', 'Avisos', 8000, 0);
             INSERT INTO deck_images (item_id, position, media_id) VALUES (3, 0, 1), (3, 1, 3);
             INSERT INTO items (event_id, position, kind, deck_name, deck_interval_ms, deck_loop)
               VALUES (1, 1, 'deck', 'Palavra', NULL, 0);
             INSERT INTO deck_images (item_id, position, media_id) VALUES (4, 0, 2), (4, 1, 3);
             DELETE FROM media WHERE id = 3;",
        )
        .unwrap();
    }
    let library = Library::open(&path).unwrap();
    let morning = deck_row(&library, EventId(1), 0);
    assert_eq!(morning.name, "Avisos");
    assert_eq!(morning.images, vec![MediaId(1), MediaId(2)]);
    assert_eq!(morning.interval_ms, Some(4000));
    assert!(!morning.looping);
    let word = deck_row(&library, EventId(1), 1);
    assert_eq!(word.name, "Palavra");
    assert_eq!(
        word.images,
        vec![MediaId(2)],
        "the deleted image stays gone"
    );
    let night = deck_row(&library, EventId(2), 0);
    assert_eq!(night.name, "Avisos");
    assert_eq!(night.images, vec![MediaId(1), MediaId(2)]);
    assert_eq!(night.interval_ms, None);
    assert!(night.looping);
    let changed = deck_row(&library, EventId(2), 1);
    assert_eq!(changed.name, "Avisos");
    assert_eq!(changed.images, vec![MediaId(1)]);
    assert_eq!(changed.interval_ms, Some(8000));
    assert_eq!(
        morning.deck, night.deck,
        "the same slides entry is one deck"
    );
    assert_ne!(morning.deck, changed.deck, "a changed copy is its own deck");
    assert_ne!(morning.deck, word.deck);
    let listed = library.decks().unwrap();
    assert_eq!(listed.len(), 3);
    drop(library);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, super::MIGRATIONS.len() as i64);
}

#[test]
fn removing_a_deck_from_its_only_run_order_keeps_it_in_the_library() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    let mut library = memory();
    let event = library.create_event("2026-12-06", "Culto").unwrap();
    let image = library.import_media(&first).unwrap();
    let item = library.add_deck_item(event, "Avisos", &[image]).unwrap();
    library.remove_item(item).unwrap();
    assert!(library.run_order(event).unwrap().is_empty());
    let decks = library.decks().unwrap();
    assert_eq!(decks.len(), 1);
    assert_eq!(decks[0].name, "Avisos");
    assert_eq!(decks[0].images, vec![image]);
}

#[test]
fn editing_a_deck_with_one_user_changes_that_run_order() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let mut library = memory();
    let event = library.create_event("2026-12-06", "Culto").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    let item = library.add_deck_item(event, "Avisos", &[a, b]).unwrap();
    library
        .update_deck(item, "Avisos da noite", &[b], &[], Some(8_000), true)
        .unwrap();
    let deck = deck_row(&library, event, 0);
    assert_eq!(deck.name, "Avisos da noite");
    assert_eq!(deck.images, vec![b]);
    let listed = library.decks().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "Avisos da noite");
    assert_eq!(listed[0].images, vec![b]);
}

#[test]
fn editing_a_deck_with_two_users_changes_both_run_orders() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let mut library = memory();
    let one = library.create_event("2026-12-06", "Manhã").unwrap();
    let two = library.create_event("2026-12-06", "Noite").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    let item = library.add_deck_item(one, "Avisos", &[a, b]).unwrap();
    library.add_deck_item(two, "Avisos", &[a, b]).unwrap();
    assert_eq!(
        library
            .deck_run_orders(deck_row(&library, one, 0).deck)
            .unwrap(),
        2
    );
    library
        .update_deck(item, "Avisos", &[b], &[], None, false)
        .unwrap();
    assert_eq!(deck_row(&library, one, 0).images, vec![b]);
    assert_eq!(deck_row(&library, two, 0).images, vec![b]);
}

#[test]
fn a_copy_keeps_the_edit_in_one_run_order_only() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let mut library = memory();
    let one = library.create_event("2026-12-06", "Manhã").unwrap();
    let two = library.create_event("2026-12-06", "Noite").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    let item = library.add_deck_item(one, "Avisos", &[a, b]).unwrap();
    library.add_deck_item(two, "Avisos", &[a, b]).unwrap();
    let before = library
        .capture_deck(deck_row(&library, one, 0).deck)
        .unwrap();
    library
        .update_deck(item, "Avisos", &[b], &[], None, false)
        .unwrap();
    library.copy_deck_for_item(item, &before).unwrap();
    assert_eq!(deck_row(&library, one, 0).images, vec![b]);
    assert_eq!(deck_row(&library, two, 0).images, vec![a, b]);
    assert_ne!(
        deck_row(&library, one, 0).deck,
        deck_row(&library, two, 0).deck
    );
}

#[test]
fn deleting_a_deck_in_use_takes_it_out_of_the_run_order_and_the_library() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    let mut library = memory();
    let event = library.create_event("2026-12-06", "Culto").unwrap();
    let image = library.import_media(&first).unwrap();
    library.add_deck_item(event, "Avisos", &[image]).unwrap();
    let id = library.decks().unwrap()[0].id;
    let kept = library.capture_deck(id).unwrap();
    library.delete_deck(id).unwrap();
    assert!(library.decks().unwrap().is_empty());
    assert!(library.run_order(event).unwrap().is_empty());
    library.restore_deck(&kept).unwrap();
    assert_eq!(library.decks().unwrap()[0].name, "Avisos");
    assert_eq!(deck_row(&library, event, 0).images, vec![image]);
}

#[test]
fn restoring_a_deck_puts_back_a_removed_image() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let mut library = memory();
    let event = library.create_event("2026-12-06", "Culto").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    let item = library.add_deck_item(event, "Avisos", &[a, b]).unwrap();
    let id = deck_row(&library, event, 0).deck;
    let kept = library.capture_deck(id).unwrap();
    library
        .update_deck(item, "Avisos", &[a], &[], None, false)
        .unwrap();
    assert_eq!(deck_row(&library, event, 0).images, vec![a]);
    library.restore_deck(&kept).unwrap();
    assert_eq!(deck_row(&library, event, 0).images, vec![a, b]);
}

#[test]
fn a_template_counts_the_songs_that_use_it() {
    let mut library = memory();
    let one = library.add_song(&full_song()).unwrap();
    let two = library.add_song(&labeled_song()).unwrap();
    let template = library.add_template(&named_template("Rodapé")).unwrap();
    assert_eq!(library.template_song_count(template).unwrap(), 0);
    library.set_song_template(one, Some(template)).unwrap();
    library.set_song_template(two, Some(template)).unwrap();
    assert_eq!(library.template_song_count(template).unwrap(), 2);
    library.set_song_template(two, None).unwrap();
    assert_eq!(library.template_song_count(template).unwrap(), 1);
}

#[test]
fn restore_run_leaves_out_gone_rows_and_clears_missing_links() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("fundo.png");
    write_rgb(&path, 2, 2, [1, 2, 3]);
    let mut library = memory();
    let song = library.add_song(&full_song()).unwrap();
    let kept = library.add_song(&labeled_song()).unwrap();
    library
        .create_version(kept, "Ensaio", &labeled_song())
        .unwrap();
    let version = library.versions(kept).unwrap()[1].id;
    let mut look = Template::standard();
    look.name = "Culto".to_owned();
    let template = library.add_template(&look).unwrap();
    let media = library.import_media(&path).unwrap();
    let announcement = library.add_announcement("Carro").unwrap();
    let event = library.create_event("2026-12-06", "Culto").unwrap();
    let gone = library.add_item(event, song).unwrap();
    let stay = library.add_item(event, kept).unwrap();
    library.set_item_version(stay, Some(version)).unwrap();
    library.set_item_template(stay, Some(template)).unwrap();
    library.set_item_background(stay, Some(media)).unwrap();
    library.add_announcement_item(event, announcement).unwrap();
    let image = library.add_image_item(event, media).unwrap();
    let deck = library.add_deck_item(event, "Avisos", &[media]).unwrap();
    let capture = library.capture_run(event).unwrap();
    library.delete_song(song).unwrap();
    library.delete_version(version).unwrap();
    library.delete_template(template).unwrap();
    library.delete_announcement(announcement).unwrap();
    library.remove_item(image).unwrap();
    library.remove_item(deck).unwrap();
    library.delete_media(media).unwrap();
    library.restore_run(event, &capture).unwrap();
    let order = library.run_order(event).unwrap();
    assert!(
        order.iter().all(|item| item.id() != gone),
        "the deleted song stays out"
    );
    assert!(
        order.iter().all(|item| !matches!(
            item,
            super::RunItem::Image(_) | super::RunItem::Deck(_) | super::RunItem::Announcement(_)
        )),
        "gone media, deck and announcement stay out"
    );
    let row = song_rows(&library, event)
        .into_iter()
        .find(|item| item.id == stay)
        .expect("kept song");
    assert_eq!(row.version, None);
    assert_eq!(library.item_template(stay).unwrap(), None);
    assert_eq!(library.item_background(stay).unwrap(), None);
    let _ = (gone, image, deck);
}

#[test]
fn restore_deck_skips_a_deleted_image_and_a_deleted_run_order() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("a.png");
    let second = root.path().join("b.png");
    write_rgb(&first, 2, 2, [1, 2, 3]);
    write_rgb(&second, 2, 2, [4, 5, 6]);
    let path = root.path().join("patmos.db");
    let mut library = Library::open(&path).unwrap();
    let one = library.create_event("2026-12-06", "Manhã").unwrap();
    let two = library.create_event("2026-12-06", "Noite").unwrap();
    let a = library.import_media(&first).unwrap();
    let b = library.import_media(&second).unwrap();
    library.add_deck_item(one, "Avisos", &[a, b]).unwrap();
    library.add_deck_item(two, "Avisos", &[a, b]).unwrap();
    let id = library.decks().unwrap()[0].id;
    let kept = library.capture_deck(id).unwrap();
    library.delete_deck(id).unwrap();
    library.delete_media(b).unwrap();
    drop(library);
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        conn.execute("DELETE FROM events WHERE id = ?1", [two.0])
            .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    library.restore_deck(&kept).unwrap();
    assert_eq!(deck_row(&library, one, 0).images, vec![a]);
    assert!(library.event(two).is_err());
}

/// The name of the copy made before migrating to the newest version.
fn newest_copy() -> String {
    format!("patmos.db.before-{}", super::MIGRATIONS.len())
}

#[test]
fn opening_an_old_file_library_keeps_a_copy_from_before_the_migration() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v20(&conn);
    }
    let library = Library::open(&path).unwrap();
    drop(library);
    let copy = root.path().join(newest_copy());
    assert!(copy.is_file(), "the copy sits beside the library");
    let conn = rusqlite::Connection::open(&copy).unwrap();
    let version: i64 = conn.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(version, 20);
    let opened = rusqlite::Connection::open(&path).unwrap();
    let now: i64 = opened.pragma_query_one(None, "user_version").unwrap();
    assert_eq!(now, super::MIGRATIONS.len() as i64);
}

#[test]
fn a_new_file_library_and_an_up_to_date_one_keep_no_migration_copy() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    let library = Library::open(&path).unwrap();
    drop(library);
    assert!(!root.path().join(newest_copy()).exists());
    let library = Library::open(&path).unwrap();
    drop(library);
    let copies: Vec<_> = std::fs::read_dir(root.path())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().contains(".before-"))
        .collect();
    assert!(copies.is_empty(), "{copies:?}");
}

#[test]
fn only_the_newest_migration_copy_is_kept() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v20(&conn);
    }
    std::fs::write(root.path().join("patmos.db.before-20"), b"old").unwrap();
    let library = Library::open(&path).unwrap();
    drop(library);
    assert!(root.path().join(newest_copy()).is_file());
    assert!(!root.path().join("patmos.db.before-20").exists());
}

fn srgb_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(rgb: [u8; 3]) -> f64 {
    0.2126 * srgb_to_linear(rgb[0])
        + 0.7152 * srgb_to_linear(rgb[1])
        + 0.0722 * srgb_to_linear(rgb[2])
}

fn contrast_against_white(rgb: [u8; 3]) -> f64 {
    (1.0 + 0.05) / (relative_luminance(rgb) + 0.05)
}

#[test]
fn shipped_recipes_are_named_stills_of_both_kinds() {
    let list = recipes();
    assert_eq!(list.len(), 24);
    let names: Vec<_> = list
        .iter()
        .map(|recipe| (recipe.name_pt, recipe.name_en))
        .collect();
    assert_eq!(
        names,
        [
            ("Céu", "Sky"),
            ("Dourado", "Gold"),
            ("Marinho", "Marine"),
            ("Azul", "Blue"),
            ("Verde", "Green"),
            ("Terracota", "Terracotta"),
            ("Bege", "Beige"),
            ("Outono", "Autumn"),
            ("Horizonte", "Horizon"),
            ("Oliva", "Olive"),
            ("Poente", "Sunset"),
            ("Turquesa", "Turquoise"),
            ("Noite", "Night"),
            ("Carvão", "Charcoal"),
            ("Ardósia", "Slate"),
            ("Vinho", "Wine"),
            ("Floresta", "Forest"),
            ("Oceano", "Ocean"),
            ("Crepúsculo", "Dusk"),
            ("Âmbar", "Amber"),
            ("Musgo", "Moss"),
            ("Índigo", "Indigo"),
            ("Brasa", "Ember"),
            ("Névoa", "Mist"),
        ]
    );
    let flats = list
        .iter()
        .filter(|recipe| recipe.top == recipe.bottom)
        .count();
    let gradients = list
        .iter()
        .filter(|recipe| recipe.top != recipe.bottom)
        .count();
    assert!(flats >= 3, "flats {flats}");
    assert!(gradients >= 3, "gradients {gradients}");
    let richer_flats = list[..12]
        .iter()
        .filter(|recipe| recipe.top == recipe.bottom)
        .count();
    let richer_gradients = list[..12]
        .iter()
        .filter(|recipe| recipe.top != recipe.bottom)
        .count();
    assert!(richer_flats >= 1 && richer_gradients >= 1);
    let mut ids: Vec<_> = list.iter().map(|recipe| recipe.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 24);
}

#[test]
fn the_same_recipe_always_paints_the_same_png() {
    let recipe = recipes()
        .iter()
        .find(|recipe| recipe.top != recipe.bottom)
        .expect("a gradient");
    let first = paint_png(recipe).unwrap();
    let second = paint_png(recipe).unwrap();
    assert_eq!(first, second);
    let picture = image::load_from_memory(&first).unwrap();
    assert_eq!(picture.width(), STILL_WIDTH);
    assert_eq!(picture.height(), STILL_HEIGHT);
}

#[test]
fn a_dark_gradient_is_dithered_so_it_does_not_band() {
    let recipe = recipes()
        .iter()
        .find(|recipe| recipe.top != recipe.bottom)
        .expect("a gradient");
    let png = paint_png(recipe).unwrap();
    let picture = image::load_from_memory(&png).unwrap().to_rgb8();
    let mut differed = false;
    for y in 0..picture.height() {
        for x in 1..picture.width() {
            if picture.get_pixel(x, y) != picture.get_pixel(x - 1, y) {
                differed = true;
                break;
            }
        }
        if differed {
            break;
        }
    }
    assert!(
        differed,
        "a dithered gradient is not a run of identical pixels"
    );
}

/// Bayer 8×8, same table as the painter, so the test can undo the ±1 dither.
const BAYER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

fn undithered(rgb: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * STILL_WIDTH + x) * 3) as usize;
    let delta: i16 = if BAYER[(y % 8) as usize][(x % 8) as usize] < 32 {
        -1
    } else {
        1
    };
    [
        (i16::from(rgb[i]) - delta).clamp(0, 255) as u8,
        (i16::from(rgb[i + 1]) - delta).clamp(0, 255) as u8,
        (i16::from(rgb[i + 2]) - delta).clamp(0, 255) as u8,
    ]
}

fn luma(pixel: [u8; 3]) -> u16 {
    u16::from(pixel[0]) + u16::from(pixel[1]) + u16::from(pixel[2])
}

#[test]
fn a_vignette_has_no_corner_seam_and_no_hard_inner_edge() {
    let recipe = recipes()
        .iter()
        .find(|recipe| recipe.id == "ceu")
        .expect("Céu");
    let rgb = paint_rgb(recipe);
    let reach = 280u32;
    let mid_y = STILL_HEIGHT / 2;
    let mid_x = STILL_WIDTH / 2;

    // min(dx, dy) flattens as soon as a horizontal walk crosses the corner
    // diagonal: dy stays the nearer edge, so darkening stops changing. A vignette
    // keeps easing as the walk leaves the left side.
    let on_diagonal = luma(undithered(&rgb, 120, 120));
    let past_diagonal = luma(undithered(&rgb, 160, 120));
    assert!(
        past_diagonal > on_diagonal,
        "corner diagonal is a seam: luma stays {on_diagonal} then {past_diagonal}"
    );

    // Neighbouring pixels across that diagonal, and across the old inner rectangle,
    // change by at most one step once the dither is undone.
    for k in 0..24 {
        let a = undithered(&rgb, 108 + k, 132 - k);
        let b = undithered(&rgb, 109 + k, 131 - k);
        for c in 0..3 {
            let delta = i16::from(a[c]).abs_diff(i16::from(b[c]));
            assert!(
                delta <= 1,
                "corner diagonal jumps by {delta} at step {k} channel {c}"
            );
        }
    }
    for x in 100..160 {
        let a = undithered(&rgb, x, 120);
        let b = undithered(&rgb, x + 1, 120);
        for c in 0..3 {
            let delta = i16::from(a[c]).abs_diff(i16::from(b[c]));
            assert!(
                delta <= 1,
                "horizontal walk across the diagonal jumps by {delta} at x {x} channel {c}"
            );
        }
    }
    for x in (reach - 8)..=(reach + 8) {
        let a = undithered(&rgb, x, mid_y);
        let b = undithered(&rgb, x + 1, mid_y);
        for c in 0..3 {
            let delta = i16::from(a[c]).abs_diff(i16::from(b[c]));
            assert!(
                delta <= 1,
                "inner rectangle jumps by {delta} at x {x} channel {c}"
            );
        }
    }

    // A linear ramp still changes at a steady rate up to the old inner rectangle.
    // A vignette eases out, so the last stretch of the reach changes less than a
    // stretch of the same length nearer the rim.
    let rim = luma(undithered(&rgb, 100, mid_y));
    let mid_ramp = luma(undithered(&rgb, 130, mid_y));
    let near_inner = luma(undithered(&rgb, reach - 30, mid_y));
    let inner = luma(undithered(&rgb, reach, mid_y));
    let early = mid_ramp.abs_diff(rim);
    let late = inner.abs_diff(near_inner);
    assert!(
        late < early,
        "inner edge is still a hard stop: late {late} early {early}"
    );

    // Middle of each side: no darker than the old linear rim ramp.
    let edge = u32::from(recipe.edge);
    for dist in 0..reach {
        let fall = reach - dist;
        let amount = edge * fall / reach;
        for (x, y) in [
            (dist, mid_y),
            (STILL_WIDTH - 1 - dist, mid_y),
            (mid_x, dist),
            (mid_x, STILL_HEIGHT - 1 - dist),
        ] {
            let painted = undithered(&rgb, x, y);
            for (c, (&channel, &top)) in painted.iter().zip(recipe.top.iter()).enumerate() {
                let ceiling = (u32::from(top) * (255 - amount) / 255) as u8;
                assert!(
                    channel >= ceiling,
                    "mid-side darker than the old ramp at ({x},{y}) channel {c}: {channel} < {ceiling}"
                );
            }
        }
    }
}

#[test]
fn white_lyrics_meet_four_five_to_one_where_they_can_sit() {
    // Default margins are 5%; a template may set them to 0, so lyrics can sit on any pixel.
    for recipe in recipes() {
        let png = paint_png(recipe).unwrap();
        let picture = image::load_from_memory(&png).unwrap().to_rgb8();
        let mut brightest = [0u8; 3];
        let mut worst: f64 = f64::MAX;
        for pixel in picture.pixels() {
            let contrast = contrast_against_white(pixel.0);
            if contrast < worst {
                worst = contrast;
                brightest = pixel.0;
            }
        }
        assert!(
            worst >= 4.5,
            "{} contrast {worst:.2} at {brightest:?} is under 4.5:1",
            recipe.id
        );
    }
}

#[test]
fn a_new_library_gains_the_shipped_stills_once() {
    let mut library = memory();
    assert_eq!(library.ensure_generated_stills().unwrap(), 24);
    let media = library.media().unwrap();
    assert_eq!(media.len(), 24);
    assert!(media.iter().all(|file| file.kind == MediaKind::Image));
    assert!(media.iter().all(|file| file.width == Some(STILL_WIDTH)));
    assert!(media.iter().all(|file| file.height == Some(STILL_HEIGHT)));
    assert!(media.iter().all(|file| file.recipe.is_some()));
    let fundos = library.playlists().unwrap()[0].id;
    let members = library.playlist_media(fundos, None).unwrap();
    assert_eq!(members.len(), 24);
    assert_eq!(members[0].recipe.as_deref(), Some("ceu"));
    assert_eq!(members[12].recipe.as_deref(), Some("noite"));
    assert_eq!(library.ensure_generated_stills().unwrap(), 0);
    assert_eq!(library.media().unwrap().len(), 24);
}

#[test]
fn a_deleted_generated_still_stays_deleted() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let mut library = Library::open(&path).unwrap();
        library.ensure_generated_stills().unwrap();
        let gone = library
            .media()
            .unwrap()
            .into_iter()
            .find(|file| file.recipe.as_deref() == Some("noite"))
            .expect("Noite");
        library.delete_media(gone.id).unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    assert_eq!(library.ensure_generated_stills().unwrap(), 0);
    assert!(
        library
            .media()
            .unwrap()
            .iter()
            .all(|file| file.recipe.as_deref() != Some("noite"))
    );
    assert_eq!(library.media().unwrap().len(), 23);
}

#[test]
fn an_existing_library_gains_the_stills_and_keeps_what_it_had() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("keep.png");
    write_rgb(&src, 2, 3, [9, 8, 7]);
    let mut library = memory();
    let kept = library.import_media(&src).unwrap();
    let before = library.get_media(kept).unwrap();
    assert_eq!(library.ensure_generated_stills().unwrap(), 24);
    let after = library.get_media(kept).unwrap();
    assert_eq!(after, before);
    assert_eq!(library.media().unwrap().len(), 25);
}

#[test]
fn a_v19_library_gains_the_recipe_column_and_keeps_its_file() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v19(&conn);
        conn.execute_batch(
            "INSERT INTO media (kind, name, file, width, height, sha256, added_at, encaixe)
             VALUES ('image', 'keep.png', 'abc-keep.png', 2, 3, 'abc', 1, 'fit');",
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    let media = library.media().unwrap();
    assert_eq!(media.len(), 1);
    assert_eq!(media[0].name, "keep.png");
    assert_eq!(media[0].recipe, None);
    assert_eq!(library.ensure_generated_stills().unwrap(), 24);
    let kept = library.get_media(media[0].id).unwrap();
    assert_eq!(kept.name, "keep.png");
    assert_eq!(kept.recipe, None);
    assert_eq!(library.media().unwrap().len(), 25);
    assert_eq!(library.ensure_generated_stills().unwrap(), 0);
}

#[test]
fn shown_name_follows_the_language_until_the_file_is_renamed() {
    assert_eq!(super::shown_name(Some("noite"), "Noite", true), "Night");
    assert_eq!(super::shown_name(Some("noite"), "Night", false), "Noite");
    assert_eq!(
        super::shown_name(Some("noite"), "Meu fundo", true),
        "Meu fundo"
    );
    assert_eq!(super::shown_name(None, "keep.png", true), "keep.png");
}

#[test]
fn a_shared_library_gains_the_shipped_stills_once() {
    let library = Mutex::new(memory());
    assert_eq!(
        Library::ensure_generated_stills_shared(&library).unwrap(),
        24
    );
    assert_eq!(
        Library::ensure_generated_stills_shared(&library).unwrap(),
        0
    );
    assert_eq!(library.lock().unwrap().media().unwrap().len(), 24);
}

#[test]
fn a_library_with_the_dark_stills_gains_the_richer_ones_once() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let mut library = Library::open(&path).unwrap();
        library.ensure_generated_stills().unwrap();
        let richer: Vec<_> = library
            .media()
            .unwrap()
            .into_iter()
            .filter(|file| {
                matches!(
                    file.recipe.as_deref(),
                    Some(
                        "ceu"
                            | "dourado"
                            | "marinho"
                            | "azul"
                            | "verde"
                            | "terracota"
                            | "bege"
                            | "outono"
                            | "horizonte"
                            | "oliva"
                            | "poente"
                            | "turquesa"
                    )
                )
            })
            .collect();
        assert_eq!(richer.len(), 12);
        for file in richer {
            library.delete_media(file.id).unwrap();
        }
    }
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "DELETE FROM generated_stills WHERE recipe IN (
                'ceu','dourado','marinho','azul','verde','terracota',
                'bege','outono','horizonte','oliva','poente','turquesa')",
            [],
        )
        .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    assert_eq!(library.ensure_generated_stills().unwrap(), 12);
    assert_eq!(library.media().unwrap().len(), 24);
    assert_eq!(library.ensure_generated_stills().unwrap(), 0);
}

#[test]
fn a_recipe_this_library_has_not_recorded_is_added_once() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let mut library = Library::open(&path).unwrap();
        library.ensure_generated_stills().unwrap();
        let gone = library
            .media()
            .unwrap()
            .into_iter()
            .find(|file| file.recipe.as_deref() == Some("noite"))
            .expect("Noite");
        library.delete_media(gone.id).unwrap();
    }
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute("DELETE FROM generated_stills WHERE recipe = 'noite'", [])
            .unwrap();
    }
    let mut library = Library::open(&path).unwrap();
    assert_eq!(library.ensure_generated_stills().unwrap(), 1);
    assert_eq!(library.media().unwrap().len(), 24);
    assert_eq!(library.ensure_generated_stills().unwrap(), 0);
}

fn build_v21(conn: &rusqlite::Connection) {
    build_v20(conn);
    conn.execute_batch(super::MIGRATIONS[20].sql).unwrap();
    conn.pragma_update(None, "user_version", 21i64).unwrap();
}

/// Two images in the library, and a deck of `first, second, first`.
fn fit_deck() -> (Library, ItemId, super::DeckId, [MediaId; 2]) {
    let mut library = memory();
    let root = tempfile::tempdir().unwrap();
    let mut add = |name: &str, colour: u8| {
        let path = root.path().join(name);
        write_rgb(&path, 2, 2, [colour, 0, 0]);
        let id = library.import_media(&path).unwrap();
        library.set_encaixe(id, "fit").unwrap();
        id
    };
    let images = [add("a.png", 1), add("b.png", 2)];
    let event = library.create_event("2026-12-27", "Culto").unwrap();
    let item = library
        .add_deck_item(event, "Fotos", &[images[0], images[1], images[0]])
        .unwrap();
    let deck = deck_row(&library, event, 0).deck;
    (library, item, deck, images)
}

#[test]
fn a_v21_library_gives_each_slide_the_fit_its_file_had() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("patmos.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        build_v21(&conn);
        conn.execute_batch(
            "INSERT INTO events (date, name) VALUES ('2026-12-06', 'Manhã');
             INSERT INTO media (kind, name, file, sha256, added_at, encaixe) VALUES
               ('image', 'a.png', 'a.png', 'ha', 1, 'fill'),
               ('image', 'b.png', 'b.png', 'hb', 2, 'fit'),
               ('image', 'c.png', 'c.png', 'hc', 3, 'original');
             INSERT INTO decks (name) VALUES ('Avisos'), ('Fotos');
             INSERT INTO deck_slides (deck_id, position, media_id)
               VALUES (1, 0, 1), (1, 1, 2), (2, 0, 3), (2, 2, 1);
             INSERT INTO items (event_id, position, kind, deck_id, deck_name)
               VALUES (1, 0, 'deck', 1, 'Avisos'), (1, 1, 'deck', 2, 'Fotos');",
        )
        .unwrap();
    }
    let library = Library::open(&path).unwrap();
    let event = EventId(1);
    let first = deck_row(&library, event, 0);
    assert_eq!(first.images, [MediaId(1), MediaId(2)]);
    assert_eq!(first.fits, [Encaixe::Fill, Encaixe::Fit]);
    let second = deck_row(&library, event, 1);
    assert_eq!(second.images, [MediaId(3), MediaId(1)]);
    assert_eq!(second.fits, [Encaixe::Original, Encaixe::Fill]);
}

#[test]
fn a_fit_belongs_to_one_slide_and_leaves_the_file_and_the_other_decks() {
    let (mut library, item, deck, images) = fit_deck();
    let event = library.events().unwrap()[0].id;
    library.add_deck_item(event, "Outro", &[images[0]]).unwrap();
    library
        .set_deck_fit(deck, Some(&[2, 9]), Encaixe::Fill)
        .unwrap();
    let fits = |library: &Library, index| deck_row(library, event, index).fits;
    assert_eq!(
        fits(&library, 0),
        [Encaixe::Fit, Encaixe::Fit, Encaixe::Fill]
    );
    assert_eq!(fits(&library, 1), [Encaixe::Fit]);
    assert!(
        library
            .media()
            .unwrap()
            .iter()
            .all(|file| file.encaixe == Encaixe::Fit),
        "the file keeps its own"
    );

    let before = library.capture_deck(deck).unwrap();
    library.set_deck_fit(deck, None, Encaixe::Stretch).unwrap();
    assert_eq!(fits(&library, 0), [Encaixe::Stretch; 3]);
    library.restore_deck(&before).unwrap();
    assert_eq!(
        fits(&library, 0),
        [Encaixe::Fit, Encaixe::Fit, Encaixe::Fill]
    );

    let copy = library.duplicate_deck(deck).unwrap();
    assert_eq!(
        library.capture_deck(copy).unwrap().fits(),
        [Encaixe::Fit, Encaixe::Fit, Encaixe::Fill]
    );

    library.set_deck_fit(deck, None, Encaixe::Original).unwrap();
    let own = library.copy_deck_for_item(item, &before).unwrap();
    assert_eq!(
        library.capture_deck(own).unwrap().fits(),
        [Encaixe::Original; 3]
    );
    assert_eq!(
        library.capture_deck(deck).unwrap().fits(),
        [Encaixe::Fit, Encaixe::Fit, Encaixe::Fill]
    );
}

#[test]
fn a_fit_reaches_the_right_slide_after_a_file_left_a_gap() {
    let (mut library, _, deck, images) = fit_deck();
    library.delete_media(images[1]).unwrap();
    library
        .set_deck_fit(deck, Some(&[1]), Encaixe::Fill)
        .unwrap();
    assert_eq!(
        library.capture_deck(deck).unwrap().fits(),
        [Encaixe::Fit, Encaixe::Fill]
    );
}

#[test]
fn a_locked_run_order_still_lets_a_fit_change() {
    let (mut library, _, deck, _) = fit_deck();
    let event = library.events().unwrap()[0].id;
    library.set_event_locked(event, true).unwrap();
    library.set_deck_fit(deck, None, Encaixe::Fill).unwrap();
    assert_eq!(deck_row(&library, event, 0).fits, [Encaixe::Fill; 3]);
}

#[test]
fn a_file_imported_again_puts_back_the_stored_copy_that_was_gone() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = Library::open(&dir.path().join("library.db")).unwrap();
    let id = import_png(&mut library, dir.path(), "cruz.png", 10);
    let stored = library.get_media(id).unwrap().path;
    std::fs::remove_file(&stored).unwrap();
    assert_eq!(import_png(&mut library, dir.path(), "cruz.png", 10), id);
    assert!(stored.is_file(), "the operator's file is not thrown away");

    std::fs::write(&stored, b"cut short").unwrap();
    assert_eq!(import_png(&mut library, dir.path(), "cruz.png", 10), id);
    assert!(image::open(&stored).is_ok());
}

#[test]
fn a_chosen_file_repairs_everything_that_used_the_lost_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = Library::open(&dir.path().join("library.db")).unwrap();
    let lost = import_png(&mut library, dir.path(), "velha.png", 10);
    let other = import_png(&mut library, dir.path(), "outra.png", 20);
    library.set_encaixe(lost, "fill").unwrap();
    let event = library.create_event("2026-12-27", "Domingo").unwrap();
    library.add_image_item(event, lost).unwrap();
    library.add_image_item(event, lost).unwrap();
    library
        .add_deck_item(event, "Fotos", &[lost, other])
        .unwrap();
    library.set_event_background(event, Some(lost)).unwrap();
    std::fs::remove_file(library.get_media(lost).unwrap().path).unwrap();

    let source = dir.path().join("nova.png");
    write_rgb(&source, 640, 480, [30, 0, 0]);
    let shared = std::sync::Mutex::new(library);
    let new = Library::replace_media_shared(&shared, lost, &source).unwrap();
    let mut library = shared.into_inner().unwrap();
    let used: Vec<MediaId> = library
        .run_order(event)
        .unwrap()
        .into_iter()
        .flat_map(|item| match item {
            RunItem::Image(image) => vec![image.media],
            RunItem::Deck(deck) => deck.images,
            _ => Vec::new(),
        })
        .collect();
    assert_eq!(used, [new, new, new, other]);
    assert_eq!(library.event_background(event).unwrap(), Some(new));
    assert_eq!(library.get_media(new).unwrap().encaixe.as_str(), "fill");
    assert!(matches!(
        library.get_media(lost),
        Err(LibraryError::NotFound)
    ));

    // A file the library already has is used as it is, and a video cannot replace an image.
    let same = dir.path().join("outra-vez.png");
    write_rgb(&same, 640, 480, [20, 0, 0]);
    let video = dir.path().join("recado.mp4");
    std::fs::write(&video, b"video").unwrap();
    let shared = std::sync::Mutex::new(library);
    assert_eq!(
        Library::replace_media_shared(&shared, new, &same).unwrap(),
        other
    );
    assert!(matches!(
        Library::replace_media_shared(&shared, other, &video),
        Err(LibraryError::WrongMediaKind)
    ));
    assert!(video.is_file());
    library = shared.into_inner().unwrap();
    assert!(library.get_media(other).unwrap().path.is_file());
}

#[test]
fn last_used_is_the_newest_date_that_has_come() {
    let mut library = memory();
    let song = library
        .add_song(&pasted_song("A", "x", "uma linha"))
        .unwrap();
    for date in ["2026-01-04", "2026-03-01", "2026-09-06"] {
        let event = library.create_event(date, "Culto").unwrap();
        library.add_item(event, song).unwrap();
    }
    let used = library.last_used("2026-08-01").unwrap();
    assert_eq!(
        used.songs.get(&song).map(String::as_str),
        Some("2026-03-01")
    );
    assert!(library.last_used("2025-12-31").unwrap().songs.is_empty());
    assert!(used.media.is_empty() && used.decks.is_empty());
}

#[test]
fn a_deleted_run_order_is_gone_after_the_next_start_and_not_before() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("patmos.db");
    let mut library = Library::open(&path).expect("open");
    let kept = library.create_event("2026-01-04", "Fica").expect("kept");
    let gone = library.create_event("2026-01-11", "Sai").expect("gone");
    library.add_section(gone, "Louvor", None).expect("section");
    library.delete_event(gone).expect("delete");
    assert_eq!(library.events().expect("events").len(), 1);
    library.undelete_event(gone).expect("back");
    assert_eq!(library.run_order(gone).expect("rows").len(), 1);
    library.delete_event(gone).expect("delete again");
    drop(library);
    let library = Library::open(&path).expect("again");
    assert!(matches!(library.event(gone), Err(LibraryError::NotFound)));
    assert_eq!(library.events().expect("events")[0].id, kept);
}

/// Imports the file `name` with these bytes and gives back its row. The source must still be
/// there when `kept`.
fn imported(name: &str, bytes: &[u8], kept: bool) -> super::Media {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let path = root.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    let id = library.import_media(&path).unwrap();
    assert_eq!(path.is_file(), kept, "{name}");
    let row = library.get_media(id).unwrap();
    assert!(row.path.is_file(), "{name}");
    let leftovers = std::fs::read_dir(library.media_dir())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .count();
    assert_eq!(leftovers, 1, "{name}: no working file is left");
    row
}

fn encoded(width: u32, height: u32, format: image::ImageFormat) -> Vec<u8> {
    let picture = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        width,
        height,
        image::Rgb([10, 200, 30]),
    ));
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn gif(frames: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
        for shade in 0..frames {
            let frame = image::RgbaImage::from_pixel(4, 2, image::Rgba([shade * 90, 0, 0, 255]));
            encoder.encode_frame(image::Frame::new(frame)).unwrap();
        }
    }
    bytes
}

#[test]
fn a_heic_becomes_a_jpeg_and_the_original_stays() {
    let row = imported("IMG_1.HEIC", include_bytes!("testdata/small.heic"), true);
    assert_eq!(row.kind, MediaKind::Image);
    assert_eq!(row.name, "IMG_1.jpg");
    assert_eq!((row.width, row.height), (Some(96), Some(64)));
}

#[test]
fn a_photo_stored_sideways_is_turned_upright() {
    // The HEIC says "turn me" in its own box; the JPEG says it in EXIF.
    let row = imported("de-lado.heic", include_bytes!("testdata/turned.heic"), true);
    assert_eq!((row.width, row.height), (Some(64), Some(96)));

    let mut jpeg = encoded(8, 4, image::ImageFormat::Jpeg);
    let mut exif = b"Exif\0\0II*\0\x08\0\0\0\x01\0".to_vec();
    // Orientation, one short, 6: turn 90 degrees clockwise.
    exif.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]);
    let mut app1 = vec![0xFF, 0xE1];
    app1.extend(u16::try_from(exif.len() + 2).unwrap().to_be_bytes());
    app1.extend(exif);
    jpeg.splice(2..2, app1);
    let row = imported("de-lado.jpg", &jpeg, true);
    assert_eq!((row.width, row.height), (Some(4), Some(8)));
}

#[test]
fn bmp_and_a_still_gif_become_png_and_a_moving_gif_is_a_video() {
    let row = imported("a.bmp", &encoded(4, 2, image::ImageFormat::Bmp), true);
    assert_eq!((row.kind, row.name.as_str()), (MediaKind::Image, "a.png"));
    let row = imported("b.gif", &gif(1), true);
    assert_eq!((row.kind, row.name.as_str()), (MediaKind::Image, "b.png"));
    let row = imported("c.gif", &gif(2), false);
    assert_eq!((row.kind, row.name.as_str()), (MediaKind::Video, "c.gif"));
    let row = imported("d.avi", b"video", false);
    assert_eq!(row.kind, MediaKind::Video);
}

#[test]
fn a_damaged_heic_adds_nothing_and_stays_where_it_is() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let path = root.path().join("ruim.heic");
    std::fs::write(&path, &include_bytes!("testdata/small.heic")[..200]).unwrap();
    assert!(library.import_media(&path).is_err());
    assert!(path.is_file());
    assert!(library.media().unwrap().is_empty());
}

#[test]
fn the_same_heic_twice_is_one_file() {
    let root = tempfile::tempdir().unwrap();
    let mut library = memory();
    let path = root.path().join("a.heic");
    std::fs::write(&path, include_bytes!("testdata/small.heic")).unwrap();
    let first = library.import_media(&path).unwrap();
    assert_eq!(library.import_media(&path).unwrap(), first);
}

#[test]
fn a_songs_background_is_kept_when_the_run_orders_are_forgotten_and_goes_with_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fundo.png");
    image::RgbImage::new(2, 3).save(&file).unwrap();
    let mut library = Library::open_in_memory().unwrap();
    let song = library
        .add_song(&Song {
            title: "Canção".to_owned(),
            ..Song::default()
        })
        .unwrap();
    let media = library.import_media(&file).unwrap();
    assert!(library.song_backgrounds().unwrap().is_empty());

    library
        .set_song_background(song, Some(SongBackground::Look(u64::MAX - 1)))
        .unwrap();
    assert_eq!(
        library.song_backgrounds().unwrap()[&song],
        SongBackground::Look(u64::MAX - 1)
    );
    library
        .set_song_background(song, Some(SongBackground::Media(media)))
        .unwrap();
    library.forget_backgrounds().unwrap();
    assert_eq!(
        library.song_backgrounds().unwrap()[&song],
        SongBackground::Media(media)
    );
    library.delete_media(media).unwrap();
    assert!(library.song_backgrounds().unwrap().is_empty());
}
