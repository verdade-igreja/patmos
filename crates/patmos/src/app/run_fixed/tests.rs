use eframe::egui;
use patmos_library::{ItemId, Library, RunItem};

use super::super::PatmosApp;
use super::super::tests::app_on;
use super::super::view::{RunConfirm, RunIntent};
use super::super::{lock_library, undo::UndoOffer};

struct Fx {
    app: PatmosApp,
    ctx: egui::Context,
    welcome: ItemId,
    /// A run order far ahead, made before the section was fixed.
    other: patmos_library::EventId,
}

fn song(library: &mut Library, title: &str) -> patmos_library::SongId {
    let song = patmos_core::Song {
        title: title.to_owned(),
        ..patmos_core::parse("title: x\n---\nUma linha\n").expect("song")
    };
    library.add_song(&song).expect("add song")
}

/// The open run order has "Boas-vindas" with one song, and "Louvor" with another.
fn fixture() -> Fx {
    let mut library = Library::open_in_memory().expect("library");
    let abertura = song(&mut library, "Abertura");
    let grande = song(&mut library, "Grande");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    let (welcome, other) = {
        let mut library = lock_library(&app.library);
        let event = app.event.id;
        let welcome = library.add_section(event, "Boas-vindas", None).expect("s");
        library.add_item(event, abertura).expect("item");
        library.add_section(event, "Louvor", None).expect("s");
        library.add_item(event, grande).expect("item");
        let other = library.create_event("2099-01-04", "Depois").expect("e");
        (welcome, other)
    };
    app.reload_lists().expect("reload");
    Fx {
        app,
        ctx,
        welcome,
        other,
    }
}

impl Fx {
    fn run(&mut self, intent: RunIntent) {
        let mut actions = Vec::new();
        self.app
            .apply_run_intents(vec![intent], &mut actions, &self.ctx);
        self.app.apply_actions(actions, &self.ctx);
        self.app.tell_locked_fixed();
    }

    fn pin(&mut self) {
        self.run(RunIntent::Pin(self.welcome.0));
    }

    fn rows(&self) -> Vec<String> {
        self.app.run_data().rows().iter().map(named).collect()
    }

    fn stored(&self, event: patmos_library::EventId) -> usize {
        lock_library(&self.app.library)
            .run_order(event)
            .expect("order")
            .len()
    }

    fn item(&self, title: &str) -> ItemId {
        let data = self.app.run_data();
        let row = data
            .rows()
            .iter()
            .find(|row| row.title == title)
            .map(|row| row.id);
        ItemId(row.unwrap_or_else(|| panic!("no {title}")))
    }

    fn undo(&mut self) {
        self.app.undo_latest(&self.ctx);
    }
}

fn named(row: &super::super::view::RunRow<'_>) -> String {
    if row.fixed {
        format!("{}*", row.title)
    } else {
        row.title.to_owned()
    }
}

const PLAIN: [&str; 4] = ["Boas-vindas", "Abertura", "Louvor", "Grande"];
const PINNED: [&str; 4] = ["Boas-vindas*", "Abertura", "Louvor", "Grande"];

#[test]
fn fixing_and_taking_the_pin_off_are_each_one_undo() {
    let mut fx = fixture();
    fx.pin();
    assert_eq!(fx.rows(), PINNED);
    assert_eq!(fx.stored(fx.other), 2);
    assert_eq!(fx.app.undo_offer, Some(UndoOffer::Run));
    fx.undo();
    assert_eq!(fx.rows(), PLAIN);
    assert_eq!(fx.stored(fx.other), 0);

    fx.pin();
    fx.run(RunIntent::Unpin(fx.welcome.0));
    assert_eq!(fx.rows(), PLAIN);
    assert_eq!(fx.stored(fx.other), 0);
    fx.undo();
    assert_eq!(fx.rows(), PINNED);
    assert_eq!(fx.stored(fx.other), 2);
}

#[test]
fn removing_a_fixed_section_asks_and_both_ways_undo() {
    let mut fx = fixture();
    fx.pin();
    fx.run(RunIntent::Remove(fx.welcome.0));
    assert_eq!(
        fx.app.run_data().confirm,
        Some(RunConfirm::RemoveFixed {
            id: fx.welcome.0,
            items: 1,
            live: false
        })
    );
    fx.run(RunIntent::ConfirmNo);
    assert_eq!(fx.rows(), PINNED);

    fx.run(RunIntent::Remove(fx.welcome.0));
    fx.run(RunIntent::ConfirmYes);
    assert_eq!(fx.rows(), ["Louvor", "Grande"]);
    assert_eq!(fx.stored(fx.other), 2, "the others keep it");
    assert_eq!(
        fx.app.run_data().missing,
        [(fx.welcome.0, "Boas-vindas".to_owned())]
    );
    fx.undo();
    assert_eq!(fx.rows(), PINNED);

    fx.run(RunIntent::Remove(fx.welcome.0));
    fx.run(RunIntent::ConfirmYes);
    fx.run(RunIntent::PlaceFixed(fx.welcome.0));
    assert_eq!(fx.rows(), PINNED);
    assert!(fx.app.run_data().missing.is_empty());

    fx.run(RunIntent::Remove(fx.welcome.0));
    fx.run(RunIntent::ConfirmItemsToo);
    assert_eq!(fx.rows(), ["Louvor", "Grande"]);
    assert_eq!(fx.stored(fx.other), 0);
    assert!(fx.app.run_data().missing.is_empty());
    fx.undo();
    assert_eq!(fx.rows(), PINNED);
    assert_eq!(fx.stored(fx.other), 2);
}

#[test]
fn what_is_on_air_stays_in_this_run_order_while_another_is_edited() {
    let mut fx = fixture();
    fx.pin();
    let abertura = fx.item("Abertura");
    fx.app.go_live(abertura, 0, &fx.ctx);
    assert_eq!(fx.app.live, Some(abertura));
    // Another run order is opened: nothing of it is on air, though it has the same item.
    fx.app.switch_event(fx.other, &fx.ctx);
    assert_eq!(fx.app.live, None);
    assert!(fx.app.run_data().rows().iter().all(|row| !row.live));
}

#[test]
fn removing_the_section_on_air_takes_it_off_the_screen() {
    for everywhere in [false, true] {
        let mut fx = fixture();
        fx.pin();
        let abertura = fx.item("Abertura");
        fx.app.go_live(abertura, 0, &fx.ctx);
        fx.run(RunIntent::Remove(fx.welcome.0));
        fx.run(if everywhere {
            RunIntent::ConfirmItemsToo
        } else {
            RunIntent::ConfirmYes
        });
        assert_eq!(fx.app.live, None, "{everywhere}");
        fx.undo();
        assert_eq!(fx.rows(), PINNED);
        assert_eq!(fx.app.live, None, "undo puts nothing on air");
    }
}

#[test]
fn a_change_that_reaches_a_locked_run_order_says_so() {
    let mut fx = fixture();
    fx.pin();
    lock_library(&fx.app.library)
        .set_event_locked(fx.other, true)
        .expect("lock");
    let abertura = fx.item("Abertura");
    fx.run(RunIntent::Remove(abertura.0));
    let notice = fx.app.notice.as_deref().expect("notice").to_owned();
    assert!(notice.contains("Depois"), "{notice}");
    assert!(notice.contains("Abertura"), "{notice}");
    assert_eq!(fx.app.undo_offer, Some(UndoOffer::Run));
    assert_eq!(fx.app.notice, fx.app.undo_notice, "Desfazer stays");
    fx.undo();
    assert_eq!(fx.rows(), PINNED);
    // An edit of this run order's own rows says nothing of it.
    let grande = fx.item("Grande");
    fx.run(RunIntent::Remove(grande.0));
    assert!(
        !fx.app
            .notice
            .as_deref()
            .expect("notice")
            .to_owned()
            .contains("Depois")
    );
}

#[test]
fn a_locked_run_order_refuses_the_pin_and_the_removal() {
    let mut fx = fixture();
    fx.pin();
    fx.run(RunIntent::ToggleLock);
    for intent in [
        RunIntent::Unpin(fx.welcome.0),
        RunIntent::Remove(fx.welcome.0),
    ] {
        fx.app.notice.clear();
        fx.run(intent);
        assert!(fx.app.notice.is_some());
        assert!(fx.app.run_data().confirm.is_none());
        assert_eq!(fx.rows(), PINNED);
    }
}

#[test]
fn a_song_added_with_only_fixed_sections_gets_a_section_of_its_own() {
    let mut fx = fixture();
    fx.pin();
    fx.app.switch_event(fx.other, &fx.ctx);
    assert_eq!(fx.rows(), ["Boas-vindas*", "Abertura"]);
    let hino = song(&mut lock_library(&fx.app.library), "Hino");
    fx.app.reload_lists().expect("reload");
    assert!(fx.app.append_song(hino));
    let rows = fx.rows();
    assert_eq!(rows[..2], ["Boas-vindas*", "Abertura"]);
    assert_eq!(rows[3], "Hino", "{rows:?}");
    assert!(matches!(&fx.app.items[2], RunItem::Section(s) if !s.fixed));
    fx.undo();
    assert_eq!(fx.rows(), ["Boas-vindas*", "Abertura"], "one step");
}

#[test]
fn a_new_section_goes_before_the_fixed_ones_that_close_the_run_order() {
    let mut fx = fixture();
    let louvor = fx.item("Louvor");
    fx.run(RunIntent::Pin(louvor.0));
    fx.run(RunIntent::NewSection { after: None });
    let rows = fx.rows();
    assert_eq!(rows[3], "Louvor*", "{rows:?}");
    assert!(!rows[2].ends_with('*'));
}

#[test]
fn a_restart_offers_the_fixed_item_that_was_on_air_in_its_run_order() {
    let dir = tempfile::TempDir::new().expect("dir");
    let path = dir.path().join("patmos.db");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 31).expect("day");
    let (event, item) = {
        let mut library = Library::open(&path).expect("library");
        let abertura = song(&mut library, "Abertura");
        let event = library.create_event("2026-12-31", "Hoje").expect("e");
        let welcome = library.add_section(event, "Boas-vindas", None).expect("s");
        let item = library.add_item(event, abertura).expect("item");
        library
            .fix_section(event, welcome, "2026-12-31")
            .expect("fix");
        library.create_event("2099-01-04", "Depois").expect("e");
        library
            .save_state(&patmos_library::SessionState {
                event,
                live_item: Some(item),
                position: patmos_core::Position::Row(0),
                clear: patmos_core::Clear::default(),
                preview_mode: false,
                background_override: None,
            })
            .expect("state");
        (event, item)
    };
    let library = Library::open(&path).expect("reopen");
    let session = crate::session::load_session(library, today, "x").expect("session");
    assert_eq!(session.event.id, event);
    assert!(session.items.iter().any(|row| row.id() == item));
    let restored = session.restored.expect("the item on air");
    assert_eq!(restored.item(), item);
}
