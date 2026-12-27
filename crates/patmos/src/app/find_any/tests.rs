//! The search over everything, driven through the frames of the window.

use super::super::tests::{Window, live_position, song_app};
use super::*;
use crate::app::lock_library;

/// One of each kind: a song, a deck, two files, an announcement and a run order of another day.
fn app() -> PatmosApp {
    let mut app = song_app();
    {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library = lock_library(&app.library);
        let mut song = patmos_core::Song::from_pasted("Ceia do Rei", "Linha um\nLinha dois");
        song.artist = "Coral da Praça".to_owned();
        library.add_song(&song).expect("song");
        library
            .add_song(&patmos_core::Song::from_pasted(
                "Pão e vinho",
                "Na ceia ele deu graças",
            ))
            .expect("song");
        library
            .add_song(&patmos_core::Song::from_pasted("Santa ceia", "Outra linha"))
            .expect("song");
        let mut files = Vec::new();
        for (name, shade) in [("ceia-pao.png", 1), ("mesa.png", 9)] {
            let path = dir.path().join(name);
            image::RgbImage::from_pixel(2, 2, image::Rgb([shade, 2, 3]))
                .save(&path)
                .expect("png");
            files.push(library.import_media(&path).expect("media"));
        }
        let other = library
            .create_event("2026-04-12", "Culto da ceia")
            .expect("event");
        library
            .add_deck_item(other, "Ceia: a ordem", &files)
            .expect("deck");
        library
            .add_announcement("Ceia no domingo")
            .expect("announcement");
    }
    app.refresh_media().expect("media");
    app.reload_announcements();
    app.reload_summaries().expect("summaries");
    app.refresh_library_lists();
    let library = std::sync::Arc::clone(&app.library);
    app.song_search.read_now(&library);
    app
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    vec![
        egui::Event::ModifiersChanged(modifiers),
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        },
        egui::Event::ModifiersChanged(egui::Modifiers::NONE),
    ]
}

fn press(window: &Window, app: &mut PatmosApp, pressed: egui::Key, modifiers: egui::Modifiers) {
    window.frame(app, key(pressed, modifiers));
    window.settle(app);
}

fn open(window: &Window, app: &mut PatmosApp) {
    press(window, app, egui::Key::K, egui::Modifiers::COMMAND);
}

fn type_text(window: &Window, app: &mut PatmosApp, text: &str) {
    window.frame(app, vec![egui::Event::Text(text.to_owned())]);
    window.settle(app);
}

fn found(app: &PatmosApp) -> Vec<(String, String)> {
    app.find_any
        .rows
        .iter()
        .map(|row| (row.name.clone(), row.kind.clone()))
        .collect()
}

fn choose(app: &mut PatmosApp, name: &str) {
    app.find_any.chosen = app
        .find_any
        .rows
        .iter()
        .position(|row| row.name == name)
        .unwrap_or_else(|| panic!("{name} in {:?}", found(app)));
}

#[test]
fn every_kind_is_found_with_and_without_accents_and_the_start_of_a_name_comes_first() {
    let mut app = app();
    let window = Window::new(&mut app);
    open(&window, &mut app);
    type_text(&window, &mut app, "CEIA");
    let rows = found(&app);
    let named = |name: &str, kind: &str| {
        rows.iter()
            .position(|(n, k)| n == name && k == kind)
            .unwrap_or_else(|| panic!("{name} ({kind}) in {rows:?}"))
    };
    let first = named("Ceia do Rei", "Música");
    let deck = named("Ceia: a ordem", "Slides");
    let file = named("ceia-pao.png", "Mídia");
    let announcement = named("Ceia no domingo", "Anúncio");
    let inside = named("Santa ceia", "Música");
    let run = named("Culto da ceia", "Roteiro");
    let lyrics = named("Pão e vinho", "Música");
    assert_eq!(first, 0);
    assert!(deck.max(file).max(announcement) < inside.min(run));
    assert!(inside.max(run) < lyrics, "the lyrics come last: {rows:?}");
    assert_eq!(rows.last().expect("rows").1, "Criar");

    for (typed, name) in [
        ("pao e vinho", "Pão e vinho"),
        ("coral da praca", "Ceia do Rei"),
        ("modelos de letra", "Modelos de letra"),
        ("anuncios", "Anúncios"),
    ] {
        app.apply_find_any(vec![FindAnyIntent::Text(typed.to_owned())], &window.ctx);
        let rows = found(&app);
        assert!(rows.iter().any(|(n, _)| n == name), "{typed}: {rows:?}");
    }
    // Nothing that changes the projection is offered.
    for typed in ["tela preta", "congelar", "esconder"] {
        app.apply_find_any(vec![FindAnyIntent::Text(typed.to_owned())], &window.ctx);
        assert_eq!(found(&app).len(), 1, "{typed}: {:?}", found(&app));
    }
}

#[test]
fn enter_opens_and_never_changes_the_output() {
    let mut app = app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let on_air = (app.live, live_position(&app));
    let window = Window::new(&mut app);
    for (name, topic) in [
        ("Ceia do Rei", Topic::Songs),
        ("Ceia: a ordem", Topic::Slides),
        ("ceia-pao.png", Topic::Media),
        ("Ceia no domingo", Topic::Announcements),
    ] {
        open(&window, &mut app);
        type_text(&window, &mut app, "ceia");
        choose(&mut app, name);
        press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(!app.find_any.open, "{name}");
        assert_eq!(app.floating.topic(), Some(topic), "{name}");
        assert_eq!((app.live, live_position(&app)), on_air, "{name}");
    }
    // What was opened comes back first, with nothing typed.
    open(&window, &mut app);
    let names: Vec<String> = found(&app).into_iter().map(|(name, _)| name).collect();
    assert!(
        names.iter().take(2).any(|name| name == "Ceia no domingo"),
        "{names:?}"
    );
}

#[test]
fn ctrl_enter_adds_and_keeps_the_search_open_and_a_locked_run_order_refuses() {
    let mut app = app();
    let window = Window::new(&mut app);
    let before = app.items.len();
    open(&window, &mut app);
    type_text(&window, &mut app, "ceia do rei");
    press(
        &window,
        &mut app,
        egui::Key::Enter,
        egui::Modifiers::COMMAND,
    );
    assert_eq!(app.items.len(), before + 1);
    assert!(app.find_any.open);

    app.run_locked = true;
    press(
        &window,
        &mut app,
        egui::Key::Enter,
        egui::Modifiers::COMMAND,
    );
    assert_eq!(app.items.len(), before + 1);
    assert_eq!(app.notice, Some(app.tr.t("run-locked-notice")));
}

#[test]
fn it_opens_over_a_page_a_sheet_and_a_field_and_escape_gives_everything_back() {
    let mut app = app();
    app.open_library_search();
    let window = Window::new(&mut app);
    let field = window.ctx.memory(|memory| memory.focused());
    assert!(field.is_some() && app.library_panel.searching);
    open(&window, &mut app);
    type_text(&window, &mut app, "ceia");
    assert!(app.search.is_empty(), "the field below typed nothing");
    press(&window, &mut app, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!app.find_any.open);
    assert_eq!(app.floating.topic(), Some(Topic::Songs), "the page stays");
    assert_eq!(window.ctx.memory(|memory| memory.focused()), field);

    app.backdrop.new_background();
    app.open_fundo_sheet();
    window.settle(&mut app);
    assert!(app.floating.sheet().is_some());
    open(&window, &mut app);
    assert!(app.find_any.open);
    press(&window, &mut app, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
}

#[test]
fn a_dialog_keeps_the_keyboard() {
    let mut app = app();
    let window = Window::new(&mut app);
    app.pending_delete = Some(app.summaries[0].id);
    window.settle(&mut app);
    open(&window, &mut app);
    assert!(!app.find_any.open);
}

#[test]
fn the_keys_of_the_output_are_read_while_it_is_open_and_nothing_else_is() {
    use super::super::keys::{KeyAction, take_f_keys};
    let ctx = egui::Context::default();
    let mut actions = Vec::new();
    let mut left = 0;
    let events = [
        egui::Key::F2,
        egui::Key::F3,
        egui::Key::F4,
        egui::Key::F5,
        egui::Key::F6,
        egui::Key::B,
        egui::Key::ArrowRight,
    ]
    .into_iter()
    .flat_map(|pressed| key(pressed, egui::Modifiers::NONE))
    .collect();
    ctx.run_ui(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            actions = take_f_keys(ui, false);
            left = ui.input(|input| {
                input
                    .events
                    .iter()
                    .filter(|event| matches!(event, egui::Event::Key { .. }))
                    .count()
            });
        },
    )
    .drop_without_applying_deltas();
    assert_eq!(
        actions,
        [
            KeyAction::Command(patmos_core::Command::ToggleClearText),
            KeyAction::Command(patmos_core::Command::ToggleBlack),
            KeyAction::Command(patmos_core::Command::ToggleClearBackground),
            KeyAction::Freeze,
            KeyAction::StopAnnouncements,
        ]
    );
    assert_eq!(left, 2, "B and → are for the search");
}

/// Times the search on a big library, in a release build:
/// `cargo test --release -p patmos --bin patmos -- --ignored --nocapture times_a_key`.
#[test]
#[ignore = "a measurement, run by hand in release"]
fn times_a_key_press_with_five_thousand_songs_and_two_thousand_files() {
    let mut app = app();
    {
        let mut library = lock_library(&app.library);
        for at in 0..5000 {
            let lines = (0..24)
                .map(|line| format!("linha {line} da canção {at} graça e ceia"))
                .collect::<Vec<_>>()
                .join("\n");
            library
                .add_song(&patmos_core::Song::from_pasted(
                    &format!("Canção {at}"),
                    &lines,
                ))
                .expect("song");
        }
    }
    app.reload_summaries().expect("summaries");
    let library = std::sync::Arc::clone(&app.library);
    app.song_search.read_now(&library);
    // The files differ only by id and name: the search reads nothing else of them.
    let file = app.media[0].clone();
    for at in 0..2000 {
        let mut other = file.clone();
        other.id = patmos_library::MediaId(100_000 + at);
        other.name = format!("ceia {at}.jpg");
        app.media.push(other);
    }
    app.media_serial += 1;
    let window = Window::new(&mut app);
    let mut worst = std::collections::BTreeMap::new();
    let mut time = |what: &'static str, run: &mut dyn FnMut()| {
        let start = std::time::Instant::now();
        run();
        let slowest: &mut std::time::Duration = worst.entry(what).or_default();
        *slowest = (*slowest).max(start.elapsed());
    };
    time("opening the search", &mut || {
        window.frame(&mut app, key(egui::Key::K, egui::Modifiers::COMMAND));
    });
    window.settle(&mut app);
    for letter in ["c", "e", "i", "a", " ", "l", "i", "n"] {
        time("a letter in the search", &mut || {
            window.frame(&mut app, vec![egui::Event::Text(letter.to_owned())]);
            window.frame(&mut app, Vec::new());
        });
    }
    press(&window, &mut app, egui::Key::Escape, egui::Modifiers::NONE);
    app.floating.open_topic(Topic::Library);
    app.focus_search = true;
    window.settle(&mut app);
    for letter in ["c", "e", "i", "a", " ", "l", "i", "n"] {
        time("a letter in Tudo", &mut || {
            window.frame(&mut app, vec![egui::Event::Text(letter.to_owned())]);
            window.frame(&mut app, Vec::new());
        });
    }
    assert_eq!(app.search, "ceia lin");
    println!("{worst:#?}");
}
