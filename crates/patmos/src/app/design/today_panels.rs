//! Design screen `today-panels`: today's floating panels and sheets, over the live fixture window.
//!
//! One state per panel, drawn by [`super::super::view::frame`] at 1920×1080. Lyric text is invented.

use std::time::Instant;

use eframe::egui;
use patmos_core::announce::{AnnounceMotion, AnnouncePos};
use patmos_core::{Encaixe, Rgba, Section, Song, Step, Template, VerticalPosition};

use super::super::view::{self, Busy, Floating, FrameIn, OpenItem};
use super::{Frame, Screen};
use crate::i18n::Tr;
use crate::operator::section_name;
use crate::session::format_event_date;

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
    "diagnostics",
    "updates",
    "plugins",
    "plugins-off",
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
        "diagnostics" => diagnostics(ui, &tr, base),
        "updates" => updates(ui, &tr, base),
        "plugins" => plugins(ui, &tr, base, true),
        "plugins-off" => plugins(ui, &tr, base, false),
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
    pub announcements: Option<view::AnnounceState<'a>>,
    pub setup: Option<view::SetupPage>,
    pub editor: Option<view::SetupEditor>,
    pub text_models: Option<view::ModelState<'a>>,
    pub library: Option<view::LibraryState<'a>>,
    pub detail: Option<view::DetailState<'a>>,
    pub song_editor: Option<view::EditorState<'a>>,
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
    let bar = view::BarState {
        floating,
        recording: busy == Busy::Recording,
        announcing: over.announcing,
        marks: over.marks,
        ..base.bar
    };
    let input = FrameIn {
        bar,
        notice: base.notice,
        notice_warning: base.notice_warning,
        monitors: base.monitors,
        next_heading: base.next_heading,
        viewer: base.viewer,
        floating,
        settings: over.settings,
        announcements: over.announcements,
        setup: over.setup,
        editor: over.editor,
        text_models: over.text_models,
        library: over.library,
        detail: over.detail,
        song_editor: over.song_editor,
        arrangement: over.arrangement,
        dialog: false,
        run_order: base.run_order,
        open_item: base.open_item,
        song: base.song,
        backgrounds: base.backgrounds,
        bg_preview: base.bg_preview,
        recording: over.recording,
    };
    let centre = view::Centre {
        open: OpenItem::Song,
        busy,
        page: false,
    };
    let _ = view::frame(ui, WINDOW, centre, tr, &input);
}

fn english(tr: &Tr) -> bool {
    tr.lang() == "en"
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
    let used = tr.t("lib-used");
    let mut tags = vec![Vec::new(); titles.len()];
    tags[0].push(used.clone());
    tags[1].push(used);
    let mut on = vec![false; titles.len()];
    on[0] = true;
    on[1] = true;
    // One more row is marked to add (the count on "Adicionar"), and is not already in the run order.
    on[2] = true;
    let rows = text_rows(&titles, &artists, &tags, &on);
    let targets = owned(run_sections(english(tr)));
    let library = view::LibraryState {
        kind: view::RunLibrary::Songs,
        targets: &targets,
        target: Some(1),
        search: "",
        rows: &rows,
        playlists: &[],
        new_playlist: "",
        marked: 1,
        locked: false,
        empty: "",
        focus_search: false,
    };
    let versions = owned(version_names(english(tr)));
    let lyrics = acoustic(english(tr)).join("\n");
    let detail = detail_open.then(|| view::DetailState {
        title: &titles[0],
        artist: &artists[0],
        versions: &versions,
        chosen: Some(1),
        looking: 1,
        lyrics: &lyrics,
        rename: None,
    });
    let mut floating = topic(view::Topic::Songs);
    if detail_open {
        floating.open_detail();
    }
    paint(
        ui,
        tr,
        base,
        Busy::None,
        floating,
        Over {
            library: Some(library),
            detail,
            ..Over::default()
        },
    );
}

fn slides(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let titles = owned(deck_titles(english(tr)));
    let tags = vec![Vec::new(); titles.len()];
    let on = vec![false; titles.len()];
    let rows = thumb_rows(&titles, &tags, &on, &[]);
    let library = view::LibraryState {
        kind: view::RunLibrary::Slides,
        targets: &[],
        target: None,
        search: "",
        rows: &rows,
        playlists: &[],
        new_playlist: "",
        marked: 0,
        locked: false,
        empty: "",
        focus_search: false,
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
    on[0] = true;
    // Two playlists. Membership is a flag per playlist; thumbnails are swatches, not file textures.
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
    let rows = thumb_rows(&titles, &tags, &on, &membership);
    let library = view::LibraryState {
        kind: view::RunLibrary::Media,
        targets: &[],
        target: None,
        search: "",
        rows: &rows,
        playlists: &playlists,
        new_playlist: "",
        marked: 0,
        locked: false,
        empty: "",
        focus_search: false,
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
        key: &song.key,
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
        sheet(view::Sheet::Song),
        Over {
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
        key: "",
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
        sheet(view::Sheet::Song),
        Over {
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
        sheet(view::Sheet::Arrangement),
        Over {
            arrangement: Some(state),
            ..Over::default()
        },
    );
}

fn announcements(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let names = owned(announce_names(english(tr)));
    let entries: Vec<view::AnnounceEntry<'_>> = names
        .iter()
        .enumerate()
        .map(|(index, name)| view::AnnounceEntry {
            id: index as i64 + 1,
            name,
        })
        .collect();
    let body = if english(tr) {
        "The front doors stay open until the blessing ends."
    } else {
        "As portas da frente ficam abertas até o fim da bênção."
    };
    let air = [view::AnnounceAir {
        key: 11,
        title: &names[0],
        pos: AnnouncePos::Bottom,
        left: view::AnnounceLeft::Secs(12),
    }];
    let state = view::AnnounceState {
        items: &entries,
        selected: Some(1),
        name: &names[0],
        text: body,
        dirty: false,
        pos: AnnouncePos::Bottom,
        motion: AnnounceMotion::Still,
        secs: Some(20),
        secs_text: "20",
        air: &air,
        locked: false,
    };
    paint(
        ui,
        tr,
        base,
        Busy::None,
        sheet(view::Sheet::Announcements),
        Over {
            announcements: Some(state),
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
        },
        view::ModelEntry {
            id: 2,
            name: second.clone(),
        },
        view::ModelEntry { id: 3, name: third },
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
    // No picture texture: the preview paints the sample on the template colours only.
    let state = view::ModelState {
        models: &models,
        chosen: Some(2),
        new_name: None,
        draft: &draft,
        outline: (1.0 / 24.0, Rgba([0, 0, 0, 255])),
        shadow: ([0.04, 0.06], 0.12, Rgba([0, 0, 0, 180])),
        locked: false,
        can_save: true,
        can_delete: true,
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
        sheet(view::Sheet::TextModels),
        Over {
            text_models: Some(state),
            ..Over::default()
        },
    );
}

fn run_new(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let page = view::SetupPage::New(view::SetupNew {
        mode: view::SetupMode::Template,
        templates: templates(english(tr)),
        template: Some(1),
        time: Some("09:00".to_owned()),
        recent: Vec::new(),
        source: None,
        ready: true,
        confirm: None,
    });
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
    let page = view::SetupPage::Previous(view::SetupPrevious {
        runs: past_runs(tr),
        confirm: None,
    });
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
        screens: vec![screen_label(tr, main), screen_label(tr, projector)],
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

fn diagnostics(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>) {
    let size = tr.t_args(
        "size-pixels",
        &[("width", "1920".to_owned()), ("height", "1080".to_owned())],
    );
    let page = view::SettingsPage::Diagnostics(view::DiagIn {
        key_to_paint: tr.t_args("status-key-to-paint", &[("ms", "4".to_owned())]),
        frames: tr.t_args(
            "status-frames",
            &[("mean", "8".to_owned()), ("worst", "14".to_owned())],
        ),
        output_size: tr.t_args("output-size", &[("size", size)]),
        stress: false,
        log_path: Some("/Users/Shared/patmos/patmos.log".to_owned()),
    });
    paint(
        ui,
        tr,
        base,
        Busy::None,
        topic(view::Topic::Diagnostics),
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
    // The preview is the live backdrop shader, not a texture we can supply. The view fills the
    // rectangle black and then asks the shader to paint; without that engine the rectangle stays black.
    let now = Instant::now();
    let recipe = patmos_backdrop::Recipe {
        scene: 4,
        ..patmos_backdrop::Recipe::default()
    };
    let empty = tr.t("plugins-empty");
    let mut recipes = vec![tr.t("plugins-scene-4"), tr.t("plugins-scene-7")];
    let filled = recipes.len();
    recipes.resize(crate::backdrop::PAGE, empty);
    let name = tr.t("plugins-scene-4");
    let page = view::SettingsPage::Plugins(view::PluginsIn {
        on,
        background: recipe.colors[0].clone(),
        accent: recipe.colors[1].clone(),
        recipe,
        started: now,
        at: now,
        scene: name.clone(),
        brightness: 0.65,
        loop_fraction: 0.35,
        loop_seconds: 18.0,
        name: name.clone(),
        families: [
            "plugins-family-navy",
            "plugins-family-blue",
            "plugins-family-gold",
            "plugins-family-green",
            "plugins-family-violet",
            "plugins-family-neutral",
        ]
        .into_iter()
        .map(|key| tr.t(key))
        .collect(),
        family: 2,
        favorites_only: false,
        recipes,
        filled,
        chosen: Some(0),
        page_prev: false,
        page_next: true,
        can_favorite: true,
        favorite_on: true,
        live_name: name,
        export: view::ExportNote::Idle,
    });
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
    let state = view::RecordingState {
        mode: view::RecordingMode::All,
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
) -> Vec<view::LibraryRow<'a>> {
    titles
        .iter()
        .enumerate()
        .map(|(index, title)| view::LibraryRow {
            key: index as i64 + 1,
            title,
            detail: &details[index],
            tags: &tags[index],
            on: on[index],
            swatch: None,
            pixels: None,
            lists: &[],
            file: false,
        })
        .collect()
}

fn thumb_rows<'a>(
    titles: &'a [String],
    tags: &'a [Vec<String>],
    on: &'a [bool],
    membership: &'a [Vec<bool>],
) -> Vec<view::LibraryRow<'a>> {
    titles
        .iter()
        .enumerate()
        .map(|(index, title)| {
            let video = title.ends_with(".mp4");
            // Pending and Film stand in for a thumbnail texture.
            let swatch = if video {
                view::RunSwatch::Film
            } else {
                view::RunSwatch::Pending
            };
            view::LibraryRow {
                key: index as i64 + 1,
                title,
                detail: "",
                tags: &tags[index],
                on: on[index],
                swatch: Some(swatch),
                pixels: Some([1920, 1080]),
                lists: membership.get(index).map(Vec::as_slice).unwrap_or(&[]),
                file: true,
            }
        })
        .collect()
}

fn editor_slides(tr: &Tr, song: &Song) -> Vec<view::EditorSlide> {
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

fn house_song(en: bool) -> Song {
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
    let rows: &[(&str, &[&str])] = if en {
        &[
            ("Sunday", &["09:00", "18:00"]),
            ("Wednesday", &["19:30"]),
            ("Communion", &["10:00"]),
        ]
    } else {
        &[
            ("Domingo", &["09:00", "18:00"]),
            ("Quarta", &["19:30"]),
            ("Ceia", &["10:00"]),
        ]
    };
    rows.iter()
        .enumerate()
        .map(|(index, (name, times))| view::SetupEntry {
            id: index as i64 + 1,
            name: (*name).to_owned(),
            times: times.iter().map(|time| (*time).to_owned()).collect(),
        })
        .collect()
}

fn past_runs(tr: &Tr) -> Vec<view::SetupRun> {
    let names = if english(tr) {
        [
            "Sunday service",
            "Communion",
            "Band rehearsal",
            "Wednesday service",
            "Baptism",
            "Christmas night",
        ]
    } else {
        [
            "Culto de domingo",
            "Santa ceia",
            "Ensaio da banda",
            "Culto de quarta",
            "Batismo",
            "Noite de natal",
        ]
    };
    let dates = [
        "2026-12-13",
        "2026-12-06",
        "2026-11-29",
        "2026-11-22",
        "2026-11-15",
        "2026-11-08",
    ];
    names
        .iter()
        .enumerate()
        .map(|(index, name)| view::SetupRun {
            id: index as i64 + 1,
            name: (*name).to_owned(),
            when: format_event_date(tr, dates[index]),
            current: index == 0,
        })
        .collect()
}

fn screen_label(tr: &Tr, name: &str) -> String {
    let size = tr.t_args(
        "size-pixels",
        &[("width", "1920".to_owned()), ("height", "1080".to_owned())],
    );
    format!("{name} · {size}")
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

/// Configurações → Emet. The address, the church and the service names are invented.
fn emet(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>, state: EmetState) {
    let en = english(tr);
    let new = state == EmetState::New;
    let services: Vec<String> = if new || state == EmetState::Refused {
        Vec::new()
    } else if en {
        vec![
            "Sunday evening · 2026-12-20 19:00".to_owned(),
            "Sunday morning · 2026-12-20 09:30".to_owned(),
            "Christmas Eve · 2026-12-24 20:00".to_owned(),
            "Sunday evening · 2026-12-27 19:00".to_owned(),
        ]
    } else {
        vec![
            "Culto da noite · 2026-12-20 19:00".to_owned(),
            "Culto da manhã · 2026-12-20 09:30".to_owned(),
            "Véspera de Natal · 2026-12-24 20:00".to_owned(),
            "Culto da noite · 2026-12-27 19:00".to_owned(),
        ]
    };
    let status = match state {
        EmetState::New => String::new(),
        EmetState::Done => tr.t_numbers(
            "emet-lyrics-done",
            &[
                ("added", 2),
                ("updated", 1),
                ("unchanged", 5),
                ("failed", 0),
            ],
        ),
        EmetState::Busy => tr.t("emet-working"),
        EmetState::Refused => tr.t("emet-unauthorized"),
    };
    let page = view::SettingsPage::Emet(view::EmetIn {
        base_url: if new {
            String::new()
        } else {
            "https://emet.example.org".to_owned()
        },
        token: if new {
            String::new()
        } else {
            "invented-token".to_owned()
        },
        church_id: if new { String::new() } else { "1".to_owned() },
        chosen: (!services.is_empty()).then_some(0),
        services,
        busy: state == EmetState::Busy,
        status,
    });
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
