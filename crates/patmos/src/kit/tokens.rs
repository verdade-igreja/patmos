//! Colours, fonts and design sizes. Sizes are at scale 1; widgets multiply by
//! [`Metrics`](super::Metrics).

use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Shadow, Stroke, Vec2};
use patmos_core::FontFamily;

use super::Metrics;

/// Colours by role. Views name a role, never a hex. The flat names below are aliases kept until the
/// views move over.
pub mod surface {
    use super::Color32;

    pub const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x14);
    pub const PANEL: Color32 = Color32::from_rgb(0x14, 0x16, 0x1B);
    pub const CARD: Color32 = Color32::from_rgb(0x16, 0x18, 0x1D);
    pub const CONTROL: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x24);
    pub const HOVER: Color32 = Color32::from_rgb(0x24, 0x28, 0x32);
    /// Dims the whole window under a floating panel.
    pub const BACKDROP: Color32 = Color32::from_black_alpha(0x99);
    /// Dark cap under a key hint, resting, disabled and on a pressed button.
    pub const KEYCAP: Color32 = Color32::from_black_alpha(70);
    pub const KEYCAP_DIM: Color32 = Color32::from_black_alpha(30);
    pub const KEYCAP_PRESS: Color32 = Color32::from_black_alpha(50);
}

pub mod text {
    use super::Color32;

    pub const PRIMARY: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xEE);
    pub const SOFT: Color32 = Color32::from_rgb(0xC3, 0xC8, 0xD2);
    pub const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA7, 0xB3);
    pub const STEP: Color32 = Color32::from_rgb(0x8E, 0x95, 0xA3);
    /// Disabled label. Still readable on the control surface.
    pub const DISABLED: Color32 = Color32::from_rgb(0x6E, 0x74, 0x82);
}

pub mod border {
    use super::Color32;

    pub const SUBTLE: Color32 = Color32::from_rgb(0x23, 0x26, 0x2E);
    pub const CONTROL: Color32 = Color32::from_rgb(0x34, 0x38, 0x46);
    pub const FOCUS: Color32 = Color32::from_rgb(0x4F, 0x8C, 0xFF);
}

pub const BG: Color32 = surface::BG;
pub const PANEL: Color32 = surface::PANEL;
pub const CARD: Color32 = surface::CARD;
pub const CONTROL: Color32 = surface::CONTROL;
pub const BORDER: Color32 = border::SUBTLE;
pub const CONTROL_BORDER: Color32 = border::CONTROL;
pub const TEXT: Color32 = text::PRIMARY;
pub const TEXT_SOFT: Color32 = text::SOFT;
pub const MUTED: Color32 = text::MUTED;
pub const STEP: Color32 = text::STEP;
pub const ACCENT: Color32 = border::FOCUS;
pub const ACCENT_BG: Color32 = Color32::from_rgb(0x1B, 0x2A, 0x4A);
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
pub const ACCENT_BG_HOVER: Color32 = Color32::from_rgb(0x2B, 0x39, 0x56);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0xB9, 0xD1, 0xFF);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x12, 0x20);
pub const BLACK_TEXT: Color32 = Color32::from_rgb(0xFF, 0xB3, 0x7A);
/// Emphasis in the operator UI. The output uses the template's emphasis colour.
pub const EMPHASIS: Color32 = Color32::from_rgb(0xE2, 0xB3, 0x40);
/// Fill of a clear toggle while that flag is on: [`CONTROL`], shifted warm.
pub const WARM_FILL: Color32 = Color32::from_rgb(0x3A, 0x2C, 0x22);
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
pub const WARM_FILL_HOVER: Color32 = Color32::from_rgb(0x48, 0x3B, 0x31);
/// Disabled label. Still readable on [`CONTROL`].
pub const DIM: Color32 = text::DISABLED;
/// Dims the whole window under a floating panel.
pub const BACKDROP: Color32 = surface::BACKDROP;
/// Tint of a drop target while files hover over it.
pub const DROP_TINT: Color32 = Color32::from_rgba_premultiplied(0x0B, 0x14, 0x24, 36);
/// Width of the border of a drop target.
pub const DROP_BORDER: f32 = 3.0;
pub const HOVER: Color32 = surface::HOVER;

/// Close button. Solid red, white text, so leaving is obvious.
pub const CLOSE_FILL: Color32 = Color32::from_rgb(0xD9, 0x2D, 0x20);
pub const CLOSE_FILL_HOVER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
pub const CLOSE_BORDER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
pub const CLOSE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Delete, remove and stop on air: the close red under its own name, so only
/// `Tone::Close` and `close_button` use the `CLOSE_` tokens.
pub const DANGER_FILL: Color32 = Color32::from_rgb(0xD9, 0x2D, 0x20);
pub const DANGER_FILL_HOVER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

/// Chosen pick-one button. Solid blue.
pub const CHOICE_FILL: Color32 = Color32::from_rgb(0x1D, 0x5F, 0xD1);
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
pub const CHOICE_FILL_HOVER: Color32 = Color32::from_rgb(0x2B, 0x70, 0xE6);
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
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
pub const ADD_BORDER: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x4D);
pub const ADD_TEXT: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
/// The checklist bar at the foot of the run order: plain dark with no checklist, a soft red with none ticked,
/// yellow with some, green with all. The text on the yellow one is dark.
pub const CHECK_EMPTY: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
pub const CHECK_NONE: Color32 = Color32::from_rgb(0x7A, 0x3A, 0x3A);
pub const CHECK_SOME: Color32 = Color32::from_rgb(0xA8, 0x84, 0x1F);
pub const CHECK_ALL: Color32 = Color32::from_rgb(0x2F, 0x7A, 0x4B);
pub const CHECK_SOME_TEXT: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);

/// Spacing scale at scale 1. Take a step through [`Metrics::space`].
pub mod space {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const XXL: f32 = 24.0;
    pub const SCALE: [f32; 7] = [XXS, XS, SM, MD, LG, XL, XXL];
}

/// Corner radii at scale 1. Take a step through [`Metrics::radius`](super::Metrics::radius).
pub mod radius {
    pub const SM: u8 = 4;
    pub const MD: u8 = 6;
    pub const LG: u8 = 8;
    /// A pill or a circle. [`Metrics::radius`](super::Metrics::radius) never scales it.
    pub const FULL: u8 = 255;
    #[allow(dead_code, reason = "taken up by the component tickets that follow")]
    pub const SCALE: [u8; 4] = [SM, MD, LG, FULL];
}

/// Control and icon sizes at scale 1.
pub mod size {
    pub const CONTROL_SM: f32 = 24.0;
    pub const CONTROL: f32 = 32.0;
    pub const ROW: f32 = 40.0;
    pub const ICON: f32 = 16.0;
    pub const ICON_SM: f32 = 12.0;
    pub const CAPTION_H: f32 = 18.0;
    pub const HELP_H: f32 = 16.0;
    /// Width of the ring that shows keyboard focus, in points. Not scaled.
    pub const FOCUS_RING: f32 = 2.0;
}

/// Seconds a hover colour takes to fade in. Only colours animate, never sizes.
pub const HOVER_FADE: f32 = 0.09;
/// Seconds the pointer rests before a tooltip shows.
pub const TOOLTIP_DELAY: f32 = 0.4;

/// Sizes at scale 1. [`Metrics::px`] scales them. The first group are aliases of the scales above.
pub const RADIUS: u8 = radius::MD;
pub const RADIUS_SM: u8 = radius::SM;
pub const RADIUS_LG: u8 = radius::LG;
pub const GAP: f32 = space::SM;
/// Gap of a choice grid. The mock's grids use 4px.
pub const CHOICE_GAP: f32 = space::XS;
pub const PAD: f32 = space::MD;
pub const COMMAND_H: f32 = size::CONTROL;
/// Gallery cell of one icon, and how many fit in a row.
pub const ICON_CELL_W: f32 = 80.0;
pub const ICON_COLUMNS: usize = 10;
pub const KEY_W: f32 = 22.0;
pub const KEY_H: f32 = size::ICON;
pub const MARK_W: f32 = 14.0;
pub const BUTTON_W: f32 = 120.0;
/// The red "Fechar" at the top right of a floating panel.
pub const CLOSE_W: f32 = 72.0;
pub const FIELD_H: f32 = size::CONTROL;
pub const NOTICE_H: f32 = size::ROW;
pub const TITLE_H: f32 = 36.0;
/// Margin between a work sheet and the window edge, on every side.
pub const SHEET_MARGIN: f32 = 48.0;
pub const DIALOG_W: f32 = 440.0;
pub const DIALOG_H: f32 = 200.0;
pub const SLIDER_H: f32 = size::CONTROL;
pub const SWITCH_H: f32 = size::CONTROL;
pub const CHIP_H: f32 = 28.0;
pub const MENU_SIDE: f32 = 28.0;
/// Caret slot of a menu-bar root item, and the caret's own size.
pub const CARET_W: f32 = size::ICON_SM;
pub const CARET_SIZE: f32 = 7.0;
/// Inner padding of a menu-bar shortcut, which is tighter than [`PAD`] so six of them fit.
pub const SHORTCUT_PAD: f32 = space::SM;
/// One entry of a menu-bar menu, and the padding around the entries.
pub const MENU_ITEM_H: f32 = 30.0;
pub const MENU_PAD: f32 = space::SM;
/// Space above and below the hairline between two groups of entries.
pub const MENU_SEPARATOR_GAP: f32 = space::XS;
/// Width of a form inside a floating topic panel (Configurações pages), and the pairing QR.
pub const FORM_W: f32 = 404.0;
pub const QR_SIZE: f32 = 176.0;
/// Gap between the two columns of a wide settings page.
pub const FORM_COLUMN_GAP: f32 = space::LG;
/// Dot on a menu-bar root that has something to tell (phone remote on, OBS not connected).
pub const MARK_DOT: f32 = 3.5;
/// Run-order column: toolbar, rows, add buttons and the icon buttons on them.
pub const RUN_TOOLBAR_H: f32 = 30.0;
/// The checklist bar, one item of its open list, the tick box, the item's small x, and the share of the window
/// height the open list may take.
pub const CHECK_BAR_H: f32 = 30.0;
pub const CHECK_ITEM_H: f32 = 26.0;
pub const CHECK_BOX: f32 = 18.0;
pub const CHECK_X: f32 = size::CONTROL_SM;
/// Stroke of the tick box's outline.
pub const CHECK_STROKE: f32 = 1.5;
pub const CHECK_POP_SHARE: f32 = 0.6;
pub const RUN_ROW_H: f32 = 32.0;
pub const RUN_SECTION_H: f32 = 30.0;
pub const RUN_ADD_H: f32 = 26.0;
pub const RUN_ROW_GAP: f32 = 3.0;
pub const RUN_INDENT: f32 = 14.0;
pub const RUN_ICON_BUTTON: f32 = 22.0;
pub const RUN_ROW_CONTROL: f32 = size::CONTROL_SM;
pub const RUN_GRIP_W: f32 = 14.0;
pub const RUN_SWATCH_W: f32 = 22.0;
pub const RUN_SWATCH_H: f32 = 14.0;
pub const RUN_KIND_W: f32 = 16.0;
pub const RUN_MENU_W: f32 = 232.0;
/// The section autoplay menu: its width and the typed-seconds box.
pub const RUN_AUTO_MENU_W: f32 = 264.0;
pub const RUN_AUTO_NUMBER_W: f32 = 64.0;
/// "Publicar" and "Parar" on an announcement's row, and the yellow edge of the special section.
pub const RUN_PUBLISH_W: f32 = 72.0;
pub const RUN_SPECIAL_EDGE_W: f32 = 3.0;
/// The "AO VIVO" pill on a live row (its height), the dots of the drag grip (radius), the stroke
/// of a kind icon, a dash of the loose add buttons' border, and how far a drag scrolls the list in a frame.
pub const RUN_TAG_H: f32 = 16.0;
pub const RUN_GRIP_DOT: f32 = 1.1;
pub const RUN_KIND_STROKE: f32 = 1.2;
pub const RUN_DASH: f32 = 3.0;
pub const RUN_DRAG_SCROLL_SPEED: f32 = 12.0;
/// Announcements sheet: the library column, the gap between columns, and the choices of "Por
/// quanto tempo" (a preset, "Indeterminado", the red "Parar" of an entry on air).
pub const ANNOUNCE_SIDE_W: f32 = 180.0;
pub const ANNOUNCE_COLUMN_GAP: f32 = space::LG;
pub const ANNOUNCE_PRESET_W: f32 = 52.0;
pub const ANNOUNCE_FOREVER_W: f32 = 108.0;
pub const ANNOUNCE_STOP_W: f32 = 56.0;
pub const ANNOUNCE_TEXT_MIN_H: f32 = 56.0;
/// Library panels (Músicas, Slides, Mídia): a song or deck row, a media row (a 16:9 thumbnail), the
/// thumbnail, a caption, a tag pill, the columns of the target grid, the width of a playlist toggle,
/// of the "Nova playlist" button and of the right-click menu.
pub const LIB_ROW_H: f32 = size::ROW;
pub const LIB_MEDIA_ROW_H: f32 = 46.0;
pub const LIB_THUMB_W: f32 = 64.0;
pub const LIB_THUMB_H: f32 = 36.0;
pub const LIB_LABEL_H: f32 = size::HELP_H;
pub const LIB_TAG_H: f32 = 16.0;
pub const LIB_TAG_PAD: f32 = space::SM;
pub const LIB_TARGET_COLUMNS: usize = 3;
pub const LIB_LIST_W: f32 = 96.0;
/// The narrowest a column of library rows is, and how many columns a wide panel has at most.
pub const LIB_COLUMN_W: f32 = 300.0;
pub const LIB_MAX_COLUMNS: usize = 3;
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
pub const SETUP_LABEL_H: f32 = size::CAPTION_H;
pub const SETUP_ADD_W: f32 = 120.0;
pub const SETUP_NEW_W: f32 = 168.0;
/// Pointer distance from the list's top or bottom edge where a drag scrolls it.
pub const RUN_DRAG_SCROLL_EDGE: f32 = 24.0;
/// A song open in the centre: the mini cards, the search field, the preview and its thumbnails.
pub const FONT_SLIDE: f32 = 14.0;
pub const SLIDE_MINI_MIN_H: f32 = 52.0;
pub const SLIDE_HEAD_H: f32 = size::CAPTION_H;
pub const SLIDE_TAG_W: f32 = 66.0;
pub const SLIDE_TAG_H: f32 = 16.0;
pub const SLIDE_PENCIL: f32 = 22.0;
pub const SLIDE_STROKE: f32 = 2.0;
pub const SEARCH_BUTTON_W: f32 = size::CONTROL;
pub const SEARCH_COUNT_W: f32 = 56.0;
pub const MODE_GRID_W: f32 = 200.0;
pub const GO_LIVE_W: f32 = 96.0;
pub const THUMB_W: f32 = 132.0;
pub const THUMB_CAPTION_H: f32 = 16.0;
pub const NOTE_H: f32 = 22.0;
pub const SONG_BUTTON_W: f32 = 120.0;
/// Text models sheet: the models column, the gap between columns, the label and the typed
/// readout of a field row, a colour swatch, and the song bar's model drop-down.
/// The side column of the text models sheet: the models, the preview and the buttons.
pub const MODEL_SIDE_W: f32 = 300.0;
pub const MODEL_COLUMN_GAP: f32 = space::LG;
pub const MODEL_LABEL_W: f32 = 140.0;
pub const MODEL_VALUE_W: f32 = 108.0;
pub const MODEL_SLIDER_MIN: f32 = 96.0;
pub const MODEL_SWATCH_W: f32 = 44.0;
pub const MODEL_PICKER_W: f32 = 168.0;
/// Song editor sheet: the gap between its two sides, the share of the width the left side takes,
/// a caption, the narrow key field, the least height of the lyrics box, the most height of the
/// graph, the rows of the song list of a new version, and the most a lines-per-slide button
/// offers.
/// The slide cards of the song editor go in two columns from this width.
pub const EDITOR_CARDS_TWO_COLUMNS_W: f32 = 560.0;
pub const EDITOR_COLUMN_GAP: f32 = space::LG;
pub const EDITOR_LEFT_SHARE: f32 = 0.48;
pub const EDITOR_KEY_W: f32 = 96.0;
pub const EDITOR_TEXT_MIN_H: f32 = 96.0;
pub const EDITOR_GRAPH_MAX_H: f32 = 170.0;
pub const EDITOR_PICK_ROWS: usize = 3;
/// The song picker of a new version is two columns from this width.
pub const EDITOR_PICK_TWO_COLUMNS_W: f32 = 400.0;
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
pub const BG_NAME_H: f32 = size::CAPTION_H;
pub const BG_PREVIEW_H: f32 = 22.0;
pub const BG_LOOP_MARK: f32 = 16.0;
pub const BG_PLAYER_W: f32 = 760.0;
pub const BG_PLAYER_MARGIN: f32 = space::XXL;
/// The monitor's corner tags: "AO VIVO" and the background's name.
pub const MON_TAG_H: f32 = 16.0;
pub const MON_TAG_PAD: f32 = space::SM;
pub const MON_TAG_INSET: f32 = space::XS;
/// Type of the sample text over the preview player, as a share of the picture height.
pub const BG_SAMPLE_TEXT: f32 = 0.09;
pub const FONT_BODY: f32 = TextRole::Body.size();
pub const FONT_SMALL: f32 = TextRole::Small.size();
pub const FONT_KEY: f32 = TextRole::Key.size();
pub const FONT_TITLE: f32 = TextRole::Title.size();

// Timing recording.
pub const REC_MODE_W: f32 = 340.0;
pub const REC_HERO_H: f32 = 150.0;
pub const REC_MARK_H: f32 = 56.0;
pub const REC_ROW_MIN_H: f32 = 40.0;
pub const REC_TIME_W: f32 = 84.0;
pub const REC_HEAD_H: f32 = size::CAPTION_H;
pub const FONT_HERO: f32 = TextRole::Hero.size();
pub const FONT_HERO_NEXT: f32 = 15.0;

/// The type scale. Every text size in the operator interface is one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    /// A caption over a field or a group.
    Caption,
    Small,
    Body,
    Title,
    Hero,
    /// The key in a key-cap hint.
    Key,
}

impl TextRole {
    /// Size at scale 1.
    pub const fn size(self) -> f32 {
        match self {
            Self::Key => 10.0,
            Self::Caption | Self::Small => 11.0,
            Self::Body => 13.0,
            Self::Title => 16.0,
            Self::Hero => 26.0,
        }
    }

    /// The role's Inter weight at `size` points, already scaled.
    pub(super) fn font(self, size: f32) -> FontId {
        match self {
            Self::Small | Self::Body => regular(size),
            Self::Caption | Self::Title | Self::Key => semibold(size),
            Self::Hero => bold(size),
        }
    }
}

/// How far a surface stands off the window. The only place a [`Shadow`] is built.
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    /// Sits on the window: panels and cards.
    Flat,
    /// Menus, popups and tooltips.
    Raised,
    /// Sheets and dialogs over a backdrop.
    Overlay,
}

#[allow(dead_code, reason = "taken up by the component tickets that follow")]
impl Elevation {
    pub fn shadow(self, metrics: Metrics) -> Shadow {
        let (offset, blur, alpha) = match self {
            Self::Flat => return Shadow::NONE,
            Self::Raised => (2, 8, 60),
            Self::Overlay => (8, 24, 120),
        };
        let scaled = |design: u8| (f32::from(design) * metrics.scale).round() as u8;
        Shadow {
            offset: [0, scaled(offset) as i8],
            blur: scaled(blur),
            spread: 0,
            color: Color32::from_black_alpha(alpha),
        }
    }

    /// Fill, outline, corners and shadow of a surface at this elevation. Margins are the caller's.
    pub fn frame(self, metrics: Metrics) -> egui::Frame {
        let (fill, outline, corners) = match self {
            Self::Flat => (PANEL, BORDER, radius::MD),
            Self::Raised => (CARD, CONTROL_BORDER, radius::MD),
            Self::Overlay => (CONTROL, CONTROL_BORDER, radius::LG),
        };
        egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, outline))
            .corner_radius(CornerRadius::same(metrics.radius(corners)))
            .shadow(self.shadow(metrics))
    }
}

/// What a control means, and with it its colours. `Close` and `Danger` share a red but stay apart:
/// red for "Fechar" and red for delete must be able to change on their own.
#[allow(dead_code, reason = "taken up by the component tickets that follow")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    /// Chosen pick-one, primary.
    Accent,
    /// On, lit: a flag that is currently set.
    Live,
    /// A clear toggle while that flag is on.
    Warm,
    Save,
    Add,
    /// Delete, remove, stop on air.
    Danger,
    /// The red "Fechar".
    Close,
}

#[allow(dead_code, reason = "taken up by the component tickets that follow")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToneColors {
    pub fill: Color32,
    pub fill_hover: Color32,
    pub border: Color32,
    pub text: Color32,
}

#[allow(dead_code, reason = "taken up by the component tickets that follow")]
impl Tone {
    pub const ALL: [Self; 8] = [
        Self::Neutral,
        Self::Accent,
        Self::Live,
        Self::Warm,
        Self::Save,
        Self::Add,
        Self::Danger,
        Self::Close,
    ];

    pub const fn colors(self) -> ToneColors {
        let (fill, fill_hover, border, text) = match self {
            Self::Neutral => (CONTROL, HOVER, CONTROL_BORDER, TEXT),
            Self::Accent => (CHOICE_FILL, CHOICE_FILL_HOVER, CHOICE_BORDER, CHOICE_TEXT),
            Self::Live => (ACCENT_BG, ACCENT_BG_HOVER, ACCENT, TEXT),
            Self::Warm => (WARM_FILL, WARM_FILL_HOVER, EMPHASIS, TEXT),
            Self::Save => (SAVE_FILL, SAVE_FILL_HOVER, SAVE_BORDER, SAVE_TEXT),
            Self::Add => (ADD_FILL, ADD_FILL_HOVER, ADD_BORDER, ADD_TEXT),
            Self::Danger | Self::Close => (CLOSE_FILL, CLOSE_FILL_HOVER, CLOSE_BORDER, CLOSE_TEXT),
        };
        ToneColors {
            fill,
            fill_hover,
            border,
            text,
        }
    }
}

/// The whole style of the operator window, built from the tokens.
///
/// Stock widgets (scroll bars, checkboxes, whatever is not in the kit yet) take their text sizes,
/// spacing, corners and shadows from here, so they sit on the same scale as the kit. Built at
/// scale 1: the window scale only reaches widgets that take [`Metrics`].
pub fn style() -> egui::Style {
    let metrics = Metrics::new(1.0);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = CONTROL;
    visuals.extreme_bg_color = CONTROL;
    visuals.window_stroke = Stroke::new(1.0, CONTROL_BORDER);
    visuals.window_corner_radius = CornerRadius::same(metrics.radius(radius::LG));
    visuals.menu_corner_radius = CornerRadius::same(metrics.radius(radius::MD));
    visuals.window_shadow = Elevation::Overlay.shadow(metrics);
    visuals.popup_shadow = Elevation::Raised.shadow(metrics);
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
        widget.corner_radius = CornerRadius::same(metrics.radius(radius::MD));
    }
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.selection.bg_fill = ACCENT_BG;
    // The focus ring: egui draws a focused text edit and the like with the selection stroke.
    visuals.selection.stroke = Stroke::new(size::FOCUS_RING, border::FOCUS);
    // The rail is `inactive.bg_fill`. CONTROL is the same tone as the panels, so a slider
    // showed only its thumb. CONTROL_BORDER is the track; the accent run up to the thumb is
    // `selection.bg_fill`, which `slider_trailing_fill` turns on for every slider.
    visuals.widgets.inactive.bg_fill = CONTROL_BORDER;
    visuals.slider_trailing_fill = true;

    let mut style = egui::Style {
        visuals,
        ..egui::Style::default()
    };
    style.text_styles = [
        (egui::TextStyle::Small, TextRole::Small),
        (egui::TextStyle::Body, TextRole::Body),
        (egui::TextStyle::Button, TextRole::Body),
        (egui::TextStyle::Heading, TextRole::Title),
    ]
    .into_iter()
    .map(|(text_style, role)| (text_style, role.font(role.size())))
    .chain([(
        egui::TextStyle::Monospace,
        FontId::monospace(TextRole::Body.size()),
    )])
    .collect();
    let spacing = &mut style.spacing;
    spacing.item_spacing = Vec2::splat(metrics.space(space::SM));
    spacing.button_padding = Vec2::new(metrics.space(space::MD), metrics.space(space::XS));
    spacing.interact_size = Vec2::new(size::CONTROL, size::CONTROL_SM);
    spacing.window_margin = Margin::same(metrics.space(space::LG) as i8);
    spacing.menu_margin = Margin::same(metrics.space(space::SM) as i8);
    spacing.indent = metrics.space(space::XL);
    style.interaction.tooltip_delay = TOOLTIP_DELAY;
    style.animation_time = HOVER_FADE;
    style
}

/// Installs [`style`] and the fonts on the context.
///
/// Also turns off keyboard zoom. That zoom is global, so Ctrl/Cmd +/− would scale the output
/// viewport as well as the operator window. Both interfaces call this once at startup.
pub fn apply_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style());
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
/// Family of the Phosphor icon font. Registered alone, never a fallback of another family.
pub(super) const ICONS: &str = "icons";

/// Bundled OFL faces (and the MIT icon font) as named families, since egui has no font weights. egui's own fonts stay
/// as fallbacks.
///
/// Sans is Inter. Serif is Source Serif 4.005 (Regular and Bold). Display is Montserrat 7.222
/// (Regular and Bold). The proportional family stays Inter Regular, which is the operator UI.
pub(super) fn fonts() -> egui::FontDefinitions {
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
    fonts.font_data.insert(
        ICONS.to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/Phosphor.ttf"
        ))),
    );
    fonts
        .families
        .insert(egui::FontFamily::Name(ICONS.into()), vec![ICONS.to_owned()]);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_text_styles_come_from_the_type_scale() {
        let style = style();
        let body = &style.text_styles[&egui::TextStyle::Body];
        assert_eq!(body.size, 13.0);
        assert_eq!(body.family, egui::FontFamily::Name(SANS.into()));
        assert_eq!(style.text_styles[&egui::TextStyle::Button], *body);
        assert_eq!(style.text_styles[&egui::TextStyle::Small].size, 11.0);
        assert_eq!(style.text_styles[&egui::TextStyle::Heading].size, 16.0);
    }

    #[test]
    fn style_spacing_and_radii_come_from_the_scales() {
        let style = style();
        assert_eq!(style.spacing.item_spacing, Vec2::splat(space::SM));
        assert_eq!(style.spacing.interact_size.y, size::CONTROL_SM);
        assert_eq!(
            style.visuals.window_corner_radius,
            CornerRadius::same(radius::LG)
        );
        assert_eq!(
            style.visuals.widgets.inactive.corner_radius,
            CornerRadius::same(radius::MD)
        );
        assert_eq!(style.visuals.selection.stroke.width, size::FOCUS_RING);
        assert_eq!(style.animation_time, HOVER_FADE);
    }

    #[test]
    fn old_constants_alias_the_scales() {
        assert_eq!((RADIUS, RADIUS_SM, RADIUS_LG), (6, 4, 8));
        assert_eq!((GAP, PAD, CHOICE_GAP), (6.0, 8.0, 4.0));
        assert_eq!((COMMAND_H, FIELD_H, NOTICE_H), (32.0, 32.0, 40.0));
        assert_eq!(
            (FONT_BODY, FONT_SMALL, FONT_KEY, FONT_TITLE, FONT_HERO),
            (13.0, 11.0, 10.0, 16.0, 26.0)
        );
    }

    #[test]
    fn elevation_shadows_grow_and_flat_has_none() {
        let metrics = Metrics::new(1.0);
        let raised = Elevation::Raised.shadow(metrics);
        let overlay = Elevation::Overlay.shadow(metrics);
        assert_eq!(Elevation::Flat.shadow(metrics), Shadow::NONE);
        assert!(raised.blur > 0 && overlay.blur > raised.blur);
        assert!(overlay.offset[1] > raised.offset[1]);
        assert_eq!(Elevation::Flat.frame(metrics).shadow, Shadow::NONE);
    }

    #[test]
    fn close_and_danger_share_a_red_but_are_separate_roles() {
        assert_ne!(Tone::Close, Tone::Danger);
        assert_eq!(Tone::Close.colors(), Tone::Danger.colors());
        for tone in Tone::ALL {
            let colors = tone.colors();
            assert_ne!(colors.fill, colors.fill_hover, "{tone:?} has no hover");
            assert_ne!(colors.fill, colors.text, "{tone:?} text is unreadable");
        }
    }
}
