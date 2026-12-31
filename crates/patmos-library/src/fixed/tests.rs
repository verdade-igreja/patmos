use chrono::NaiveDate;
use patmos_core::Song;
use rusqlite::params;

use crate::{
    EventId, ItemId, Library, LibraryError, MIGRATIONS, RunItem, SongId, apply_migration, configure,
};

const TODAY: &str = "2026-12-31";

fn song(library: &mut Library, title: &str) -> SongId {
    let song = Song {
        title: title.to_owned(),
        ..patmos_core::parse("title: x\n---\nUma linha\n").expect("song")
    };
    library.add_song(&song).expect("add song")
}

/// The run order as words: a section is `[name]`, a fixed one `[name*]`, a song its title.
fn shown(library: &Library, event: EventId) -> Vec<String> {
    library
        .run_order(event)
        .expect("run order")
        .into_iter()
        .map(|item| match item {
            RunItem::Section(section) if section.fixed => format!("[{}*]", section.name),
            RunItem::Section(section) => format!("[{}]", section.name),
            RunItem::Song(row) => library.get_song(row.song).expect("song").title,
            other => format!("{other:?}"),
        })
        .collect()
}

fn id_of(library: &Library, event: EventId, name: &str) -> ItemId {
    let rows = library.run_order(event).expect("run order");
    let at = shown(library, event)
        .iter()
        .position(|row| row == name)
        .unwrap_or_else(|| panic!("no {name} in {:?}", shown(library, event)));
    rows[at].id()
}

/// Two run orders: today's with a welcome section to fix, and next week's.
struct Church {
    library: Library,
    today: EventId,
    next: EventId,
    welcome: ItemId,
}

impl Church {
    fn new() -> Self {
        let mut library = Library::open_in_memory().expect("library");
        let today = library.create_event(TODAY, "Hoje").expect("event");
        let next = library.create_event("2027-01-07", "Depois").expect("event");
        let welcome = library.add_section(today, "Boas-vindas", None).expect("s");
        for title in ["Abertura", "Wi-Fi"] {
            let id = song(&mut library, title);
            library.add_item(today, id).expect("item");
        }
        library.add_section(today, "Louvor", None).expect("s");
        let id = song(&mut library, "Grande");
        library.add_item(today, id).expect("item");
        library.add_section(next, "Palavra", None).expect("s");
        let id = song(&mut library, "Hino");
        library.add_item(next, id).expect("item");
        library.set_open_run(today).expect("open");
        Self {
            library,
            today,
            next,
            welcome,
        }
    }

    fn fixed() -> Self {
        let mut church = Self::new();
        church
            .library
            .fix_section(church.today, church.welcome, TODAY)
            .expect("fix");
        church
    }

    fn today(&self) -> Vec<String> {
        shown(&self.library, self.today)
    }

    fn next(&self) -> Vec<String> {
        shown(&self.library, self.next)
    }
}

const NEXT_ROWS: [&str; 5] = ["[Boas-vindas*]", "Abertura", "Wi-Fi", "[Palavra]", "Hino"];

fn today_rows() -> [&'static str; 5] {
    ["[Boas-vindas*]", "Abertura", "Wi-Fi", "[Louvor]", "Grande"]
}

#[test]
fn fixing_puts_the_section_in_the_run_orders_from_today_on() {
    let mut church = Church::new();
    let past = church
        .library
        .create_event("2026-12-24", "Antes")
        .expect("event");
    church
        .library
        .fix_section(church.today, church.welcome, TODAY)
        .expect("fix");
    assert_eq!(church.today(), today_rows());
    assert_eq!(church.next(), NEXT_ROWS, "first, as in today's");
    assert!(shown(&church.library, past).is_empty());
}

#[test]
fn what_is_changed_in_one_run_order_is_changed_in_all() {
    let mut church = Church::fixed();
    let offering = song(&mut church.library, "Ofertas");
    church.library.set_open_run(church.next).expect("open");
    let item = church
        .library
        .add_item(church.next, offering)
        .expect("item");
    let at = church
        .next()
        .iter()
        .position(|row| row == "[Palavra]")
        .expect("Palavra");
    church.library.move_item(item, at).expect("move");
    assert_eq!(
        church.today(),
        [
            "[Boas-vindas*]",
            "Abertura",
            "Wi-Fi",
            "Ofertas",
            "[Louvor]",
            "Grande"
        ]
    );
    church
        .library
        .rename_section(church.welcome, "Entrada")
        .expect("rename");
    church
        .library
        .set_section_auto(church.welcome, Some("{}"))
        .expect("auto");
    church.library.move_item(item, 1).expect("order");
    assert_eq!(
        church.today()[..4],
        ["[Entrada*]", "Ofertas", "Abertura", "Wi-Fi"]
    );
    // An item taken out of it leaves every run order.
    church.library.remove_item(item).expect("remove");
    assert_eq!(church.today()[..3], ["[Entrada*]", "Abertura", "Wi-Fi"]);
    assert_eq!(church.next()[..3], ["[Entrada*]", "Abertura", "Wi-Fi"]);
}

#[test]
fn each_run_order_keeps_its_own_place() {
    let mut church = Church::fixed();
    church.library.set_open_run(church.next).expect("open");
    let welcome = church.welcome;
    church.library.move_item(welcome, 1).expect("down");
    assert_eq!(
        church.next(),
        ["[Palavra]", "Hino", "[Boas-vindas*]", "Abertura", "Wi-Fi"]
    );
    assert_eq!(church.today(), today_rows());
    // A new one has it where it was in the last one.
    let new = church
        .library
        .create_event("2027-01-14", "Novo")
        .expect("new");
    assert_eq!(
        shown(&church.library, new),
        ["[Boas-vindas*]", "Abertura", "Wi-Fi"]
    );
    church.library.move_item(welcome, 0).expect("up");
    assert_eq!(church.next(), NEXT_ROWS);
}

#[test]
fn a_new_a_copied_and_a_template_run_order_have_it() {
    let mut church = Church::fixed();
    let blank = church
        .library
        .create_event("2027-01-14", "Novo")
        .expect("new");
    assert_eq!(
        shown(&church.library, blank),
        ["[Boas-vindas*]", "Abertura", "Wi-Fi"]
    );
    let copy = church
        .library
        .copy_event(church.today, "2027-01-21", "Cópia")
        .expect("copy");
    assert_eq!(shown(&church.library, copy), today_rows());
    let template = church
        .library
        .add_run_template(
            "Modelo",
            &["Louvor".into(), "boas-vindas".into(), "Fim".into()],
            &[],
            &[],
        )
        .expect("template");
    let from = church
        .library
        .create_event_on_run_template(template, "2027-01-28", "", "Do modelo")
        .expect("from template");
    assert_eq!(
        shown(&church.library, from),
        ["[Louvor]", "[Boas-vindas*]", "Abertura", "Wi-Fi", "[Fim]"],
        "it takes the place of the template's section of the same name"
    );
    let now = NaiveDate::from_ymd_opt(2026, 12, 31)
        .expect("day")
        .and_hms_opt(8, 0, 0)
        .expect("time");
    let timed = church
        .library
        .add_run_template("Hora", &[], &["10:00".into()], &[])
        .expect("template");
    let timed = church
        .library
        .create_event_from_run_template(timed, "10:00", now)
        .expect("timed");
    assert_eq!(shown(&church.library, timed)[0], "[Boas-vindas*]");
    // Saved as a template, a run order keeps the fixed section's place.
    let saved = church
        .library
        .save_event_as_run_template(church.today, "De hoje")
        .expect("save");
    assert_eq!(
        church.library.run_template(saved).expect("read").sections,
        ["Boas-vindas", "Louvor"]
    );
}

#[test]
fn a_last_section_stays_last_and_takes_nothing_added_at_the_end() {
    let mut church = Church::new();
    let closing = church
        .library
        .add_section(church.today, "Fim", None)
        .expect("s");
    church
        .library
        .fix_section(church.today, closing, TODAY)
        .expect("fix");
    assert_eq!(church.next(), ["[Palavra]", "Hino", "[Fim*]"]);
    let late = song(&mut church.library, "Novo hino");
    church.library.set_open_run(church.next).expect("open");
    church.library.add_item(church.next, late).expect("item");
    assert_eq!(church.next(), ["[Palavra]", "Hino", "Novo hino", "[Fim*]"]);
    assert_eq!(church.today().last().expect("row"), "[Fim*]");
}

#[test]
fn a_header_that_leaves_or_moves_takes_nothing_into_a_fixed_section() {
    let mut church = Church::fixed();
    let louvor = id_of(&church.library, church.today, "[Louvor]");
    church.library.remove_item(louvor).expect("only the header");
    assert_eq!(
        church.today(),
        ["Grande", "[Boas-vindas*]", "Abertura", "Wi-Fi"]
    );
    assert_eq!(church.next(), NEXT_ROWS);

    let mut church = Church::fixed();
    let louvor = id_of(&church.library, church.today, "[Louvor]");
    church.library.move_item(louvor, 1).expect("up");
    let rows = church.today();
    assert_eq!(rows[..3], ["[Boas-vindas*]", "Abertura", "Wi-Fi"]);
    assert_eq!(church.next(), NEXT_ROWS);
}

#[test]
fn a_fixed_section_moves_whole() {
    let mut church = Church::fixed();
    let welcome = church.welcome;
    // "Descer": one row down is one section down.
    church.library.move_item(welcome, 1).expect("down");
    assert_eq!(
        church.today(),
        ["[Louvor]", "Grande", "[Boas-vindas*]", "Abertura", "Wi-Fi"]
    );
    church.library.move_item(welcome, 1).expect("up");
    assert_eq!(church.today(), today_rows());
    assert_eq!(church.next(), NEXT_ROWS);
}

#[test]
fn removed_from_this_run_order_only_it_stays_in_the_others_and_comes_back() {
    let mut church = Church::fixed();
    let before = church.library.capture_run(church.today).expect("capture");
    church
        .library
        .remove_items(&[church.welcome])
        .expect("only here");
    assert_eq!(church.today(), ["[Louvor]", "Grande"]);
    assert_eq!(church.next(), NEXT_ROWS);
    assert_eq!(
        church.library.missing_fixed(church.today).expect("missing")[0].name,
        "Boas-vindas"
    );
    church
        .library
        .restore_run(church.today, &before)
        .expect("undo");
    assert_eq!(church.today(), today_rows());

    church
        .library
        .remove_items(&[church.welcome])
        .expect("only here");
    church
        .library
        .place_fixed_section(church.today, church.welcome)
        .expect("back");
    assert_eq!(church.today(), today_rows());
    assert!(
        church
            .library
            .missing_fixed(church.today)
            .expect("m")
            .is_empty()
    );
}

#[test]
fn removed_from_every_run_order_it_is_gone_until_undone() {
    let mut church = Church::fixed();
    let past = church
        .library
        .copy_event(church.today, "2026-12-01", "Antes")
        .expect("copy");
    let mut before = church.library.capture_runs(church.today).expect("capture");
    church
        .library
        .delete_fixed_section(church.today, church.welcome)
        .expect("delete");
    church.library.keep_changed_runs(&mut before).expect("keep");
    assert_eq!(church.today(), ["[Louvor]", "Grande"]);
    assert_eq!(church.next(), ["[Palavra]", "Hino"]);
    assert_eq!(shown(&church.library, past), ["[Louvor]", "Grande"]);
    assert!(church.library.fixed_sections().expect("fixed").is_empty());
    // The songs stay in the library.
    assert_eq!(church.library.summaries().expect("songs").len(), 4);
    church
        .library
        .restore_run(church.today, &before)
        .expect("undo");
    assert_eq!(church.today(), today_rows());
    assert_eq!(church.next(), NEXT_ROWS);
    assert_eq!(shown(&church.library, past), today_rows());
}

#[test]
fn taking_the_pin_off_leaves_it_in_this_run_order_only() {
    let mut church = Church::fixed();
    let mut before = church.library.capture_runs(church.today).expect("capture");
    church
        .library
        .unfix_section(church.today, church.welcome)
        .expect("unfix");
    church.library.keep_changed_runs(&mut before).expect("keep");
    assert_eq!(
        church.today(),
        ["[Boas-vindas]", "Abertura", "Wi-Fi", "[Louvor]", "Grande"]
    );
    assert_eq!(church.next(), ["[Palavra]", "Hino"]);
    church
        .library
        .restore_run(church.today, &before)
        .expect("undo");
    assert_eq!(church.today(), today_rows());
    assert_eq!(church.next(), NEXT_ROWS);
}

#[test]
fn undoing_a_fix_gives_every_run_order_back_as_it_was() {
    let mut church = Church::new();
    // Next week's was copied from today's, so it has the same welcome section by name.
    let copy = church
        .library
        .copy_event(church.today, "2027-01-14", "Cópia")
        .expect("copy");
    let (today, next, copied) = (church.today(), church.next(), shown(&church.library, copy));
    let mut before = church.library.capture_runs(church.today).expect("capture");
    church
        .library
        .fix_section(church.today, church.welcome, TODAY)
        .expect("fix");
    church.library.keep_changed_runs(&mut before).expect("keep");
    assert_eq!(
        shown(&church.library, copy),
        today_rows(),
        "its own section of the same name is replaced, not doubled"
    );
    church
        .library
        .restore_run(church.today, &before)
        .expect("undo");
    assert_eq!(church.today(), today);
    assert_eq!(church.next(), next);
    assert_eq!(shown(&church.library, copy), copied);
    assert!(church.library.fixed_sections().expect("fixed").is_empty());
}

#[test]
fn a_section_of_the_same_name_with_other_items_is_kept() {
    let mut church = Church::new();
    church
        .library
        .add_section(church.next, "Boas-vindas", None)
        .expect("s");
    let own = song(&mut church.library, "Só desta");
    church.library.add_item(church.next, own).expect("item");
    church
        .library
        .fix_section(church.today, church.welcome, TODAY)
        .expect("fix");
    assert_eq!(
        church.next(),
        [
            "[Boas-vindas*]",
            "Abertura",
            "Wi-Fi",
            "[Palavra]",
            "Hino",
            "[Boas-vindas]",
            "Só desta"
        ]
    );
}

#[test]
fn a_locked_run_order_keeps_its_fixed_sections_in_place() {
    let mut church = Church::fixed();
    church
        .library
        .set_event_locked(church.next, true)
        .expect("lock");
    church.library.set_open_run(church.next).expect("open");
    let abertura = id_of(&church.library, church.next, "Abertura");
    let refused = |result: Result<(), LibraryError>| {
        assert!(
            matches!(result, Err(LibraryError::EventLocked)),
            "{result:?}"
        );
    };
    refused(church.library.move_item(church.welcome, 1));
    refused(church.library.remove_item(abertura));
    refused(church.library.remove_item(church.welcome));
    refused(church.library.rename_section(church.welcome, "Outra"));
    refused(church.library.unfix_section(church.next, church.welcome));
    refused(
        church
            .library
            .delete_fixed_section(church.next, church.welcome),
    );
    assert_eq!(church.next(), NEXT_ROWS);
    // Edited from another run order, the locked one shows the change.
    church.library.set_open_run(church.today).expect("open");
    church.library.remove_item(abertura).expect("from today");
    assert_eq!(church.next()[..2], ["[Boas-vindas*]", "Wi-Fi"]);
    assert_eq!(
        church
            .library
            .locked_holding(church.welcome, church.today)
            .expect("locked"),
        ["Depois"]
    );
}

#[test]
fn a_locked_run_order_does_not_get_a_newly_fixed_section() {
    let mut church = Church::new();
    church
        .library
        .set_event_locked(church.next, true)
        .expect("lock");
    church
        .library
        .fix_section(church.today, church.welcome, TODAY)
        .expect("fix");
    assert_eq!(church.next(), ["[Palavra]", "Hino"]);
}

#[test]
fn a_shared_item_keeps_one_timing_and_leaves_with_its_song() {
    let mut church = Church::fixed();
    let abertura = id_of(&church.library, church.today, "Abertura");
    assert_eq!(
        id_of(&church.library, church.next, "Abertura"),
        abertura,
        "one id in every run order"
    );
    assert_eq!(
        church.library.section_of(abertura).expect("section"),
        Some(church.welcome)
    );
    let found = church
        .library
        .find_song("Abertura", "")
        .expect("find")
        .expect("song");
    church.library.delete_song(found).expect("delete");
    assert_eq!(church.next()[..2], ["[Boas-vindas*]", "Wi-Fi"]);
}

#[test]
fn a_deleted_run_order_leaves_the_fixed_section_to_the_others() {
    let dir = tempfile::TempDir::new().expect("dir");
    let path = dir.path().join("patmos.db");
    let (next, welcome) = {
        let mut library = Library::open(&path).expect("library");
        let today = library.create_event(TODAY, "Hoje").expect("event");
        let next = library.create_event("2027-01-07", "Depois").expect("event");
        let welcome = library.add_section(today, "Boas-vindas", None).expect("s");
        library.fix_section(today, welcome, TODAY).expect("fix");
        library.delete_event(today).expect("delete");
        (next, welcome)
    };
    let library = Library::open(&path).expect("reopen");
    assert_eq!(library.run_order(next).expect("order")[0].id(), welcome);
}

/// Every row of `sql`, as text.
fn rows(conn: &rusqlite::Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn.prepare(sql).expect("prepare");
    let columns = stmt.column_count();
    stmt.query_map([], |row| {
        (0..columns)
            .map(|i| {
                row.get::<_, rusqlite::types::Value>(i)
                    .map(|value| format!("{value:?}"))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|values| values.join("|"))
    })
    .expect("query")
    .collect::<Result<_, _>>()
    .expect("rows")
}

const OLD_ITEMS: &str = "SELECT id, event_id, position, kind, song_id, media_id, video_end,
    arrangement, background_media, template_id, deck_name, deck_interval_ms, deck_loop,
    version_id, section_name, section_auto, announcement_id, section_special, video_volume,
    deck_id FROM items ORDER BY id";

const BEFORE_FIXED: usize = 23;

#[test]
fn the_migration_keeps_every_run_order_of_an_old_library() {
    let dir = tempfile::TempDir::new().expect("dir");
    let path = dir.path().join("patmos.db");
    // The schema before fixed sections.
    let previous = BEFORE_FIXED;
    let (items, timings, order) = {
        let mut conn = rusqlite::Connection::open(&path).expect("open");
        configure(&conn).expect("configure");
        for (offset, migration) in MIGRATIONS[..previous].iter().enumerate() {
            apply_migration(&mut conn, migration, offset as i64 + 1).expect("migrate");
        }
        conn.execute_batch(
            "INSERT INTO songs (id, title, artist, match_key, has_lyrics, updated_at)
               VALUES (1, 'Antiga', '', 'antiga', 1, 0);
             INSERT INTO song_versions (id, song_id, name, file, position)
               VALUES (1, 1, 'Original', 'title: Antiga
---
Uma linha
', 0);
             INSERT INTO media (id, kind, name, file, sha256, added_at)
               VALUES (1, 'video', 'v', 'v.mp4', 'a', 0), (2, 'image', 'i', 'i.png', 'b', 0);
             INSERT INTO decks (id, name) VALUES (1, 'Avisos');
             INSERT INTO deck_slides (deck_id, position, media_id) VALUES (1, 0, 2);
             INSERT INTO announcements (id, name) VALUES (1, 'Aviso');
             INSERT INTO events (id, date, name, time, locked)
               VALUES (1, '2026-12-24', 'Passado', '10:00', 1), (2, '2027-01-07', 'Futuro', '', 0);
             INSERT INTO items (id, event_id, position, kind, section_name, section_auto,
                 section_special)
               VALUES (1, 1, 0, 'section', 'Anúncios', '{}', 1);
             INSERT INTO items (id, event_id, position, kind, song_id, version_id, arrangement)
               VALUES (2, 1, 1, 'song', 1, 1, ''), (7, 2, 0, 'song', 1, NULL, NULL);
             INSERT INTO items (id, event_id, position, kind, media_id, video_end, video_volume)
               VALUES (3, 1, 2, 'video', 1, 'loop', 40);
             INSERT INTO items (id, event_id, position, kind, media_id)
               VALUES (4, 1, 3, 'image', 2);
             INSERT INTO items (id, event_id, position, kind, deck_id, deck_name,
                 deck_interval_ms, deck_loop)
               VALUES (5, 1, 4, 'deck', 1, 'Avisos', 5000, 1);
             INSERT INTO items (id, event_id, position, kind, announcement_id)
               VALUES (6, 1, 5, 'announcement', 1);
             INSERT INTO timings (song_id, item_id, data) VALUES (1, 2, 'x'), (1, NULL, 'y');",
        )
        .expect("old rows");
        (
            rows(&conn, OLD_ITEMS),
            rows(&conn, "SELECT * FROM timings ORDER BY id"),
            rows(
                &conn,
                "SELECT id, event_id FROM items ORDER BY event_id, position",
            ),
        )
    };
    let library = Library::open(&path).expect("upgrade");
    assert_eq!(rows(&library.conn, OLD_ITEMS), items);
    assert_eq!(
        rows(&library.conn, "SELECT * FROM timings ORDER BY id"),
        timings
    );
    assert_eq!(
        rows(
            &library.conn,
            "SELECT id, event_id FROM items ORDER BY event_id, position"
        ),
        order
    );
    assert!(rows(&library.conn, "PRAGMA foreign_key_check").is_empty());
    let ids = |event| -> Vec<i64> {
        library
            .run_order(EventId(event))
            .expect("order")
            .iter()
            .map(|item| item.id().0)
            .collect()
    };
    assert_eq!(ids(1), [1, 2, 3, 4, 5, 6]);
    assert_eq!(ids(2), [7]);
    assert!(library.fixed_sections().expect("fixed").is_empty());
    assert!(
        path.with_file_name(format!("patmos.db.before-{}", MIGRATIONS.len()))
            .is_file(),
        "a copy of the old library is kept beside it"
    );
    // Deleting the run order still takes its rows and their timings.
    library
        .conn
        .execute("DELETE FROM events WHERE id = ?1", params![1])
        .expect("delete");
    assert_eq!(rows(&library.conn, "SELECT id FROM items"), ["Integer(7)"]);
}
