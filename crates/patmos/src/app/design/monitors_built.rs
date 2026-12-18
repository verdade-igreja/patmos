//! Part 04, Monitors: today's window with the real right column and strip, for the look checks.
//!
//! Same states, frames and fixture as `monitors` (`design/monitors.rs`). The pictures are the
//! stand-ins; the heading, the outline, the caption and the info row are the real view's.
//! The strip is the real one too; in `tile-menu` its menu is open on the chosen tile.

use eframe::egui;
use patmos_core::Clear;

use super::super::right_column::{
    live_monitor_caption, next_monitor_caption, paint_program_status,
};
use super::super::view::{
    BackgroundTile, BackgroundsTab, Kind, RunSwatch, SizeChoice, background_menu_id, window_metrics,
};
use super::monitors::{self, CHOSEN, SELECTED};
use super::monitors_today::{self, Shows};
use super::{Screen, centre_today};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "monitors-built",
    states: monitors::SCREEN.states,
    frames: monitors::SCREEN.frames,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let en = lang == "en";
    let tr = Tr::new(lang);
    let scene = monitors::scene(state);
    let names = monitors::names(scene.videos, en);
    let on_air = scene.shows != Shows::Nothing;
    let tiles: Vec<BackgroundTile<'_>> = names
        .iter()
        .enumerate()
        .map(|(index, name)| BackgroundTile {
            key: index as i64 + 1,
            name,
            swatch: if scene.videos {
                RunSwatch::Film
            } else {
                RunSwatch::Pending
            },
            video: scene.videos,
            pixels: Some([1920, 1080]),
        })
        .collect();
    let selected = [SELECTED as i64 + 1];
    let extra = centre_today::Extra {
        black: scene.black,
        frozen: scene.frozen,
        auto: scene.auto,
        auto_seconds: matches!(scene.auto, super::super::view::AutoMark::Remaining(_)).then_some(6),
        projection: scene.projection,
        fundos: true,
        tab: if scene.videos {
            BackgroundsTab::Videos
        } else {
            BackgroundsTab::Images
        },
        tiles: &tiles,
        chosen: on_air.then_some(CHOSEN as i64 + 1),
        encaixe: Some(patmos_core::Encaixe::Fill),
        hidden: scene.black,
        selected: if scene.preview { &selected } else { &[] },
        ..centre_today::Extra::default()
    };
    if state == "tile-menu" {
        egui::Popup::open_id(ui.ctx(), background_menu_id(CHOSEN as i64 + 1));
    }
    let pictures = centre_today::draw_with(ui, scene.centre, lang, scene.preview, &extra);
    let metrics = window_metrics(ui.ctx().content_rect().size(), SizeChoice::Auto);
    let song = centre_today::song(en);
    let cards = centre_today::cards(&tr, &song, None);
    let lyric = |at: usize| {
        cards
            .get(at)
            .map(|card| card.text.clone())
            .unwrap_or_default()
    };
    let live_text = lyric(1);
    let next_text = lyric(2);
    let background = on_air.then(|| names[CHOSEN]);
    if let Some(rect) = pictures.live {
        let text = (scene.shows == Shows::Lyric).then_some(live_text.as_str());
        monitors_today::paint_picture(ui, rect, metrics, scene.shows, background, text, &extra);
        let caption = live_monitor_caption(
            &tr,
            on_air,
            scene.projection,
            Clear {
                black: scene.black,
                ..Clear::default()
            },
        );
        let _ = paint_program_status(ui, rect, metrics, caption.as_deref(), !scene.projection);
    }
    if let Some(rect) = pictures.next {
        let (what, text) = if scene.end {
            (Shows::Nothing, None)
        } else {
            match scene.shows {
                Shows::Lyric => (Shows::Lyric, Some(next_text.as_str())),
                Shows::Deck(_) => (Shows::Deck("4"), None),
                Shows::Nothing | Shows::Video => (Shows::Nothing, None),
            }
        };
        monitors_today::paint_picture(
            ui,
            rect,
            metrics,
            what,
            background,
            text,
            &centre_today::Extra::default(),
        );
        let kind = match scene.shows {
            Shows::Nothing => Kind::Nothing,
            Shows::Lyric => Kind::Song,
            Shows::Deck(_) => Kind::Deck { interval: false },
            Shows::Video => Kind::Video,
        };
        let has_next = !scene.end && !matches!(scene.shows, Shows::Video | Shows::Nothing);
        let caption =
            next_monitor_caption(&tr, kind, has_next, false, Some(centre_today::title(en)));
        let _ = paint_program_status(ui, rect, metrics, caption.as_deref(), false);
    }
}
