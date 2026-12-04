//! Opening the library, the first event, crash recovery, and the clicks that put a song on the output.
//!
//! Nothing here draws a window. Start-up ([`recovery`]), the selection rules ([`selection`])
//! and the run-order decisions ([`live`]) live in submodules so they can be tested without egui.

mod live;
mod recovery;
mod selection;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDate};
use patmos_library::{ImportMode, ImportReport, Library, LibraryError};

use crate::i18n::Tr;

pub use live::{deleting_ends_live, kept_selection, removing_ends_live};
#[cfg(test)]
pub use recovery::{EventPlan, LiveLookup, RecoveryNotice, recover};
pub use recovery::{RestoredLive, Session, database_path, load_session, startup_message};
pub use selection::{
    Activation, NodeTarget, PointerEffect, PreviewSlide, Selection, activate, chip_row,
    node_target, pointer_effect, preview_of_detour, preview_of_row, preview_picture,
};

/// Fluent name for a new event, for example "Domingo, 30/11".
pub fn default_event_name(tr: &Tr, date: NaiveDate) -> String {
    tr.t_args(
        "event-default-name",
        &[
            ("weekday", weekday_key(date).to_owned()),
            ("day", date.day().to_string()),
            ("month", date.month().to_string()),
        ],
    )
}

/// The event menu row. The name is shown once when it already carries that date.
///
/// The default name is "Sábado, 28/11". Appending the formatted date repeats the day.
/// A name that does not contain the day and month keeps "{name} — {date}".
pub fn event_menu_label(tr: &Tr, name: &str, iso_date: &str) -> String {
    let date = format_event_date(tr, iso_date);
    if name_shows_date(name, &date) {
        name.to_owned()
    } else {
        tr.t_args(
            "event-menu-item",
            &[("name", name.to_owned()), ("date", date)],
        )
    }
}

/// `formatted` is [`format_event_date`]'s `day/month/year`. The name shows that date when it
/// contains the whole string, or the day and month on their own (`28/11` inside `28/11/2026`).
fn name_shows_date(name: &str, formatted: &str) -> bool {
    if formatted.is_empty() {
        return false;
    }
    if contains_date_token(name, formatted) {
        return true;
    }
    let Some((day_month, year)) = formatted.rsplit_once('/') else {
        return false;
    };
    year.len() == 4
        && year.chars().all(|c| c.is_ascii_digit())
        && day_month.contains('/')
        && contains_date_token(name, day_month)
}

/// `token` occurs in `name` and is not the tail or head of a longer number.
fn contains_date_token(name: &str, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    name.match_indices(token).any(|(index, _)| {
        let before = name[..index].chars().next_back();
        let after = name[index + token.len()..].chars().next();
        before.is_none_or(|c| !c.is_ascii_digit()) && after.is_none_or(|c| !c.is_ascii_digit())
    })
}

/// `YYYY-MM-DD` as `day/month/year`. A string that is not that date is returned unchanged.
pub fn format_event_date(tr: &Tr, date: &str) -> String {
    let Some((year, month, day)) = split_iso(date) else {
        return date.to_owned();
    };
    tr.t_args(
        "event-date",
        &[
            ("day", day.to_string()),
            ("month", month.to_string()),
            ("year", year.to_string()),
        ],
    )
}

/// Counts, then one line per file.
///
/// Each file is labelled only when every file that did not fail shares one outcome, so a mixed
/// report never assigns "added" to a file that was replaced. Failed files are always named.
pub fn format_import_report(tr: &Tr, files: &[PathBuf], report: &ImportReport) -> String {
    let mut lines = vec![import_summary(tr, report)];
    let failed: HashMap<&Path, &str> = report
        .failed
        .iter()
        .map(|(path, error)| (path.as_path(), error.as_str()))
        .collect();
    let ok = files
        .iter()
        .filter(|path| !failed.contains_key(path.as_path()))
        .count();
    let failed_in_list = files.len() - ok;
    let label = if failed.len() == failed_in_list {
        uniform_label(report, ok)
    } else {
        None
    };
    for path in files {
        let name = file_name(path);
        if let Some(error) = failed.get(path.as_path()) {
            lines.push(tr.t_args(
                "import-file-failed",
                &[("file", name), ("error", (*error).to_owned())],
            ));
        } else if let Some(id) = label {
            lines.push(tr.t_args(id, &[("file", name)]));
        }
    }
    for (path, error) in &report.failed {
        if files.iter().any(|file| file == path) {
            continue;
        }
        lines.push(tr.t_args(
            "import-file-failed",
            &[
                ("file", path.display().to_string()),
                ("error", error.clone()),
            ],
        ));
    }
    lines.join("\n")
}

/// Imports `dir` and returns the report, including every `.txt` file name when the outcome is
/// uniform. An unreadable directory is [`Err`].
pub fn import_and_report(
    library: &mut Library,
    dir: &Path,
    mode: ImportMode,
    tr: &Tr,
) -> Result<String, LibraryError> {
    let report = library.import_folder(dir, mode)?;
    let files = song_txt_files(dir).unwrap_or_default();
    Ok(format_import_report(tr, &files, &report))
}

/// Regular `.txt` files in `dir`, ASCII case-insensitive, sorted by path. Not recursive.
pub fn song_txt_files(dir: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let is_txt = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"));
        if is_txt {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn import_summary(tr: &Tr, report: &ImportReport) -> String {
    tr.t_args(
        "import-summary",
        &[
            ("added", report.added.to_string()),
            ("replaced", report.replaced.to_string()),
            ("skipped", report.skipped.to_string()),
        ],
    )
}

fn uniform_label(report: &ImportReport, ok: usize) -> Option<&'static str> {
    if report.added == ok && report.replaced == 0 && report.skipped == 0 {
        Some("import-file-added")
    } else if report.replaced == ok && report.added == 0 && report.skipped == 0 {
        Some("import-file-replaced")
    } else if report.skipped == ok && report.added == 0 && report.replaced == 0 {
        Some("import-file-skipped")
    } else {
        None
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// File name suggested for `export_song`: the title plus `.txt`.
///
/// Characters that are unsafe in a file name (`/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`,
/// and controls) become `-`. A title that is empty, or only dots, becomes `song.txt`.
pub fn export_file_name(title: &str) -> String {
    let mut name = String::new();
    for ch in title.trim().chars() {
        if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            name.push('-');
        } else {
            name.push(ch);
        }
    }
    let name = name.trim().trim_matches('.').trim();
    if name.is_empty() {
        "song.txt".to_owned()
    } else {
        format!("{name}.txt")
    }
}

/// `YYYY-MM-DD`, the form [`patmos_library::Library::create_event`] accepts.
pub(crate) fn iso_date(date: NaiveDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

fn split_iso(date: &str) -> Option<(i32, u32, u32)> {
    let mut parts = date.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month, day)?;
    Some((year, month, day))
}

fn weekday_key(date: NaiveDate) -> &'static str {
    match date.weekday() {
        chrono::Weekday::Sun => "sun",
        chrono::Weekday::Mon => "mon",
        chrono::Weekday::Tue => "tue",
        chrono::Weekday::Wed => "wed",
        chrono::Weekday::Thu => "thu",
        chrono::Weekday::Fri => "fri",
        chrono::Weekday::Sat => "sat",
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::NaiveDate;
    use patmos_core::{
        BackgroundKey, Clear, DEFAULT_MAX_LINES, OutputState, Position, Row, Section, Song, Step,
        TemplateKey,
    };
    use patmos_library::{
        EventId, ImportMode, ImportReport, Item, ItemId, Library, MediaId, RunItem, SessionState,
        SongId, SongSummary, VideoEnd,
    };

    use super::{
        Activation, EventPlan, LiveLookup, NodeTarget, PointerEffect, PreviewSlide, RecoveryNotice,
        Selection, activate, chip_row, database_path, default_event_name, deleting_ends_live,
        event_menu_label, export_file_name, format_event_date, format_import_report,
        import_and_report, iso_date, kept_selection, load_session, node_target, pointer_effect,
        preview_of_detour, preview_of_row, preview_picture, recover, removing_ends_live,
        startup_message,
    };
    use crate::i18n::Tr;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn row(step: usize, section: Option<usize>, first: bool) -> Row {
        Row {
            step,
            section,
            slide: 0,
            first_of_step: first,
            text: String::new(),
        }
    }

    fn state(event: EventId) -> SessionState {
        SessionState {
            event,
            live_item: Some(ItemId(99)),
            position: Position::Row(4),
            clear: Clear {
                black: true,
                text: false,
                background: false,
            },
            preview_mode: true,
            background_override: None,
        }
    }

    #[test]
    fn database_path_uses_the_flag_or_the_default() {
        assert_eq!(
            database_path(Some(PathBuf::from("/tmp/patmos-data").as_path())),
            Some(PathBuf::from("/tmp/patmos-data/patmos.db"))
        );
        assert_eq!(database_path(None), Library::default_path());
    }

    #[test]
    fn locked_message_is_the_spec_sentence() {
        let locked = patmos_library::LibraryError::Locked;
        assert_eq!(
            startup_message(&Tr::new("pt-BR"), &locked),
            "Patmos já está aberto"
        );
        assert_eq!(
            startup_message(&Tr::new("en"), &locked),
            "Patmos is already open"
        );
        assert_eq!(
            Tr::new("pt-BR").t("startup-no-data-dir"),
            "Não foi possível achar a pasta da biblioteca."
        );
    }

    #[test]
    fn first_launch_creates_one_event_and_a_restart_keeps_it() {
        let library = Library::open_in_memory().unwrap();
        let today = date(2026, 11, 28);
        let session = load_session(library, today, "Sábado, 28/11").unwrap();
        assert_eq!(session.event.date, "2026-11-28");
        assert_eq!(session.event.name, "Sábado, 28/11");
        assert!(session.restored.is_none());
        assert!(session.notice.is_none());
        let id = session.event.id;
        let again = load_session(session.library, today, "ignored").unwrap();
        assert_eq!(again.event.id, id);
        assert_eq!(again.library.events().unwrap().len(), 1);
        assert!(again.items.is_empty());
        assert!(again.summaries.is_empty());
        assert!(again.restored.is_none());
        assert!(again.notice.is_none());
        assert_eq!(again.background_override, None);
    }

    #[test]
    fn load_session_restores_a_background_override_and_drops_it_when_the_event_is_gone() {
        let today = date(2026, 11, 28);
        let path = std::env::temp_dir().join(format!("patmos-override-{}.png", std::process::id()));
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        let mut library = Library::open_in_memory().unwrap();
        let media = library.import_media(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let event = library.create_event("2026-11-28", "Culto").unwrap();
        let mut saved = state(event);
        saved.live_item = None;
        saved.background_override = Some(media);
        library.save_state(&saved).unwrap();

        let session = load_session(library, today, "ignored").unwrap();
        assert_eq!(session.event.id, event);
        assert_eq!(session.background_override, Some(media));

        let mut library = session.library;
        let mut gone = state(EventId(999));
        gone.background_override = Some(media);
        library.save_state(&gone).unwrap();
        let replaced = load_session(library, today, "Novo").unwrap();
        assert_eq!(replaced.background_override, None);
        assert_eq!(
            replaced
                .library
                .load_state()
                .unwrap()
                .unwrap()
                .background_override,
            None
        );
    }

    #[test]
    fn newest_event_unless_a_saved_session_names_another() {
        let mut library = Library::open_in_memory().unwrap();
        let today = date(2026, 11, 28);
        let older = library.create_event("2026-11-01", "Antigo").unwrap();
        library.create_event("2026-11-28", "Novo").unwrap();
        let session = load_session(library, today, "x").unwrap();
        assert_eq!(session.event.name, "Novo");
        assert_eq!(session.library.events().unwrap().len(), 2);

        let mut library = session.library;
        library.save_state(&state(older)).unwrap();
        let opened = load_session(library, today, "x").unwrap();
        assert_eq!(opened.event.id, older);

        let mut library = opened.library;
        library.save_state(&state(EventId(999))).unwrap();
        let created = load_session(library, today, "Hoje").unwrap();
        assert_eq!(created.event.name, "Hoje");
        assert_eq!(created.event.date, "2026-11-28");
        assert_eq!(created.notice, Some(RecoveryNotice::EventGone));
        assert_eq!(created.library.events().unwrap().len(), 3);
        let created_id = created.event.id;
        let again = load_session(created.library, today, "ignored").unwrap();
        assert_eq!(again.event.id, created_id);
        assert_eq!(again.library.events().unwrap().len(), 3);
        assert!(again.notice.is_none());
    }

    #[test]
    fn recover_covers_first_launch_and_each_saved_failure() {
        let first = recover(None, false, false, None, DEFAULT_MAX_LINES);
        assert_eq!(first.event, EventPlan::Create);
        assert!(first.live.is_none());
        assert!(first.notice.is_none());
        assert!(!first.preview_mode);

        let newest = recover(None, false, true, None, DEFAULT_MAX_LINES);
        assert_eq!(newest.event, EventPlan::Newest);
        assert!(newest.live.is_none());
        assert!(newest.notice.is_none());

        let gone_event = recover(
            Some(&state(EventId(999))),
            false,
            true,
            None,
            DEFAULT_MAX_LINES,
        );
        assert_eq!(gone_event.event, EventPlan::Create);
        assert_eq!(gone_event.notice, Some(RecoveryNotice::EventGone));
        assert!(gone_event.live.is_none());
        assert!(gone_event.preview_mode);

        let saved = state(EventId(1));
        let gone_item = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Missing),
            DEFAULT_MAX_LINES,
        );
        assert_eq!(gone_item.event, EventPlan::Open(EventId(1)));
        assert_eq!(gone_item.notice, Some(RecoveryNotice::ItemGone));
        assert!(gone_item.live.is_none());

        let unreadable = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Unreadable),
            DEFAULT_MAX_LINES,
        );
        assert_eq!(unreadable.notice, Some(RecoveryNotice::SongUnreadable));
        assert!(unreadable.live.is_none());
        assert_eq!(unreadable.event, EventPlan::Open(EventId(1)));

        let empty = Song::from_pasted("Vazio", "");
        let no_slides = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Song {
                song: empty,
                arrangement: Vec::new(),
            }),
            DEFAULT_MAX_LINES,
        );
        assert_eq!(no_slides.notice, Some(RecoveryNotice::EmptyArrangement));
        assert!(no_slides.live.is_none());

        let mut idle = saved.clone();
        idle.live_item = None;
        let nowhere = recover(Some(&idle), true, true, None, DEFAULT_MAX_LINES);
        assert_eq!(nowhere.event, EventPlan::Open(EventId(1)));
        assert!(nowhere.live.is_none());
        assert!(nowhere.notice.is_none());
    }

    #[test]
    fn recover_keeps_a_valid_detour() {
        let song = Song::from_pasted("Graça", "Graça que me alcançou");
        let arrangement = song.arrangement.clone();
        let position = Position::Detour {
            section: 0,
            slide: 0,
            left: 0,
        };
        let clear = Clear {
            black: true,
            text: false,
            background: true,
        };
        let saved = SessionState {
            event: EventId(1),
            live_item: Some(ItemId(4)),
            position,
            clear,
            preview_mode: true,
            background_override: None,
        };
        let recovery = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Song { song, arrangement }),
            DEFAULT_MAX_LINES,
        );
        assert!(recovery.notice.is_none());
        assert_eq!(recovery.event, EventPlan::Open(EventId(1)));
        assert!(recovery.preview_mode);
        let live = recovery.live.expect("a detour with slides is restored");
        let super::RestoredLive::Song {
            item,
            position: restored_position,
            clear: restored_clear,
            song,
            ..
        } = live
        else {
            panic!("a song detour is restored");
        };
        assert_eq!(item, ItemId(4));
        assert_eq!(restored_position, position);
        assert_eq!(restored_clear, clear);
        assert_eq!(song.title, "Graça");
    }

    #[test]
    fn load_session_restores_a_detour_and_reports_the_other_cases() {
        let today = date(2026, 11, 30);
        let mut library = Library::open_in_memory().unwrap();
        let song = Song::from_pasted("Graça", "Graça que me alcançou");
        let song_id = library.add_song(&song).unwrap();
        let event_id = library.create_event("2026-11-28", "Culto").unwrap();
        let item = library.add_item(event_id, song_id).unwrap();
        let position = Position::Detour {
            section: 0,
            slide: 0,
            left: 0,
        };
        let clear = Clear {
            black: true,
            text: false,
            background: true,
        };
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(item),
                position,
                clear,
                preview_mode: true,
                background_override: None,
            })
            .unwrap();

        let session = load_session(library, today, "ignored").unwrap();
        assert_eq!(session.event.id, event_id);
        assert!(session.notice.is_none());
        assert!(session.preview_mode);
        let restored = session.restored.expect("detour");
        let super::RestoredLive::Song {
            item: restored_item,
            position: restored_position,
            clear: restored_clear,
            ..
        } = restored
        else {
            panic!("a song detour is restored");
        };
        assert_eq!(restored_item, item);
        assert_eq!(restored_position, position);
        assert_eq!(restored_clear, clear);

        let mut library = session.library;
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(ItemId(999)),
                position: Position::Row(0),
                clear: Clear::default(),
                preview_mode: false,
                background_override: None,
            })
            .unwrap();
        let missing_item = load_session(library, today, "ignored").unwrap();
        assert_eq!(missing_item.notice, Some(RecoveryNotice::ItemGone));
        assert!(missing_item.restored.is_none());
        assert_eq!(missing_item.event.id, event_id);
        assert_eq!(
            missing_item
                .library
                .load_state()
                .unwrap()
                .unwrap()
                .live_item,
            Some(ItemId(999))
        );

        let mut library = missing_item.library;
        let empty_id = library.add_song(&Song::from_pasted("Vazio", "")).unwrap();
        let empty_item = library.add_item(event_id, empty_id).unwrap();
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(empty_item),
                position: Position::Row(0),
                clear: Clear::default(),
                preview_mode: false,
                background_override: None,
            })
            .unwrap();
        let empty = load_session(library, today, "ignored").unwrap();
        assert_eq!(empty.notice, Some(RecoveryNotice::EmptyArrangement));
        assert!(empty.restored.is_none());

        let mut library = empty.library;
        library.save_state(&state(EventId(999))).unwrap();
        let gone = load_session(library, today, "Hoje").unwrap();
        assert_eq!(gone.notice, Some(RecoveryNotice::EventGone));
        assert!(gone.restored.is_none());
        assert_eq!(gone.event.name, "Hoje");
        assert_eq!(gone.event.date, "2026-11-30");
        assert!(gone.preview_mode);
        let stored = gone.library.load_state().unwrap().unwrap();
        assert_eq!(stored.event, gone.event.id);
        assert!(stored.live_item.is_none());
        assert!(stored.preview_mode);
    }

    #[test]
    fn recovery_notices_are_sentences_in_both_catalogs() {
        let pt = Tr::new("pt-BR");
        let en = Tr::new("en");
        assert_eq!(
            pt.t(RecoveryNotice::EventGone.fluent_id()),
            "O evento salvo não existe mais. Criei um evento para hoje."
        );
        assert_eq!(
            en.t(RecoveryNotice::EventGone.fluent_id()),
            "The saved event is gone. A new event was created for today."
        );
        assert_eq!(
            pt.t(RecoveryNotice::ItemGone.fluent_id()),
            "O item ao vivo não está mais no roteiro."
        );
        assert_eq!(
            en.t(RecoveryNotice::ItemGone.fluent_id()),
            "The live item is no longer in the run order."
        );
        assert_eq!(
            pt.t(RecoveryNotice::SongUnreadable.fluent_id()),
            "Não foi possível abrir a música salva."
        );
        assert_eq!(
            en.t(RecoveryNotice::SongUnreadable.fluent_id()),
            "Could not open the saved song."
        );
        assert_eq!(
            pt.t(RecoveryNotice::EmptyArrangement.fluent_id()),
            "O arranjo salvo não tem slides."
        );
        assert_eq!(
            en.t(RecoveryNotice::EmptyArrangement.fluent_id()),
            "The saved arrangement has no slides."
        );
    }

    #[test]
    fn recover_restores_a_video_and_only_the_black_flag() {
        let saved = SessionState {
            event: EventId(1),
            live_item: Some(ItemId(7)),
            position: Position::Detour {
                section: 2,
                slide: 1,
                left: 3,
            },
            clear: Clear {
                black: true,
                text: true,
                background: true,
            },
            preview_mode: false,
            background_override: None,
        };
        let recovery = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Video {
                media: MediaId(3),
                end: VideoEnd::Hold,
            }),
            DEFAULT_MAX_LINES,
        );
        assert!(recovery.notice.is_none());
        let super::RestoredLive::Video {
            item,
            media,
            end,
            black,
        } = recovery.live.expect("video")
        else {
            panic!("a video is restored");
        };
        assert_eq!(item, ItemId(7));
        assert_eq!(media, MediaId(3));
        assert_eq!(end, VideoEnd::Hold);
        assert!(black);

        let missing = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::MediaMissing),
            DEFAULT_MAX_LINES,
        );
        assert_eq!(missing.notice, Some(RecoveryNotice::MediaMissing));
        assert!(missing.live.is_none());
        assert_eq!(missing.event, EventPlan::Open(EventId(1)));

        let deck = recover(
            Some(&saved),
            true,
            true,
            Some(&LiveLookup::Deck {
                images: vec![MediaId(4), MediaId(5), MediaId(6)],
                looping: true,
                interval_ms: Some(8_000),
            }),
            DEFAULT_MAX_LINES,
        );
        assert!(deck.notice.is_none());
        let super::RestoredLive::Deck {
            item,
            images,
            index,
            black,
            looping,
            interval_ms,
        } = deck.live.expect("deck")
        else {
            panic!("a deck is restored at its image");
        };
        // The saved position is a detour whose `left` is the image index.
        assert_eq!(item, ItemId(7));
        assert_eq!(images, vec![MediaId(4), MediaId(5), MediaId(6)]);
        assert_eq!(index, 3);
        assert!(black);
        assert!(looping);
        assert_eq!(interval_ms, Some(8_000));
    }

    #[test]
    fn load_session_restores_a_paused_video_and_reports_a_missing_file() {
        let today = date(2026, 11, 30);
        let root = std::env::temp_dir().join(format!("patmos-live-video-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let src = root.join("clip.mp4");
        std::fs::write(&src, b"not-a-real-video").unwrap();

        let mut library = Library::open_in_memory().unwrap();
        let media = library.import_media(&src).unwrap();
        let event_id = library.create_event("2026-11-28", "Culto").unwrap();
        let item = library.add_video_item(event_id, media).unwrap();
        library.set_video_end(item, VideoEnd::Loop).unwrap();
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(item),
                position: Position::Row(4),
                clear: Clear {
                    black: true,
                    text: true,
                    background: true,
                },
                preview_mode: false,
                background_override: None,
            })
            .unwrap();

        let session = load_session(library, today, "ignored").unwrap();
        assert!(session.notice.is_none());
        let super::RestoredLive::Video {
            item: restored_item,
            media: restored_media,
            end,
            black,
        } = session.restored.expect("video")
        else {
            panic!("a video is restored, paused when the window opens it");
        };
        assert_eq!(restored_item, item);
        assert_eq!(restored_media, media);
        assert_eq!(end, VideoEnd::Loop);
        assert!(black);

        let mut library = session.library;
        let path = library
            .media()
            .unwrap()
            .into_iter()
            .find(|row| row.id == media)
            .unwrap()
            .path;
        std::fs::remove_file(&path).unwrap();
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(item),
                position: Position::Row(0),
                clear: Clear::default(),
                preview_mode: false,
                background_override: None,
            })
            .unwrap();
        let missing = load_session(library, today, "ignored").unwrap();
        assert_eq!(missing.notice, Some(RecoveryNotice::MediaMissing));
        assert!(missing.restored.is_none());
        assert_eq!(missing.event.id, event_id);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn recovery_media_missing_is_a_sentence_in_both_catalogs() {
        let pt = Tr::new("pt-BR");
        let en = Tr::new("en");
        assert_eq!(
            pt.t(RecoveryNotice::MediaMissing.fluent_id()),
            "O arquivo de mídia salvo não está mais no disco."
        );
        assert_eq!(
            en.t(RecoveryNotice::MediaMissing.fluent_id()),
            "The saved media file is no longer on disk."
        );
    }

    #[test]
    fn load_session_restores_a_deck_at_its_image() {
        let today = date(2026, 11, 30);
        let root = std::env::temp_dir().join(format!("patmos-deck-restore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let first = root.join("img2.png");
        let second = root.join("img10.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&first)
            .unwrap();
        image::RgbImage::from_pixel(2, 2, image::Rgb([4, 5, 6]))
            .save(&second)
            .unwrap();

        let mut library = Library::open_in_memory().unwrap();
        let earlier = library.import_media(&first).unwrap();
        let later = library.import_media(&second).unwrap();
        let event_id = library.create_event("2026-11-28", "Culto").unwrap();
        let item = library
            .add_deck_item(event_id, "Avisos", &[earlier, later])
            .unwrap();
        library
            .update_deck(item, "Avisos", &[earlier, later], Some(8_000), true)
            .unwrap();
        library
            .save_state(&SessionState {
                event: event_id,
                live_item: Some(item),
                position: Position::Row(1),
                clear: Clear {
                    black: true,
                    text: true,
                    background: true,
                },
                preview_mode: false,
                background_override: None,
            })
            .unwrap();

        let session = load_session(library, today, "ignored").unwrap();
        assert!(session.notice.is_none());
        let super::RestoredLive::Deck {
            item: restored_item,
            images,
            index,
            black,
            looping,
            interval_ms,
        } = session.restored.expect("deck")
        else {
            panic!("a deck is restored at its image");
        };
        assert_eq!(restored_item, item);
        assert_eq!(images, vec![earlier, later]);
        assert_eq!(index, 1);
        assert!(black);
        assert!(looping);
        assert_eq!(interval_ms, Some(8_000));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn default_event_name_and_date_follow_the_fluent_catalog() {
        let sunday = date(2025, 11, 30);
        let saturday = date(2026, 11, 28);
        assert_eq!(
            default_event_name(&Tr::new("pt-BR"), sunday),
            "Domingo, 30/11"
        );
        assert_eq!(default_event_name(&Tr::new("en"), sunday), "Sunday, 30/11");
        assert_eq!(
            default_event_name(&Tr::new("pt-BR"), saturday),
            "Sábado, 28/11"
        );
        assert_eq!(
            default_event_name(&Tr::new("en"), saturday),
            "Saturday, 28/11"
        );
        assert_eq!(
            format_event_date(&Tr::new("pt-BR"), "2026-11-28"),
            "28/11/2026"
        );
        assert_eq!(format_event_date(&Tr::new("en"), "2026-11-05"), "5/11/2026");
        assert_eq!(
            format_event_date(&Tr::new("pt-BR"), "not-a-date"),
            "not-a-date"
        );
    }

    #[test]
    fn event_menu_shows_a_dated_name_once() {
        let pt = Tr::new("pt-BR");
        assert_eq!(
            event_menu_label(&pt, "Sábado, 28/11", "2026-11-28"),
            "Sábado, 28/11"
        );
        assert_eq!(
            event_menu_label(&pt, "28/11/2026", "2026-11-28"),
            "28/11/2026"
        );
        assert_eq!(
            event_menu_label(&pt, "Culto de jovens", "2026-11-28"),
            "Culto de jovens — 28/11/2026"
        );
        assert_eq!(
            event_menu_label(&pt, "Salmo 28", "2026-11-28"),
            "Salmo 28 — 28/11/2026"
        );
        let en = Tr::new("en");
        assert_eq!(
            event_menu_label(&en, "Sunday, 5/11", "2026-11-05"),
            "Sunday, 5/11"
        );
        assert_eq!(
            event_menu_label(&en, "Youth", "2026-11-05"),
            "Youth — 5/11/2026"
        );
    }

    #[test]
    fn import_report_names_a_uniform_outcome_and_every_failure() {
        let files = vec![PathBuf::from("a.txt"), PathBuf::from("b.txt")];
        let report = ImportReport {
            added: 1,
            replaced: 0,
            skipped: 0,
            failed: vec![(PathBuf::from("b.txt"), "bad header".to_owned())],
        };
        let text = format_import_report(&Tr::new("pt-BR"), &files, &report);
        assert_eq!(
            text,
            "1 adicionadas, 0 substituídas, 0 ignoradas.\na.txt: adicionada\nb.txt: bad header"
        );
        let english = format_import_report(&Tr::new("en"), &files, &report);
        assert_eq!(
            english,
            "1 added, 0 replaced, 0 skipped.\na.txt: added\nb.txt: bad header"
        );

        let mixed = ImportReport {
            added: 1,
            replaced: 1,
            skipped: 0,
            failed: Vec::new(),
        };
        assert_eq!(
            format_import_report(&Tr::new("pt-BR"), &files, &mixed),
            "1 adicionadas, 1 substituídas, 0 ignoradas."
        );
    }

    #[test]
    fn fixture_folder_is_added_then_replaced_by_name() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../patmos-library/tests/fixtures/repertoire");
        let names = [
            "01-graca.txt",
            "02-ponte.txt",
            "03-vazio.txt",
            "04-rio.txt",
            "05-coral.txt",
        ];
        let mut library = Library::open_in_memory().unwrap();
        let added = import_and_report(
            &mut library,
            &dir,
            ImportMode::SkipExisting,
            &Tr::new("pt-BR"),
        )
        .unwrap();
        assert!(
            added.starts_with("5 adicionadas, 0 substituídas, 0 ignoradas."),
            "{added}"
        );
        for name in names {
            assert!(
                added.contains(&format!("{name}: adicionada")),
                "{name} missing in {added}"
            );
        }
        let replaced = import_and_report(
            &mut library,
            &dir,
            ImportMode::ReplaceExisting,
            &Tr::new("pt-BR"),
        )
        .unwrap();
        assert!(
            replaced.starts_with("0 adicionadas, 5 substituídas, 0 ignoradas."),
            "{replaced}"
        );
        for name in names {
            assert!(
                replaced.contains(&format!("{name}: substituída")),
                "{name} missing in {replaced}"
            );
        }
    }

    #[test]
    fn slide_click_appends_a_library_song_and_goes_live_on_an_item() {
        assert_eq!(
            activate(Selection::Song(patmos_library::SongId(3)), 2),
            Activation::AppendThenLive {
                song: patmos_library::SongId(3),
                row: 2
            }
        );
        assert_eq!(
            activate(Selection::Item(ItemId(4)), 1),
            Activation::GoLive {
                item: ItemId(4),
                row: 1
            }
        );
    }

    #[test]
    fn node_and_chip_clicks_follow_the_selection_rules() {
        let rows = vec![
            row(0, Some(0), true),
            row(1, Some(1), true),
            row(1, Some(1), false),
            row(2, Some(0), true),
        ];
        assert_eq!(node_target(&rows, None, 0), NodeTarget::Row(0));
        assert_eq!(node_target(&rows, None, 1), NodeTarget::Row(1));
        assert_eq!(node_target(&rows, None, 9), NodeTarget::Missing);
        assert_eq!(node_target(&rows, Some(0), 0), NodeTarget::Row(3));
        assert_eq!(node_target(&rows, Some(0), 1), NodeTarget::Row(1));
        assert_eq!(node_target(&rows, Some(3), 0), NodeTarget::Detour(0));
        assert_eq!(chip_row(&rows, 1), Some(1));
        assert_eq!(chip_row(&rows, 2), Some(3));
        assert_eq!(chip_row(&rows, 4), None);
    }

    #[test]
    fn the_new_event_name_and_date_name_the_day_in_both_languages() {
        let defaults = |tr: &str, day: NaiveDate| {
            let tr = Tr::new(tr);
            (default_event_name(&tr, day), iso_date(day))
        };
        let sunday = date(2025, 11, 30);
        assert_eq!(
            defaults("pt-BR", sunday),
            ("Domingo, 30/11".to_owned(), "2025-11-30".to_owned())
        );
        assert_eq!(
            defaults("en", sunday),
            ("Sunday, 30/11".to_owned(), "2025-11-30".to_owned())
        );
        let saturday = date(2026, 11, 28);
        assert_eq!(
            defaults("pt-BR", saturday),
            ("Sábado, 28/11".to_owned(), "2026-11-28".to_owned())
        );
        assert_eq!(
            defaults("en", saturday),
            ("Saturday, 28/11".to_owned(), "2026-11-28".to_owned())
        );
    }

    #[test]
    fn only_the_live_item_or_its_song_ends_the_output() {
        let live = ItemId(2);
        let other = ItemId(3);
        assert!(removing_ends_live(Some(live), live));
        assert!(!removing_ends_live(Some(live), other));
        assert!(!removing_ends_live(None, live));

        let song = SongId(7);
        let items = vec![
            RunItem::Song(Item {
                id: live,
                song,
                version: None,
                arrangement: None,
            }),
            RunItem::Song(Item {
                id: other,
                song: SongId(8),
                version: None,
                arrangement: None,
            }),
        ];
        assert!(deleting_ends_live(&items, Some(live), song));
        assert!(!deleting_ends_live(&items, Some(other), song));
        assert!(!deleting_ends_live(&items, None, song));
        assert!(!deleting_ends_live(&items, Some(live), SongId(8)));
    }

    #[test]
    fn selection_drops_when_its_item_or_song_is_gone() {
        let item = RunItem::Song(Item {
            id: ItemId(2),
            song: SongId(7),
            version: None,
            arrangement: None,
        });
        let summary = SongSummary {
            id: SongId(7),
            title: "Graça".to_owned(),
            artist: String::new(),
            has_lyrics: true,
            unsynced: false,
        };
        let items = [item];
        let summaries = [summary];
        assert_eq!(
            kept_selection(Some(Selection::Item(ItemId(2))), &items, &summaries),
            Some(Selection::Item(ItemId(2)))
        );
        assert_eq!(
            kept_selection(Some(Selection::Item(ItemId(9))), &items, &summaries),
            None
        );
        assert_eq!(
            kept_selection(Some(Selection::Song(SongId(7))), &items, &summaries),
            Some(Selection::Song(SongId(7)))
        );
        assert_eq!(
            kept_selection(Some(Selection::Song(SongId(4))), &items, &summaries),
            None
        );
        assert_eq!(kept_selection(None, &items, &summaries), None);
    }

    #[test]
    fn export_file_name_keeps_the_title_and_replaces_unsafe_characters() {
        assert_eq!(export_file_name("Graça"), "Graça.txt");
        assert_eq!(export_file_name("a/b:c"), "a-b-c.txt");
        assert_eq!(export_file_name("  "), "song.txt");
        assert_eq!(export_file_name("..."), "song.txt");
        assert_eq!(export_file_name(" .song. "), "song.txt");
    }

    #[test]
    fn preview_mode_shows_a_click_and_sends_a_double_click_live() {
        assert_eq!(pointer_effect(false, false), PointerEffect::Live);
        assert_eq!(pointer_effect(false, true), PointerEffect::Live);
        assert_eq!(pointer_effect(true, false), PointerEffect::Preview);
        assert_eq!(pointer_effect(true, true), PointerEffect::Live);
    }

    #[test]
    fn preview_is_the_slide_over_the_background_and_never_black() {
        let rows = [
            Row {
                text: "Graça que me alcançou".to_owned(),
                ..row(0, Some(0), true)
            },
            Row {
                text: String::new(),
                ..row(1, None, true)
            },
        ];
        let lyric = preview_of_row(&rows, 0).unwrap();
        assert_eq!(lyric.row, Some(0));
        let background = BackgroundKey(3);
        let template = TemplateKey(4);
        assert_eq!(
            lyric.output(background, template),
            OutputState::Show {
                text: Some("Graça que me alcançou".to_owned()),
                background: Some(background),
                template,
            }
        );
        let instrumental = preview_of_row(&rows, 1).unwrap();
        assert_eq!(
            instrumental.output(background, template),
            OutputState::Show {
                text: None,
                background: Some(background),
                template,
            }
        );
        assert!(preview_of_row(&rows, 2).is_none());
        assert_eq!(
            preview_picture(None, background, template),
            OutputState::Show {
                text: None,
                background: Some(background),
                template,
            }
        );
        assert!(!matches!(
            preview_picture(Some(&instrumental), background, template),
            OutputState::Black
        ));

        let song = Song {
            title: "Graça".to_owned(),
            sections: vec![Section {
                label: "1".to_owned(),
                name: String::new(),
                lines: vec![
                    "Graça que me alcançou".to_owned(),
                    "e me levantou".to_owned(),
                ],
            }],
            arrangement: vec![Step::Section(0)],
            ..Song::default()
        };
        assert_eq!(
            preview_of_detour(&song, 0, DEFAULT_MAX_LINES),
            Some(PreviewSlide {
                row: None,
                text: "Graça que me alcançou\ne me levantou".to_owned(),
            })
        );
        assert_eq!(
            preview_of_detour(&song, 0, 1).map(|slide| slide.text),
            Some("Graça que me alcançou".to_owned())
        );
        assert!(preview_of_detour(&song, 1, DEFAULT_MAX_LINES).is_none());
        let mut blank = song;
        blank.sections[0].lines.clear();
        assert!(preview_of_detour(&blank, 0, DEFAULT_MAX_LINES).is_none());
    }
}
