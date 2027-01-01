//! Configurações → Fundo animado: the looks as tiles, the quick panel, and the editor.
//!
//! Design: `docs/design/11-plugins/` (`plugins-fundo-*`). The owner's quick path is three
//! clicks: a tile (it goes live), a colour, "Usar agora". Every rectangle comes from the
//! panel's size alone: a disabled control keeps its place, and the grid scrolls.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use patmos_kit::{
    Button, Card, ChoiceGrid, ChoiceIntent, ColourPicker, ColourPickerIntent, Confirm,
    ConfirmIntent, Cut, Icon, IconButton, Metrics, Prompt, SegmentIntent, Segmented, Select,
    SelectIntent, Size, SliderRow, SliderRowIntent, SliderScale, SwatchIntent, Swatches, Switch,
    TextInput, TextIntent, TextRole, ThemeExt, TooltipExt, Variant, Width, choice_grid,
    colour_picker, place, radius, size, slider_row, space,
};

use super::super::template_editor::{fit_aspect, output_aspect};
use super::settings::{Control, ExportNote, Intent, Make, Out};
use crate::backdrop::Slot;
use crate::i18n::Tr;
use crate::output;
use patmos_kit::arrows;

/// The status line under the head, and the note under "Usar agora".
pub(crate) const STATUS_H: f32 = 22.0;
/// The amber live dot in the head.
pub(crate) const DOT: f32 = 8.0;
/// "Desligar".
pub(crate) const OFF_W: f32 = 132.0;
/// The filter row: All, Favourites and the six families, 92 each.
pub(crate) const FILTER_W: f32 = 736.0;
/// Filters on a narrow body: two rows of four, so each label keeps its room.
const FILTER_COLUMNS: usize = 4;
/// "Novo fundo…".
pub(crate) const NEW_W: f32 = 160.0;
/// Tiles per row on a wide body; the tile's width follows the grid's.
pub(crate) const TILE_COLUMNS: usize = 4;
/// A tile narrower than this drops to two columns, so the name stays readable.
const TILE_MIN_W: f32 = 120.0;
/// The grid stays beside the quick panel only while it can keep two columns.
const GRID_MIN_W: f32 = 240.0;
/// The name row under a tile's 16:9 picture.
pub(crate) const TILE_NAME_H: f32 = 28.0;
/// The live outline, as on Programa, and the selected one.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// The "Ao vivo" pill on a tile.
pub(crate) const PILL_W: f32 = 64.0;
pub(crate) const PILL_H: f32 = 18.0;
/// The quick panel.
pub(crate) const EDIT_W: f32 = 380.0;
/// The place of "Favoritos" among the filters.
pub(crate) const FAVOURITES: usize = 1;
/// Label of a slider row and of BPM.
const BPM_LABEL_W: f32 = 36.0;
const BEATS_LABEL_W: f32 = 108.0;
/// Previous / next beside the movement select.
const ARROW: f32 = size::CONTROL;
/// BPM and beats fields, and "Tap = 1".
const BPM_W: f32 = 64.0;
const BEATS_W: f32 = 56.0;
const TAP_W: f32 = 104.0;
const UNDO_W: f32 = 136.0;
/// Sample-lyrics switch.
const LYRICS_W: f32 = 220.0;
/// The library page's pane, and the width under which its ready looks go two to a row.
const PANE_MIN_W: f32 = 300.0;
const PANE_MAX_W: f32 = 400.0;
const NARROW_LOOKS_W: f32 = 420.0;
/// Search in Modelos.
const SEARCH_W: f32 = 280.0;
/// One colour scheme row: four chips and a name.
const SCHEME_H: f32 = size::CONTROL;
/// The bar of the four colours, and the blocks that change one.
const COLOUR_BAR_H: f32 = 48.0;
/// The gap between pictures that sit edge to edge.
const HAIRLINE_GAP: f32 = 1.0;
/// Less room than this and the footer's hint is not drawn.
const HINT_MIN_W: f32 = 160.0;
/// "Ver os 136" and "Mais ajustes…".
const SEE_ALL_W: f32 = 168.0;
/// "Salvar" and "Cancelar" beside the name.
const NAME_W: f32 = 112.0;
const CHOSEN_STROKE: f32 = 3.0;
/// Double click on speed returns here.
const SPEED_DEFAULT: f32 = 16.0;
const GRAIN_MAX: f32 = 8.0;
/// The editor's back button, export, save and use.
pub(crate) const BACK_W: f32 = 136.0;
/// The same button when it goes to the list, so it says "Fundos".
const LIST_W: f32 = 176.0;
pub(crate) const EXPORT_W: f32 = 180.0;
pub(crate) const KEEP_W: f32 = 120.0;
/// "Salvar como novo".
pub(crate) const AS_NEW_W: f32 = 168.0;
pub(crate) const USE_W: f32 = 160.0;
/// The export card.
pub(crate) const EXPORT_CARD_W: f32 = 400.0;
pub(crate) const EXPORT_CARD_H: f32 = 300.0;
/// The tile menu's rows.
pub(crate) const MENU_W: f32 = 200.0;

/// What a tile or a preview shows.
#[derive(Clone)]
pub(crate) enum Picture {
    /// A still frame of the look, rendered once.
    Still(egui::TextureHandle),
    /// A gradient of the look's two colours, while its still is not ready (and on the design
    /// screen).
    Stand { field: Color32, light: Color32 },
    /// The look moving, on its own clock.
    Moving {
        recipe: patmos_backdrop::Recipe,
        started: std::time::Instant,
        at: std::time::Instant,
    },
}

pub(crate) struct TileIn {
    pub id: u64,
    pub name: String,
    pub favorite: bool,
    pub live: bool,
    pub selected: bool,
    pub picture: Picture,
}

/// The quick panel, about the selected look.
pub(crate) struct QuickIn {
    /// "<nome>", or "<nome> · <cor>" once a colour differs.
    pub title: String,
    pub field: Option<usize>,
    pub light: Option<usize>,
    pub changed: bool,
    /// Already on the projector as it is: "Usar agora" has nothing to do.
    pub live_unchanged: bool,
}

pub(crate) struct EditorIn {
    /// "Começar de um modelo": a few ready looks. The preview shows as many rows as fit.
    pub featured: Vec<FeaturedIn>,
    /// Five colour sets for the first screen; "Todas…" follows them.
    pub sets: Vec<ColoursIn>,
    /// What "Sortear" keeps: movement, colours, settings.
    pub locks: [bool; 3],
    /// A draw or a ready look can be taken back.
    pub can_undo: bool,
    /// The look's name in the title.
    pub title: String,
    pub scenes: Vec<String>,
    /// Each movement's scene, the base first. Usually one to [`patmos_backdrop::MAX_MOVEMENTS`];
    /// a look saved with more still lists them all.
    pub movements: Vec<usize>,
    /// Which movement Camadas adjusts. In memory only.
    pub chosen_movement: usize,
    /// Strength of the chosen overlay, 0–1. The base reads as 1.
    pub amount: f32,
    pub zoom: f32,
    pub seed: f32,
    pub hue: f32,
    pub sat: f32,
    /// Speed × of the chosen overlay. The base reads as 1.
    pub layer_speed: u32,
    pub brightness: f32,
    /// Seconds of one cycle. The slider shows 2–60; a value outside sits at the end.
    pub loop_seconds: f32,
    /// Typed BPM, empty when the speed is not locked to a tempo. Not saved.
    pub bpm: String,
    /// Beats per cycle, empty until a tempo or a count is typed. Not saved.
    pub beats: String,
    pub vignette: f32,
    pub grain: f32,
    /// Which screen: [`TAB_START`], [`TAB_COLOURS`], [`TAB_SETTINGS`], [`TAB_PALETTES`] or
    /// [`TAB_LAYERS`].
    pub tab: usize,
    /// The styles offered on the first screen: one per movement, in the draft's colours.
    pub starts: Vec<StyleIn>,
    /// The name being typed in the head; `None` while it is only shown.
    pub name_edit: Option<String>,
    /// The draft's four colours, the field first.
    pub colours: [Color32; 4],
    /// The palette's name, or "Suas cores".
    pub colour_name: String,
    /// The base movement's name.
    pub style_name: String,
    /// Sample lyrics over the preview. In memory only.
    pub lyrics: bool,
    /// Projector size. `None` is 16:9.
    pub output_size: Option<[u32; 2]>,
    /// The modelo de letra the sample lyrics are painted with.
    pub template: patmos_core::Template,
    /// The name field.
    pub name: String,
    /// The projector shows an earlier version of this look.
    pub live: bool,
    /// "Salvar" can write over the opened look: not a new one, not a stock look.
    pub can_overwrite: bool,
    /// What the draft shows is in the library, so the library page may say "Salvo".
    pub saved: bool,
}

/// A style on the first screen: the draft's colours with another base movement.
/// A set of colours on the first screen, drawn on the chosen movement. `index` is `None` for
/// the draft's own colours when they are no scheme.
pub(crate) struct ColoursIn {
    pub index: Option<usize>,
    pub name: String,
    pub picture: Picture,
    pub on: bool,
}

/// A ready look offered under the preview.
pub(crate) struct FeaturedIn {
    pub index: usize,
    pub name: String,
    pub picture: Picture,
}

pub(crate) struct StyleIn {
    pub scene: usize,
    pub name: String,
    pub picture: Picture,
    pub on: bool,
}

/// The editor's screens, as [`EditorIn::tab`] and `Intent::BackdropTab` count them.
pub(crate) const TAB_START: usize = 0;
pub(crate) const TAB_COLOURS: usize = 1;
pub(crate) const TAB_SETTINGS: usize = 2;
pub(crate) const TAB_PALETTES: usize = 3;
pub(crate) const TAB_LAYERS: usize = 4;

/// One ready look in Modelos.
pub(crate) struct ModeloIn {
    /// Index in [`patmos_backdrop::presets`].
    pub index: usize,
    pub name: String,
    pub picture: Picture,
}

/// Modelos…: search, "Manter minhas cores", and the pictures.
pub(crate) struct ModelosIn {
    pub looks: Vec<ModeloIn>,
    pub search: String,
    pub keep_colours: bool,
}

pub(crate) struct OtherIn {
    pub slot: Slot,
    pub text: String,
    pub valid: bool,
}

/// The editor's colour picker, over the preview.
pub(crate) struct PickerIn {
    pub slot: Slot,
    pub colour: [u8; 3],
    pub hex: String,
}

/// Size, frames per second and format, before the file dialog.
pub(crate) struct ExportCardIn {
    pub size: usize,
    pub fps: usize,
    pub format: usize,
    /// A projector is open, so Projetor can be chosen.
    pub projector: bool,
}

struct ExportChoice<'a> {
    label: &'a str,
    options: &'a [String],
    selected: usize,
    control: Control,
    intent: fn(usize) -> Intent,
}

/// Configurações → Fundo animado.
pub(crate) struct PluginsIn {
    pub on: bool,
    /// The live look's name, when the layer is on.
    pub live_name: Option<String>,
    pub filter: usize,
    pub filters: Vec<String>,
    pub tiles: Vec<TileIn>,
    pub preview: Picture,
    pub quick: QuickIn,
    pub editor: Option<EditorIn>,
    /// Modelos… is open: the ready looks replace the editor body.
    pub modelos: Option<ModelosIn>,
    /// Drawn as the Fundo sheet: the sheet chrome holds the title and Fechar.
    pub in_sheet: bool,
    pub fields: Vec<Color32>,
    pub field_names: Vec<String>,
    pub lights: Vec<Color32>,
    pub light_names: Vec<String>,
    /// The scheme whose four colours are the draft's.
    pub scheme: Option<usize>,
    pub export: ExportNote,
    /// The options card, when "Exportar vídeo…" opened it.
    pub export_card: Option<ExportCardIn>,
    pub other: Option<OtherIn>,
    /// The editor picker, when "Outra…" is open there.
    pub picker: Option<PickerIn>,
    /// "Apagar" is asking: the look and its name.
    /// The look asked about, its name, and whether a song wears it.
    pub delete: Option<(u64, String, bool)>,
    /// A tile whose menu is held open (the design screen); the app leaves it to the pointer.
    pub menu: Option<u64>,
}

/// Height of the stacked quick panel: title, two swatch rows, one action row and the note.
fn compact_quick_h(metrics: Metrics) -> f32 {
    metrics.px(size::ROW + 2.0 * (size::CAPTION_H + patmos_kit::SWATCH) + size::CONTROL + STATUS_H)
        + metrics.space(space::LG)
        + metrics.space(space::XL)
}

/// The column beside expanded Fundos: "Só favoritos" and the quick panel of the chosen look.
pub(super) fn side_band_h(metrics: Metrics) -> f32 {
    metrics.px(size::CONTROL) + compact_quick_h(metrics) + metrics.space(space::XL) * 2.0
}

pub(super) fn side(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &PluginsIn,
    out: &mut Out,
) {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme.surface.bg);
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(1.0, rect.height())),
        CornerRadius::ZERO,
        theme.border.subtle,
    );
    let mut cut = Cut::new(rect.shrink(metrics.space(space::LG)));
    let head = cut.top(metrics.px(size::CONTROL));
    let favourites = page.filter == FAVOURITES;
    let label = tr.t("fundo-only-favorites");
    let mut at = place(ui, head, "fundo-favorites");
    let switched = patmos_kit::switch(
        &mut at,
        metrics,
        "fundo-favorites",
        Switch {
            label: &label,
            on: favourites,
            enabled: true,
            width: head.width() / metrics.scale,
        },
    )
    .intent
    .is_some();
    out.controls.push((Control::BackdropFilter, head));
    if switched {
        let filter = if favourites { 0 } else { FAVOURITES };
        out.intents.push(Intent::BackdropFilter(filter));
    }
    let status = match &page.export {
        ExportNote::Idle | ExportNote::Unavailable => None,
        ExportNote::Running(percent) => Some(tr.t_args(
            "plugins-export-running",
            &[("percent", percent.to_string())],
        )),
        ExportNote::Done => Some(tr.t("plugins-export-done")),
        ExportNote::Failed(id) => Some(tr.t(id)),
    };
    if let Some(line) = status {
        let row = cut.top(metrics.px(STATUS_H));
        let font = metrics.font(TextRole::Small);
        let line = patmos_kit::ellipsize(ui, &line, font.clone(), row.width());
        patmos_kit::paint_text(ui, row, &line, font, theme.text.muted, Align2::LEFT_CENTER);
    }
    let _ = cut.top(metrics.space(space::MD));
    let rest = cut.rest();
    let tall = rest.height() >= compact_quick_h(metrics) + rest.width() * 9.0 / 16.0;
    let mut page_ui = Page {
        metrics,
        tr,
        page,
        out,
    };
    page_ui.quick(ui, rest, !tall);
}

pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &PluginsIn,
    out: &mut Out,
) {
    let mut page_ui = Page {
        metrics,
        tr,
        page,
        out,
    };
    match &page.editor {
        Some(editor) => page_ui.editor(ui, rect, editor),
        None => page_ui.grid_page(ui, rect),
    }
    page_ui.dialogs(ui);
    let card_area = if page.editor.is_some() {
        editor_body_rect(rect, page.in_sheet, metrics)
    } else {
        rect
    };
    page_ui.export_card(ui, card_area);
}

/// "Editar" on a fundo from the library: the preview and ready looks on the left, the choices
/// in a pane. It has no "Salvar": what changes is kept. Every other control of the sheet is
/// under "Ajustes…", in the same pane.
pub(super) fn library_page(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &PluginsIn,
    out: &mut Out,
) {
    let mut page_ui = Page {
        metrics,
        tr,
        page,
        out,
    };
    let Some(editor) = &page.editor else {
        return;
    };
    page_ui.library_editor(ui, rect, editor);
    page_ui.dialogs(ui);
    page_ui.export_card(ui, rect);
}

/// The editor body: the sheet minus the action row, and minus the head outside the sheet.
/// The export card is centred here, as the design screen does.
fn editor_body_rect(rect: Rect, in_sheet: bool, metrics: Metrics) -> Rect {
    let mut cut = Cut::new(rect);
    if !in_sheet {
        let _ = cut.top(metrics.px(size::CONTROL));
        let _ = cut.top(metrics.space(space::LG));
    }
    let _ = cut.bottom(metrics.px(size::CONTROL));
    let _ = cut.bottom(metrics.space(space::LG));
    cut.rest()
}

/// Only the dialogs ("Outra cor", "Apagar"), when neither the page nor the sheet is drawn.
pub(super) fn dialogs(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    page: &PluginsIn,
    out: &mut Out,
) {
    let mut page_ui = Page {
        metrics,
        tr,
        page,
        out,
    };
    page_ui.dialogs(ui);
    page_ui.export_card(ui, ui.max_rect());
}

struct Page<'a> {
    metrics: Metrics,
    tr: &'a Tr,
    page: &'a PluginsIn,
    out: &'a mut Out,
}

impl Page<'_> {
    fn button(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        control: Control,
        button: Button<'_>,
        width: f32,
        intent: Intent,
    ) {
        let mut at = place(ui, rect, control);
        let pressed = button
            .width(Width::Fixed(width))
            .show(&mut at, self.metrics, control)
            .intent
            .is_some();
        self.out.controls.push((control, rect));
        if pressed {
            self.out.intents.push(intent);
        }
    }

    /// Camadas: pick a movement, then adjust only that one. Unused slots stay reserved so
    /// adding a movement does not move the sliders. A look with more than three still lists
    /// them all.
    fn movements(&mut self, ui: &mut egui::Ui, col: &mut Cut, editor: &EditorIn, column_w: f32) {
        let metrics = self.metrics;
        let tr = self.tr;
        let remove_tip = tr.t("fundo-remove-movement");
        let slots = editor.movements.len().max(patmos_backdrop::MAX_MOVEMENTS);
        for index in 0..slots {
            let row = col.top(metrics.px(size::CONTROL));
            let _ = col.top(metrics.space(space::XS));
            let Some(&scene) = editor.movements.get(index) else {
                continue;
            };
            let side = metrics.px(size::CONTROL);
            let gap = metrics.space(space::SM);
            let pick = Rect::from_min_max(
                row.min,
                Pos2::new(
                    if index == 0 {
                        row.right()
                    } else {
                        row.right() - side - gap
                    },
                    row.bottom(),
                ),
            );
            let shown = editor.scenes.get(scene).cloned().unwrap_or_default();
            let pick_w = if index == 0 {
                column_w
            } else {
                column_w - size::CONTROL - space::SM
            };
            let on = editor.chosen_movement == index;
            let mut at = place(ui, pick, ("fundo-movement", index));
            let pressed = Button::new(&shown)
                .variant(if on {
                    Variant::Default
                } else {
                    Variant::Secondary
                })
                .width(Width::Fixed(pick_w))
                .show(&mut at, metrics, ("fundo-movement", index))
                .intent
                .is_some();
            self.out
                .controls
                .push((Control::BackdropMovement(index), pick));
            if pressed {
                self.out.intents.push(Intent::BackdropChooseMovement(index));
            }
            if index == 0 {
                continue;
            }
            let remove =
                Rect::from_min_size(Pos2::new(row.right() - side, row.top()), Vec2::splat(side));
            let mut at = place(ui, remove, ("fundo-movement-remove", index));
            let pressed = IconButton::new(Icon::Trash, &remove_tip)
                .variant(Variant::Ghost)
                .show(&mut at, metrics, ("fundo-movement-remove", index))
                .intent
                .is_some();
            self.out
                .controls
                .push((Control::BackdropMovementRemove(index), remove));
            if pressed {
                self.out.intents.push(Intent::BackdropRemoveMovement(index));
            }
        }
        let add = col.top(metrics.px(size::CONTROL));
        let label = tr.t("fundo-add-movement");
        let room = editor.movements.len() < patmos_backdrop::MAX_MOVEMENTS;
        self.button(
            ui,
            add,
            Control::BackdropAddMovement,
            Button::new(&label).variant(Variant::Outline).enabled(room),
            column_w,
            Intent::BackdropAddMovement,
        );
        let _ = col.top(metrics.space(space::MD));
        self.movement_row(
            ui,
            col.top(metrics.px(size::CONTROL)),
            editor,
            column_w,
            editor.chosen_movement,
            Control::BackdropLayerScene,
        );
        let _ = col.top(metrics.space(space::LG));
        let base = editor.chosen_movement == 0;
        let amount = percent(editor.amount);
        let amount_label = tr.t("fundo-strength");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerAmount,
            SliderRow {
                label: &amount_label,
                value: editor.amount.clamp(0.0, 1.0),
                min: 0.0,
                max: 1.0,
                default: patmos_backdrop::ADDED_AMOUNT,
                scale: SliderScale::Linear,
                text: &amount,
                widest: "100 %",
                enabled: !base,
                width: column_w,
            },
            Intent::BackdropLayerAmount,
        );
        let _ = col.top(metrics.space(space::SM));
        let zoom = zoom_text(editor.zoom);
        let zoom_label = tr.t("fundo-zoom");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerZoom,
            SliderRow {
                label: &zoom_label,
                value: editor.zoom.clamp(0.25, 4.0),
                min: 0.25,
                max: 4.0,
                default: 1.0,
                scale: SliderScale::Logarithmic,
                text: &zoom,
                widest: "400 %",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropLayerZoom,
        );
        let _ = col.top(metrics.space(space::SM));
        let seed = seed_text(editor.seed, tr.lang() == "en");
        let seed_label = tr.t("fundo-variation");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerSeed,
            SliderRow {
                label: &seed_label,
                value: editor.seed.clamp(0.0, 100.0),
                min: 0.0,
                max: 100.0,
                default: 0.0,
                scale: SliderScale::Linear,
                text: &seed,
                widest: "1000",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropLayerSeed,
        );
        let _ = col.top(metrics.space(space::SM));
        let hue = hue_text(editor.hue);
        let hue_label = tr.t("fundo-hue");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerHue,
            SliderRow {
                label: &hue_label,
                value: editor.hue.clamp(-180.0, 180.0),
                min: -180.0,
                max: 180.0,
                default: 0.0,
                scale: SliderScale::Linear,
                text: &hue,
                widest: "-180 °",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropLayerHue,
        );
        let _ = col.top(metrics.space(space::SM));
        let sat = sat_text(editor.sat);
        let sat_label = tr.t("fundo-saturation");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerSat,
            SliderRow {
                label: &sat_label,
                value: editor.sat.clamp(0.0, 2.0),
                min: 0.0,
                max: 2.0,
                default: 1.0,
                scale: SliderScale::Linear,
                text: &sat,
                widest: "200 %",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropLayerSat,
        );
        let _ = col.top(metrics.space(space::SM));
        let speed = format!(
            "×{}",
            editor
                .layer_speed
                .clamp(1, patmos_backdrop::MAX_OVERLAY_SPEED)
        );
        let speed_label = tr.t("fundo-layer-speed");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropLayerSpeed,
            SliderRow {
                label: &speed_label,
                value: editor
                    .layer_speed
                    .clamp(1, patmos_backdrop::MAX_OVERLAY_SPEED) as f32,
                min: 1.0,
                max: patmos_backdrop::MAX_OVERLAY_SPEED as f32,
                default: 1.0,
                scale: SliderScale::Linear,
                text: &speed,
                widest: "×4",
                enabled: !base,
                width: column_w,
            },
            Intent::BackdropLayerSpeed,
        );
    }

    fn caption(&self, ui: &egui::Ui, rect: Rect, text: &str) {
        patmos_kit::paint_text(
            ui,
            rect,
            text,
            self.metrics.strong(TextRole::Caption),
            ui.theme().text.soft,
            Align2::LEFT_CENTER,
        );
    }

    // -----------------------------------------------------------------------------------------
    // The page: head, filter, grid and quick panel

    fn grid_page(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let theme = ui.theme();
        let mut cut = Cut::new(rect);
        let head = cut.top(metrics.px(size::CONTROL));
        let off = Rect::from_min_size(
            Pos2::new(head.right() - metrics.px(OFF_W), head.top()),
            Vec2::new(metrics.px(OFF_W), head.height()),
        );
        let narrow = rect.width() / metrics.scale < FILTER_W + space::LG + NEW_W;
        let new_w = if narrow {
            (rect.width() / metrics.scale - OFF_W - space::MD - space::XL).min(NEW_W)
        } else {
            NEW_W
        };
        let new_on_head = narrow && new_w > 0.0;
        let state_right = if new_on_head {
            off.left() - metrics.space(space::MD) - metrics.px(new_w) - metrics.space(space::MD)
        } else {
            off.left() - metrics.space(space::MD)
        };
        let state = Rect::from_min_max(
            head.min,
            Pos2::new(state_right.max(head.left()), head.bottom()),
        );
        match (&page.live_name, page.on) {
            (Some(name), true) => {
                let dot = metrics.px(DOT);
                let center = Pos2::new(state.left() + dot * 0.5, state.center().y);
                ui.painter()
                    .circle_filled(center, dot * 0.5, theme.emphasis);
                patmos_kit::paint_text(
                    ui,
                    Rect::from_min_max(Pos2::new(center.x + dot, state.top()), state.max),
                    &tr.t_args("fundo-live", &[("name", name.clone())]),
                    metrics.strong(TextRole::Body),
                    theme.text.primary,
                    Align2::LEFT_CENTER,
                );
            }
            _ => patmos_kit::paint_text(
                ui,
                state,
                &tr.t("fundo-off"),
                metrics.font(TextRole::Body),
                theme.text.soft,
                Align2::LEFT_CENTER,
            ),
        }
        let label = tr.t("fundo-turn-off");
        self.button(
            ui,
            off,
            Control::BackdropOff,
            Button::new(&label)
                .variant(Variant::Outline)
                .enabled(page.on),
            OFF_W,
            Intent::BackdropOff,
        );
        if new_on_head {
            let new_rect = Rect::from_min_size(
                Pos2::new(
                    off.left() - metrics.space(space::MD) - metrics.px(new_w),
                    head.top(),
                ),
                Vec2::new(metrics.px(new_w), head.height()),
            );
            let label = tr.t("fundo-new");
            self.button(
                ui,
                new_rect,
                Control::BackdropNew,
                Button::new(&label)
                    .variant(Variant::Outline)
                    .icon(Icon::Plus),
                new_w,
                Intent::BackdropNew,
            );
        }
        // The help line; an export in progress or finished speaks here instead.
        let help = cut.top(metrics.px(STATUS_H));
        let line = match &page.export {
            ExportNote::Idle => tr.t("fundo-help"),
            ExportNote::Unavailable => tr.t("plugins-export-no-ffmpeg"),
            ExportNote::Running(percent) => tr.t_args(
                "plugins-export-running",
                &[("percent", percent.to_string())],
            ),
            ExportNote::Done => tr.t("plugins-export-done"),
            ExportNote::Failed(id) => tr.t(id),
        };
        patmos_kit::paint_text(
            ui,
            help,
            &line,
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        let _ = cut.top(metrics.space(space::MD));
        let labels: Vec<&str> = page.filters.iter().map(String::as_str).collect();
        let filter_rows = if narrow && rect.width() < metrics.px(FILTER_W) {
            2.0
        } else {
            1.0
        };
        let filters = cut.top(metrics.px(size::CONTROL) * filter_rows);
        let filter_w = if narrow {
            filters.width() / metrics.scale
        } else {
            FILTER_W
        };
        let filter_rect = Rect::from_min_size(
            filters.min,
            Vec2::new(metrics.px(filter_w), filters.height()),
        );
        let mut at = place(ui, filter_rect, "fundo-filter");
        let picked = if filter_rows > 1.0 {
            choice_grid(
                &mut at,
                metrics,
                "fundo-filter",
                ChoiceGrid {
                    labels: &labels,
                    selected: Some(page.filter),
                    columns: FILTER_COLUMNS,
                    enabled: true,
                    item_enabled: &[],
                    width: filter_w,
                },
            )
            .intent
            .map(|ChoiceIntent::Choose(index)| index)
        } else {
            patmos_kit::segmented(
                &mut at,
                metrics,
                "fundo-filter",
                Segmented {
                    labels: &labels,
                    selected: page.filter,
                    enabled: true,
                    width: filter_w,
                },
            )
            .intent
            .map(|SegmentIntent::Select(index)| index)
        };
        self.out
            .controls
            .push((Control::BackdropFilter, filter_rect));
        if let Some(index) = picked {
            self.out.intents.push(Intent::BackdropFilter(index));
        }
        if !new_on_head {
            let new_rect = Rect::from_min_size(
                Pos2::new(filters.right() - metrics.px(NEW_W), filters.top()),
                Vec2::new(metrics.px(NEW_W), metrics.px(size::CONTROL)),
            );
            let label = tr.t("fundo-new");
            self.button(
                ui,
                new_rect,
                Control::BackdropNew,
                Button::new(&label)
                    .variant(Variant::Outline)
                    .icon(Icon::Plus),
                NEW_W,
                Intent::BackdropNew,
            );
        }
        let _ = cut.top(metrics.space(space::LG));
        let rest = cut.rest();
        let side =
            rest.width() >= metrics.px(EDIT_W) + metrics.space(space::XXL) + metrics.px(GRID_MIN_W);
        let (grid, panel) = if side {
            let panel = Rect::from_min_max(
                Pos2::new(rest.right() - metrics.px(EDIT_W), rest.top()),
                rest.max,
            );
            let grid = Rect::from_min_max(
                rest.min,
                Pos2::new(panel.left() - metrics.space(space::XXL), rest.bottom()),
            );
            (grid, panel)
        } else {
            // The compact panel keeps its controls; the grid takes the rest and scrolls.
            let gap = metrics.space(space::LG);
            let panel_h = compact_quick_h(metrics).min(rest.height());
            let grid_h = (rest.height() - gap - panel_h).max(0.0);
            let grid = Rect::from_min_size(rest.min, Vec2::new(rest.width(), grid_h));
            let panel = Rect::from_min_max(
                Pos2::new(rest.left(), (grid.bottom() + gap).min(rest.bottom())),
                rest.max,
            );
            (grid, panel)
        };
        self.quick(ui, panel, !side);
        self.grid(ui, grid);
    }

    fn columns(&self, grid_w: f32) -> f32 {
        let gap = self.metrics.space(space::LG);
        let four = (grid_w - gap * 3.0) / TILE_COLUMNS as f32;
        if four >= self.metrics.px(TILE_MIN_W) {
            TILE_COLUMNS as f32
        } else {
            2.0
        }
    }

    fn grid(&mut self, ui: &mut egui::Ui, grid: Rect) {
        let metrics = self.metrics;
        if grid.width() <= 0.0 || grid.height() <= 0.0 {
            return;
        }
        let gap = metrics.space(space::LG);
        let columns = self.columns(grid.width());
        let tile_w = (grid.width() - gap * (columns - 1.0)) / columns;
        let picture_h = tile_w * 9.0 / 16.0;
        let tile_h = picture_h + metrics.px(TILE_NAME_H);
        let lines = self.page.tiles.len().div_ceil(columns as usize);
        let content_h = (lines as f32 * (tile_h + gap) - gap).max(0.0);
        let mut child = place(ui, grid, "fundo-grid");
        // The grid scrolls by design: it is not the page scroll the fit test measures.
        let _ = egui::ScrollArea::vertical()
            .id_salt("fundo-grid-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let (area, _) = ui
                    .allocate_exact_size(Vec2::new(grid.width(), content_h), egui::Sense::hover());
                let tiles = &self.page.tiles;
                let across = columns as usize;
                let list = egui::Id::unique("fundo-tiles-arrows");
                let moved = arrows::moved(ui, list, tiles.len(), across, |slot| {
                    egui::Id::unique(("fundo-tile", tiles[slot].id))
                });
                for (slot, tile) in tiles.iter().enumerate() {
                    let column = (slot % columns as usize) as f32;
                    let line = (slot / columns as usize) as f32;
                    let min = Pos2::new(
                        area.left() + column * (tile_w + gap),
                        area.top() + line * (tile_h + gap),
                    );
                    let rect = Rect::from_min_size(min, Vec2::new(tile_w, tile_h));
                    if moved.is_some_and(|moved| moved.to == slot) {
                        arrows::reveal(ui, rect);
                    }
                    let hit = self.tile(ui, rect, picture_h, tile);
                    arrows::row(list, slot, across, &hit);
                }
            });
    }

    /// One tile: the picture, the name row and its "…" button. A click puts it live.
    fn tile(
        &mut self,
        ui: &mut egui::Ui,
        tile: Rect,
        picture_h: f32,
        look: &TileIn,
    ) -> egui::Response {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let picture = Rect::from_min_size(tile.min, Vec2::new(tile.width(), picture_h));
        let hit = ui.interact(
            tile,
            egui::Id::unique(("fundo-tile", look.id)),
            egui::Sense::click(),
        );
        let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &look.name));
        paint_picture(ui, picture, metrics, &look.picture);
        let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
        let (color, width) = if look.live {
            (theme.emphasis, metrics.px(LIVE_STROKE))
        } else if look.selected {
            (theme.accent.base, metrics.px(LIVE_STROKE))
        } else if hit.hovered() {
            (theme.border.control, 1.0)
        } else {
            (theme.border.subtle, 1.0)
        };
        ui.painter().rect_stroke(
            picture,
            corner,
            Stroke::new(width, color),
            StrokeKind::Inside,
        );
        if look.live {
            let pill = Rect::from_min_size(
                picture.min + Vec2::splat(metrics.space(space::MD)),
                Vec2::new(metrics.px(PILL_W), metrics.px(PILL_H)),
            );
            ui.painter().rect_filled(
                pill,
                CornerRadius::same(metrics.radius(patmos_kit::radius::FULL)),
                theme.warm_fill,
            );
            patmos_kit::paint_text(
                ui,
                pill,
                &tr.t("fundo-live-pill"),
                metrics.strong(TextRole::Small),
                theme.black_text,
                Align2::CENTER_CENTER,
            );
        }
        let name_row = Rect::from_min_max(Pos2::new(tile.left(), picture.bottom()), tile.max);
        let side = metrics.px(size::CONTROL_SM);
        let dots = Rect::from_min_size(
            Pos2::new(name_row.right() - side, name_row.center().y - side * 0.5),
            Vec2::splat(side),
        );
        let mut text = Rect::from_min_max(
            name_row.min,
            Pos2::new(dots.left() - metrics.space(space::SM), name_row.bottom()),
        );
        if look.favorite {
            let star = Rect::from_center_size(
                Pos2::new(
                    text.left() + metrics.px(size::ICON_SM) * 0.5,
                    name_row.center().y,
                ),
                Vec2::splat(metrics.px(size::ICON_SM)),
            );
            patmos_kit::paint_icon(ui, star, Icon::Star, metrics, theme.text.soft);
            text.min.x = star.right() + metrics.space(space::SM);
        }
        patmos_kit::paint_text(
            ui,
            text,
            &look.name,
            if look.live {
                metrics.strong(TextRole::Body)
            } else {
                metrics.font(TextRole::Body)
            },
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let more = tr.t("fundo-more");
        let mut at = place(ui, dots, ("fundo-dots", look.id));
        let pressed = IconButton::new(Icon::Dots, &more)
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .show(&mut at, metrics, "dots")
            .intent
            .is_some();
        self.out
            .controls
            .push((Control::BackdropTile(look.id), picture));
        self.out
            .controls
            .push((Control::BackdropDots(look.id), dots));
        if hit.clicked() {
            self.out.intents.push(Intent::BackdropTile(look.id));
        }
        let open = if self.page.menu == Some(look.id) {
            Some(egui::SetOpenCommand::Bool(true))
        } else if pressed {
            Some(egui::SetOpenCommand::Toggle)
        } else if hit.secondary_clicked() {
            Some(egui::SetOpenCommand::Bool(true))
        } else {
            None
        };
        self.tile_menu(ui, dots, look, open);
        arrows::ring(ui, picture, metrics, corner.nw, &hit);
        hit
    }

    fn tile_menu(
        &mut self,
        ui: &egui::Ui,
        dots: Rect,
        look: &TileIn,
        open: Option<egui::SetOpenCommand>,
    ) {
        let (metrics, tr) = (self.metrics, self.tr);
        let popup = egui::Popup::new(
            egui::Id::unique(("fundo-tile-menu", look.id)),
            ui.ctx().clone(),
            dots,
            ui.layer_id(),
        )
        .align(egui::RectAlign::BOTTOM_START)
        .gap(metrics.space(space::XS))
        .open_memory(open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let edit = tr.t("fundo-menu-edit");
        let favorite = tr.t(if look.favorite {
            "fundo-menu-unfavorite"
        } else {
            "fundo-menu-favorite"
        });
        let export = tr.t("fundo-menu-export");
        let delete = tr.t("fundo-menu-delete");
        let exporting = matches!(
            self.page.export,
            ExportNote::Running(_) | ExportNote::Unavailable
        );
        let mut picked = None;
        let mut placed = Vec::new();
        let _ = patmos_kit::Menu::new(MENU_W).show(popup, metrics, &ui.theme(), |body| {
            let rows = [
                (Control::BackdropMenuEdit, &edit, true, false, false),
                (Control::BackdropMenuFavorite, &favorite, true, false, false),
                (
                    Control::BackdropMenuExport,
                    &export,
                    !exporting,
                    false,
                    false,
                ),
                (Control::BackdropMenuDelete, &delete, !look.live, true, true),
            ];
            for (control, label, enabled, separator, danger) in rows {
                let shown = body
                    .item(label)
                    .enabled(enabled)
                    .separator(separator)
                    .danger(danger)
                    .show();
                placed.push((control, shown.rect));
                if shown.intent.is_some() {
                    picked = Some(match control {
                        Control::BackdropMenuEdit => Intent::BackdropEdit(Some(look.id)),
                        Control::BackdropMenuFavorite => Intent::BackdropFavorite(look.id),
                        Control::BackdropMenuExport => Intent::BackdropExport(Some(look.id)),
                        _ => Intent::BackdropDelete(look.id),
                    });
                    body.close();
                }
            }
        });
        self.out.controls.extend(placed);
        self.out.intents.extend(picked);
    }

    /// The quick panel: the selected look large, its two colours, and "Usar agora".
    /// Under a stacked grid the preview drops and the two actions share one row.
    fn quick(&mut self, ui: &mut egui::Ui, panel: Rect, stacked: bool) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let theme = ui.theme();
        let quick = &page.quick;
        let mut col = Cut::new(panel);
        if !stacked {
            // The controls under the preview always fit: the preview gives up height first.
            let below = metrics.px(size::ROW
                + 2.0 * (size::CAPTION_H + patmos_kit::SWATCH)
                + Size::Lg.height()
                + STATUS_H
                + size::CONTROL)
                + metrics.space(space::LG)
                + metrics.space(space::XL)
                + metrics.space(space::MD);
            let preview = col.top(
                (panel.width() * 9.0 / 16.0)
                    .min(panel.height() - below)
                    .max(0.0),
            );
            paint_picture(ui, preview, metrics, &page.preview);
            ui.painter().rect_stroke(
                preview,
                CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
                Stroke::new(1.0, theme.border.subtle),
                StrokeKind::Inside,
            );
        }
        let name = col.top(metrics.px(size::ROW));
        patmos_kit::paint_text(
            ui,
            name,
            &quick.title,
            metrics.strong(TextRole::Title),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        self.swatch_row(ui, &mut col, Slot::Field, quick.field, "q");
        let _ = col.top(metrics.space(space::LG));
        self.swatch_row(ui, &mut col, Slot::Light, quick.light, "q");
        let _ = col.top(metrics.space(space::XL));
        let panel_w = panel.width() / metrics.scale;
        let use_label = tr.t("fundo-use");
        let more_label = tr.t("fundo-all-settings");
        if stacked {
            let row = col.top(metrics.px(size::CONTROL));
            let gap = metrics.space(space::MD);
            let half = ((row.width() - gap) * 0.5).max(0.0);
            let half_w = half / metrics.scale;
            let use_rect = Rect::from_min_size(row.min, Vec2::new(half, row.height()));
            let more = Rect::from_min_size(
                Pos2::new(row.right() - half, row.top()),
                Vec2::new(half, row.height()),
            );
            self.button(
                ui,
                use_rect,
                Control::BackdropUse,
                Button::new(&use_label)
                    .variant(Variant::Default)
                    .enabled(!quick.live_unchanged),
                half_w,
                Intent::BackdropUse,
            );
            self.button(
                ui,
                more,
                Control::BackdropMore,
                Button::new(&more_label).variant(Variant::Outline),
                half_w,
                Intent::BackdropEdit(None),
            );
        } else {
            let use_row = col.top(metrics.px(Size::Lg.height()));
            self.button(
                ui,
                use_row,
                Control::BackdropUse,
                Button::new(&use_label)
                    .variant(Variant::Default)
                    .size(Size::Lg)
                    .enabled(!quick.live_unchanged),
                panel_w,
                Intent::BackdropUse,
            );
        }
        let note = col.top(metrics.px(STATUS_H));
        let key = if quick.changed {
            "fundo-note-changed"
        } else if quick.live_unchanged {
            "fundo-note-live"
        } else {
            "fundo-note-preview"
        };
        patmos_kit::paint_text(
            ui,
            note,
            &tr.t(key),
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        if !stacked {
            let _ = col.top(metrics.space(space::MD));
            let more = col.top(metrics.px(size::CONTROL));
            self.button(
                ui,
                more,
                Control::BackdropMore,
                Button::new(&more_label).variant(Variant::Outline),
                panel_w,
                Intent::BackdropEdit(None),
            );
        }
    }

    /// A caption and its swatches, with "Outra…".
    fn swatch_row(
        &mut self,
        ui: &mut egui::Ui,
        col: &mut Cut,
        slot: Slot,
        chosen: Option<usize>,
        salt: &str,
    ) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let (caption, colors, names, control) = match slot {
            Slot::Field => (
                tr.t("fundo-field"),
                &page.fields,
                &page.field_names,
                Control::BackdropFields,
            ),
            Slot::Light => (
                tr.t("fundo-light"),
                &page.lights,
                &page.light_names,
                Control::BackdropLights,
            ),
            Slot::Light2 => (
                tr.t("fundo-light2"),
                &page.lights,
                &page.light_names,
                Control::BackdropLight2,
            ),
            Slot::Light3 => (
                tr.t("fundo-light3"),
                &page.lights,
                &page.light_names,
                Control::BackdropLight3,
            ),
        };
        self.caption(ui, col.top(metrics.px(size::CAPTION_H)), &caption);
        let row = col.top(metrics.px(patmos_kit::SWATCH));
        let other = tr.t("fundo-other");
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        // Not clipped to the row: the chosen swatch's ring sits just outside it.
        let mut at = ui.new_child(
            egui::UiBuilder::new()
                .id_salt((salt, control))
                .max_rect(row)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let shown = patmos_kit::swatches(
            &mut at,
            metrics,
            (salt, control),
            Swatches {
                colors,
                chosen,
                names: &names,
                other_label: &other,
                enabled: true,
            },
        );
        self.out.controls.push((control, shown.rect));
        match shown.intent {
            Some(SwatchIntent::Pick(index)) => {
                self.out.intents.push(Intent::BackdropSwatch(slot, index))
            }
            Some(SwatchIntent::Other) => self.out.intents.push(Intent::BackdropOther(slot)),
            None => {}
        }
    }

    // -----------------------------------------------------------------------------------------
    // The editor

    fn editor(&mut self, ui: &mut egui::Ui, rect: Rect, editor: &EditorIn) {
        let (metrics, page) = (self.metrics, self.page);
        if page.modelos.is_none()
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        {
            self.out.intents.push(Intent::BackdropUndo);
        }
        let mut cut = Cut::new(rect);
        if !page.in_sheet {
            self.page_head(ui, cut.top(metrics.px(size::CONTROL)), editor);
            let _ = cut.top(metrics.space(space::LG));
        }
        // Every screen keeps this row, so the preview never moves between them.
        self.head(ui, cut.top(metrics.px(size::CONTROL)), editor);
        let _ = cut.top(metrics.space(space::MD));
        let actions = cut.bottom(metrics.px(size::CONTROL));
        let _ = cut.bottom(metrics.space(space::LG));
        let body = cut.rest();
        let half = ((body.width() - metrics.space(space::XXL)) * 0.5).max(0.0);
        let left = Rect::from_min_size(body.min, Vec2::new(half, body.height()));
        let right = Rect::from_min_max(Pos2::new(body.right() - half, body.top()), body.max);
        let column_w = half / metrics.scale;
        let under = self.preview(ui, left, editor);
        if page.modelos.is_none() && editor.tab == TAB_START {
            self.featured(ui, under, editor, 4, 0.0);
        }
        if let Some(modelos) = &page.modelos {
            self.modelos(ui, right, modelos, column_w);
        } else {
            self.column(ui, right, editor, column_w);
        }
        self.bottom_row(ui, actions, editor);
        if let Some(picker) = &page.picker {
            self.picker_card(ui, left, picker);
        }
    }

    fn library_editor(&mut self, ui: &mut egui::Ui, rect: Rect, editor: &EditorIn) {
        let (metrics, page) = (self.metrics, self.page);
        if page.modelos.is_none()
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        {
            self.out.intents.push(Intent::BackdropUndo);
        }
        let rect = rect.shrink(metrics.space(space::MD));
        let gap = metrics.space(space::LG);
        let pane_w = (rect.width() * 0.36)
            .clamp(metrics.px(PANE_MIN_W), metrics.px(PANE_MAX_W))
            .min(rect.width() * 0.6);
        let pane = Rect::from_min_max(Pos2::new(rect.right() - pane_w, rect.top()), rect.max);
        let left = Rect::from_min_max(rect.min, Pos2::new(pane.left() - gap, rect.bottom()));
        let under = self.preview(ui, left, editor);
        self.page_note(ui);
        if page.modelos.is_none() {
            self.page_looks(ui, under, editor);
        }
        self.pane(ui, pane, editor);
        if let Some(picker) = &page.picker {
            self.picker_card(ui, left, picker);
        }
    }

    /// The words over the preview's foot, where they take no room from anything.
    fn page_note(&mut self, ui: &mut egui::Ui) {
        let metrics = self.metrics;
        let Some(&(_, preview)) = self
            .out
            .controls
            .iter()
            .find(|(control, _)| *control == Control::BackdropPreview)
        else {
            return;
        };
        let note = self.tr.t("fundo-note-preview");
        badge(ui, metrics, preview, &note, Align2::LEFT_BOTTOM);
    }

    /// "Começar de um modelo" on the page, with the way to every look beside its name.
    fn page_looks(&mut self, ui: &mut egui::Ui, room: Rect, editor: &EditorIn) {
        let (metrics, tr) = (self.metrics, self.tr);
        let head = metrics.px(size::CONTROL);
        if room.height() < head {
            return;
        }
        let all = tr.t_args(
            "fundo-see-all",
            &[("count", patmos_backdrop::presets().len().to_string())],
        );
        let width = metrics.px(SEE_ALL_W).min(room.width());
        let see = Rect::from_min_size(
            Pos2::new(room.right() - width, room.top()),
            Vec2::new(width, head),
        );
        self.button(
            ui,
            see,
            Control::BackdropModelos,
            Button::new(&all).variant(Variant::Ghost),
            width / metrics.scale,
            Intent::BackdropModelos,
        );
        let under = Rect::from_min_max(
            Pos2::new(room.left(), room.top() + head - metrics.px(size::CAPTION_H)),
            room.max,
        );
        let cols = if room.width() < metrics.px(NARROW_LOOKS_W) {
            2
        } else {
            4
        };
        let lift = (head - metrics.px(size::CAPTION_H)) * 0.5;
        self.featured(ui, under, editor, cols, lift);
    }

    fn pane(&mut self, ui: &mut egui::Ui, pane: Rect, editor: &EditorIn) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let column_w = pane.width() / metrics.scale;
        let mut cut = Cut::new(pane);
        if page.modelos.is_some() || editor.tab != TAB_START {
            let row = cut.top(metrics.px(size::CONTROL));
            let _ = cut.top(metrics.space(space::MD));
            let (control, intent) = if page.modelos.is_some() {
                (Control::BackdropModelosBack, Intent::BackdropModelosBack)
            } else {
                (Control::BackdropDone, Intent::BackdropTab(TAB_START))
            };
            // The sheet's export button has no footer here: it shares the row with "Voltar".
            let exports = page.modelos.is_none() && editor.tab >= TAB_SETTINGS;
            let between = metrics.space(space::SM);
            let width = if exports {
                (row.width() - between) * 0.5
            } else {
                row.width()
            };
            let back = Rect::from_min_size(row.min, Vec2::new(width, row.height()));
            let label = tr.t("fundo-back-to-page");
            self.button(
                ui,
                back,
                control,
                Button::new(&label).variant(Variant::Secondary),
                width / metrics.scale,
                intent,
            );
            if exports {
                let label = tr.t("fundo-menu-export");
                self.button(
                    ui,
                    back.translate(Vec2::new(width + between, 0.0)),
                    Control::BackdropExport,
                    Button::new(&label)
                        .variant(Variant::Secondary)
                        .enabled(!matches!(
                            page.export,
                            ExportNote::Running(_) | ExportNote::Unavailable
                        )),
                    width / metrics.scale,
                    Intent::BackdropExport(None),
                );
            }
            if let Some(modelos) = &page.modelos {
                self.modelos(ui, cut.rest(), modelos, column_w);
                return;
            }
            if editor.tab == TAB_SETTINGS {
                let brightness = cut.bottom(metrics.px(size::CONTROL));
                let _ = cut.bottom(metrics.space(space::SM));
                let speed = cut.bottom(metrics.px(size::CONTROL));
                self.brightness_slider(ui, speed, editor, column_w);
                self.loop_slider(ui, brightness, editor, column_w);
            }
            self.column(ui, cut.rest(), editor, column_w);
            return;
        }
        let control = metrics.px(size::CONTROL);
        let small = metrics.space(space::SM);
        let caption_h = metrics.px(size::CAPTION_H);
        let line = metrics.px(HAIRLINE_GAP);

        // From the foot up, so the foot never moves.
        let use_row = cut.bottom(control);
        let label = tr.t("lib-pane-background");
        self.button(
            ui,
            use_row,
            Control::BackdropEditorUse,
            Button::new(&label)
                .variant(Variant::Default)
                .enabled(!page.quick.live_unchanged),
            column_w,
            Intent::BackdropEditorUse,
        );
        let _ = cut.bottom(small);

        self.caption(ui, cut.top(caption_h), &tr.t("fundo-name"));
        let row = cut.top(control);
        let mut name = editor.name.clone();
        let mut at = place(ui, row, "fundo-page-name");
        let typed = patmos_kit::text_input(
            &mut at,
            metrics,
            "fundo-page-name",
            TextInput {
                text: &mut name,
                hint: &tr.t("fundo-new-name"),
                enabled: true,
                on: false,
                width: column_w,
                password: false,
                number: false,
                focus: false,
                select_all: false,
                invalid: false,
            },
        );
        self.out.controls.push((Control::BackdropName, row));
        if typed.intent == Some(TextIntent::Changed) {
            self.out.intents.push(Intent::BackdropName(name));
        }
        let _ = cut.top(small);

        let tile_w = ((pane.width() - 2.0 * line) / 3.0).max(1.0);
        let fixed = 2.0 * caption_h + control + 2.0 * line + 2.0 * small;
        let tile_h = (tile_w * 9.0 / 16.0)
            .min((cut.rest().height() - fixed) / 4.0)
            .max(1.0);
        let cell = |grid: Rect, slot: usize| {
            Rect::from_min_size(
                Pos2::new(
                    grid.left() + (slot % 3) as f32 * (tile_w + line),
                    grid.top() + (slot / 3) as f32 * (tile_h + line),
                ),
                Vec2::new(tile_w, tile_h),
            )
        };
        let last = |at: Rect| Rect::from_center_size(at.center(), Vec2::new(tile_w, control));

        self.caption(ui, cut.top(caption_h), &tr.t("fundo-style"));
        let grid = cut.top(2.0 * tile_h + line);
        // Five and "Todos…": the draft's own is always one of the five.
        let mut styles: Vec<&StyleIn> = editor.starts.iter().take(5).collect();
        if let Some(own) = editor.starts.iter().skip(5).find(|style| style.on)
            && let Some(slot) = styles.last_mut()
        {
            *slot = own;
        }
        for (slot, style) in styles.into_iter().enumerate() {
            let tile = cell(grid, slot);
            let id = egui::Id::unique(("fundo-page-style", style.scene));
            let hit = self.picture_tile(ui, id, tile, &style.picture, &style.name, style.on);
            self.out
                .controls
                .push((Control::BackdropStyle(style.scene), tile));
            if hit.clicked() {
                self.out.intents.push(Intent::BackdropMovement {
                    index: 0,
                    scene: style.scene,
                });
            }
        }
        let all = tr.t("fundo-all-styles");
        self.button(
            ui,
            last(cell(grid, 5)),
            Control::BackdropAddMovement,
            Button::new(&all).variant(Variant::Secondary),
            tile_w / metrics.scale,
            Intent::BackdropTab(TAB_LAYERS),
        );
        let _ = cut.top(small);

        self.caption(ui, cut.top(caption_h), &tr.t("fundo-tab-colours"));
        let grid = cut.top(2.0 * tile_h + line);
        for (slot, set) in editor.sets.iter().enumerate().take(5) {
            self.colour_set(ui, cell(grid, slot), slot, set);
        }
        let all = tr.t("fundo-all-colours");
        self.button(
            ui,
            last(cell(grid, 5)),
            Control::BackdropColourBar,
            Button::new(&all).variant(Variant::Secondary),
            tile_w / metrics.scale,
            Intent::BackdropTab(TAB_COLOURS),
        );
        let _ = cut.top(small);

        let buttons = cut.top(control);
        let half = (buttons.width() - small) * 0.5;
        let draw = Rect::from_min_size(buttons.min, Vec2::new(half, control));
        let label = tr.t("fundo-sortear");
        self.button(
            ui,
            draw,
            Control::BackdropSortear,
            Button::new(&label)
                .variant(Variant::Secondary)
                .enabled(editor.locks != [true; 3]),
            half / metrics.scale,
            Intent::BackdropSortear,
        );
        let label = tr.t("fundo-page-settings");
        self.button(
            ui,
            draw.translate(Vec2::new(half + small, 0.0)),
            Control::BackdropSettings,
            Button::new(&label).variant(Variant::Secondary),
            half / metrics.scale,
            Intent::BackdropTab(TAB_SETTINGS),
        );
        if cut.rest().height() >= small + control {
            let _ = cut.top(small);
            self.loop_slider(ui, cut.top(control), editor, column_w);
        }
        if cut.rest().height() >= small + caption_h + control {
            let _ = cut.top(small);
            self.caption(ui, cut.top(caption_h), &tr.t("lib-make-from-this"));
            self.page_makes(ui, cut.top(control));
        }
    }

    fn page_makes(&mut self, ui: &mut egui::Ui, row: Rect) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let between = metrics.space(space::SM);
        let width = (row.width() - 2.0 * between) / 3.0;
        // While it is being made the video's button says how far.
        let video = match page.export {
            ExportNote::Running(percent) => format!("{percent} %"),
            _ => tr.t("lib-make-video"),
        };
        let exports = !matches!(
            page.export,
            ExportNote::Running(_) | ExportNote::Unavailable
        );
        for (slot, (make, label, enabled)) in [
            (Make::Image, tr.t("lib-make-image"), true),
            (Make::Video, video, exports),
            (Make::Variation, tr.t("lib-make-variation"), true),
        ]
        .into_iter()
        .enumerate()
        {
            let at = Rect::from_min_size(
                Pos2::new(row.left() + slot as f32 * (width + between), row.top()),
                Vec2::new(width, row.height()),
            );
            self.button(
                ui,
                at,
                Control::BackdropMake(make),
                Button::new(&label)
                    .variant(Variant::Secondary)
                    .enabled(enabled),
                width / metrics.scale,
                Intent::BackdropMake(make),
            );
        }
    }

    /// One set of colours on the chosen movement.
    fn colour_set(&mut self, ui: &mut egui::Ui, tile: Rect, slot: usize, set: &ColoursIn) {
        let metrics = self.metrics;
        let id = egui::Id::unique(("fundo-set", slot));
        let hit = ui.interact(tile, id, egui::Sense::click());
        let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, set.on, &set.name));
        paint_picture(ui, tile, metrics, &set.picture);
        ring(ui, metrics, tile, set.on, &hit);
        if let Some(index) = set.index {
            self.out
                .controls
                .push((Control::BackdropScheme(index), tile));
            if hit.clicked() {
                self.out.intents.push(Intent::BackdropScheme(index));
            }
        }
    }

    /// Outside the sheet the editor has its own title, and "Voltar" to the backgrounds.
    fn page_head(&mut self, ui: &mut egui::Ui, head: Rect, editor: &EditorIn) {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let back = Rect::from_min_size(head.min, Vec2::new(metrics.px(LIST_W), head.height()));
        let label = tr.t("fundo-back");
        self.button(
            ui,
            back,
            Control::BackdropBack,
            Button::new(&label)
                .variant(Variant::Secondary)
                .icon(Icon::CaretLeft),
            LIST_W,
            Intent::BackdropBack,
        );
        patmos_kit::paint_text(
            ui,
            Rect::from_min_max(
                Pos2::new(back.right() + metrics.space(space::LG), head.top()),
                head.max,
            ),
            &editor.title,
            metrics.strong(TextRole::Title),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
    }

    /// "Voltar" on every screen but the first, then the name with its pencil, or the name
    /// being typed with "Salvar" and "Cancelar".
    fn head(&mut self, ui: &mut egui::Ui, head: Rect, editor: &EditorIn) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let theme = ui.theme();
        let gap = metrics.space(space::SM);
        let mut x = head.left();
        let modelos = page.modelos.is_some();
        if modelos || editor.tab != TAB_START {
            let back = Rect::from_min_size(head.min, Vec2::new(metrics.px(BACK_W), head.height()));
            let label = tr.t("page-back");
            let (control, intent) = if modelos {
                (Control::BackdropModelosBack, Intent::BackdropModelosBack)
            } else {
                (Control::BackdropDone, Intent::BackdropTab(TAB_START))
            };
            self.button(
                ui,
                back,
                control,
                Button::new(&label)
                    .variant(Variant::Secondary)
                    .icon(Icon::CaretLeft)
                    .key("Esc"),
                BACK_W,
                intent,
            );
            x = back.right() + metrics.space(space::LG);
        }
        let side = head.height();
        if let Some(typed) = &editor.name_edit {
            let field = Rect::from_min_size(
                Pos2::new(x, head.top()),
                Vec2::new(metrics.px(SEARCH_W), head.height()),
            );
            let mut name = typed.clone();
            let mut at = place(ui, field, "fundo-name");
            let shown = patmos_kit::text_input(
                &mut at,
                metrics,
                "fundo-name",
                TextInput {
                    text: &mut name,
                    hint: &tr.t("fundo-new-name"),
                    enabled: true,
                    on: false,
                    width: SEARCH_W,
                    password: false,
                    number: false,
                    focus: true,
                    select_all: false,
                    invalid: false,
                },
            );
            self.out.controls.push((Control::BackdropName, field));
            if shown.intent == Some(TextIntent::Changed) {
                self.out
                    .intents
                    .push(Intent::BackdropNameText(name.clone()));
            }
            let entered = ui.input(|input| input.key_pressed(egui::Key::Enter));
            let save = Rect::from_min_size(
                Pos2::new(field.right() + gap, head.top()),
                Vec2::new(metrics.px(NAME_W), head.height()),
            );
            let cancel = Rect::from_min_size(
                Pos2::new(save.right() + gap, head.top()),
                Vec2::new(metrics.px(NAME_W), head.height()),
            );
            let label = tr.t("fundo-save");
            let mut at = place(ui, save, Control::BackdropNameSave);
            let pressed = Button::new(&label)
                .width(Width::Fixed(NAME_W))
                .show(&mut at, metrics, Control::BackdropNameSave)
                .intent
                .is_some();
            self.out.controls.push((Control::BackdropNameSave, save));
            if pressed || entered {
                // An empty name keeps the old one.
                if !name.trim().is_empty() {
                    self.out.intents.push(Intent::BackdropName(name));
                }
                self.out.intents.push(Intent::BackdropNameEdit(false));
            }
            let label = tr.t("fundo-cancel");
            self.button(
                ui,
                cancel,
                Control::BackdropNameCancel,
                Button::new(&label).variant(Variant::Secondary),
                NAME_W,
                Intent::BackdropNameEdit(false),
            );
            return;
        }
        // "Desfazer" keeps the right end of the row on every screen of the editor.
        let undo = Rect::from_min_size(
            Pos2::new(head.right() - metrics.px(UNDO_W), head.top()),
            Vec2::new(metrics.px(UNDO_W), head.height()),
        );
        let label = tr.t("undo");
        self.button(
            ui,
            undo,
            Control::BackdropUndo,
            Button::new(&label)
                .variant(Variant::Secondary)
                .key(super::page::UNDO_KEY)
                .enabled(editor.can_undo),
            UNDO_W,
            Intent::BackdropUndo,
        );
        let font = metrics.strong(TextRole::Body);
        let room = (undo.left() - gap - x - side - gap).max(0.0);
        let shown = patmos_kit::ellipsize(ui, &editor.name, font.clone(), room);
        let width = ui
            .painter()
            .layout_no_wrap(shown.to_string(), font.clone(), theme.text.primary)
            .size()
            .x;
        let name = Rect::from_min_size(Pos2::new(x, head.top()), Vec2::new(width, head.height()));
        patmos_kit::paint_text(
            ui,
            name,
            &shown,
            font,
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let pencil =
            Rect::from_min_size(Pos2::new(name.right() + gap, head.top()), Vec2::splat(side));
        let tip = tr.t("fundo-edit-name");
        let mut at = place(ui, pencil, Control::BackdropNameEdit);
        let pressed = IconButton::new(Icon::Pencil, &tip)
            .variant(Variant::Ghost)
            .show(&mut at, metrics, Control::BackdropNameEdit)
            .intent
            .is_some();
        self.out.controls.push((Control::BackdropNameEdit, pencil));
        if pressed {
            self.out.intents.push(Intent::BackdropNameEdit(true));
        }
    }

    /// The draft at half the width, what it is below it, and the sample lyrics switch.
    /// Draws the preview and its row. Returns the room left under them.
    fn preview(&mut self, ui: &mut egui::Ui, left: Rect, editor: &EditorIn) -> Rect {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let theme = ui.theme();
        // One reserved 16:9 area: another projector shape never moves the controls.
        let room_h = left.height() - metrics.px(size::CONTROL) - metrics.space(space::MD);
        let reserved_w = left.width().min(room_h * 16.0 / 9.0).max(0.0);
        let reserved =
            Rect::from_min_size(left.min, Vec2::new(reserved_w, reserved_w * 9.0 / 16.0));
        let fitted = fit_aspect(reserved.size(), output_aspect(editor.output_size));
        let preview = Rect::from_center_size(reserved.center(), fitted);
        paint_picture(ui, preview, metrics, &page.preview);
        ui.painter().rect_stroke(
            preview,
            CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
            Stroke::new(1.0, theme.border.subtle),
            StrokeKind::Inside,
        );
        if editor.lyrics {
            let painter = ui.painter_at(preview);
            let sample = format!(
                "{}\n{}",
                tr.t("fundo-preview-sample"),
                tr.t("fundo-preview-sample-more")
            );
            output::paint_slide(&painter, preview, &sample, &editor.template, 1.0);
        }
        self.out.controls.push((Control::BackdropPreview, preview));
        let lyrics_row = Rect::from_min_size(
            Pos2::new(left.left(), reserved.bottom() + metrics.space(space::MD)),
            Vec2::new(reserved_w, metrics.px(size::CONTROL)),
        );
        let lyrics = tr.t("fundo-lyrics");
        let mut at = place(ui, lyrics_row, "fundo-lyrics");
        let switched = patmos_kit::switch(
            &mut at,
            metrics,
            "fundo-lyrics",
            Switch {
                label: &lyrics,
                on: editor.lyrics,
                enabled: true,
                width: LYRICS_W,
            },
        );
        self.out
            .controls
            .push((Control::BackdropLyrics, lyrics_row));
        if switched.intent.is_some() {
            self.out
                .intents
                .push(Intent::BackdropLyrics(!editor.lyrics));
        }
        let about = Rect::from_min_max(
            Pos2::new(
                lyrics_row.left() + metrics.px(LYRICS_W) + metrics.space(space::MD),
                lyrics_row.top(),
            ),
            lyrics_row.max,
        );
        let what = format!("{} · {}", editor.style_name, editor.colour_name);
        let font = metrics.font(TextRole::Small);
        let what = patmos_kit::ellipsize(ui, &what, font.clone(), about.width());
        patmos_kit::paint_text(
            ui,
            about,
            &what,
            font,
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
        let under = lyrics_row.bottom() + metrics.space(space::LG);
        Rect::from_min_max(
            Pos2::new(left.left(), under.min(left.bottom())),
            Pos2::new(left.left() + reserved_w, left.bottom()),
        )
    }

    /// "Começar de um modelo": whole rows of four only, so nothing is cut or scrolls.
    fn featured(
        &mut self,
        ui: &mut egui::Ui,
        room: Rect,
        editor: &EditorIn,
        cols: usize,
        lift: f32,
    ) {
        let (metrics, tr) = (self.metrics, self.tr);
        let gap = metrics.px(HAIRLINE_GAP);
        let tile_w = ((room.width() - gap * (cols as f32 - 1.0)) / cols as f32).max(1.0);
        let tile_h = tile_w * 9.0 / 16.0;
        let caption_h = metrics.px(size::CAPTION_H);
        let fit = ((room.height() - caption_h + gap) / (tile_h + gap))
            .floor()
            .max(0.0) as usize;
        let rows = fit.min(editor.featured.len() / cols);
        if rows == 0 {
            return;
        }
        let caption = Rect::from_min_size(room.min, Vec2::new(room.width(), caption_h));
        let caption = caption.translate(Vec2::new(0.0, -lift));
        self.caption(ui, caption, &tr.t("fundo-start-from"));
        for (slot, look) in editor.featured.iter().take(rows * cols).enumerate() {
            let origin = Pos2::new(
                room.left() + (slot % cols) as f32 * (tile_w + gap),
                caption.bottom() + (slot / cols) as f32 * (tile_h + gap),
            );
            let tile = Rect::from_min_size(origin, Vec2::new(tile_w, tile_h));
            let id = egui::Id::unique(("fundo-featured", look.index));
            let hit = self.picture_tile(ui, id, tile, &look.picture, &look.name, false);
            self.out
                .controls
                .push((Control::BackdropModelo(look.index), tile));
            if hit.clicked() {
                self.out
                    .intents
                    .push(Intent::BackdropApplyModelo(look.index));
            }
        }
    }

    fn column(&mut self, ui: &mut egui::Ui, right: Rect, editor: &EditorIn, column_w: f32) {
        let metrics = self.metrics;
        let tr = self.tr;
        let mut cut = Cut::new(right);
        match editor.tab {
            TAB_START => self.start(ui, right, editor, column_w),
            TAB_COLOURS => self.cores(ui, &mut cut, editor, column_w),
            tab => {
                let tabs = cut.top(metrics.px(size::CONTROL));
                let _ = cut.top(metrics.space(space::LG));
                let settings = tr.t("fundo-tab-settings");
                let colours = tr.t("fundo-tab-colours");
                let layers = tr.t("fundo-tab-layers");
                let labels = [settings.as_str(), colours.as_str(), layers.as_str()];
                let mut at = place(ui, tabs, "fundo-tabs");
                let picked = patmos_kit::segmented(
                    &mut at,
                    metrics,
                    "fundo-tabs",
                    Segmented {
                        labels: &labels,
                        selected: tab.saturating_sub(TAB_SETTINGS).min(2),
                        enabled: true,
                        width: column_w,
                    },
                );
                self.out.controls.push((Control::BackdropTabs, tabs));
                if let Some(SegmentIntent::Select(index)) = picked.intent {
                    self.out
                        .intents
                        .push(Intent::BackdropTab(TAB_SETTINGS + index));
                }
                match tab {
                    TAB_PALETTES => self.cores(ui, &mut cut, editor, column_w),
                    TAB_LAYERS => self.movements(ui, &mut cut, editor, column_w),
                    _ => self.settings(ui, &mut cut, editor, column_w),
                }
            }
        }
    }

    /// The first screen: a style, the colours, two sliders.
    fn start(&mut self, ui: &mut egui::Ui, right: Rect, editor: &EditorIn, column_w: f32) {
        let (metrics, tr) = (self.metrics, self.tr);
        let mut cut = Cut::new(right);
        let caption = cut.top(metrics.px(size::CONTROL));
        self.caption(ui, caption, &tr.t("fundo-style"));
        let all = tr.t_args(
            "fundo-see-all",
            &[("count", patmos_backdrop::presets().len().to_string())],
        );
        let see = Rect::from_min_max(
            Pos2::new(right.right() - metrics.px(SEE_ALL_W), caption.top()),
            caption.max,
        );
        self.button(
            ui,
            see,
            Control::BackdropModelos,
            Button::new(&all).variant(Variant::Ghost),
            SEE_ALL_W,
            Intent::BackdropModelos,
        );
        // The rows under the styles, so the pictures take only what is left.
        let line = metrics.px(HAIRLINE_GAP);
        let set_w = ((right.width() - 5.0 * line) / 6.0).max(1.0);
        let set_h = set_w * 9.0 / 16.0;
        let under = set_h
            + metrics.px(size::CAPTION_H + 4.0 * size::CONTROL)
            + metrics.space(space::LG) * 3.0
            + metrics.space(space::SM) * 2.0;
        let tile_w = (right.width() - 2.0 * line) / 3.0;
        let room = (right.height() - metrics.px(size::CONTROL) - under - line) * 0.5;
        let tile_h = (tile_w * 9.0 / 16.0).min(room).max(1.0);
        let grid = cut.top(2.0 * tile_h + line);
        for (slot, style) in editor.starts.iter().enumerate().take(6) {
            let tile = Rect::from_min_size(
                Pos2::new(
                    grid.left() + (slot % 3) as f32 * (tile_w + line),
                    grid.top() + (slot / 3) as f32 * (tile_h + line),
                ),
                Vec2::new(tile_w, tile_h),
            );
            let id = egui::Id::unique(("fundo-style", style.scene));
            let hit = self.picture_tile(ui, id, tile, &style.picture, &style.name, style.on);
            self.out
                .controls
                .push((Control::BackdropStyle(style.scene), tile));
            if hit.clicked() {
                self.out.intents.push(Intent::BackdropMovement {
                    index: 0,
                    scene: style.scene,
                });
            }
        }
        let _ = cut.top(metrics.space(space::LG));
        self.caption(
            ui,
            cut.top(metrics.px(size::CAPTION_H)),
            &tr.t("fundo-tab-colours"),
        );
        let row = cut.top(set_h);
        let cell = |slot: usize| {
            Rect::from_min_size(
                Pos2::new(row.left() + slot as f32 * (set_w + line), row.top()),
                Vec2::new(set_w, set_h),
            )
        };
        for (slot, set) in editor.sets.iter().enumerate().take(5) {
            self.colour_set(ui, cell(slot), slot, set);
        }
        let all = tr.t("fundo-all-colours");
        let more_colours = Rect::from_center_size(
            cell(5).center(),
            Vec2::new(set_w, metrics.px(size::CONTROL)),
        );
        self.button(
            ui,
            more_colours,
            Control::BackdropColourBar,
            Button::new(&all).variant(Variant::Secondary),
            set_w / metrics.scale,
            Intent::BackdropTab(TAB_COLOURS),
        );
        let _ = cut.top(metrics.space(space::LG));
        self.sliders(ui, &mut cut, editor, column_w);
        let _ = cut.top(metrics.space(space::LG));
        let row = cut.top(metrics.px(size::CONTROL));
        let more = Rect::from_min_size(row.min, Vec2::new(metrics.px(SEE_ALL_W), row.height()));
        let label = tr.t("fundo-more-settings");
        self.button(
            ui,
            more,
            Control::BackdropSettings,
            Button::new(&label).variant(Variant::Secondary),
            SEE_ALL_W,
            Intent::BackdropTab(TAB_SETTINGS),
        );
        let draw = more.translate(Vec2::new(more.width() + metrics.space(space::SM), 0.0));
        let label = tr.t("fundo-sortear");
        self.button(
            ui,
            draw,
            Control::BackdropSortear,
            Button::new(&label)
                .variant(Variant::Secondary)
                .enabled(editor.locks != [true; 3]),
            SEE_ALL_W,
            Intent::BackdropSortear,
        );
    }

    /// The sixteen palettes, then the four colours to change one by one.
    fn cores(&mut self, ui: &mut egui::Ui, col: &mut Cut, editor: &EditorIn, column_w: f32) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        self.caption(
            ui,
            col.top(metrics.px(size::CAPTION_H)),
            &tr.t("fundo-schemes"),
        );
        let line = metrics.px(HAIRLINE_GAP);
        let cell_w = (metrics.px(column_w) - line) / 2.0;
        let en = tr.lang() == "en";
        for (at, pair) in patmos_backdrop::PALETTES.chunks(2).enumerate() {
            let row = col.top(metrics.px(SCHEME_H));
            let _ = col.top(line);
            for (side, palette) in pair.iter().enumerate() {
                let index = at * 2 + side;
                let cell = Rect::from_min_size(
                    Pos2::new(row.left() + side as f32 * (cell_w + line), row.top()),
                    Vec2::new(cell_w, row.height()),
                );
                let name = if en { palette.en } else { palette.pt };
                let on = page.scheme == Some(index);
                let hit = ui.interact(
                    cell,
                    ui.scope_id().with(("fundo-scheme", index)),
                    egui::Sense::click(),
                );
                hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
                paint_stripes(ui, cell, metrics, &palette.colors.map(hex_color));
                badge(ui, metrics, cell, name, Align2::LEFT_CENTER);
                ring(ui, metrics, cell, on, &hit);
                self.out
                    .controls
                    .push((Control::BackdropScheme(index), cell));
                if hit.clicked() {
                    self.out.intents.push(Intent::BackdropScheme(index));
                }
            }
        }
        let _ = col.top(metrics.space(space::LG));
        self.caption(
            ui,
            col.top(metrics.px(size::CAPTION_H)),
            &tr.t("fundo-change-colour"),
        );
        let row = col.top(metrics.px(COLOUR_BAR_H));
        let block_w = (metrics.px(column_w) - 3.0 * line) / 4.0;
        for (index, (slot, key)) in [
            (Slot::Field, "fundo-field"),
            (Slot::Light, "fundo-light"),
            (Slot::Light2, "fundo-light2"),
            (Slot::Light3, "fundo-light3"),
        ]
        .into_iter()
        .enumerate()
        {
            let block = Rect::from_min_size(
                Pos2::new(row.left() + index as f32 * (block_w + line), row.top()),
                Vec2::new(block_w, row.height()),
            );
            let label = tr.t(key);
            let hit = ui.interact(
                block,
                egui::Id::unique(("fundo-colour", index)),
                egui::Sense::click(),
            );
            let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            ui.painter().rect_filled(
                block,
                CornerRadius::same(metrics.radius(radius::SM)),
                editor.colours[index],
            );
            badge(ui, metrics, block, &label, Align2::LEFT_CENTER);
            ring(ui, metrics, block, false, &hit);
            self.out
                .controls
                .push((Control::BackdropColour(index), block));
            if hit.clicked() {
                self.out.intents.push(Intent::BackdropOther(slot));
            }
        }
    }

    /// A picture with its name on a black badge, the chosen one ringed.
    fn picture_tile(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        tile: Rect,
        picture: &Picture,
        name: &str,
        on: bool,
    ) -> egui::Response {
        let metrics = self.metrics;
        let hit = ui.interact(tile, id, egui::Sense::click());
        let hit = hit.on_hover_cursor(egui::CursorIcon::PointingHand);
        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
        paint_picture(ui, tile, metrics, picture);
        badge(ui, metrics, tile, name, Align2::LEFT_BOTTOM);
        ring(ui, metrics, tile, on, &hit);
        hit
    }

    /// Every ready look: search, "Manter minhas cores", and three columns of pictures.
    fn modelos(&mut self, ui: &mut egui::Ui, right: Rect, modelos: &ModelosIn, column_w: f32) {
        let metrics = self.metrics;
        let tr = self.tr;
        let mut cut = Cut::new(right);
        let search = cut.top(metrics.px(size::CONTROL));
        let _ = cut.top(metrics.space(space::SM));
        let options = cut.top(metrics.px(size::CONTROL));
        let _ = cut.top(metrics.space(space::MD));
        let mut search_text = modelos.search.clone();
        let mut at = place(ui, search, "fundo-modelos-search");
        let shown = patmos_kit::text_input(
            &mut at,
            metrics,
            "fundo-modelos-search",
            TextInput {
                text: &mut search_text,
                hint: &tr.t("fundo-search-modelos"),
                enabled: true,
                on: false,
                width: column_w,
                password: false,
                number: false,
                focus: false,
                select_all: false,
                invalid: false,
            },
        );
        self.out
            .controls
            .push((Control::BackdropModelosSearch, search));
        if shown.intent == Some(TextIntent::Changed) {
            self.out
                .intents
                .push(Intent::BackdropModelosSearch(search_text));
        }
        let keep = Rect::from_min_size(
            options.min,
            Vec2::new(metrics.px(LYRICS_W), options.height()),
        );
        let keep_label = tr.t("fundo-keep-colours");
        let mut at = place(ui, keep, "fundo-keep-colours");
        let switched = patmos_kit::switch(
            &mut at,
            metrics,
            "fundo-keep-colours",
            Switch {
                label: &keep_label,
                on: modelos.keep_colours,
                enabled: true,
                width: LYRICS_W,
            },
        );
        self.out.controls.push((Control::BackdropKeepColours, keep));
        if switched.intent.is_some() {
            self.out
                .intents
                .push(Intent::BackdropKeepColours(!modelos.keep_colours));
        }
        let grid = cut.rest();
        if modelos.looks.is_empty() {
            patmos_kit::paint_text(
                ui,
                grid,
                &tr.t("fundo-modelos-empty"),
                metrics.font(TextRole::Body),
                ui.theme().text.muted,
                Align2::CENTER_CENTER,
            );
            self.out
                .intents
                .push(Intent::BackdropModelosVisible(Vec::new()));
            return;
        }
        let gap = metrics.px(HAIRLINE_GAP);
        let cols = 3;
        let tile_w = ((grid.width() - gap * (cols as f32 - 1.0)) / cols as f32).max(1.0);
        let tile_h = tile_w * 9.0 / 16.0;
        let rows = modelos.looks.len().div_ceil(cols);
        let height = rows as f32 * tile_h + (rows.saturating_sub(1) as f32) * gap;
        let mut child = place(ui, grid, "fundo-modelos-grid");
        // The grid scrolls by design: it is not the page scroll the fit test measures.
        let clip = child.clip_rect();
        let mut visible = Vec::new();
        let _ = egui::ScrollArea::vertical()
            .id_salt("fundo-modelos-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let (area, _) =
                    ui.allocate_exact_size(Vec2::new(grid.width(), height), egui::Sense::hover());
                let list = egui::Id::unique("fundo-modelos-arrows");
                let moved = arrows::moved(ui, list, modelos.looks.len(), cols, |slot| {
                    egui::Id::unique(("fundo-modelo", modelos.looks[slot].index))
                });
                for (slot, look) in modelos.looks.iter().enumerate() {
                    let col = slot % cols;
                    let row = slot / cols;
                    let origin = Pos2::new(
                        area.left() + col as f32 * (tile_w + gap),
                        area.top() + row as f32 * (tile_h + gap),
                    );
                    let tile = Rect::from_min_size(origin, Vec2::new(tile_w, tile_h));
                    if tile.intersects(clip) {
                        visible.push(look.index);
                    }
                    if moved.is_some_and(|moved| moved.to == slot) {
                        arrows::reveal(ui, tile);
                    }
                    let id = egui::Id::unique(("fundo-modelo", look.index));
                    let hit = self.picture_tile(ui, id, tile, &look.picture, &look.name, false);
                    self.out
                        .controls
                        .push((Control::BackdropModelo(look.index), tile));
                    if hit.clicked() {
                        self.out
                            .intents
                            .push(Intent::BackdropApplyModelo(look.index));
                    }
                    arrows::ring(ui, tile, metrics, metrics.radius(radius::SM), &hit);
                    arrows::row(list, slot, cols, &hit);
                }
            });
        self.out
            .intents
            .push(Intent::BackdropModelosVisible(visible));
    }

    fn picker_card(&mut self, ui: &mut egui::Ui, left: Rect, picker: &PickerIn) {
        let metrics = self.metrics;
        let tr = self.tr;
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.out.intents.push(Intent::BackdropPickerClose);
        }
        let card = Rect::from_min_size(
            Pos2::new(
                left.right() - metrics.px(patmos_kit::COLOUR_PICKER_W) - metrics.space(space::LG),
                left.top() + metrics.space(space::LG),
            ),
            Vec2::new(
                metrics.px(patmos_kit::COLOUR_PICKER_W),
                metrics.px(patmos_kit::COLOUR_PICKER_H),
            ),
        );
        let title = tr.t(match picker.slot {
            Slot::Field => "fundo-field",
            Slot::Light => "fundo-light",
            Slot::Light2 => "fundo-light2",
            Slot::Light3 => "fundo-light3",
        });
        let hex_label = tr.t("fundo-hex");
        let error = tr.t("fundo-other-error");
        let shade = tr.t("fundo-picker-shade");
        let hue = tr.t("fundo-picker-hue");
        let mut hex = picker.hex.clone();
        let mut at = place(ui, card, "fundo-picker");
        let shown = colour_picker(
            &mut at,
            metrics,
            "fundo-picker",
            ColourPicker {
                title: &title,
                colour: picker.colour,
                hex: &mut hex,
                hex_label: &hex_label,
                hex_hint: "#8a4dff",
                error: &error,
                shade_label: &shade,
                hue_label: &hue,
                enabled: true,
            },
        );
        self.out
            .controls
            .push((Control::BackdropPicker, shown.rect));
        if hex != picker.hex {
            self.out
                .intents
                .push(Intent::BackdropPickerText(hex.clone()));
        }
        if let Some(ColourPickerIntent::Set(rgb)) = shown.intent {
            self.out
                .intents
                .push(Intent::BackdropPickerColor(patmos_kit::format_hex(rgb)));
        }
    }

    fn sliders(&mut self, ui: &mut egui::Ui, col: &mut Cut, editor: &EditorIn, column_w: f32) {
        let metrics = self.metrics;
        let row = col.top(metrics.px(size::CONTROL));
        self.brightness_slider(ui, row, editor, column_w);
        let _ = col.top(metrics.space(space::SM));
        let row = col.top(metrics.px(size::CONTROL));
        self.loop_slider(ui, row, editor, column_w);
    }

    fn brightness_slider(
        &mut self,
        ui: &mut egui::Ui,
        row: Rect,
        editor: &EditorIn,
        column_w: f32,
    ) {
        let tr = self.tr;
        let brightness = percent(editor.brightness);
        let brightness_label = tr.t("fundo-brightness");
        self.slider(
            ui,
            row,
            Control::BackdropBrightness,
            SliderRow {
                label: &brightness_label,
                value: editor.brightness.clamp(0.0, 1.0),
                min: 0.0,
                max: 1.0,
                default: 0.6,
                scale: SliderScale::Linear,
                text: &brightness,
                widest: "100 %",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropBrightness,
        );
    }

    fn loop_slider(&mut self, ui: &mut egui::Ui, row: Rect, editor: &EditorIn, column_w: f32) {
        let tr = self.tr;
        let loops =
            |seconds: f32| tr.t_args("fundo-speed-value", &[("time", seconds_text(seconds))]);
        let speed_text = loops(editor.loop_seconds);
        let speed_label = tr.t("fundo-speed");
        self.slider(
            ui,
            row,
            Control::BackdropSpeed,
            SliderRow {
                label: &speed_label,
                value: editor
                    .loop_seconds
                    .clamp(crate::backdrop::LOOP_MIN, crate::backdrop::LOOP_MAX),
                min: crate::backdrop::LOOP_MIN,
                max: crate::backdrop::LOOP_MAX,
                default: SPEED_DEFAULT,
                scale: SliderScale::Logarithmic,
                text: &speed_text,
                widest: &loops(120.0),
                enabled: true,
                width: column_w,
            },
            Intent::BackdropSpeed,
        );
    }

    /// Mais ajustes → Ajustes: the finish and the tempo.
    fn settings(&mut self, ui: &mut egui::Ui, col: &mut Cut, editor: &EditorIn, column_w: f32) {
        let metrics = self.metrics;
        let tr = self.tr;
        let vignette = percent(editor.vignette);
        let vignette_label = tr.t("fundo-vignette");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropVignette,
            SliderRow {
                label: &vignette_label,
                value: editor.vignette.clamp(0.0, 1.0),
                min: 0.0,
                max: 1.0,
                default: 0.35,
                scale: SliderScale::Linear,
                text: &vignette,
                widest: "100 %",
                enabled: true,
                width: column_w,
            },
            Intent::BackdropVignette,
        );
        let _ = col.top(metrics.space(space::SM));
        let grain = grain_text(editor.grain, tr.lang() == "en");
        let dither_label = tr.t("fundo-dither");
        self.slider(
            ui,
            col.top(metrics.px(size::CONTROL)),
            Control::BackdropGrain,
            SliderRow {
                label: &dither_label,
                value: editor.grain.clamp(0.0, GRAIN_MAX),
                min: 0.0,
                max: GRAIN_MAX,
                default: 1.5,
                scale: SliderScale::Linear,
                text: &grain,
                widest: if tr.lang() == "en" { "8.0" } else { "8,0" },
                enabled: true,
                width: column_w,
            },
            Intent::BackdropGrain,
        );
        let _ = col.top(metrics.space(space::LG));
        self.bpm_row(ui, col.top(metrics.px(size::CONTROL)), editor);
        let _ = col.top(metrics.space(space::LG));
        self.locks_row(ui, col, editor, column_w);
    }

    /// "Ao sortear, manter": three switches side by side.
    fn locks_row(&mut self, ui: &mut egui::Ui, col: &mut Cut, editor: &EditorIn, column_w: f32) {
        let (metrics, tr) = (self.metrics, self.tr);
        self.caption(
            ui,
            col.top(metrics.px(size::CAPTION_H)),
            &tr.t("fundo-keep-on-draw"),
        );
        let row = col.top(metrics.px(size::CONTROL));
        let width = column_w / 3.0;
        let keys = ["fundo-style", "fundo-tab-colours", "fundo-tab-settings"];
        for (group, key) in keys.into_iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(row.left() + group as f32 * metrics.px(width), row.top()),
                Vec2::new(metrics.px(width), row.height()),
            );
            let label = tr.t(key);
            let mut at = place(ui, cell, ("fundo-lock", group));
            let switched = patmos_kit::switch(
                &mut at,
                metrics,
                ("fundo-lock", group),
                Switch {
                    label: &label,
                    on: editor.locks[group],
                    enabled: true,
                    width,
                },
            );
            self.out.controls.push((Control::BackdropLock(group), cell));
            if switched.intent.is_some() {
                self.out
                    .intents
                    .push(Intent::BackdropLock(group, !editor.locks[group]));
            }
        }
    }

    fn movement_row(
        &mut self,
        ui: &mut egui::Ui,
        row: Rect,
        editor: &EditorIn,
        column_w: f32,
        index: usize,
        scene_control: Control,
    ) {
        let metrics = self.metrics;
        let tr = self.tr;
        let side = metrics.px(ARROW);
        let gap = metrics.space(space::SM);
        let prev = Rect::from_min_size(row.min, Vec2::splat(side));
        let next = Rect::from_min_size(Pos2::new(row.right() - side, row.top()), Vec2::splat(side));
        let select = Rect::from_min_max(
            Pos2::new(prev.right() + gap, row.top()),
            Pos2::new(next.left() - gap, row.bottom()),
        );
        let scene = editor.movements.get(index).copied().unwrap_or(0);
        let last = editor.scenes.len().saturating_sub(1);
        let prev_tip = tr.t("fundo-prev-movement");
        let mut at = place(ui, prev, ("fundo-prev", index));
        let prev_hit = IconButton::new(Icon::CaretLeft, &prev_tip)
            .show(&mut at, metrics, ("fundo-prev", index))
            .intent
            .is_some();
        self.out.controls.push((Control::BackdropPrev, prev));
        if prev_hit {
            let next_scene = if scene == 0 { last } else { scene - 1 };
            self.out.intents.push(Intent::BackdropMovement {
                index,
                scene: next_scene,
            });
        }
        let shown = editor.scenes.get(scene).cloned().unwrap_or_default();
        let mut at = place(ui, select, ("fundo-scene", index));
        let select_w = column_w - 2.0 * ARROW - 2.0 * space::SM;
        let picked = patmos_kit::select(
            &mut at,
            metrics,
            ("fundo-scene", index),
            Select::new(&shown, &editor.scenes)
                .selected(Some(scene))
                .width(Width::Fixed(select_w)),
        );
        self.tip(ui, picked.rect, scene_control);
        self.out.controls.push((scene_control, picked.rect));
        if let Some(SelectIntent::Pick(scene)) = picked.intent {
            self.out
                .intents
                .push(Intent::BackdropMovement { index, scene });
        }
        let next_tip = tr.t("fundo-next-movement");
        let mut at = place(ui, next, ("fundo-next", index));
        let next_hit = IconButton::new(Icon::CaretRight, &next_tip)
            .show(&mut at, metrics, ("fundo-next", index))
            .intent
            .is_some();
        self.out.controls.push((Control::BackdropNext, next));
        if next_hit {
            let next_scene = if scene >= last { 0 } else { scene + 1 };
            self.out.intents.push(Intent::BackdropMovement {
                index,
                scene: next_scene,
            });
        }
    }

    fn bpm_row(&mut self, ui: &mut egui::Ui, row: Rect, editor: &EditorIn) {
        let metrics = self.metrics;
        let tr = self.tr;
        let theme = ui.theme();
        let label = Rect::from_min_size(row.min, Vec2::new(metrics.px(BPM_LABEL_W), row.height()));
        patmos_kit::paint_text(
            ui,
            label,
            &tr.t("fundo-bpm"),
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let bpm = Rect::from_min_size(
            Pos2::new(label.right(), row.top()),
            Vec2::new(metrics.px(BPM_W), row.height()),
        );
        let mut bpm_text = editor.bpm.clone();
        let mut at = place(ui, bpm, "fundo-bpm");
        let bpm_shown = patmos_kit::captioned(&mut at, &tr.t("fundo-bpm"), |at| {
            patmos_kit::text_input(
                at,
                metrics,
                "fundo-bpm",
                TextInput {
                    text: &mut bpm_text,
                    hint: "—",
                    enabled: true,
                    on: false,
                    width: BPM_W,
                    password: false,
                    number: true,
                    focus: false,
                    select_all: false,
                    invalid: false,
                },
            )
        });
        self.tip(ui, label.union(bpm), Control::BackdropBpm);
        self.out.controls.push((Control::BackdropBpm, bpm));
        match bpm_shown.intent {
            Some(TextIntent::Changed) => self.out.intents.push(Intent::BackdropBpm(bpm_text)),
            Some(TextIntent::Committed) => self.out.intents.push(Intent::BackdropBpmCommit),
            None => {}
        }
        let beats_label = Rect::from_min_size(
            Pos2::new(bpm.right() + metrics.space(space::SM), row.top()),
            Vec2::new(metrics.px(BEATS_LABEL_W), row.height()),
        );
        patmos_kit::paint_text(
            ui,
            beats_label,
            &tr.t("fundo-beats"),
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let beats = Rect::from_min_size(
            Pos2::new(beats_label.right(), row.top()),
            Vec2::new(metrics.px(BEATS_W), row.height()),
        );
        let mut beats_text = editor.beats.clone();
        let mut at = place(ui, beats, "fundo-beats");
        let beats_shown = patmos_kit::captioned(&mut at, &tr.t("fundo-beats"), |at| {
            patmos_kit::text_input(
                at,
                metrics,
                "fundo-beats",
                TextInput {
                    text: &mut beats_text,
                    hint: "—",
                    enabled: true,
                    on: false,
                    width: BEATS_W,
                    password: false,
                    number: true,
                    focus: false,
                    select_all: false,
                    invalid: false,
                },
            )
        });
        self.tip(ui, beats_label.union(beats), Control::BackdropBeats);
        self.out.controls.push((Control::BackdropBeats, beats));
        match beats_shown.intent {
            Some(TextIntent::Changed) => self.out.intents.push(Intent::BackdropBeats(beats_text)),
            Some(TextIntent::Committed) => self.out.intents.push(Intent::BackdropBeatsCommit),
            None => {}
        }
        let tap = Rect::from_min_size(
            Pos2::new(row.right() - metrics.px(TAP_W), row.top()),
            Vec2::new(metrics.px(TAP_W), row.height()),
        );
        let tap_label = tr.t("fundo-tap");
        self.button(
            ui,
            tap,
            Control::BackdropTap,
            Button::new(&tap_label).variant(Variant::Secondary),
            TAP_W,
            Intent::BackdropTap,
        );
        self.tip(ui, tap, Control::BackdropTap);
    }

    fn slider(
        &mut self,
        ui: &mut egui::Ui,
        row: Rect,
        control: Control,
        slider: SliderRow<'_>,
        intent: fn(f32) -> Intent,
    ) {
        let mut at = place(ui, row, control);
        let shown = slider_row(&mut at, self.metrics, control, slider);
        self.tip(ui, shown.rect, control);
        self.out.controls.push((control, shown.rect));
        if let Some(SliderRowIntent::Set(value)) = shown.intent {
            self.out.intents.push(intent(value));
        }
    }

    /// One line about what the eye will see, over the whole control.
    fn tip(&self, ui: &mut egui::Ui, rect: Rect, control: Control) {
        let id = match control {
            Control::BackdropMovement(0) | Control::BackdropLayerScene => "fundo-tip-movement",
            Control::BackdropBrightness => "fundo-tip-brightness",
            Control::BackdropSpeed => "fundo-tip-speed",
            Control::BackdropBpm => "fundo-tip-bpm",
            Control::BackdropBeats => "fundo-tip-beats",
            Control::BackdropTap => "fundo-tip-tap",
            Control::BackdropVignette => "fundo-tip-vignette",
            Control::BackdropGrain => "fundo-tip-dither",
            Control::BackdropLayerAmount => "fundo-tip-strength",
            Control::BackdropLayerZoom => "fundo-tip-zoom",
            Control::BackdropLayerSeed => "fundo-tip-variation",
            Control::BackdropLayerHue => "fundo-tip-hue",
            Control::BackdropLayerSat => "fundo-tip-saturation",
            Control::BackdropLayerSpeed => "fundo-tip-layer-speed",
            _ => return,
        };
        ui.interact(
            rect,
            egui::Id::unique(("fundo-tip", control)),
            Sense::hover(),
        )
        .tooltip(self.tr.t(id));
    }

    fn bottom_row(&mut self, ui: &mut egui::Ui, actions: Rect, editor: &EditorIn) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let gap = metrics.space(space::MD);
        let mut hint_left = actions.left();
        if page.modelos.is_none() && editor.tab >= TAB_SETTINGS {
            let export = Rect::from_min_size(
                actions.min,
                Vec2::new(metrics.px(EXPORT_W), actions.height()),
            );
            let label = tr.t("fundo-menu-export");
            self.button(
                ui,
                export,
                Control::BackdropExport,
                Button::new(&label)
                    .variant(Variant::Secondary)
                    .enabled(!matches!(
                        page.export,
                        ExportNote::Running(_) | ExportNote::Unavailable
                    )),
                EXPORT_W,
                Intent::BackdropExport(None),
            );
            hint_left = export.right() + gap;
        }
        let use_rect = Rect::from_min_size(
            Pos2::new(actions.right() - metrics.px(USE_W), actions.top()),
            Vec2::new(metrics.px(USE_W), actions.height()),
        );
        let new_rect = Rect::from_min_size(
            Pos2::new(use_rect.left() - gap - metrics.px(AS_NEW_W), actions.top()),
            Vec2::new(metrics.px(AS_NEW_W), actions.height()),
        );
        // "Salvar" sits left of the others, so they stay put when a look cannot be written over.
        let save_rect = Rect::from_min_size(
            Pos2::new(new_rect.left() - gap - metrics.px(KEEP_W), actions.top()),
            Vec2::new(metrics.px(KEEP_W), actions.height()),
        );
        let label = tr.t(if editor.can_overwrite {
            "fundo-save-new"
        } else {
            "fundo-save-later"
        });
        self.button(
            ui,
            new_rect,
            Control::BackdropSaveNew,
            Button::new(&label).variant(Variant::Secondary),
            AS_NEW_W,
            Intent::BackdropSaveNew,
        );
        if editor.can_overwrite {
            let label = tr.t("fundo-save");
            self.button(
                ui,
                save_rect,
                Control::BackdropSave,
                Button::new(&label).variant(Variant::Secondary),
                KEEP_W,
                Intent::BackdropSave,
            );
        }
        let label = tr.t("fundo-use-screen");
        self.button(
            ui,
            use_rect,
            Control::BackdropEditorUse,
            Button::new(&label).variant(Variant::Default),
            USE_W,
            Intent::BackdropEditorUse,
        );
        let hint = Rect::from_min_max(
            Pos2::new(hint_left, actions.top()),
            Pos2::new(save_rect.left() - gap, actions.bottom()),
        );
        let text = tr.t(if editor.live {
            "fundo-foot-live"
        } else {
            "fundo-foot"
        });
        // A few letters and dots say nothing: in a narrow window the hint stays out.
        if hint.width() < metrics.px(HINT_MIN_W) {
            return;
        }
        let font = metrics.font(TextRole::Small);
        let shown = patmos_kit::ellipsize(ui, &text, font.clone(), hint.width());
        patmos_kit::paint_text(
            ui,
            hint,
            &shown,
            font,
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
    }

    // -----------------------------------------------------------------------------------------
    // Export options

    fn export_card(&mut self, ui: &mut egui::Ui, body: Rect) {
        let Some(card_in) = &self.page.export_card else {
            return;
        };
        let (metrics, tr) = (self.metrics, self.tr);
        let card = Rect::from_center_size(
            body.center(),
            Vec2::new(metrics.px(EXPORT_CARD_W), metrics.px(EXPORT_CARD_H)),
        );
        let sizes = [
            tr.t("plugins-export-full-hd"),
            tr.t("plugins-export-4k"),
            tr.t("plugins-export-hd"),
            tr.t("plugins-export-wide"),
            tr.t("plugins-export-portrait"),
            tr.t("plugins-export-projector"),
        ];
        let rates = ["24".to_owned(), "30".to_owned(), "60".to_owned()];
        let formats = ["H.264".to_owned(), "ProRes".to_owned()];
        let size = card_in.size;
        let fps = card_in.fps;
        let format = card_in.format;
        let projector = card_in.projector;
        Card::new().show(ui, metrics, card, "export", |ui, inner| {
            let mut cut = Cut::new(inner);
            self.caption(
                ui,
                cut.top(metrics.px(size::CAPTION_H)),
                &tr.t("plugins-export-card"),
            );
            let _ = cut.top(metrics.space(space::SM));
            self.export_sizes(ui, &mut cut, &sizes, size, projector);
            self.export_choice(
                ui,
                &mut cut,
                ExportChoice {
                    label: &tr.t("plugins-export-fps"),
                    options: &rates,
                    selected: fps,
                    control: Control::BackdropExportFps,
                    intent: Intent::BackdropExportFps,
                },
            );
            self.export_choice(
                ui,
                &mut cut,
                ExportChoice {
                    label: &tr.t("plugins-export-format"),
                    options: &formats,
                    selected: format,
                    control: Control::BackdropExportFormat,
                    intent: Intent::BackdropExportFormat,
                },
            );
            let actions = cut.bottom(metrics.px(size::CONTROL));
            let cancel =
                Rect::from_min_size(actions.min, Vec2::new(metrics.px(KEEP_W), actions.height()));
            let go = Rect::from_min_size(
                Pos2::new(actions.right() - metrics.px(EXPORT_W), actions.top()),
                Vec2::new(metrics.px(EXPORT_W), actions.height()),
            );
            let cancel_label = tr.t("fundo-cancel");
            self.button(
                ui,
                cancel,
                Control::BackdropExportCancel,
                Button::new(&cancel_label).variant(Variant::Secondary),
                KEEP_W,
                Intent::BackdropExportCancel,
            );
            let go_label = tr.t("plugins-export-go");
            self.button(
                ui,
                go,
                Control::BackdropExportGo,
                Button::new(&go_label).variant(Variant::Default),
                EXPORT_W,
                Intent::BackdropExportGo,
            );
        });
    }

    fn export_choice(&mut self, ui: &mut egui::Ui, cut: &mut Cut, choice: ExportChoice<'_>) {
        let metrics = self.metrics;
        self.caption(ui, cut.top(metrics.px(size::CAPTION_H)), choice.label);
        let row = cut.top(metrics.px(size::CONTROL));
        let labels: Vec<&str> = choice.options.iter().map(String::as_str).collect();
        let mut at = place(ui, row, choice.control);
        let picked = patmos_kit::segmented(
            &mut at,
            metrics,
            choice.control,
            Segmented {
                labels: &labels,
                selected: choice.selected,
                enabled: true,
                width: EXPORT_CARD_W - 2.0 * space::LG,
            },
        );
        self.out.controls.push((choice.control, row));
        if let Some(SegmentIntent::Select(index)) = picked.intent {
            self.out.intents.push((choice.intent)(index));
        }
        let _ = cut.top(metrics.space(space::SM));
    }

    fn export_sizes(
        &mut self,
        ui: &mut egui::Ui,
        cut: &mut Cut,
        options: &[String],
        selected: usize,
        projector: bool,
    ) {
        let (metrics, tr) = (self.metrics, self.tr);
        self.caption(
            ui,
            cut.top(metrics.px(size::CAPTION_H)),
            &tr.t("plugins-export-size"),
        );
        let row = cut.top(metrics.px(size::CONTROL) * 2.0);
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let item_enabled = [true, true, true, true, true, projector];
        let mut at = place(ui, row, Control::BackdropExportSize);
        let picked = choice_grid(
            &mut at,
            metrics,
            Control::BackdropExportSize,
            ChoiceGrid {
                labels: &labels,
                selected: Some(selected),
                columns: 3,
                enabled: true,
                item_enabled: &item_enabled,
                width: EXPORT_CARD_W - 2.0 * space::LG,
            },
        );
        self.out.controls.push((Control::BackdropExportSize, row));
        if let Some(ChoiceIntent::Choose(index)) = picked.intent {
            self.out.intents.push(Intent::BackdropExportSize(index));
        }
        let _ = cut.top(metrics.space(space::SM));
    }

    // -----------------------------------------------------------------------------------------
    // "Outra…" and "Apagar"

    fn dialogs(&mut self, ui: &mut egui::Ui) {
        let (metrics, tr, page) = (self.metrics, self.tr, self.page);
        let ctx = ui.ctx().clone();
        if let Some(other) = &page.other {
            let mut text = other.text.clone();
            let title = tr.t("fundo-other-title");
            let label = tr.t(match other.slot {
                Slot::Field => "fundo-field",
                Slot::Light => "fundo-light",
                Slot::Light2 => "fundo-light2",
                Slot::Light3 => "fundo-light3",
            });
            let ok = tr.t("fundo-other-ok");
            let cancel = tr.t("fundo-cancel");
            let error = tr.t("fundo-other-error");
            let response = patmos_kit::prompt(
                &ctx,
                metrics,
                "fundo-other",
                &mut text,
                Prompt {
                    title: &title,
                    label: &label,
                    hint: "#8a4dff",
                    confirm_label: &ok,
                    cancel_label: &cancel,
                    error: (!other.valid).then_some(error.as_str()),
                },
            );
            if text != other.text {
                self.out.intents.push(Intent::BackdropOtherText(text));
            }
            match response.intent {
                Some(ConfirmIntent::Confirm) => {
                    self.out.intents.push(Intent::BackdropOtherAnswer(true))
                }
                Some(ConfirmIntent::Cancel) => {
                    self.out.intents.push(Intent::BackdropOtherAnswer(false))
                }
                None => {}
            }
        }
        if let Some((_, name, worn)) = &page.delete {
            let title = tr.t("fundo-delete-title");
            let key = if *worn {
                "fundo-delete-used"
            } else {
                "fundo-delete-body"
            };
            let body = tr.t_args(key, &[("name", name.clone())]);
            let yes = tr.t("fundo-menu-delete");
            let no = tr.t("fundo-cancel");
            let response = patmos_kit::confirm(
                &ctx,
                metrics,
                "fundo-delete",
                Confirm {
                    title: &title,
                    body: &body,
                    confirm_label: &yes,
                    cancel_label: &no,
                    danger: true,
                },
            );
            self.out
                .controls
                .push((Control::BackdropDeleteYes, response.confirm));
            match response.intent {
                Some(ConfirmIntent::Confirm) => {
                    self.out.intents.push(Intent::BackdropDeleteAnswer(true))
                }
                Some(ConfirmIntent::Cancel) => {
                    self.out.intents.push(Intent::BackdropDeleteAnswer(false))
                }
                None => {}
            }
        }
    }
}

/// A tile's or a preview's picture, with rounded corners where it can have them.
/// White words on a black badge, over a picture or a colour.
fn badge(ui: &egui::Ui, metrics: Metrics, within: Rect, text: &str, align: Align2) {
    let font = metrics.font(TextRole::Small);
    let pad = Vec2::new(metrics.space(space::SM), metrics.space(space::XXS));
    let inset = metrics.space(space::SM);
    let room = (within.width() - 2.0 * (inset + pad.x)).max(0.0);
    let shown = patmos_kit::ellipsize(ui, text, font.clone(), room);
    let galley = ui
        .painter()
        .layout_no_wrap(shown.to_string(), font, Color32::WHITE);
    let area = within.shrink(inset.min(within.height() * 0.1));
    let at = align.align_size_within_rect(galley.size() + 2.0 * pad, area);
    ui.painter().rect_filled(
        at,
        CornerRadius::same(metrics.radius(radius::SM)),
        Color32::BLACK,
    );
    ui.painter().galley(at.min + pad, galley, Color32::WHITE);
}

/// Four colours side by side.
fn paint_stripes(ui: &egui::Ui, rect: Rect, metrics: Metrics, colours: &[Color32; 4]) {
    let corner = metrics.radius(radius::SM);
    let width = rect.width() / 4.0;
    for (index, colour) in colours.iter().enumerate() {
        let stripe = Rect::from_min_size(
            Pos2::new(rect.left() + index as f32 * width, rect.top()),
            Vec2::new(width, rect.height()),
        );
        let mut round = CornerRadius::ZERO;
        if index == 0 {
            (round.nw, round.sw) = (corner, corner);
        } else if index == 3 {
            (round.ne, round.se) = (corner, corner);
        }
        ui.painter().rect_filled(stripe, round, *colour);
    }
}

/// The ring of the chosen, hovered or focused tile. Painted inside: nothing moves.
fn ring(ui: &egui::Ui, metrics: Metrics, rect: Rect, on: bool, hit: &egui::Response) {
    let theme = ui.theme();
    let stroke = if on {
        Stroke::new(metrics.px(CHOSEN_STROKE), theme.accent.base)
    } else if hit.has_focus() {
        Stroke::new(metrics.px(size::FOCUS_RING), theme.border.focus)
    } else if hit.hovered() {
        Stroke::new(1.0, theme.border.control)
    } else {
        return;
    };
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(metrics.radius(radius::SM)),
        stroke,
        StrokeKind::Inside,
    );
}

pub(crate) fn paint_picture(ui: &egui::Ui, rect: Rect, metrics: Metrics, picture: &Picture) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    match picture {
        Picture::Still(texture) => {
            egui::Image::new(texture)
                .corner_radius(corner)
                .paint_at(ui, rect);
        }
        Picture::Stand { field, light } => paint_stand(ui, rect, corner, *field, *light),
        Picture::Moving {
            recipe,
            started,
            at,
        } => crate::backdrop::paint_preview(ui.painter(), rect, recipe, *started, *at),
    }
}

/// A look's two colours: the field, with its light rising from the bottom.
fn paint_stand(ui: &egui::Ui, rect: Rect, corner: CornerRadius, field: Color32, light: Color32) {
    ui.painter().rect_filled(rect, corner, field);
    let inset = f32::from(corner.sw);
    let glow = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + rect.height() * 0.35),
        rect.max - Vec2::new(0.0, inset),
    );
    let clear = patmos_kit::color_from_rgba([light.r(), light.g(), light.b(), 0]);
    let lit = patmos_kit::color_from_rgba([light.r(), light.g(), light.b(), 150]);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(glow.left_top(), clear);
    mesh.colored_vertex(glow.right_top(), clear);
    mesh.colored_vertex(glow.right_bottom(), lit);
    mesh.colored_vertex(glow.left_bottom(), lit);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// The stand-in colours of a recipe: its field and its first light.
pub(crate) fn stand_of(recipe: &patmos_backdrop::Recipe) -> Picture {
    Picture::Stand {
        field: hex_color(&recipe.colors[0]),
        light: hex_color(&recipe.colors[1]),
    }
}

fn percent(value: f32) -> String {
    let n = (value.clamp(0.0, 1.0) * 100.0).round() as i32;
    format!("{n} %")
}

fn zoom_text(zoom: f32) -> String {
    format!("{} %", (zoom * 100.0).round() as i32)
}

fn sat_text(sat: f32) -> String {
    format!("{} %", (sat * 100.0).round() as i32)
}

fn hue_text(hue: f32) -> String {
    format!("{} °", hue.round() as i32)
}

fn seed_text(seed: f32, en: bool) -> String {
    if (seed - seed.round()).abs() < 0.05 {
        format!("{}", seed.round() as i32)
    } else if en {
        format!("{seed:.1}")
    } else {
        format!("{seed:.1}").replace('.', ",")
    }
}

fn seconds_text(seconds: f32) -> String {
    if (seconds - seconds.round()).abs() < 0.05 {
        format!("{} s", seconds.round() as i32)
    } else {
        format!("{seconds:.1} s")
    }
}

fn grain_text(grain: f32, en: bool) -> String {
    if (grain - grain.round()).abs() < 0.05 {
        format!("{}", grain.round() as i32)
    } else if en {
        format!("{grain:.1}")
    } else {
        format!("{grain:.1}").replace('.', ",")
    }
}

pub(crate) fn hex_color(hex: &str) -> Color32 {
    let hex = hex.trim().trim_start_matches('#');
    let byte = |at: usize| {
        hex.get(at..at + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .unwrap_or(0)
    };
    patmos_kit::color_from_rgba([byte(0), byte(2), byte(4), 255])
}
