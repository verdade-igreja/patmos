//! Part 03, Centre: today's main window with each kind of item open, for the critique.
//! Not a design: the starting point. The lyrics are invented placeholder lines.

use eframe::egui;
use patmos_core::{Encaixe, Section, Song, Step};
use patmos_library::{ItemId, VideoEnd};

use super::super::right_column::clear_badge;
use super::super::view::BackgroundTile;
use super::super::view::{
    AutoMark, BackgroundsFilter, BackgroundsState, BarState, Busy, Centre, Floating, FrameIn, Kind,
    Marks, MonitorState, Motion, OpenItem, RunDeckMenu, RunKind, RunMenu, RunRow, RunState,
    RunSwatch, SongCard, SongChip, SongGraph, SongIn, VideoState, VideoTarget, ViewerCard,
    ViewerContent, ViewerDeck, ViewerState, Visibility, Wired, frame,
};
use super::{Frame, Screen};
use crate::i18n::Tr;
use crate::operator::section_name;

pub(super) const FRAMES: &[Frame] = &[
    Frame {
        w: 1920.0,
        h: 1080.0,
        tag: "1080",
    },
    Frame {
        w: 1280.0,
        h: 680.0,
        tag: "680",
    },
];

pub(super) const SCREEN: Screen = Screen {
    name: "centre-today",
    states: &[
        "nothing",
        "song-quick",
        "song-preview",
        "song-graph",
        "deck",
        "video",
        "image",
        "announcement",
    ],
    frames: FRAMES,
    draw,
};

/// The slide on air in the song states (0-based).
const LIVE_SLIDE: usize = 1;
/// The slide chosen in the preview state, apart from the live one.
const CHOSEN_SLIDE: usize = 3;

/// An invented song: two verses and a chorus, sung V1 C V2 C.
pub(super) fn song(en: bool) -> Song {
    let section = |label: &str, name: &str, lines: &[&str]| Section {
        label: label.to_owned(),
        name: name.to_owned(),
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    };
    let (v1, v2, c) = if en {
        (
            [
                "Morning light upon the hill",
                "every field is waking",
                "Open hands and open hearts",
                "we come with our singing",
            ],
            [
                "Through the valley, through the rain",
                "you have walked beside us",
                "When the road was long and grey",
                "still your kindness found us",
            ],
            ["Sing, sing, all the earth", "lift a song of gladness"],
        )
    } else {
        (
            [
                "Luz da manhã sobre o monte",
                "todo campo desperta",
                "Mãos abertas, coração",
                "viemos com nosso canto",
            ],
            [
                "Pelo vale, pela chuva",
                "caminhaste ao nosso lado",
                "Quando a estrada foi cinzenta",
                "tua bondade nos achou",
            ],
            ["Canta, canta, toda a terra", "um cântico de alegria"],
        )
    };
    Song {
        title: title(en).to_owned(),
        sections: vec![
            section("V1", if en { "Verse 1" } else { "Verso 1" }, &v1),
            section("C", if en { "Chorus" } else { "Refrão" }, &c),
            section("V2", if en { "Verse 2" } else { "Verso 2" }, &v2),
        ],
        arrangement: vec![
            Step::Section(0),
            Step::Section(1),
            Step::Section(2),
            Step::Section(1),
        ],
        ..Song::default()
    }
}

pub(super) fn title(en: bool) -> &'static str {
    if en {
        "Morning on the hill"
    } else {
        "Manhã no monte"
    }
}

pub(super) fn cards(tr: &Tr, song: &Song, live: Option<usize>) -> Vec<SongCard> {
    patmos_core::rows(song, &song.arrangement, patmos_core::DEFAULT_MAX_LINES)
        .iter()
        .enumerate()
        .map(|(index, row)| SongCard {
            heading: row
                .section
                .and_then(|at| {
                    song.sections
                        .get(at)
                        .map(|section| section_name(tr, at, section))
                })
                .unwrap_or_else(|| tr.t("instrumental")),
            text: row.text.clone(),
            note: false,
            timing: None,
            next: false,
            live: live == Some(index),
            waiting: false,
        })
        .collect()
}

pub(super) fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw_at(ui, state, lang, state == "song-preview");
}

/// What the output and the Fundos strip show, on top of a centre state. The default is what
/// the centre screens draw: nothing cleared, Auto off, the strip open and empty.
pub(super) struct Extra<'a> {
    pub black: bool,
    pub hide_text: bool,
    pub hide_background: bool,
    pub frozen: bool,
    pub auto: AutoMark,
    /// Whole seconds still left, shown as "Auto · n s" while `auto` is running.
    pub auto_seconds: Option<u32>,
    pub announcing: bool,
    pub projection: bool,
    pub fundos: bool,
    pub filter: Option<BackgroundsFilter>,
    pub tiles: &'a [BackgroundTile<'a>],
    pub chosen: Option<i64>,
    /// The selected tiles' shared encaixe, the value of the tile menu's "Encaixe do arquivo".
    pub encaixe: Option<Encaixe>,
    /// The output is black or its background hidden: the chosen tile is not seen.
    pub hidden: bool,
    /// The selected tiles' keys.
    pub selected: &'a [i64],
}

impl Default for Extra<'_> {
    fn default() -> Self {
        Self {
            black: false,
            hide_text: false,
            hide_background: false,
            frozen: false,
            auto: AutoMark::Off,
            auto_seconds: None,
            announcing: false,
            projection: true,
            fundos: true,
            filter: None,
            tiles: &[],
            chosen: None,
            encaixe: None,
            hidden: false,
            selected: &[],
        }
    }
}

/// Where the caller paints Programa's picture.
pub(super) struct Pictures {
    pub live: Option<egui::Rect>,
}

/// `preview` is preview mode. The centre header's switch is on when this is false.
pub(super) fn draw_at(ui: &mut egui::Ui, state: &str, lang: &str, preview: bool) {
    let _ = draw_with(ui, state, lang, preview, &Extra::default());
}

/// [`draw_at`] with the output and strip states of `extra`.
pub(super) fn draw_with(
    ui: &mut egui::Ui,
    state: &str,
    lang: &str,
    preview: bool,
    extra: &Extra<'_>,
) -> Pictures {
    let open = match state {
        "nothing" => OpenItem::Nothing,
        "song-quick" | "song-preview" | "song-graph" => OpenItem::Song,
        "deck" => OpenItem::Deck,
        "video" => OpenItem::Video,
        "image" => OpenItem::Image,
        "announcement" => OpenItem::Announcement,
        other => panic!("design screen centre-today has no state {other}"),
    };
    let tr = Tr::new(lang);
    let en = lang == "en";
    let graph = state == "song-graph";

    let titles = [
        title(en),
        if en {
            "Sermon: Psalm 23"
        } else {
            "Sermão: Salmo 23"
        },
        if en {
            "Series bumper"
        } else {
            "Vinheta da série"
        },
        if en {
            "Verse of the day"
        } else {
            "Versículo do dia"
        },
        if en {
            "Youth retreat"
        } else {
            "Retiro de jovens"
        },
    ];
    let presets = vec![(5_000, "5 s".to_owned()), (10_000, "10 s".to_owned())];
    let kinds = [
        RunKind::Song,
        RunKind::Deck,
        RunKind::Video,
        RunKind::Image,
        RunKind::Announcement,
    ];
    let open_row = match open {
        OpenItem::Song => Some(0),
        OpenItem::Deck => Some(1),
        OpenItem::Video => Some(2),
        OpenItem::Image => Some(3),
        OpenItem::Announcement => Some(4),
        OpenItem::Nothing => None,
    };
    // The song is on air in its states; the deck and the video are on air when open.
    let live_row = match open {
        OpenItem::Song | OpenItem::Deck | OpenItem::Video => open_row,
        _ => None,
    };
    let rows: Vec<RunRow<'_>> = titles
        .iter()
        .enumerate()
        .map(|(index, title)| RunRow {
            id: index as i64 + 1,
            kind: kinds[index],
            title,
            live: live_row == Some(index),
            selected: open_row == Some(index),
            swatch: None,
            menu: if kinds[index] == RunKind::Deck {
                RunMenu {
                    deck: Some(RunDeckMenu {
                        interval_ms: Some(10_000),
                        looping: true,
                        presets: &presets,
                    }),
                    encaixe: Some(Encaixe::Fit),
                    ..RunMenu::default()
                }
            } else {
                RunMenu::default()
            },
            air: None,
            special: false,
            fixed: false,
            auto: None,
        })
        .collect();

    let built = song(en);
    let song_cards = cards(&tr, &built, Some(LIVE_SLIDE));
    let chips: Vec<SongChip> = built
        .arrangement
        .iter()
        .enumerate()
        .map(|(at, step)| SongChip {
            label: match step {
                Step::Section(s) => built.sections[*s].label.clone(),
                _ => "—".to_owned(),
            },
            current: at == 0,
        })
        .collect();
    let song_in = (open == OpenItem::Song).then(|| SongIn {
        title: titles[0],
        cards: &song_cards,
        chosen: Some(if preview { CHOSEN_SLIDE } else { LIVE_SLIDE }),
        edit: None,
        search: "",
        find: None,
        found: None,
        sections: &[],
        quick: !preview,
        models: &[],
        model: None,
        graph: graph.then(|| SongGraph {
            song: &built,
            arrangement: &built.arrangement,
            current: Some(0),
            current_step: Some(0),
            detour: false,
            chips: &chips,
        }),
        projection: extra.projection,
    });

    let deck_cards: Vec<ViewerCard<'_>> = (0..9)
        .map(|index| ViewerCard {
            swatch: RunSwatch::Pending,
            live: index == 2,
            waiting: false,
            previewed: false,
            selected: index == 2,
            encaixe: Encaixe::Fit,
            pixels: Some([1920, 1080]),
        })
        .collect();
    let announcement = if en {
        "Youth retreat on 10–12 January, at the church's farm. Sign up at the \
         welcome desk by Sunday; places are limited."
    } else {
        "Retiro de jovens de 10 a 12 de janeiro, no sítio da igreja. Inscrições na \
         recepção até domingo; vagas limitadas."
    };
    let content = match open {
        OpenItem::Deck => Some(ViewerContent::Deck(ViewerDeck {
            id: 2,
            cards: &deck_cards,
            interval_ms: Some(10_000),
            looping: true,
            presets: &presets,
            zoom: 200,
            open: 2,
        })),
        OpenItem::Video => Some(ViewerContent::Video {
            controls: VideoState {
                target: Some(VideoTarget {
                    item: ItemId(3),
                    live: true,
                    paused: false,
                    ready: true,
                    position_ms: 83_000,
                    duration_ms: 250_000,
                    end: VideoEnd::Background,
                    volume: 80,
                }),
                busy: Busy::None,
                recording: false,
            },
            thumb: Some(RunSwatch::Film),
            encaixe: Encaixe::Fit,
            pixels: [1920, 1080],
            frame: false,
            selected: false,
        }),
        OpenItem::Image => Some(ViewerContent::Image {
            picture: Some(RunSwatch::Pending),
            encaixe: Encaixe::Fit,
            pixels: [1080, 1350],
            live: false,
            selected: true,
        }),
        OpenItem::Announcement => Some(ViewerContent::Announcement {
            id: 5,
            text: announcement,
            air: None,
            selected: true,
        }),
        _ => None,
    };
    let viewer = content.map(|content| ViewerState {
        name: open_row.map_or("", |row| titles[row]),
        content,
        output_aspect: 16.0 / 9.0,
        frame_px: [1920, 1080],
        projection: extra.projection,
    });

    let kind = match open {
        OpenItem::Song => Kind::Song,
        OpenItem::Deck => Kind::Deck { interval: false },
        OpenItem::Video => Kind::Video,
        _ => Kind::Nothing,
    };
    let live_title = live_row.map(|row| titles[row]);
    let place = match open {
        OpenItem::Song => Some((LIVE_SLIDE, song_cards.len())),
        OpenItem::Deck => Some((2, deck_cards.len())),
        _ => None,
    };
    let heading = if en {
        "Sunday service"
    } else {
        "Culto de domingo"
    };
    let date = crate::session::format_event_date(&tr, "2026-12-20");
    let count = tr.t_args("run-meta-count", &[("count", "5".to_owned())]);
    let live_heading = tr.t("monitor-program");
    let waiting = tr.t("monitor-auto-waiting");
    let auto_label = match (extra.auto, extra.auto_seconds) {
        (AutoMark::Remaining(_), Some(seconds)) => {
            super::super::auto_mode::format_auto_left(&tr, seconds.saturating_mul(1000))
        }
        _ => String::new(),
    };
    let live_rows = match open {
        OpenItem::Song if live_title.is_some() => Some(crate::app::view::LiveRowsState {
            title: live_title.unwrap_or_default().to_owned(),
            rows: song_cards
                .iter()
                .map(|card| crate::app::view::LiveRow {
                    heading: card.heading.clone(),
                    lines: card.text.lines().map(str::to_owned).collect(),
                })
                .collect(),
            live: Some(LIVE_SLIDE),
            next: Some((LIVE_SLIDE + 1, tr.t("song-next-tag"))),
            end: None,
            clickable: true,
            video: None,
        }),
        _ => None,
    };
    let playlist = vec![if en { "Service" } else { "Culto" }.to_owned()];
    let badge = clear_badge(
        &tr,
        patmos_core::Clear {
            black: extra.black,
            text: extra.hide_text,
            background: extra.hide_background,
        },
    );
    let frozen_label = tr.t("monitor-frozen");
    let background = extra.chosen.and_then(|key| {
        extra
            .tiles
            .iter()
            .find(|tile| tile.key == key)
            .map(|tile| tr.t_args("monitor-background", &[("name", tile.name.to_owned())]))
    });

    let input = FrameIn {
        find_any: None,
        bar: BarState {
            kind,
            motion: Motion {
                previous: live_title.is_some() && kind != Kind::Video,
                next: live_title.is_some() && kind != Kind::Video,
            },
            auto_running: !matches!(extra.auto, AutoMark::Off),
            auto_mark: extra.auto,
            recording: false,
            next_item: false,
            black: extra.black,
            hide_text: extra.hide_text,
            hide_background: extra.hide_background,
            title: live_title,
            place,
            panel: true,
            live_monitor: true,
            preview,
            graph,
            projection: extra.projection,
            projection_hidden: !extra.projection,
            projector_gone: false,
            run_order: true,
            frozen: extra.frozen,
            announcements: usize::from(extra.announcing),
            on_output: live_title.is_some() || extra.announcing,
            wired: Wired {
                auto: true,
                freeze: true,
                announce: true,
            },
            floating: Floating::default(),
            marks: Marks::default(),
            native_menu: false,
            window_drag: false,
            left_inset: 0.0,
            captions: false,
        },
        notice: None,
        notice_warning: false,
        notice_count: None,
        add_in: None,
        fundo_side: None,
        programa: Default::default(),
        progress: None,
        notice_action: None,
        monitors: MonitorState {
            live_heading: &live_heading,
            live_badge: badge.as_deref(),
            frozen: extra.frozen.then_some(frozen_label.as_str()),
            background: background.as_deref(),
            auto_mark: extra.auto,
            auto_label: &auto_label,
            waiting: &waiting,
            output_aspect: 16.0 / 9.0,
        },
        live_rows,
        viewer,
        floating: Floating::default(),
        settings: None,
        settings_nav: None,
        settings_can_undo: false,
        size_choice: super::super::view::SizeChoice::Auto,
        setup: None,
        fundo: None,
        text_models: None,
        library: None,
        page: None,
        song_page: None,
        new_song: None,
        compare: None,
        edit_file: None,
        edit_deck: None,
        edit_fundo: None,
        dialog: false,
        run_order: RunState {
            rows: &rows,
            heading,
            date: &date,
            count: &count,
            template: None,
            locked: false,
            can_close: true,
            confirm: None,
            checks: &[],
            name_edit: None,
            ready: Default::default(),
            projection: extra.projection,
            pick: &crate::app::view::RUN_NO_PICK,
            one_open: true,
            missing: &[],
        },
        open_item: open_row.map(|index| index as i64 + 1),
        song: song_in,
        backgrounds: BackgroundsState {
            playlists: &playlist,
            playlist: 0,
            filter: extra.filter,
            tiles: extra.tiles,
            chosen: extra.chosen,
            scope: crate::app::view::BackgroundScope::default(),
            hidden: extra.hidden,
            selected: extra.selected,
            enabled: true,
            encaixe: extra.encaixe,
            looks: &[],
            order: &[],
            sort: Default::default(),
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        },
        bg_preview: None,
        start: None,
        recording: None,
    };
    let visibility = Visibility {
        panel: true,
        live_monitor: true,
        strip: true,
        graph,
        fundos: extra.fundos,
        fundos_rows: 1,
        preview,
    };
    let centre = Centre {
        open,
        busy: Busy::None,
        page: false,
        fundos_expanded: false,
    };
    let out = frame(ui, visibility, centre, &tr, &input);
    Pictures {
        live: out.live_picture,
    }
}
