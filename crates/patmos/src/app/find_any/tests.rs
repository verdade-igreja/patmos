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
        ("aparencia da letra", "Aparência da letra"),
        ("anuncios", "Anúncios"),
        ("musicas", "Letras"),
        ("midia", "Mídia"),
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
        egui::Key::F8,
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
            KeyAction::Reset,
        ]
    );
    assert_eq!(left, 2, "B and → are for the search");
}

/// [`app`] with `mesa.png`, painted blue, in the collection "Fundos".
fn app_with_a_fundo() -> (PatmosApp, MediaId) {
    let mut app = app();
    let id = app
        .media
        .iter()
        .find(|media| media.name.starts_with("mesa"))
        .expect("the file")
        .id;
    {
        let mut library = lock_library(&app.library);
        let list = library.playlists().expect("playlists")[0].id;
        library.add_to_playlist(list, id).expect("added");
    }
    app.refresh_background_lists();
    app.thumb_colours.insert(id, vec![Colour::Blue]);
    (app, id)
}

fn use_named(window: &Window, app: &mut PatmosApp, typed: &str, name: &str) {
    open(window, app);
    type_text(window, app, typed);
    let at = app
        .find_any
        .rows
        .iter()
        .position(|row| row.name.starts_with(name))
        .unwrap_or_else(|| panic!("{name} in {:?}", found(app)));
    app.find_any.chosen = at;
    press(window, app, egui::Key::Enter, egui::Modifiers::NONE);
    assert!(!app.find_any.open);
}

#[test]
fn enter_on_a_fundo_uses_it_now_and_undo_brings_the_old_one_back() {
    let ctx = egui::Context::default();
    for (typed, one_click) in [("mesa", true), ("azul", true), ("blue", false)] {
        let (mut app, id) = app_with_a_fundo();
        app.preview_mode = !one_click;
        let item = app.selection_item().expect("item");
        app.go_live(item, 1, &ctx);
        let place = (app.live, live_position(&app));
        let before = (app.background_override, app.current_resolution().key);
        let window = Window::new(&mut app);
        use_named(&window, &mut app, typed, "mesa");
        assert_eq!(app.background_override, Some(id), "{typed}");
        assert_ne!(app.current_resolution().key, before.1);
        assert_eq!((app.live, live_position(&app)), place, "the song stays");
        assert!(app.notice_action_label().is_some(), "{typed}");
        // The song goes on, and keeps its place when the fundo goes back.
        app.go_live(item, 0, &ctx);
        let place = (app.live, live_position(&app));
        app.apply_notice_action(&ctx);
        assert_eq!(
            (app.background_override, app.current_resolution().key),
            before,
            "{typed}"
        );
        assert_eq!((app.live, live_position(&app)), place);
    }
}

#[test]
fn a_fundo_with_nothing_on_air_is_shown_alone_and_undo_empties_the_projection() {
    use super::super::live::Live;
    let ctx = egui::Context::default();
    let (mut app, _) = app_with_a_fundo();
    let alone = |app: &PatmosApp| {
        super::super::with_shared(&app.shared, |shared| {
            shared
                .live
                .as_ref()
                .map(|live| matches!(live, Live::Background { .. }))
        })
    };
    let window = Window::new(&mut app);
    assert_eq!(alone(&app), None);
    use_named(&window, &mut app, "mesa", "mesa");
    assert_eq!(alone(&app), Some(true));
    // Ctrl/Cmd+Z does what the notice offers, while it is offered.
    app.undo_latest(&ctx);
    assert_eq!(alone(&app), None);
    assert_eq!(app.background_override, None);
}

#[test]
fn a_frozen_projection_stays_frozen_and_a_hidden_one_is_hidden_again_by_undo() {
    let ctx = egui::Context::default();
    let (mut app, _) = app_with_a_fundo();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &ctx);
    super::super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    super::super::with_shared(&app.shared, |shared| {
        super::super::shared::set_frozen(shared, true);
    });
    let black = |app: &PatmosApp| {
        super::super::with_shared(&app.shared, |shared| {
            (
                shared.frozen,
                shared.live.as_ref().is_some_and(|live| live.clear().black),
            )
        })
    };
    let window = Window::new(&mut app);
    use_named(&window, &mut app, "mesa", "mesa");
    assert_eq!(black(&app), (true, false));
    app.apply_notice_action(&ctx);
    assert_eq!(black(&app), (true, true));
}

#[test]
fn a_song_with_its_own_fundo_gets_the_new_one_and_undo_gives_its_own_back() {
    let ctx = egui::Context::default();
    let (mut app, id) = app_with_a_fundo();
    let item = app.selection_item().expect("item");
    let own = app
        .media
        .iter()
        .find(|media| media.id != id)
        .expect("another")
        .id;
    app.set_song_background(item, Some(own), &ctx);
    app.go_live(item, 0, &ctx);
    let window = Window::new(&mut app);
    use_named(&window, &mut app, "mesa", "mesa");
    assert_eq!(app.item_backgrounds.get(&item), Some(&id));
    app.apply_notice_action(&ctx);
    assert_eq!(app.item_backgrounds.get(&item), Some(&own));
}

#[test]
fn a_fundo_animado_is_used_and_undo_turns_it_off_again() {
    let ctx = egui::Context::default();
    let mut app = app();
    let look = app.backdrop.all_tiles().remove(0);
    let name = super::super::settings::display_name(&app.tr, &look.stored_name);
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &ctx);
    let window = Window::new(&mut app);
    assert!(!app.backdrop.on);
    use_named(&window, &mut app, &name, &name);
    assert!(app.backdrop.on);
    assert_eq!(app.backdrop.live_id(), Some(look.id));
    app.apply_notice_action(&ctx);
    assert!(!app.backdrop.on);
}

#[test]
fn a_fundo_opened_lately_only_opens_and_shift_enter_shows_it_in_the_library() {
    let ctx = egui::Context::default();
    let (mut app, _) = app_with_a_fundo();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &ctx);
    let window = Window::new(&mut app);
    open(&window, &mut app);
    type_text(&window, &mut app, "mesa");
    press(&window, &mut app, egui::Key::Enter, egui::Modifiers::SHIFT);
    assert_eq!(app.floating.topic(), Some(Topic::Media));
    assert_eq!(app.background_override, None);
    app.floating.close_top();
    // The first row of the empty search is that file: a stray Enter changes nothing.
    open(&window, &mut app);
    choose(&mut app, "mesa.png");
    assert!(!app.find_any.state(false).expect("open").uses);
    press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(app.background_override, None);
}

#[test]
fn every_setting_is_found_by_its_name_in_both_languages_and_marked_on_its_page() {
    for lang in ["pt-BR", "en"] {
        let mut app = app();
        app.tr = crate::i18n::Tr::new(lang);
        app.log_path = Some("patmos.log".into());
        let window = Window::new(&mut app);
        for (name, words, page, _) in SETTINGS {
            let name = app.tr.t(name);
            open(&window, &mut app);
            // Its first other word finds it too.
            let word = app.tr.t(words);
            let word = word.split(' ').next().expect("a word").to_owned();
            app.find_any.text = word.clone();
            app.find_everything();
            let has = |app: &PatmosApp, at: usize| {
                app.find_any
                    .hits
                    .iter()
                    .any(|hit| hit.target == Target::Setting(at))
            };
            let at = SETTINGS
                .iter()
                .position(|setting| app.tr.t(setting.0) == name && setting.2 == page)
                .expect("listed");
            assert!(has(&app, at), "{word} finds {name}");
            app.find_any.text.clear();
            type_text(&window, &mut app, &name);
            app.find_any.chosen = app
                .find_any
                .hits
                .iter()
                .position(|hit| hit.target == Target::Setting(at))
                .unwrap_or_else(|| panic!("{name} in {:?}", found(&app)));
            press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
            assert_eq!(app.floating.topic(), page.topic(), "{name}");
            assert!(
                view::setting_was_marked(&window.ctx),
                "{lang}: {name} is on its page"
            );
            app.floating.close_top();
            window.settle(&mut app);
        }
    }
}

#[test]
fn a_line_of_the_lyrics_opens_the_song_on_its_slide() {
    let ctx = egui::Context::default();
    let mut app = app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &ctx);
    let before = (app.live, live_position(&app));
    let rows = &app.shown.as_ref().expect("shown").rows;
    let wanted = rows.len() - 1;
    let line = rows[wanted].text.lines().next().expect("line").to_owned();
    let first = rows
        .iter()
        .position(|row| row.text.contains(&line))
        .expect("slide");
    let title = app.shown.as_ref().expect("shown").song.title.clone();
    app.selection = None;
    let window = Window::new(&mut app);
    open(&window, &mut app);
    type_text(&window, &mut app, &line);
    choose(&mut app, &title);
    press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(app.selection_item(), Some(item));
    assert_eq!(app.slide_found, Some(first));
    assert_eq!((app.live, live_position(&app)), before);
    // Not in the run order: the library shows it on that slide.
    app.close_slide_find();
    open(&window, &mut app);
    type_text(&window, &mut app, "deu graças");
    choose(&mut app, "Pão e vinho");
    press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(app.floating.topic(), Some(Topic::Songs));
    let line = app.library_panel.line.as_ref().expect("the line");
    assert_eq!(line.1, "Na ceia ele deu graças");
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
    app.search.clear();
    app.floating.open_topic(Topic::Songs);
    window.settle(&mut app);
    let first = super::super::tests::text_at(&window, &mut app, "Canção 0");
    window.click(&mut app, first);
    let keyboard = |window: &Window| window.ctx.memory(|memory| memory.focused());
    let start = keyboard(&window);
    for _ in 0..100 {
        time("a held arrow in Músicas", &mut || {
            window.frame(&mut app, key(egui::Key::ArrowDown, egui::Modifiers::NONE));
        });
    }
    assert!(start.is_some() && keyboard(&window) != start, "it moved");
    println!("{worst:#?}");
}

#[test]
fn an_urgent_announcement_is_on_the_wall_in_three_actions_and_the_typing() {
    let mut app = app();
    lock_library(&app.library)
        .set_event_locked(app.event.id, true)
        .expect("lock");
    app.run_locked = true;
    let window = Window::new(&mut app);
    let items = app.items.len();
    // 1: open the search. 2: Enter on "Novo anúncio". 3: Ctrl/Cmd+Enter.
    open(&window, &mut app);
    type_text(&window, &mut app, "novo an");
    press(&window, &mut app, egui::Key::Enter, egui::Modifiers::NONE);
    type_text(&window, &mut app, "Carro ABC bloqueando a saída");
    press(
        &window,
        &mut app,
        egui::Key::Enter,
        egui::Modifiers::COMMAND,
    );
    let on_air = super::super::with_shared(&app.shared, |shared| {
        shared
            .on_air
            .entries()
            .iter()
            .map(|entry| entry.text.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(on_air, ["Carro ABC bloqueando a saída"]);
    assert_eq!(app.items.len(), items, "nothing joins the run order");
}
