//! The text models sheet ("modelos de letra"): the models at the left, every field of the chosen
//! model in the middle, a slide painted with the draft at the right.
//!
//! Left: the models as a column of buttons (the chosen one blue) and a small yellow "Criar novo
//! modelo". Middle: the fields in groups (a scroll area), then the green "Salvar modelo", "Duplicar"
//! and the red "Excluir" pinned under them. Right: "Curto" / "Longo", the slide and a caption with
//! the output size and the fitted font size. The red "Fechar" is the sheet's own close button.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never reads the application:
//! the draft, what it validates against and the pictures are given. Nothing is stored until the
//! green button. A question ("delete this model?", "discard the changes?") replaces the body.

use super::purpose::{Purpose, PurposeExt};
use patmos_kit::ThemeExt;
use std::ops::RangeInclusive;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_core::{Align, FontFamily, Rgba, Template, VerticalPosition};

// Helpers shared with the old editor, reached by a relative path (the kit test keeps views from
// naming the application).
use super::super::template_editor::{
    ValueKind, fit_aspect, fitted_long_sample, format_value, from_color32, output_aspect,
    paint_slide_preview, parse_value, preview_caption_text, to_color32,
};
use super::{MODE_GRID_W, THUMB_CAPTION_H};
use crate::i18n::Tr;
use patmos_kit::{self, Button, Confirm as Question, Metrics, Width, size};

const MODEL_SIDE_W: f32 = 300.0;
const MODEL_LABEL_W: f32 = 140.0;
const MODEL_VALUE_W: f32 = 108.0;
const MODEL_SLIDER_MIN: f32 = 96.0;
const MODEL_SWATCH_W: f32 = 44.0;

/// A saved model in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelEntry {
    pub id: i64,
    pub name: String,
}

/// A media file the model's background can be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MediaEntry {
    pub id: i64,
    pub name: String,
}

/// The control a validation message belongs under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Name,
    Font,
    Bold,
    Uppercase,
    Size,
    Wrap,
    Color,
    Emphasis,
    Outline,
    Shadow,
    Position,
    Align,
    Margins,
    LineHeight,
    MaxLines,
    Background,
    Dim,
}

/// What the operator is asked before something is lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    Delete {
        name: String,
    },
    /// `new`: the draft was never saved.
    Discard {
        new: bool,
    },
}

pub(crate) struct State<'a> {
    pub models: &'a [ModelEntry],
    /// The saved model the draft belongs to. `None` while the draft is a new one.
    pub chosen: Option<i64>,
    /// The name of the unsaved draft, listed first and chosen.
    pub new_name: Option<&'a str>,
    pub draft: &'a Template,
    /// What the outline and the shadow are set to while they are off, so turning them on again
    /// brings the last values back.
    pub outline: (f32, Rgba),
    pub shadow: ([f32; 2], f32, Rgba),
    /// "Padrão": nothing can be changed, saved or deleted.
    pub locked: bool,
    pub can_save: bool,
    pub can_delete: bool,
    /// The first thing wrong with the draft, under its control.
    pub problem: Option<(Field, String)>,
    pub media: &'a [MediaEntry],
    pub long_sample: bool,
    /// The picture under the slide: the model's own background, else the run order's.
    pub picture: Option<&'a egui::TextureHandle>,
    pub picture_encaixe: patmos_core::Encaixe,
    pub picture_pixels: [u32; 2],
    pub output_size: Option<[u32; 2]>,
    pub confirm: Option<Confirm>,
    /// Take the keyboard focus in the name field now.
    pub focus_name: bool,
}

/// One change of the draft.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Edit {
    Name(String),
    Font(FontFamily),
    Bold(bool),
    Uppercase(bool),
    Size(f32),
    Wrap(f32),
    Lines(usize),
    LineHeight(f32),
    Color(Rgba),
    Emphasis(Rgba),
    Outline(bool),
    OutlineWidth(f32),
    OutlineColor(Rgba),
    Shadow(bool),
    ShadowX(f32),
    ShadowY(f32),
    ShadowBlur(f32),
    ShadowColor(Rgba),
    Position(VerticalPosition),
    Align(Align),
    /// `[left, top, right, bottom]` index, and the value.
    Margin(usize, f32),
    Background(Option<i64>),
    Dim(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Choose(i64),
    /// The yellow "Criar novo modelo": a copy of the look on screen.
    Create,
    Duplicate,
    Save,
    Delete,
    Edit(Edit),
    /// `true` is "Longo".
    LongSample(bool),
    /// The name field took the focus that [`State::focus_name`] asked for.
    NameFocused,
    ConfirmYes,
    ConfirmNo,
}

/// A control the view drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Model(usize),
    Create,
    Duplicate,
    Save,
    Delete,
    Name,
    Font(usize),
    Bold,
    Uppercase,
    Size,
    Wrap,
    Lines,
    LineHeight,
    Color,
    Emphasis,
    Outline,
    OutlineWidth,
    OutlineColor,
    Shadow,
    ShadowX,
    ShadowY,
    ShadowBlur,
    ShadowColor,
    Position(usize),
    Align(usize),
    Margin(usize),
    Background,
    Dim,
    Short,
    Long,
    Yes,
    No,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    /// Where the slide was painted.
    pub slide: Option<Rect>,
    /// The sample text on the slide.
    pub sample: String,
    pub controls: Vec<(Control, Rect)>,
}

impl Out {
    fn new() -> Self {
        Self {
            intents: Vec::new(),
            slide: None,
            sample: String::new(),
            controls: Vec::new(),
        }
    }
}

const POSITIONS: [(VerticalPosition, &str); 3] = [
    (VerticalPosition::Top, "template-position-top"),
    (VerticalPosition::Middle, "template-position-middle"),
    (VerticalPosition::Bottom, "template-position-bottom"),
];
const ALIGNS: [(Align, &str); 3] = [
    (Align::Left, "template-align-left"),
    (Align::Center, "template-align-center"),
    (Align::Right, "template-align-right"),
];
const FONTS: [(FontFamily, &str); 3] = [
    (FontFamily::Sans, "template-font-sans"),
    (FontFamily::Serif, "template-font-serif"),
    (FontFamily::Display, "template-font-display"),
];
/// `[left, top, right, bottom]` index and label, in the order the form shows them.
const MARGINS: [(usize, &str); 4] = [
    (0, "template-edge-left"),
    (2, "template-edge-right"),
    (1, "template-edge-top"),
    (3, "template-edge-bottom"),
];

/// Draws the sheet in `rect`, the body of the floating panel.
pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let draw = Draw { metrics, tr, state };
    draw.show(ui, rect, &mut out);
    out
}

/// One slider row of the text group.
struct Slot {
    label: &'static str,
    control: Control,
    value: f32,
    range: RangeInclusive<f32>,
    kind: ValueKind,
    field: Field,
}

struct Draw<'a, 's> {
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'s>,
}

fn at(ui: &mut egui::Ui, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Ui {
    patmos_kit::place(ui, rect, salt)
}

/// The rectangle of every button of a grid drawn at `rect`.
fn grid_rects(rect: Rect, columns: usize, count: usize, metrics: Metrics) -> Vec<Rect> {
    let columns = columns.max(1);
    let gap = metrics.px(patmos_kit::space::XS);
    let h = metrics.px(patmos_kit::size::CONTROL);
    let cell_w = (rect.width() - gap * (columns - 1) as f32) / columns as f32;
    (0..count)
        .map(|index| {
            Rect::from_min_size(
                Pos2::new(
                    rect.left() + (index % columns) as f32 * (cell_w + gap),
                    rect.top() + (index / columns) as f32 * (h + gap),
                ),
                Vec2::new(cell_w, h),
            )
        })
        .collect()
}

impl Draw<'_, '_> {
    fn gap(&self) -> f32 {
        self.metrics.px(patmos_kit::space::SM)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(patmos_kit::size::CONTROL)
    }

    fn show(&self, ui: &mut egui::Ui, area: Rect, out: &mut Out) {
        if let Some(confirm) = &self.state.confirm {
            self.confirm(ui, confirm, out);
            return;
        }
        // Ctrl/Cmd+S saves, only when the draft can be saved. "Padrão" cannot.
        let shortcut =
            ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        if shortcut && self.state.can_save && !self.state.locked {
            out.intents.push(Intent::Save);
        }
        let gap = self.metrics.px(patmos_kit::space::LG);
        let small = self.gap();
        let side_w = self.metrics.px(MODEL_SIDE_W).min(area.width() * 0.28);
        let fields_w = (area.width() - side_w - gap).max(0.0);
        // The side column: the models, the preview of the draft, and the buttons under it.
        let actions_h = self.button_h() * 3.0 + small * 2.0;
        let aspect = output_aspect(self.state.output_size).max(0.1);
        let preview_h =
            self.button_h() + small * 2.0 + side_w / aspect + self.metrics.px(THUMB_CAPTION_H);
        let actions_top = (area.bottom() - actions_h).max(area.top());
        let preview_top = (actions_top - small - preview_h).max(area.top());
        let part = |top: f32, bottom: f32| {
            Rect::from_min_max(
                Pos2::new(area.left(), top),
                Pos2::new(area.left() + side_w, bottom.max(top)),
            )
        };
        let list = part(area.top(), preview_top - small);
        let preview = part(preview_top, actions_top - small);
        let actions = part(actions_top, area.bottom());
        let fields = Rect::from_min_size(
            Pos2::new(area.left() + side_w + gap, area.top()),
            Vec2::new(fields_w, area.height()),
        );
        self.list(ui, list, out);
        self.preview(ui, preview, out);
        self.actions(ui, actions, out);
        self.fields(ui, fields, out);
    }

    fn confirm(&self, ui: &mut egui::Ui, which: &Confirm, out: &mut Out) {
        let tr = self.tr;
        let (title, body, yes, no) = match which {
            Confirm::Delete { name } => (
                tr.t("template-delete-title"),
                tr.t_args("template-delete-body", &[("name", name.clone())]),
                tr.t("delete-confirm"),
                tr.t("cancel"),
            ),
            Confirm::Discard { new } => (
                tr.t("template-discard-title"),
                tr.t(if *new {
                    "template-discard-new-body"
                } else {
                    "template-discard-body"
                }),
                tr.t("discard-confirm"),
                tr.t("template-keep-editing"),
            ),
        };
        // The question covers the whole window; the discard question is not a deletion.
        let response = patmos_kit::confirm(
            ui.ctx(),
            self.metrics,
            "text-models-confirm-dialog",
            Question {
                title: &title,
                body: &body,
                confirm_label: &yes,
                cancel_label: &no,
                danger: matches!(which, Confirm::Delete { .. }),
            },
        );
        out.controls.push((Control::Yes, response.confirm));
        out.controls.push((Control::No, response.cancel));
        match response.intent {
            Some(patmos_kit::ConfirmIntent::Confirm) => out.intents.push(Intent::ConfirmYes),
            Some(patmos_kit::ConfirmIntent::Cancel) => out.intents.push(Intent::ConfirmNo),
            None => {}
        }
    }

    // The models -----------------------------------------------------------------------------

    fn list(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        let metrics = self.metrics;
        let gap = self.gap();
        let state = self.state;
        let caption = Rect::from_min_size(
            rect.min,
            Vec2::new(rect.width(), metrics.px(patmos_kit::size::CAPTION_H)),
        );
        patmos_kit::paint_text(
            ui,
            caption,
            &self.tr.t("text-models-list"),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        let footer = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - self.button_h()),
            Vec2::new(rect.width(), self.button_h()),
        );
        let body = Rect::from_min_max(
            Pos2::new(rect.left(), caption.bottom() + gap),
            Pos2::new(rect.right(), (footer.top() - gap).max(caption.bottom())),
        );
        let offset = usize::from(state.new_name.is_some());
        let mut labels: Vec<String> = Vec::new();
        if let Some(name) = state.new_name {
            labels.push(name.to_owned());
        }
        labels.extend(state.models.iter().map(|model| model.name.clone()));
        let selected = match state.new_name {
            Some(_) => Some(0),
            None => state
                .models
                .iter()
                .position(|model| Some(model.id) == state.chosen),
        };
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let width = body.width() - metrics.px(patmos_kit::space::SM) * 2.0;
        let mut child = at(ui, body, "text-models-list-body");
        let mut grid_rect = None;
        let mut choice = None;
        patmos_kit::scroll_y(&mut child, "text-models-list-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let response = patmos_kit::choice_grid(
                ui,
                metrics,
                "text-models-grid",
                patmos_kit::ChoiceGrid {
                    labels: &refs,
                    selected,
                    columns: 1,
                    enabled: true,
                    width: width / metrics.scale,
                },
            );
            grid_rect = Some(response.rect);
            choice = response
                .intent
                .map(|patmos_kit::ChoiceIntent::Choose(index)| index);
        });
        if let Some(grid) = grid_rect {
            for (index, cell) in grid_rects(grid, 1, labels.len(), metrics)
                .into_iter()
                .enumerate()
            {
                if index >= offset {
                    out.controls.push((Control::Model(index - offset), cell));
                }
            }
        }
        if let Some(index) = choice
            && index >= offset
            && let Some(model) = state.models.get(index - offset)
        {
            out.intents.push(Intent::Choose(model.id));
        }
        let mut footer_ui = at(ui, footer, "text-models-create");
        let (pressed, button) = self.button(
            &mut footer_ui,
            "text-models-create-button",
            Button::new(&self.tr.t("text-models-new")).purpose(Purpose::Add),
        );
        out.controls.push((Control::Create, button));
        if pressed {
            out.intents.push(Intent::Create);
        }
    }

    /// A kit button filling `ui`'s width. Returns whether it was pressed and its rectangle.
    fn button(
        &self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        button: Button<'_>,
    ) -> (bool, Rect) {
        let response = button.width(Width::Fill).show(ui, self.metrics, id);
        (response.intent.is_some(), response.rect)
    }

    // The fields -----------------------------------------------------------------------------

    fn fields(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        let metrics = self.metrics;
        let gap = self.gap();
        let state = self.state;
        let mut top = rect.top();
        if state.locked {
            let text = self.tr.t("text-models-locked");
            let galley = ui.painter().layout(
                text,
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                ui.theme().text.muted,
                rect.width(),
            );
            let height = galley.size().y;
            ui.painter()
                .galley(Pos2::new(rect.left(), top), galley, ui.theme().text.muted);
            top += height + gap;
        }
        let top = top.min(rect.bottom());
        let column_gap = metrics.px(patmos_kit::space::LG);
        let column_w = ((rect.width() - column_gap) * 0.5).max(0.0);
        for column in 0..2 {
            let body = Rect::from_min_size(
                Pos2::new(rect.left() + column as f32 * (column_w + column_gap), top),
                Vec2::new(column_w, (rect.bottom() - top).max(0.0)),
            );
            let width = body.width() - metrics.px(patmos_kit::space::SM) * 3.0;
            let mut child = at(ui, body, ("text-models-fields-body", column));
            patmos_kit::scroll_y(&mut child, ("text-models-fields-scroll", column), |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if column == 0 {
                    self.text_group(ui, width, out);
                    self.colour_group(ui, width, out);
                    self.outline_group(ui, width, out);
                } else {
                    self.shadow_group(ui, width, out);
                    self.position_group(ui, width, out);
                    self.background_group(ui, width, out);
                }
            });
        }
    }

    /// The green "Salvar modelo", "Duplicar" and the red "Excluir", one under the other.
    fn actions(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        let state = self.state;
        let gap = self.gap();
        let h = self.button_h();
        let slot = |index: f32| {
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + index * (h + gap)),
                Vec2::new(rect.width(), h),
            )
        };
        let mut save_ui = at(ui, slot(0.0), "text-models-save");
        let (save, save_rect) = self.button(
            &mut save_ui,
            "text-models-save-button",
            Button::new(&self.tr.t("text-models-save"))
                .purpose(Purpose::Save)
                .enabled(state.can_save && !state.locked),
        );
        let mut duplicate_ui = at(ui, slot(1.0), "text-models-duplicate");
        let (duplicate, duplicate_rect) = self.button(
            &mut duplicate_ui,
            "text-models-duplicate-button",
            Button::new(&self.tr.t("template-duplicate")),
        );
        let mut delete_ui = at(ui, slot(2.0), "text-models-delete");
        let (delete, delete_rect) = self.button(
            &mut delete_ui,
            "text-models-delete-button",
            Button::new(&self.tr.t("template-delete"))
                .purpose(Purpose::Delete)
                .enabled(state.can_delete),
        );
        out.controls.push((Control::Save, save_rect));
        out.controls.push((Control::Duplicate, duplicate_rect));
        out.controls.push((Control::Delete, delete_rect));
        for (pressed, intent) in [
            (save, Intent::Save),
            (duplicate, Intent::Duplicate),
            (delete, Intent::Delete),
        ] {
            if pressed {
                out.intents.push(intent);
            }
        }
    }

    fn heading(&self, ui: &mut egui::Ui, width: f32, id: &str) {
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(width, self.metrics.px(size::CAPTION_H)),
            )),
            |ui| {
                patmos_kit::section_header(ui, self.metrics, id, &self.tr.t(id));
            },
        );
        ui.add_space(self.gap());
    }

    /// The message of the draft's problem, when it belongs under `field`.
    fn problem(&self, ui: &mut egui::Ui, width: f32, field: Field) {
        let Some((at, message)) = &self.state.problem else {
            return;
        };
        if *at != field {
            return;
        }
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(width, self.metrics.px(patmos_kit::size::CAPTION_H)),
            egui::Sense::hover(),
        );
        patmos_kit::paint_text(
            ui,
            rect,
            message,
            patmos_kit::regular(self.metrics.px(patmos_kit::TextRole::Small.size())),
            ui.theme().black_text,
            Align2::LEFT_CENTER,
        );
    }

    /// A label and, beside it, what `add` draws in the remaining width (in pixels).
    fn row(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        label: &str,
        control: Control,
        out: &mut Out,
        add: impl FnOnce(&mut egui::Ui, f32),
    ) {
        let metrics = self.metrics;
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(width, self.button_h()), egui::Sense::hover());
        let label_w = metrics.px(MODEL_LABEL_W);
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(rect.min, Vec2::new(label_w, rect.height())),
            label,
            patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        let control_rect = Rect::from_min_max(
            Pos2::new(
                (rect.left() + label_w + self.gap()).min(rect.right()),
                rect.top(),
            ),
            rect.right_bottom(),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("text-models-row", control))
                .max_rect(control_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.set_clip_rect(
            child
                .clip_rect()
                .intersect(control_rect.expand(metrics.px(patmos_kit::space::SM))),
        );
        child.spacing_mut().item_spacing = Vec2::new(self.gap(), 0.0);
        add(&mut child, control_rect.width());
        out.controls.push((control, control_rect));
        ui.add_space(self.gap());
    }

    /// A slider with a typed readout. Returns the new value when the operator changed it.
    fn slider(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        value: f32,
        range: RangeInclusive<f32>,
        kind: ValueKind,
        enabled: bool,
    ) -> Option<f32> {
        let metrics = self.metrics;
        let tr = self.tr;
        let mut edited = value;
        let mut changed = false;
        let value_w = metrics.px(MODEL_VALUE_W);
        let slider_w = (width - value_w - self.gap()).max(metrics.px(MODEL_SLIDER_MIN));
        ui.spacing_mut().slider_width = slider_w;
        let mut slider = egui::Slider::new(&mut edited, range.clone())
            .show_value(false)
            .clamping(egui::SliderClamping::Edits);
        if matches!(kind, ValueKind::Integer) {
            slider = slider.integer();
        }
        if ui.add_enabled(enabled, slider).changed() {
            changed = true;
        }
        let drag = egui::DragValue::new(&mut edited)
            .range(range)
            .speed(kind.speed())
            .clamp_existing_to_range(false)
            .min_size(Vec2::new(value_w, metrics.px(patmos_kit::size::CAPTION_H)))
            .clip_text(true)
            .custom_formatter(move |raw, _| format_value(tr, kind, raw))
            .custom_parser(move |text| parse_value(kind, text));
        if ui.add_enabled(enabled, drag).changed() {
            changed = true;
        }
        (enabled && changed).then_some(edited)
    }

    /// A grid of pick-one buttons in `ui`, `width` pixels wide. Returns the index pressed and
    /// the rectangle of every button.
    fn choices(
        &self,
        ui: &mut egui::Ui,
        id: &'static str,
        labels: &[String],
        selected: Option<usize>,
        width: f32,
        enabled: bool,
    ) -> (Option<usize>, Vec<Rect>) {
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let response = patmos_kit::choice_grid(
            ui,
            self.metrics,
            id,
            patmos_kit::ChoiceGrid {
                labels: &refs,
                selected,
                columns: labels.len(),
                enabled,
                width: width / self.metrics.scale,
            },
        );
        let rects = grid_rects(response.rect, labels.len(), labels.len(), self.metrics);
        (
            response
                .intent
                .map(|patmos_kit::ChoiceIntent::Choose(index)| index),
            rects,
        )
    }

    fn switch(
        &self,
        ui: &mut egui::Ui,
        id: &'static str,
        label: &str,
        on: bool,
        enabled: bool,
        width: f32,
    ) -> (bool, Rect) {
        let response = patmos_kit::switch(
            ui,
            self.metrics,
            id,
            patmos_kit::Switch {
                label,
                on,
                enabled,
                width: width / self.metrics.scale,
            },
        );
        (
            response.intent == Some(patmos_kit::SwitchIntent::Toggle),
            response.rect,
        )
    }

    fn swatch(&self, ui: &mut egui::Ui, color: Rgba, enabled: bool) -> Option<Rgba> {
        let mut shown = to_color32(color);
        ui.spacing_mut().interact_size =
            Vec2::new(self.metrics.px(MODEL_SWATCH_W), self.button_h() * 0.75);
        let response = ui
            .add_enabled_ui(enabled, |ui| {
                egui::color_picker::color_edit_button_srgba(
                    ui,
                    &mut shown,
                    egui::color_picker::Alpha::OnlyBlend,
                )
            })
            .inner;
        (enabled && response.changed()).then(|| from_color32(shown))
    }

    fn text_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let enabled = !self.state.locked;
        let tr = self.tr;
        self.heading(ui, width, "template-group-text");
        let mut edits = Vec::new();
        let mut focused = false;
        // Name.
        self.row(
            ui,
            width,
            &tr.t("template-name"),
            Control::Name,
            out,
            |ui, w| {
                let mut name = draft.name.clone();
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(w, self.button_h()), egui::Sense::hover());
                let response = patmos_kit::edit_in(
                    ui,
                    self.metrics,
                    rect,
                    patmos_kit::TextInput {
                        text: &mut name,
                        hint: "",
                        enabled,
                        on: false,
                        width: w / self.metrics.scale,
                        password: false,
                        number: false,
                        focus: self.state.focus_name,
                        select_all: false,
                        invalid: matches!(&self.state.problem, Some((Field::Name, _))),
                    },
                );
                focused = self.state.focus_name;
                if response.intent == Some(patmos_kit::TextIntent::Changed) {
                    edits.push(Edit::Name(name));
                }
            },
        );
        if focused {
            out.intents.push(Intent::NameFocused);
        }
        self.problem(ui, width, Field::Name);
        // Font.
        let mut font_rects = Vec::new();
        self.row(
            ui,
            width,
            &tr.t("template-font"),
            Control::Font(0),
            out,
            |ui, w| {
                let labels: Vec<String> = FONTS.iter().map(|(_, id)| tr.t(id)).collect();
                let selected = FONTS.iter().position(|(font, _)| *font == draft.font);
                let (chosen, rects) =
                    self.choices(ui, "text-models-font", &labels, selected, w, enabled);
                font_rects = rects;
                if let Some(index) = chosen {
                    edits.push(Edit::Font(FONTS[index].0));
                }
            },
        );
        out.controls
            .retain(|(control, _)| *control != Control::Font(0));
        for (index, rect) in font_rects.into_iter().enumerate() {
            out.controls.push((Control::Font(index), rect));
        }
        self.problem(ui, width, Field::Font);
        // Bold and uppercase.
        let mut switches = [Rect::NOTHING; 2];
        self.row(ui, width, "", Control::Bold, out, |ui, w| {
            let each = (w - self.gap()) / 2.0;
            let (bold, bold_rect) = self.switch(
                ui,
                "text-models-bold",
                &tr.t("template-bold"),
                draft.bold,
                enabled,
                each,
            );
            if bold {
                edits.push(Edit::Bold(!draft.bold));
            }
            let (upper, upper_rect) = self.switch(
                ui,
                "text-models-uppercase",
                &tr.t("template-uppercase"),
                draft.uppercase,
                enabled,
                each,
            );
            if upper {
                edits.push(Edit::Uppercase(!draft.uppercase));
            }
            switches = [bold_rect, upper_rect];
        });
        // Each switch is its own control, not the whole row.
        out.controls
            .retain(|(control, _)| *control != Control::Bold);
        out.controls.push((Control::Bold, switches[0]));
        out.controls.push((Control::Uppercase, switches[1]));
        let sliders = [
            Slot {
                label: "template-size",
                control: Control::Size,
                value: draft.size,
                range: 0.02..=0.3,
                kind: ValueKind::Size,
                field: Field::Size,
            },
            Slot {
                label: "template-wrap",
                control: Control::Wrap,
                value: draft.wrap_chars,
                range: 10.0..=200.0,
                kind: ValueKind::Integer,
                field: Field::Wrap,
            },
            Slot {
                label: "template-max-lines",
                control: Control::Lines,
                value: draft.max_lines as f32,
                range: 1.0..=12.0,
                kind: ValueKind::Integer,
                field: Field::MaxLines,
            },
            Slot {
                label: "template-line-height",
                control: Control::LineHeight,
                value: draft.line_height,
                range: 0.8..=2.5,
                kind: ValueKind::LineHeight,
                field: Field::LineHeight,
            },
        ];
        for Slot {
            label,
            control,
            value,
            range,
            kind,
            field,
        } in sliders
        {
            self.row(ui, width, &tr.t(label), control, out, |ui, w| {
                if let Some(next) = self.slider(ui, w, value, range, kind, enabled) {
                    edits.push(match control {
                        Control::Size => Edit::Size(next),
                        Control::Wrap => Edit::Wrap(next),
                        Control::Lines => Edit::Lines(next.round().max(0.0) as usize),
                        _ => Edit::LineHeight(next),
                    });
                }
            });
            self.problem(ui, width, field);
        }
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    fn colour_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let enabled = !self.state.locked;
        let tr = self.tr;
        self.heading(ui, width, "template-group-colors");
        let mut edits = Vec::new();
        self.row(
            ui,
            width,
            &tr.t("template-color"),
            Control::Color,
            out,
            |ui, _| {
                if let Some(color) = self.swatch(ui, draft.color, enabled) {
                    edits.push(Edit::Color(color));
                }
            },
        );
        self.problem(ui, width, Field::Color);
        self.row(
            ui,
            width,
            &tr.t("template-emphasis"),
            Control::Emphasis,
            out,
            |ui, _| {
                if let Some(color) = self.swatch(ui, draft.emphasis_color, enabled) {
                    edits.push(Edit::Emphasis(color));
                }
            },
        );
        self.problem(ui, width, Field::Emphasis);
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    fn outline_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let locked = self.state.locked;
        let tr = self.tr;
        let on = draft.outline.is_some();
        let (kept_width, kept_color) = draft.outline.unwrap_or(self.state.outline);
        self.heading(ui, width, "template-group-effects");
        let mut edits = Vec::new();
        let mut outline_rect = Rect::NOTHING;
        self.row(
            ui,
            width,
            &tr.t("template-outline"),
            Control::Outline,
            out,
            |ui, w| {
                let (pressed, rect) = self.switch(
                    ui,
                    "text-models-outline",
                    "",
                    on,
                    !locked,
                    w.min(self.metrics.px(MODEL_SWATCH_W + 12.0)),
                );
                outline_rect = rect;
                if pressed {
                    edits.push(Edit::Outline(!on));
                }
            },
        );
        out.controls
            .retain(|(control, _)| *control != Control::Outline);
        out.controls.push((Control::Outline, outline_rect));
        self.problem(ui, width, Field::Outline);
        self.row(
            ui,
            width,
            &tr.t("template-outline-width"),
            Control::OutlineWidth,
            out,
            |ui, w| {
                if let Some(next) = self.slider(
                    ui,
                    w,
                    kept_width,
                    0.0..=0.2,
                    ValueKind::OfFont,
                    on && !locked,
                ) {
                    edits.push(Edit::OutlineWidth(next));
                }
            },
        );
        self.row(
            ui,
            width,
            &tr.t("template-outline-color"),
            Control::OutlineColor,
            out,
            |ui, _| {
                if let Some(color) = self.swatch(ui, kept_color, on && !locked) {
                    edits.push(Edit::OutlineColor(color));
                }
            },
        );
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    fn shadow_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let locked = self.state.locked;
        let tr = self.tr;
        let on = draft.shadow.is_some();
        let (offset, blur, color) = draft.shadow.unwrap_or(self.state.shadow);
        let enabled = on && !locked;
        let mut edits = Vec::new();
        let mut shadow_rect = Rect::NOTHING;
        self.row(
            ui,
            width,
            &tr.t("template-shadow"),
            Control::Shadow,
            out,
            |ui, w| {
                let (pressed, rect) = self.switch(
                    ui,
                    "text-models-shadow",
                    "",
                    on,
                    !locked,
                    w.min(self.metrics.px(MODEL_SWATCH_W + 12.0)),
                );
                shadow_rect = rect;
                if pressed {
                    edits.push(Edit::Shadow(!on));
                }
            },
        );
        out.controls
            .retain(|(control, _)| *control != Control::Shadow);
        out.controls.push((Control::Shadow, shadow_rect));
        self.problem(ui, width, Field::Shadow);
        let sliders: [(&str, Control, f32, RangeInclusive<f32>); 3] = [
            ("template-shadow-x", Control::ShadowX, offset[0], -0.2..=0.2),
            ("template-shadow-y", Control::ShadowY, offset[1], -0.2..=0.2),
            ("template-shadow-blur", Control::ShadowBlur, blur, 0.0..=0.5),
        ];
        for (label, control, value, range) in sliders {
            self.row(ui, width, &tr.t(label), control, out, |ui, w| {
                if let Some(next) = self.slider(ui, w, value, range, ValueKind::OfFont, enabled) {
                    edits.push(match control {
                        Control::ShadowX => Edit::ShadowX(next),
                        Control::ShadowY => Edit::ShadowY(next),
                        _ => Edit::ShadowBlur(next),
                    });
                }
            });
        }
        self.row(
            ui,
            width,
            &tr.t("template-shadow-color"),
            Control::ShadowColor,
            out,
            |ui, _| {
                if let Some(next) = self.swatch(ui, color, enabled) {
                    edits.push(Edit::ShadowColor(next));
                }
            },
        );
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    fn position_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let enabled = !self.state.locked;
        let tr = self.tr;
        self.heading(ui, width, "template-group-position");
        let mut edits = Vec::new();
        let mut position_rects = Vec::new();
        self.row(
            ui,
            width,
            &tr.t("template-position"),
            Control::Position(0),
            out,
            |ui, w| {
                let labels: Vec<String> = POSITIONS.iter().map(|(_, id)| tr.t(id)).collect();
                let selected = POSITIONS
                    .iter()
                    .position(|(value, _)| *value == draft.position);
                let (chosen, rects) =
                    self.choices(ui, "text-models-position", &labels, selected, w, enabled);
                position_rects = rects;
                if let Some(index) = chosen {
                    edits.push(Edit::Position(POSITIONS[index].0));
                }
            },
        );
        out.controls.retain(|(c, _)| *c != Control::Position(0));
        for (index, rect) in position_rects.into_iter().enumerate() {
            out.controls.push((Control::Position(index), rect));
        }
        self.problem(ui, width, Field::Position);
        let mut align_rects = Vec::new();
        self.row(
            ui,
            width,
            &tr.t("template-align"),
            Control::Align(0),
            out,
            |ui, w| {
                let labels: Vec<String> = ALIGNS.iter().map(|(_, id)| tr.t(id)).collect();
                let selected = ALIGNS.iter().position(|(value, _)| *value == draft.align);
                let (chosen, rects) =
                    self.choices(ui, "text-models-align", &labels, selected, w, enabled);
                align_rects = rects;
                if let Some(index) = chosen {
                    edits.push(Edit::Align(ALIGNS[index].0));
                }
            },
        );
        out.controls.retain(|(c, _)| *c != Control::Align(0));
        for (index, rect) in align_rects.into_iter().enumerate() {
            out.controls.push((Control::Align(index), rect));
        }
        self.problem(ui, width, Field::Align);
        for (slot, (index, label)) in MARGINS.iter().enumerate() {
            let value = draft.margins[*index];
            self.row(
                ui,
                width,
                &tr.t(label),
                Control::Margin(slot),
                out,
                |ui, w| {
                    if let Some(next) =
                        self.slider(ui, w, value, 0.0..=0.4, ValueKind::Percent, enabled)
                    {
                        edits.push(Edit::Margin(*index, next));
                    }
                },
            );
        }
        self.problem(ui, width, Field::Margins);
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    fn background_group(&self, ui: &mut egui::Ui, width: f32, out: &mut Out) {
        let draft = self.state.draft;
        let enabled = !self.state.locked;
        let tr = self.tr;
        self.heading(ui, width, "template-group-background");
        let mut edits = Vec::new();
        self.row(
            ui,
            width,
            &tr.t("template-background"),
            Control::Background,
            out,
            |ui, w| {
                let none = tr.t("template-background-none");
                let current = draft.background.map(|patmos_core::MediaKey(raw)| raw);
                let shown = match current {
                    None => none.clone(),
                    Some(id) => self
                        .state
                        .media
                        .iter()
                        .find(|media| media.id == id)
                        .map_or_else(
                            || tr.t("template-background-missing"),
                            |media| media.name.clone(),
                        ),
                };
                let options: Vec<String> = std::iter::once(none.clone())
                    .chain(self.state.media.iter().map(|media| media.name.clone()))
                    .collect();
                let selected = match current {
                    None => Some(0),
                    Some(id) => self
                        .state
                        .media
                        .iter()
                        .position(|media| media.id == id)
                        .map(|index| index + 1),
                };
                let picked = patmos_kit::select(
                    ui,
                    self.metrics,
                    "text-models-background",
                    patmos_kit::Select::new(&shown, &options)
                        .selected(selected)
                        .enabled(enabled)
                        .width(patmos_kit::Width::Fixed(w / self.metrics.scale)),
                )
                .intent;
                if let Some(patmos_kit::SelectIntent::Pick(index)) = picked {
                    edits.push(Edit::Background(
                        index
                            .checked_sub(1)
                            .and_then(|at| self.state.media.get(at))
                            .map(|media| media.id),
                    ));
                }
            },
        );
        self.problem(ui, width, Field::Background);
        self.row(
            ui,
            width,
            &tr.t("template-dim"),
            Control::Dim,
            out,
            |ui, w| {
                if let Some(next) =
                    self.slider(ui, w, draft.dim, 0.0..=0.9, ValueKind::Dim, enabled)
                {
                    edits.push(Edit::Dim(next));
                }
            },
        );
        self.problem(ui, width, Field::Dim);
        out.intents.extend(edits.into_iter().map(Intent::Edit));
    }

    // The slide ------------------------------------------------------------------------------

    fn preview(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        let metrics = self.metrics;
        let gap = self.gap();
        let state = self.state;
        let labels = [
            self.tr.t("template-preview-short"),
            self.tr.t("template-preview-long"),
        ];
        let refs = [labels[0].as_str(), labels[1].as_str()];
        let mut bar = at(
            ui,
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), self.button_h())),
            "text-models-sample",
        );
        let grid = patmos_kit::choice_grid(
            &mut bar,
            metrics,
            "text-models-sample-grid",
            patmos_kit::ChoiceGrid {
                labels: &refs,
                selected: Some(usize::from(state.long_sample)),
                columns: 2,
                enabled: true,
                width: (rect.width() / metrics.scale).min(MODE_GRID_W),
            },
        );
        for (index, cell) in grid_rects(grid.rect, 2, 2, metrics).into_iter().enumerate() {
            out.controls.push((
                if index == 0 {
                    Control::Short
                } else {
                    Control::Long
                },
                cell,
            ));
        }
        if let Some(patmos_kit::ChoiceIntent::Choose(index)) = grid.intent {
            out.intents.push(Intent::LongSample(index == 1));
        }
        let caption_h = metrics.px(THUMB_CAPTION_H);
        let stage_area = Rect::from_min_max(
            Pos2::new(rect.left(), grid.rect.bottom() + gap),
            Pos2::new(
                rect.right(),
                (rect.bottom() - caption_h - gap).max(grid.rect.bottom() + gap),
            ),
        );
        let size = fit_aspect(stage_area.size(), output_aspect(state.output_size));
        if size.x <= 0.0 || size.y <= 0.0 {
            return;
        }
        let stage = Rect::from_min_size(stage_area.min, size);
        let sample = if state.long_sample {
            fitted_long_sample(ui, self.tr, state.draft, size)
        } else {
            self.tr.t("template-sample-short")
        };
        let frame_px = match state.output_size {
            Some([width, height]) if width > 0 && height > 0 => [width, height],
            _ => [1920, 1080],
        };
        paint_slide_preview(
            ui,
            stage,
            &sample,
            state.draft,
            state.picture,
            state.picture_encaixe,
            state.picture_pixels,
            frame_px,
            metrics.radius(patmos_kit::radius::LG),
        );
        let caption = preview_caption_text(
            self.tr,
            ui.painter(),
            state.draft,
            state.output_size,
            &sample,
        );
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(
                Pos2::new(stage.left(), stage.bottom() + gap),
                Vec2::new(rect.width(), caption_h),
            ),
            &caption,
            patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        out.slide = Some(stage);
        out.sample = sample;
    }
}

#[cfg(test)]
mod tests;
