//! Colours, fonts and design sizes. Sizes are at scale 1; widgets multiply by
//! [`Metrics`](super::Metrics).

use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke};
use patmos_core::FontFamily;

pub const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x14);
pub const PANEL: Color32 = Color32::from_rgb(0x14, 0x16, 0x1B);
pub const CARD: Color32 = Color32::from_rgb(0x16, 0x18, 0x1D);
pub const CONTROL: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x24);
pub const BORDER: Color32 = Color32::from_rgb(0x23, 0x26, 0x2E);
pub const CONTROL_BORDER: Color32 = Color32::from_rgb(0x34, 0x38, 0x46);
pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xEE);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(0xC3, 0xC8, 0xD2);
pub const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA7, 0xB3);
pub const STEP: Color32 = Color32::from_rgb(0x8E, 0x95, 0xA3);
pub const ACCENT: Color32 = Color32::from_rgb(0x4F, 0x8C, 0xFF);
pub const ACCENT_BG: Color32 = Color32::from_rgb(0x1B, 0x2A, 0x4A);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0xB9, 0xD1, 0xFF);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x12, 0x20);
pub const BLACK_TEXT: Color32 = Color32::from_rgb(0xFF, 0xB3, 0x7A);
/// Emphasis in the operator UI. The output uses the template's emphasis colour.
pub const EMPHASIS: Color32 = Color32::from_rgb(0xE2, 0xB3, 0x40);
/// Fill of a clear toggle while that flag is on: [`CONTROL`], shifted warm.
pub const WARM_FILL: Color32 = Color32::from_rgb(0x3A, 0x2C, 0x22);
/// Disabled label. Still readable on [`CONTROL`].
pub const DIM: Color32 = Color32::from_rgb(0x6E, 0x74, 0x82);
/// Dims the whole window under a floating panel.
pub const BACKDROP: Color32 = Color32::from_black_alpha(0x99);
/// Tint of a drop target while files hover over it.
pub const DROP_TINT: Color32 = Color32::from_rgba_premultiplied(0x0B, 0x14, 0x24, 36);
/// Width of the border of a drop target.
pub const DROP_BORDER: f32 = 3.0;
pub const HOVER: Color32 = Color32::from_rgb(0x24, 0x28, 0x32);

/// Close button. Solid red, white text, so leaving is obvious.
pub const CLOSE_FILL: Color32 = Color32::from_rgb(0xD9, 0x2D, 0x20);
pub const CLOSE_FILL_HOVER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
pub const CLOSE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Chosen pick-one button. Solid blue.
pub const CHOICE_FILL: Color32 = Color32::from_rgb(0x1D, 0x5F, 0xD1);
pub const CHOICE_BORDER: Color32 = Color32::from_rgb(0x4C, 0x8D, 0xF6);
pub const CHOICE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Save and create. Solid green.
pub const SAVE_FILL: Color32 = Color32::from_rgb(0x1F, 0x7A, 0x3E);
pub const SAVE_FILL_HOVER: Color32 = Color32::from_rgb(0x28, 0x94, 0x4B);
pub const SAVE_BORDER: Color32 = Color32::from_rgb(0x34, 0xA8, 0x53);
pub const SAVE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// "Create something new". Yellow, dark text, not a full-weight primary.
pub const ADD_FILL: Color32 = Color32::from_rgb(0xF2, 0xC2, 0x30);
pub const ADD_FILL_HOVER: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x4D);
pub const ADD_TEXT: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
/// The checklist bar at the foot of the run order: plain dark with no checklist, a soft red with none ticked,
/// yellow with some, green with all. The text on the yellow one is dark.
pub const CHECK_EMPTY: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
pub const CHECK_NONE: Color32 = Color32::from_rgb(0x7A, 0x3A, 0x3A);
pub const CHECK_SOME: Color32 = Color32::from_rgb(0xA8, 0x84, 0x1F);
pub const CHECK_ALL: Color32 = Color32::from_rgb(0x2F, 0x7A, 0x4B);
pub const CHECK_SOME_TEXT: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);

/// Sizes at scale 1. [`Metrics::px`] scales them.
pub const RADIUS: u8 = 6;
pub const RADIUS_SM: u8 = 4;
pub const RADIUS_LG: u8 = 8;
pub const GAP: f32 = 6.0;
/// Gap of a choice grid. The mock's grids use 4px.
pub const CHOICE_GAP: f32 = 4.0;
pub const PAD: f32 = 8.0;
pub const COMMAND_H: f32 = 32.0;
pub const KEY_W: f32 = 22.0;
pub const KEY_H: f32 = 16.0;
pub const MARK_W: f32 = 14.0;
pub const BUTTON_W: f32 = 120.0;
/// The red "Fechar" at the top right of a floating panel.
pub const CLOSE_W: f32 = 72.0;
pub const TILE_H: f32 = 66.0;
pub const FIELD_H: f32 = 32.0;
pub const NOTICE_H: f32 = 40.0;
pub const TITLE_H: f32 = 36.0;
pub const DIALOG_W: f32 = 440.0;
pub const DIALOG_H: f32 = 200.0;
pub const SLIDER_H: f32 = 32.0;
pub const SWITCH_H: f32 = 32.0;
pub const CHIP_H: f32 = 28.0;
pub const MENU_SIDE: f32 = 28.0;
/// Caret slot of a menu-bar root item, and the caret's own size.
pub const CARET_W: f32 = 12.0;
pub const CARET_SIZE: f32 = 7.0;
/// Inner padding of a menu-bar shortcut, which is tighter than [`PAD`] so six of them fit.
pub const SHORTCUT_PAD: f32 = 6.0;
/// One entry of a menu-bar menu, and the padding around the entries.
pub const MENU_ITEM_H: f32 = 30.0;
pub const MENU_PAD: f32 = 6.0;
/// Space above and below the hairline between two groups of entries.
pub const MENU_SEPARATOR_GAP: f32 = 4.0;
/// Width of a form inside a floating topic panel (Configurações pages), and the pairing QR.
pub const FORM_W: f32 = 404.0;
pub const QR_SIZE: f32 = 176.0;
/// Dot on a menu-bar root that has something to tell (phone remote on, OBS not connected).
pub const MARK_DOT: f32 = 3.5;
/// Run-order column: toolbar, rows, add buttons and the icon buttons on them.
pub const RUN_TOOLBAR_H: f32 = 30.0;
/// The checklist bar, one item of its open list, the tick box, the item's small x, and the share of the window
/// height the open list may take.
pub const CHECK_BAR_H: f32 = 30.0;
pub const CHECK_ITEM_H: f32 = 26.0;
pub const CHECK_BOX: f32 = 18.0;
pub const CHECK_X: f32 = 18.0;
pub const CHECK_POP_SHARE: f32 = 0.6;
pub const RUN_ROW_H: f32 = 32.0;
pub const RUN_SECTION_H: f32 = 30.0;
pub const RUN_ADD_H: f32 = 26.0;
pub const RUN_ROW_GAP: f32 = 3.0;
pub const RUN_INDENT: f32 = 14.0;
pub const RUN_ICON_BUTTON: f32 = 22.0;
pub const RUN_ROW_CONTROL: f32 = 20.0;
pub const RUN_GRIP_W: f32 = 14.0;
pub const RUN_SWATCH_W: f32 = 22.0;
pub const RUN_SWATCH_H: f32 = 14.0;
pub const RUN_KIND_W: f32 = 16.0;
pub const RUN_MENU_W: f32 = 232.0;
/// The section autoplay menu: its width, the typed-seconds box, and the gear (a share of its slot, and
/// radians a second it turns).
pub const RUN_AUTO_MENU_W: f32 = 264.0;
pub const RUN_AUTO_NUMBER_W: f32 = 64.0;
pub const RUN_GEAR_SIZE: f32 = 0.42;
pub const RUN_GEAR_TURN: f32 = 2.4;
/// "Publicar" and "Parar" on an announcement's row, and the yellow edge of the special section.
pub const RUN_PUBLISH_W: f32 = 72.0;
pub const RUN_PUBLISH_H: f32 = 22.0;
pub const RUN_SPECIAL_EDGE_W: f32 = 3.0;
/// Announcements sheet: the library column, the gap between columns, and the choices of "Por
/// quanto tempo" (a preset, "Indeterminado", the red "Parar" of an entry on air).
pub const ANNOUNCE_SIDE_W: f32 = 180.0;
pub const ANNOUNCE_COLUMN_GAP: f32 = 12.0;
pub const ANNOUNCE_PRESET_W: f32 = 52.0;
pub const ANNOUNCE_FOREVER_W: f32 = 108.0;
pub const ANNOUNCE_STOP_W: f32 = 56.0;
pub const ANNOUNCE_TEXT_MIN_H: f32 = 56.0;
pub const ANNOUNCE_LABEL_H: f32 = 16.0;
/// Library panels (Músicas, Slides, Mídia): a song or deck row, a media row (a 16:9 thumbnail), the
/// thumbnail, a caption, a tag pill, the columns of the target grid, the width of a playlist toggle,
/// of the "Nova playlist" button and of the right-click menu.
pub const LIB_ROW_H: f32 = 40.0;
pub const LIB_MEDIA_ROW_H: f32 = 46.0;
pub const LIB_THUMB_W: f32 = 64.0;
pub const LIB_THUMB_H: f32 = 36.0;
pub const LIB_LABEL_H: f32 = 16.0;
pub const LIB_TAG_H: f32 = 16.0;
pub const LIB_TAG_PAD: f32 = 6.0;
pub const LIB_TARGET_COLUMNS: usize = 3;
pub const LIB_LIST_W: f32 = 96.0;
pub const LIB_PLAYLIST_BUTTON_W: f32 = 112.0;
pub const LIB_MENU_W: f32 = 232.0;
/// Song detail window: columns of the version grid and the width of the small "+ Versão" button.
pub const DETAIL_COLUMNS: usize = 2;
pub const DETAIL_ADD_W: f32 = 112.0;
/// New run order, previous run orders and the run-order template sheet: the columns of a
/// template grid, the width of the "Abrir" and "Copiar" buttons, of a small ↑ ↓ × button and
/// of a time field, and the height of a caption.
pub const SETUP_GRID_COLUMNS: usize = 2;
pub const SETUP_MODE_COLUMNS: usize = 3;
pub const SETUP_ACTION_W: f32 = 72.0;
pub const SETUP_ICON_W: f32 = 30.0;
pub const SETUP_TIME_W: f32 = 96.0;
pub const SETUP_LABEL_H: f32 = 18.0;
pub const SETUP_ADD_W: f32 = 120.0;
pub const SETUP_NEW_W: f32 = 168.0;
/// Pointer distance from the list's top or bottom edge where a drag scrolls it.
pub const RUN_DRAG_SCROLL_EDGE: f32 = 24.0;
/// A song open in the centre: the mini cards, the search field, the preview and its thumbnails.
pub const FONT_SLIDE: f32 = 14.0;
pub const SLIDE_MINI_MIN_H: f32 = 52.0;
pub const SLIDE_HEAD_H: f32 = 18.0;
pub const SLIDE_TAG_W: f32 = 66.0;
pub const SLIDE_TAG_H: f32 = 16.0;
pub const SLIDE_PENCIL: f32 = 22.0;
pub const SLIDE_STROKE: f32 = 2.0;
pub const SEARCH_BUTTON_W: f32 = 32.0;
pub const SEARCH_COUNT_W: f32 = 56.0;
pub const MODE_GRID_W: f32 = 200.0;
pub const GO_LIVE_W: f32 = 96.0;
pub const THUMB_W: f32 = 132.0;
pub const THUMB_CAPTION_H: f32 = 16.0;
pub const NOTE_H: f32 = 22.0;
pub const SONG_BUTTON_W: f32 = 120.0;
/// Text models sheet: the models column, the gap between columns, the label and the typed
/// readout of a field row, a colour swatch, and the song bar's model drop-down.
pub const MODEL_LIST_W: f32 = 190.0;
pub const MODEL_COLUMN_GAP: f32 = 12.0;
pub const MODEL_LABEL_W: f32 = 140.0;
pub const MODEL_VALUE_W: f32 = 108.0;
pub const MODEL_SLIDER_MIN: f32 = 96.0;
pub const MODEL_SWATCH_W: f32 = 44.0;
pub const MODEL_PICKER_W: f32 = 168.0;
/// Song editor sheet: the gap between its two sides, the share of the width the left side takes,
/// a caption, the narrow key field, the least height of the lyrics box, the most height of the
/// graph, the rows of the song list of a new version, and the most a lines-per-slide button
/// offers.
pub const EDITOR_COLUMN_GAP: f32 = 12.0;
pub const EDITOR_LEFT_SHARE: f32 = 0.48;
pub const EDITOR_LABEL_H: f32 = 16.0;
pub const EDITOR_KEY_W: f32 = 96.0;
pub const EDITOR_TEXT_MIN_H: f32 = 96.0;
pub const EDITOR_GRAPH_MAX_H: f32 = 170.0;
pub const EDITOR_PICK_ROWS: usize = 3;
/// Shares of a row: the song title in the title, artist and key row, and the widest the key box
/// and the arrangement's side column take.
pub const EDITOR_TITLE_SHARE: f32 = 0.55;
pub const EDITOR_KEY_SHARE: f32 = 0.25;
pub const ARR_SIDE_SHARE: f32 = 0.45;
pub const ARR_NAME_SHARE: f32 = 0.4;
pub const EDITOR_MAX_LINES: usize = 6;
/// Arrangement sheet: a chip, the label, name and first-line columns of the section table.
pub const ARR_CHIP_W: f32 = 52.0;
pub const ARR_LABEL_W: f32 = 88.0;
pub const ARR_NAME_W: f32 = 168.0;
pub const ARR_SIDE_W: f32 = 420.0;
/// The song as a cycle: a node, the gap between two nodes (room for an arrow and its numbers), the
/// padding around the drawing, the first arc's rise above a node and each further lane's extra
/// rise, a self-loop's rise, the strip kept for the numbers, the arrowhead, and the stroke of an
/// arrow: plain, just taken, out of the current node, and the planned one.
pub const GRAPH_NODE_W: f32 = 84.0;
pub const GRAPH_NODE_H: f32 = 34.0;
pub const GRAPH_GAP: f32 = 40.0;
pub const GRAPH_PAD: f32 = 8.0;
pub const GRAPH_LIFT: f32 = 16.0;
pub const GRAPH_LANE: f32 = 13.0;
pub const GRAPH_LOOP: f32 = 24.0;
pub const GRAPH_NUMBER_H: f32 = 12.0;
pub const GRAPH_ARROW: f32 = 6.0;
pub const GRAPH_EDGE_W: f32 = 1.5;
pub const GRAPH_EDGE_NOW_W: f32 = 2.5;
pub const GRAPH_EDGE_OUT_W: f32 = 2.0;
pub const GRAPH_EDGE_PLAN_W: f32 = 3.0;
pub const GRAPH_DASH: f32 = 5.0;
pub const GRAPH_DASH_GAP: f32 = 3.0;
pub const GRAPH_NODE_BORDER: f32 = 1.5;
pub const GRAPH_OPTION_BORDER: f32 = 2.5;
/// A node label is cut to this many characters, with an ellipsis.
pub const GRAPH_LABEL_CHARS: usize = 12;
/// Backgrounds panel under the live monitor: thumbnail columns, the caption under a thumbnail,
/// the "Pré-visualizar" button of a video, the ↻ mark, and the player that opens over the window.
pub const BG_COLUMNS: usize = 2;
pub const BG_NAME_H: f32 = 18.0;
pub const BG_PREVIEW_H: f32 = 22.0;
pub const BG_LOOP_MARK: f32 = 16.0;
pub const BG_PLAYER_W: f32 = 760.0;
pub const BG_PLAYER_MARGIN: f32 = 24.0;
/// The monitor's corner tags: "AO VIVO" and the background's name.
pub const MON_TAG_H: f32 = 16.0;
pub const MON_TAG_PAD: f32 = 6.0;
pub const MON_TAG_INSET: f32 = 4.0;
/// Type of the sample text over the preview player, as a share of the picture height.
pub const BG_SAMPLE_TEXT: f32 = 0.09;
pub const FONT_BODY: f32 = 13.0;
pub const FONT_SMALL: f32 = 11.0;
pub const FONT_KEY: f32 = 10.0;
pub const FONT_TITLE: f32 = 16.0;

// Timing recording.
pub const REC_MODE_W: f32 = 340.0;
pub const REC_HERO_H: f32 = 150.0;
pub const REC_MARK_H: f32 = 56.0;
pub const REC_ROW_MIN_H: f32 = 40.0;
pub const REC_TIME_W: f32 = 84.0;
pub const REC_HEAD_H: f32 = 18.0;
pub const FONT_HERO: f32 = 26.0;
pub const FONT_HERO_NEXT: f32 = 15.0;

/// Dark visuals in the design's colours, for the widgets egui draws itself (combo box, checkbox,
/// scroll bars, panel separators).
///
/// Also turns off keyboard zoom. That zoom is global, so Ctrl/Cmd +/− would scale the output
/// viewport as well as the operator window. Both interfaces call this once at startup.
pub fn apply_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = CONTROL;
    visuals.extreme_bg_color = CONTROL;
    visuals.window_stroke = Stroke::new(1.0, CONTROL_BORDER);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SOFT);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.weak_bg_fill = CONTROL;
        widget.bg_fill = CONTROL;
        widget.bg_stroke = Stroke::new(1.0, CONTROL_BORDER);
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.corner_radius = CornerRadius::same(6);
    }
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.selection.bg_fill = ACCENT_BG;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    // The rail is `inactive.bg_fill`. CONTROL is the same tone as the panels, so a slider
    // showed only its thumb. CONTROL_BORDER is the track; the accent run up to the thumb is
    // `selection.bg_fill`, which `slider_trailing_fill` turns on for every slider.
    visuals.widgets.inactive.bg_fill = CONTROL_BORDER;
    visuals.slider_trailing_fill = true;
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
    ctx.set_fonts(fonts());
    ctx.options_mut(|options| {
        options.zoom_with_keyboard = false;
    });
}

const SANS: &str = "inter";
const SEMIBOLD: &str = "inter-semibold";
const BOLD: &str = "inter-bold";
const SERIF: &str = "source-serif";
const SERIF_BOLD: &str = "source-serif-bold";
const DISPLAY: &str = "montserrat";
const DISPLAY_BOLD: &str = "montserrat-bold";

/// Bundled OFL faces as named families, since egui has no font weights. egui's own fonts stay
/// as fallbacks.
///
/// Sans is Inter. Serif is Source Serif 4.005 (Regular and Bold). Display is Montserrat 7.222
/// (Regular and Bold). The proportional family stays Inter Regular, which is the operator UI.
fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            SANS,
            &include_bytes!("../../assets/fonts/Inter-Regular.ttf")[..],
        ),
        (
            SEMIBOLD,
            &include_bytes!("../../assets/fonts/Inter-SemiBold.ttf")[..],
        ),
        (
            BOLD,
            &include_bytes!("../../assets/fonts/Inter-Bold.ttf")[..],
        ),
        (
            SERIF,
            &include_bytes!("../../assets/fonts/SourceSerif4-Regular.ttf")[..],
        ),
        (
            SERIF_BOLD,
            &include_bytes!("../../assets/fonts/SourceSerif4-Bold.ttf")[..],
        ),
        (
            DISPLAY,
            &include_bytes!("../../assets/fonts/Montserrat-Regular.ttf")[..],
        ),
        (
            DISPLAY_BOLD,
            &include_bytes!("../../assets/fonts/Montserrat-Bold.ttf")[..],
        ),
    ] {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
    }
    let fallbacks = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (family, first) in [
        (egui::FontFamily::Proportional, SANS),
        (egui::FontFamily::Name(SANS.into()), SANS),
        (egui::FontFamily::Name(SEMIBOLD.into()), SEMIBOLD),
        (egui::FontFamily::Name(BOLD.into()), BOLD),
        (egui::FontFamily::Name(SERIF.into()), SERIF),
        (egui::FontFamily::Name(SERIF_BOLD.into()), SERIF_BOLD),
        (egui::FontFamily::Name(DISPLAY.into()), DISPLAY),
        (egui::FontFamily::Name(DISPLAY_BOLD.into()), DISPLAY_BOLD),
    ] {
        let mut list = vec![first.to_owned()];
        list.extend(fallbacks.iter().cloned());
        fonts.families.insert(family, list);
    }
    fonts
}

/// A slide face. Bold is that family's bold file. Italic is faux, set on the text format.
/// Needs [`apply_style`] to have run on the context.
///
/// The output window draws with this. The family files and the sizes callers pass are unchanged
/// by [`Metrics`]: projector text does not follow the operator scale.
pub fn slide_font(family: FontFamily, bold: bool, size: f32) -> FontId {
    let name = match (family, bold) {
        (FontFamily::Sans, false) => SANS,
        (FontFamily::Sans, true) => BOLD,
        (FontFamily::Serif, false) => SERIF,
        (FontFamily::Serif, true) => SERIF_BOLD,
        (FontFamily::Display, false) => DISPLAY,
        (FontFamily::Display, true) => DISPLAY_BOLD,
    };
    FontId::new(size, egui::FontFamily::Name(name.into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(SANS.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(SEMIBOLD.into()))
}

/// Inter Bold. Needs [`apply_style`] to have run on the context.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(BOLD.into()))
}
