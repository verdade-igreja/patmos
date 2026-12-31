//! Design screen `today-panels`: today's floating panels and sheets, over the live fixture window.
//!
//! One state per panel, drawn by [`super::super::view::frame`] at 1920×1080. Lyric text is invented.

use eframe::egui;
use patmos_core::announce::{AnnounceMotion, AnnouncePos};
use patmos_core::{Encaixe, Rgba, Section, Song, Step, Template, VerticalPosition};

use super::super::view::{self, Busy, Floating, FrameIn, OpenItem};
use super::{Frame, Screen};
use crate::i18n::Tr;
use crate::operator::section_name;

pub(super) const FRAMES: &[Frame] = &[Frame {
    w: 1920.0,
    h: 1080.0,
    tag: "1080",
}];

const STATES: &[&str] = &[
    "songs",
    "songs-detail",
    "slides",
    "media",
    "song-editor",
    "song-editor-new",
    "arrangement",
    "announcements",
    "text-models",
    "run-new",
    "run-open",
    "run-types",
    "run-template",
    "phone",
    "obs",
    "sound",
    "output",
    "updates",
    "backup",
    "plugins",
    "plugins-off",
    "fundos-animados",
    "fundo-sheet",
    "emet-new",
    "emet",
    "emet-busy",
    "emet-refused",
    "recording",
];

pub(super) const SCREEN: Screen = Screen {
    name: "today-panels",
    states: STATES,
    frames: FRAMES,
    draw,
};

const WINDOW: view::Visibility = view::Visibility {
    panel: true,
    live_monitor: true,
    strip: true,
    graph: false,
    fundos: true,
    fundos_rows: 1,
    preview: false,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    with_live(&tr, |base| match state {
        "songs" => songs(ui, &tr, false, base),
        "songs-detail" => songs(ui, &tr, true, base),
        "slides" => slides(ui, &tr, base),
        "media" => media(ui, &tr, base),
        "song-editor" => song_editor(ui, &tr, base),
        "song-editor-new" => song_editor_new(ui, &tr, base),
        "arrangement" => arrangement(ui, &tr, base),
        "announcements" => announcements(ui, &tr, base),
        "text-models" => text_models(ui, &tr, base),
        "run-new" => run_new(ui, &tr, base),
        "run-open" => run_open(ui, &tr, base),
        "run-types" => run_types(ui, &tr, base),
        "run-template" => run_template(ui, &tr, base),
        "phone" => phone(ui, &tr, base),
        "obs" => obs(ui, &tr, base),
        "sound" => sound(ui, &tr, base),
        "output" => output(ui, &tr, base),
        "updates" => updates(ui, &tr, base),
        "backup" => backup(ui, &tr, base),
        "plugins" => plugins(ui, &tr, base, true),
        "plugins-off" => plugins(ui, &tr, base, false),
        "fundos-animados" => fundos_animados(ui, &tr, base),
        "fundo-sheet" => fundo_sheet(ui, &tr, base),
        "emet-new" => emet(ui, &tr, base, EmetState::New),
        "emet" => emet(ui, &tr, base, EmetState::Done),
        "emet-busy" => emet(ui, &tr, base, EmetState::Busy),
        "emet-refused" => emet(ui, &tr, base, EmetState::Refused),
        "recording" => recording(ui, &tr, base),
        other => panic!("design screen today-panels has no state {other}"),
    });
}

pub(super) fn with_live<R>(tr: &Tr, show: impl FnOnce(FrameIn<'_>) -> R) -> R {
    super::main_screen::with_fixture(tr, true, show)
}

#[derive(Default)]
pub(super) struct Over<'a> {
    pub settings: Option<view::SettingsPage>,
    pub setup: Option<view::SetupPage>,
    pub editor: Option<view::SetupEditor>,
    pub fundo: Option<view::PluginsIn>,
    pub text_models: Option<view::ModelState<'a>>,
    pub library: Option<view::LibraryState<'a>>,
    pub page: Option<view::Page>,
    pub song_editor: Option<view::EditorState<'a>>,
    pub song_page: Option<view::SongPageState<'a>>,
    pub arrangement: Option<view::ArrangementState<'a>>,
    pub recording: Option<view::RecordingState<'a>>,
    pub announcing: bool,
    pub marks: view::Marks,
}

pub(super) fn paint(
    ui: &mut egui::Ui,
    tr: &Tr,
    base: FrameIn<'_>,
    busy: Busy,
    floating: Floating,
    over: Over<'_>,
) {
    let settings_nav = over.settings.as_ref().and_then(|page| {
        floating
            .topic()
            .and_then(view::row_of)
            .map(|chosen| fixture_nav(tr, chosen, page))
    });
    let mut marks = over.marks;
    if let Some(nav) = &settings_nav {
        marks.alert = nav.alert();
        marks.obs_warning = nav.mark(view::SettingsRow::Obs).status == view::Status::Broken;
        marks.update = nav.mark(view::SettingsRow::Updates).status == view::Status::Look;
        marks.phone = (nav.mark(view::SettingsRow::Phone).status == view::Status::Ok).then_some(1);
    }
    let bar = view::BarState {
        floating,
        recording: busy == Busy::Recording,
        announcing: over.announcing,
        on_output: base.bar.on_output || over.announcing,
        marks,
        ..base.bar
    };
    let input = FrameIn {
        find_any: base.find_any,
        bar,
        notice: base.notice,
        notice_warning: base.notice_warning,
        progress: base.progress,
        notice_action: base.notice_action,
        monitors: base.monitors,
        live_rows: base.live_rows.clone(),
        viewer: base.viewer,
        floating,
        settings: over.settings,
        settings_nav,
        size_choice: view::SizeChoice::Auto,
        setup: over.setup,
        editor: over.editor,
        fundo: over.fundo,
        text_models: over.text_models,
        library: over.library,
        page: over.page,
        song_editor: over.song_editor,
        song_page: over.song_page,
        new_song: None,
        compare: None,
        arrangement: over.arrangement,
        dialog: false,
        run_order: base.run_order,
        open_item: base.open_item,
        song: base.song,
        backgrounds: base.backgrounds,
        bg_preview: base.bg_preview,
        start: base.start,
        recording: over.recording,
    };
    let centre = view::Centre {
        open: OpenItem::Song,
        busy,
        page: input.page.is_some(),
        fundos_expanded: false,
    };
    let _ = view::frame(ui, WINDOW, centre, tr, &input);
}

fn english(tr: &Tr) -> bool {
    tr.lang() == "en"
}

/// The Configurações list for a design state. The open page overrides its own row so the
/// word beside the list agrees with the body; the other rows stay a quiet service.
fn fixture_nav(tr: &Tr, chosen: view::SettingsRow, page: &view::SettingsPage) -> view::Nav {
    let en = english(tr);
    let mut marks = std::array::from_fn(|_| view::RowMark::off());
    marks[view::SettingsRow::Output.index()] = view::RowMark {
        word: Some(if en { "Projector" } else { "Projetor" }.to_owned()),
        status: view::Status::Ok,
    };
    marks[view::SettingsRow::Sound.index()] = view::RowMark {
        word: Some(if en { "Sound desk" } else { "Mesa de som" }.to_owned()),
        status: view::Status::Ok,
    };
    marks[view::SettingsRow::Phone.index()] = view::RowMark {
        word: Some(tr.t("settings-row-off")),
        status: view::Status::Off,
    };
    marks[view::SettingsRow::Obs.index()] = view::RowMark {
        word: Some(tr.t("settings-row-obs-down")),
        status: view::Status::Broken,
    };
    marks[view::SettingsRow::Emet.index()] = view::RowMark {
        word: Some(tr.t("settings-row-emet-down")),
        status: view::Status::Off,
    };
    marks[view::SettingsRow::Plugins.index()] = view::RowMark {
        word: Some(super::plugins::LOOKS.len().to_string()),
        status: view::Status::Off,
    };
    marks[view::SettingsRow::Updates.index()] = view::RowMark {
        word: Some(tr.t("settings-row-updates-new")),
        status: view::Status::Look,
    };
    match page {
        view::SettingsPage::Phone(phone) if phone.on => {
            marks[view::SettingsRow::Phone.index()] = view::RowMark {
                word: Some(tr.t_args("settings-row-phone-on", &[("n", "1".to_owned())])),
                status: view::Status::Ok,
            };
        }
        view::SettingsPage::Obs(obs) if !obs.on => {
            marks[view::SettingsRow::Obs.index()] = view::RowMark::off();
        }
        view::SettingsPage::Obs(obs) if obs.tone == view::Tone::Good => {
            marks[view::SettingsRow::Obs.index()] = view::RowMark {
                word: Some(tr.t("settings-row-connected")),
                status: view::Status::Ok,
            };
        }
        view::SettingsPage::Emet(emet)
            if matches!(emet.connection, view::EmetConnection::Yes { .. }) =>
        {
            marks[view::SettingsRow::Emet.index()] = view::RowMark {
                word: Some(tr.t("settings-row-connected")),
                status: view::Status::Ok,
            };
        }
        view::SettingsPage::Updates(updates)
            if !matches!(
                updates.state,
                view::UpdateState::Available { .. }
                    | view::UpdateState::Confirming { .. }
                    | view::UpdateState::Downloading { .. }
                    | view::UpdateState::Ready
            ) =>
        {
            marks[view::SettingsRow::Updates.index()] = view::RowMark {
                word: Some(tr.t("settings-row-updates-ok")),
                status: view::Status::Off,
            };
        }
        _ => {}
    }
    view::Nav { chosen, marks }
}

pub(super) fn topic(topic: view::Topic) -> Floating {
    let mut floating = Floating::default();
    floating.open_topic(topic);
    floating
}

fn sheet(sheet: view::Sheet) -> Floating {
    let mut floating = Floating::default();
    floating.open_sheet(sheet);
    floating
}

fn songs(ui: &mut egui::Ui, tr: &Tr, detail_open: bool, base: FrameIn<'_>) {
    let titles = owned(song_titles(english(tr)));
    let artists = owned(song_artists(english(tr)));
    let tags = vec![Vec::new(); titles.len()];
    let mut on = vec![false; titles.len()];
    let mut in_run = vec![false; titles.len()];
    in_run[0] = true;
    in_run[1] = true;
    // The song clicked is the one chosen; it shows beside the list.
    on[2] = detail_open;
    let rows = text_rows(&titles, &artists, &tags, &on, &in_run);
    let versions = owned(version_names(english(tr)));
    let lines = acoustic(english(tr));
    let (verse, chorus) = if english(tr) {
        ("Verse", "Chorus")
    } else {
        ("Verso", "Refrão")
    };
    // Short section labels, the form the song already stores beside the long name.
    let slides: Vec<view::SongPageSlide> = lines
        .chunks(2)
        .enumerate()
        .map(|(index, pair)| view::SongPageSlide {
            caption: format!(
                "{} · {}",
                index + 1,
                if index % 2 == 0 { &verse } else { &chorus }
            ),
            text: pair.join("\n"),
            row: index,
        })
        .collect();
    let arrangement = "V1 · C · V2 · C · B · C";
    let line = format!(
        "{} · {}",
        artists[2],
        tr.t_count("preview-slides", slides.len())
    );
    let hint = tr.t("lib-hint-songs");
    let targets = owned(run_sections(english(tr)));
    let library = view::LibraryState {
        reveal: None,
        select_search: false,
        groups: &[],
        found: None,
        kind: view::RunLibrary::Songs,
        targets: &targets,
        target: Some(1),
        search: "",
        rows: &rows,
        playlists: &[],
        counts: &[],
        total: 0,
        collection: None,
        filter: 0,
        naming: None,
        marked: usize::from(detail_open),
        locked: false,
        empty: "",
        action: None,
        focus_search: false,
        preview: detail_open.then(|| view::DetailState {
            title: &titles[2],
            line: &line,
            versions: &versions,
            looking: 1,
            arrangement,
            slides: &slides,
            found: None,
            rename: None,
        }),
        hint: &hint,
        plain: detail_open,
        announce: None,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Songs),
        Over {
            library: Some(library),
            ..Over::default()
        },
    );
}

fn slides(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let titles = owned(deck_titles(english(tr)));
    let tags = vec![Vec::new(); titles.len()];
    let on = vec![false; titles.len()];
    let rows = thumb_rows(&titles, &tags, &on, &[], &[]);
    let hint = tr.t("lib-hint-slides");
    let library = view::LibraryState {
        reveal: None,
        select_search: false,
        groups: &[],
        found: None,
        kind: view::RunLibrary::Slides,
        targets: &[],
        target: None,
        search: "",
        rows: &rows,
        playlists: &[],
        counts: &[],
        total: 0,
        collection: None,
        filter: 0,
        naming: None,
        marked: 0,
        locked: false,
        empty: "",
        action: None,
        focus_search: false,
        preview: None,
        hint: &hint,
        plain: false,
        announce: None,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Slides),
        Over {
            library: Some(library),
            ..Over::default()
        },
    );
}

fn media(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let titles = owned(media_titles(english(tr)));
    let playlists = owned(playlist_names(english(tr)));
    let used = tr.t("lib-used");
    let mut tags = vec![Vec::new(); titles.len()];
    tags[0].push(used);
    let mut on = vec![false; titles.len()];
    // Two playlists. Membership is a flag per playlist. Each tile gets a generated picture.
    let membership: Vec<Vec<bool>> = vec![
        vec![true, false],
        vec![true, false],
        vec![false, true],
        vec![true, true],
        vec![false, false],
        vec![false, true],
        vec![true, false],
        vec![false, true],
    ];
    // The second tile is the one chosen; the first is already in the run order.
    on[1] = true;
    let pictures = media_pictures(ui.ctx(), titles.len());
    let rows = thumb_rows(&titles, &tags, &on, &membership, &pictures);
    let counts: Vec<usize> = (0..playlists.len())
        .map(|list| membership.iter().filter(|row| row[list]).count())
        .collect();
    let hint = titles[1].clone();
    let library = view::LibraryState {
        reveal: None,
        select_search: false,
        groups: &[],
        found: None,
        kind: view::RunLibrary::Media,
        targets: &[],
        target: None,
        search: "",
        rows: &rows,
        playlists: &playlists,
        counts: &counts,
        total: titles.len(),
        collection: None,
        filter: 0,
        naming: None,
        marked: 1,
        locked: false,
        empty: "",
        action: None,
        focus_search: false,
        preview: None,
        hint: &hint,
        plain: true,
        announce: None,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Media),
        Over {
            library: Some(library),
            ..Over::default()
        },
    );
}

fn song_editor(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let song = house_song(english(tr));
    let text = patmos_core::to_text(&song);
    let slides = editor_slides(tr, &song);
    let version = if english(tr) {
        "Acoustic".to_owned()
    } else {
        "Acústica".to_owned()
    };
    let title = tr.t("song-editor-edit");
    let hint = tr.t("song-editor-version-new");
    let state = view::EditorState {
        title: &title,
        mode: view::EditorMode::Edit,
        name: &song.title,
        artist: &song.artist,
        version: &version,
        version_hint: &hint,
        text: &text,
        lines: 2,
        header_editable: false,
        songs: None,
        picked: None,
        slides: &slides,
        graph: Some((&song, song.arrangement.as_slice())),
        problem: None,
        can_save: true,
        confirm_discard: false,
        focus_first: false,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        Floating::default(),
        Over {
            page: Some(view::Page::SongEditor),
            song_editor: Some(state),
            ..Over::default()
        },
    );
}

fn song_editor_new(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let title = tr.t("song-editor-new");
    let hint = tr.t("song-editor-version-first");
    let problem = tr.t("song-error-empty-title");
    let state = view::EditorState {
        title: &title,
        mode: view::EditorMode::NewSong,
        name: "",
        artist: "",
        version: "",
        version_hint: &hint,
        text: "",
        lines: 2,
        header_editable: true,
        songs: None,
        picked: None,
        slides: &[],
        graph: None,
        problem: Some(&problem),
        can_save: false,
        confirm_discard: false,
        focus_first: false,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        Floating::default(),
        Over {
            page: Some(view::Page::SongEditor),
            song_editor: Some(state),
            ..Over::default()
        },
    );
}

fn arrangement(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let chips: Vec<String> = ["V1", "C", "V2", "C", "B", "C", "V1"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let sections = arrangement_sections(english(tr));
    let state = view::ArrangementState {
        chips: &chips,
        // The second chip, "C".
        selected: Some(1),
        can_earlier: true,
        can_later: true,
        can_remove: true,
        sections: &sections,
        adding: false,
        problem: None,
        can_save: true,
        is_item: true,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        Floating::default(),
        Over {
            page: Some(view::Page::Arrangement),
            arrangement: Some(state),
            ..Over::default()
        },
    );
}

fn announcements(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let en = english(tr);
    let names = owned(announce_names(en));
    let details = owned(announce_details(en));
    let on = [true, false, false, false, false];
    let tags = vec![Vec::new(); names.len()];
    let in_run = vec![false; names.len()];
    let mut rows = text_rows(&names, &details, &tags, &on, &in_run);
    rows[1].live = true;
    let body = if en {
        "The front doors stay open until the end of the blessing."
    } else {
        "As portas da frente ficam abertas até o fim da bênção."
    };
    let hint = tr.t("an-hint");
    let target = if en {
        "Notices".to_owned()
    } else {
        "Avisos".to_owned()
    };
    let targets = vec![target];
    let edit = view::AnnounceEdit {
        chosen: true,
        name: &names[0],
        text: body,
        pos: AnnouncePos::Bottom,
        motion: AnnounceMotion::Still,
        secs: Some(30),
    };
    let library = view::LibraryState {
        reveal: None,
        select_search: false,
        groups: &[],
        found: None,
        kind: view::RunLibrary::Announcements,
        targets: &targets,
        target: Some(0),
        search: "",
        rows: &rows,
        playlists: &[],
        counts: &[],
        total: 0,
        collection: None,
        filter: 0,
        naming: None,
        marked: 1,
        locked: false,
        empty: "",
        action: None,
        focus_search: false,
        preview: None,
        hint: &hint,
        plain: false,
        announce: Some(edit),
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Announcements),
        Over {
            library: Some(library),
            announcing: true,
            ..Over::default()
        },
    );
}

fn text_models(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let (second, third) = if english(tr) {
        ("Footer".to_owned(), "Large".to_owned())
    } else {
        ("Rodapé".to_owned(), "Grande".to_owned())
    };
    let models = vec![
        view::ModelEntry {
            id: 1,
            name: "Padrão".to_owned(),
            songs: 12,
        },
        view::ModelEntry {
            id: 2,
            name: second.clone(),
            songs: 3,
        },
        view::ModelEntry {
            id: 3,
            name: third,
            songs: 0,
        },
    ];
    let file = if english(tr) {
        "table.png".to_owned()
    } else {
        "mesa.png".to_owned()
    };
    let media = vec![view::ModelMedia { id: 4, name: file }];
    let mut draft = Template::standard();
    draft.name = second;
    draft.position = VerticalPosition::Bottom;
    let status = tr.t("song-page-saved");
    // No picture texture: the preview paints the sample on the template colours only.
    let state = view::ModelState {
        models: &models,
        chosen: Some(2),
        new_name: None,
        draft: &draft,
        outline: (1.0 / 24.0, Rgba([0, 0, 0, 255])),
        shadow: ([0.04, 0.06], 0.12, Rgba([0, 0, 0, 180])),
        locked: false,
        can_delete: true,
        group: Some(view::ModelGroup::Text),
        status: &status,
        status_problem: false,
        problem: None,
        media: &media,
        long_sample: false,
        picture: None,
        picture_encaixe: Encaixe::Fit,
        picture_pixels: [0, 0],
        output_size: Some([1920, 1080]),
        confirm: None,
        focus_name: false,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        Floating::default(),
        Over {
            page: Some(view::Page::TextLook),
            text_models: Some(state),
            ..Over::default()
        },
    );
}

/// The "Roteiros" page on a fixed day (Sunday 27 Dec 2026): `start` chosen, its time.
fn orders_page(
    tr: &Tr,
    start: view::SetupStart,
    time: Option<usize>,
    other: &str,
) -> view::SetupPage {
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 27).unwrap_or_default();
    let en = english(tr);
    let (upcoming, past) = runs(tr, today);
    let copy_of = match start {
        view::SetupStart::Copy(id) => past
            .iter()
            .find(|run| run.id == id)
            .map(|run| (run.name.clone(), run.when.clone())),
        _ => None,
    };
    let name = match (start, en) {
        (view::SetupStart::Copy(_), true) => "Christmas night",
        (view::SetupStart::Copy(_), false) => "Noite de natal",
        (_, true) => "Sunday",
        (_, false) => "Domingo",
    };
    view::SetupPage::Orders(Box::new(view::SetupOrders {
        upcoming,
        past,
        templates: templates(en),
        start,
        copy_of,
        day: crate::session::run_day_long(tr, today, today),
        times: vec!["09:00".to_owned(), "18:00".to_owned()],
        time,
        other: other.to_owned(),
        other_bad: false,
        name: name.to_owned(),
        ready: true,
        confirm: None,
    }))
}

fn run_new(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = orders_page(tr, view::SetupStart::Template(1), Some(1), "");
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Event(view::EventTab::New)),
        Over {
            setup: Some(page),
            ..Over::default()
        },
    );
}

fn run_open(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = orders_page(tr, view::SetupStart::Copy(4), None, "19:30");
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Event(view::EventTab::Open)),
        Over {
            setup: Some(page),
            ..Over::default()
        },
    );
}

fn run_types(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = view::SetupPage::Templates(view::SetupTemplates {
        templates: templates(english(tr)),
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Event(view::EventTab::Types)),
        Over {
            setup: Some(page),
            ..Over::default()
        },
    );
}

fn run_template(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let en = english(tr);
    let editor = view::SetupEditor {
        name: if en {
            "Sunday".to_owned()
        } else {
            "Domingo".to_owned()
        },
        sections: owned(editor_sections(en)),
        times: vec!["09:00".to_owned(), "18:00".to_owned()],
        checks: owned(editor_checks(en)),
        bad_times: vec![false, false],
        can_save: true,
        error: None,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        sheet(view::Sheet::RunTemplate),
        Over {
            editor: Some(editor),
            ..Over::default()
        },
    );
}

fn phone(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let name = if english(tr) {
        "Worship phone".to_owned()
    } else {
        "Celular do louvor".to_owned()
    };
    // The pairing QR is a texture the remote builds. None leaves that square out.
    let page = view::SettingsPage::Phone(view::PhoneIn {
        on: true,
        status: view::phone_status(tr, true, 1),
        pairing_url: Some("http://192.168.0.15:7171/?pair=482913".to_owned()),
        qr: None,
        addresses: vec!["192.168.0.15".to_owned(), "10.0.0.8".to_owned()],
        chosen: Some(0),
        no_address: None,
        paired: vec![view::PairedPhone {
            id: 3,
            name,
            seen: tr.t_args("remote-seen-seconds", &[("n", "4".to_owned())]),
        }],
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Phone),
        Over {
            settings: Some(page),
            marks: view::Marks {
                phone: Some(1),
                ..view::Marks::default()
            },
            ..Over::default()
        },
    );
}

fn obs(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let en = english(tr);
    let (during, after, idle) = if en {
        ("Service", "Notices", "Background")
    } else {
        ("Culto", "Avisos", "Fundo")
    };
    let lyrics = tr.t("obs-lyrics");
    let media = tr.t("obs-media");
    let page = view::SettingsPage::Obs(view::ObsIn {
        on: true,
        host: "192.168.0.20".to_owned(),
        port: "4455".to_owned(),
        password: "culto-local".to_owned(),
        status: tr.t_args("obs-status-connected", &[("version", "31.0.2".to_owned())]),
        tone: view::Tone::Good,
        missing_input: None,
        media_input: if en {
            "Patmos video".to_owned()
        } else {
            "Patmos vídeo".to_owned()
        },
        scenes: vec![during.to_owned(), after.to_owned(), idle.to_owned()],
        scene_during: during.to_owned(),
        scene_after: after.to_owned(),
        can_test: true,
        links: view::ObsLinks {
            remote_on: true,
            has_link: true,
            pages: vec![
                view::LinkPage {
                    label: lyrics,
                    urls: vec![
                        "http://192.168.0.15:7171/obs/lyrics?t=fixture".to_owned(),
                        "http://10.0.0.8:7171/obs/lyrics?t=fixture".to_owned(),
                    ],
                },
                view::LinkPage {
                    label: media,
                    urls: vec!["http://192.168.0.15:7171/obs/media?t=fixture".to_owned()],
                },
            ],
            keep_note: false,
            no_address: None,
        },
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Obs),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}

fn sound(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let (hdmi, mixer) = if english(tr) {
        ("TV HDMI", "Sound desk")
    } else {
        ("HDMI da TV", "Mesa de som")
    };
    let page = view::SettingsPage::Sound(view::SoundIn {
        devices: vec![
            view::DeviceChoice {
                name: None,
                label: tr.t("sound-default"),
            },
            view::DeviceChoice {
                name: Some("hdmi".to_owned()),
                label: hdmi.to_owned(),
            },
            view::DeviceChoice {
                name: Some("mixer".to_owned()),
                label: mixer.to_owned(),
            },
        ],
        selected: Some(2),
        loading: false,
        volume: 0.75,
        percent: 75,
        test: true,
        muted: false,
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Sound),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}

fn output(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let (main, projector) = if english(tr) {
        ("Main display", "Projector")
    } else {
        ("Tela principal", "Projetor")
    };
    let page = view::SettingsPage::Output(view::OutputIn {
        windowed: false,
        monitor: 1,
        lyric_fade_ms: 180,
        lyric_smooth: true,
        screens: vec![
            view::OutputScreen {
                name: main.to_owned(),
                width: 1920,
                height: 1080,
            },
            view::OutputScreen {
                name: projector.to_owned(),
                width: 1920,
                height: 1080,
            },
        ],
        test_on: false,
        output_open: true,
        program_only: false,
        resume_live: false,
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Output),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}

fn backup(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = view::SettingsPage::Backup(view::BackupIn {
        last: Some("27/12/2026 09:40".to_owned()),
        note: Some(view::BackupNote::Ready),
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Backup),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}

fn updates(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let notes = if english(tr) {
        "The run order remembers the last section.\nA phone that drops off comes back without a new code."
    } else {
        "O roteiro lembra a última seção.\nUm celular que cai volta sem um código novo."
    };
    let page = view::SettingsPage::Updates(view::UpdatesIn {
        current: "0.9.2".to_owned(),
        state: view::UpdateState::Available {
            version: "0.9.4".to_owned(),
            notes: notes.to_owned(),
            installable: true,
        },
        check_on_open: true,
        has_log: true,
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Updates),
        Over {
            settings: Some(page),
            marks: view::Marks {
                update: true,
                ..view::Marks::default()
            },
            ..Over::default()
        },
    );
}

fn plugins(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>, on: bool) {
    // Today's page is the built Fundo animado page (part 11).
    let state = if on { "fundo" } else { "fundo-off" };
    let page = view::SettingsPage::Plugins(Box::new(super::plugins_built::fundo(tr, state)));
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Plugins),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}

/// The Fundos strip on Animados: "Novo fundo", then the book's looks (Raios de luz is live).
fn fundos_animados(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = super::plugins_built::fundo(tr, "fundo");
    let backgrounds = view::BackgroundsState {
        filter: Some(view::BackgroundsFilter::Made),
        looks: &page.tiles,
        ..base.backgrounds
    };
    paint(
        ui,
        tr,
        FrameIn {
            backgrounds,
            ..base
        },
        Busy::None,
        Floating::default(),
        Over::default(),
    );
}

/// "Editar…" from the strip: the fundo editor as a sheet over the main screen.
fn fundo_sheet(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let mut page = super::plugins_built::fundo(tr, "fundo-edit");
    page.in_sheet = true;
    paint(
        ui,
        tr,
        base,
        Busy::None,
        sheet(view::Sheet::Fundo),
        Over {
            fundo: Some(page),
            ..Over::default()
        },
    );
}

fn recording(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let lines = recording_lines(tr);
    let current = lines[2].slide.clone();
    let next = lines[3].slide.clone();
    let left = tr.t_args(
        "record-left",
        &[(
            "time",
            tr.t_args("slide-duration", &[("seconds", "3".to_owned())]),
        )],
    );
    let title = if english(tr) {
        "Open house"
    } else {
        "Casa aberta"
    };
    let state = view::RecordingState {
        title,
        mode: view::RecordingMode::MissingOnly,
        modes_enabled: true,
        phase: view::RecordingPhase::Marking,
        current: &current,
        next: Some(&next),
        countdown: Some(&left),
        lines: &lines,
        scroll_to: Some(2),
    };
    paint(
        ui,
        tr,
        base,
        Busy::Recording,
        Floating::default(),
        Over {
            recording: Some(state),
            ..Over::default()
        },
    );
}

fn text_rows<'a>(
    titles: &'a [String],
    details: &'a [String],
    tags: &'a [Vec<String>],
    on: &'a [bool],
    in_run: &'a [bool],
) -> Vec<view::LibraryRow<'a>> {
    titles
        .iter()
        .enumerate()
        .map(|(index, title)| view::LibraryRow {
            key: index as i64 + 1,
            title,
            detail: &details[index],
            found: None,
            tags: &tags[index],
            on: on[index],
            in_run: in_run[index],
            swatch: None,
            pixels: None,
            lists: &[],
            file: false,
            live: false,
        })
        .collect()
}

fn thumb_rows<'a>(
    titles: &'a [String],
    tags: &'a [Vec<String>],
    on: &'a [bool],
    membership: &'a [Vec<bool>],
    pictures: &'a [egui::TextureHandle],
) -> Vec<view::LibraryRow<'a>> {
    titles
        .iter()
        .enumerate()
        .map(|(index, title)| {
            let video = title.ends_with(".mp4");
            let swatch = match pictures.get(index) {
                Some(texture) => view::RunSwatch::Image(texture),
                None if video => view::RunSwatch::Film,
                None => view::RunSwatch::Pending,
            };
            view::LibraryRow {
                key: index as i64 + 1,
                title,
                detail: if video { "0:32" } else { "" },
                found: None,
                tags: &tags[index],
                on: on[index],
                in_run: false,
                swatch: Some(swatch),
                pixels: Some([1920, 1080]),
                lists: membership.get(index).map(Vec::as_slice).unwrap_or(&[]),
                file: true,
                live: false,
            }
        })
        .collect()
}

/// A two-colour gradient per file, from the theme, so the media screenshot shows pictures.
fn media_pictures(ctx: &egui::Context, count: usize) -> Vec<egui::TextureHandle> {
    let theme = patmos_kit::Theme::of(ctx);
    (0..count)
        .map(|index| {
            let (from, to) = picture_stops(&theme, index);
            ctx.load_texture(
                format!("design-library-media-{index}"),
                gradient(from, to),
                egui::TextureOptions::LINEAR,
            )
        })
        .collect()
}

fn picture_stops(theme: &patmos_kit::Theme, index: usize) -> (egui::Color32, egui::Color32) {
    let pairs = [
        (theme.accent.base, theme.surface.card),
        (theme.emphasis, theme.warm_fill),
        (theme.tones.positive.fill, theme.accent.bg),
        (theme.tones.danger.fill, theme.surface.panel),
        (theme.black_text, theme.surface.bg),
        (theme.status.partial, theme.accent.light),
        (theme.tones.accent.fill, theme.surface.control),
        (theme.status.good, theme.text.soft),
    ];
    pairs[index % pairs.len()]
}

fn gradient(from: egui::Color32, to: egui::Color32) -> egui::ColorImage {
    const W: usize = 64;
    const H: usize = 36;
    let mut pixels = Vec::with_capacity(W * H);
    let span = (W + H - 2) as f32;
    for y in 0..H {
        for x in 0..W {
            let t = (x as f32 + y as f32) / span;
            pixels.push(from.lerp_to_gamma(to, t));
        }
    }
    egui::ColorImage::new([W, H], pixels)
}

pub(super) fn editor_slides(tr: &Tr, song: &Song) -> Vec<view::EditorSlide> {
    let mut slides = Vec::new();
    for step in &song.arrangement {
        let Step::Section(index) = *step else {
            continue;
        };
        let Some(section) = song.sections.get(index) else {
            continue;
        };
        let heading = section_name(tr, index, section);
        for slide in section.slides_by(song.slide_rule) {
            slides.push(view::EditorSlide {
                heading: heading.clone(),
                text: slide.text,
                note: false,
            });
        }
    }
    slides
}

fn recording_lines(tr: &Tr) -> Vec<view::RecordingLine> {
    let en = english(tr);
    let (verse, chorus) = if en {
        ("Verse", "Chorus")
    } else {
        ("Verso", "Refrão")
    };
    let text = if en {
        [
            "The wind opens the door",
            "and the house grows still",
            "A light on the table",
            "waits for whoever comes",
            "Sing, house, sing",
            "the day has arrived",
        ]
    } else {
        [
            "O vento abre a porta",
            "e a casa fica em paz",
            "Uma luz na mesa",
            "espera quem chegar",
            "Canta, casa, canta",
            "o dia já chegou",
        ]
    };
    text.into_iter()
        .enumerate()
        .map(|(index, line)| view::RecordingLine {
            step: usize::from(index >= 4),
            heading: match index {
                0 => Some(verse.to_owned()),
                4 => Some(chorus.to_owned()),
                _ => None,
            },
            slide: view::RecordingSlide {
                text: line.to_owned(),
                markup: false,
            },
            duration: match index {
                0 => Some(tr.t_args("slide-duration", &[("seconds", "4".to_owned())])),
                1 => Some(tr.t_args("slide-duration", &[("seconds", "7".to_owned())])),
                _ => None,
            },
            countdown: None,
            current: index == 2,
        })
        .collect()
}

pub(super) fn house_song(en: bool) -> Song {
    let (title, artist, verse, chorus, bridge, verse_lines, chorus_lines, bridge_lines) = if en {
        (
            "Open house",
            "Courtyard Band",
            "Verse",
            "Chorus",
            "Bridge",
            [
                "The wind opens the door",
                "and the house grows still",
                "A light on the table",
                "waits for whoever comes",
            ],
            [
                "Sing, house, sing",
                "the day has arrived",
                "There is bread in the room",
                "and a place for two",
            ],
            ["No one stays outside", "when the table is set"],
        )
    } else {
        (
            "Casa aberta",
            "Banda do Pátio",
            "Verso",
            "Refrão",
            "Ponte",
            [
                "O vento abre a porta",
                "e a casa fica em paz",
                "Uma luz na mesa",
                "espera quem chegar",
            ],
            [
                "Canta, casa, canta",
                "o dia já chegou",
                "Há pão no meio da sala",
                "e lugar para os dois",
            ],
            ["Ninguém fica de fora", "quando a mesa está posta"],
        )
    };
    Song {
        title: title.to_owned(),
        artist: artist.to_owned(),
        key: "D".to_owned(),
        sections: vec![
            section("V1", verse, &verse_lines),
            section("C", chorus, &chorus_lines),
            section("B", bridge, &bridge_lines),
        ],
        arrangement: vec![
            Step::Section(0),
            Step::Section(1),
            Step::Section(0),
            Step::Section(1),
            Step::Section(2),
        ],
        ..Song::default()
    }
}

fn section(label: &str, name: &str, lines: &[&str]) -> Section {
    Section {
        label: label.to_owned(),
        name: name.to_owned(),
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    }
}

fn arrangement_sections(en: bool) -> Vec<view::ArrangementSection> {
    let rows: &[(&str, &str, &str)] = if en {
        &[
            ("V1", "Verse 1", "The wind opens the door"),
            ("V2", "Verse 2", "The light comes down the stairs"),
            ("C", "Chorus", "Sing, house, sing"),
            ("B", "Bridge", "No one stays outside"),
        ]
    } else {
        &[
            ("V1", "Verso 1", "O vento abre a porta"),
            ("V2", "Verso 2", "A luz desce a escada"),
            ("C", "Refrão", "Canta, casa, canta"),
            ("B", "Ponte", "Ninguém fica de fora"),
        ]
    };
    rows.iter()
        .map(|(label, name, line)| view::ArrangementSection {
            label: (*label).to_owned(),
            name: (*name).to_owned(),
            name_hint: (*name).to_owned(),
            first_line: (*line).to_owned(),
            menu: format!("{label}  {name}"),
        })
        .collect()
}

fn templates(en: bool) -> Vec<view::SetupEntry> {
    type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str]);
    let rows: &[Row<'_>] = if en {
        &[
            (
                "Sunday",
                &["09:00", "18:00"],
                &["Worship", "Word", "Notices", "Offering"],
            ),
            ("Wednesday", &["19:30"], &["Worship", "Word"]),
            ("Communion", &["10:00"], &["Worship", "Communion", "Word"]),
        ]
    } else {
        &[
            (
                "Domingo",
                &["09:00", "18:00"],
                &["Louvor", "Palavra", "Avisos", "Oferta"],
            ),
            ("Quarta", &["19:30"], &["Louvor", "Palavra"]),
            ("Ceia", &["10:00"], &["Louvor", "Ceia", "Palavra"]),
        ]
    };
    rows.iter()
        .enumerate()
        .map(|(index, (name, times, sections))| view::SetupEntry {
            id: index as i64 + 1,
            name: (*name).to_owned(),
            times: times.iter().map(|time| (*time).to_owned()).collect(),
            sections: sections
                .iter()
                .map(|section| (*section).to_owned())
                .collect(),
        })
        .collect()
}

/// The run orders of the list around `today`: two to come (the first open), five past.
fn runs(tr: &Tr, today: chrono::NaiveDate) -> (Vec<view::SetupRun>, Vec<view::SetupRun>) {
    let rows: [(&str, &str, i64, &str); 7] = if english(tr) {
        [
            ("Sunday service", "Sunday service", 0, "09:00"),
            ("Sunday evening", "Sunday evening", 0, "18:00"),
            ("Wednesday service", "Wednesday service", -4, "19:30"),
            ("Christmas night", "Christmas night", -3, "20:00"),
            ("Sunday service", "Sunday service", -7, "09:00"),
            ("Communion", "Communion", -7, "18:00"),
            ("Band rehearsal", "Band rehearsal", -9, ""),
        ]
    } else {
        [
            ("Culto de domingo", "", 0, "09:00"),
            ("Culto da noite", "", 0, "18:00"),
            ("Culto de quarta", "", -4, "19:30"),
            ("Noite de natal", "", -3, "20:00"),
            ("Culto de domingo", "", -7, "09:00"),
            ("Santa ceia", "", -7, "18:00"),
            ("Ensaio da banda", "", -9, ""),
        ]
    };
    let mut entries: Vec<(i64, view::SetupRun)> = rows
        .iter()
        .enumerate()
        .map(|(index, (name, _, offset, time))| {
            let day = today + chrono::Duration::days(*offset);
            let label = crate::session::run_day_label(tr, day, today);
            let when = if time.is_empty() {
                label
            } else {
                format!("{label} · {time}")
            };
            (
                *offset,
                view::SetupRun {
                    id: index as i64 + 1,
                    name: (*name).to_owned(),
                    when,
                    current: index == 0,
                },
            )
        })
        .collect();
    entries.sort_by_key(|(offset, run)| (-offset, run.id));
    let past = entries.split_off(2);
    (
        entries.into_iter().map(|(_, run)| run).collect(),
        past.into_iter().map(|(_, run)| run).collect(),
    )
}

fn owned<const N: usize>(items: [&str; N]) -> Vec<String> {
    items.into_iter().map(str::to_owned).collect()
}

fn song_titles(en: bool) -> [&'static str; 8] {
    if en {
        [
            "Open house",
            "Midday table",
            "Light on the stairs",
            "Door without a key",
            "Small river",
            "High window",
            "Bread on the table",
            "Clear night",
        ]
    } else {
        [
            "Casa aberta",
            "Mesa do meio-dia",
            "Luz na escada",
            "Porta sem chave",
            "Rio pequeno",
            "Janela alta",
            "Pão na mesa",
            "Noite clara",
        ]
    }
}

fn song_artists(en: bool) -> [&'static str; 8] {
    if en {
        [
            "Courtyard Band",
            "Square Choir",
            "Hill Voices",
            "Window Duo",
            "River Group",
            "Ridge Quartet",
            "Voice and Guitar",
            "Night Choir",
        ]
    } else {
        [
            "Banda do Pátio",
            "Coral da Praça",
            "Vozes do Morro",
            "Duo da Janela",
            "Grupo do Rio",
            "Quarteto da Serra",
            "Voz e Violão",
            "Coral da Noite",
        ]
    }
}

fn run_sections(en: bool) -> [&'static str; 3] {
    if en {
        ["Opening", "Singing", "Message"]
    } else {
        ["Abertura", "Louvor", "Palavra"]
    }
}

fn version_names(en: bool) -> [&'static str; 3] {
    if en {
        ["Original", "Acoustic", "Translation"]
    } else {
        ["Original", "Acústica", "Tradução"]
    }
}

fn acoustic(en: bool) -> [&'static str; 4] {
    if en {
        [
            "The wind opens the door",
            "the house grows still",
            "Sing, house, sing",
            "there is bread on the table",
        ]
    } else {
        [
            "O vento abre a porta",
            "a casa fica em paz",
            "Canta, casa, canta",
            "há pão na mesa",
        ]
    }
}

fn deck_titles(en: bool) -> [&'static str; 5] {
    if en {
        [
            "Service photos",
            "Weekly notices",
            "Baptism",
            "Communion",
            "Children",
        ]
    } else {
        [
            "Fotos do culto",
            "Avisos da semana",
            "Batismo",
            "Ceia",
            "Crianças",
        ]
    }
}

fn media_titles(en: bool) -> [&'static str; 8] {
    if en {
        [
            "Opening.mp4",
            "Notice.png",
            "Communion.png",
            "Choir.mp4",
            "Backdrop.png",
            "Children.mp4",
            "Reminder.png",
            "Rehearsal.mp4",
        ]
    } else {
        [
            "Abertura.mp4",
            "Recado.png",
            "Ceia.png",
            "Coro.mp4",
            "Fundo.png",
            "Crianças.mp4",
            "Aviso.png",
            "Ensaio.mp4",
        ]
    }
}

fn playlist_names(en: bool) -> [&'static str; 2] {
    if en {
        ["Service", "Children"]
    } else {
        ["Culto", "Infantil"]
    }
}

fn announce_details(en: bool) -> [&'static str; 5] {
    if en {
        [
            "bottom · still · 30 s",
            "bottom · scrolling",
            "top · still · 10 s",
            "bottom · still · 60 s",
            "middle · still",
        ]
    } else {
        [
            "embaixo · fixo · 30 s",
            "embaixo · rolando",
            "em cima · fixo · 10 s",
            "embaixo · fixo · 60 s",
            "no meio · fixo",
        ]
    }
}

fn announce_names(en: bool) -> [&'static str; 5] {
    if en {
        [
            "Front doors open",
            "Nursery in hall 2",
            "Coffee after the service",
            "Street parking",
            "Today's offering",
        ]
    } else {
        [
            "Portas da frente abertas",
            "Berçário no salão 2",
            "Café depois do culto",
            "Estacionamento da rua",
            "Oferta de hoje",
        ]
    }
}

fn editor_sections(en: bool) -> [&'static str; 4] {
    if en {
        ["Opening", "Singing", "Message", "Sending"]
    } else {
        ["Abertura", "Louvor", "Palavra", "Envio"]
    }
}

fn editor_checks(en: bool) -> [&'static str; 3] {
    if en {
        ["Pulpit microphone", "Projector on", "Notices on the table"]
    } else {
        ["Microfone do púlpito", "Projetor ligado", "Avisos na mesa"]
    }
}

#[derive(Clone, Copy, PartialEq)]
enum EmetState {
    /// Nothing typed yet: the first visit on a new computer.
    New,
    /// Connected, the next services listed, the first one chosen, lyrics just downloaded.
    Done,
    /// A download running.
    Busy,
    /// Emet refused the token.
    Refused,
}

/// Configurações → Emet, from part 11's fixture. Every name and address is invented.
fn emet(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>, state: EmetState) {
    let fixture = match state {
        EmetState::New => "-new",
        EmetState::Done => "-done",
        EmetState::Busy => "-working",
        EmetState::Refused => "-refused",
    };
    let page = view::SettingsPage::Emet(super::plugins_built::emet_page(fixture, english(tr)));
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Emet),
        Over {
            settings: Some(page),
            ..Over::default()
        },
    );
}
