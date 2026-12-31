//! Ticket 86 as built: the real window with the deck of the draft `ux-fit`.

use eframe::egui;
use patmos_core::Encaixe;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::FRAMES;
use crate::app::view::{
    Busy, Centre, OpenItem, RunMenu, RunRow, RunSwatch, ViewerCard, ViewerContent, ViewerDeck,
    ViewerState, Visibility, centre_item_menu, draw_card_menu, frame, set_fit_menu,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fit-built",
    states: &["header", "selected", "mixed", "one-image", "run-order"],
    frames: FRAMES,
    draw,
};

const COUNT: usize = 8;

/// A gradient with a hard edge all round, so a crop shows.
fn photo(ui: &egui::Ui, size: [usize; 2]) -> egui::TextureHandle {
    let ctx = ui.ctx();
    let id = egui::Id::unique(("fit-photo", size));
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let theme = patmos_kit::ThemeExt::theme(ui);
    let pixels = (0..size[1])
        .flat_map(|y| (0..size[0]).map(move |x| (x, y)))
        .map(|(x, y)| {
            let edge = x < 4 || y < 4 || x + 4 >= size[0] || y + 4 >= size[1];
            if edge {
                theme.text.primary
            } else {
                let down = y as f32 / size[1] as f32;
                theme.accent.base.lerp_to_gamma(theme.surface.card, down)
            }
        })
        .collect();
    let image = egui::ColorImage::new(size, pixels);
    let texture = ctx.load_texture("fit-photo", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let upright = photo(ui, [120, 170]);
    let wide = photo(ui, [320, 180]);
    let cards: Vec<ViewerCard<'_>> = (0..COUNT)
        .map(|index| ViewerCard {
            swatch: RunSwatch::Image(if index % 3 == 0 { &upright } else { &wide }),
            live: false,
            waiting: false,
            previewed: false,
            selected: state == "selected" && [3, 4, 6].contains(&index),
            encaixe: match (state, index) {
                ("mixed", 0) => Encaixe::Fill,
                ("mixed", 3) => Encaixe::Stretch,
                ("mixed", 6) => Encaixe::Original,
                _ => Encaixe::Fit,
            },
            pixels: Some(if index % 3 == 0 {
                [1200, 1700]
            } else {
                [1920, 1080]
            }),
        })
        .collect();
    let name = if lang == "en" { "Photos" } else { "Fotos" };
    with_fixture(&tr, true, |input| {
        // Shortened, so it can borrow the cards of this screen.
        let mut input = input;
        let rows: Vec<RunRow<'_>> = input
            .run_order
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| RunRow {
                id: row.id,
                kind: row.kind,
                title: if index == 3 { name } else { row.title },
                live: row.live,
                selected: index == 3,
                swatch: None,
                menu: RunMenu {
                    encaixe: (index == 3).then_some(Encaixe::Fit),
                    show_file: index == 3,
                    ..RunMenu::default()
                },
                air: None,
                special: false,
                fixed: false,
                auto: None,
            })
            .collect();
        input.run_order.rows = &rows;
        input.open_item = Some(rows[3].id);
        input.song = None;
        input.viewer = Some(ViewerState {
            name,
            content: ViewerContent::Deck(ViewerDeck {
                id: rows[3].id,
                cards: &cards,
                interval_ms: None,
                looping: false,
                presets: &[],
                zoom: 160,
                open: 0,
            }),
            output_aspect: 16.0 / 9.0,
            frame_px: [1920, 1080],
            projection: true,
        });
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: false,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Deck,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        centre_item_menu(ui.ctx(), state == "run-order");
        draw_card_menu(ui.ctx(), (state == "one-image").then_some(2));
        let fit = matches!(state, "header" | "selected" | "mixed");
        set_fit_menu(ui.ctx(), fit);
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
