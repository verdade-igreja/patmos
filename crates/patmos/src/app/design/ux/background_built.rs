//! Ticket 20 as built: the real window in the states of the draft `ux-background`.

use eframe::egui;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::FRAMES;
use crate::app::view::{
    BackgroundGoes, BackgroundScope, BackgroundTile, Busy, Centre, OpenItem, RunSwatch, Visibility,
    background_menu_id, centre_item_menu, frame,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-background-built",
    states: &[
        "run-order",
        "tile-menu",
        "choosing",
        "own",
        "own-off",
        "song-menu",
    ],
    frames: FRAMES,
    draw,
};

/// The run order's background, and the song's own.
const RUN: i64 = 1;
const OWN: i64 = 4;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    with_fixture(&tr, true, |input| {
        // Shortened, so it can borrow the tiles of this screen.
        let mut input = input;
        let names = if lang == "en" {
            ["Cross", "Sky", "Hills", "Wheat"]
        } else {
            ["Cruz", "Céu", "Montes", "Trigo"]
        };
        let tiles: Vec<BackgroundTile<'_>> = (1..)
            .zip(names)
            .map(|(key, name)| BackgroundTile {
                key,
                name,
                swatch: RunSwatch::Pending,
                video: false,
                pixels: None,
            })
            .collect();
        input.backgrounds.tiles = &tiles;
        let own = matches!(state, "own" | "own-off");
        let song = input.run_order.rows.first().map(|row| row.title);
        input.backgrounds.scope = BackgroundScope {
            song,
            goes: match state {
                "choosing" => BackgroundGoes::Choosing,
                "own" | "own-off" => BackgroundGoes::Song,
                _ => BackgroundGoes::RunOrder,
            },
            own: own.then_some(OWN),
            run: Some(RUN),
            own_on_air: state == "own",
            own_look: None,
            look_on_air: None,
            can_export: true,
        };
        input.backgrounds.chosen = Some(if state == "own" { OWN } else { RUN });
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        centre_item_menu(ui.ctx(), state == "song-menu");
        if state == "tile-menu" {
            egui::Popup::open_id(ui.ctx(), background_menu_id(OWN));
        } else {
            egui::Popup::close_id(ui.ctx(), background_menu_id(OWN));
        }
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
