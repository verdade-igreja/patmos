//! Tickets 89 and 35 as built: the real window in the states of the draft `ux-fundos`, and
//! three more of the same header.

use eframe::egui;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::super::plugins::rgb;
use super::fundos::{Kind, TILES, Tile};
use super::pen::{FRAMES, say};
use crate::app::view::{
    BackgroundGoes, BackgroundPlace, BackgroundScope, BackgroundTile, BackgroundsFilter,
    BackgroundsSort, Busy, Centre, FundoPicture, FundoTile, OpenItem, RunSwatch, Visibility, frame,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fundos-built",
    states: &[
        "all",
        "typed",
        "images",
        "made",
        "by-colour",
        "sort",
        "more",
        "own",
        "choosing",
        "expanded",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let mut shown: Vec<&Tile> = TILES
        .iter()
        .filter(|tile| match state {
            "images" => tile.kind == Kind::Image,
            "made" => tile.kind == Kind::Made,
            "typed" => tile.pt.to_lowercase().contains("azu"),
            _ => true,
        })
        .collect();
    if state == "by-colour" {
        shown.sort_by_key(|tile| tile.colour.0);
    }
    let textures: Vec<egui::TextureHandle> = shown
        .iter()
        .map(|tile| {
            let image = egui::ColorImage::filled([16, 9], rgb(tile.colour.1));
            ui.ctx()
                .load_texture(tile.pt, image, egui::TextureOptions::LINEAR)
        })
        .collect();
    let side = super::super::plugins_built::fundo(&tr, "fundo-changed");
    with_fixture(&tr, true, |input| {
        let mut input = input;
        input.fundo_side = (state == "expanded").then_some(&side);
        let (mut tiles, mut looks, mut order) = (Vec::new(), Vec::new(), Vec::new());
        for (key, (tile, texture)) in (1..).zip(shown.iter().zip(&textures)) {
            let name = say(lang, tile.pt, tile.en);
            if tile.kind == Kind::Made {
                order.push(BackgroundPlace::Look(looks.len()));
                looks.push(FundoTile {
                    id: key as u64,
                    name: name.to_owned(),
                    favorite: false,
                    live: false,
                    selected: false,
                    picture: FundoPicture::Still(texture.clone()),
                });
            } else {
                order.push(BackgroundPlace::File(tiles.len()));
                tiles.push(BackgroundTile {
                    key,
                    name,
                    swatch: RunSwatch::Image(texture),
                    video: tile.kind == Kind::Video,
                    pixels: None,
                });
            }
        }
        let song = input.run_order.rows.first().map(|row| row.title);
        let chosen = tiles
            .iter()
            .find(|tile| tile.name == say(lang, "Céu azul", "Blue sky"))
            .map(|tile| tile.key);
        let backgrounds = &mut input.backgrounds;
        backgrounds.tiles = &tiles;
        backgrounds.looks = &looks;
        backgrounds.order = &order;
        backgrounds.chosen = chosen;
        backgrounds.filter = match state {
            "images" => Some(BackgroundsFilter::Images),
            "made" => Some(BackgroundsFilter::Made),
            _ => None,
        };
        if state == "by-colour" {
            backgrounds.sort = BackgroundsSort::Colour;
        }
        if state == "typed" {
            backgrounds.search = say(lang, "azu", "blu");
        }
        backgrounds.expanded = state == "expanded";
        backgrounds.scope = BackgroundScope {
            song,
            goes: match state {
                "own" => BackgroundGoes::Song,
                "choosing" => BackgroundGoes::Choosing,
                _ => BackgroundGoes::RunOrder,
            },
            own: (state == "own").then(|| tiles[0].key),
            run: chosen,
            own_on_air: false,
            own_look: None,
            look_on_air: None,
            can_export: true,
        };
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
            fundos_expanded: state == "expanded",
        };
        for (menu, open) in [("fundos-sort-menu", "sort"), ("fundos-more-menu", "more")] {
            let id = egui::Id::unique(menu);
            if state == open {
                egui::Popup::open_id(ui.ctx(), id);
            } else {
                egui::Popup::close_id(ui.ctx(), id);
            }
        }
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
