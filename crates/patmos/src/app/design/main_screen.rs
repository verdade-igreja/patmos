//! Sample screen `main`: today's operator window, drawn by the real views, from a fixture.
//!
//! Three states. `nothing-open` is the run order with nothing selected and nothing on the output.
//! `live` opens the first song on slide 2, with a background chosen. `fundos-folded` is the same
//! with the Fundos strip folded.

use eframe::egui;
use patmos_core::{Section, Song, Step};

use super::super::view::{
    AutoMark, BackgroundTile, BackgroundsState, BarState, Busy, Centre, Floating, FrameIn, Kind,
    Marks, MonitorState, Motion, OpenItem, RunKind, RunMenu, RunRow, RunState, RunSwatch, SongCard,
    SongIn, Visibility, Wired, frame,
};
use super::Screen;
use crate::i18n::Tr;
use crate::operator::section_name;
use crate::session::format_event_date;

pub(super) const SCREEN: Screen = Screen {
    name: "main",
    states: &["nothing-open", "live", "fundos-folded", "importing"],
    frames: super::DESIGN_FRAMES,
    draw,
};

/// The second slide of the open song (the view numbers slides from 1).
pub(super) const LIVE_SLIDE: usize = 1;
const EVENT_DATE: &str = "2026-12-13";

struct Copy {
    event: &'static str,
    songs: [&'static str; 2],
    media: &'static str,
    deck: &'static str,
    playlist: &'static str,
    backgrounds: [&'static str; 2],
    verse: &'static str,
    chorus: &'static str,
    lines: [&'static str; 6],
}

fn copy(english: bool) -> Copy {
    if english {
        Copy {
            event: "Sunday service",
            songs: ["Great is the Lord", "How great is our God"],
            media: "Message",
            deck: "Photos",
            playlist: "Service",
            backgrounds: ["Cross", "Sky"],
            verse: "Verse 1",
            chorus: "Chorus",
            lines: [
                "Great is the Lord",
                "and most worthy of praise",
                "In the city of our God",
                "on his holy mountain",
                "Hallelujah",
                "glory to the Lord",
            ],
        }
    } else {
        Copy {
            event: "Culto de domingo",
            songs: ["Grande é o Senhor", "Quão grande é o meu Deus"],
            media: "Recado",
            deck: "Fotos",
            playlist: "Culto",
            backgrounds: ["Cruz", "Céu"],
            verse: "Verso 1",
            chorus: "Refrão",
            lines: [
                "Grande é o Senhor",
                "e mui digno de louvor",
                "Na cidade do nosso Deus",
                "no seu santo monte",
                "Aleluia",
                "glória ao Senhor",
            ],
        }
    }
}

pub(super) fn fixture_song(english: bool) -> Song {
    let copy = copy(english);
    Song {
        title: copy.songs[0].to_owned(),
        sections: vec![
            Section {
                label: "V1".to_owned(),
                name: copy.verse.to_owned(),
                lines: copy.lines[..4]
                    .iter()
                    .map(|line| (*line).to_owned())
                    .collect(),
            },
            Section {
                label: "C".to_owned(),
                name: copy.chorus.to_owned(),
                lines: copy.lines[4..]
                    .iter()
                    .map(|line| (*line).to_owned())
                    .collect(),
            },
        ],
        arrangement: vec![Step::Section(0), Step::Section(1)],
        ..Song::default()
    }
}

pub(super) fn fixture_cards(tr: &Tr, song: &Song, live: Option<usize>) -> Vec<SongCard> {
    patmos_core::rows(song, &song.arrangement, patmos_core::DEFAULT_MAX_LINES)
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let heading = row
                .section
                .and_then(|at| song.sections.get(at).map(|section| (at, section)))
                .map(|(at, section)| section_name(tr, at, section))
                .unwrap_or_else(|| tr.t("instrumental"));
            SongCard {
                heading,
                text: row.text.clone(),
                note: false,
                timing: None,
                next: false,
                live: live == Some(index),
                waiting: false,
            }
        })
        .collect()
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let live = match state {
        "nothing-open" => false,
        "live" | "fundos-folded" | "importing" => true,
        other => panic!("design screen main has no state {other}"),
    };
    let tr = Tr::new(lang);
    with_fixture(&tr, live, |mut input| {
        if state == "importing" {
            input.progress = Some((
                if lang == "en" {
                    "Importing 3 of 12: opening.mp4"
                } else {
                    "Importando 3 de 12: vinheta.mp4"
                },
                2.0 / 12.0,
            ));
            input.notice = Some(if lang == "en" {
                "opening.pdf could not be opened."
            } else {
                "abertura.pdf não abriu."
            });
            input.notice_warning = true;
            input.notice_count = Some(if lang == "en" { "1 of 3" } else { "1 de 3" });
        }
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: state != "fundos-folded",
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: if live {
                OpenItem::Song
            } else {
                OpenItem::Nothing
            },
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}

/// The run order, the open song and the backgrounds of the fixture, as the frame takes them.
/// `live` opens the first song on [`LIVE_SLIDE`] with a background chosen.
///
/// `show` owns the frame, so a caller can move its fields into another [`FrameIn`] that also
/// borrows panel data the caller just built.
pub(super) fn with_fixture<R>(tr: &Tr, live: bool, show: impl FnOnce(FrameIn<'_>) -> R) -> R {
    let copy = copy(tr.lang() == "en");
    let titles = [
        copy.songs[0].to_owned(),
        copy.songs[1].to_owned(),
        copy.media.to_owned(),
        copy.deck.to_owned(),
    ];
    let kinds = [RunKind::Song, RunKind::Song, RunKind::Video, RunKind::Deck];
    let rows: Vec<RunRow<'_>> = titles
        .iter()
        .enumerate()
        .map(|(index, title)| RunRow {
            id: index as i64 + 1,
            kind: kinds[index],
            title,
            live: live && index == 0,
            selected: live && index == 0,
            swatch: None,
            menu: RunMenu {
                record: kinds[index] == RunKind::Song,
                show_file: matches!(kinds[index], RunKind::Video | RunKind::Deck),
                ..RunMenu::default()
            },
            air: None,
            special: false,
            fixed: false,
            auto: None,
        })
        .collect();
    let built = live.then(|| fixture_song(tr.lang() == "en"));
    let cards = built
        .as_ref()
        .map(|song| fixture_cards(tr, song, Some(LIVE_SLIDE)))
        .unwrap_or_default();
    let song = live.then(|| SongIn {
        title: &titles[0],
        cards: &cards,
        chosen: Some(LIVE_SLIDE),
        edit: None,
        search: "",
        find: None,
        found: None,
        sections: &[],
        quick: true,
        models: &[],
        model: None,
        graph: None,
        projection: true,
    });
    let heading = copy.event.to_owned();
    let date = format_event_date(tr, EVENT_DATE);
    let count = tr.t_args("run-meta-count", &[("count", "4".to_owned())]);
    let checks: &[super::super::view::RunCheck<'_>] = &[];
    let live_heading = tr.t("monitor-program");
    let waiting = tr.t("monitor-auto-waiting");
    let live_rows = live.then(|| crate::app::view::LiveRowsState {
        title: titles[0].clone(),
        rows: cards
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
    });
    let playlist = vec![copy.playlist.to_owned()];
    let tile_names = [
        copy.backgrounds[0].to_owned(),
        copy.backgrounds[1].to_owned(),
    ];
    let background =
        live.then(|| tr.t_args("monitor-background", &[("name", tile_names[0].clone())]));
    let tiles = [
        BackgroundTile {
            key: 1,
            name: &tile_names[0],
            swatch: RunSwatch::Pending,
            video: false,
            pixels: None,
        },
        BackgroundTile {
            key: 2,
            name: &tile_names[1],
            swatch: RunSwatch::Pending,
            video: false,
            pixels: None,
        },
    ];
    let input = FrameIn {
        find_any: None,
        bar: bar(
            live,
            titles[0].as_str(),
            live.then_some((LIVE_SLIDE, cards.len())),
        ),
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
            live_badge: None,
            frozen: None,
            background: background.as_deref(),
            auto_mark: AutoMark::Off,
            auto_label: "",
            waiting: &waiting,
            output_aspect: 16.0 / 9.0,
        },
        live_rows,
        viewer: None,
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
            heading: &heading,
            date: &date,
            count: &count,
            template: None,
            locked: false,
            can_close: true,
            confirm: None,
            checks,
            name_edit: None,
            ready: Default::default(),
            projection: true,
            pick: &crate::app::view::RUN_NO_PICK,
            one_open: true,
            missing: &[],
        },
        open_item: live.then_some(1),
        song,
        backgrounds: BackgroundsState {
            playlists: &playlist,
            playlist: 0,
            filter: None,
            tiles: &tiles,
            chosen: live.then_some(1),
            scope: crate::app::view::BackgroundScope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: live.then_some(patmos_core::Encaixe::Fit),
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
    show(input)
}

fn bar(live: bool, title: &str, place: Option<(usize, usize)>) -> BarState<'_> {
    BarState {
        kind: if live { Kind::Song } else { Kind::Nothing },
        motion: Motion {
            previous: live,
            next: live,
        },
        auto_running: false,
        auto_mark: AutoMark::Off,
        recording: false,
        next_item: false,
        black: false,
        hide_text: false,
        hide_background: false,
        title: live.then_some(title),
        place,
        panel: true,
        live_monitor: true,
        preview: false,
        graph: false,
        projection: true,
        projection_hidden: false,
        projector_gone: false,
        run_order: true,
        frozen: false,
        announcements: 0,
        on_output: live,
        wired: Wired {
            auto: true,
            freeze: true,
            announce: true,
        },
        floating: Floating::default(),
        marks: Marks::default(),
        // The in-window bar, so a screenshot holds the menus. On macOS the shipping app
        // puts those menus in the system bar instead.
        native_menu: false,
        window_drag: false,
        left_inset: 0.0,
        captions: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_fixture_marks_the_second_slide() {
        let tr = Tr::new("pt-BR");
        let cards = fixture_cards(&tr, &fixture_song(false), Some(LIVE_SLIDE));
        assert_eq!(cards.len(), 3, "the verse is two slides, then the chorus");
        assert!(cards[LIVE_SLIDE].live);
        assert!(cards[LIVE_SLIDE].text.contains("cidade"));
        assert!(cards.iter().filter(|card| card.live).count() == 1);

        let tr = Tr::new("en");
        let cards = fixture_cards(&tr, &fixture_song(true), Some(LIVE_SLIDE));
        assert!(cards[LIVE_SLIDE].live);
        assert!(cards[LIVE_SLIDE].text.contains("city"));
        assert_eq!(cards[LIVE_SLIDE].heading, "Verse 1");
    }
}
