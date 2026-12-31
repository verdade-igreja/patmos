//! Layout and wording tests. Assertions are unchanged from before the split.
use std::path::Path;
use std::time::{Duration, Instant};

use patmos_core::{Clear, OutputState, Row, TemplateKey};

use eframe::egui;

use super::Action;
use super::background::decode_background;
use super::right_column::{centre_picture_caption, clear_badge, live_monitor_caption};
use super::shared::settled_output;
use super::slide_list::step_heading;
use crate::i18n::Tr;
use crate::operator;

#[test]
fn pt_br_clear_badge_matches_the_previous_wording() {
    let tr = Tr::new("pt-BR");
    assert_eq!(
        clear_badge(
            &tr,
            Clear {
                black: true,
                text: true,
                background: true,
            },
        ),
        Some("Preto · Sem texto · Sem fundo".to_owned())
    );
    assert_eq!(clear_badge(&tr, Clear::default()), None);
}

#[test]
fn empty_section_heading_uses_the_default_name() {
    let mut song = operator::sample_song();
    song.sections[0].name.clear();
    let row = Row {
        step: 0,
        section: Some(0),
        slide: 0,
        first_of_step: true,
        text: String::new(),
    };
    assert_eq!(step_heading(&Tr::new("pt-BR"), &song, &row), "1. Seção 1");
    assert_eq!(step_heading(&Tr::new("en"), &song, &row), "1. Section 1");
    let instrumental = Row {
        step: 2,
        section: None,
        ..row
    };
    assert_eq!(
        step_heading(&Tr::new("pt-BR"), &song, &instrumental),
        "3. Instrumental"
    );
}

#[test]
fn a_missing_background_is_named_without_the_internal_error() {
    let tr = Tr::new("pt-BR");
    let (_image, error) = decode_background(&tr, Some(Path::new("patmos-no-such-background.png")));
    let error = error.expect("a missing file is an error");
    assert_eq!(
        error,
        tr.t_args(
            "background-error",
            &[("path", "patmos-no-such-background.png".to_owned())]
        )
    );
}

#[test]
fn recovered_output_is_settled_so_the_first_frame_does_not_fade() {
    let now = Instant::now();
    let state = OutputState::Show {
        text: Some("Graça".to_owned()),
        background: Some(patmos_core::BackgroundKey::BUILT_IN),
        template: TemplateKey(0),
    };
    let fade = settled_output(state.clone(), now);
    assert_eq!(fade.from, state);
    assert_eq!(fade.to, state);
    assert!(!fade.is_running(now));
}

#[test]
fn the_program_caption_follows_projector_then_nothing_then_black() {
    let pt = Tr::new("pt-BR");
    let en = Tr::new("en");
    let text = Clear {
        text: true,
        ..Clear::default()
    };
    let background = Clear {
        background: true,
        ..Clear::default()
    };
    let black = Clear {
        black: true,
        ..Clear::default()
    };
    let all = Clear {
        black: true,
        text: true,
        background: true,
    };
    assert_eq!(
        live_monitor_caption(&pt, false, false, Clear::default(), false).as_deref(),
        Some("Projeção desligada · F7")
    );
    assert_eq!(
        live_monitor_caption(&pt, true, false, all, false).as_deref(),
        Some("Projeção desligada · F7")
    );
    assert_eq!(
        live_monitor_caption(&en, true, false, Clear::default(), false).as_deref(),
        Some("Projector off · F7")
    );
    assert_eq!(
        live_monitor_caption(&pt, false, true, black, false).as_deref(),
        Some("Nada no ar")
    );
    assert_eq!(
        live_monitor_caption(&en, false, true, Clear::default(), false).as_deref(),
        Some("Off air")
    );
    assert_eq!(
        live_monitor_caption(&pt, true, true, black, false).as_deref(),
        Some("Preto")
    );
    assert_eq!(
        live_monitor_caption(&en, true, true, black, false).as_deref(),
        Some("Black")
    );
    assert_eq!(live_monitor_caption(&pt, true, true, text, false), None);
    assert_eq!(
        live_monitor_caption(&pt, true, true, background, false),
        None
    );
    assert_eq!(
        live_monitor_caption(&pt, true, true, Clear::default(), false),
        None
    );
    assert_eq!(
        live_monitor_caption(&pt, true, false, Clear::default(), true).as_deref(),
        Some("Projetor desconectado")
    );
    assert_eq!(
        clear_badge(&pt, all).as_deref(),
        Some("Preto · Sem texto · Sem fundo")
    );
    assert_eq!(
        clear_badge(&en, all).as_deref(),
        Some("Black · No text · No background")
    );
    assert_eq!(
        centre_picture_caption(&pt, true, text).as_deref(),
        Some("Sem texto")
    );
    assert_eq!(
        centre_picture_caption(&en, true, background).as_deref(),
        Some("No background")
    );
    assert_eq!(
        centre_picture_caption(&pt, false, all).as_deref(),
        Some("Nada no ar")
    );
    assert_eq!(centre_picture_caption(&en, true, Clear::default()), None);
}

fn auto_running(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| shared.auto.is_running())
}

#[test]
fn reset_clears_a_live_show_and_does_nothing_harmful_when_it_is_already_clear() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    let selection = app.selection;
    let event = app.event.id;
    let items: Vec<_> = app.items.iter().map(|row| row.id()).collect();
    let songs = super::lock_library(&app.library)
        .summaries()
        .expect("library")
        .len();
    app.preview_mode = true;
    app.toggle_auto_at(&ctx, Instant::now());
    assert!(auto_running(&app));
    super::shared::with_shared(&app.shared, |shared| {
        assert!(super::shared::set_frozen(shared, true));
        assert!(
            shared
                .on_air
                .publish(
                    1,
                    "Aviso",
                    "Culto agora",
                    patmos_core::announce::AnnouncePos::Bottom,
                    patmos_core::announce::AnnounceMotion::Still,
                    None,
                    Instant::now(),
                )
                .is_some()
        );
    });

    app.reset_presentation(&ctx);

    assert_eq!(app.live, None);
    assert!(live_row(&app).is_none());
    assert!(!auto_running(&app));
    assert_eq!(app.selection, selection);
    assert!(app.preview_mode);
    assert_eq!(app.event.id, event, "the roteiro stays open");
    assert_eq!(
        app.items.iter().map(|row| row.id()).collect::<Vec<_>>(),
        items,
        "the roteiro stays open"
    );
    assert_eq!(
        super::lock_library(&app.library)
            .summaries()
            .expect("library")
            .len(),
        songs,
        "the library stays"
    );
    super::shared::with_shared(&app.shared, |shared| {
        assert!(shared.live.is_none());
        assert!(!shared.frozen);
        assert!(shared.on_air.is_empty());
        assert_eq!(shared.fade.to, OutputState::Black);
    });

    app.reset_presentation(&ctx);
    assert_eq!(app.live, None);
    assert!(!auto_running(&app));
    assert_eq!(app.selection, selection);
    assert_eq!(
        app.event.id, event,
        "a second reset still leaves the roteiro"
    );
    super::shared::with_shared(&app.shared, |shared| {
        assert!(!shared.frozen);
        assert!(shared.on_air.is_empty());
    });
}

#[test]
fn reset_ends_a_live_video_and_leaves_the_roteiro_open() {
    let (mut app, item) = one_video();
    let ctx = egui::Context::default();
    let event = app.event.id;
    let items: Vec<_> = app.items.iter().map(|row| row.id()).collect();
    let video = app.video_item(item).cloned().expect("video");
    let template = app.templates.resolve(Some(item)).key;
    let background = app.current_resolution().key;
    app.live = Some(item);
    super::show_live(
        &app.shared,
        super::live::Live::video(
            video.id,
            video.media,
            video.end,
            false,
            background,
            template,
        ),
        &ctx,
        app.output_id,
    );
    super::shared::with_shared(&app.shared, |shared| {
        assert!(shared.live.is_some());
        assert!(super::shared::set_frozen(shared, true));
    });

    app.reset_presentation(&ctx);

    assert_eq!(app.live, None);
    assert_eq!(app.event.id, event, "the roteiro stays open");
    assert_eq!(
        app.items.iter().map(|row| row.id()).collect::<Vec<_>>(),
        items,
        "the roteiro stays open"
    );
    assert!(!auto_running(&app));
    super::shared::with_shared(&app.shared, |shared| {
        assert!(shared.live.is_none());
        assert!(!shared.frozen);
        assert_eq!(shared.fade.to, OutputState::Black);
    });
}

fn live_row(app: &super::PatmosApp) -> Option<usize> {
    super::shared::with_shared(&app.shared, |shared| {
        shared.live.as_ref().map(|live| match live.position() {
            patmos_core::Position::Row(index) => index,
            patmos_core::Position::Detour { left, .. } => left,
        })
    })
}

/// Two songs in an in-memory library. Nothing here opens the real Patmos library.
pub(super) fn two_songs() -> (
    super::PatmosApp,
    patmos_library::ItemId,
    patmos_library::ItemId,
) {
    let song_a = crate::operator::sample_song();
    let mut song_b = song_a.clone();
    song_b.title = "Outra canção".to_owned();
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let song_a_id = session.library.add_song(&song_a).expect("song a");
    let song_b_id = session.library.add_song(&song_b).expect("song b");
    let item_a = session
        .library
        .add_item(session.event.id, song_a_id)
        .expect("item a");
    let item_b = session
        .library
        .add_item(session.event.id, song_b_id)
        .expect("item b");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    session.summaries = session.library.summaries().expect("summaries");
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 720.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, item_a, item_b)
}

#[test]
fn auto_turns_off_only_when_another_item_goes_live() {
    let (mut app, item_a, item_b) = two_songs();
    let ctx = egui::Context::default();
    let now = std::time::Instant::now();

    app.go_live(item_a, 0, &ctx);
    assert_eq!(app.live, Some(item_a));
    app.toggle_auto_at(&ctx, now);
    assert!(auto_running(&app), "auto starts on a live song");
    // A running clock with nothing on the output yet is left alone by the first item.
    app.live = None;
    app.go_live(item_a, 0, &ctx);
    assert_eq!(app.live, Some(item_a));
    assert!(
        auto_running(&app),
        "the first item leaves a running clock alone"
    );
    let started = live_row(&app).expect("a song is live");

    // Keys never change which item is live. Next only moves inside it, so Auto stays on.
    super::keys::apply_command(&app.shared, patmos_core::Command::Next, &ctx, app.output_id);
    assert_eq!(app.live, Some(item_a));
    assert_ne!(
        live_row(&app),
        Some(started),
        "next moves inside the live song"
    );
    assert!(auto_running(&app), "a move inside the live item keeps auto");

    app.go_live(item_a, 0, &ctx);
    assert_eq!(live_row(&app), Some(0));
    assert!(auto_running(&app), "pointer on the live item keeps auto");

    app.apply_remote_command(
        patmos_remote::RemoteCommand::GoLive {
            item: item_a.0,
            row: 1,
        },
        &ctx,
    );
    assert_eq!(app.live, Some(item_a));
    assert!(auto_running(&app), "the phone stays inside the live item");

    app.apply_remote_command(
        patmos_remote::RemoteCommand::GoLive {
            item: item_b.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.live, Some(item_b));
    assert!(
        !auto_running(&app),
        "the phone putting another item live stops auto"
    );

    app.toggle_auto_at(&ctx, now);
    assert!(auto_running(&app));
    app.select_item(item_a);
    app.activate_row(0, false, &ctx);
    assert_eq!(app.live, Some(item_a));
    assert!(
        !auto_running(&app),
        "a pointer putting another item live stops auto"
    );

    app.preview_mode = true;
    app.preview = Some(crate::session::PreviewSlide {
        row: Some(0),
        text: "linha".to_owned(),
    });
    app.toggle_preview();
    assert!(!app.preview_mode);
    assert!(app.preview.is_none(), "hiding Prévia clears the preview");
}

#[test]
fn the_centre_switch_is_preview_mode_turned_round() {
    let (mut app, _) = one_video();
    app.preview_mode = true;
    assert!(!super::view::one_click_on(app.preview_mode));
    app.toggle_preview();
    assert!(!app.preview_mode);
    assert!(super::view::one_click_on(app.preview_mode));
    app.toggle_preview();
    assert!(app.preview_mode);
    assert_eq!(
        super::view::one_click_on(app.preview_mode),
        !app.preview_mode
    );
}

#[test]
fn end_behaviour_is_saved_on_the_run_item() {
    let (mut app, item) = one_video();
    let ctx = egui::Context::default();
    assert_eq!(
        app.video_item(item).expect("video").end,
        patmos_library::VideoEnd::Background
    );
    app.apply_actions(
        vec![super::Action::SetVideoEnd {
            item,
            end: patmos_library::VideoEnd::Hold,
        }],
        &ctx,
    );
    assert_eq!(
        app.video_item(item).expect("video").end,
        patmos_library::VideoEnd::Hold
    );
    let stored = {
        let library = super::lock_library(&app.library);
        library.run_order(app.event.id).expect("run order")
    };
    let end = stored.into_iter().find_map(|row| match row {
        patmos_library::RunItem::Video(video) if video.id == item => Some(video.end),
        _ => None,
    });
    assert_eq!(end, Some(patmos_library::VideoEnd::Hold));
}

#[test]
fn the_item_menu_reaches_its_handlers() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.select_item(item);
    let mut look = patmos_core::Template::standard();
    look.name = "Rodapé".to_owned();
    let template = super::lock_library(&app.library)
        .add_template(&look)
        .expect("template");
    let mut actions = Vec::new();
    app.apply_run_intents(
        vec![super::view::RunIntent::SetTemplate {
            id: item.0,
            template: Some(template.0),
        }],
        &mut actions,
        &ctx,
    );
    app.apply_actions(actions, &ctx);
    assert_eq!(
        app.templates.item_assignment(item),
        Some(template),
        "the item takes the model"
    );
    assert_eq!(
        app.song_model,
        Some(template),
        "the selected song's model submenu reaches SongIntent::Model"
    );

    let mut actions = Vec::new();
    app.apply_run_intents(
        vec![super::view::RunIntent::EditArrangement(item.0)],
        &mut actions,
        &ctx,
    );
    app.apply_actions(actions, &ctx);
    assert_eq!(
        app.page,
        Some(super::view::Page::Song),
        "editar arranjo opens the song page"
    );

    let (mut app, video) = one_video();
    let mut actions = Vec::new();
    app.apply_run_intents(
        vec![super::view::RunIntent::SetVideoEnd {
            id: video.0,
            end: patmos_library::VideoEnd::Hold,
        }],
        &mut actions,
        &ctx,
    );
    app.apply_actions(actions, &ctx);
    assert_eq!(
        app.video_item(video).expect("video").end,
        patmos_library::VideoEnd::Hold
    );
    app.apply_run_intents(
        vec![super::view::RunIntent::SetEncaixe {
            id: video.0,
            mode: patmos_core::Encaixe::Fill,
        }],
        &mut Vec::new(),
        &ctx,
    );
    let video_media = app
        .items
        .iter()
        .find_map(|row| match row {
            patmos_library::RunItem::Video(row) if row.id == video => Some(row.media),
            _ => None,
        })
        .expect("media");
    assert_eq!(
        app.media
            .iter()
            .find(|file| file.id == video_media)
            .expect("file")
            .encaixe,
        patmos_core::Encaixe::Fill
    );

    let (mut app, deck, images) = one_deck();
    app.choose_media(
        &images,
        patmos_core::Gesture::Click(images[0]),
        super::MediaList::Deck(deck.0),
    );
    app.apply_run_intents(
        vec![super::view::RunIntent::SetEncaixe {
            id: deck.0,
            mode: patmos_core::Encaixe::Stretch,
        }],
        &mut Vec::new(),
        &ctx,
    );
    assert_eq!(
        app.deck_by_id(deck).expect("deck").fits,
        vec![patmos_core::Encaixe::Stretch; images.len()],
        "the row is always the whole deck, whatever is selected"
    );

    let mut actions = Vec::new();
    app.apply_run_intents(
        vec![
            super::view::RunIntent::SetDeckInterval {
                id: deck.0,
                interval_ms: Some(10_000),
            },
            super::view::RunIntent::ToggleDeckLoop(deck.0),
        ],
        &mut actions,
        &ctx,
    );
    app.apply_actions(actions, &ctx);
    let stored = app
        .items
        .iter()
        .find_map(|row| match row {
            patmos_library::RunItem::Deck(deck) => Some(deck),
            _ => None,
        })
        .expect("deck");
    assert_eq!(stored.interval_ms, Some(10_000));
    assert!(stored.looping);
}

#[test]
fn editing_a_song_from_the_roteiro_opens_the_version_the_item_uses() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    let song = super::lock_library(&app.library)
        .add_song(&patmos_core::Song::from_pasted(
            "Casa aberta",
            "O vento abre a porta\ne a casa fica em paz",
        ))
        .expect("song");
    let second = super::lock_library(&app.library)
        .create_version(
            song,
            "Curta",
            &patmos_core::Song::from_pasted("Casa aberta", "A casa fica em paz"),
        )
        .expect("version");
    let item = super::lock_library(&app.library)
        .add_item_version(app.event.id, song, Some(second))
        .expect("item");
    app.reload_lists().expect("lists");
    app.select_item(item);
    app.go_live(item, 0, &ctx);

    app.apply_run_intents(
        vec![super::view::RunIntent::EditSong(item.0)],
        &mut Vec::new(),
        &ctx,
    );
    assert_eq!(app.page, Some(super::view::Page::Song));
    let (_, shown, name) = app.song_page_version().expect("the song page");
    assert_eq!(shown, second, "the item's own version, not the first");
    assert_eq!(name, "Curta");

    app.apply_song_page_intents(
        vec![super::view::SongPageIntent::Text(
            "A casa fica em festa".into(),
        )],
        &ctx,
    );
    app.save_song_page(&ctx);
    app.close_page();
    app.sync_song_page(&ctx);
    assert_eq!(
        app.shown
            .as_ref()
            .map(|shown| shown.song.sections[0].lines[0].as_str()),
        Some("A casa fica em festa"),
        "the selected roteiro item reads the edited text"
    );
    assert_eq!(
        app.live_song
            .as_ref()
            .map(|song| song.sections[0].lines[0].as_str()),
        Some("A casa fica em festa"),
        "the live item follows the save"
    );

    let before = app.page;
    app.apply_run_intents(
        vec![super::view::RunIntent::EditSong(9_999)],
        &mut Vec::new(),
        &ctx,
    );
    assert_eq!(app.page, before, "a missing item does nothing");
}

/// A deck of two pictures, so the item menu can write one file or both. Both are set to
/// Ajustar, so a test sees every change of fit.
fn one_deck() -> (
    super::PatmosApp,
    patmos_library::ItemId,
    [patmos_library::MediaId; 2],
) {
    let temp = tempfile::tempdir().expect("temp dir");
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let mut ids = Vec::new();
    for (name, shade) in [("a.png", 20_u8), ("b.png", 90)] {
        let file = temp.path().join(name);
        image::RgbImage::from_pixel(2, 2, image::Rgb([shade, 2, 3]))
            .save(&file)
            .expect("png");
        let id = session.library.import_media(&file).expect("media");
        session.library.set_encaixe(id, "fit").expect("fit");
        ids.push(id);
    }
    let deck = session
        .library
        .add_deck_item(session.event.id, "Palavra", &ids)
        .expect("deck");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 680.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, deck, [ids[0], ids[1]])
}

/// A video run item in an in-memory library. Nothing here opens the real Patmos library.
fn one_video() -> (super::PatmosApp, patmos_library::ItemId) {
    // One folder per call: tests run in parallel and each removes its own.
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = temp.path().to_path_buf();
    let path = dir.join("clip.mp4");
    std::fs::write(&path, b"not-a-real-video").expect("video");
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let media = session.library.import_media(&path).expect("media");
    let item = session
        .library
        .add_video_item(session.event.id, media)
        .expect("video item");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    let _ = std::fs::remove_dir_all(&dir);
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 680.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, item)
}

pub(super) fn app_on(
    library: patmos_library::Library,
) -> (super::PatmosApp, Option<patmos_library::ItemId>) {
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let first = session.items.first().map(patmos_library::RunItem::id);
    session.summaries = session.library.summaries().expect("summaries");
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 720.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, first)
}

#[test]
fn a_data_directory_from_0_3_2_has_no_ui_keys_and_opens_with_the_defaults_and_no_notice() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let mut library = patmos_library::Library::open(&path).expect("library");
    library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let (mut app, _) = app_on(library);
    let read = |app: &super::PatmosApp, key: &str| {
        super::lock_library(&app.library)
            .setting(key)
            .expect("setting")
    };
    for key in [
        "ui_panel",
        "ui_live_monitor",
        "ui_strip",
        "ui_graph",
        "ui_open",
        "ui_floating",
        "ui_frozen",
    ] {
        assert_eq!(read(&app, key), None, "{key} is not there to begin with");
    }
    assert_eq!(app.notice, None, "nothing was lost, so nothing is said");
    let visibility = app.ui.state.visibility;
    assert!(visibility.panel && visibility.live_monitor && visibility.strip);
    assert!(!visibility.graph);
    assert!(!app.floating.is_open());
    assert!(app.ui.state.frozen.is_none());
    assert!(!super::shared::with_shared(&app.shared, |shared| shared.frozen));
    app.persist_ui();
    app.flush_writes();
    assert_eq!(
        read(&app, "ui_panel"),
        None,
        "reading the defaults writes nothing"
    );
}

#[test]
fn screen_state_is_written_in_the_frame_of_the_change_and_comes_back_after_a_restart() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let mut library = patmos_library::Library::open(&path).expect("library");
    library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let (mut app, _) = app_on(library);
    let song = super::lock_library(&app.library)
        .summaries()
        .expect("songs")[0]
        .id;
    let item = {
        let mut library = super::lock_library(&app.library);
        library.add_item(app.event.id, song).expect("item")
    };
    app.reload_items().expect("items");
    let read = |app: &super::PatmosApp, key: &str| {
        super::lock_library(&app.library)
            .setting(key)
            .expect("setting")
    };
    app.persist_ui();
    app.flush_writes();
    assert_eq!(
        read(&app, "ui_open"),
        None,
        "nothing changed, nothing written"
    );

    app.select_item(item);
    app.preview_row(1);
    app.toggle_flag(super::Flag::Panel);
    app.persist_ui();
    app.flush_writes();
    assert_eq!(read(&app, "ui_panel").as_deref(), Some("0"));
    assert!(read(&app, "ui_open").expect("open").contains("\"slide\":1"));
    assert_eq!(
        app.ui.save(&mut super::lock_library(&app.library)).unwrap(),
        0,
        "a second pass in the same state writes nothing"
    );
    drop(app);

    let library = patmos_library::Library::open(&path).expect("reopen");
    let (restarted, _) = app_on(library);
    assert_eq!(
        restarted.selection,
        Some(crate::session::Selection::Item(item))
    );
    assert_eq!(
        restarted.preview.as_ref().and_then(|slide| slide.row),
        Some(1)
    );
    assert!(!restarted.ui.state.visibility.panel);
    drop(restarted);
}

#[test]
fn a_floating_panel_blocks_commands_in_both_windows_until_it_closes() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let blocked = |app: &super::PatmosApp| app.commands_blocked(false, false);
    assert!(!blocked(&app), "nothing open: command keys work");

    // A topic is a page in the middle column: the keys keep working under it.
    app.floating.open_topic(super::view::Topic::Songs);
    assert!(!blocked(&app), "a topic page leaves the command keys alone");
    app.floating.open_sheet(super::view::Sheet::Fundo);
    assert!(blocked(&app), "the operator window refuses command keys");
    // The output window reads `keys_blocked`. It follows the panel in the frame that opens it.
    super::with_shared(&app.shared, |shared| {
        shared.keys_blocked = app.commands_blocked(false, false);
    });
    assert!(super::with_shared(&app.shared, |shared| shared.keys_blocked));

    assert!(app.floating.close_top());
    assert!(!blocked(&app), "closed: command keys work again");
    super::with_shared(&app.shared, |shared| {
        shared.keys_blocked = app.commands_blocked(false, false);
    });
    assert!(!super::with_shared(&app.shared, |shared| shared.keys_blocked));
    assert!(
        app.commands_blocked(true, false) && app.commands_blocked(false, true),
        "a text field and a popup still block"
    );
}

fn escape() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: Some(egui::Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The expand button of Fundos, in a window low enough to start with the strip folded.
fn expand_fundos(app: &mut super::PatmosApp) {
    app.ui.follow_height(680.0);
    assert!(!app.ui.state.visibility.fundos);
    app.apply_background_intents(
        vec![super::view::BackgroundsIntent::ToggleExpand],
        &mut Vec::new(),
        &egui::Context::default(),
    );
    assert!(app.bg_expanded);
}

fn press_escape(app: &mut super::PatmosApp) -> Vec<egui::Event> {
    press(app, vec![escape()])
}

fn press(app: &mut super::PatmosApp, events: Vec<egui::Event>) -> Vec<egui::Event> {
    let ctx = egui::Context::default();
    let mut left = Vec::new();
    ctx.run_ui(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            app.close_floating_on_escape(ui);
            left = ui.input(|input| input.events.clone());
        },
    )
    .drop_without_applying_deltas();
    left
}

#[test]
fn escape_closes_only_the_top_floating_panel_and_is_eaten() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    app.floating.open_topic(super::view::Topic::Media);
    app.floating.open_sheet(super::view::Sheet::Fundo);

    press_escape(&mut app);
    assert_eq!(app.floating.sheet(), None);
    assert_eq!(
        app.floating.topic(),
        Some(super::view::Topic::Media),
        "only the sheet closed"
    );
    press_escape(&mut app);
    assert!(!app.floating.is_open());
    let left = press_escape(&mut app);
    assert!(
        left.iter().any(|event| matches!(
            event,
            egui::Event::Key {
                key: egui::Key::Escape,
                ..
            }
        )),
        "with nothing open the key is not taken"
    );
}

#[test]
fn escape_ends_the_choice_of_a_songs_background_and_nothing_else() {
    let (mut app, item, _) = two_songs();
    let ctx = egui::Context::default();
    app.choose_song_background(item, &ctx);
    app.bg_expanded = true;
    let left = press_escape(&mut app);
    assert!(left.is_empty(), "the key is eaten");
    assert_eq!(app.bg_choosing, None);
    assert!(app.bg_expanded, "the strip closes with the next one");
    press_escape(&mut app);
    assert!(!app.bg_expanded);
}

#[test]
fn escape_closes_the_colour_picker_and_the_export_card_before_the_sheet() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    app.backdrop.new_background();
    app.open_fundo_sheet();
    app.backdrop
        .set_editor_tab(crate::backdrop::EditorTab::Cores);
    app.backdrop.ask_other(crate::backdrop::Slot::Light);
    assert!(app.backdrop.picker().is_some());

    let left = press_escape(&mut app);
    app.sync_fundo_sheet();
    assert!(left.is_empty(), "the key is eaten");
    assert!(app.backdrop.picker().is_none(), "the picker closed");
    assert_eq!(app.floating.sheet(), Some(super::view::Sheet::Fundo));
    assert!(app.backdrop.editing(), "the draft is kept");

    assert!(app.backdrop.arm_export(None));
    press_escape(&mut app);
    app.sync_fundo_sheet();
    assert!(!app.backdrop.export_card(), "the card closed");
    assert_eq!(app.floating.sheet(), Some(super::view::Sheet::Fundo));
    assert!(app.backdrop.editing());

    // The card stays up when the sheet closes under it, and Esc still reaches it.
    assert!(app.backdrop.arm_export(None));
    app.floating.close_sheet();
    app.sync_fundo_sheet();
    app.bg_expanded = true;
    press_escape(&mut app);
    assert!(!app.backdrop.export_card());
    assert!(app.bg_expanded, "only the card closed");
}

#[test]
fn escape_closes_the_page_after_the_panels_and_leaves_a_text_field_first() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    // A topic is a page too: the sheet over it goes first, then the topic.
    app.floating.open_topic(super::view::Topic::Settings);
    app.floating.open_sheet(super::view::Sheet::Fundo);
    let left = press_escape(&mut app);
    assert_eq!(
        app.floating.sheet(),
        None,
        "the sheet over the page goes first"
    );
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Settings));
    assert!(left.is_empty(), "the key is eaten");
    press_escape(&mut app);
    assert_eq!(app.floating.topic(), None, "then the topic page closes");

    app.open_page(super::view::Page::Song);
    let left = press_escape(&mut app);
    assert_eq!(app.page, None, "then the page closes");
    assert!(left.is_empty(), "the key is eaten");

    // A field of the page is no layer. It gets one frame to hand over what was typed, and the
    // page leaves on the next, with no second press.
    app.open_page(super::view::Page::Song);
    app.field_before = Some(super::TextField::Panel);
    let left = press_escape(&mut app);
    assert!(left.is_empty(), "the key is eaten");
    assert_eq!(app.page, Some(super::view::Page::Song));
    app.field_before = None;
    press(&mut app, Vec::new());
    assert_eq!(app.page, None);

    // A field outside the page (a section's name) takes the key itself.
    app.open_page(super::view::Page::Song);
    app.field_before = Some(super::TextField::Inline);
    let left = press_escape(&mut app);
    assert_eq!(app.page, Some(super::view::Page::Song));
    assert_eq!(left.len(), 1, "the key is left for the field");
}

fn run_keys(app: &mut super::PatmosApp, events: Vec<egui::Event>) {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    let mut events = events;
    if let Some(egui::Event::Key { modifiers, .. }) = events.first() {
        events.insert(0, egui::Event::ModifiersChanged(*modifiers));
    }
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        },
        |ui| {
            // Same key path as `App::ui`, which a headless test cannot call without a Frame.
            app.close_floating_on_escape(ui);
            if super::keys::take_black(ui) {
                super::keys::apply_command(
                    &app.shared,
                    patmos_core::Command::ToggleBlack,
                    ui.ctx(),
                    app.output_id,
                );
            }
            let text_focused = ui.ctx().text_edit_focused();
            let popup = super::something_on_top(ui.ctx());
            let modal = app.modal_open();
            let recording_open = app.recording.is_some();
            let free = !app.commands_blocked(false, popup);
            if free {
                let slide_keys = super::keys::take_slide_keys(ui, false);
                if super::recording::output_accepts_commands(
                    recording_open,
                    false,
                    app.output_on_air(),
                ) {
                    for command in slide_keys {
                        super::keys::apply_command(&app.shared, command, ui.ctx(), app.output_id);
                    }
                }
            }
            if !text_focused {
                let actions = super::keys::take_commands(ui, !modal && !popup, false);
                let blocked = app.commands_blocked(text_focused, popup);
                let accept = super::recording::output_accepts_commands(
                    recording_open,
                    blocked,
                    app.output_on_air(),
                );
                for action in actions {
                    match action {
                        super::keys::KeyAction::Command(command) if accept => {
                            super::keys::apply_command(
                                &app.shared,
                                command,
                                ui.ctx(),
                                app.output_id,
                            );
                        }
                        super::keys::KeyAction::Reset if !blocked && !recording_open => {
                            app.reset_presentation(ui.ctx());
                        }
                        _ => {}
                    }
                }
            }
            let reset_from_output = super::shared::with_shared(&app.shared, |shared| {
                std::mem::take(&mut shared.reset_show)
            });
            if reset_from_output {
                app.reset_presentation(ui.ctx());
            }
            app.new_frame(ui, None, None);
        },
    )
    .drop_without_applying_deltas();
}

pub(in crate::app) fn song_app() -> super::PatmosApp {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, item) = app_on(library);
    if app.items.is_empty() {
        let song = super::lock_library(&app.library)
            .summaries()
            .ok()
            .and_then(|songs| songs.first().map(|song| song.id));
        if song.is_none() {
            let mut library = super::lock_library(&app.library);
            library
                .add_song(&crate::operator::sample_song())
                .expect("song");
        }
        let id = super::lock_library(&app.library)
            .summaries()
            .expect("songs")[0]
            .id;
        let item = super::lock_library(&app.library)
            .add_item(app.event.id, id)
            .expect("item");
        app.reload_items().expect("items");
        app.select_item(item);
    } else if let Some(item) = item {
        app.select_item(item);
    }
    app
}

pub(in crate::app) fn live_position(app: &super::PatmosApp) -> Option<patmos_core::Position> {
    super::shared::with_shared(&app.shared, |shared| {
        shared.live.as_ref().map(|live| live.position())
    })
}

fn output_black(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| {
        shared.live.as_ref().is_some_and(|live| live.clear().black)
    })
}

#[test]
fn escape_collapses_expanded_fundos_after_a_dialog_a_menu_and_a_text_field() {
    let mut app = song_app();
    app.bg_expanded = true;
    app.field_before = Some(super::TextField::Inline);
    let left = press_escape(&mut app);
    assert!(app.bg_expanded, "Esc leaves the field first");
    assert_eq!(left.len(), 1, "the key is left for the field");
    app.field_before = None;
    press_escape(&mut app);
    assert!(!app.bg_expanded, "then Esc collapses");

    app.bg_expanded = true;
    app.pending_delete_media = Some(patmos_library::MediaId(1));
    press_escape(&mut app);
    assert!(app.bg_expanded, "a dialog takes Esc first");
    app.pending_delete_media = None;
    press_escape(&mut app);
    assert!(!app.bg_expanded);

    expand_fundos(&mut app);
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    let frame = |app: &mut super::PatmosApp, events: Vec<egui::Event>| {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                app.close_floating_on_escape(ui);
                app.new_frame(ui, None, None);
            },
        )
        .drop_without_applying_deltas();
    };
    frame(&mut app, Vec::new());
    frame(&mut app, Vec::new());
    // The playlist is on the second line of the expanded header, right of the filters.
    let playlist = egui::pos2(735.0, 98.0);
    let press = |pressed| egui::Event::PointerButton {
        pos: playlist,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&mut app, vec![egui::Event::PointerMoved(playlist)]);
    frame(&mut app, vec![press(true)]);
    frame(&mut app, vec![press(false)]);
    frame(&mut app, Vec::new());
    assert!(egui::Popup::is_any_open(&ctx), "the playlist menu is open");
    frame(&mut app, vec![escape()]);
    assert!(app.bg_expanded, "a menu takes Esc first");
    frame(&mut app, vec![escape()]);
    assert!(!app.bg_expanded);
}

#[test]
fn alt_arrows_and_f3_still_work_while_fundos_is_expanded() {
    let mut app = song_app();
    let ctx = egui::Context::default();
    let item = app.selection_item().expect("selected item");
    app.go_live(item, 0, &ctx);
    app.bg_expanded = true;
    let before = live_position(&app);
    run_keys(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        }],
    );
    assert_ne!(
        live_position(&app),
        before,
        "Alt+↓ still moves the live song"
    );
    assert!(app.bg_expanded, "moving the song does not collapse");
    run_keys(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::F3,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(output_black(&app), "F3 still blacks out");
    assert!(app.bg_expanded);
}

#[test]
fn escape_asks_before_a_song_draft_is_lost_and_closes_a_clean_one() {
    use super::song_detail::EditorRequest;
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.ask_editor(EditorRequest::NewSong);
    press_escape(&mut app);
    assert_eq!(app.page, None, "nothing typed closes at once");

    app.ask_editor(EditorRequest::NewSong);
    app.apply_new_song_intents(vec![super::view::NewSongIntent::Text("Paz".into())], &ctx);
    press_escape(&mut app);
    assert_eq!(app.page, Some(super::view::Page::NewSong));
    assert!(app.new_song_data().expect("page").state().confirm_discard);
    press_escape(&mut app);
    assert_eq!(
        app.page,
        Some(super::view::Page::NewSong),
        "the second Esc answers keep editing"
    );
    assert!(!app.new_song_data().expect("page").state().confirm_discard);
}

#[test]
fn escape_leaves_the_panel_to_a_dialog() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    app.floating.open_topic(super::view::Topic::Songs);
    app.import_open = true;
    press_escape(&mut app);
    assert!(app.floating.is_open(), "the dialog takes Esc first");
}

#[test]
fn open_panels_are_written_and_come_back_after_a_restart() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let library = patmos_library::Library::open(&path).expect("library");
    let (mut app, _) = app_on(library);
    app.floating.open_topic(super::view::Topic::Slides);
    app.floating.open_sheet(super::view::Sheet::Fundo);
    app.persist_ui();
    app.flush_writes();
    drop(app);

    let library = patmos_library::Library::open(&path).expect("reopen");
    let (restarted, _) = app_on(library);
    assert_eq!(restarted.floating.topic(), Some(super::view::Topic::Slides));
    assert_eq!(restarted.floating.sheet(), Some(super::view::Sheet::Fundo));
}

// The media viewer ----------------------------------------------------------------

fn stored_video_volume(app: &super::PatmosApp, item: patmos_library::ItemId) -> u8 {
    let rows = super::lock_library(&app.library)
        .run_order(app.event.id)
        .expect("run order");
    rows.into_iter()
        .find_map(|row| match row {
            patmos_library::RunItem::Video(video) if video.id == item => Some(video.volume),
            _ => None,
        })
        .expect("the video row")
}

#[test]
fn a_videos_own_volume_scales_the_level_and_is_written_once_the_pointer_is_up() {
    let (mut app, item) = one_video();
    assert!((app.video_level(item) - 1.0).abs() < f32::EPSILON);
    app.set_item_video_volume(item, 40);
    assert!((app.video_level(item) - 0.4).abs() < 1e-6);
    assert_eq!(
        stored_video_volume(&app, item),
        100,
        "a drag does not write every frame"
    );
    app.flush_video_volume(true);
    assert_eq!(stored_video_volume(&app, item), 100);
    app.flush_video_volume(false);
    assert_eq!(stored_video_volume(&app, item), 40);

    // The global volume and mute still apply on top (K4).
    app.set_sound_volume(50);
    assert!((app.video_level(item) - 0.2).abs() < 1e-6);
    app.set_sound_muted(true);
    assert!(app.video_level(item).abs() < f32::EPSILON);
    app.set_sound_muted(false);
    // More than 100 is kept at 100, and the same value writes nothing.
    app.set_item_video_volume(item, 250);
    app.flush_video_volume(false);
    assert_eq!(stored_video_volume(&app, item), 100);
}

#[test]
fn the_viewer_intents_reach_the_same_paths_as_the_old_video_bar() {
    use super::view::{VideoIntent, ViewerIntent};
    let (mut app, item) = one_video();
    app.select_item(item);
    let mut actions = Vec::new();
    let seeking = app.apply_viewer_intents(
        vec![
            ViewerIntent::Video(VideoIntent::GoLive(item)),
            ViewerIntent::Video(VideoIntent::PlayPause),
            ViewerIntent::Video(VideoIntent::Restart),
            ViewerIntent::Video(VideoIntent::End {
                item,
                end: patmos_library::VideoEnd::Loop,
            }),
            ViewerIntent::Video(VideoIntent::Volume {
                item,
                fraction: 0.25,
            }),
        ],
        None,
        &mut actions,
        &egui::Context::default(),
    );
    assert!(!seeking);
    assert!(matches!(actions[0], Action::SendVideoLive(id) if id == item));
    assert!(matches!(
        actions[1],
        Action::Video(super::live::VideoCommand::PlayPause)
    ));
    assert!(matches!(
        actions[2],
        Action::Video(super::live::VideoCommand::Restart)
    ));
    assert!(matches!(
        actions[3],
        Action::SetVideoEnd {
            end: patmos_library::VideoEnd::Loop,
            ..
        }
    ));
    assert_eq!(actions.len(), 4);
    assert_eq!(app.video_item(item).expect("video").volume, 25);
}

/// A deck of two small pictures and a lone image, in a library file so a restart can reopen it.
fn viewer_library(path: &Path) -> (patmos_library::ItemId, patmos_library::ItemId) {
    let mut library = patmos_library::Library::open(path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let dir = path.parent().expect("dir");
    let mut ids = Vec::new();
    for (name, shade) in [("a.png", 20u8), ("b.png", 90u8)] {
        let file = dir.join(name);
        image::RgbImage::from_pixel(32, 18, image::Rgb([shade, 40, 80]))
            .save(&file)
            .expect("png");
        ids.push(library.import_media(&file).expect("media"));
    }
    let deck = library
        .add_deck_item(session.event.id, "Palavra", &ids)
        .expect("deck");
    let image = library
        .add_image_item(session.event.id, ids[0])
        .expect("image");
    (deck, image)
}

#[test]
fn clicking_a_selected_image_follows_the_preview_mode_like_a_deck_row() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (_, image) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();

    // Preview off: one click puts it live.
    app.select_item(image);
    app.preview_mode = false;
    app.activate_row(0, false, &ctx);
    assert_eq!(app.live, Some(image));

    // Preview on: a click previews that image (and paints it), a double click puts it live.
    app.live = None;
    app.preview_mode = true;
    app.preview = None;
    app.select_item(image);
    app.activate_row(0, false, &ctx);
    assert_eq!(app.live, None);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert!(!app.deck_image_ids().is_empty());
    app.activate_row(0, true, &ctx);
    assert_eq!(app.live, Some(image));
}

#[test]
fn each_media_kind_opens_in_the_viewer_with_what_it_needs() {
    use super::view::{ViewerContent, ViewerState};
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, image) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);

    app.select_item(deck);
    assert_eq!(app.centre_open(), super::view::OpenItem::Deck);
    let data = app.viewer_data(None, None).expect("deck viewer");
    let cards = data.cards();
    assert_eq!(cards.len(), 2);
    assert!(cards.iter().all(|card| !card.live && !card.previewed));
    let ViewerState { name, content, .. } = data.state(&cards);
    assert_eq!(name, "Palavra");
    match content {
        ViewerContent::Deck(deck) => {
            assert_eq!(deck.cards.len(), 2);
            assert_eq!(deck.zoom, super::ui_state::DEFAULT_DECK_ZOOM);
            assert!(!deck.looping);
        }
        _ => panic!("a deck opens as a grid"),
    }

    app.select_item(image);
    assert_eq!(app.centre_open(), super::view::OpenItem::Image);
    let data = app.viewer_data(None, None).expect("image viewer");
    let cards = data.cards();
    assert!(matches!(
        data.state(&cards).content,
        ViewerContent::Image { .. }
    ));
    assert!(cards.is_empty());

    // A song and nothing selected have no viewer.
    app.selection = None;
    assert!(app.viewer_data(None, None).is_none());
}

#[test]
fn a_video_opens_in_the_viewer_and_the_deck_actions_are_the_old_ones() {
    use super::view::{ViewerContent, ViewerIntent};
    let (mut app, item) = one_video();
    app.select_item(item);
    assert_eq!(app.centre_open(), super::view::OpenItem::Video);
    let controls = app.video_controls().expect("controls");
    assert_eq!(controls.volume, 100);
    let state = super::view::VideoState {
        target: Some(super::view::VideoTarget {
            item,
            live: false,
            paused: true,
            ready: false,
            position_ms: 0,
            duration_ms: 0,
            end: controls.end,
            volume: controls.volume,
        }),
        busy: super::view::Busy::None,
        recording: false,
    };
    let data = app.viewer_data(Some(state), None).expect("video viewer");
    let cards = data.cards();
    assert!(matches!(
        data.state(&cards).content,
        ViewerContent::Video { frame: false, .. }
    ));

    let deck = patmos_library::ItemId(7);
    let mut actions = Vec::new();
    app.apply_viewer_intents(
        vec![
            ViewerIntent::RenameDeck(deck.0),
            ViewerIntent::SetInterval {
                id: deck.0,
                interval_ms: Some(8_000),
            },
            ViewerIntent::PromptInterval(deck.0),
            ViewerIntent::ToggleLoop(deck.0),
            ViewerIntent::Remove {
                id: deck.0,
                index: 1,
            },
            ViewerIntent::Reorder {
                id: deck.0,
                from: 0,
                to: 2,
            },
        ],
        None,
        &mut actions,
        &egui::Context::default(),
    );
    assert!(matches!(actions[0], Action::RenameDeck(id) if id == deck));
    assert!(matches!(
        actions[1],
        Action::SetDeckInterval { item, interval_ms: Some(8_000) } if item == deck
    ));
    assert!(matches!(actions[2], Action::PromptDeckInterval(id) if id == deck));
    assert!(matches!(actions[3], Action::ToggleDeckLoop(id) if id == deck));
    assert!(matches!(
        actions[4],
        Action::RemoveDeckImage { item, index: 1 } if item == deck
    ));
    assert!(matches!(
        actions[5],
        Action::ReorderDeck { item, from: 0, to: 2 } if item == deck
    ));
}

#[test]
fn the_deck_zoom_is_written_at_once_and_comes_back_after_a_restart() {
    use super::view::ViewerIntent;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let library = patmos_library::Library::open(&path).expect("library");
    let (mut app, _) = app_on(library);
    let mut actions = Vec::new();
    app.apply_viewer_intents(
        vec![ViewerIntent::Zoom(360)],
        None,
        &mut actions,
        &egui::Context::default(),
    );
    assert!(actions.is_empty());
    app.persist_ui();
    app.flush_writes();
    let stored = super::lock_library(&app.library)
        .setting("ui_deck_zoom")
        .expect("setting");
    assert_eq!(stored.as_deref(), Some("360"));
    drop(app);

    let library = patmos_library::Library::open(&path).expect("reopen");
    let (restarted, _) = app_on(library);
    assert_eq!(restarted.ui.state.deck_zoom, 360);
}

#[test]
fn a_deck_slide_on_air_and_the_previewed_one_are_marked_on_their_cards() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    app.select_item(deck);
    app.preview_mode = true;
    app.preview_row(1);
    let data = app.viewer_data(None, None).expect("deck viewer");
    let cards = data.cards();
    assert!(!cards[0].previewed && cards[1].previewed);
    assert!(cards.iter().all(|card| !card.live), "nothing is on air");
    app.live = Some(deck);
    let data = app
        .viewer_data(None, Some(patmos_core::Position::Row(0)))
        .expect("deck viewer");
    let cards = data.cards();
    assert!(cards[0].live && !cards[1].live);
}

fn deck_position(app: &super::PatmosApp) -> Option<patmos_core::Position> {
    super::with_shared(&app.shared, |shared| match &shared.live {
        Some(super::live::Live::Deck(deck)) => Some(deck.position()),
        _ => None,
    })
}

fn apply_deck(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    intents: Vec<super::view::ViewerIntent>,
) {
    let mut actions = Vec::new();
    app.apply_viewer_intents(intents, None, &mut actions, ctx);
    app.apply_actions(actions, ctx);
}

#[test]
fn a_deck_click_selects_when_the_switch_is_off_and_goes_live_when_it_is_on() {
    use super::view::ViewerIntent;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(deck);
    app.preview_mode = true;
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 1,
            double: false,
        }],
    );
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(1));
    assert!(
        deck_position(&app).is_none(),
        "a click with the switch off selects"
    );
    app.preview_mode = false;
    app.preview = None;
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 1,
            double: false,
        }],
    );
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(1)));
    let mut again = Vec::new();
    app.apply_viewer_intents(
        vec![ViewerIntent::Slide {
            index: 1,
            double: true,
        }],
        None,
        &mut again,
        &ctx,
    );
    assert!(
        again.is_empty(),
        "that card is live and the switch is on, so the double click does nothing"
    );
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(1)));
}

#[test]
fn a_plain_click_replaces_the_file_selection_and_going_on_air_does_too() {
    use super::view::ViewerIntent;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(deck);
    let images = app
        .items
        .iter()
        .find_map(|item| match item {
            patmos_library::RunItem::Deck(found) if found.id == deck => Some(found.images.clone()),
            _ => None,
        })
        .expect("deck images");
    assert!(images.len() >= 2);
    let toggle = |index| ViewerIntent::Pick {
        index,
        gesture: patmos_core::Gesture::Toggle(index),
    };
    app.preview_mode = true;
    apply_deck(&mut app, &ctx, vec![toggle(0), toggle(1)]);
    assert_eq!(app.media_pick.ids, images);
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 0,
            double: false,
        }],
    );
    assert_eq!(
        app.media_pick.ids,
        [images[0]],
        "a plain click clears the Ctrl/Cmd set"
    );
    assert!(deck_position(&app).is_none());
    apply_deck(&mut app, &ctx, vec![toggle(1)]);
    assert_eq!(app.media_pick.ids, images);
    app.preview_mode = false;
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 1,
            double: false,
        }],
    );
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(1)));
    assert_eq!(
        app.media_pick.ids,
        [images[1]],
        "going on air replaces the file that stayed blue"
    );
    let data = app
        .viewer_data(None, Some(patmos_core::Position::Row(1)))
        .expect("deck viewer");
    let cards = data.cards();
    assert!(cards[1].live && cards[1].selected);
    assert_eq!(cards.iter().filter(|card| card.selected).count(), 1);
}

#[test]
fn a_go_live_click_while_recording_leaves_the_selection_and_the_preview() {
    use super::view::ViewerIntent;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    let song = super::lock_library(&app.library)
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let song_item = super::lock_library(&app.library)
        .add_item(app.event.id, song)
        .expect("song item");
    app.reload_items().expect("items");
    app.select_item(song_item);
    app.open_recording();
    assert!(app.recording.is_some());
    app.select_item(deck);
    let images = app
        .items
        .iter()
        .find_map(|item| match item {
            patmos_library::RunItem::Deck(found) if found.id == deck => Some(found.images.clone()),
            _ => None,
        })
        .expect("deck images");
    let toggle = |index| ViewerIntent::Pick {
        index,
        gesture: patmos_core::Gesture::Toggle(index),
    };
    apply_deck(&mut app, &ctx, vec![toggle(0), toggle(1)]);
    app.preview_mode = false;
    app.preview_row(0);
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 1,
            double: false,
        }],
    );
    assert_eq!(app.media_pick.ids, images);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert!(deck_position(&app).is_none());
}

#[test]
fn enter_on_a_deck_picks_the_card_after_the_live_one_and_a_selected_card_goes_live() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(deck);
    app.preview_mode = true;
    app.preview = None;
    app.enter_on_deck(&ctx);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert!(deck_position(&app).is_none());
    app.go_live(deck, 0, &ctx);
    app.preview = None;
    app.enter_on_deck(&ctx);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(1));
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(0)));
    app.go_live(deck, 1, &ctx);
    app.preview = None;
    app.enter_on_deck(&ctx);
    assert_eq!(
        app.preview.as_ref().and_then(|slide| slide.row),
        Some(0),
        "the last card wraps to the first"
    );
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(1)));
    app.enter_on_deck(&ctx);
    assert_eq!(
        deck_position(&app),
        Some(patmos_core::Position::Row(0)),
        "enter on the selected card goes live"
    );
    app.enter_on_deck(&ctx);
    assert_eq!(
        deck_position(&app),
        Some(patmos_core::Position::Row(0)),
        "enter on the live card, with the switch off, stays"
    );
}

#[test]
fn enter_on_a_deck_with_the_switch_on_selects_and_the_next_enter_goes_live() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (deck, _) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(deck);
    app.preview_mode = false;
    app.preview = None;
    app.enter_on_deck(&ctx);
    assert!(deck_position(&app).is_none());
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    app.enter_on_deck(&ctx);
    assert_eq!(deck_position(&app), Some(patmos_core::Position::Row(0)));
}

#[test]
fn an_image_card_goes_through_on_air_and_a_recording_blocks_going_live() {
    use super::view::ViewerIntent;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (_, image) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(image);
    app.preview_mode = true;
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 0,
            double: false,
        }],
    );
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert_eq!(app.live, None, "a click with the switch off selects");
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 0,
            double: true,
        }],
    );
    assert_eq!(app.live, Some(image), "a double click goes on air");
    app.live = None;
    app.preview_mode = false;
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 0,
            double: false,
        }],
    );
    assert_eq!(
        app.live,
        Some(image),
        "a click with the switch on goes on air"
    );
    let mut again = Vec::new();
    app.apply_viewer_intents(
        vec![ViewerIntent::Slide {
            index: 0,
            double: true,
        }],
        None,
        &mut again,
        &ctx,
    );
    assert!(
        again.is_empty(),
        "that card is live and the switch is on, so the double click does nothing"
    );

    let song = super::lock_library(&app.library)
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let song_item = super::lock_library(&app.library)
        .add_item(app.event.id, song)
        .expect("song item");
    app.reload_items().expect("items");
    app.select_item(song_item);
    app.open_recording();
    assert!(app.recording.is_some());
    app.select_item(image);
    app.live = None;
    app.preview_mode = true;
    app.preview_row(0);
    apply_deck(
        &mut app,
        &ctx,
        vec![ViewerIntent::Slide {
            index: 0,
            double: true,
        }],
    );
    assert_eq!(app.live, None);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
}

#[test]
fn a_video_card_goes_on_air_from_the_start_and_enter_selects_first() {
    use super::view::ViewerIntent;
    let (mut app, item) = one_video();
    let ctx = egui::Context::default();
    app.select_item(item);
    app.preview_mode = true;
    app.preview = None;
    let mut actions = Vec::new();
    app.apply_viewer_intents(
        vec![ViewerIntent::Slide {
            index: 0,
            double: false,
        }],
        None,
        &mut actions,
        &ctx,
    );
    assert!(actions.is_empty(), "{}", actions.len());
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert_eq!(app.notice, None);
    app.apply_viewer_intents(
        vec![ViewerIntent::Slide {
            index: 0,
            double: true,
        }],
        None,
        &mut actions,
        &ctx,
    );
    assert!(matches!(actions.as_slice(), [Action::SendVideoLive(id)] if *id == item));
    app.preview = None;
    app.preview_mode = false;
    actions.clear();
    app.apply_viewer_intents(
        vec![ViewerIntent::Slide {
            index: 0,
            double: false,
        }],
        None,
        &mut actions,
        &ctx,
    );
    assert!(matches!(actions.as_slice(), [Action::SendVideoLive(id)] if *id == item));

    app.preview_mode = true;
    app.preview = None;
    app.notice.clear();
    assert_eq!(app.live, None);
    app.enter_on_card(&ctx);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    assert_eq!(app.live, None, "the first enter only selects");
    app.enter_on_card(&ctx);
    assert_eq!(
        app.live,
        Some(item),
        "the second enter puts the video on air from the start"
    );
}

#[test]
fn enter_on_an_image_and_an_announcement_follows_on_air() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (_, image) = viewer_library(&path);
    let library = patmos_library::Library::open(&path).expect("reopen");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    app.select_item(image);
    app.preview_mode = false;
    app.preview = None;
    app.enter_on_card(&ctx);
    assert_eq!(app.live, None);
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    app.enter_on_card(&ctx);
    assert_eq!(app.live, Some(image));

    let (id, row) = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Carro").expect("announcement");
        library
            .update_announcement(id, "Carro", "Farol")
            .expect("text");
        let row = library
            .add_announcement_item(app.event.id, id)
            .expect("row");
        (id, row)
    };
    app.reload_announcements();
    app.reload_items().expect("items");
    app.select_item(row);
    app.preview_mode = true;
    app.preview = None;
    app.enter_on_card(&ctx);
    assert!(super::with_shared(&app.shared, |shared| shared
        .on_air
        .is_empty()));
    assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
    app.enter_on_card(&ctx);
    assert!(super::with_shared(&app.shared, |shared| shared
        .on_air
        .contains_announcement(id)));
    app.stop_announcements(&ctx);
    assert!(super::with_shared(&app.shared, |shared| shared
        .on_air
        .is_empty()));
}

/// A library file with a song, a deck and a video (its clip in the same folder).
fn restore_library(
    path: &Path,
) -> (
    patmos_library::ItemId,
    patmos_library::ItemId,
    patmos_library::ItemId,
) {
    let (deck, _) = viewer_library(path);
    let mut library = patmos_library::Library::open(path).expect("library");
    let clip = path.parent().expect("dir").join("clip.mp4");
    std::fs::write(&clip, b"not-a-real-video").expect("video");
    let media = library.import_media(&clip).expect("media");
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let event = library.events().expect("events")[0].id;
    let song_item = library.add_item(event, song).expect("song item");
    let video = library.add_video_item(event, media).expect("video item");
    (song_item, deck, video)
}

fn restart(path: &Path) -> super::PatmosApp {
    let library = patmos_library::Library::open(path).expect("reopen");
    app_on(library).0
}

fn set_setting(path: &Path, key: &str, value: &str) {
    let mut library = patmos_library::Library::open(path).expect("reopen");
    library.set_setting(key, value).expect("setting");
}

#[test]
fn a_restart_brings_back_the_open_song_deck_sheet_and_draft_and_leaves_a_video_closed() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (song, deck, video) = restore_library(&path);
    for (item, slide) in [(song, Some(1)), (deck, Some(1))] {
        let mut app = restart(&path);
        app.select_item(item);
        if let Some(row) = slide {
            app.preview_row(row);
        }
        app.persist_ui();
        app.flush_writes();
        drop(app);
        let restarted = restart(&path);
        assert_eq!(
            restarted.selection,
            Some(crate::session::Selection::Item(item))
        );
        assert_eq!(
            restarted.preview.as_ref().and_then(|slide| slide.row),
            slide
        );
        assert_eq!(restarted.notice, None, "nothing was lost, nothing is said");
    }
    let mut app = restart(&path);
    app.select_item(video);
    app.persist_ui();
    app.flush_writes();
    drop(app);
    let restarted = restart(&path);
    assert_eq!(restarted.selection, None, "a video does not come back");
    assert_eq!(restarted.notice, None);
    drop(restarted);

    let mut app = restart(&path);
    let announcement = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Aviso").expect("announcement");
        library
            .update_announcement(id, "Aviso", "texto")
            .expect("text");
        id
    };
    app.reload_announcements();
    app.floating = super::view::Floating::from_names(None, Some("announcements"));
    assert_eq!(
        app.floating.topic(),
        Some(super::view::Topic::Announcements)
    );
    let ctx = egui::Context::default();
    app.apply_announce_intents(
        vec![
            super::view::AnnounceIntent::Select(announcement),
            super::view::AnnounceIntent::Name("Aviso 2".to_owned()),
            super::view::AnnounceIntent::Text("outro texto".to_owned()),
        ],
        &ctx,
    );
    assert!(app.announce.dirty());
    app.persist_ui();
    app.flush_writes();
    drop(app);
    let restarted = restart(&path);
    assert_eq!(restarted.floating.names().0, Some("announcements"));
    assert!(restarted.announce.dirty());
    assert_eq!(restarted.announce.name(), "Aviso 2");
    assert_eq!(restarted.notice, None);
}

#[test]
fn an_open_item_that_cannot_come_back_gives_its_recovery_notice() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let (song, _, video) = restore_library(&path);
    let tr = crate::i18n::Tr::new("pt-BR");

    // The run-order item is gone.
    set_setting(
        &path,
        "ui_open",
        &format!(
            "{{\"kind\":\"item\",\"id\":{},\"slide\":null}}",
            song.0 + 1000
        ),
    );
    assert_eq!(restart(&path).notice, Some(tr.t("recovery-open-gone")));

    // The library song is gone.
    set_setting(
        &path,
        "ui_open",
        "{\"kind\":\"song\",\"id\":9999,\"slide\":null}",
    );
    assert_eq!(restart(&path).notice, Some(tr.t("recovery-open-gone")));

    // The slide is past the end.
    set_setting(
        &path,
        "ui_open",
        &format!("{{\"kind\":\"item\",\"id\":{},\"slide\":999}}", song.0),
    );
    let past = restart(&path);
    assert_eq!(past.notice, Some(tr.t("recovery-slide-gone")));
    assert_eq!(past.selection, Some(crate::session::Selection::Item(song)));
    drop(past);

    // The video file was deleted from the disk.
    set_setting(
        &path,
        "ui_open",
        &format!("{{\"kind\":\"item\",\"id\":{},\"slide\":null}}", video.0),
    );
    let library = patmos_library::Library::open(&path).expect("reopen");
    let files: Vec<_> = library
        .media()
        .expect("media")
        .into_iter()
        .filter(|media| media.path.extension().is_some_and(|ext| ext == "mp4"))
        .collect();
    assert_eq!(files.len(), 1);
    std::fs::remove_file(&files[0].path).expect("remove clip");
    drop(library);
    let restarted = restart(&path);
    assert_eq!(restarted.notice, None, "a missing video starts fresh");
    assert_eq!(restarted.selection, None);
}

#[test]
fn a_draft_that_cannot_be_read_or_has_lost_its_announcement_gives_a_notice() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let _ = restore_library(&path);
    let tr = crate::i18n::Tr::new("pt-BR");

    set_setting(&path, "ui_draft_announcement", "{not json");
    let corrupt = restart(&path);
    assert_eq!(corrupt.notice, Some(tr.t("recovery-draft-lost")));
    drop(corrupt);

    set_setting(
        &path,
        "ui_draft_announcement",
        "{\"selected\":777,\"pos\":\"top\",\"motion\":\"scrolling\",\"secs\":10,\
         \"draft\":{\"id\":777,\"name\":\"x\",\"text\":\"y\"}}",
    );
    assert_eq!(restart(&path).notice, Some(tr.t("recovery-draft-lost")));
}

#[test]
fn a_finished_export_offers_the_folder_and_does_not_open_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let _ = restore_library(&path);
    let mut app = restart(&path);
    let file = dir.path().join("look.mp4");
    assert!(app.backdrop.arm_export(None), "tile or editor export");
    app.backdrop.finish_export_for_test(file.clone());
    app.offer_finished_export();
    assert_eq!(
        app.notice.as_deref(),
        Some(app.tr.t("plugins-export-done").as_str())
    );
    assert!(
        app.export_folder_notice,
        "the notice carries Mostrar na pasta"
    );
    assert_eq!(
        app.backdrop.take_export_reveal(),
        Some(file),
        "finishing does not open the folder"
    );
}

#[test]
fn a_notice_closes_and_the_new_recovery_notices_exist_in_both_languages() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let _ = restore_library(&path);
    set_setting(
        &path,
        "ui_open",
        "{\"kind\":\"song\",\"id\":9999,\"slide\":null}",
    );
    let mut app = restart(&path);
    assert!(app.notice.is_some());
    app.close_notice();
    assert_eq!(app.notice, None);
    assert!(!app.background_error_hidden);
    app.close_notice();
    assert!(
        app.background_error_hidden,
        "a second close hides the --background error"
    );
    for id in [
        "recovery-open-gone",
        "recovery-slide-gone",
        "recovery-draft-lost",
    ] {
        for lang in ["pt-BR", "en"] {
            let text = crate::i18n::Tr::new(lang).t(id);
            assert!(!text.is_empty() && text != id, "{id} in {lang}");
        }
    }
}

/// The busy centre and the phone.
fn phone(app: &mut super::PatmosApp, command: patmos_remote::RemoteCommand, ctx: &egui::Context) {
    app.apply_remote_command(command, ctx);
}

fn slide_edit() -> super::SlideEdit {
    super::SlideEdit {
        row: 0,
        section: 0,
        slide: 0,
        text: "rascunho".to_owned(),
        focus: false,
    }
}

#[test]
fn the_phone_is_blocked_by_the_open_editors() {
    use patmos_core::RemoteBlock;
    let (mut app, _a, _b) = two_songs();
    assert_eq!(app.remote_block(), RemoteBlock::None);
    app.slide_edit = Some(slide_edit());
    assert_eq!(app.remote_block(), RemoteBlock::Editing);
    app.slide_edit = None;
    app.deck_prompt = Some(super::deck::DeckPrompt::Rename {
        item: patmos_library::ItemId(1),
        name: String::new(),
    });
    assert_eq!(app.remote_block(), RemoteBlock::Editing);
    // The published state carries it, and it is not part of the JSON phones read.
    let state = app.build_remote_state(1);
    assert_eq!(state.blocked, RemoteBlock::Editing);
    assert!(
        serde_json::to_value(&state)
            .unwrap()
            .get("blocked")
            .is_none()
    );
    app.deck_prompt = None;
    assert_eq!(app.build_remote_state(1).blocked, RemoteBlock::None);
    app.name_prompt = Some(super::item_rename::NamePrompt::Song {
        id: patmos_library::SongId(1),
        name: "Ilha".to_owned(),
        fault: None,
    });
    assert_eq!(app.remote_block(), RemoteBlock::Editing);
    assert_eq!(app.build_remote_state(1).blocked, RemoteBlock::Editing);
    app.name_prompt = None;
    assert_eq!(app.build_remote_state(1).blocked, RemoteBlock::None);
}

#[test]
fn confirming_a_song_rename_writes_the_title_and_an_empty_name_does_not() {
    use super::item_rename::{NameChoice, NameFault, NamePrompt};
    use super::view::RunIntent;
    let ctx = egui::Context::default();
    let (mut app, item_a, item_b) = two_songs();
    let song_a = song_of(&app, item_a);
    let song_b = song_of(&app, item_b);
    let before = super::lock_library(&app.library)
        .get_song(song_a)
        .expect("song");

    app.apply_run_intents(vec![RunIntent::Rename(9_999)], &mut Vec::new(), &ctx);
    assert!(app.name_prompt.is_none(), "a missing row does nothing");

    app.apply_run_intents(vec![RunIntent::Rename(item_a.0)], &mut Vec::new(), &ctx);
    match &app.name_prompt {
        Some(NamePrompt::Song {
            id,
            name,
            fault: None,
        }) => {
            assert_eq!(*id, song_a);
            assert_eq!(name, crate::operator::SONG_TITLE);
        }
        other => panic!("expected the song prompt, got {other:?}"),
    }
    if let Some(NamePrompt::Song { name, .. }) = app.name_prompt.as_mut() {
        *name = "  Nova ilha  ".to_owned();
    }
    app.apply_name_prompt(NameChoice::Confirm, &ctx);
    assert!(app.name_prompt.is_none());
    let stored = super::lock_library(&app.library)
        .get_song(song_a)
        .expect("song");
    let mut expected = before.clone();
    expected.title = "Nova ilha".to_owned();
    assert_eq!(stored, expected);
    assert_eq!(summary_title(&app, song_a), "Nova ilha");
    assert!(!summary_unsynced(&app, song_a));
    assert_eq!(
        super::lock_library(&app.library)
            .get_song(song_b)
            .expect("other song")
            .title,
        "Outra canção"
    );

    let (mut app, item_a, _) = two_songs();
    let song_a = song_of(&app, item_a);
    app.apply_run_intents(vec![RunIntent::Rename(item_a.0)], &mut Vec::new(), &ctx);
    if let Some(NamePrompt::Song { name, .. }) = app.name_prompt.as_mut() {
        *name = "   ".to_owned();
    }
    app.apply_name_prompt(NameChoice::Confirm, &ctx);
    match &app.name_prompt {
        Some(NamePrompt::Song {
            name,
            fault: Some(NameFault::Empty),
            ..
        }) => assert_eq!(name, "   "),
        other => panic!("an empty name keeps the prompt, got {other:?}"),
    }
    assert_eq!(
        super::lock_library(&app.library)
            .get_song(song_a)
            .expect("song")
            .title,
        crate::operator::SONG_TITLE
    );
    assert_eq!(summary_title(&app, song_a), crate::operator::SONG_TITLE);
}

fn song_of(app: &super::PatmosApp, item: patmos_library::ItemId) -> patmos_library::SongId {
    app.items
        .iter()
        .find_map(|row| {
            row.as_song()
                .filter(|song| song.id == item)
                .map(|song| song.song)
        })
        .expect("song row")
}

fn summary_title(app: &super::PatmosApp, id: patmos_library::SongId) -> String {
    app.summaries
        .iter()
        .find(|summary| summary.id == id)
        .expect("summary")
        .title
        .clone()
}

fn summary_unsynced(app: &super::PatmosApp, id: patmos_library::SongId) -> bool {
    app.summaries
        .iter()
        .find(|summary| summary.id == id)
        .expect("summary")
        .unsynced
}

#[test]
fn a_busy_flag_change_is_published_at_once() {
    let (mut app, _a, _b) = two_songs();
    let before = app.remote_stamp();
    app.slide_edit = Some(slide_edit());
    assert!(before != app.remote_stamp());
}

#[test]
fn a_command_queued_before_the_editor_opened_is_not_applied() {
    use patmos_remote::RemoteCommand;
    let (mut app, item_a, item_b) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    app.remote.dirty = false;
    app.slide_edit = Some(slide_edit());

    // Another item: refused, nothing changes, not even the dirty flag (the log line is skipped).
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: item_b.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.live, Some(item_a));
    assert!(app.slide_edit.is_some(), "the draft is kept");
    assert!(!app.remote.dirty);

    // Moves inside the live item and the clear flags are allowed.
    phone(&mut app, RemoteCommand::Next, &ctx);
    assert_ne!(live_row(&app), Some(0));
    phone(&mut app, RemoteCommand::Black, &ctx);
    assert!(app.remote.dirty);
    assert!(app.slide_edit.is_some());

    // The editor closes: the same command is applied.
    app.slide_edit = None;
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: item_b.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.live, Some(item_b));
}

#[test]
fn go_live_of_the_live_song_while_editing_moves_inside_it_and_keeps_the_draft() {
    use patmos_remote::RemoteCommand;
    let (mut app, item_a, item_b) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    app.select_item(item_b);
    app.slide_edit = Some(slide_edit());
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: item_a.0,
            row: 1,
        },
        &ctx,
    );
    assert_eq!(live_row(&app), Some(1));
    assert_eq!(app.selection, Some(super::Selection::Item(item_b)));
    assert_eq!(
        app.slide_edit.as_ref().map(|edit| edit.text.as_str()),
        Some("rascunho")
    );
}

#[test]
fn go_live_of_the_live_video_while_editing_changes_nothing() {
    use patmos_remote::RemoteCommand;
    let (mut app, video) = one_video();
    let ctx = egui::Context::default();
    app.live = Some(video);
    app.selection = None;
    app.slide_edit = Some(slide_edit());
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: video.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.selection, None, "the re-send did not select the video");
    assert!(app.slide_edit.is_some());
    // Without the editor the video is selected.
    app.slide_edit = None;
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: video.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.selection, Some(super::Selection::Item(video)));
}

#[test]
fn go_live_of_the_live_deck_while_editing_keeps_selection_and_draft() {
    use patmos_remote::RemoteCommand;
    let dir = tempfile::tempdir().expect("temp dir");
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let mut images = Vec::new();
    for name in ["um.png", "dois.png"] {
        let path = dir.path().join(name);
        image::RgbImage::from_pixel(8, 8, image::Rgb([20, 40, 80]))
            .save(&path)
            .expect("image");
        images.push(session.library.import_media(&path).expect("media"));
    }
    let deck = session
        .library
        .add_deck_item(session.event.id, "Avisos", &images)
        .expect("deck");
    let other = session
        .library
        .add_image_item(session.event.id, images[0])
        .expect("image item");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    let mut app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 720.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    let ctx = egui::Context::default();
    app.go_live(deck, 0, &ctx);
    app.select_item(other);
    app.slide_edit = Some(slide_edit());
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: deck.0,
            row: 1,
        },
        &ctx,
    );
    assert_eq!(app.selection, Some(super::Selection::Item(other)));
    assert!(app.slide_edit.is_some());
    // The image item is another item: refused while editing.
    phone(
        &mut app,
        RemoteCommand::GoLive {
            item: other.0,
            row: 0,
        },
        &ctx,
    );
    assert_eq!(app.live, Some(deck));
    app.slide_edit = None;

    // Sections, images and announcements reach the phone; a live image is seen as a deck.
    let state = app.build_remote_state(1);
    let kinds: Vec<_> = state.run_order.iter().map(|item| item.kind).collect();
    assert_eq!(
        kinds,
        [
            patmos_core::RemoteKind::Deck,
            patmos_core::RemoteKind::Image
        ]
    );
    app.go_live(other, 0, &ctx);
    let live = app.build_remote_state(2).live.expect("the image is live");
    assert_eq!(live.item, other.0);
    assert_eq!(live.kind, patmos_core::RemoteKind::Deck);
    assert_eq!(live.rows.len(), 1);
}

#[test]
fn phone_commands_are_held_while_frozen_and_applied_at_the_unfreeze() {
    use patmos_remote::RemoteCommand;
    let (mut app, item_a, _b) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    let on_output =
        |app: &super::PatmosApp| super::shared::with_shared(&app.shared, |s| s.fade.to.clone());
    let before = on_output(&app);
    super::shared::with_shared(&app.shared, |s| super::shared::set_frozen(s, true));
    phone(&mut app, RemoteCommand::Next, &ctx);
    assert_eq!(on_output(&app), before, "the picture is held");
    // The model moved on, so the phone and the operator see the new state.
    assert_ne!(live_row(&app), Some(0));
    phone(&mut app, RemoteCommand::Black, &ctx);
    assert_eq!(on_output(&app), OutputState::Black, "Preto blacks the wall");
    super::shared::with_shared(&app.shared, |s| super::shared::set_frozen(s, false));
    assert_eq!(
        on_output(&app),
        OutputState::Black,
        "applied at the unfreeze"
    );
}

fn recorded_duration(app: &super::PatmosApp) -> Option<u32> {
    let song = app.selected_song_id().expect("a song is open");
    let rows = app.shown.as_ref().expect("a song is shown").rows.clone();
    super::lock_library(&app.library)
        .timing(song, None)
        .expect("timing")
        .duration(&rows[0])
}

fn record_all_rows(app: &mut super::PatmosApp) {
    use super::recording::RecordingAction;
    let count = app.shown.as_ref().expect("shown").rows.len();
    let mut at = Instant::now();
    app.apply_recording_action(RecordingAction::Start(at));
    for _ in 0..count {
        at += Duration::from_secs(2);
        app.apply_recording_action(RecordingAction::Mark(at));
    }
}

#[test]
fn recording_finish_saves_and_cancel_discards_and_the_phone_is_blocked() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    app.select_item(item_a);
    app.open_recording();
    assert!(app.recording.is_some());
    assert_eq!(
        app.remote_block(),
        patmos_core::RemoteBlock::Recording,
        "the phone is blocked while recording"
    );
    assert!(app.recording_data().is_some());
    record_all_rows(&mut app);
    app.apply_recording_action(super::recording::RecordingAction::Cancel);
    assert!(app.recording.is_none());
    assert_eq!(recorded_duration(&app), None, "cancel discards");

    app.open_recording();
    record_all_rows(&mut app);
    app.apply_recording_action(super::recording::RecordingAction::Finish);
    assert!(app.recording.is_none());
    assert!(recorded_duration(&app).is_some(), "finish saves");
    drop(ctx);
}

#[test]
fn recording_keeps_the_output_and_auto_still_when_commands_arrive() {
    let (mut app, item_a, item_b) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    app.select_item(item_b);
    app.open_recording();
    let before = live_row(&app);
    app.apply_actions(vec![Action::ToggleAuto], &ctx);
    assert!(!auto_running(&app), "auto cannot start while recording");
    assert!(!super::recording::output_accepts_commands(
        app.recording.is_some(),
        false,
        true
    ));
    assert_eq!(live_row(&app), before);
}

#[test]
fn the_output_starts_shown_and_hides_on_every_other_toggle() {
    assert!(super::projection_shown(0));
    assert!(!super::projection_shown(1));
    assert!(super::projection_shown(2));
    assert!(!super::projection_shown(3));
}

#[test]
fn fullscreen_output_cannot_be_minimized_and_stays_above_other_windows() {
    // A taskbar button is how Windows minimizes a borderless window and takes the picture down.
    let builder = super::output_builder(1, false, [800.0, 600.0], "Saída");
    assert_eq!(builder.title.as_deref(), Some("Saída"));
    assert_eq!(builder.decorations, Some(false));
    // On Linux a fixed size makes GNOME refuse fullscreen, and the picture stays at 960x540.
    assert_eq!(builder.resizable, Some(cfg!(target_os = "linux")));
    assert_eq!(builder.close_button, Some(false));
    assert_eq!(builder.minimize_button, Some(false));
    assert_eq!(builder.maximize_button, Some(false));
    assert_eq!(builder.taskbar, Some(false));
    assert_eq!(builder.window_level, Some(egui::WindowLevel::AlwaysOnTop));
    assert_eq!(builder.fullscreen, Some(true));
    assert_eq!(builder.monitor, Some(1));
    // Windows gives the window this size after fullscreen, and it fills a part of the screen.
    assert_eq!(builder.inner_size, None);
}

#[test]
fn windowed_output_has_no_minimize_and_leaves_the_operator_visible() {
    // One screen falls back to a normal window. Always-on-top or fullscreen would cover the operator.
    let builder = super::output_builder(1, true, [800.0, 600.0], "Saída");
    assert_eq!(builder.minimize_button, Some(false));
    assert_eq!(builder.close_button, Some(false));
    assert_ne!(builder.fullscreen, Some(true));
    assert_ne!(builder.window_level, Some(egui::WindowLevel::AlwaysOnTop));
    assert_ne!(builder.taskbar, Some(false));
    assert_eq!(builder.title.as_deref(), Some("Saída"));
    assert_eq!(builder.inner_size, Some(egui::vec2(800.0, 600.0)));
}

#[test]
fn a_minimized_window_is_restored_and_fullscreen_output_is_put_back_on_top() {
    // Commands go out only while minimized. Sending them every frame fights the user.
    assert!(super::restore_commands(false, true).is_empty());
    assert!(super::restore_commands(false, false).is_empty());
    assert_eq!(
        super::restore_commands(true, false),
        vec![egui::ViewportCommand::Minimized(false)]
    );
    assert_eq!(
        super::restore_commands(true, true),
        vec![
            egui::ViewportCommand::Minimized(false),
            egui::ViewportCommand::Fullscreen(true),
            egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop),
        ]
    );
}

/// A deck that was live at close, started again with the resume setting stored as `resume`.
fn restart_with_a_live_deck(resume: Option<&str>) -> (super::PatmosApp, patmos_library::ItemId) {
    let temp = tempfile::tempdir().expect("temp dir");
    let file = temp.path().join("a.png");
    image::RgbImage::from_pixel(2, 2, image::Rgb([20, 2, 3]))
        .save(&file)
        .expect("png");
    let mut library = patmos_library::Library::open_in_memory().expect("library");
    let media = library.import_media(&file).expect("media");
    let event = library.create_event("2026-11-29", "Culto").expect("event");
    let deck = library
        .add_deck_item(event, "Avisos", &[media])
        .expect("deck");
    library
        .save_state(&patmos_library::SessionState {
            event,
            live_item: Some(deck),
            position: patmos_core::Position::Row(0),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        })
        .expect("state");
    library
        .set_setting(
            "ui_frozen",
            "{\"text\":\"\",\"background\":null,\"model\":null}",
        )
        .expect("frozen");
    if let Some(stored) = resume {
        library
            .set_setting("ui_resume_live", stored)
            .expect("resume");
    }
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "ignored").expect("session");
    assert!(
        session.restored.is_some(),
        "the library still holds the live deck"
    );
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 680.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, deck)
}

#[test]
fn a_start_shows_an_empty_output_unless_resume_is_on() {
    for resume in [None, Some("0")] {
        let (app, _) = restart_with_a_live_deck(resume);
        assert_eq!(app.live, None, "{resume:?}: nothing comes back live");
        assert!(
            !super::with_shared(&app.shared, |shared| shared.live.is_some() || shared.frozen),
            "{resume:?}: the output starts empty and not frozen"
        );
    }
    let (app, deck) = restart_with_a_live_deck(Some("1"));
    assert_eq!(app.live, Some(deck));
    assert!(super::with_shared(&app.shared, |shared| shared.frozen));
}

/// A Roteiro row clicked the way the column sends it.
fn click_row(app: &mut super::PatmosApp, item: patmos_library::ItemId, ctx: &egui::Context) {
    let mut actions = Vec::new();
    app.apply_run_intents(
        vec![super::view::RunIntent::Select {
            id: item.0,
            double: false,
        }],
        &mut actions,
        ctx,
    );
    app.apply_actions(actions, ctx);
}

#[test]
fn a_roteiro_row_replaces_an_open_settings_topic_in_the_middle_column() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.floating.open_topic(super::view::Topic::Emet);
    click_row(&mut app, item, &ctx);
    assert_eq!(app.floating.topic(), None, "no Voltar needed");
    assert_eq!(app.selection, Some(crate::session::Selection::Item(item)));
    assert!(app.shown.is_some(), "the song's slides are in the centre");
}

#[test]
fn a_roteiro_row_replaces_a_clean_page_and_asks_before_a_draft() {
    use super::song_detail::EditorRequest;
    let ctx = egui::Context::default();
    let (mut app, item, other) = two_songs();
    app.ask_editor(EditorRequest::NewSong);
    assert_eq!(app.page, Some(super::view::Page::NewSong));
    click_row(&mut app, item, &ctx);
    assert_eq!(app.page, None, "nothing typed closes at once");

    app.ask_editor(EditorRequest::NewSong);
    app.apply_new_song_intents(vec![super::view::NewSongIntent::Text("Paz".into())], &ctx);
    click_row(&mut app, other, &ctx);
    assert_eq!(
        app.page,
        Some(super::view::Page::NewSong),
        "a draft stays until answered"
    );
    assert!(app.new_song_data().expect("page").state().confirm_discard);
    assert_eq!(
        app.selection,
        Some(crate::session::Selection::Item(other)),
        "the row shows once the draft is left"
    );
}

#[test]
fn a_roteiro_row_replaces_the_library_topic() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.floating.open_topic(super::view::Topic::Songs);
    click_row(&mut app, item, &ctx);
    assert_eq!(app.floating.topic(), None);
}

/// A song and a video item. The song has no background of its own.
fn song_and_roteiro_video() -> (
    super::PatmosApp,
    patmos_library::ItemId,
    patmos_library::ItemId,
    patmos_library::MediaId,
    tempfile::TempDir,
) {
    let temp = tempfile::tempdir().expect("temp dir");
    let path = temp.path().join("clip.mp4");
    // The video crate's checked-in clip: CI runners have no ffmpeg to make one.
    let tiny = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../patmos-video/tests/data/tiny.mp4");
    std::fs::copy(&tiny, &path).expect("copy the test clip");
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let song = session
        .library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let song_item = session
        .library
        .add_item(session.event.id, song)
        .expect("song item");
    let media = session.library.import_media(&path).expect("media");
    let video_item = session
        .library
        .add_video_item(session.event.id, media)
        .expect("video item");
    let fundos = session.library.playlists().expect("playlists")[0].id;
    session
        .library
        .add_to_playlist(fundos, media)
        .expect("fundos");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    let app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 680.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    (app, song_item, video_item, media, temp)
}

fn live_picture(
    app: &super::PatmosApp,
) -> (
    Option<patmos_library::ItemId>,
    OutputState,
    patmos_core::BackgroundKey,
) {
    super::with_shared(&app.shared, |shared| {
        let output = super::shared::current_output(shared);
        let key = shared
            .live
            .as_ref()
            .map(super::live::Live::background)
            .unwrap_or(patmos_core::BackgroundKey::BUILT_IN);
        (app.live, output, key)
    })
}

fn show_background(output: &OutputState) -> Option<patmos_core::BackgroundKey> {
    match output {
        OutputState::Show { background, .. } => *background,
        _ => None,
    }
}

fn tick(app: &mut super::PatmosApp, ctx: &egui::Context) {
    app.sync_templates(ctx);
    app.sync_background(ctx);
    app.pump_videos(ctx);
    app.pump_live_video(ctx);
    std::thread::sleep(Duration::from_millis(80));
    app.pump_videos(ctx);
    app.pump_live_video(ctx);
}

fn settle() {
    std::thread::sleep(Duration::from_millis(350));
}

/// Waits for the wanted background video to be open, not only opening: a slow machine can take
/// seconds to start mpv. The limit is above the player's own 5 s open timeout.
fn wait_player(app: &mut super::PatmosApp, ctx: &egui::Context) {
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while std::time::Instant::now() < deadline {
        tick(app, ctx);
        assert!(
            app.videos.failed_background_video_keys().is_empty(),
            "the background video did not open"
        );
        if !app.videos.background_video_keys().is_empty()
            && !app.videos.is_opening_background_video()
        {
            return;
        }
    }
    panic!("no background video opened in time");
}

fn live_video_open(app: &super::PatmosApp, video: patmos_library::ItemId) -> bool {
    app.live_videos.has_player(video) || app.live_videos.is_opening()
}

#[test]
fn turning_the_backdrop_off_does_not_put_a_roteiro_video_live() {
    let ctx = egui::Context::default();
    let (mut app, song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(song, 0, &ctx);
    settle();
    tick(&mut app, &ctx);

    let (live_before, output_before, key_before) = live_picture(&app);
    assert_eq!(live_before, Some(song));
    assert_eq!(
        show_background(&output_before),
        Some(patmos_core::BackgroundKey::BUILT_IN),
        "the song has no background of its own"
    );

    app.backdrop.put_live("");
    tick(&mut app, &ctx);
    let (live_on, output_on, key_on) = live_picture(&app);
    assert_eq!(
        live_on,
        Some(song),
        "the generated layer keeps the song live"
    );
    assert_eq!(
        key_on, key_before,
        "the generated layer must not change the live item's background key"
    );
    assert_eq!(show_background(&output_on), Some(key_before));
    assert!(
        app.videos.playing_background_video_keys().is_empty(),
        "a hidden key must not start playing a video"
    );

    app.backdrop.set_on(false);
    settle();
    tick(&mut app, &ctx);
    let (live_after, output_after, key_after) = live_picture(&app);
    assert_eq!(live_after, Some(song), "nothing from the roteiro goes live");
    assert_eq!(key_after, key_before);
    assert_eq!(
        output_after, output_before,
        "turning the generated layer off shows what was on the output before it went on"
    );
    assert!(
        !matches!(output_after, OutputState::Video { .. }),
        "the roteiro video stays off the output"
    );
    assert!(!live_video_open(&app, video));
    assert!(
        app.videos.background_video_keys().is_empty(),
        "turning the backdrop off opens no video player"
    );
}

#[test]
fn turning_the_backdrop_off_does_not_bring_back_the_still_it_replaced() {
    let ctx = egui::Context::default();
    let temp = tempfile::tempdir().expect("temp dir");
    let file = temp.path().join("still.png");
    image::RgbImage::from_pixel(2, 2, image::Rgb([20, 40, 60]))
        .save(&file)
        .expect("png");
    let (mut app, song, _video, _media, _clip) = song_and_roteiro_video();
    let still = {
        let mut library = super::lock_library(&app.library);
        library.import_media(&file).expect("still")
    };
    app.refresh_media().expect("media");
    app.go_live(song, 0, &ctx);
    app.set_background_override(Some(still), &ctx);
    settle();
    tick(&mut app, &ctx);
    let (_live, output_before, key_before) = live_picture(&app);
    assert_eq!(
        show_background(&output_before),
        Some(crate::background::media_background_key(still))
    );

    app.apply_settings(&ctx, vec![super::view::SettingsIntent::BackdropTile(1)]);
    tick(&mut app, &ctx);
    assert!(app.backdrop.on);
    assert_eq!(app.background_override, None);

    app.apply_settings(&ctx, vec![super::view::SettingsIntent::BackdropOff]);
    settle();
    tick(&mut app, &ctx);
    let (live_after, output_after, key_after) = live_picture(&app);
    assert_eq!(live_after, Some(song));
    assert_ne!(key_after, key_before);
    assert_eq!(key_after, patmos_core::BackgroundKey::BUILT_IN);
    assert_ne!(output_after, output_before);
}

#[test]
fn turning_the_backdrop_off_leaves_a_cleared_background_black() {
    let ctx = egui::Context::default();
    let (mut app, song, video, media, _temp) = song_and_roteiro_video();
    app.go_live(song, 0, &ctx);
    app.set_background_override(Some(media), &ctx);
    wait_player(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleClearBackground,
        &ctx,
        app.output_id,
    );
    settle();
    tick(&mut app, &ctx);
    let (_live, output_before, _key) = live_picture(&app);
    assert_eq!(
        show_background(&output_before),
        None,
        "the operator cleared it"
    );

    app.backdrop.put_live("");
    tick(&mut app, &ctx);
    app.backdrop.set_on(false);
    settle();
    tick(&mut app, &ctx);

    let (live_after, output_after, _key_after) = live_picture(&app);
    assert_eq!(live_after, Some(song));
    assert_eq!(
        show_background(&output_after),
        None,
        "a cleared background stays black"
    );
    assert_eq!(output_after, output_before);
    assert!(!live_video_open(&app, video));
}

#[test]
fn turning_the_backdrop_off_opens_no_video_player() {
    let ctx = egui::Context::default();
    let (mut app, song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(song, 0, &ctx);
    settle();
    tick(&mut app, &ctx);
    assert!(app.videos.background_video_keys().is_empty());
    assert!(!live_video_open(&app, video));

    app.apply_settings(&ctx, vec![super::view::SettingsIntent::BackdropTile(1)]);
    tick(&mut app, &ctx);
    app.apply_settings(&ctx, vec![super::view::SettingsIntent::BackdropOff]);
    settle();
    tick(&mut app, &ctx);

    assert_eq!(app.live, Some(song));
    assert!(!live_video_open(&app, video));
    assert!(
        app.videos.background_video_keys().is_empty(),
        "the off opens no background video player"
    );
    assert!(app.videos.playing_background_video_keys().is_empty());
}

#[test]
fn a_video_still_hidden_by_the_backdrop_does_not_play() {
    let ctx = egui::Context::default();
    let (mut app, song, video, media, _temp) = song_and_roteiro_video();
    app.set_event_background(Some(media));
    app.go_live(song, 0, &ctx);
    wait_player(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);

    let key = crate::background::media_background_key(media);
    let (_live, output_before, key_before) = live_picture(&app);
    assert_eq!(live_picture(&app).0, Some(song));
    assert_eq!(show_background(&output_before), Some(key));
    assert_eq!(key_before, key);
    assert_eq!(app.videos.playing_background_video_keys(), vec![key]);

    app.backdrop.put_live("");
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    assert_eq!(live_picture(&app).0, Some(song));
    assert_eq!(
        live_picture(&app).2,
        key,
        "the generated layer must not change the live item's background key"
    );
    assert_eq!(show_background(&live_picture(&app).1), Some(key));
    assert!(
        app.videos.playing_background_video_keys().is_empty(),
        "a hidden key must not start playing a video"
    );
    assert!(!live_video_open(&app, video));

    app.backdrop.set_on(false);
    settle();
    tick(&mut app, &ctx);
    let (live_after, output_after, key_after) = live_picture(&app);
    assert_eq!(live_after, Some(song));
    assert_eq!(key_after, key);
    assert_eq!(output_after, output_before);
    assert!(!live_video_open(&app, video));
}

fn press_f1() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn f1_does_not_change_the_output_from_the_operator_window() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    super::keys::apply_command(&app.shared, patmos_core::Command::Next, &ctx, app.output_id);
    let live = app.live;
    let position = live_position(&app);
    run_keys(&mut app, vec![press_f1()]);
    assert_eq!(app.live, live);
    assert_eq!(live_position(&app), position);
}

fn press_f8() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F8,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn f8_clears_the_output_from_the_operator_window() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    app.go_live(item_a, 0, &ctx);
    super::keys::apply_command(&app.shared, patmos_core::Command::Next, &ctx, app.output_id);
    let position = live_position(&app);
    operator_pass(&mut app, &ctx, vec![press_f8()], None);
    assert_eq!(app.live, None);
    assert_eq!(app.notice.as_deref(), Some(app.tr.t("reset-done").as_str()));
    assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, Some(item_a));
    assert_eq!(live_position(&app), position);
}

#[test]
fn a_second_f8_keeps_the_undo_of_the_first() {
    let (mut app, ctx) = song_on_air();
    let live = app.live;
    operator_pass(&mut app, &ctx, vec![press_f8()], None);
    operator_pass(&mut app, &ctx, vec![press_f8()], None);
    assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, live);
}

#[test]
fn f8_clears_the_output_from_the_output_window() {
    let (mut app, ctx) = song_on_air();
    operator_pass(&mut app, &ctx, Vec::new(), None);
    // The output window draws, and reads its keys, only once a frame was published.
    app.publish_output(&ctx);
    let live = app.live;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 720.0));
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![press_f8()],
            ..Default::default()
        },
        |ui| {
            super::output_frame::output_viewport(
                ui,
                &app.shared,
                &app.output_frames,
                app.output_id,
                None,
            );
        },
    )
    .drop_without_applying_deltas();
    assert_eq!(app.live, live, "the output window only asks");
    operator_pass(&mut app, &ctx, Vec::new(), None);
    assert_eq!(app.live, None);
    assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, live);
}

#[test]
fn f8_does_nothing_while_a_text_field_has_the_keyboard() {
    let (mut app, ctx) = song_on_air();
    let live = app.live;
    let mut field = String::new();
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    assert!(ctx.text_edit_focused(), "the field has the keyboard");
    operator_pass(&mut app, &ctx, vec![press_f8()], Some(&mut field));
    assert_eq!(app.live, live);
}

#[test]
fn f1_does_not_change_the_output_from_the_output_window() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    app.go_live(item_a, 0, &ctx);
    let live = app.live;
    let position = live_position(&app);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![press_f1()],
            ..Default::default()
        },
        |ui| {
            let _ = super::keys::take_commands(ui, true, false);
        },
    )
    .drop_without_applying_deltas();
    run_keys(&mut app, Vec::new());
    assert_eq!(app.live, live);
    assert_eq!(live_position(&app), position);
}

#[test]
fn undo_after_reset_restores_item_slide_clear_flags_and_announcements() {
    let (mut app, item_a, _) = two_songs();
    let ctx = egui::Context::default();
    app.go_live(item_a, 0, &ctx);
    super::keys::apply_command(&app.shared, patmos_core::Command::Next, &ctx, app.output_id);
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleClearText,
        &ctx,
        app.output_id,
    );
    let announcement = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Carro").expect("announcement");
        library
            .update_announcement(id, "Carro", "Farol")
            .expect("text");
        id
    };
    app.reload_announcements();
    app.publish_announcement(announcement, &ctx);
    let position = live_position(&app);
    let clear = super::shared::with_shared(&app.shared, |shared| {
        shared.live.as_ref().map(|live| live.clear())
    });
    let announcements = super::shared::with_shared(&app.shared, |shared| {
        shared
            .on_air
            .entries()
            .iter()
            .map(|entry| (entry.announcement, entry.text.clone()))
            .collect::<Vec<_>>()
    });
    app.reset_presentation(&ctx);
    assert_eq!(app.live, None);
    assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, Some(item_a));
    assert_eq!(live_position(&app), position);
    assert_eq!(
        super::shared::with_shared(&app.shared, |shared| {
            shared.live.as_ref().map(|live| live.clear())
        }),
        clear
    );
    assert_eq!(
        super::shared::with_shared(&app.shared, |shared| {
            shared
                .on_air
                .entries()
                .iter()
                .map(|entry| (entry.announcement, entry.text.clone()))
                .collect::<Vec<_>>()
        }),
        announcements
    );
}

fn open_saved_fundo(app: &mut super::PatmosApp) {
    app.backdrop.new_background();
    app.backdrop.save_as_new("Noite");
    let id = app.backdrop.selected().expect("saved look");
    app.backdrop.open_editor(Some(id));
    app.open_fundo_sheet();
}

fn change_fundo(app: &mut super::PatmosApp) {
    app.backdrop
        .set_editor_tab(crate::backdrop::EditorTab::Cores);
    app.backdrop.pick(crate::backdrop::Slot::Light, 3);
    app.backdrop
        .set_editor_tab(crate::backdrop::EditorTab::Camadas);
    app.backdrop.add_movement();
    app.backdrop.set_typed_name("Aurora".to_owned());
}

fn leave_fundo(app: &mut super::PatmosApp, way: FundoWay) {
    match way {
        FundoWay::Escape => {
            // From a screen behind "Mais ajustes", the first Escape only goes back.
            if app.backdrop.editor_tab() != crate::backdrop::EditorTab::Start {
                press_escape(app);
                assert!(app.backdrop.editing());
            }
            press_escape(app);
        }
        FundoWay::Close => {
            app.floating.close_sheet();
        }
        FundoWay::Beside => {
            app.click_floating_backdrop();
        }
    }
    app.sync_fundo_sheet();
}

#[derive(Clone, Copy)]
enum FundoWay {
    Escape,
    Close,
    Beside,
}

#[test]
fn fundo_editor_ways_out_without_changes_just_close() {
    for way in [FundoWay::Escape, FundoWay::Close, FundoWay::Beside] {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _) = app_on(library);
        open_saved_fundo(&mut app);
        assert!(!app.backdrop.changed());
        leave_fundo(&mut app, way);
        assert_eq!(app.floating.sheet(), None);
        assert!(!app.backdrop.editing());
        assert_ne!(app.notice.as_deref(), Some("Alterações descartadas"));
        assert_eq!(app.notice_action_label(), None);
    }
}

#[test]
fn escape_and_fechar_discard_fundo_changes_and_offer_undo() {
    for way in [FundoWay::Escape, FundoWay::Close] {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _) = app_on(library);
        open_saved_fundo(&mut app);
        change_fundo(&mut app);
        assert!(app.backdrop.changed());
        leave_fundo(&mut app, way);
        assert_eq!(app.floating.sheet(), None);
        assert!(!app.backdrop.editing());
        assert_eq!(app.notice.as_deref(), Some("Alterações descartadas"));
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    }
}

#[test]
fn a_click_beside_the_fundo_sheet_does_nothing_when_there_are_changes() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    open_saved_fundo(&mut app);
    change_fundo(&mut app);
    let draft = app.backdrop.draft().clone();
    leave_fundo(&mut app, FundoWay::Beside);
    assert_eq!(app.floating.sheet(), Some(super::view::Sheet::Fundo));
    assert!(app.backdrop.editing());
    assert_eq!(app.backdrop.draft(), &draft);
    assert_eq!(app.backdrop.typed_name(), Some("Aurora"));
}

#[test]
fn undo_reopens_the_fundo_editor_with_the_draft_including_camadas_and_cores() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let ctx = egui::Context::default();
    open_saved_fundo(&mut app);
    change_fundo(&mut app);
    let draft = app.backdrop.draft().clone();
    let tab = app.backdrop.editor_tab();
    leave_fundo(&mut app, FundoWay::Close);
    assert_ne!(app.backdrop.draft(), &draft);
    app.apply_notice_action(&ctx);
    assert_eq!(app.floating.sheet(), Some(super::view::Sheet::Fundo));
    assert!(app.backdrop.editing());
    assert_eq!(app.backdrop.draft(), &draft);
    assert_eq!(app.backdrop.typed_name(), Some("Aurora"));
    assert_eq!(app.backdrop.editor_tab(), tab);
    assert!(
        !app.backdrop.draft().overlays.is_empty(),
        "Camadas change is back"
    );
    assert_eq!(tab, crate::backdrop::EditorTab::Camadas);
}

fn church_ready(app: &mut super::PatmosApp) {
    app.windowed = false;
    super::with_shared(&app.shared, |shared| shared.monitor = 1);
    app.apply_screens(vec![
        crate::monitors::Screen {
            device: "DISPLAY1".to_owned(),
            name: "Built-in".to_owned(),
            width: 1366,
            height: 768,
        },
        crate::monitors::Screen {
            device: "DISPLAY2".to_owned(),
            name: "Epson PJ".to_owned(),
            width: 1920,
            height: 1080,
        },
    ]);
}

fn laptop_only(app: &mut super::PatmosApp) {
    app.apply_screens(vec![crate::monitors::Screen {
        device: "DISPLAY1".to_owned(),
        name: "Built-in".to_owned(),
        width: 1366,
        height: 768,
    }]);
}

fn run_sees(app: &super::PatmosApp) -> bool {
    let run = app.run_data();
    let rows = run.rows();
    let checks = run.checks();
    run.state(&rows, &checks, None, Default::default())
        .projection
}

#[test]
fn the_tally_follows_hidden_shown_and_a_lost_screen_for_song_video_and_announcement() {
    let ctx = egui::Context::default();

    let (mut song_app, song, _) = two_songs();
    church_ready(&mut song_app);
    song_app.go_live(song, 0, &ctx);
    song_app.select_item(song);
    assert!(song_app.church_sees_output());
    assert!(song_app.live_title().is_some());
    assert!(
        song_app
            .song_centre_data(None)
            .expect("song")
            .state()
            .projection
    );
    assert!(run_sees(&song_app));
    song_app.toggle_projection();
    assert!(!song_app.church_sees_output());
    assert!(
        !song_app
            .song_centre_data(None)
            .expect("song")
            .state()
            .projection
    );
    assert!(!run_sees(&song_app));
    song_app.toggle_projection();
    assert!(song_app.church_sees_output());
    laptop_only(&mut song_app);
    assert!(!song_app.church_sees_output());
    assert!(song_app.live_title().is_some(), "the song stays live");
    assert!(!run_sees(&song_app));

    let (mut video_app, video) = one_video();
    church_ready(&mut video_app);
    video_app.go_live(video, 0, &ctx);
    assert!(video_app.church_sees_output());
    assert!(video_app.live_title().is_some());
    assert!(run_sees(&video_app));
    video_app.toggle_projection();
    assert!(!video_app.church_sees_output());
    assert!(!run_sees(&video_app));
    video_app.toggle_projection();
    laptop_only(&mut video_app);
    assert!(!video_app.church_sees_output());
    assert!(video_app.live_title().is_some());

    let (mut notice_app, _) = app_on(patmos_library::Library::open_in_memory().expect("library"));
    church_ready(&mut notice_app);
    let (id, row) = {
        let mut library = super::lock_library(&notice_app.library);
        let id = library.add_announcement("Carro").expect("announcement");
        library
            .update_announcement(id, "Carro", "Farol")
            .expect("text");
        let row = library
            .add_announcement_item(notice_app.event.id, id)
            .expect("row");
        (id, row)
    };
    notice_app.reload_announcements();
    notice_app.reload_items().expect("items");
    notice_app.select_item(row);
    notice_app.publish_announcement(id, &ctx);
    assert_eq!(notice_app.live, None);
    assert_eq!(notice_app.live_title().as_deref(), Some("Carro"));
    assert!(notice_app.church_sees_output());
    assert!(run_sees(&notice_app));
    notice_app.toggle_projection();
    assert!(!notice_app.church_sees_output());
    assert_eq!(notice_app.live_title().as_deref(), Some("Carro"));
    assert!(!run_sees(&notice_app));
    notice_app.toggle_projection();
    laptop_only(&mut notice_app);
    assert!(!notice_app.church_sees_output());
    assert_eq!(notice_app.live_title().as_deref(), Some("Carro"));
}

#[test]
fn the_app_holds_the_display_while_the_projection_is_shown() {
    let (mut app, _) = app_on(patmos_library::Library::open_in_memory().expect("library"));
    assert!(
        app.display_held(),
        "held at start, while the projection is shown"
    );
    app.toggle_projection();
    assert!(!app.display_held(), "released when F7 hides the projection");
    app.toggle_projection();
    assert!(app.display_held(), "held again when the projection returns");
    eframe::App::on_exit(&mut app);
    assert!(!app.display_held(), "released on exit");
}

/// The power icon, the only one on the screen, over Programa.
const POWER: &str = "\u{e3da}";

#[test]
fn the_button_on_programa_frees_the_screen_and_brings_the_projection_back() {
    let (mut app, song, _) = two_songs();
    church_ready(&mut app);
    app.go_live(song, 0, &egui::Context::default());
    let window = Window::new(&mut app);
    let shown = text_at(&window, &mut app, POWER);

    window.click(&mut app, shown);
    assert!(!app.church_sees_output(), "the screen is free");
    assert_eq!(app.live, Some(song), "the song stays live");
    assert_eq!(text_at(&window, &mut app, POWER), shown, "it did not move");

    window.click(&mut app, shown);
    assert!(app.church_sees_output());
    assert_eq!(app.live, Some(song));
}

#[test]
fn the_projection_button_is_off_while_recording_and_behind_a_dialog() {
    let (mut app, song, _) = two_songs();
    church_ready(&mut app);
    app.select_item(song);
    let window = Window::new(&mut app);
    let button = text_at(&window, &mut app, POWER);

    app.close_asked = true;
    window.settle(&mut app);
    window.click(&mut app, button);
    assert!(app.church_sees_output(), "the dialog keeps the click");
    app.close_asked = false;
    window.settle(&mut app);

    app.open_recording();
    assert!(app.recording.is_some());
    window.settle(&mut app);
    window.click(&mut app, button);
    assert!(app.church_sees_output(), "recording keeps the output");
}

fn crash_library() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    (dir, path)
}

fn open_crash_app(path: &Path) -> super::PatmosApp {
    restart(path)
}

fn offered(app: &super::PatmosApp) -> bool {
    app.notice
        .as_deref()
        .is_some_and(|text| text.contains("fechou sem querer"))
        && app.crash_offer
}

#[test]
fn a_clean_close_offers_nothing_even_when_a_song_was_live() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 1, &ctx);
    app.persist();
    app.flush_writes();
    eframe::App::on_exit(&mut app);
    drop(app);

    let app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(!offered(&app), "{:?}", app.notice);
}

#[test]
fn a_crash_with_a_song_offers_to_put_that_slide_back() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert_eq!(app.live, None, "nothing goes on air without the click");
    assert!(offered(&app), "{:?}", app.notice);
    let notice = app.notice.as_deref().map(str::to_owned).expect("notice");
    assert!(notice.contains("Ilha de visões"), "{notice}");
    assert!(notice.contains("slide 2"), "{notice}");
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(item));
    assert_eq!(app.live_place().map(|(row, _)| row), Some(1));
}

#[test]
fn a_crash_with_a_deck_offers_that_image_and_the_click_restores_it() {
    let (_dir, path) = crash_library();
    let (deck, _) = viewer_library(&path);
    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.refresh_media().expect("media");
    app.go_live(deck, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(offered(&app), "{:?}", app.notice);
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(deck));
}

fn close_input() -> egui::RawInput {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(1280.0, 680.0),
        )),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    input
}

fn ask_close(app: &mut super::PatmosApp, ctx: &egui::Context) -> bool {
    // The caption sends Close; the window then gets this same close request as the system.
    let output = ctx.run_ui(close_input(), |ui| {
        app.handle_close_request(ui);
    });
    let cancelled = output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .is_some_and(|viewport| {
            viewport
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::CancelClose))
        });
    output.drop_without_applying_deltas();
    cancelled
}

fn still_on_air(app: &mut super::PatmosApp, ctx: &egui::Context) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("fundo.png");
    image::RgbImage::from_pixel(8, 8, image::Rgb([20, 40, 80]))
        .save(&path)
        .expect("image");
    let media = super::lock_library(&app.library)
        .import_media(&path)
        .expect("media");
    app.refresh_media().expect("media list");
    app.set_background_override(Some(media), ctx);
    app.asked_background_on_air(ctx);
}

fn announcement_on_air(app: &mut super::PatmosApp, ctx: &egui::Context) {
    let id = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Carro").expect("announcement");
        library
            .update_announcement(id, "Carro", "Farol aceso")
            .expect("text");
        id
    };
    app.reload_announcements();
    app.publish_announcement(id, ctx);
}

#[test]
fn closing_asks_when_a_song_an_announcement_or_a_background_is_on_air() {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);

    for system in [false, true] {
        let (mut app, item, _) = two_songs();
        app.go_live(item, 0, &ctx);
        assert!(ask_close(&mut app, &ctx), "the close is held");
        assert!(app.close_asked(), "song on air, system={system}");
        assert_eq!(app.live, Some(item));
        app.answer_close(false, &ctx);
        assert!(!app.close_asked());
        assert_eq!(app.live, Some(item), "Continuar keeps the song");

        let (mut app, _) = app_on(patmos_library::Library::open_in_memory().expect("library"));
        announcement_on_air(&mut app, &ctx);
        assert!(ask_close(&mut app, &ctx));
        assert!(app.close_asked(), "announcement on air, system={system}");
        assert!(super::with_shared(&app.shared, |shared| !shared
            .on_air
            .is_empty()));

        let (mut app, _) = app_on(patmos_library::Library::open_in_memory().expect("library"));
        still_on_air(&mut app, &ctx);
        assert!(app.output_on_air(), "the background is on air");
        assert!(ask_close(&mut app, &ctx));
        assert!(app.close_asked(), "background on air, system={system}");

        let (mut app, _, _) = two_songs();
        assert!(!ask_close(&mut app, &ctx));
        assert!(!app.close_asked(), "nothing on air closes, system={system}");
    }
}

#[test]
fn the_updater_close_does_not_ask_again() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.go_live(item, 0, &ctx);
    app.allow_update_close();
    assert!(!ask_close(&mut app, &ctx));
    assert!(!app.close_asked(), "the updater already asked");
}

fn close_run(app: &mut super::PatmosApp, ctx: &egui::Context) {
    app.apply_run_intents(vec![super::view::RunIntent::Close], &mut Vec::new(), ctx);
}

fn painted_text(shapes: &[egui::epaint::ClippedShape]) -> String {
    fn walk(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(text) => {
                out.push_str(text.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = String::new();
    for clipped in shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

fn delete_modal_text(app: &mut super::PatmosApp, ctx: &egui::Context) -> String {
    crate::operator::apply_style(ctx);
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 680.0),
            )),
            ..Default::default()
        },
        |_ui| {
            app.delete_modal(ctx);
        },
    );
    output.drop_without_applying_deltas();
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 680.0),
            )),
            ..Default::default()
        },
        |_ui| {
            app.delete_modal(ctx);
        },
    );
    let text = painted_text(&output.shapes);
    output.drop_without_applying_deltas();
    text
}

#[test]
fn closing_the_run_order_asks_when_a_song_or_an_announcement_is_on_air() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.go_live(item, 0, &ctx);
    let here = app.event.id;
    let before = live_picture(&app);
    close_run(&mut app, &ctx);
    assert_eq!(app.event.id, here, "a live song asks before closing");
    assert_eq!(
        live_picture(&app),
        before,
        "asking changes nothing on the output"
    );
    app.apply_run_intents(
        vec![super::view::RunIntent::ConfirmNo],
        &mut Vec::new(),
        &ctx,
    );
    assert_eq!(app.event.id, here);
    assert_eq!(
        live_picture(&app),
        before,
        "keeping the run order keeps the output"
    );

    close_run(&mut app, &ctx);
    app.apply_run_intents(
        vec![super::view::RunIntent::ConfirmYes],
        &mut Vec::new(),
        &ctx,
    );
    assert!(super::run_setup::is_free(&app.event));
    assert_eq!(app.live, None);

    let (mut app, _, _) = two_songs();
    announcement_on_air(&mut app, &ctx);
    let here = app.event.id;
    close_run(&mut app, &ctx);
    assert_eq!(app.event.id, here, "an announcement on air asks");
    assert!(super::with_shared(&app.shared, |shared| !shared
        .on_air
        .is_empty()));

    let (mut app, _, _) = two_songs();
    let here = app.event.id;
    close_run(&mut app, &ctx);
    assert_ne!(app.event.id, here, "nothing on air closes at once");
    assert!(super::run_setup::is_free(&app.event));
}

#[test]
fn deleting_the_live_song_says_the_wall_goes_dark() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    let song = app
        .items
        .iter()
        .find_map(|row| {
            row.as_song()
                .filter(|song| song.id == item)
                .map(|song| song.song)
        })
        .expect("song");
    let other = super::lock_library(&app.library)
        .add_song(&patmos_core::Song::from_pasted("Outra", "Outra linha"))
        .expect("other");
    app.reload_lists().expect("lists");
    app.go_live(item, 0, &ctx);

    app.pending_delete = Some(song);
    let live_body = delete_modal_text(&mut app, &ctx);
    assert!(
        live_body.contains("Ela está no ar. Excluir apaga a tela da igreja."),
        "{live_body}"
    );

    app.pending_delete = Some(other);
    let other_body = delete_modal_text(&mut app, &ctx);
    assert!(
        !other_body.contains("Ela está no ar"),
        "another song does not mention the wall: {other_body}"
    );
    confirm_delete_click(&mut app, &ctx);
    assert_eq!(
        app.live,
        Some(item),
        "deleting another song leaves the live one"
    );
}

fn confirm_delete_click(app: &mut super::PatmosApp, ctx: &egui::Context) {
    crate::operator::apply_style(ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |_ui| {
            app.delete_modal(ctx);
        },
    )
    .drop_without_applying_deltas();
    let dialog = egui::Rect::from_center_size(
        screen.center(),
        egui::Vec2::new(patmos_kit::DIALOG_W, patmos_kit::DIALOG_H),
    );
    let yes = egui::Pos2::new(
        dialog.right() - patmos_kit::space::MD - patmos_kit::BUTTON_W * 0.5,
        dialog.bottom() - patmos_kit::space::MD - patmos_kit::size::CONTROL * 0.5,
    );
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(yes),
                egui::Event::PointerButton {
                    pos: yes,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: yes,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |_ui| {
            app.delete_modal(ctx);
        },
    )
    .drop_without_applying_deltas();
}

fn key_press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn live_black(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| {
        shared.live.as_ref().is_some_and(|live| live.clear().black)
    })
}

fn fade_black(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| shared.fade.to == OutputState::Black)
}

fn frozen(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| shared.frozen)
}

/// One operator pass that takes keys the way `App::ui` does, then draws the window.
fn operator_pass(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    mut field: Option<&mut String>,
) {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    let mut events = events;
    if let Some(egui::Event::Key { modifiers, .. }) = events.first() {
        events.insert(0, egui::Event::ModifiersChanged(*modifiers));
    }
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        },
        |ui| {
            if let Some(text) = field.as_mut() {
                let response = ui.text_edit_singleline(*text);
                response.request_focus();
            }
            app.close_floating_on_escape(ui);
            if super::keys::take_black(ui) {
                super::keys::apply_command(
                    &app.shared,
                    patmos_core::Command::ToggleBlack,
                    ui.ctx(),
                    app.output_id,
                );
            }
            let text_focused = ui.ctx().text_edit_focused();
            let popup = super::something_on_top(ui.ctx());
            let modal = app.modal_open();
            let recording_open = app.recording.is_some();
            let free = !app.commands_blocked(false, popup);
            if free {
                let slide_keys = super::keys::take_slide_keys(ui, false);
                if super::recording::output_accepts_commands(
                    recording_open,
                    false,
                    app.output_on_air(),
                ) {
                    for command in slide_keys {
                        super::keys::apply_command(&app.shared, command, ui.ctx(), app.output_id);
                    }
                }
            }
            if !text_focused {
                let actions = super::keys::take_commands(ui, !modal && !popup, false);
                let blocked = app.commands_blocked(text_focused, popup);
                let accept = super::recording::output_accepts_commands(
                    recording_open,
                    blocked,
                    app.output_on_air(),
                );
                for action in actions {
                    match action {
                        super::keys::KeyAction::Command(command) if accept => {
                            super::keys::apply_command(
                                &app.shared,
                                command,
                                ui.ctx(),
                                app.output_id,
                            );
                        }
                        super::keys::KeyAction::Reset if !blocked && !recording_open => {
                            app.reset_presentation(ui.ctx());
                        }
                        _ => {}
                    }
                }
            }
            let reset_from_output = super::shared::with_shared(&app.shared, |shared| {
                std::mem::take(&mut shared.reset_show)
            });
            if reset_from_output {
                app.reset_presentation(ui.ctx());
            }
            app.new_frame(ui, None, None);
        },
    )
    .drop_without_applying_deltas();
}

fn key_release(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn press_operator_f3(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    mut field: Option<&mut String>,
) {
    operator_pass(
        app,
        ctx,
        vec![key_press(egui::Key::F3)],
        field.as_deref_mut(),
    );
    operator_pass(app, ctx, vec![key_release(egui::Key::F3)], field);
}

fn song_on_air() -> (super::PatmosApp, egui::Context) {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let (mut app, item, _) = two_songs();
    app.go_live(item, 0, &ctx);
    (app, ctx)
}

fn assert_f3_blacks_then_restores(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    mut field: Option<&mut String>,
    state: &str,
) {
    assert!(!live_black(app), "{state}: starts showing");
    press_operator_f3(app, ctx, field.as_deref_mut());
    assert!(live_black(app), "{state}: F3 blacks the output");
    press_operator_f3(app, ctx, field);
    assert!(!live_black(app), "{state}: a second F3 restores it");
}

fn open_playlist_menu(app: &mut super::PatmosApp, ctx: &egui::Context) {
    expand_fundos(app);
    operator_pass(app, ctx, Vec::new(), None);
    operator_pass(app, ctx, Vec::new(), None);
    let playlist = egui::pos2(735.0, 98.0);
    let press = |pressed| egui::Event::PointerButton {
        pos: playlist,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    operator_pass(app, ctx, vec![egui::Event::PointerMoved(playlist)], None);
    operator_pass(app, ctx, vec![press(true)], None);
    operator_pass(app, ctx, vec![press(false)], None);
    operator_pass(app, ctx, Vec::new(), None);
    assert!(egui::Popup::is_any_open(ctx), "the playlist menu is open");
}

fn painted_texts(ctx: &egui::Context, app: &super::PatmosApp) -> Vec<String> {
    fn collect(shape: &egui::Shape, texts: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|one| collect(one, texts)),
            _ => {}
        }
    }
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            super::output_frame::output_viewport(
                ui,
                &app.shared,
                &app.output_frames,
                app.output_id,
                None,
            );
        },
    );
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    output.drop_without_applying_deltas();
    texts
}

#[test]
fn f3_blacks_and_restores_in_every_state() {
    // A focused text field.
    let (mut app, ctx) = song_on_air();
    let mut field = String::new();
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    assert!(ctx.text_edit_focused(), "the field has the keyboard");
    assert_f3_blacks_then_restores(&mut app, &ctx, Some(&mut field), "text field");

    // A dialog.
    let (mut app, ctx) = song_on_air();
    app.pending_delete_media = Some(patmos_library::MediaId(1));
    assert!(app.modal_open());
    assert_f3_blacks_then_restores(&mut app, &ctx, None, "dialog");
    app.pending_delete_media = None;

    // A menu.
    let (mut app, ctx) = song_on_air();
    open_playlist_menu(&mut app, &ctx);
    assert_f3_blacks_then_restores(&mut app, &ctx, None, "menu");

    // A sheet.
    let (mut app, ctx) = song_on_air();
    app.floating.open_sheet(super::view::Sheet::Fundo);
    assert!(app.floating.floats());
    assert_f3_blacks_then_restores(&mut app, &ctx, None, "sheet");

    // The background player.
    let (mut app, ctx) = song_on_air();
    let (_tx, rx) = std::sync::mpsc::channel();
    app.bg_preview = Some(super::backgrounds_panel::BackgroundPreview::File {
        media: patmos_library::MediaId(1),
        name: "Nuvens".to_owned(),
        opened: super::backgrounds_panel::Opened::Opening(rx),
        texture: None,
    });
    assert!(app.commands_blocked(false, false));
    assert_f3_blacks_then_restores(&mut app, &ctx, None, "background player");

    // A recording.
    let (mut app, ctx) = song_on_air();
    app.open_recording();
    assert!(app.recording.is_some());
    assert_f3_blacks_then_restores(&mut app, &ctx, None, "recording");

    // A frozen output: the wall goes black at once, and a second press gives the held picture back.
    let (mut app, ctx) = song_on_air();
    super::with_shared(&app.shared, |shared| {
        shared.fade = super::shared::settled_output(shared.fade.to.clone(), Instant::now());
        assert!(super::shared::set_frozen(shared, true));
    });
    let held = super::with_shared(&app.shared, |shared| shared.fade.to.clone());
    assert_ne!(held, OutputState::Black);
    press_operator_f3(&mut app, &ctx, None);
    assert!(fade_black(&app), "frozen: F3 blacks the wall at once");
    assert!(frozen(&app), "frozen: Preto does not lift Congelar");
    press_operator_f3(&mut app, &ctx, None);
    assert_eq!(
        super::with_shared(&app.shared, |shared| shared.fade.to.clone()),
        held,
        "frozen: a second F3 gives the held picture back"
    );
    assert!(frozen(&app), "frozen: still frozen after the restore");

    // Only an announcement on air.
    let (mut app, ctx) = song_on_air();
    let id = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Aviso").expect("announcement");
        library
            .update_announcement(id, "Aviso", "Culto agora")
            .expect("text");
        id
    };
    app.reload_announcements();
    app.publish_announcement(id, &ctx);
    app.end_live(&ctx);
    assert!(app.live.is_none());
    app.publish_output(&ctx);
    let before = painted_texts(&ctx, &app);
    assert!(
        before.iter().any(|line| line.contains("Culto agora")),
        "the announcement is on the wall: {before:?}"
    );
    press_operator_f3(&mut app, &ctx, None);
    app.publish_output(&ctx);
    let hidden = painted_texts(&ctx, &app);
    assert!(
        hidden.iter().all(|line| !line.contains("Culto agora")),
        "black covers the announcement: {hidden:?}"
    );
    press_operator_f3(&mut app, &ctx, None);
    app.publish_output(&ctx);
    let restored = painted_texts(&ctx, &app);
    assert!(
        restored.iter().any(|line| line.contains("Culto agora")),
        "a second F3 shows the announcement again: {restored:?}"
    );
}

#[test]
fn b_typed_in_a_text_field_still_types_b() {
    let (mut app, ctx) = song_on_air();
    let mut field = String::new();
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    operator_pass(&mut app, &ctx, Vec::new(), Some(&mut field));
    assert!(ctx.text_edit_focused());
    operator_pass(
        &mut app,
        &ctx,
        vec![key_press(egui::Key::B), egui::Event::Text("b".to_owned())],
        Some(&mut field),
    );
    assert_eq!(field, "b");
    assert!(!live_black(&app), "B in a text field does not black out");
}

#[test]
fn a_paused_video_stays_paused_and_silent_after_black() {
    let ctx = egui::Context::default();
    let (mut app, _song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(video, 0, &ctx);
    wait_live_video(&mut app, &ctx, video);
    super::live_video::push_video_command(&app.shared, super::live::VideoCommand::PlayPause);
    tick(&mut app, &ctx);
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        tick(&mut app, &ctx);
        if app
            .live_videos
            .transport(video)
            .is_some_and(|status| status.paused)
        {
            break;
        }
    }
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| status.paused),
        "the video is paused before Preto"
    );
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    let status = app.live_videos.transport(video).expect("handle");
    assert!(
        status.paused,
        "a paused video stays paused after black and back"
    );
    wait_volume(
        &mut app,
        &ctx,
        "lifting Preto puts the volume back, even while paused",
        |volume| volume > 0.001,
    );
    super::live_video::push_video_command(&app.shared, super::live::VideoCommand::PlayPause);
    tick(&mut app, &ctx);
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        tick(&mut app, &ctx);
        if app
            .live_videos
            .transport(video)
            .is_some_and(|status| !status.paused)
        {
            break;
        }
    }
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| !status.paused),
        "play after Preto starts the video"
    );
    wait_volume(&mut app, &ctx, "and the volume is audible", |volume| {
        volume > 0.001
    });
}

fn wait_video_paused(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    video: patmos_library::ItemId,
    paused: bool,
) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        tick(app, ctx);
        if app
            .live_videos
            .transport(video)
            .is_some_and(|status| status.paused == paused)
        {
            return;
        }
    }
}

/// Waits for the live video's volume. It is set on the player's own thread.
fn wait_volume(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    why: &str,
    wanted: impl Fn(f32) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if app.live_videos.live_volume().is_some_and(&wanted) {
            return;
        }
        tick(app, ctx);
    }
    panic!("{why}");
}

fn wait_silent(app: &mut super::PatmosApp, ctx: &egui::Context, why: &str) {
    wait_volume(app, ctx, why, |volume| volume <= 0.001);
}

fn toggle_black(app: &super::PatmosApp, ctx: &egui::Context) {
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        ctx,
        app.output_id,
    );
}

#[test]
fn a_video_attached_while_black_plays_when_preto_lifts() {
    let ctx = egui::Context::default();
    let (mut app, _song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(video, 0, &ctx);
    assert!(
        !app.live_videos.has_player(video),
        "Preto goes on while the file is still opening"
    );
    toggle_black(&app, &ctx);
    wait_live_video(&mut app, &ctx, video);
    tick(&mut app, &ctx);
    wait_silent(&mut app, &ctx, "no sound while the wall is black");
    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    wait_video_paused(&mut app, &ctx, video, false);
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| !status.paused),
        "a video that opened under Preto plays when Preto lifts"
    );
}

#[test]
fn play_pause_while_black_is_what_lifting_preto_applies() {
    let ctx = egui::Context::default();
    let (mut app, _song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(video, 0, &ctx);
    wait_live_video(&mut app, &ctx, video);
    wait_video_paused(&mut app, &ctx, video, false);
    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    wait_silent(&mut app, &ctx, "black is silent");

    super::live_video::push_video_command(&app.shared, super::live::VideoCommand::PlayPause);
    tick(&mut app, &ctx);
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| status.paused),
        "play while black leaves the handle paused"
    );
    wait_silent(&mut app, &ctx, "and silent");
    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    wait_video_paused(&mut app, &ctx, video, true);
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| status.paused),
        "the last ask while black was pause, so lifting leaves it paused"
    );

    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    super::live_video::push_video_command(&app.shared, super::live::VideoCommand::PlayPause);
    tick(&mut app, &ctx);
    wait_silent(&mut app, &ctx, "play while black still makes no sound");
    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    wait_video_paused(&mut app, &ctx, video, false);
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|status| !status.paused),
        "the last ask while black was play, so lifting plays"
    );
    wait_volume(&mut app, &ctx, "and the volume is back", |volume| {
        volume > 0.001
    });
}

fn freeze_now(app: &super::PatmosApp) {
    super::with_shared(&app.shared, |shared| {
        shared.fade = super::shared::settled_output(shared.fade.to.clone(), Instant::now());
        assert!(super::shared::set_frozen(shared, true));
    });
}

fn wall(app: &super::PatmosApp) -> OutputState {
    super::with_shared(&app.shared, |shared| shared.fade.to.clone())
}

#[test]
fn freeze_while_preto_is_on_still_restores_the_picture() {
    let (app, ctx) = song_on_air();
    let picture = wall(&app);
    assert_ne!(picture, OutputState::Black);
    toggle_black(&app, &ctx);
    assert_eq!(wall(&app), OutputState::Black);
    freeze_now(&app);
    toggle_black(&app, &ctx);
    assert_eq!(
        wall(&app),
        picture,
        "lifting Preto while frozen shows the picture, not black"
    );
    assert!(frozen(&app));

    let (app, ctx) = song_on_air();
    let picture = wall(&app);
    toggle_black(&app, &ctx);
    freeze_now(&app);
    super::with_shared(&app.shared, |shared| {
        super::shared::set_frozen(shared, false);
    });
    assert!(live_black(&app), "unfreeze keeps Preto");
    toggle_black(&app, &ctx);
    assert_eq!(wall(&app), picture, "then lifting Preto shows the song");
}

#[test]
fn a_session_restored_with_preto_and_freeze_lifts_to_the_picture() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let mut library = patmos_library::Library::open(&path).expect("library");
    library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let (mut app, item) = app_on(library);
    let song = super::lock_library(&app.library)
        .summaries()
        .expect("songs")[0]
        .id;
    let item = item.unwrap_or_else(|| {
        let mut library = super::lock_library(&app.library);
        library.add_item(app.event.id, song).expect("item")
    });
    app.reload_items().expect("items");
    app.ui.state.resume_live = true;
    app.go_live(item, 0, &egui::Context::default());
    let ctx = egui::Context::default();
    let picture = wall(&app);
    assert_ne!(picture, OutputState::Black);
    toggle_black(&app, &ctx);
    app.toggle_freeze(&ctx);
    app.persist();
    app.persist_ui();
    app.flush_writes();
    drop(app);

    let library = patmos_library::Library::open(&path).expect("reopen");
    let (app, _) = app_on(library);
    assert!(frozen(&app), "the session comes back frozen");
    assert!(live_black(&app), "and with Preto on");
    assert_eq!(wall(&app), OutputState::Black);
    toggle_black(&app, &egui::Context::default());
    assert_eq!(
        wall(&app),
        picture,
        "lifting Preto after the restart shows the held picture"
    );
    assert!(frozen(&app));
}

#[test]
fn f3_blacks_a_frozen_wall_after_the_live_item_ends() {
    let (mut app, ctx) = song_on_air();
    let picture = wall(&app);
    freeze_now(&app);
    app.end_live(&ctx);
    assert_eq!(wall(&app), picture, "the held picture stays");
    assert!(
        super::shared::with_shared(&app.shared, |shared| {
            super::shared::anything_on_output(shared)
        }),
        "the F3 key stays lit while the held picture is on the wall"
    );
    app.apply_actions(
        vec![super::Action::Command(patmos_core::Command::ToggleBlack)],
        &ctx,
    );
    assert_eq!(wall(&app), OutputState::Black, "F3 blacks the held picture");
    app.apply_actions(
        vec![super::Action::Command(patmos_core::Command::ToggleBlack)],
        &ctx,
    );
    assert_eq!(
        wall(&app),
        picture,
        "a second F3 gives the held picture back"
    );

    let (mut app, ctx) = song_on_air();
    let item = app.live.expect("live");
    let picture = wall(&app);
    freeze_now(&app);
    app.remove_item(item, &ctx);
    assert_eq!(
        wall(&app),
        picture,
        "removing the live item keeps the held picture"
    );
    assert!(
        super::shared::with_shared(&app.shared, |shared| {
            super::shared::anything_on_output(shared)
        }),
        "the F3 key stays lit after the live item is removed"
    );
    press_operator_f3(&mut app, &ctx, None);
    assert_eq!(wall(&app), OutputState::Black, "F3 blacks that wall");
    press_operator_f3(&mut app, &ctx, None);
    assert_eq!(wall(&app), picture);
}

fn put_announcement(app: &mut super::PatmosApp, ctx: &egui::Context, text: &str) {
    let id = {
        let mut library = super::lock_library(&app.library);
        let id = library.add_announcement("Aviso").expect("announcement");
        library
            .update_announcement(id, "Aviso", text)
            .expect("text");
        id
    };
    app.reload_announcements();
    app.publish_announcement(id, ctx);
}

#[test]
fn preto_with_only_announcements_does_not_hide_the_next_one() {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let (mut app, _, _) = two_songs();
    press_operator_f3(&mut app, &ctx, None);
    put_announcement(&mut app, &ctx, "Primeiro aviso");
    app.publish_output(&ctx);
    let shown = painted_texts(&ctx, &app);
    assert!(
        shown.iter().any(|line| line.contains("Primeiro aviso")),
        "F3 with nothing on the output does nothing: {shown:?}"
    );

    let (mut app, _, _) = two_songs();
    super::with_shared(&app.shared, |shared| {
        shared.on_air.publish(
            1,
            "aviso",
            "Aviso curto",
            patmos_core::announce::AnnouncePos::Top,
            patmos_core::announce::AnnounceMotion::Still,
            Some(Duration::from_millis(80)),
            Instant::now(),
        );
    });
    press_operator_f3(&mut app, &ctx, None);
    std::thread::sleep(Duration::from_millis(150));
    app.publish_output(&ctx);
    let _ = painted_texts(&ctx, &app);
    put_announcement(&mut app, &ctx, "Depois do prazo");
    app.publish_output(&ctx);
    let later = painted_texts(&ctx, &app);
    assert!(
        later.iter().any(|line| line.contains("Depois do prazo")),
        "an announcement that ended by itself does not keep Preto: {later:?}"
    );

    let (mut app, ctx) = song_on_air();
    put_announcement(&mut app, &ctx, "Sobre o canto");
    toggle_black(&app, &ctx);
    app.end_live(&ctx);
    app.publish_output(&ctx);
    let hidden = painted_texts(&ctx, &app);
    assert!(
        hidden.iter().all(|line| !line.contains("Sobre o canto")),
        "ending the song does not lift Preto over the announcement: {hidden:?}"
    );
    press_operator_f3(&mut app, &ctx, None);
    app.publish_output(&ctx);
    let restored = painted_texts(&ctx, &app);
    assert!(
        restored.iter().any(|line| line.contains("Sobre o canto")),
        "F3 then shows the announcement: {restored:?}"
    );
}

#[test]
fn lifting_preto_fades_a_playing_video_in_from_silence() {
    let ctx = egui::Context::default();
    let (mut app, _song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(video, 0, &ctx);
    wait_live_video(&mut app, &ctx, video);
    wait_video_paused(&mut app, &ctx, video, false);
    let audible = app.live_videos.live_volume().expect("volume");
    assert!(audible > 0.001, "the video starts audible");
    toggle_black(&app, &ctx);
    tick(&mut app, &ctx);
    settle();
    tick(&mut app, &ctx);
    wait_silent(&mut app, &ctx, "black is silent");
    // A jump would be audible at once. A fade takes its time, and a slow machine only adds to it.
    let lifted = Instant::now();
    toggle_black(&app, &ctx);
    app.pump_live_video(&ctx);
    loop {
        let heard = app.live_videos.live_volume().expect("volume");
        if heard + 0.001 >= audible {
            break;
        }
        assert!(
            lifted.elapsed() < Duration::from_secs(8),
            "the fade reaches audible: {heard} of {audible}"
        );
        app.pump_live_video(&ctx);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        lifted.elapsed() >= patmos_core::Fade::DURATION / 2,
        "the sound jumped in after {:?}",
        lifted.elapsed()
    );
}

fn wall_blacked(app: &super::PatmosApp) -> bool {
    super::shared::with_shared(&app.shared, |shared| super::shared::output_blacked(shared))
}

fn assert_frozen_preto_survives_go_live(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    next: patmos_library::ItemId,
    kind: &str,
) {
    let held = wall(app);
    assert_ne!(held, OutputState::Black, "{kind}: a picture is on the wall");
    freeze_now(app);
    toggle_black(app, ctx);
    assert_eq!(
        wall(app),
        OutputState::Black,
        "{kind}: Preto blacks the wall"
    );
    app.go_live(next, 0, ctx);
    assert_eq!(
        wall(app),
        OutputState::Black,
        "{kind}: the frozen wall stays black"
    );
    assert!(wall_blacked(app), "{kind}: F3 stays on over the black wall");
    toggle_black(app, ctx);
    assert_eq!(
        wall(app),
        held,
        "{kind}: one F3 gives the held picture back"
    );
    assert!(frozen(app), "{kind}: still frozen");
}

#[test]
fn going_live_while_frozen_and_black_keeps_preto() {
    let ctx = egui::Context::default();

    let (mut app, item_a, item_b) = two_songs();
    app.go_live(item_a, 0, &ctx);
    assert_frozen_preto_survives_go_live(&mut app, &ctx, item_b, "song");

    let dir = tempfile::tempdir().expect("temp dir");
    let library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let mut session =
        crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let song = session
        .library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let song_item = session
        .library
        .add_item(session.event.id, song)
        .expect("song item");
    let mut images = Vec::new();
    for name in ["um.png", "dois.png"] {
        let path = dir.path().join(name);
        image::RgbImage::from_pixel(8, 8, image::Rgb([20, 40, 80]))
            .save(&path)
            .expect("image");
        images.push(session.library.import_media(&path).expect("media"));
    }
    let deck = session
        .library
        .add_deck_item(session.event.id, "Avisos", &images)
        .expect("deck");
    session.items = session
        .library
        .run_order(session.event.id)
        .expect("run order");
    let mut app = super::PatmosApp::new(
        super::Background {
            flag: None,
            error: None,
            flag_given: false,
        },
        0,
        true,
        [1280.0, 720.0],
        crate::i18n::Tr::new("pt-BR"),
        session,
        false,
    );
    app.go_live(song_item, 0, &ctx);
    assert_frozen_preto_survives_go_live(&mut app, &ctx, deck, "deck");

    let (mut app, song, video, _media, _temp) = song_and_roteiro_video();
    app.go_live(song, 0, &ctx);
    let held = wall(&app);
    freeze_now(&app);
    toggle_black(&app, &ctx);
    app.go_live(video, 0, &ctx);
    wait_live_video(&mut app, &ctx, video);
    tick(&mut app, &ctx);
    assert_eq!(
        wall(&app),
        OutputState::Black,
        "video: the frozen wall stays black"
    );
    assert!(wall_blacked(&app), "video: F3 stays on over the black wall");
    wait_silent(
        &mut app,
        &ctx,
        "the video that went live under frozen Preto stays silent",
    );
    toggle_black(&app, &ctx);
    assert_eq!(
        wall(&app),
        held,
        "video: one F3 gives the held picture back"
    );
    assert!(frozen(&app), "video: still frozen");
}

fn operator_texts(app: &mut super::PatmosApp, ctx: &egui::Context) -> Vec<(String, egui::Pos2)> {
    fn collect(shape: &egui::Shape, texts: &mut Vec<(String, egui::Pos2)>) {
        match shape {
            egui::Shape::Text(text) => {
                texts.push((text.galley.text().to_owned(), text.pos));
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|one| collect(one, texts)),
            _ => {}
        }
    }
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 680.0),
            )),
            ..Default::default()
        },
        |ui| app.new_frame(ui, None, None),
    );
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    output.drop_without_applying_deltas();
    texts
}

fn leftmost_title(texts: &[(String, egui::Pos2)], title: &str) -> egui::Pos2 {
    texts
        .iter()
        .filter(|(text, _)| text == title)
        .min_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .map(|(_, pos)| *pos)
        .unwrap_or_else(|| panic!("{title} is painted"))
}

fn operator_click(app: &mut super::PatmosApp, ctx: &egui::Context, pos: egui::Pos2) {
    let press = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    operator_pass(app, ctx, vec![egui::Event::PointerMoved(pos)], None);
    operator_pass(app, ctx, vec![press(true)], None);
    operator_pass(app, ctx, vec![press(false)], None);
    operator_pass(app, ctx, Vec::new(), None);
}

fn operator_chord(
    app: &mut super::PatmosApp,
    ctx: &egui::Context,
    key: egui::Key,
    modifiers: egui::Modifiers,
) {
    operator_pass(
        app,
        ctx,
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }],
        None,
    );
    operator_pass(
        app,
        ctx,
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
            modifiers,
        }],
        None,
    );
}

fn run_ids(app: &super::PatmosApp) -> Vec<patmos_library::ItemId> {
    app.items.iter().map(|row| row.id()).collect()
}

#[test]
fn ctrl_arrows_move_the_focused_row_and_alt_arrows_move_the_live_slide() {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let (mut app, item_a, item_b) = two_songs();
    app.go_live(item_a, 0, &ctx);
    operator_pass(&mut app, &ctx, Vec::new(), None);
    let texts = operator_texts(&mut app, &ctx);
    let row = leftmost_title(&texts, crate::operator::SONG_TITLE);
    operator_click(&mut app, &ctx, row + egui::vec2(8.0, 8.0));

    let slide = live_position(&app);
    let order = run_ids(&app);
    assert_eq!(order, [item_a, item_b]);
    operator_chord(
        &mut app,
        &ctx,
        egui::Key::ArrowDown,
        egui::Modifiers::COMMAND,
    );
    assert_eq!(
        run_ids(&app),
        [item_b, item_a],
        "Ctrl+↓ moves the focused row"
    );
    assert_eq!(live_position(&app), slide, "Ctrl+↓ leaves the live slide");

    let order = run_ids(&app);
    operator_chord(&mut app, &ctx, egui::Key::ArrowDown, egui::Modifiers::ALT);
    assert_ne!(live_position(&app), slide, "Alt+↓ moves the live slide");
    assert_eq!(run_ids(&app), order, "Alt+↓ leaves the focused row");
}

#[test]
fn a_crash_with_a_video_offers_it_and_the_click_brings_it_back_paused() {
    let (_dir, path) = crash_library();
    let (_song, _deck, video) = restore_library(&path);
    let tiny = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../patmos-video/tests/data/tiny.mp4");
    let imported = {
        let library = patmos_library::Library::open(&path).expect("library");
        library
            .media()
            .expect("media")
            .into_iter()
            .find(|media| media.path.extension().is_some_and(|ext| ext == "mp4"))
            .expect("clip")
            .path
    };
    std::fs::copy(&tiny, imported).expect("clip");
    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.refresh_media().expect("media");
    app.go_live(video, 0, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(offered(&app), "{:?}", app.notice);
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(video));
}

#[test]
fn a_crash_with_only_an_announcement_or_nothing_live_offers_nothing() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let id = library.add_announcement("Carro").expect("announcement");
    library
        .update_announcement(id, "Carro", "Farol")
        .expect("text");
    let row = library
        .add_announcement_item(session.event.id, id)
        .expect("row");
    library
        .save_state(&patmos_library::SessionState {
            event: session.event.id,
            live_item: Some(row),
            position: patmos_core::Position::Row(0),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        })
        .expect("state");
    library.set_setting("clean_close", "0").expect("unclean");
    drop(library);
    let app = open_crash_app(&path);
    assert!(!offered(&app), "{:?}", app.notice);
    drop(app);

    let mut library = patmos_library::Library::open(&path).expect("library");
    let event = library.events().expect("events")[0].id;
    library
        .save_state(&patmos_library::SessionState {
            event,
            live_item: None,
            position: patmos_core::Position::Row(0),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        })
        .expect("state");
    library.set_setting("clean_close", "0").expect("unclean");
    drop(library);
    let app = open_crash_app(&path);
    assert!(!offered(&app), "{:?}", app.notice);
}

#[test]
fn a_crash_whose_live_item_is_gone_offers_nothing() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    library
        .save_state(&patmos_library::SessionState {
            event: session.event.id,
            live_item: Some(item),
            position: patmos_core::Position::Row(0),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        })
        .expect("state");
    library.remove_item(item).expect("remove");
    library.set_setting("clean_close", "0").expect("unclean");
    drop(library);

    let app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(!offered(&app), "{:?}", app.notice);
}

#[test]
fn a_missing_clean_close_mark_offers_nothing() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    library
        .save_state(&patmos_library::SessionState {
            event: session.event.id,
            live_item: Some(item),
            position: patmos_core::Position::Row(1),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        })
        .expect("state");
    drop(library);

    let app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(!offered(&app), "{:?}", app.notice);
}

#[test]
fn another_notice_does_not_carry_the_voltar_ao_ar_button() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert!(offered(&app), "{:?}", app.notice);
    assert_eq!(app.crash_notice_action().as_deref(), Some("Voltar ao ar"));
    app.notice.problem("Não foi possível abrir o vídeo.");
    assert_eq!(app.crash_notice_action(), None);
}

#[test]
fn putting_something_on_air_drops_the_crash_offer() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let first = library.add_item(session.event.id, song).expect("item");
    let other_song = {
        let mut song = crate::operator::sample_song();
        song.title = "Outra canção".to_owned();
        song
    };
    let other = library.add_song(&other_song).expect("other");
    let second = library.add_item(session.event.id, other).expect("second");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(first, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert!(offered(&app), "{:?}", app.notice);
    app.go_live(second, 0, &ctx);
    assert_eq!(app.live, Some(second));
    app.back_on_air(&ctx);
    assert_eq!(
        app.live,
        Some(second),
        "the click must not replace the wall"
    );
}

/// A run order with one song that was live on its second slide when Patmos stopped, with Preto on.
fn crashed_song(
    path: &Path,
) -> (
    super::PatmosApp,
    patmos_library::ItemId,
    patmos_library::SongId,
) {
    let library = patmos_library::Library::open(path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let mut library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);
    let ctx = egui::Context::default();
    let mut app = open_crash_app(path);
    app.go_live(item, 1, &ctx);
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    app.persist();
    app.flush_writes();
    drop(app);
    (open_crash_app(path), item, song)
}

#[test]
fn back_on_air_shows_the_lyric_as_it_is_now_and_keeps_preto() {
    let (_dir, path) = crash_library();
    let ctx = egui::Context::default();
    let (mut app, item, song) = crashed_song(&path);
    assert!(offered(&app), "{:?}", app.notice);
    // The lyric is corrected before the click.
    let mut text = super::lock_library(&app.library)
        .get_song(song)
        .expect("song");
    for section in &mut text.sections {
        for line in &mut section.lines {
            if line != "--" {
                *line = format!("{line} corrigido");
            }
        }
    }
    super::lock_library(&app.library)
        .update_song(song, &text, true)
        .expect("update");
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(item));
    assert_eq!(app.live_place().map(|(row, _)| row), Some(1));
    assert_eq!(
        super::shared::with_shared(&app.shared, |shared| super::shared::current_output(shared)),
        OutputState::Black,
        "Preto was on"
    );
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    let OutputState::Show {
        text: Some(shown), ..
    } = super::shared::with_shared(&app.shared, |shared| super::shared::current_output(shared))
    else {
        panic!("a slide is on air");
    };
    assert!(shown.contains("corrigido"), "{shown}");
}

#[test]
fn the_notice_button_after_a_crash_is_back_on_air_and_then_undo() {
    let ctx = egui::Context::default();
    let (_dir, path) = crash_library();
    let (mut app, item, _) = crashed_song(&path);
    assert_eq!(
        app.notice_action_label(),
        Some(app.tr.t("crash-back-action"))
    );
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, Some(item));
    assert_eq!(app.notice_action_label(), None);

    app.reset_presentation(&ctx);
    assert_eq!(app.live, None);
    assert_eq!(app.notice_action_label(), Some(app.tr.t("undo")));
    app.apply_notice_action(&ctx);
    assert_eq!(app.live, Some(item));
}

#[test]
fn a_background_or_an_announcement_put_on_air_drops_the_crash_offer() {
    let ctx = egui::Context::default();
    let (_dir, path) = crash_library();
    let (mut app, _, _) = crashed_song(&path);
    let id = super::lock_library(&app.library)
        .add_announcement("Carro na saída")
        .expect("announcement");
    super::lock_library(&app.library)
        .update_announcement(id, "Carro", "Farol aceso")
        .expect("text");
    app.reload_announcements();
    assert!(offered(&app), "{:?}", app.notice);
    app.publish_announcement(id, &ctx);
    assert!(!offered(&app));
    app.back_on_air(&ctx);
    assert_eq!(app.live, None);
}

#[test]
fn opening_another_run_order_drops_the_crash_offer() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    let other = library.create_event("2026-12-06", "Outro").expect("event");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert!(offered(&app), "{:?}", app.notice);
    app.switch_event(other, &ctx);
    assert!(!app.crash_offer);
    app.back_on_air(&ctx);
    assert_eq!(app.live, None);
}

#[test]
fn a_crash_click_does_nothing_when_the_item_has_left_the_run_order() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert!(offered(&app), "{:?}", app.notice);
    app.remove_item(item, &ctx);
    app.back_on_air(&ctx);
    assert_eq!(app.live, None);
}

#[test]
fn a_crash_video_starts_paused_and_the_next_video_plays() {
    let (_dir, path) = crash_library();
    let (_song, _deck, video) = restore_library(&path);
    let tiny = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../patmos-video/tests/data/tiny.mp4");
    let imported = {
        let library = patmos_library::Library::open(&path).expect("library");
        library
            .media()
            .expect("media")
            .into_iter()
            .find(|media| media.path.extension().is_some_and(|ext| ext == "mp4"))
            .expect("clip")
            .path
    };
    std::fs::copy(&tiny, &imported).expect("clip");
    let other = {
        let mut library = patmos_library::Library::open(&path).expect("library");
        let dir = path.parent().expect("dir");
        let clip = dir.join("other.mp4");
        std::fs::copy(&tiny, &clip).expect("other clip");
        let media = library.import_media(&clip).expect("media");
        let event = library.events().expect("events")[0].id;
        library.add_video_item(event, media).expect("other video")
    };
    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.refresh_media().expect("media");
    app.go_live(video, 0, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    app.refresh_media().expect("media");
    assert!(offered(&app), "{:?}", app.notice);
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(video));
    wait_live_video(&mut app, &ctx, video);
    assert!(
        app.live_videos
            .transport(video)
            .is_some_and(|transport| transport.paused),
        "the crash video comes back paused"
    );
    app.go_live(other, 0, &ctx);
    wait_live_video(&mut app, &ctx, other);
    assert!(
        app.live_videos
            .transport(other)
            .is_some_and(|transport| !transport.paused),
        "the next video plays"
    );
}

fn wait_live_video(app: &mut super::PatmosApp, ctx: &egui::Context, video: patmos_library::ItemId) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        tick(app, ctx);
        if app.live_videos.has_player(video) {
            return;
        }
    }
    panic!("the live video did not open");
}

#[test]
fn resume_live_still_offers_a_video_that_does_not_come_back() {
    let (_dir, path) = crash_library();
    let (_song, _deck, video) = restore_library(&path);
    let tiny = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../patmos-video/tests/data/tiny.mp4");
    let imported = {
        let library = patmos_library::Library::open(&path).expect("library");
        library
            .media()
            .expect("media")
            .into_iter()
            .find(|media| media.path.extension().is_some_and(|ext| ext == "mp4"))
            .expect("clip")
            .path
    };
    std::fs::copy(&tiny, imported).expect("clip");
    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.refresh_media().expect("media");
    app.go_live(video, 0, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    set_setting(&path, "ui_resume_live", "1");
    let app = open_crash_app(&path);
    assert_eq!(app.live, None, "a video does not come back by itself");
    assert!(offered(&app), "{:?}", app.notice);
}

#[test]
fn a_detour_crash_notice_names_the_song_without_a_slide_number() {
    let (_dir, path) = crash_library();
    let mut library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = session.library;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, song).expect("item");
    drop(library);

    let ctx = egui::Context::default();
    let mut app = open_crash_app(&path);
    app.go_live(item, 2, &ctx);
    // Verse 1 is not sung again, so jumping to it leaves the arrangement.
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::GoToSection(0),
        &ctx,
        app.output_id,
    );
    let detour = |app: &super::PatmosApp| {
        super::shared::with_shared(&app.shared, |shared| {
            shared.live.as_ref().map(super::live::Live::position)
        })
    };
    let before = detour(&app);
    assert!(
        matches!(before, Some(patmos_core::Position::Detour { .. })),
        "{before:?}"
    );
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert!(offered(&app), "{:?}", app.notice);
    let notice = app.notice.as_deref().map(str::to_owned).expect("notice");
    assert!(notice.contains("Ilha de visões"), "{notice}");
    assert!(!notice.contains("slide"), "{notice}");
    app.back_on_air(&ctx);
    assert_eq!(detour(&app), before, "the click goes back to that slide");
}

/// Two songs in the library, the first one in a locked run order, on disk.
fn locked_run_with_a_song_outside() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    super::PatmosApp,
    patmos_library::ItemId,
    patmos_library::SongId,
) {
    let (dir, path) = crash_library();
    let library = patmos_library::Library::open(&path).expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let session = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    let mut library = session.library;
    let inside = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let item = library.add_item(session.event.id, inside).expect("item");
    let mut other = crate::operator::sample_song();
    other.title = "Fora".to_owned();
    let outside = library.add_song(&other).expect("song");
    library
        .set_event_locked(session.event.id, true)
        .expect("lock");
    drop(library);
    let mut app = restart(&path);
    app.reload_run_meta();
    assert!(app.run_locked);
    (dir, path, app, item, outside)
}

fn stored_run(app: &super::PatmosApp) -> Vec<patmos_library::RunItem> {
    super::lock_library(&app.library)
        .run_order(app.event.id)
        .expect("run order")
}

#[test]
fn with_the_run_order_locked_a_song_outside_it_goes_on_air_and_does_not_join() {
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, item, song) = locked_run_with_a_song_outside();
    let before = stored_run(&app);
    app.select_song(song);
    app.activate_row(1, false, &ctx);
    assert_eq!(app.live, Some(patmos_library::ItemId::outside(song)));
    assert_eq!(app.notice, None, "nothing was refused");
    assert_eq!(live_row(&app), Some(1));
    assert_eq!(app.live_title().as_deref(), Some("Fora do roteiro · Fora"));
    assert!(app.selection_is_live());

    // Another click moves inside it, and the keys do too.
    app.activate_row(0, false, &ctx);
    assert_eq!(live_row(&app), Some(0));
    super::keys::apply_command(&app.shared, patmos_core::Command::Next, &ctx, app.output_id);
    assert_eq!(live_row(&app), Some(1));
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::Previous,
        &ctx,
        app.output_id,
    );
    assert_eq!(live_row(&app), Some(0));
    toggle_black(&app, &ctx);
    assert!(live_black(&app));
    toggle_black(&app, &ctx);

    // To the run order's song and back.
    app.select_item(item);
    app.activate_row(0, false, &ctx);
    assert_eq!(app.live, Some(item));
    app.select_song(song);
    app.activate_row(0, false, &ctx);
    assert_eq!(app.live, Some(patmos_library::ItemId::outside(song)));

    assert_eq!(stored_run(&app), before, "the run order did not change");
}

#[test]
fn unlocked_a_song_joins_the_run_order_and_one_on_air_outside_it_only_moves() {
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, _item, song) = locked_run_with_a_song_outside();
    app.select_song(song);
    app.activate_row(0, false, &ctx);
    let outside = app.live;
    super::lock_library(&app.library)
        .set_event_locked(app.event.id, false)
        .expect("unlock");
    app.reload_run_meta();
    app.activate_row(1, false, &ctx);
    assert_eq!(app.live, outside);
    assert_eq!(stored_run(&app).len(), 1, "a slide change adds nothing");

    app.end_live(&ctx);
    app.activate_row(0, false, &ctx);
    assert_eq!(stored_run(&app).len(), 2, "it joins, as before");
    assert_eq!(app.live, app.items.last().map(patmos_library::RunItem::id));
}

#[test]
fn the_phone_moves_a_song_outside_the_run_order_and_its_title_says_so() {
    use patmos_remote::RemoteCommand;
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, item, song) = locked_run_with_a_song_outside();
    let before = stored_run(&app);
    app.select_song(song);
    app.activate_row(0, false, &ctx);
    let live = app.build_remote_state(1).live.expect("live on the phone");
    assert_eq!(live.title, "Fora do roteiro · Fora");
    assert!(live.rows.len() > 1);

    app.apply_remote_command(RemoteCommand::Next, &ctx);
    assert_eq!(live_row(&app), Some(1));
    app.apply_remote_command(RemoteCommand::Goto { row: 0 }, &ctx);
    assert_eq!(live_row(&app), Some(0));
    app.apply_remote_command(RemoteCommand::Section { section: 1 }, &ctx);
    assert_ne!(live_row(&app), Some(0));
    let id = item.0;
    app.apply_remote_command(RemoteCommand::GoLive { item: id, row: 0 }, &ctx);
    assert_eq!(app.live, Some(item));
    assert_eq!(stored_run(&app), before);
}

#[test]
fn fixing_a_slide_of_a_song_outside_the_run_order_changes_the_wall() {
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, _item, song) = locked_run_with_a_song_outside();
    app.select_song(song);
    app.activate_row(0, false, &ctx);
    let mut fixed = crate::operator::sample_song();
    fixed.title = "Fora".to_owned();
    fixed.sections[0].lines[0] = "Quando a manhã vem".to_owned();
    super::lock_library(&app.library)
        .update_song(song, &fixed, true)
        .expect("update");
    app.reload_after_library_write(&ctx, song);
    assert_eq!(app.live, Some(patmos_library::ItemId::outside(song)));
    let first = super::with_shared(&app.shared, |shared| {
        let playback = shared.live.as_ref().and_then(super::Live::song);
        playback.map(|playback| playback.rows()[0].text.clone())
    });
    let first = first.expect("a song on air");
    assert!(first.contains("manhã"), "{first}");
}

#[test]
fn deleting_the_song_on_air_outside_the_run_order_ends_it() {
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, item, song) = locked_run_with_a_song_outside();
    let ends =
        |app: &super::PatmosApp| crate::session::deleting_ends_live(&app.items, app.live, song);
    app.select_song(song);
    app.activate_row(0, false, &ctx);
    assert!(ends(&app));
    app.select_item(item);
    app.activate_row(0, false, &ctx);
    assert!(!ends(&app));
}

#[test]
fn undoing_limpar_tudo_puts_a_song_outside_the_run_order_back() {
    let ctx = egui::Context::default();
    let (_dir, _path, mut app, _item, song) = locked_run_with_a_song_outside();
    app.select_song(song);
    app.activate_row(1, false, &ctx);
    app.reset_presentation(&ctx);
    assert_eq!(app.live, None);
    app.undo_reset(&ctx);
    assert_eq!(app.live, Some(patmos_library::ItemId::outside(song)));
    assert_eq!(live_row(&app), Some(1));
    assert!(app.selection_is_live());
}

#[test]
fn a_crash_offers_a_song_outside_the_run_order_on_the_version_it_had() {
    let ctx = egui::Context::default();
    let (_dir, path, mut app, _item, song) = locked_run_with_a_song_outside();
    let mut short = crate::operator::sample_song();
    short.sections[0].lines[0] = "Versão curta".to_owned();
    let version = super::lock_library(&app.library)
        .create_version(song, "Curta", &short)
        .expect("version");
    app.go_live_outside(song, Some(version), 1, &ctx);
    app.persist();
    app.flush_writes();
    drop(app);

    let mut app = open_crash_app(&path);
    assert_eq!(app.live, None);
    assert!(offered(&app), "{:?}", app.notice);
    app.back_on_air(&ctx);
    assert_eq!(app.live, Some(patmos_library::ItemId::outside(song)));
    assert_eq!(app.selected_version(), Some(version));
    assert_eq!(live_row(&app), Some(1));
    let words = app.live_song.as_ref().expect("song").sections[0].lines[0].clone();
    assert_eq!(words, "Versão curta");
    assert_eq!(stored_run(&app).len(), 1);
}

// Names for screen readers ------------------------------------------------------------------

/// The controls of a tree that a screen reader would read with no name: what each one is and
/// where it is drawn. A name is a label (or a box's placeholder) with a letter or a digit, so
/// a lone "×" or "⋯" is not one. What a box holds is not its name.
pub(in crate::app) fn unnamed_controls(update: &egui::accesskit::TreeUpdate) -> Vec<String> {
    use egui::accesskit::{Action, Role};
    update
        .nodes
        .iter()
        .filter(|(_, node)| {
            let typed = matches!(
                node.role(),
                Role::TextInput | Role::MultilineTextInput | Role::PasswordInput
            );
            let control = typed || node.role() == Role::Slider;
            // A scroll bar is egui's own, with no way to name it; the keyboard scrolls without it.
            if node.role() == Role::ScrollBar || !(control || node.supports_action(Action::Click)) {
                return false;
            }
            let value = if typed { None } else { node.value() };
            ![node.label(), node.placeholder(), value]
                .into_iter()
                .flatten()
                .any(|name| name.chars().any(char::is_alphanumeric))
        })
        .map(|(_, node)| {
            format!(
                "{:?} {:?} at {:?}",
                node.role(),
                node.label(),
                node.bounds().map(|at| (
                    at.x0.round(),
                    at.y0.round(),
                    at.x1.round(),
                    at.y1.round()
                ))
            )
        })
        .collect()
}

/// The icon buttons of the main screen, by the tip that names them.
const MAIN_ICON_TIPS: [&str; 6] = [
    "panel-minimize",
    "run-event",
    "run-lock",
    "centre-item-menu",
    "bg-expand",
    "projection-turn-off",
];

#[test]
fn every_icon_button_of_the_main_screen_is_found_by_name() {
    for lang in ["pt-BR", "en"] {
        let (mut app, item, _) = two_songs();
        app.tr = crate::i18n::Tr::new(lang);
        let window = Window::new(&mut app);
        app.go_live(item, 0, &window.ctx);
        window.ctx.enable_accesskit();
        window.settle(&mut app);
        let tree = window.tree();

        let unnamed = unnamed_controls(&tree);
        assert!(unnamed.is_empty(), "{lang}: no name: {unnamed:#?}");
        let names: Vec<&str> = tree
            .nodes
            .iter()
            .filter(|(_, node)| node.supports_action(egui::accesskit::Action::Click))
            .filter_map(|(_, node)| node.label())
            .collect();
        let tr = crate::i18n::Tr::new(lang);
        for id in MAIN_ICON_TIPS {
            let tip = tr.t(id);
            assert!(
                names.contains(&tip.as_str()),
                "{lang}: {id} ({tip}) is not among {names:#?}"
            );
        }
    }
}

// Esc, one layer at a time -------------------------------------------------------------------

/// The operator window over several frames, so focus and menus live from one to the next.
pub(in crate::app) struct Window {
    pub(in crate::app) ctx: egui::Context,
    /// The output's keys pressed so far. They are not carried out.
    taken: std::cell::RefCell<Vec<super::keys::KeyAction>>,
    /// What the last frame told a screen reader, while accessibility is on.
    tree: std::cell::RefCell<Option<egui::accesskit::TreeUpdate>>,
}

impl Window {
    fn tree(&self) -> egui::accesskit::TreeUpdate {
        self.tree.borrow().clone().expect("accessibility is on")
    }

    pub(in crate::app) fn new(app: &mut super::PatmosApp) -> Self {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let window = Self {
            ctx,
            taken: std::cell::RefCell::default(),
            tree: std::cell::RefCell::default(),
        };
        window.settle(app);
        window
    }

    pub(in crate::app) fn frame(&self, app: &mut super::PatmosApp, events: Vec<egui::Event>) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
        let mut output = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                // The order of `App::ui`.
                let free = !app.modal_open() && !super::something_on_top(ui.ctx());
                app.find_any_keys(ui, free);
                app.close_floating_on_escape(ui);
                let popup = super::something_on_top(ui.ctx());
                if !app.modal_open() && !popup {
                    patmos_kit::arrows::take(ui.ctx());
                }
                if !ui.ctx().text_edit_focused() {
                    let taken = super::keys::take_commands(ui, !app.modal_open() && !popup, false);
                    self.taken.borrow_mut().extend(taken);
                }
                app.new_frame(ui, None, None);
            },
        );
        *self.tree.borrow_mut() = output.platform_output.accesskit_update.take();
        output.drop_without_applying_deltas();
    }

    pub(in crate::app) fn settle(&self, app: &mut super::PatmosApp) {
        for _ in 0..3 {
            self.frame(app, Vec::new());
        }
    }

    /// One press of Esc and the frames after it.
    fn escape(&self, app: &mut super::PatmosApp) {
        self.frame(app, vec![escape()]);
        self.settle(app);
    }

    pub(in crate::app) fn click(&self, app: &mut super::PatmosApp, pos: egui::Pos2) {
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(app, vec![egui::Event::PointerMoved(pos)]);
        self.frame(app, vec![press(true)]);
        self.frame(app, vec![press(false)]);
        self.settle(app);
    }
}

/// Presses F with `modifiers`, as the start of a frame of the app does.
fn press_find(window: &Window, app: &mut super::PatmosApp, modifiers: egui::Modifiers) {
    window
        .ctx
        .run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::Key {
                        key: egui::Key::F,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    },
                ],
                ..Default::default()
            },
            |ui| app.find_on_key(ui),
        )
        .drop_without_applying_deltas();
    window.settle(app);
}

#[test]
fn a_minimized_run_order_opens_for_what_it_must_show_and_the_output_never_changes() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let before = (app.live, live_position(&app), app.selection);
    let window = Window::new(&mut app);
    // The button, then the menu Ver: one flag.
    app.apply_run_intents(
        vec![super::view::RunIntent::Minimize],
        &mut Vec::new(),
        &window.ctx,
    );
    window.settle(&mut app);
    assert!(!app.ui.state.visibility.panel);
    app.toggle_flag(super::Flag::Panel);
    assert!(app.ui.state.visibility.panel);
    app.toggle_flag(super::Flag::Panel);
    app.toggle_flag(super::Flag::Live);
    window.settle(&mut app);
    assert_eq!((app.live, live_position(&app), app.selection), before);
    // What was just added is shown.
    app.run_reveal = Some(item);
    window.settle(&mut app);
    assert!(app.ui.state.visibility.panel);
    app.toggle_flag(super::Flag::Panel);
    app.apply_run_intents(
        vec![super::view::RunIntent::DropFiles {
            paths: Vec::new(),
            into: super::view::RunFileSpot::Root,
        }],
        &mut Vec::new(),
        &window.ctx,
    );
    assert!(app.ui.state.visibility.panel);
    assert!(!app.ui.state.visibility.live_monitor, "the other one stays");
}

#[test]
fn ctrl_f_finds_in_the_open_song_and_never_changes_the_output() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let window = Window::new(&mut app);
    let before = (app.live, live_position(&app), app.selection);
    let key = |key, modifiers| {
        vec![
            egui::Event::ModifiersChanged(modifiers),
            egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            },
        ]
    };
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    assert!(app.slide_find_open());
    assert!(!app.floating.is_open(), "not the library");
    window.frame(&mut app, vec![egui::Event::Text("Ó".to_owned())]);
    window.settle(&mut app);
    assert_eq!(app.slide_search, "Ó", "the field has the keyboard");
    let first = app.slide_found.expect("a slide has the letter");
    window.frame(&mut app, key(egui::Key::Enter, egui::Modifiers::NONE));
    window.settle(&mut app);
    let second = app.slide_found.expect("the next");
    assert_ne!(first, second);
    window.frame(&mut app, key(egui::Key::Enter, egui::Modifiers::SHIFT));
    window.settle(&mut app);
    assert_eq!(app.slide_found, Some(first), "Shift+Enter goes back");
    assert_eq!((app.live, live_position(&app), app.selection), before);
    // Pressed again, what is typed takes the place of what was there.
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    window.frame(
        &mut app,
        vec![
            egui::Event::ModifiersChanged(egui::Modifiers::NONE),
            egui::Event::Text("e".to_owned()),
        ],
    );
    window.settle(&mut app);
    assert_eq!(app.slide_search, "e");
    window.escape(&mut app);
    assert!(!app.slide_find_open());
    assert_eq!(app.slide_found, None);
    assert_eq!((app.live, live_position(&app), app.selection), before);
}

#[test]
fn ctrl_f_opens_the_library_when_no_lyrics_are_open() {
    use super::view::Topic;
    // Nothing open.
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    let window = Window::new(&mut app);
    app.selection = None;
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    assert_eq!(app.floating.topic(), Some(Topic::Songs));
    // The library open over a song: its own search.
    app.select_item(item);
    app.floating.open_topic(Topic::Songs);
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    assert!(!app.slide_find_open());
    assert_eq!(app.floating.topic(), Some(Topic::Songs));
}

#[test]
fn ctrl_f_finds_in_the_text_of_a_song_being_written() {
    let mut app = song_app();
    let window = Window::new(&mut app);
    app.open_new_song();
    let text = "Casa aberta\n\nO vento abre\na porta";
    app.new_song.as_mut().expect("open").text = text.to_owned();
    window.settle(&mut app);
    let page = app.page;
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    assert!(!app.floating.is_open(), "not the library");
    window.frame(&mut app, vec![egui::Event::Text("zz".to_owned())]);
    window.settle(&mut app);
    assert_eq!(
        app.new_song.as_ref().expect("open").text,
        text,
        "typed in the search, not in the lyrics"
    );
    // Words found on several lines, with the search on each in turn and past the last.
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    window.frame(
        &mut app,
        vec![
            egui::Event::ModifiersChanged(egui::Modifiers::NONE),
            egui::Event::Text("a".to_owned()),
        ],
    );
    window.settle(&mut app);
    for _ in 0..patmos_library::find_in(text, "a").len() + 1 {
        window.frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        window.settle(&mut app);
    }
    assert_eq!(app.new_song.as_ref().expect("open").text, text);
    // Esc closes the search and leaves the page; the next one is the page's.
    window.escape(&mut app);
    assert_eq!(app.page, page);
    assert!(!super::view::close_text_find(&window.ctx, page));
    // Left with the search open, the page opens again without it.
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    app.page = None;
    window.settle(&mut app);
    window.settle(&mut app);
    assert!(!super::view::close_text_find(&window.ctx, page));
}

#[test]
fn ctrl_shift_f_opens_the_slide_search_and_esc_closes_only_it() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let window = Window::new(&mut app);
    let chord = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    press_find(&window, &mut app, chord);
    assert!(app.slide_find_open());
    assert!(!app.floating.is_open(), "not the library");
    assert!(super::view::slide_find_focused(&window.ctx));
    window.frame(&mut app, vec![egui::Event::Text("a".to_owned())]);
    window.settle(&mut app);
    assert_eq!(app.slide_search, "a", "the field has the keyboard");
    let on_air = live_position(&app);
    window.escape(&mut app);
    assert!(!app.slide_find_open());
    assert!(app.slide_search.is_empty());
    assert_eq!((app.live, live_position(&app)), (Some(item), on_air));

    // Another item has no open search, and a page over the song leaves the chord alone.
    press_find(&window, &mut app, chord);
    app.selection = None;
    assert!(!app.slide_find_open());
    app.select_item(item);
    app.close_slide_find();
    app.floating.open_topic(super::view::Topic::Settings);
    press_find(&window, &mut app, chord);
    assert!(!app.slide_find_open());
}

#[test]
fn a_section_button_does_what_its_key_does() {
    // Ahead, then the same section again once it has passed.
    for from in [0, usize::MAX] {
        let mut by_key = song_app();
        let mut by_click = song_app();
        for app in [&mut by_key, &mut by_click] {
            let item = app.selection_item().expect("item");
            let last = app.shown.as_ref().expect("song").rows.len() - 1;
            app.go_live(item, from.min(last), &egui::Context::default());
        }
        let sections = by_key.shown.as_ref().expect("song").song.sections.len();
        for section in 0..sections {
            super::keys::apply_command(
                &by_key.shared,
                patmos_core::Command::GoToSection(section),
                &egui::Context::default(),
                by_key.output_id,
            );
            let mut actions = Vec::new();
            by_click.apply_song_intents(
                vec![super::view::SongIntent::Section(section)],
                &mut actions,
            );
            by_click.apply_actions(actions, &egui::Context::default());
            assert_eq!(live_position(&by_click), live_position(&by_key));
        }
    }
}

#[test]
fn the_next_slide_is_marked_on_its_card_and_row_and_the_last_one_says_the_end() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    let ctx = egui::Context::default();
    app.go_live(item, 0, &ctx);
    let last = app.shown.as_ref().expect("song").rows.len() - 1;
    let marked = |app: &super::PatmosApp| {
        let position = live_position(app);
        let data = app.song_centre_data(position).expect("song");
        let card = data.state().cards.iter().position(|card| card.next);
        let rows = app.live_rows_state().expect("live");
        (card, rows.next.map(|(row, _)| row), rows.end.is_some())
    };
    assert_eq!(marked(&app), (Some(1), Some(1), false));
    let go = |app: &super::PatmosApp, command| {
        super::keys::apply_command(&app.shared, command, &ctx, app.output_id);
    };
    go(&app, patmos_core::Command::GoTo(last));
    assert_eq!(marked(&app), (None, None, true), "nothing comes after it");
    // A section that has passed is sung again from the second slide. Próximo walks its slides
    // and then goes on from where the song was, and the tag is there as soon as that is next.
    go(&app, patmos_core::Command::GoTo(1));
    go(&app, patmos_core::Command::GoToSection(0));
    for _ in 0..50 {
        let said = marked(&app).0;
        go(&app, patmos_core::Command::Next);
        if let Some(patmos_core::Position::Row(row)) = live_position(&app) {
            assert_eq!(said, Some(row));
            break;
        }
        assert_eq!(said, None);
    }
}

#[test]
fn escape_on_the_initial_screen_changes_nothing() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let window = Window::new(&mut app);
    let before = (live_position(&app), app.selection);
    window.escape(&mut app);
    assert_eq!((live_position(&app), app.selection), before);
    assert!(!output_black(&app));
}

#[test]
fn escape_answers_no_to_a_question_of_the_run_order_and_leaves_the_page_under_it() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    app.floating.open_topic(super::view::Topic::Settings);
    app.run_pending = Some(super::run_column::RunPending::RemoveLive(item));
    let window = Window::new(&mut app);
    window.escape(&mut app);
    assert!(app.run_pending.is_none(), "only the question closed");
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Settings));
    window.escape(&mut app);
    assert!(!app.floating.is_open());
    assert_eq!(app.live, Some(item), "still on air");
}

#[test]
fn escape_walks_from_the_deepest_layer_to_the_initial_screen() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.go_live(item, 0, &egui::Context::default());
    let on_air = live_position(&app);
    // A page, the fundo sheet over it, Modelos in the sheet, and the colour picker on top.
    app.floating.open_topic(super::view::Topic::Settings);
    app.backdrop.new_background();
    app.open_fundo_sheet();
    app.backdrop.open_modelos();
    let window = Window::new(&mut app);
    assert!(app.backdrop.modelos_open());

    window.escape(&mut app);
    assert!(!app.backdrop.modelos_open());
    assert_eq!(app.floating.sheet(), Some(super::view::Sheet::Fundo));
    window.escape(&mut app);
    assert_eq!(app.floating.sheet(), None);
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Settings));
    window.escape(&mut app);
    assert!(!app.floating.is_open(), "three layers, three presses");
    assert_eq!((app.live, live_position(&app)), (Some(item), on_air));
}

#[test]
fn escape_in_the_page_of_backgrounds_goes_back_to_its_list_first() {
    let mut app = song_app();
    app.floating.open_topic(super::view::Topic::Plugins);
    app.backdrop.new_background();
    assert!(app.backdrop.editing());
    let window = Window::new(&mut app);
    window.escape(&mut app);
    assert!(!app.backdrop.editing());
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Plugins));
    window.escape(&mut app);
    assert!(!app.floating.is_open());
}

#[test]
fn escape_clears_the_search_of_the_library_then_leaves_it() {
    let mut app = song_app();
    app.open_library_search();
    let window = Window::new(&mut app);
    assert!(app.library_panel.searching, "the search has the keyboard");
    app.set_library_search("graça".to_owned());
    window.settle(&mut app);
    window.escape(&mut app);
    assert!(app.search.is_empty());
    assert!(app.floating.topic().is_some(), "only the text went");
    window.escape(&mut app);
    assert!(!app.floating.is_open());
}

#[test]
fn escape_clears_the_search_of_fundos_then_folds_the_expanded_strip() {
    let mut app = song_app();
    expand_fundos(&mut app);
    let window = Window::new(&mut app);
    // The search on the second line of the expanded strip.
    let field = (14..62).map(|step| step as f32 * 20.0).find(|x| {
        window.click(&mut app, egui::pos2(*x, 96.0));
        super::view::fundos_search_focused(&window.ctx)
    });
    assert!(field.is_some(), "the search was found");
    app.bg_search = "azul".to_owned();
    window.settle(&mut app);
    window.escape(&mut app);
    assert!(app.bg_search.is_empty());
    assert!(app.bg_expanded, "only the text went");
    window.escape(&mut app);
    assert!(!app.bg_expanded);
}

#[test]
fn escape_in_a_field_of_a_page_leaves_the_page_and_keeps_what_was_typed_by_its_rules() {
    // "Nova música" with a draft asks, as "Voltar" does.
    let mut app = song_app();
    app.open_new_song();
    let window = Window::new(&mut app);
    assert_eq!(app.page, Some(super::view::Page::NewSong));
    assert_eq!(
        app.field_before,
        Some(super::TextField::Panel),
        "the lyrics box has the keyboard"
    );
    window.frame(&mut app, vec![egui::Event::Text("Santo".to_owned())]);
    window.settle(&mut app);
    window.escape(&mut app);
    assert_eq!(
        app.page,
        Some(super::view::Page::NewSong),
        "it asks before it drops the draft"
    );
    assert!(super::something_on_top(&window.ctx), "the question");
    window.escape(&mut app);
    assert!(
        !super::something_on_top(&window.ctx),
        "no: back to the page"
    );
    assert_eq!(app.page, Some(super::view::Page::NewSong));

    // Empty, one press leaves.
    let mut app = song_app();
    app.open_new_song();
    let window = Window::new(&mut app);
    window.escape(&mut app);
    assert_eq!(app.page, None);
}

#[test]
fn escape_lets_several_chosen_rows_go_after_the_page() {
    let mut app = song_app();
    let item = app.selection_item().expect("item");
    app.run_pick.ids = vec![item.0, item.0 + 1];
    app.floating.open_topic(super::view::Topic::Settings);
    let window = Window::new(&mut app);
    window.escape(&mut app);
    assert!(!app.floating.is_open());
    assert_eq!(app.run_pick.ids.len(), 2);
    window.escape(&mut app);
    assert!(app.run_pick.ids.is_empty());
    assert_eq!(app.selection_item(), Some(item), "the open item stays");
}

#[test]
fn escape_closes_the_checklist_before_the_page() {
    let mut app = song_app();
    app.floating.open_topic(super::view::Topic::Settings);
    let window = Window::new(&mut app);
    window.click(&mut app, egui::pos2(60.0, 664.0));
    assert!(super::view::checklist_open(&window.ctx), "the list is open");
    window.escape(&mut app);
    assert!(!super::view::checklist_open(&window.ctx));
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Settings));
    window.escape(&mut app);
    assert!(!app.floating.is_open());
}

/// The fits of the deck `item`, by slide.
fn fits_of(app: &super::PatmosApp, item: patmos_library::ItemId) -> Vec<patmos_core::Encaixe> {
    app.deck_by_id(item).expect("deck").fits.clone()
}

/// How the picture the output goes to meets the screen.
fn fit_on_air(app: &super::PatmosApp) -> Option<patmos_core::Encaixe> {
    super::with_shared(&app.shared, |shared| match &shared.fade.to {
        patmos_core::OutputState::DeckImage { encaixe, .. } => Some(*encaixe),
        _ => None,
    })
}

#[test]
fn a_fit_is_for_the_slides_it_names_and_each_change_is_one_undo() {
    use patmos_core::Encaixe::{Fill, Fit, Original, Stretch};
    let ctx = egui::Context::default();
    let (mut app, deck, images) = one_deck();
    // The same file again in this deck, in another deck, alone, and as the background.
    app.append_to_deck(deck, vec![images[0]], &ctx);
    let event = app.event.id;
    let (other, alone) = {
        let mut library = super::lock_library(&app.library);
        (
            library
                .add_deck_item(event, "Outro", &images)
                .expect("deck"),
            library.add_image_item(event, images[0]).expect("image"),
        )
    };
    app.reload_items().expect("items");
    app.set_background_override(Some(images[0]), &ctx);
    app.undo.clear();
    let files_keep_theirs = |app: &super::PatmosApp| {
        app.media
            .iter()
            .all(|file| file.encaixe == patmos_core::Encaixe::Fit)
    };

    let fit = |app: &mut super::PatmosApp, slides: Option<Vec<usize>>, mode| {
        app.apply_viewer_intents(
            vec![super::view::ViewerIntent::Fit {
                id: deck.0,
                slides,
                mode,
            }],
            None,
            &mut Vec::new(),
            &ctx,
        );
    };
    fit(&mut app, Some(vec![2]), Fill);
    assert_eq!(
        fits_of(&app, deck),
        [Fit, Fit, Fill],
        "one of two equal images"
    );
    fit(&mut app, Some(vec![0, 1]), Original);
    assert_eq!(fits_of(&app, deck), [Original, Original, Fill]);
    fit(&mut app, None, Stretch);
    assert_eq!(fits_of(&app, deck), [Stretch; 3]);
    fit(&mut app, None, Stretch);
    assert_eq!(app.undo.len(), 3, "the same choice again is no step");
    assert_eq!(fits_of(&app, other), [Fit; 2]);
    assert!(files_keep_theirs(&app), "the file alone and the background");
    let row = app.items.iter().find(|row| row.id() == alone).expect("row");
    assert_eq!(app.item_encaixe(row), Some(Fit));

    app.undo_latest(&ctx);
    assert_eq!(fits_of(&app, deck), [Original, Original, Fill]);
    app.undo_latest(&ctx);
    assert_eq!(fits_of(&app, deck), [Fit, Fit, Fill]);
    app.undo_latest(&ctx);
    assert_eq!(fits_of(&app, deck), [Fit; 3]);
}

#[test]
fn a_fit_moves_with_its_image_and_a_new_image_takes_the_decks() {
    use patmos_core::Encaixe::{Fill, Fit};
    let ctx = egui::Context::default();
    let (mut app, deck, images) = one_deck();
    app.fit_deck(deck, None, Fill, &ctx);
    app.append_to_deck(deck, vec![images[0]], &ctx);
    assert_eq!(fits_of(&app, deck), [Fill; 3], "the deck's one fit");
    app.fit_deck(deck, Some(&[1]), Fit, &ctx);
    app.append_to_deck(deck, vec![images[1]], &ctx);
    assert_eq!(
        fits_of(&app, deck),
        [Fill, Fit, Fill, Fit],
        "mixed is Ajustar"
    );
    app.reorder_deck(deck, 1, 0, &ctx);
    assert_eq!(fits_of(&app, deck), [Fit, Fill, Fill, Fit]);
    app.remove_deck_image(deck, 0, &ctx);
    assert_eq!(fits_of(&app, deck), [Fill, Fill, Fit]);
}

#[test]
fn an_imported_image_fills_the_screen_alone_and_in_a_deck() {
    use patmos_core::Encaixe::{Fill, Fit};
    let ctx = egui::Context::default();
    let (mut app, deck, images) = one_deck();
    let temp = tempfile::tempdir().expect("temp dir");
    let file = temp.path().join("c.png");
    image::RgbImage::from_pixel(3, 2, image::Rgb([200, 2, 3]))
        .save(&file)
        .expect("png");
    let new = super::lock_library(&app.library)
        .import_media(&file)
        .expect("media");
    app.refresh_media().expect("media");
    // A deck of one fit gives it to the new image; a mixed one leaves it with its file's.
    app.append_to_deck(deck, vec![new], &ctx);
    assert_eq!(fits_of(&app, deck), [Fit; 3]);
    app.fit_deck(deck, Some(&[0]), Fill, &ctx);
    app.append_to_deck(deck, vec![images[0], new], &ctx);
    assert_eq!(fits_of(&app, deck), [Fill, Fit, Fit, Fit, Fill]);
    let event = app.event.id;
    let id = super::lock_library(&app.library)
        .add_deck_item(event, "Novas", &[new])
        .expect("deck");
    app.reload_items().expect("items");
    assert_eq!(fits_of(&app, id), [Fill]);
}

#[test]
fn a_live_image_follows_its_fit_at_once_and_stays_on_air() {
    use patmos_core::Encaixe::{Fill, Fit, Stretch};
    let ctx = egui::Context::default();
    let (mut app, deck, images) = one_deck();
    app.go_live(deck, 0, &ctx);
    assert_eq!(fit_on_air(&app), Some(Fit));
    app.fit_deck(deck, Some(&[1]), Stretch, &ctx);
    assert_eq!(fit_on_air(&app), Some(Fit), "another slide");
    app.fit_deck(deck, None, Fill, &ctx);
    assert_eq!(fit_on_air(&app), Some(Fill));
    app.undo_latest(&ctx);
    assert_eq!(fit_on_air(&app), Some(Fit));

    // An image alone is a deck of one with the file's fit. A change to a deck leaves it on air.
    let event = app.event.id;
    let alone = super::lock_library(&app.library)
        .add_image_item(event, images[1])
        .expect("image");
    app.reload_items().expect("items");
    app.go_live(alone, 0, &ctx);
    app.fit_deck(deck, None, Stretch, &ctx);
    assert_eq!(app.live, Some(alone));
    assert_eq!(fit_on_air(&app), Some(Fit));
    app.write_item_encaixe(alone, Fill, &ctx);
    assert_eq!(app.live, Some(alone));
    assert_eq!(fit_on_air(&app), Some(Fill));
    assert_eq!(fits_of(&app, deck), [Stretch; 2]);
}

// The first steps of a new install ----------------------------------------------------------

/// Where the window paints exactly this text, or a text that starts with it.
pub(in crate::app) fn text_at(
    window: &Window,
    app: &mut super::PatmosApp,
    wanted: &str,
) -> egui::Pos2 {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Pos2)>) {
        match shape {
            egui::Shape::Text(text) => out.push((
                text.galley.job.text.clone(),
                text.visual_bounding_rect().center(),
            )),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            _ => {}
        }
    }
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 680.0));
    let mut full = window.ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ui| app.new_frame(ui, None, None),
    );
    let mut texts = Vec::new();
    for clipped in std::mem::take(&mut full.shapes) {
        walk(&clipped.shape, &mut texts);
    }
    full.drop_without_applying_deltas();
    texts
        .iter()
        .find(|(text, _)| text == wanted)
        .or_else(|| texts.iter().find(|(text, _)| text.starts_with(wanted)))
        .map_or_else(
            || panic!("{wanted:?} is not on the screen: {texts:?}"),
            |(_, pos)| *pos,
        )
}

fn click_text(window: &Window, app: &mut super::PatmosApp, wanted: &str) {
    let pos = text_at(window, app, wanted);
    window.click(app, pos);
}

/// "Uma luz" pasted in Nova música, which has the keyboard.
fn paste_a_song(window: &Window, app: &mut super::PatmosApp) {
    let text = "Uma luz\n\nPrimeira linha\nSegunda linha".to_owned();
    window.frame(app, vec![egui::Event::Paste(text)]);
    window.settle(app);
}

#[test]
fn an_empty_install_reaches_a_slide_on_the_wall_with_what_the_screen_offers() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let window = Window::new(&mut app);
    assert!(app.start_shown());

    click_text(&window, &mut app, "Mostrar teste");
    assert!(super::with_shared(&app.shared, |shared| shared.test_pattern));
    click_text(&window, &mut app, "Sim, apareceu");
    assert!(!super::with_shared(&app.shared, |shared| shared.test_pattern));

    click_text(&window, &mut app, "Colar uma letra");
    paste_a_song(&window, &mut app);
    click_text(&window, &mut app, "Só salvar");
    assert_eq!(app.summaries.len(), 1);
    app.selection = None;
    window.settle(&mut app);
    assert!(app.start_shown(), "the run order is still empty");

    click_text(&window, &mut app, "Montar o roteiro");
    click_text(&window, &mut app, "Uma luz");
    click_text(&window, &mut app, "Adicionar no fim do roteiro");
    assert!(
        app.items
            .iter()
            .any(|item| matches!(item, patmos_library::RunItem::Song(_)))
    );
    window.escape(&mut app);
    assert!(!app.start_shown());

    click_text(&window, &mut app, "Uma luz");
    click_text(&window, &mut app, "Primeira linha");
    assert!(app.live.is_some(), "the slide is on the wall");
}

#[test]
fn the_steps_never_show_on_an_existing_library_and_never_come_back() {
    let mut app = song_app();
    app.selection = None;
    let _window = Window::new(&mut app);
    assert!(!app.start_shown());

    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let window = Window::new(&mut app);
    click_text(&window, &mut app, "Pular");
    assert!(!app.start_shown());
    app.persist();
    app.flush_writes();
    let stored = super::lock_library(&app.library)
        .setting("ui_start")
        .expect("setting");
    assert_eq!(stored.as_deref(), Some("\"done\""));
}

#[test]
fn the_test_picture_leaves_the_wall_with_the_steps() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let window = Window::new(&mut app);
    click_text(&window, &mut app, "Mostrar teste");
    click_text(&window, &mut app, "Pular");
    assert!(!super::with_shared(&app.shared, |shared| shared.test_pattern));
}

#[test]
fn an_empty_run_order_and_a_search_with_no_result_offer_the_next_step() {
    let library = patmos_library::Library::open_in_memory().expect("library");
    let (mut app, _) = app_on(library);
    let window = Window::new(&mut app);
    click_text(&window, &mut app, "Adicionar música");
    assert_eq!(app.floating.topic(), Some(super::view::Topic::Songs));
    press_find(&window, &mut app, egui::Modifiers::COMMAND);
    window.frame(&mut app, vec![egui::Event::Text("Luz nova".to_owned())]);
    window.settle(&mut app);
    click_text(&window, &mut app, "Criar a letra “Luz nova”");
    assert!(app.new_song_data().is_some(), "the Nova música page");
    let _ = text_at(&window, &mut app, "Luz nova");
}

// The arrow keys in lists (15-ux/82) ---------------------------------------------------------

fn arrow(window: &Window, app: &mut super::PatmosApp, key: egui::Key) {
    let event = |pressed| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    window.frame(app, vec![event(true), event(false)]);
    window.settle(app);
}

#[test]
fn the_arrows_in_the_slides_change_nothing_on_air_and_enter_does() {
    use super::keys::KeyAction;
    use egui::Key;
    for one_click in [false, true] {
        let mut app = song_app();
        app.preview_mode = !one_click;
        assert_eq!(super::view::one_click_on(app.preview_mode), one_click);
        let window = Window::new(&mut app);
        let line = app.shown.as_ref().expect("a song").rows[0]
            .text
            .lines()
            .next()
            .expect("a line")
            .to_owned();
        let slide = text_at(&window, &mut app, &line);
        window.click(&mut app, slide);
        let before = live_position(&app);
        assert_eq!(before.is_some(), one_click);
        // A mouse click is not enough: → is still the next slide.
        window.taken.borrow_mut().clear();
        arrow(&window, &mut app, Key::ArrowRight);
        assert_eq!(
            *window.taken.borrow(),
            [KeyAction::Command(patmos_core::Command::Next)]
        );
        // From here the keyboard is in the slides.
        window.click(&mut app, slide);
        window.taken.borrow_mut().clear();
        let before = live_position(&app);
        for key in [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight] {
            arrow(&window, &mut app, key);
            assert_eq!(
                live_position(&app),
                before,
                "{key:?}, one click {one_click}"
            );
        }
        assert!(window.taken.borrow().is_empty(), "→ moved in the grid");
        arrow(&window, &mut app, Key::Enter);
        let after = live_position(&app);
        assert!(after.is_some() && after != before, "one click {one_click}");
    }
}

#[test]
fn programa_keeps_its_place_and_its_window_after_a_restart() {
    use super::view::{ProgramaIntent as Intent, ProgramaPlace as Place};
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("patmos.db");
    let library = patmos_library::Library::open(&path).expect("library");
    let (mut app, _) = app_on(library);
    assert_eq!(app.programa.place, Place::Panel);
    app.toggle_flag(super::Flag::Panel);
    app.apply_programa(vec![Intent::Place(Place::Under)]);
    assert!(
        app.ui.state.visibility.panel,
        "choosing a minimized panel opens it"
    );
    app.apply_programa(vec![Intent::Window([40.0, 50.0, 400.0]), Intent::Released]);
    app.flush_writes();
    drop(app);

    let restarted = restart(&path);
    assert_eq!(restarted.programa.place, Place::Under);
    assert_eq!(restarted.programa.window, Some([40.0, 50.0, 400.0]));
}

/// A run order with a song, a section header, a two-fit deck and a video.
fn mixed_event() -> (
    super::PatmosApp,
    patmos_library::ItemId,
    patmos_library::ItemId,
    patmos_library::ItemId,
) {
    let dir = tempfile::tempdir().expect("temp dir");
    let picture = dir.path().join("a.png");
    image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
        .save(&picture)
        .expect("png");
    let clip = dir.path().join("clip.mp4");
    std::fs::write(&clip, b"not-a-real-video").expect("video");
    let mut library = patmos_library::Library::open_in_memory().expect("library");
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
    let event = crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
    library = event.library;
    let event = event.event.id;
    let song = library
        .add_song(&crate::operator::sample_song())
        .expect("song");
    let picture = library.import_media(&picture).expect("picture");
    let clip = library.import_media(&clip).expect("clip");
    let first = library.add_item(event, song).expect("song item");
    library
        .add_section(event, "Palavra", None)
        .expect("section");
    let deck = library
        .add_deck_item(event, "Fotos", &[picture])
        .expect("deck");
    let video = library.add_video_item(event, clip).expect("video item");
    let (app, _) = app_on(library);
    (app, first, deck, video)
}

/// 15-ux/12: Ctrl/Cmd + → opens the next item from a song, a deck and a video, passes over a
/// section header, stops at the end, and changes nothing on the wall.
#[test]
fn the_next_item_opens_from_the_keyboard_and_never_goes_on_air_by_itself() {
    let (mut app, first, deck, video) = mixed_event();
    let ctx = egui::Context::default();
    app.select_item(first);
    app.go_live(first, 0, &ctx);
    let wall = |app: &super::PatmosApp| {
        super::shared::with_shared(&app.shared, |shared| (app.live, shared.fade.to.clone()))
    };
    let before = wall(&app);
    for (forward, open) in [
        (true, deck),
        (true, video),
        (true, video),
        (false, deck),
        (false, first),
        (false, first),
    ] {
        let key = if forward {
            egui::Key::ArrowRight
        } else {
            egui::Key::ArrowLeft
        };
        let mut actions = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::ModifiersChanged(egui::Modifiers::COMMAND),
                    egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::COMMAND,
                    },
                ],
                ..Default::default()
            },
            |ui| actions.extend(super::keys::take_commands(ui, true, false)),
        )
        .drop_without_applying_deltas();
        // Let go, or egui reads the next press of the same arrow as a repeat.
        ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                }],
                ..Default::default()
            },
            |_| {},
        )
        .drop_without_applying_deltas();
        assert_eq!(actions, vec![super::keys::KeyAction::OpenItem { forward }]);
        app.open_step(forward, &ctx);
        assert_eq!(app.selection_item(), Some(open), "forward {forward}");
        assert_eq!(wall(&app), before, "the wall changed");
    }
}

/// 15-ux/63: moving on while frozen leaves the mark on the wall's slide.
#[test]
fn moving_on_while_frozen_keeps_the_mark_on_the_wall_s_slide() {
    let (mut app, item, _) = two_songs();
    let ctx = egui::Context::default();
    app.select_item(item);
    app.go_live(item, 0, &ctx);
    app.toggle_freeze(&ctx);
    assert_eq!(app.held_row(), Some(0));
    app.go_live(item, 1, &ctx);
    app.sync_frozen_mark();
    assert_eq!(app.held_row(), Some(0), "the mark followed the live slide");
    assert_eq!(app.live_place().map(|(row, _)| row), Some(1));
    app.toggle_freeze(&ctx);
    assert_eq!(app.held_row(), None);
}

/// 15-ux/64: only F3 lifts Preto. A song, a deck and a video put on air from the computer or
/// the phone wait behind it, and the notice bar is told to say so.
#[test]
fn what_goes_on_air_while_black_waits_behind_it() {
    let (mut app, song, deck, video) = mixed_event();
    let ctx = egui::Context::default();
    let black = |app: &super::PatmosApp| {
        super::shared::with_shared(&app.shared, |shared| {
            (super::shared::output_blacked(shared), shared.black_waiting)
        })
    };
    app.go_live(song, 0, &ctx);
    super::keys::apply_command(
        &app.shared,
        patmos_core::Command::ToggleBlack,
        &ctx,
        app.output_id,
    );
    assert_eq!(black(&app), (true, false));
    for item in [deck, video, song] {
        app.go_live(item, 0, &ctx);
        assert_eq!(black(&app), (true, true), "from the computer: {item:?}");
    }
    for item in [deck, video, song] {
        phone(
            &mut app,
            patmos_remote::RemoteCommand::GoLive {
                item: item.0,
                row: 0,
            },
            &ctx,
        );
        assert_eq!(app.live, Some(item));
        assert_eq!(black(&app), (true, true), "from the phone: {item:?}");
    }
}

/// 15-ux/68: leaving with marks offers them back; with none, or after another recording, not.
#[test]
fn leaving_a_recording_offers_its_marks_back() {
    use super::recording::RecordingAction::{Cancel, Mark, Start};
    let (mut app, item, _) = two_songs();
    let ctx = egui::Context::default();
    app.select_item(item);
    app.open_recording();
    app.apply_recording_action(Cancel);
    assert!(
        app.recording.is_none() && app.notice.is_none(),
        "nothing to give back"
    );

    let mark = |app: &mut super::PatmosApp| {
        app.open_recording();
        let at = std::time::Instant::now();
        app.apply_recording_action(Start(at));
        app.apply_recording_action(Mark(at + std::time::Duration::from_secs(3)));
        app.apply_recording_action(Cancel);
    };
    mark(&mut app);
    assert!(app.recording.is_none());
    assert_eq!(app.notice.as_deref(), Some("Gravação descartada"));
    assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    app.apply_notice_action(&ctx);
    assert!(
        app.recording.is_some() && app.notice.is_none(),
        "the view came back"
    );
    app.apply_recording_action(Cancel);
    assert_eq!(
        app.notice.as_deref(),
        Some("Gravação descartada"),
        "the mark came back with it"
    );

    app.open_recording();
    app.apply_recording_action(Cancel);
    app.undo_discarded_recording();
    assert!(app.recording.is_none(), "another recording started since");
}

/// 15-ux/65: "." blacks the screen as B does, from the operator window.
#[test]
fn a_clicker_s_blank_key_blacks_the_screen_from_both_windows() {
    let (mut app, item, _) = two_songs();
    let ctx = egui::Context::default();
    app.select_item(item);
    app.go_live(item, 0, &ctx);
    let black = |app: &super::PatmosApp| {
        super::shared::with_shared(&app.shared, |shared| super::shared::output_blacked(shared))
    };
    let dot = || egui::Event::Key {
        key: egui::Key::Period,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    run_keys(&mut app, vec![dot()]);
    assert!(black(&app), "from the operator window");
}

/// 15-ux/45: the live video stays under Programa while the centre shows another item.
#[test]
fn the_live_video_stays_under_programa_with_another_item_open() {
    let (mut app, song, _, video) = mixed_event();
    let ctx = egui::Context::default();
    app.select_item(video);
    app.go_live(video, 0, &ctx);
    app.select_item(song);
    let state = app.live_rows_state().expect("something is live");
    assert!(state.video.is_some(), "{state:?}");
    assert!(state.rows.is_empty());
}
