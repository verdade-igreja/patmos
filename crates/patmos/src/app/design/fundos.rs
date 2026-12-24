//! Part 13, Fundos panel: design screens `fundos-a` (position bar) and `fundos-b` (tile-size
//! slider), and `fundos`, the built view. Today's window is drawn first on the design screens;
//! the draft panel (`view/fundos_design.rs`) is painted over the new regions. Fixture names
//! and colours are invented.

use std::sync::OnceLock;

use eframe::egui::{self, Rect};
use patmos_kit::ThemeExt;

use super::super::view::fundos_design::{
    self, Mode, Panel, Tile, VariantKind, default_size, metrics_of, regions,
};
use super::super::view::{
    BackgroundTile, BackgroundsState, BackgroundsTab, Busy, Centre, FrameIn, MonitorState,
    OpenItem, RunSwatch, Visibility, frame,
};
use super::Screen;
use super::centre_today::FRAMES;
use super::plugins::{LOOKS, rgb};
use super::today_panels::{editor_slides, house_song, with_live};
use crate::i18n::Tr;

const STATES: &[&str] = &[
    "docked-1",
    "docked-2",
    "docked-4",
    "expanded",
    "search",
    "search-empty",
    "animados",
    "gerados",
    "page",
];

/// Built view: the product window after tickets 02 to 06, same fixture as the design screens.
const BUILT_STATES: &[&str] = &[
    "docked-1",
    "docked-2",
    "docked-4",
    "expanded",
    "search",
    "search-empty",
    "animados",
    "gerados",
    "page",
    "look-preview",
];

pub(super) const SCREEN: Screen = Screen {
    name: "fundos",
    states: BUILT_STATES,
    frames: FRAMES,
    draw: draw_built,
};

pub(super) const SCREEN_A: Screen = Screen {
    name: "fundos-a",
    states: STATES,
    frames: FRAMES,
    draw: draw_a,
};

pub(super) const SCREEN_B: Screen = Screen {
    name: "fundos-b",
    states: STATES,
    frames: FRAMES,
    draw: draw_b,
};

const IMAGES: [(&str, &str, [u8; 3]); 32] = [
    ("Céu de manhã", "Morning sky", [70, 110, 160]),
    ("Cruz", "Cross", [60, 80, 70]),
    ("Trigo dourado", "Golden wheat", [160, 130, 50]),
    ("Mar calmo", "Calm sea", [30, 90, 130]),
    ("Luzes da cidade", "City lights", [40, 40, 70]),
    ("Cruz ao entardecer", "Cross at dusk", [120, 70, 40]),
    ("Campo verde", "Green field", [50, 110, 55]),
    ("Céu azul", "Blue sky", [40, 90, 180]),
    ("Areia clara", "Pale sand", [180, 160, 120]),
    ("Noite estrelada", "Starry night", [15, 20, 40]),
    ("Rio", "River", [40, 80, 100]),
    ("Outono", "Autumn", [140, 80, 30]),
    ("Neblina", "Fog", [120, 125, 130]),
    ("Jardim", "Garden", [70, 120, 60]),
    ("Pedras", "Stones", [90, 85, 80]),
    ("Horizonte azul", "Blue horizon", [35, 70, 140]),
    ("Montanhas", "Mountains", [55, 75, 65]),
    ("Vale", "Valley", [80, 100, 60]),
    ("Lago", "Lake", [40, 85, 120]),
    ("Trilha", "Path", [110, 90, 50]),
    ("Farol", "Lighthouse", [50, 60, 90]),
    ("Oliveiras", "Olive trees", [70, 95, 45]),
    ("Deserto", "Desert", [170, 140, 90]),
    ("Cachoeira", "Waterfall", [45, 95, 115]),
    ("Pôr do sol", "Sunset", [150, 80, 50]),
    ("Neve", "Snow", [170, 180, 190]),
    ("Floresta", "Forest", [35, 70, 40]),
    ("Catedral", "Cathedral", [80, 70, 90]),
    ("Ponte", "Bridge", [75, 75, 85]),
    ("Vinhedo", "Vineyard", [90, 50, 70]),
    ("Costa", "Coast", [50, 100, 130]),
    ("Alvorada", "Dawn", [90, 70, 110]),
];

/// Generated stills: pt-BR, en, top, bottom (equal for a flat colour). Richer hues first,
/// then the twelve dark ones. Dark enough for white lyrics at 4.5:1.
const GENERATED: [(&str, &str, [u8; 3], [u8; 3]); 24] = [
    ("Céu", "Sky", [70, 110, 160], [70, 110, 160]),
    ("Dourado", "Gold", [141, 114, 44], [88, 70, 26]),
    ("Marinho", "Marine", [30, 90, 130], [30, 90, 130]),
    ("Azul", "Blue", [40, 90, 180], [22, 48, 110]),
    ("Verde", "Green", [50, 110, 55], [50, 110, 55]),
    ("Terracota", "Terracotta", [120, 70, 40], [120, 70, 40]),
    ("Bege", "Beige", [131, 116, 87], [131, 116, 87]),
    ("Outono", "Autumn", [140, 80, 30], [90, 48, 18]),
    ("Horizonte", "Horizon", [70, 110, 160], [35, 70, 140]),
    ("Oliva", "Olive", [70, 95, 45], [70, 95, 45]),
    ("Poente", "Sunset", [150, 80, 50], [80, 36, 24]),
    ("Turquesa", "Turquoise", [30, 131, 126], [12, 60, 70]),
    ("Noite", "Night", [8, 12, 28], [8, 12, 28]),
    ("Carvão", "Charcoal", [22, 22, 24], [22, 22, 24]),
    ("Ardósia", "Slate", [24, 30, 38], [24, 30, 38]),
    ("Vinho", "Wine", [48, 12, 22], [18, 6, 12]),
    ("Floresta", "Forest", [10, 28, 18], [4, 12, 8]),
    ("Oceano", "Ocean", [8, 28, 40], [4, 12, 20]),
    ("Crepúsculo", "Dusk", [28, 16, 42], [10, 6, 18]),
    ("Âmbar", "Amber", [42, 24, 10], [16, 8, 4]),
    ("Musgo", "Moss", [22, 32, 16], [8, 14, 6]),
    ("Índigo", "Indigo", [16, 18, 48], [6, 8, 22]),
    ("Brasa", "Ember", [42, 14, 12], [16, 6, 6]),
    ("Névoa", "Mist", [28, 32, 40], [12, 14, 20]),
];

const WINDOW: super::super::view::Visibility = Visibility {
    panel: true,
    live_monitor: true,
    strip: true,
    graph: false,
    fundos: true,
    fundos_rows: 1,
    preview: false,
};

fn draw_built(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let en = lang == "en";
    with_live(&tr, |base| {
        paint_built(ui, &tr, base, state, en);
    });
}

fn rows_of(state: &str) -> u8 {
    match state {
        "docked-2" => 2,
        "docked-4" => 4,
        _ => 1,
    }
}

fn window_of(state: &str) -> Visibility {
    Visibility {
        fundos_rows: rows_of(state),
        ..WINDOW
    }
}

fn paint_built(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>, state: &str, en: bool) {
    let query = search_of(state, en);
    let names: Vec<(i64, String)> = IMAGES
        .iter()
        .enumerate()
        .filter(|(_, (pt, name, _))| {
            super::super::fundo_search::name_matches(if en { name } else { pt }, query)
        })
        .map(|(index, (pt, name, _))| (index as i64 + 1, if en { *name } else { *pt }.to_owned()))
        .collect();
    let tiles: Vec<BackgroundTile<'_>> = names
        .iter()
        .map(|(key, name)| BackgroundTile {
            key: *key,
            name,
            swatch: RunSwatch::Pending,
            video: false,
            pixels: None,
        })
        .collect();
    let cruz_name = if en { IMAGES[1].1 } else { IMAGES[1].0 };
    let cruz = tr.t_args("monitor-background", &[("name", cruz_name.to_owned())]);
    if state == "page" {
        paint_window(ui, tr, base, state, en);
        return;
    }
    let expanded = state == "expanded";
    let centre = Centre {
        open: OpenItem::Song,
        busy: Busy::None,
        page: false,
        fundos_expanded: expanded,
    };
    let window = window_of(state);
    if state == "animados" || state == "gerados" || state == "look-preview" {
        let name = if state == "gerados" {
            if en {
                patmos_library::recipes()[0].name_en
            } else {
                patmos_library::recipes()[0].name_pt
            }
        } else if en {
            "Light rays"
        } else {
            "Raios de luz"
        };
        let look = tr.t_args("monitor-background", &[("name", name.to_owned())]);
        let look_tiles = looks(tr, state);
        let preview_sample = tr.t("bg-preview-sample");
        let generated_names: Vec<String> = if state == "gerados" {
            patmos_library::recipes()
                .iter()
                .map(|recipe| {
                    if en {
                        recipe.name_en.to_owned()
                    } else {
                        recipe.name_pt.to_owned()
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let generated_textures: Vec<egui::TextureHandle> = if state == "gerados" {
            generated_thumbs()
                .iter()
                .zip(patmos_library::recipes())
                .map(|(thumb, recipe)| {
                    ui.ctx().load_texture(
                        format!("generated-{}", recipe.id),
                        thumb.clone(),
                        egui::TextureOptions::LINEAR,
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        let generated_tiles: Vec<BackgroundTile<'_>> = generated_names
            .iter()
            .zip(generated_textures.iter())
            .enumerate()
            .map(|(index, (name, texture))| BackgroundTile {
                key: index as i64 + 1,
                name,
                swatch: RunSwatch::Image(texture),
                video: false,
                pixels: Some([patmos_library::STILL_WIDTH, patmos_library::STILL_HEIGHT]),
            })
            .collect();
        let input = FrameIn {
            monitors: MonitorState {
                background: Some(&look),
                ..base.monitors
            },
            backgrounds: BackgroundsState {
                tab: if state == "gerados" {
                    BackgroundsTab::Generated
                } else {
                    BackgroundsTab::Animated
                },
                tiles: if state == "gerados" {
                    &generated_tiles
                } else {
                    &tiles
                },
                looks: &look_tiles,
                chosen: if state == "gerados" { Some(1) } else { None },
                rows: rows_of(state),
                search: query,
                colour_on: false,
                expanded: false,
                ..base.backgrounds
            },
            bg_preview: (state == "look-preview").then(|| {
                static STARTED: OnceLock<std::time::Instant> = OnceLock::new();
                let started = *STARTED.get_or_init(std::time::Instant::now);
                crate::app::view::PreviewState {
                    title: name,
                    frame: None,
                    sample: &preview_sample,
                    look: Some(crate::app::view::FundoPicture::Moving {
                        recipe: super::look_preview_recipe(),
                        started,
                        at: std::time::Instant::now(),
                    }),
                    aspect: 16.0 / 9.0,
                }
            }),
            ..base
        };
        let _ = frame(ui, window, centre, tr, &input);
        return;
    }
    let input = FrameIn {
        monitors: MonitorState {
            background: Some(&cruz),
            ..base.monitors
        },
        backgrounds: BackgroundsState {
            tiles: &tiles,
            chosen: Some(2),
            rows: rows_of(state),
            search: query,
            colour_on: false,
            expanded,
            ..base.backgrounds
        },
        ..base
    };
    let _ = frame(ui, window, centre, tr, &input);
}

fn draw_a(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, VariantKind::Position);
}

fn draw_b(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, VariantKind::Size);
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str, kind: VariantKind) {
    let tr = Tr::new(lang);
    let en = lang == "en";
    with_live(&tr, |base| {
        let live_rows = base.live_rows.clone();
        paint_window(ui, &tr, base, state, en);
        if state == "page" {
            return;
        }
        let window = ui.max_rect();
        let metrics = metrics_of(window);
        let mode = mode_of(state);
        let pic = fundos_design::PIC_H;
        let laid = regions(window, mode, metrics, pic);
        overpaint(ui, &laid, live_rows.as_ref(), metrics, state);
        let tiles_owned = tiles(en, state);
        let tiles: Vec<Tile<'_>> = tiles_owned
            .iter()
            .map(|(name, video, on_air, fill, bottom)| Tile {
                name,
                video: *video,
                on_air: *on_air,
                fill: *fill,
                bottom: *bottom,
            })
            .collect();
        let looks = looks(&tr, state);
        let empty = empty_message(state, en);
        let search = search_of(state, en);
        let playlist = if en { "Service" } else { "Culto" };
        let panel = Panel {
            mode,
            kind,
            tab: match state {
                "animados" => 2,
                "gerados" => 3,
                _ => 0,
            },
            playlist,
            search,
            colour_on: false,
            tiles: &tiles,
            looks: &looks,
            empty,
            first_row: 0,
            size: default_size(),
        };
        fundos_design::show(ui, laid.fundos, metrics, &tr, &panel);
    });
}

fn mode_of(state: &str) -> Mode {
    match state {
        "docked-2" => Mode::Docked { rows: 2 },
        "docked-4" => Mode::Docked { rows: 4 },
        "expanded" => Mode::Expanded,
        "page" => Mode::Page,
        _ => Mode::Docked { rows: 1 },
    }
}

/// Thumbnails of the shipped stills, painted once for the design screenshots.
fn generated_thumbs() -> &'static [egui::ColorImage] {
    static THUMBS: OnceLock<Vec<egui::ColorImage>> = OnceLock::new();
    THUMBS.get_or_init(|| {
        patmos_library::recipes()
            .iter()
            .map(|recipe| {
                let rgb = patmos_library::paint_rgb(recipe);
                let full = image::RgbImage::from_raw(
                    patmos_library::STILL_WIDTH,
                    patmos_library::STILL_HEIGHT,
                    rgb,
                )
                .expect("recipe pixels");
                let thumb = image::DynamicImage::ImageRgb8(full).thumbnail(320, 180);
                let rgb = thumb.to_rgb8();
                egui::ColorImage::from_rgb(
                    [rgb.width() as usize, rgb.height() as usize],
                    rgb.as_raw(),
                )
            })
            .collect()
    })
}

fn search_of(state: &str, en: bool) -> &'static str {
    match state {
        "search" => {
            if en {
                "blue"
            } else {
                "azul"
            }
        }
        "search-empty" => "xyzzy",
        _ => "",
    }
}

fn empty_message(state: &str, en: bool) -> Option<&'static str> {
    (state == "search-empty").then_some(if en {
        "No backgrounds found."
    } else {
        "Nenhum fundo encontrado."
    })
}

fn tiles(en: bool, state: &str) -> Vec<(&'static str, bool, bool, egui::Color32, egui::Color32)> {
    if state == "gerados" {
        return GENERATED
            .iter()
            .enumerate()
            .map(|(index, (pt, name, top, bottom))| {
                (
                    if en { *name } else { *pt },
                    false,
                    index == 0,
                    rgb(*top),
                    rgb(*bottom),
                )
            })
            .collect();
    }
    IMAGES
        .iter()
        .filter(|(pt, name, _)| {
            if state == "search" {
                let n = if en { *name } else { *pt };
                n.to_lowercase().contains(if en { "blue" } else { "azul" })
            } else {
                state != "search-empty"
            }
        })
        .enumerate()
        .map(|(index, (pt, name, fill))| {
            let colour = rgb(*fill);
            (
                if en { *name } else { *pt },
                false,
                index == 1 && state != "search" && state != "search-empty",
                colour,
                colour,
            )
        })
        .collect()
}

fn looks(tr: &Tr, state: &str) -> Vec<crate::app::view::FundoTile> {
    if state != "animados" && state != "look-preview" {
        return Vec::new();
    }
    let en = tr.lang() == "en";
    LOOKS
        .iter()
        .enumerate()
        .map(|(index, row)| crate::app::view::FundoTile {
            id: index as u64 + 1,
            name: (if en { row.1 } else { row.0 }).to_owned(),
            favorite: row.4,
            live: index == 0,
            selected: index == 0,
            picture: crate::app::view::FundoPicture::Stand {
                field: rgb(row.2),
                light: rgb(row.3),
            },
        })
        .collect()
}

fn paint_window(ui: &mut egui::Ui, tr: &Tr, base: FrameIn<'_>, state: &str, en: bool) {
    if state == "page" {
        let song = house_song(en);
        let text = patmos_core::to_text(&song);
        let slides = editor_slides(tr, &song);
        let version = if en {
            "Acoustic".to_owned()
        } else {
            "Acústica".to_owned()
        };
        let title = tr.t("song-editor-edit");
        let hint = tr.t("song-editor-version-new");
        let editor = crate::app::view::EditorState {
            title: &title,
            mode: crate::app::view::EditorMode::Edit,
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
        let input = FrameIn {
            page: Some(crate::app::view::Page::SongEditor),
            song_editor: Some(editor),
            backgrounds: BackgroundsState {
                tab: BackgroundsTab::Images,
                ..base.backgrounds
            },
            ..base
        };
        let centre = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: true,
            fundos_expanded: false,
        };
        let _ = frame(ui, WINDOW, centre, tr, &input);
        return;
    }
    let centre = Centre {
        open: OpenItem::Song,
        busy: Busy::None,
        page: false,
        fundos_expanded: false,
    };
    if state == "animados" || state == "gerados" {
        let name = if state == "gerados" {
            if en { GENERATED[0].1 } else { GENERATED[0].0 }
        } else if en {
            "Light rays"
        } else {
            "Raios de luz"
        };
        let look = tr.t_args("monitor-background", &[("name", name.to_owned())]);
        let look_tiles = looks(tr, state);
        let input = FrameIn {
            monitors: MonitorState {
                background: Some(&look),
                ..base.monitors
            },
            backgrounds: BackgroundsState {
                tab: if state == "gerados" {
                    BackgroundsTab::Generated
                } else {
                    BackgroundsTab::Animated
                },
                tiles: if state == "gerados" {
                    &[]
                } else {
                    base.backgrounds.tiles
                },
                looks: &look_tiles,
                chosen: None,
                ..base.backgrounds
            },
            ..base
        };
        let _ = frame(ui, WINDOW, centre, tr, &input);
        return;
    }
    let _ = frame(ui, WINDOW, centre, tr, &base);
}

fn overpaint(
    ui: &mut egui::Ui,
    laid: &fundos_design::Regions,
    live_rows: Option<&crate::app::view::LiveRowsState>,
    metrics: patmos_kit::Metrics,
    state: &str,
) {
    let theme = ui.theme();
    if state == "expanded" {
        ui.painter()
            .rect_filled(laid.fundos, 0, theme.surface.panel);
        return;
    }
    // Cover today's strip, the extra centre the new strip takes, and the foot of the right column.
    let cover = Rect::from_min_max(
        laid.fundos.left_top(),
        laid.window.right_bottom()
            - eframe::egui::vec2(0.0, laid.window.bottom() - laid.fundos.bottom()),
    );
    let _ = cover;
    ui.painter().rect_filled(
        Rect::from_min_max(
            laid.fundos.min,
            eframe::egui::pos2(laid.window.right(), laid.fundos.bottom()),
        ),
        0,
        theme.surface.panel,
    );
    if laid.live_rows.height() > 0.0 {
        crate::app::view::live_rows_show(ui, laid.live_rows, metrics, live_rows);
    }
    // Fill any leftover under the shortened live rows down to the strip.
    if laid.monitors.bottom() < laid.fundos.top() {
        ui.painter().rect_filled(
            Rect::from_min_max(
                eframe::egui::pos2(laid.monitors.left(), laid.monitors.bottom()),
                eframe::egui::pos2(laid.monitors.right(), laid.fundos.top()),
            ),
            0,
            theme.surface.bg,
        );
    }
}
