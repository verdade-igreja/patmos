//! Part 14 draft: the fundo animado editor, drawn from a fixture for the design screen
//! `fundo-editor`. It paints one still frame and pushes no intents.
//!
//! What changes from today's editor (`fundo.rs` `editor`):
//! - A large preview on the left, in the projector's shape, with a switch for sample lyrics.
//! - Three tabs on the right: Básico, Cores, Camadas. A volunteer can stay on the first.
//! - Modelos… opens the ready looks as pictures, with search. Sortear makes a random look,
//!   with three locks.
//! - Typed BPM and beats per cycle sit with speed. "Tap = 1" restarts the preview only.
//! - Export opens size, frame rate and format.
//! - The bottom row stays: Exportar vídeo…, Salvar como novo, Salvar, Usar agora.
//!
//! The pictures are gradient stand-ins. The app paints the real backdrop in the same rectangles.
//! The words live here until the build tickets turn them into catalog keys.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Card, Cut, Field, Icon, IconButton, Metrics, Segmented, Select, Slider, Switch,
    TextInput, TextRole, ThemeExt, Variant, Width, place, scroll_y, size, space,
};

use super::fundo::hex_color;

/// The right column of tabs and controls.
pub(crate) const COL_W: f32 = 420.0;
/// Label of a slider row.
pub(crate) const LABEL_W: f32 = 96.0;
/// Room for a slider's value ("180 °", "120 %").
pub(crate) const VALUE_W: f32 = 52.0;
/// Previous / next beside the movement select.
pub(crate) const ARROW: f32 = size::CONTROL;
/// One colour scheme row: four chips and a name. CONTROL_SM so Cores fits at 1280×680.
pub(crate) const SCHEME_H: f32 = size::CONTROL_SM;
/// A scheme's colour chip.
pub(crate) const CHIP: f32 = 12.0;
/// Search in Modelos.
pub(crate) const SEARCH_W: f32 = 280.0;
/// Name row under a modelo tile.
pub(crate) const TILE_NAME_H: f32 = 28.0;
/// A modelo tile is at least this wide, so the name stays readable.
/// At 1280×680 this keeps four columns; six would ellipsize the pt-BR names.
pub(crate) const TILE_MIN_W: f32 = 240.0;
/// The colour picker card.
pub(crate) const PICKER_W: f32 = 248.0;
pub(crate) const PICKER_H: f32 = 292.0;
/// Hue strip and shade square inside the picker.
pub(crate) const HUE_H: f32 = 16.0;
pub(crate) const SHADE: f32 = 160.0;
/// The export card.
pub(crate) const EXPORT_CARD_W: f32 = 400.0;
pub(crate) const EXPORT_CARD_H: f32 = 268.0;
/// BPM and beats fields.
pub(crate) const BPM_W: f32 = 64.0;
pub(crate) const BEATS_W: f32 = 56.0;
/// "Tap = 1".
pub(crate) const TAP_W: f32 = 96.0;
/// Modelos… and Sortear.
pub(crate) const MODELOS_W: f32 = 128.0;
pub(crate) const SORTEAR_W: f32 = 112.0;
/// Sample-lyrics switch.
pub(crate) const LYRICS_W: f32 = 220.0;
/// Bottom-row buttons, as today.
pub(crate) const EXPORT_W: f32 = 180.0;
pub(crate) const AS_NEW_W: f32 = 168.0;
pub(crate) const KEEP_W: f32 = 120.0;
pub(crate) const USE_W: f32 = 160.0;
/// Caption under the preview.
pub(crate) const CAPTION_H: f32 = 22.0;
/// Live outline, as on Programa.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// The ring that marks the chosen shade on the picker.
pub(crate) const MARK_R: f32 = 5.0;

/// Which tab or overlay the fixture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tab {
    Basico,
    Cores,
    Camadas,
}

/// The words the draft paints.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Labels<'a> {
    pub title: &'a str,
    pub close: &'a str,
    pub tab_basic: &'a str,
    pub tab_colours: &'a str,
    pub tab_layers: &'a str,
    pub modelos: &'a str,
    pub sortear: &'a str,
    pub lock_move: &'a str,
    pub lock_colours: &'a str,
    pub lock_settings: &'a str,
    pub movement: &'a str,
    pub prev: &'a str,
    pub next: &'a str,
    pub brightness: &'a str,
    pub speed: &'a str,
    pub bpm: &'a str,
    pub beats: &'a str,
    pub tap: &'a str,
    pub vignette: &'a str,
    pub dither: &'a str,
    pub name: &'a str,
    pub schemes: &'a str,
    pub field: &'a str,
    pub light: &'a str,
    pub light2: &'a str,
    pub light3: &'a str,
    pub other: &'a str,
    pub strength: &'a str,
    pub zoom: &'a str,
    pub variation: &'a str,
    pub hue: &'a str,
    pub saturation: &'a str,
    pub layer_speed: &'a str,
    pub add: &'a str,
    pub remove: &'a str,
    pub lyrics: &'a str,
    pub caption_live: &'a str,
    pub search: &'a str,
    pub keep_colours: &'a str,
    pub picker_title: &'a str,
    pub hex: &'a str,
    pub export_title: &'a str,
    pub export_size: &'a str,
    pub export_fps: &'a str,
    pub export_format: &'a str,
    pub export_go: &'a str,
    pub cancel: &'a str,
    pub save: &'a str,
    pub save_new: &'a str,
    pub export: &'a str,
    pub use_now: &'a str,
    pub sample: &'a str,
}

/// One ready look in Modelos.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Modelo<'a> {
    pub name: &'a str,
    pub field: Color32,
    pub light: Color32,
}

/// One colour scheme: four colours and a name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scheme<'a> {
    pub name: &'a str,
    pub colors: [Color32; 4],
}

/// One movement on Camadas.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Movement<'a> {
    pub scene: &'a str,
}

/// Everything the draft paints.
pub(crate) struct Draft<'a> {
    pub tab: Tab,
    pub modelos: bool,
    pub picker: bool,
    pub export: bool,
    pub lyrics: bool,
    pub can_overwrite: bool,
    pub field: Color32,
    pub light: Color32,
    pub scenes: &'a [String],
    pub scene: usize,
    pub brightness: f32,
    pub speed: f32,
    pub speed_text: &'a str,
    pub bpm: &'a str,
    pub beats: &'a str,
    pub vignette: f32,
    pub dither: f32,
    pub dither_text: &'a str,
    pub name: &'a str,
    pub schemes: &'a [Scheme<'a>],
    pub scheme: Option<usize>,
    pub fields: &'a [Color32],
    pub field_names: &'a [&'a str],
    pub field_pick: Option<usize>,
    pub lights: &'a [Color32],
    pub light_names: &'a [&'a str],
    pub light_picks: [Option<usize>; 3],
    pub movements: &'a [Movement<'a>],
    pub chosen_movement: usize,
    pub amount: f32,
    pub zoom: f32,
    pub zoom_text: &'a str,
    pub seed: f32,
    pub seed_text: &'a str,
    pub hue: f32,
    pub hue_text: &'a str,
    pub sat: f32,
    pub sat_text: &'a str,
    pub layer_speed: f32,
    pub layer_speed_text: &'a str,
    pub looks: &'a [Modelo<'a>],
    pub search: &'a str,
    pub keep_colours: bool,
    pub lock_move: bool,
    pub lock_colours: bool,
    pub lock_settings: bool,
    pub picker_hex: &'a str,
    pub picker_hue: f32,
    pub picker_sat: f32,
    pub picker_val: f32,
    pub export_size: usize,
    pub export_fps: usize,
    pub export_format: usize,
    pub sizes: &'a [&'a str],
    pub rates: &'a [&'a str],
    pub formats: &'a [&'a str],
}

/// Draws the editor into a sheet body.
pub(crate) fn show(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    rect: Rect,
) {
    let mut cut = Cut::new(rect);
    let actions = cut.bottom(metrics.px(size::CONTROL));
    let _ = cut.bottom(metrics.space(space::LG));
    let body = cut.rest();
    if draft.modelos {
        modelos(ui, metrics, labels, draft, body);
    } else {
        editor_body(ui, metrics, labels, draft, body);
    }
    bottom(ui, metrics, labels, draft, actions);
    if draft.picker {
        picker(ui, metrics, labels, draft, body);
    }
    if draft.export {
        export_card(ui, metrics, labels, draft, body);
    }
}

fn editor_body(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    body: Rect,
) {
    let right_w = metrics.px(COL_W);
    let gap = metrics.space(space::XXL);
    let left = Rect::from_min_max(
        body.min,
        Pos2::new(body.right() - right_w - gap, body.bottom()),
    );
    let right = Rect::from_min_max(Pos2::new(body.right() - right_w, body.top()), body.max);
    preview(ui, metrics, labels, draft, left);
    column(ui, metrics, labels, draft, right);
}

fn preview(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, left: Rect) {
    let theme = ui.theme();
    let mut cut = Cut::new(left);
    let caption = cut.bottom(metrics.px(CAPTION_H));
    let lyrics_row = cut.bottom(metrics.px(size::CONTROL));
    let _ = cut.bottom(metrics.space(space::SM));
    let room = cut.rest();
    // Reserved area: the picture is fitted inside it, so another shape never moves the controls.
    let preview_w = room.width().min(room.height() * 16.0 / 9.0).max(0.0);
    let preview_h = preview_w * 9.0 / 16.0;
    let preview = Rect::from_center_size(room.center(), Vec2::new(preview_w, preview_h));
    paint_stand(ui, preview, metrics, draft.field, draft.light);
    ui.painter().rect_stroke(
        preview,
        CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
        Stroke::new(1.0, theme.border.subtle),
        StrokeKind::Inside,
    );
    if draft.lyrics {
        let text_rect = preview.shrink(metrics.space(space::XL));
        patmos_kit::paint_text(
            ui,
            text_rect,
            labels.sample,
            metrics.font(TextRole::Title),
            theme.text.primary,
            Align2::CENTER_CENTER,
        );
    }
    let mut at = place(ui, lyrics_row, "lyrics");
    Switch {
        label: labels.lyrics,
        on: draft.lyrics,
        enabled: true,
        width: LYRICS_W,
    }
    .show_in(&mut at, metrics);
    patmos_kit::paint_text(
        ui,
        caption,
        labels.caption_live,
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
}

trait SwitchShow {
    fn show_in(self, ui: &mut egui::Ui, metrics: Metrics);
}

impl SwitchShow for Switch<'_> {
    fn show_in(self, ui: &mut egui::Ui, metrics: Metrics) {
        let _ = patmos_kit::switch(ui, metrics, "lyrics-switch", self);
    }
}

fn column(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, right: Rect) {
    let mut cut = Cut::new(right);
    let tabs = cut.top(metrics.px(size::CONTROL));
    let _ = cut.top(metrics.space(space::MD));
    let tools = cut.top(metrics.px(size::CONTROL));
    let _ = cut.top(metrics.space(space::LG));
    let tab_labels = [labels.tab_basic, labels.tab_colours, labels.tab_layers];
    let selected = match draft.tab {
        Tab::Basico => 0,
        Tab::Cores => 1,
        Tab::Camadas => 2,
    };
    let mut at = place(ui, tabs, "tabs");
    let _ = patmos_kit::segmented(
        &mut at,
        metrics,
        "tabs",
        Segmented {
            labels: &tab_labels,
            selected,
            enabled: true,
            width: COL_W,
        },
    );
    tools_row(ui, metrics, labels, draft, tools);
    match draft.tab {
        Tab::Basico => basico(ui, metrics, labels, draft, cut.rest()),
        Tab::Cores => cores(ui, metrics, labels, draft, cut.rest()),
        Tab::Camadas => camadas(ui, metrics, labels, draft, cut.rest()),
    }
}

fn tools_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    row: Rect,
) {
    let gap = metrics.space(space::SM);
    let modelos = Rect::from_min_size(row.min, Vec2::new(metrics.px(MODELOS_W), row.height()));
    let sortear = Rect::from_min_size(
        Pos2::new(modelos.right() + gap, row.top()),
        Vec2::new(metrics.px(SORTEAR_W), row.height()),
    );
    button(
        ui,
        metrics,
        DrawButton {
            rect: modelos,
            label: labels.modelos,
            variant: Variant::Outline,
            width: MODELOS_W,
            enabled: true,
        },
        "modelos",
    );
    let all_locked = draft.lock_move && draft.lock_colours && draft.lock_settings;
    button(
        ui,
        metrics,
        DrawButton {
            rect: sortear,
            label: labels.sortear,
            variant: Variant::Outline,
            width: SORTEAR_W,
            enabled: !all_locked,
        },
        "sortear",
    );
    let lock_w = metrics.px(size::CONTROL);
    let mut x = row.right() - 3.0 * lock_w - 2.0 * gap;
    for (on, tip, id) in [
        (draft.lock_move, labels.lock_move, "lock-move"),
        (draft.lock_colours, labels.lock_colours, "lock-colours"),
        (draft.lock_settings, labels.lock_settings, "lock-settings"),
    ] {
        let cell = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::splat(lock_w));
        let mut at = place(ui, cell, id);
        let icon = if on { Icon::Lock } else { Icon::LockOpen };
        let _ = IconButton::new(icon, tip)
            .variant(Variant::Ghost)
            .on(on)
            .show(&mut at, metrics, id);
        x += lock_w + gap;
    }
}

fn basico(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, rect: Rect) {
    let mut cut = Cut::new(rect);
    caption(
        ui,
        metrics,
        cut.top(metrics.px(size::CAPTION_H)),
        labels.movement,
    );
    movement_row(
        ui,
        metrics,
        labels,
        draft,
        cut.top(metrics.px(size::CONTROL)),
        COL_W,
    );
    let _ = cut.top(metrics.space(space::MD));
    let brightness = percent(draft.brightness);
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.brightness,
            value: draft.brightness,
            text: &brightness,
            salt: "brightness",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.speed,
            value: draft.speed,
            text: draft.speed_text,
            salt: "speed",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    bpm_row(
        ui,
        metrics,
        labels,
        draft,
        cut.top(metrics.px(size::CONTROL)),
    );
    let _ = cut.top(metrics.space(space::MD));
    let vignette = percent(draft.vignette);
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.vignette,
            value: draft.vignette,
            text: &vignette,
            salt: "vignette",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.dither,
            value: draft.dither,
            text: draft.dither_text,
            salt: "dither",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::MD));
    name_field(
        ui,
        metrics,
        labels,
        draft,
        cut.top(metrics.px(size::CAPTION_H + size::CONTROL)),
    );
}

fn movement_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    row: Rect,
    width: f32,
) {
    let side = metrics.px(ARROW);
    let gap = metrics.space(space::SM);
    let prev = Rect::from_min_size(row.min, Vec2::splat(side));
    let next = Rect::from_min_size(Pos2::new(row.right() - side, row.top()), Vec2::splat(side));
    let select = Rect::from_min_max(
        Pos2::new(prev.right() + gap, row.top()),
        Pos2::new(next.left() - gap, row.bottom()),
    );
    let mut at = place(ui, prev, "prev");
    let _ = IconButton::new(Icon::CaretLeft, labels.prev).show(&mut at, metrics, "prev");
    let shown = draft
        .scenes
        .get(draft.scene)
        .map(String::as_str)
        .unwrap_or("");
    let mut at = place(ui, select, "scene");
    let select_w = width - 2.0 * ARROW - 2.0 * space::SM;
    let _ = patmos_kit::select(
        &mut at,
        metrics,
        "scene",
        Select::new(shown, draft.scenes)
            .selected(Some(draft.scene))
            .width(Width::Fixed(select_w)),
    );
    let mut at = place(ui, next, "next");
    let _ = IconButton::new(Icon::CaretRight, labels.next).show(&mut at, metrics, "next");
}

fn bpm_row(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, row: Rect) {
    let theme = ui.theme();
    let label = Rect::from_min_size(row.min, Vec2::new(metrics.px(LABEL_W), row.height()));
    patmos_kit::paint_text(
        ui,
        label,
        labels.bpm,
        metrics.font(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let bpm = Rect::from_min_size(
        Pos2::new(label.right(), row.top()),
        Vec2::new(metrics.px(BPM_W), row.height()),
    );
    let mut bpm_text = draft.bpm.to_owned();
    let mut at = place(ui, bpm, "bpm");
    let _ = patmos_kit::text_input(
        &mut at,
        metrics,
        "bpm",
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
    );
    let beats_label = Rect::from_min_size(
        Pos2::new(bpm.right() + metrics.space(space::SM), row.top()),
        Vec2::new(metrics.px(LABEL_W), row.height()),
    );
    patmos_kit::paint_text(
        ui,
        beats_label,
        labels.beats,
        metrics.font(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let beats = Rect::from_min_size(
        Pos2::new(beats_label.right(), row.top()),
        Vec2::new(metrics.px(BEATS_W), row.height()),
    );
    let mut beats_text = draft.beats.to_owned();
    let mut at = place(ui, beats, "beats");
    let _ = patmos_kit::text_input(
        &mut at,
        metrics,
        "beats",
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
    );
    let tap = Rect::from_min_size(
        Pos2::new(row.right() - metrics.px(TAP_W), row.top()),
        Vec2::new(metrics.px(TAP_W), row.height()),
    );
    button(
        ui,
        metrics,
        DrawButton {
            rect: tap,
            label: labels.tap,
            variant: Variant::Secondary,
            width: TAP_W,
            enabled: true,
        },
        "tap",
    );
}

fn cores(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, rect: Rect) {
    let mut cut = Cut::new(rect);
    caption(
        ui,
        metrics,
        cut.top(metrics.px(size::CAPTION_H)),
        labels.schemes,
    );
    let cols = 2;
    let gap = metrics.space(space::SM);
    let cell_w = (metrics.px(COL_W) - gap) / cols as f32;
    for (index, scheme) in draft.schemes.iter().enumerate() {
        if index % cols == 0 {
            let row = cut.top(metrics.px(SCHEME_H));
            for col in 0..cols {
                let Some(scheme) = draft.schemes.get(index + col) else {
                    break;
                };
                let cell = Rect::from_min_size(
                    Pos2::new(row.left() + col as f32 * (cell_w + gap), row.top()),
                    Vec2::new(cell_w, row.height()),
                );
                scheme_cell(
                    ui,
                    metrics,
                    cell,
                    scheme,
                    draft.scheme == Some(index + col),
                    index + col,
                );
            }
        }
        let _ = scheme;
    }
    let _ = cut.top(metrics.space(space::XXS));
    colour_row(
        ui,
        metrics,
        &mut cut,
        ColourRow {
            label: labels.field,
            colors: draft.fields,
            names: draft.field_names,
            chosen: draft.field_pick,
            other: labels.other,
            salt: "field",
        },
    );
    colour_row(
        ui,
        metrics,
        &mut cut,
        ColourRow {
            label: labels.light,
            colors: draft.lights,
            names: draft.light_names,
            chosen: draft.light_picks[0],
            other: labels.other,
            salt: "light1",
        },
    );
    colour_row(
        ui,
        metrics,
        &mut cut,
        ColourRow {
            label: labels.light2,
            colors: draft.lights,
            names: draft.light_names,
            chosen: draft.light_picks[1],
            other: labels.other,
            salt: "light2",
        },
    );
    colour_row(
        ui,
        metrics,
        &mut cut,
        ColourRow {
            label: labels.light3,
            colors: draft.lights,
            names: draft.light_names,
            chosen: draft.light_picks[2],
            other: labels.other,
            salt: "light3",
        },
    );
}

fn scheme_cell(
    ui: &mut egui::Ui,
    metrics: Metrics,
    cell: Rect,
    scheme: &Scheme<'_>,
    on: bool,
    index: usize,
) {
    let theme = ui.theme();
    let fill = if on {
        theme.accent.wash
    } else {
        theme.surface.control
    };
    ui.painter().rect(
        cell,
        CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
        fill,
        Stroke::new(
            1.0,
            if on {
                theme.accent.base
            } else {
                theme.border.control
            },
        ),
        StrokeKind::Inside,
    );
    let chip = metrics.px(CHIP);
    let mut x = cell.left() + metrics.space(space::SM);
    let y = cell.center().y - chip * 0.5;
    for color in scheme.colors {
        let chip_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(chip));
        ui.painter().rect_filled(
            chip_rect,
            CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
            color,
        );
        x += chip + metrics.space(space::XXS);
    }
    let name = Rect::from_min_max(
        Pos2::new(x + metrics.space(space::XS), cell.top()),
        Pos2::new(cell.right() - metrics.space(space::XS), cell.bottom()),
    );
    let shown = patmos_kit::ellipsize(ui, scheme.name, metrics.font(TextRole::Small), name.width());
    patmos_kit::paint_text(
        ui,
        name,
        &shown,
        metrics.font(TextRole::Small),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let _ = index;
}

struct ColourRow<'a> {
    label: &'a str,
    colors: &'a [Color32],
    names: &'a [&'a str],
    chosen: Option<usize>,
    other: &'a str,
    salt: &'a str,
}

fn colour_row(ui: &mut egui::Ui, metrics: Metrics, cut: &mut Cut, row_in: ColourRow<'_>) {
    caption(
        ui,
        metrics,
        cut.top(metrics.px(size::CAPTION_H)),
        row_in.label,
    );
    let row = cut.top(metrics.px(patmos_kit::SWATCH));
    let mut at = place(ui, row, row_in.salt);
    let _ = patmos_kit::swatches(
        &mut at,
        metrics,
        row_in.salt,
        patmos_kit::Swatches {
            colors: row_in.colors,
            chosen: row_in.chosen,
            names: row_in.names,
            other_label: row_in.other,
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::XXS));
}

fn camadas(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, rect: Rect) {
    let mut cut = Cut::new(rect);
    for (index, movement) in draft.movements.iter().enumerate() {
        let row = cut.top(metrics.px(size::CONTROL));
        let _ = cut.top(metrics.space(space::XS));
        let remove_w = metrics.px(size::CONTROL);
        let gap = metrics.space(space::SM);
        let pick = Rect::from_min_max(
            row.min,
            Pos2::new(
                if index == 0 {
                    row.right()
                } else {
                    row.right() - remove_w - gap
                },
                row.bottom(),
            ),
        );
        let on = draft.chosen_movement == index;
        button(
            ui,
            metrics,
            DrawButton {
                rect: pick,
                label: movement.scene,
                variant: if on {
                    Variant::Default
                } else {
                    Variant::Secondary
                },
                width: pick.width() / metrics.scale,
                enabled: true,
            },
            ("layer", index),
        );
        if index > 0 {
            let remove = Rect::from_min_size(
                Pos2::new(row.right() - remove_w, row.top()),
                Vec2::splat(remove_w),
            );
            let mut at = place(ui, remove, ("remove", index));
            let _ = IconButton::new(Icon::Trash, labels.remove)
                .variant(Variant::Ghost)
                .show(&mut at, metrics, ("remove", index));
        }
    }
    // Reserve the unused movement slots so adding one does not move the sliders.
    for _ in draft.movements.len()..patmos_backdrop::MAX_MOVEMENTS {
        let _ = cut.top(metrics.px(size::CONTROL));
        let _ = cut.top(metrics.space(space::XS));
    }
    let add = cut.top(metrics.px(size::CONTROL));
    let room = draft.movements.len() < patmos_backdrop::MAX_MOVEMENTS;
    button(
        ui,
        metrics,
        DrawButton {
            rect: add,
            label: labels.add,
            variant: Variant::Outline,
            width: COL_W,
            enabled: room,
        },
        "add",
    );
    let _ = cut.top(metrics.space(space::LG));
    let base = draft.chosen_movement == 0;
    let amount = percent(draft.amount);
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.strength,
            value: draft.amount,
            text: &amount,
            salt: "amount",
            enabled: !base,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.zoom,
            value: draft.zoom,
            text: draft.zoom_text,
            salt: "zoom",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.variation,
            value: draft.seed,
            text: draft.seed_text,
            salt: "seed",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.hue,
            value: draft.hue,
            text: draft.hue_text,
            salt: "hue",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.saturation,
            value: draft.sat,
            text: draft.sat_text,
            salt: "sat",
            enabled: true,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
    slider_row(
        ui,
        metrics,
        cut.top(metrics.px(size::CONTROL)),
        SliderRow {
            label: labels.layer_speed,
            value: draft.layer_speed,
            text: draft.layer_speed_text,
            salt: "layer-speed",
            enabled: !base,
        },
    );
}

fn modelos(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, body: Rect) {
    let mut cut = Cut::new(body);
    let head = cut.top(metrics.px(size::CONTROL));
    let _ = cut.top(metrics.space(space::MD));
    let search = Rect::from_min_size(head.min, Vec2::new(metrics.px(SEARCH_W), head.height()));
    let mut search_text = draft.search.to_owned();
    let mut at = place(ui, search, "search");
    let _ = patmos_kit::text_input(
        &mut at,
        metrics,
        "search",
        TextInput {
            text: &mut search_text,
            hint: labels.search,
            enabled: true,
            on: false,
            width: SEARCH_W,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    let keep = Rect::from_min_size(
        Pos2::new(search.right() + metrics.space(space::LG), head.top()),
        Vec2::new(metrics.px(LYRICS_W), head.height()),
    );
    let mut at = place(ui, keep, "keep");
    let _ = patmos_kit::switch(
        &mut at,
        metrics,
        "keep",
        Switch {
            label: labels.keep_colours,
            on: draft.keep_colours,
            enabled: true,
            width: LYRICS_W,
        },
    );
    let grid = cut.rest();
    let mut grid_ui = place(ui, grid, "modelos-grid");
    scroll_y(&mut grid_ui, "modelos", |ui| {
        let gap = metrics.space(space::LG);
        let cols = modelo_cols(grid.width(), metrics);
        let tile_w = ((grid.width() - gap * (cols as f32 - 1.0)) / cols as f32).max(1.0);
        let pic_h = tile_w * 9.0 / 16.0;
        let tile_h = pic_h + metrics.px(TILE_NAME_H);
        let rows = draft.looks.len().div_ceil(cols);
        let height = rows as f32 * tile_h + (rows.saturating_sub(1) as f32) * gap;
        let (area, _) =
            ui.allocate_exact_size(Vec2::new(grid.width(), height), egui::Sense::hover());
        for (index, look) in draft.looks.iter().enumerate() {
            let col = index % cols;
            let row = index / cols;
            let origin = Pos2::new(
                area.left() + col as f32 * (tile_w + gap),
                area.top() + row as f32 * (tile_h + gap),
            );
            let pic = Rect::from_min_size(origin, Vec2::new(tile_w, pic_h));
            paint_stand(ui, pic, metrics, look.field, look.light);
            ui.painter().rect_stroke(
                pic,
                CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
                Stroke::new(1.0, ui.theme().border.subtle),
                StrokeKind::Inside,
            );
            let name = Rect::from_min_size(
                Pos2::new(origin.x, pic.bottom()),
                Vec2::new(tile_w, metrics.px(TILE_NAME_H)),
            );
            let shown =
                patmos_kit::ellipsize(ui, look.name, metrics.font(TextRole::Body), name.width());
            patmos_kit::paint_text(
                ui,
                name,
                &shown,
                metrics.font(TextRole::Body),
                ui.theme().text.primary,
                Align2::LEFT_CENTER,
            );
        }
    });
}

fn modelo_cols(width: f32, metrics: Metrics) -> usize {
    let min = metrics.px(TILE_MIN_W);
    ((width / min).floor() as usize).clamp(2, 6)
}

fn picker(ui: &mut egui::Ui, metrics: Metrics, labels: Labels<'_>, draft: &Draft<'_>, body: Rect) {
    // Over the preview, so the Cores column and its scheme names stay readable.
    let right_w = metrics.px(COL_W);
    let gap = metrics.space(space::XXL);
    let left = Rect::from_min_max(
        body.min,
        Pos2::new(body.right() - right_w - gap, body.bottom()),
    );
    let card = Rect::from_min_size(
        Pos2::new(
            left.right() - metrics.px(PICKER_W) - metrics.space(space::LG),
            left.top() + metrics.space(space::LG),
        ),
        Vec2::new(metrics.px(PICKER_W), metrics.px(PICKER_H)),
    );
    Card::new().show(ui, metrics, card, "picker", |ui, inner| {
        let mut cut = Cut::new(inner);
        caption(
            ui,
            metrics,
            cut.top(metrics.px(size::CAPTION_H)),
            labels.picker_title,
        );
        let shade = cut.top(metrics.px(SHADE));
        paint_shade(ui, shade, draft.picker_hue);
        let mark = Pos2::new(
            shade.left() + shade.width() * draft.picker_sat,
            shade.top() + shade.height() * (1.0 - draft.picker_val),
        );
        ui.painter().circle_stroke(
            mark,
            metrics.px(MARK_R),
            Stroke::new(metrics.px(LIVE_STROKE), ui.theme().text.primary),
        );
        let _ = cut.top(metrics.space(space::SM));
        let hue = cut.top(metrics.px(HUE_H));
        paint_hue(ui, hue);
        let hx = hue.left() + hue.width() * draft.picker_hue;
        ui.painter().vline(
            hx,
            hue.y_range(),
            Stroke::new(metrics.px(LIVE_STROKE), ui.theme().text.primary),
        );
        let _ = cut.top(metrics.space(space::MD));
        let mut hex = draft.picker_hex.to_owned();
        let field = Field {
            label: labels.hex,
            no_help: true,
            ..Field::default()
        };
        let field_rect = cut.top(metrics.px(field.height(size::CONTROL)));
        let mut at = place(ui, field_rect, "hex");
        let _ = field.show(
            &mut at,
            metrics,
            "hex",
            PICKER_W - 2.0 * space::LG,
            size::CONTROL,
            |ui, control, invalid| {
                patmos_kit::edit_in(
                    ui,
                    metrics,
                    control,
                    TextInput {
                        text: &mut hex,
                        hint: "#8a4dff",
                        enabled: true,
                        on: false,
                        width: PICKER_W - 2.0 * space::LG,
                        password: false,
                        number: false,
                        focus: false,
                        select_all: false,
                        invalid,
                    },
                )
            },
        );
    });
}

fn export_card(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    body: Rect,
) {
    let card = Rect::from_center_size(
        body.center(),
        Vec2::new(metrics.px(EXPORT_CARD_W), metrics.px(EXPORT_CARD_H)),
    );
    Card::new().show(ui, metrics, card, "export", |ui, inner| {
        let mut cut = Cut::new(inner);
        caption(
            ui,
            metrics,
            cut.top(metrics.px(size::CAPTION_H)),
            labels.export_title,
        );
        let _ = cut.top(metrics.space(space::SM));
        choice_row(
            ui,
            metrics,
            &mut cut,
            labels.export_size,
            draft.sizes,
            draft.export_size,
            "size",
        );
        choice_row(
            ui,
            metrics,
            &mut cut,
            labels.export_fps,
            draft.rates,
            draft.export_fps,
            "fps",
        );
        choice_row(
            ui,
            metrics,
            &mut cut,
            labels.export_format,
            draft.formats,
            draft.export_format,
            "format",
        );
        let actions = cut.bottom(metrics.px(size::CONTROL));
        let cancel =
            Rect::from_min_size(actions.min, Vec2::new(metrics.px(KEEP_W), actions.height()));
        let go = Rect::from_min_size(
            Pos2::new(actions.right() - metrics.px(EXPORT_W), actions.top()),
            Vec2::new(metrics.px(EXPORT_W), actions.height()),
        );
        button(
            ui,
            metrics,
            DrawButton {
                rect: cancel,
                label: labels.cancel,
                variant: Variant::Secondary,
                width: KEEP_W,
                enabled: true,
            },
            "export-cancel",
        );
        button(
            ui,
            metrics,
            DrawButton {
                rect: go,
                label: labels.export_go,
                variant: Variant::Default,
                width: EXPORT_W,
                enabled: true,
            },
            "export-go",
        );
    });
}

fn choice_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    cut: &mut Cut,
    label: &str,
    options: &[&str],
    selected: usize,
    salt: &str,
) {
    caption(ui, metrics, cut.top(metrics.px(size::CAPTION_H)), label);
    let row = cut.top(metrics.px(size::CONTROL));
    let mut at = place(ui, row, salt);
    let _ = patmos_kit::segmented(
        &mut at,
        metrics,
        salt,
        Segmented {
            labels: options,
            selected,
            enabled: true,
            width: EXPORT_CARD_W - 2.0 * space::LG,
        },
    );
    let _ = cut.top(metrics.space(space::SM));
}

fn bottom(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    actions: Rect,
) {
    let gap = metrics.space(space::MD);
    let export = Rect::from_min_size(
        actions.min,
        Vec2::new(metrics.px(EXPORT_W), actions.height()),
    );
    button(
        ui,
        metrics,
        DrawButton {
            rect: export,
            label: labels.export,
            variant: Variant::Ghost,
            width: EXPORT_W,
            enabled: true,
        },
        "export",
    );
    let use_rect = Rect::from_min_size(
        Pos2::new(actions.right() - metrics.px(USE_W), actions.top()),
        Vec2::new(metrics.px(USE_W), actions.height()),
    );
    let save_rect = Rect::from_min_size(
        Pos2::new(use_rect.left() - gap - metrics.px(KEEP_W), actions.top()),
        Vec2::new(metrics.px(KEEP_W), actions.height()),
    );
    let new_rect = Rect::from_min_size(
        Pos2::new(save_rect.left() - gap - metrics.px(AS_NEW_W), actions.top()),
        Vec2::new(metrics.px(AS_NEW_W), actions.height()),
    );
    button(
        ui,
        metrics,
        DrawButton {
            rect: new_rect,
            label: labels.save_new,
            variant: Variant::Secondary,
            width: AS_NEW_W,
            enabled: true,
        },
        "save-new",
    );
    if draft.can_overwrite {
        button(
            ui,
            metrics,
            DrawButton {
                rect: save_rect,
                label: labels.save,
                variant: Variant::Secondary,
                width: KEEP_W,
                enabled: true,
            },
            "save",
        );
    }
    button(
        ui,
        metrics,
        DrawButton {
            rect: use_rect,
            label: labels.use_now,
            variant: Variant::Default,
            width: USE_W,
            enabled: true,
        },
        "use",
    );
}

struct SliderRow<'a> {
    label: &'a str,
    value: f32,
    text: &'a str,
    salt: &'a str,
    enabled: bool,
}

fn slider_row(ui: &mut egui::Ui, metrics: Metrics, row: Rect, slider: SliderRow<'_>) {
    let theme = ui.theme();
    let label_rect = Rect::from_min_size(row.min, Vec2::new(metrics.px(LABEL_W), row.height()));
    let value_rect = Rect::from_min_max(
        Pos2::new(row.right() - metrics.px(VALUE_W), row.top()),
        row.max,
    );
    let track = Rect::from_min_max(
        Pos2::new(label_rect.right(), row.top()),
        Pos2::new(value_rect.left(), row.bottom()),
    );
    let color = if slider.enabled {
        theme.text.soft
    } else {
        theme.text.disabled
    };
    patmos_kit::paint_text(
        ui,
        label_rect,
        slider.label,
        metrics.font(TextRole::Small),
        color,
        Align2::LEFT_CENTER,
    );
    let mut at = place(ui, track, slider.salt);
    let _ = patmos_kit::slider(
        &mut at,
        metrics,
        slider.salt,
        Slider {
            label: slider.label,
            value: slider.value,
            enabled: slider.enabled,
            width: track.width() / metrics.scale,
        },
    );
    patmos_kit::paint_text(
        ui,
        value_rect,
        slider.text,
        metrics.font(TextRole::Small),
        color,
        Align2::RIGHT_CENTER,
    );
}

fn name_field(
    ui: &mut egui::Ui,
    metrics: Metrics,
    labels: Labels<'_>,
    draft: &Draft<'_>,
    rect: Rect,
) {
    let mut name = draft.name.to_owned();
    let field = Field {
        label: labels.name,
        no_help: true,
        ..Field::default()
    };
    let mut at = place(ui, rect, "name");
    let _ = field.show(
        &mut at,
        metrics,
        "name",
        COL_W,
        size::CONTROL,
        |ui, control, invalid| {
            patmos_kit::edit_in(
                ui,
                metrics,
                control,
                TextInput {
                    text: &mut name,
                    hint: "",
                    enabled: true,
                    on: false,
                    width: COL_W,
                    password: false,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid,
                },
            )
        },
    );
}

fn caption(ui: &egui::Ui, metrics: Metrics, rect: Rect, text: &str) {
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        metrics.strong(TextRole::Caption),
        ui.theme().text.soft,
        Align2::LEFT_CENTER,
    );
}

struct DrawButton<'a> {
    rect: Rect,
    label: &'a str,
    variant: Variant,
    width: f32,
    enabled: bool,
}

fn button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    draw: DrawButton<'_>,
    id: impl std::hash::Hash + std::fmt::Debug,
) {
    let mut at = place(ui, draw.rect, &id);
    let _ = Button::new(draw.label)
        .variant(draw.variant)
        .width(Width::Fixed(draw.width))
        .enabled(draw.enabled)
        .show(&mut at, metrics, id);
}

fn paint_stand(ui: &egui::Ui, rect: Rect, metrics: Metrics, field: Color32, light: Color32) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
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

fn paint_hue(ui: &egui::Ui, rect: Rect) {
    let steps = 24;
    let w = rect.width() / steps as f32;
    for i in 0..steps {
        let hue = i as f32 / steps as f32;
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * w, rect.top()),
            Vec2::new(w + 0.5, rect.height()),
        );
        ui.painter().rect_filled(cell, 0, hsv(hue, 1.0, 1.0));
    }
}

fn paint_shade(ui: &egui::Ui, rect: Rect, hue: f32) {
    let cols = 16;
    let rows = 16;
    let cw = rect.width() / cols as f32;
    let rh = rect.height() / rows as f32;
    for y in 0..rows {
        for x in 0..cols {
            let sat = x as f32 / (cols - 1) as f32;
            let val = 1.0 - y as f32 / (rows - 1) as f32;
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + x as f32 * cw, rect.top() + y as f32 * rh),
                Vec2::new(cw + 0.5, rh + 0.5),
            );
            ui.painter().rect_filled(cell, 0, hsv(hue, sat, val));
        }
    }
}

fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h.fract();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    patmos_kit::color_from_rgba([
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
        255,
    ])
}

fn percent(value: f32) -> String {
    format!("{} %", (value * 100.0).round() as i32)
}

/// Hex to a kit colour, for the fixture.
pub(crate) fn rgb(hex: &str) -> Color32 {
    hex_color(hex)
}
