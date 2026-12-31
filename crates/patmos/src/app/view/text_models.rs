//! "Aparência da letra": the text models as a page over the middle column.
//!
//! The header has the title and "•••" (Duplicar, Excluir). Under it the models are chips, with a
//! dashed "+ Novo" and the chosen one's use ("Rodapé · usado por 3 músicas"). The preview is the
//! largest thing on the page, with "Verso curto / Verso longo" under it. The inspector at the
//! right opens one group at a time; each closed group shows a summary. The foot says what was
//! saved and holds "Pronto". Every change is saved by itself; Ctrl+Z gives it back. See
//! `docs/design/08-text-look/notes.md`.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never reads the application.
//! A question ("delete this model?", "discard the changes?") is a dialog over the window.

use patmos_kit::ThemeExt;
use std::ops::RangeInclusive;

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use patmos_core::{Align, FontFamily, Rgba, Template, VerticalPosition};

// Helpers shared with the old editor, reached by a relative path (the kit test keeps views from
// naming the application).
use super::super::template_editor::{
    ValueKind, fit_aspect, fitted_long_sample, format_value, from_color32, output_aspect,
    paint_slide_preview, parse_value, to_color32,
};
use super::page::Parts;
use crate::i18n::Tr;
use patmos_kit::{
    self, Button, Confirm as Question, Icon, IconButton, Metrics, TextRole, Variant, Width, place,
    radius, size, space,
};

const MODEL_LABEL_W: f32 = 100.0;
const MODEL_VALUE_W: f32 = 72.0;
const MODEL_SLIDER_MIN: f32 = 48.0;
const MODEL_SWATCH_W: f32 = 44.0;
/// A model chip and the dashed "+ Novo".
const CHIP_H: f32 = 28.0;
const NEW_W: f32 = 96.0;
/// The chips take at most this share of their row; the caption gets the rest.
const CHIPS_SHARE: f32 = 0.6;
/// The preview's share of the body, left of the inspector.
const PREVIEW_SHARE: f32 = 0.55;
/// "Verso curto · Verso longo" under the preview.
const SAMPLE_W: f32 = 220.0;
/// A group's header in the inspector.
const GROUP_H: f32 = 38.0;
const PRONTO_W: f32 = 132.0;
/// "Mudar só quando eu terminar" with its switch.
const HOLD_W: f32 = 250.0;
const MENU_W: f32 = 200.0;
const DASH: f32 = 4.0;
const DASH_GAP: f32 = 3.0;

/// A saved model in the chips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelEntry {
    pub id: i64,
    pub name: String,
    /// How many songs use it as their text model.
    pub songs: usize,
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

/// A group of the inspector. One is open at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Group {
    Text,
    Colors,
    Outline,
    Position,
    Background,
}

impl Group {
    pub(crate) const ALL: [Self; 5] = [
        Self::Text,
        Self::Colors,
        Self::Outline,
        Self::Position,
        Self::Background,
    ];

    fn title_id(self) -> &'static str {
        match self {
            Self::Text => "template-group-text",
            Self::Colors => "template-group-colors",
            Self::Outline => "text-look-group-outline",
            Self::Position => "template-group-position",
            Self::Background => "template-group-background",
        }
    }

    /// The group a problem's control is in, so the page can open it.
    pub(crate) fn of(field: Field) -> Self {
        match field {
            Field::Name
            | Field::Font
            | Field::Bold
            | Field::Uppercase
            | Field::Size
            | Field::Wrap
            | Field::LineHeight
            | Field::MaxLines => Self::Text,
            Field::Color | Field::Emphasis => Self::Colors,
            Field::Outline | Field::Shadow => Self::Outline,
            Field::Position | Field::Align | Field::Margins => Self::Position,
            Field::Background | Field::Dim => Self::Background,
        }
    }
}

/// What the operator is asked before something is lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    Delete {
        name: String,
    },
    /// The draft cannot be saved (`new`: it was never saved): leaving drops it.
    Discard {
        new: bool,
    },
}

pub(crate) struct State<'a> {
    /// There is a change "Desfazer" can take back.
    pub can_undo: bool,
    pub models: &'a [ModelEntry],
    /// The saved model the draft belongs to. `None` while the draft is a new one.
    pub chosen: Option<i64>,
    /// The name of the unsaved draft, shown as the first chip and chosen.
    pub new_name: Option<&'a str>,
    pub draft: &'a Template,
    /// What the outline and the shadow are set to while they are off, so turning them on again
    /// brings the last values back.
    pub outline: (f32, Rgba),
    pub shadow: ([f32; 2], f32, Rgba),
    /// "Padrão": nothing can be changed or deleted.
    pub locked: bool,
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
    /// The open group of the inspector, if any.
    pub group: Option<Group>,
    /// The foot: what was saved, or why not.
    pub status: &'a str,
    pub status_problem: bool,
    /// The look is on the church screen right now.
    pub on_air: bool,
    /// "Mudar só quando eu terminar" is on.
    pub hold: bool,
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
    /// "Desfazer", beside "Voltar": the last change comes back.
    Undo,
    Choose(i64),
    /// The dashed "+ Novo": a copy of the look on screen.
    Create,
    Duplicate,
    /// Ctrl+S: write now instead of after the pause.
    Save,
    Delete,
    Edit(Edit),
    /// `true` is "Verso longo".
    LongSample(bool),
    /// The name field took the focus that [`State::focus_name`] asked for.
    NameFocused,
    /// A group's header: open it, or close it when it is open.
    Group(Option<Group>),
    /// "Mudar só quando eu terminar".
    Hold(bool),
    /// "Pronto".
    Done,
    ConfirmYes,
    ConfirmNo,
}

/// A control the view drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Model(usize),
    Create,
    Caption,
    Dots,
    Group(Group),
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
    Slide,
    Short,
    Long,
    Status,
    Hold,
    Done,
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
/// The names a colour is summarised with: the nearest of these.
const COLOUR_NAMES: [([u8; 3], &str); 10] = [
    ([255, 255, 255], "text-look-colour-white"),
    ([0, 0, 0], "text-look-colour-black"),
    ([128, 128, 128], "text-look-colour-grey"),
    ([255, 220, 0], "text-look-colour-yellow"),
    ([255, 140, 0], "text-look-colour-orange"),
    ([220, 30, 30], "text-look-colour-red"),
    ([230, 100, 170], "text-look-colour-pink"),
    ([130, 60, 200], "text-look-colour-purple"),
    ([30, 90, 230], "text-look-colour-blue"),
    ([30, 170, 60], "text-look-colour-green"),
];

/// The nearest plain name of `colour`, for a closed group's summary.
pub(crate) fn colour_name(tr: &Tr, colour: Rgba) -> String {
    let [r, g, b, _] = colour.0;
    let distance = |[cr, cg, cb]: [u8; 3]| {
        let d = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        d(r, cr) + d(g, cg) + d(b, cb)
    };
    let id = COLOUR_NAMES
        .iter()
        .min_by_key(|(rgb, _)| distance(*rgb))
        .map_or("text-look-colour-white", |(_, id)| id);
    tr.t(id)
}

/// What a closed group says about the draft.
pub(crate) fn summary(tr: &Tr, state: &State<'_>, group: Group) -> String {
    let draft = state.draft;
    let joined = |parts: Vec<String>| parts.join(" · ");
    match group {
        Group::Text => {
            let font = FONTS
                .iter()
                .find(|(font, _)| *font == draft.font)
                .map_or_else(String::new, |(_, id)| tr.t(id));
            joined(vec![
                font,
                format_value(tr, ValueKind::Size, f64::from(draft.size)),
            ])
        }
        Group::Colors => joined(vec![
            colour_name(tr, draft.color),
            colour_name(tr, draft.emphasis_color),
        ]),
        Group::Outline => {
            let mut parts = Vec::new();
            if let Some((width, _)) = draft.outline {
                parts.push(format_value(tr, ValueKind::Percent, f64::from(width)));
            }
            if draft.shadow.is_some() {
                parts.push(tr.t("text-look-shadow-on"));
            }
            if parts.is_empty() {
                parts.push(tr.t("text-look-off"));
            }
            joined(parts)
        }
        Group::Position => {
            let place = POSITIONS
                .iter()
                .find(|(value, _)| *value == draft.position)
                .map_or_else(String::new, |(_, id)| tr.t(id).to_lowercase());
            let edge = match draft.position {
                VerticalPosition::Top => Some(1),
                VerticalPosition::Bottom => Some(3),
                VerticalPosition::Middle => None,
            };
            let mut parts = vec![place];
            if let Some(edge) = edge {
                parts.push(format_value(
                    tr,
                    ValueKind::Percent,
                    f64::from(draft.margins[edge]),
                ));
            }
            joined(parts)
        }
        Group::Background => match draft.background {
            None => tr.t("template-background-none").to_lowercase(),
            Some(patmos_core::MediaKey(id)) => {
                state.media.iter().find(|media| media.id == id).map_or_else(
                    || tr.t("template-background-missing"),
                    |media| media.name.clone(),
                )
            }
        },
    }
}

/// Draws the page into the frame's header, body and foot.
pub(super) fn show(
    ui: &mut egui::Ui,
    parts: Parts,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::new();
    let draw = Draw { metrics, tr, state };
    draw.show(ui, parts, &mut out);
    out
}

/// The whole page in `rect`, frame included: for the tests.
#[cfg(test)]
pub(crate) fn page(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let framed = super::page::frame_editing(
        ui,
        rect,
        metrics,
        tr,
        super::page::Page::TextLook,
        state.can_undo,
        &tr.t("text-look-title"),
    );
    let mut out = show(ui, framed.parts, metrics, tr, state);
    if framed.back {
        out.intents.push(Intent::Done);
    }
    if framed.undo {
        out.intents.push(Intent::Undo);
    }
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

/// The places of the body. A function of the body, the scale and the chips' widths, never of
/// which model is chosen or which group is open.
struct Places {
    chips: Rect,
    new: Rect,
    caption: Rect,
    preview: Rect,
    inspector: Rect,
    divider: f32,
}

fn chip_width(ui: &egui::Ui, m: Metrics, label: &str) -> f32 {
    // The strong font is the wider one, so the chosen chip fits in the same rectangle.
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            m.strong(TextRole::Small),
            ui.theme().text.primary,
        )
        .size()
        .x
        + m.space(space::LG) * 2.0
}

impl Draw<'_, '_> {
    fn gap(&self) -> f32 {
        self.metrics.px(space::SM)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(size::CONTROL)
    }

    /// The chips' labels: the unsaved draft first, then the saved models.
    fn chip_labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = Vec::new();
        if let Some(name) = self.state.new_name {
            labels.push(name.to_owned());
        }
        labels.extend(self.state.models.iter().map(|model| model.name.clone()));
        labels
    }

    fn places(&self, ui: &egui::Ui, body: Rect, labels: &[String]) -> Places {
        let m = self.metrics;
        let inner = body.shrink(m.space(space::LG));
        let chip = m.px(CHIP_H);
        let gap = m.space(space::SM);
        let chips_w: f32 = labels
            .iter()
            .map(|label| chip_width(ui, m, label) + gap)
            .sum::<f32>()
            .max(0.0);
        let chips_w = chips_w.min(inner.width() * CHIPS_SHARE).max(0.0);
        let chips = Rect::from_min_size(inner.min, Vec2::new(chips_w, chip));
        let new = Rect::from_min_size(
            Pos2::new(chips.right() + gap, inner.top()),
            Vec2::new(m.px(NEW_W), chip),
        );
        let caption = Rect::from_min_max(
            Pos2::new(new.right() + m.space(space::LG), inner.top()),
            Pos2::new(inner.right().max(new.right()), inner.top() + chip),
        );
        let top = (chips.bottom() + m.space(space::MD)).min(inner.bottom());
        let split = m.space(space::LG);
        let preview_w = ((inner.width() - split) * PREVIEW_SHARE).max(0.0);
        let preview = Rect::from_min_max(
            Pos2::new(inner.left(), top),
            Pos2::new(inner.left() + preview_w, inner.bottom()),
        );
        let inspector = Rect::from_min_max(
            Pos2::new(preview.right() + split, top),
            Pos2::new(inner.right().max(preview.right() + split), inner.bottom()),
        );
        Places {
            chips,
            new,
            caption,
            preview,
            inspector,
            divider: preview.right() + split / 2.0,
        }
    }

    fn show(&self, ui: &mut egui::Ui, parts: Parts, out: &mut Out) {
        if let Some(confirm) = &self.state.confirm {
            self.confirm(ui, confirm, out);
        }
        // Ctrl/Cmd+S writes now. Everything is written by itself after a pause anyway.
        let shortcut =
            ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        if shortcut && !self.state.locked {
            out.intents.push(Intent::Save);
        }
        self.header(ui, parts.header, out);
        self.foot(ui, parts.foot, out);
        let body = parts.body;
        if body.width() <= 0.0 || body.height() <= 0.0 {
            return;
        }
        let labels = self.chip_labels();
        let places = self.places(ui, body, &labels);
        self.chips(ui, &places, &labels, out);
        ui.painter().vline(
            places.divider,
            places.inspector.y_range(),
            Stroke::new(1.0, ui.theme().border.subtle),
        );
        self.preview(ui, places.preview, out);
        self.inspector(ui, places.inspector, out);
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

    // The header and the foot -----------------------------------------------------------------

    /// "•••" at the right of the header: Duplicar and Excluir.
    fn header(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let m = self.metrics;
        let tr = self.tr;
        let control = self.button_h();
        let dots = Rect::from_min_size(
            Pos2::new(
                rect.right() - m.space(space::LG) - control,
                rect.center().y - control / 2.0,
            ),
            Vec2::splat(control),
        );
        let more = tr.t("song-page-more");
        let mut at = place(ui, dots, "text-look-dots");
        let clicked = IconButton::new(Icon::Dots, &more)
            .variant(Variant::Ghost)
            .show(&mut at, m, "text-look-dots")
            .intent
            .is_some();
        out.controls.push((Control::Dots, dots));
        let popup = egui::Popup::new(
            ui.scope_id().with("text-look-menu"),
            ui.ctx().clone(),
            dots,
            ui.layer_id(),
        )
        .align(egui::RectAlign::BOTTOM_END)
        .gap(m.space(space::XS))
        .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let duplicate = tr.t("template-duplicate");
        let delete = tr.t("template-delete");
        let can_delete = self.state.can_delete;
        let mut picked = None;
        let theme = ui.theme();
        let _ = patmos_kit::Menu::new(MENU_W).show(popup, m, &theme, |body| {
            if body.item(&duplicate).show().intent.is_some() {
                picked = Some(Intent::Duplicate);
                body.close();
            }
            if body
                .item(&delete)
                .enabled(can_delete)
                .danger(true)
                .show()
                .intent
                .is_some()
            {
                picked = Some(Intent::Delete);
                body.close();
            }
        });
        out.intents.extend(picked);
    }

    /// What was saved, and "Pronto".
    fn foot(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let m = self.metrics;
        let theme = ui.theme();
        let pad = m.space(space::LG);
        let inner = rect.shrink2(Vec2::new(pad, 0.0));
        let control = self.button_h();
        let pronto = Rect::from_min_size(
            Pos2::new(
                inner.right() - m.px(PRONTO_W),
                rect.center().y - control / 2.0,
            ),
            Vec2::new(m.px(PRONTO_W), control),
        );
        // The switch's place is kept whether it shows or not.
        let switch = Rect::from_min_size(
            Pos2::new(pronto.left() - pad - m.px(HOLD_W), pronto.top()),
            Vec2::new(m.px(HOLD_W), control),
        );
        let status = Rect::from_min_max(inner.min, Pos2::new(switch.left() - pad, inner.bottom()));
        if self.state.on_air || self.state.hold {
            let label = self.tr.t("on-air-hold");
            let mut at = place(ui, switch, "text-look-hold");
            let hold = patmos_kit::switch(
                &mut at,
                m,
                "text-look-hold",
                patmos_kit::Switch {
                    label: &label,
                    on: self.state.hold,
                    enabled: true,
                    width: HOLD_W,
                },
            );
            if hold.intent.is_some() {
                out.intents.push(Intent::Hold(!self.state.hold));
            }
            out.controls.push((Control::Hold, switch));
        }
        let font = m.font(TextRole::Small);
        let line = patmos_kit::ellipsize(ui, self.state.status, font.clone(), status.width());
        let ink = if self.state.status_problem {
            theme.tones.danger.fill
        } else {
            theme.text.muted
        };
        // On air the tag takes the place of "Salvo"; a problem still says why.
        if (self.state.on_air || self.state.hold) && !self.state.status_problem {
            let id = if self.state.hold {
                "on-air-held"
            } else {
                "on-air-edit"
            };
            super::page::air_tag(ui, status, m, &self.tr.t(id));
        } else {
            patmos_kit::paint_text(ui, status, &line, font, ink, Align2::LEFT_CENTER);
        }
        out.controls.push((Control::Status, status));
        let label = self.tr.t("song-page-done");
        let mut at = place(ui, pronto, "text-look-done");
        if Button::new(&label)
            .variant(Variant::Default)
            .key("Esc")
            .width(Width::Fixed(PRONTO_W))
            .show(&mut at, m, "text-look-done")
            .intent
            .is_some()
        {
            out.intents.push(Intent::Done);
        }
        out.controls.push((Control::Done, pronto));
    }

    // The chips ----------------------------------------------------------------------------------

    fn chips(&self, ui: &mut egui::Ui, places: &Places, labels: &[String], out: &mut Out) {
        let m = self.metrics;
        let state = self.state;
        let offset = usize::from(state.new_name.is_some());
        let chosen = match state.new_name {
            Some(_) => Some(0),
            None => state
                .models
                .iter()
                .position(|model| Some(model.id) == state.chosen)
                .map(|index| index + offset),
        };
        let gap = m.space(space::SM);
        let mut strip = place(ui, places.chips, "text-look-chips");
        let mut pressed = None;
        let mut rects = Vec::new();
        egui::ScrollArea::horizontal()
            .id_salt("text-look-chips-scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut strip, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                ui.horizontal(|ui| {
                    for (index, label) in labels.iter().enumerate() {
                        let size = Vec2::new(chip_width(ui, m, label), m.px(CHIP_H));
                        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                        patmos_kit::name_button(&response, label.to_string());
                        super::song_page::chip(
                            ui,
                            rect,
                            m,
                            label,
                            Some(index) == chosen,
                            response.hovered(),
                        );
                        if response.clicked() {
                            pressed = Some(index);
                        }
                        rects.push(rect);
                    }
                });
            });
        for (index, rect) in rects.into_iter().enumerate() {
            if index >= offset {
                out.controls
                    .push((Control::Model(index - offset), rect.intersect(places.chips)));
            }
        }
        if let Some(index) = pressed
            && index >= offset
            && let Some(model) = state.models.get(index - offset)
            && Some(model.id) != state.chosen
        {
            out.intents.push(Intent::Choose(model.id));
        }
        // "+ Novo": dashed, a copy of the look on screen.
        let response = ui.interact(
            places.new,
            ui.scope_id().with("text-look-new"),
            Sense::click(),
        );
        let theme = ui.theme();
        if response.hovered() {
            ui.painter().rect_filled(
                places.new,
                egui::CornerRadius::same(m.radius(radius::MD)),
                theme.surface.hover,
            );
        }
        let edge = places.new.shrink(0.5);
        let points = [
            edge.left_top(),
            edge.right_top(),
            edge.right_bottom(),
            edge.left_bottom(),
            edge.left_top(),
        ];
        ui.painter().extend(Shape::dashed_line(
            &points,
            Stroke::new(1.0, theme.border.control),
            m.px(DASH),
            m.px(DASH_GAP),
        ));
        patmos_kit::name_button(&response, self.tr.t("text-look-new"));
        let new_label = format!("+  {}", self.tr.t("text-look-new"));
        patmos_kit::paint_text(
            ui,
            places.new,
            &new_label,
            m.strong(TextRole::Small),
            theme.text.soft,
            Align2::CENTER_CENTER,
        );
        if response.clicked() {
            out.intents.push(Intent::Create);
        }
        out.controls.push((Control::Create, places.new));
        // The chosen model and how many songs use it.
        let caption = match (state.new_name, chosen) {
            (Some(name), _) => name.to_owned(),
            (None, Some(_)) => state
                .models
                .iter()
                .find(|model| Some(model.id) == state.chosen)
                .map(|model| {
                    let used = self.tr.t_count("text-look-used-by", model.songs);
                    format!("{} · {used}", model.name)
                })
                .unwrap_or_default(),
            (None, None) => String::new(),
        };
        let font = m.font(TextRole::Small);
        let line = patmos_kit::ellipsize(ui, &caption, font.clone(), places.caption.width());
        patmos_kit::paint_text(
            ui,
            places.caption,
            &line,
            font,
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        out.controls.push((Control::Caption, places.caption));
    }

    // The inspector ------------------------------------------------------------------------------

    fn inspector(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let m = self.metrics;
        let state = self.state;
        let width = rect.width() - m.space(space::SM) * 2.0;
        let mut child = place(ui, rect, "text-look-inspector");
        patmos_kit::scroll_y(&mut child, "text-look-inspector-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if state.locked {
                let text = self.tr.t("text-models-locked");
                let galley = ui.painter().layout(
                    text,
                    m.font(TextRole::Small),
                    ui.theme().text.muted,
                    width,
                );
                let (at, _) = ui.allocate_exact_size(
                    Vec2::new(width, galley.size().y + m.space(space::SM)),
                    Sense::hover(),
                );
                ui.painter()
                    .galley(at.left_top(), galley, ui.theme().text.muted);
            }
            for group in Group::ALL {
                let open = state.group == Some(group);
                self.group_header(ui, width, group, open, out);
                if open {
                    ui.add_space(self.gap());
                    match group {
                        Group::Text => self.text_group(ui, width, out),
                        Group::Colors => self.colour_group(ui, width, out),
                        Group::Outline => {
                            self.outline_group(ui, width, out);
                            self.shadow_group(ui, width, out);
                        }
                        Group::Position => self.position_group(ui, width, out),
                        Group::Background => self.background_group(ui, width, out),
                    }
                }
                let (line, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
                ui.painter().hline(
                    line.x_range(),
                    line.center().y,
                    Stroke::new(1.0, ui.theme().border.subtle),
                );
            }
        });
    }

    /// A group's title, its summary and the chevron. Pressing it opens the group, or closes it.
    fn group_header(&self, ui: &mut egui::Ui, width: f32, group: Group, open: bool, out: &mut Out) {
        let m = self.metrics;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, m.px(GROUP_H)), Sense::click());
        patmos_kit::name_button(&response, self.tr.t(group.title_id()));
        let theme = ui.theme();
        if response.hovered() {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(m.radius(radius::SM)),
                theme.surface.hover,
            );
        }
        let icon = m.px(size::ICON);
        let chevron = Rect::from_center_size(
            Pos2::new(
                rect.right() - icon / 2.0 - m.space(space::XS),
                rect.center().y,
            ),
            Vec2::splat(icon),
        );
        patmos_kit::paint_icon(
            ui,
            chevron,
            if open {
                Icon::CaretDown
            } else {
                Icon::CaretRight
            },
            m,
            theme.text.soft,
        );
        let title_font = m.strong(TextRole::Body);
        let title = self.tr.t(group.title_id());
        let title_w = ui
            .painter()
            .layout_no_wrap(title.clone(), title_font.clone(), theme.text.primary)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            rect,
            &title,
            title_font,
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let summary_rect = Rect::from_min_max(
            Pos2::new(rect.left() + title_w + m.space(space::LG), rect.top()),
            Pos2::new(
                (chevron.left() - m.space(space::SM)).max(rect.left() + title_w),
                rect.bottom(),
            ),
        );
        let font = m.font(TextRole::Small);
        let text = summary(self.tr, self.state, group);
        let line = patmos_kit::ellipsize(ui, &text, font.clone(), summary_rect.width());
        patmos_kit::paint_text(
            ui,
            summary_rect,
            &line,
            font,
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
        if response.clicked() {
            out.intents
                .push(Intent::Group(if open { None } else { Some(group) }));
        }
        out.controls.push((Control::Group(group), rect));
    }

    /// A kit button filling `ui`'s width. Returns whether it was pressed and its rectangle.
    #[allow(dead_code)]
    fn button(
        &self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        button: Button<'_>,
    ) -> (bool, Rect) {
        let response = button.width(Width::Fill).show(ui, self.metrics, id);
        (response.intent.is_some(), response.rect)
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
            metrics.font(TextRole::Small),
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
        patmos_kit::captioned(&mut child, label, |child| add(child, control_rect.width()));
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
        let slid = ui.add_enabled(enabled, slider);
        patmos_kit::name_by_caption(ui, &slid);
        if slid.changed() {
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
        let dragged = ui.add_enabled(enabled, drag);
        patmos_kit::name_by_caption(ui, &dragged);
        if dragged.changed() {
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
                item_enabled: &[],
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

    // The slide ----------------------------------------------------------------------------------

    /// The slide, as large as the column lets it be, and "Verso curto · Verso longo" under it.
    fn preview(&self, ui: &mut egui::Ui, rect: Rect, out: &mut Out) {
        let m = self.metrics;
        let gap = self.gap();
        let state = self.state;
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let bar_h = self.button_h();
        let stage_area = Rect::from_min_max(
            rect.min,
            Pos2::new(rect.right(), (rect.bottom() - bar_h - gap).max(rect.top())),
        );
        let size = fit_aspect(stage_area.size(), output_aspect(state.output_size));
        if size.x > 0.0 && size.y > 0.0 {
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
                m.radius(radius::LG),
            );
            out.controls.push((Control::Slide, stage));
            out.slide = Some(stage);
            out.sample = sample;
        }
        let bar_top = out.slide.map_or(stage_area.top(), |stage| stage.bottom()) + gap;
        let labels = [
            self.tr.t("text-look-sample-short"),
            self.tr.t("text-look-sample-long"),
        ];
        let refs = [labels[0].as_str(), labels[1].as_str()];
        let mut bar = place(
            ui,
            Rect::from_min_size(
                Pos2::new(rect.left(), bar_top),
                Vec2::new(rect.width(), bar_h),
            ),
            "text-look-sample",
        );
        let grid = patmos_kit::choice_grid(
            &mut bar,
            m,
            "text-look-sample-grid",
            patmos_kit::ChoiceGrid {
                labels: &refs,
                selected: Some(usize::from(state.long_sample)),
                columns: 2,
                enabled: true,
                item_enabled: &[],
                width: (rect.width() / m.scale).min(SAMPLE_W),
            },
        );
        for (index, cell) in grid_rects(grid.rect, 2, 2, m).into_iter().enumerate() {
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
    }
}

/// The rectangle of every button of a grid drawn at `rect`.
fn grid_rects(rect: Rect, columns: usize, count: usize, metrics: Metrics) -> Vec<Rect> {
    let columns = columns.max(1);
    let gap = metrics.px(space::XS);
    let h = metrics.px(size::CONTROL);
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

#[cfg(test)]
mod tests;
