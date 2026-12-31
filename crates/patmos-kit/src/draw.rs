//! Shared painting. Widget rectangles are allocated by the caller; text is ellipsized into them.

use super::ThemeExt;
use egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use super::Metrics;
use super::tokens::size;

#[derive(Clone, Copy)]
pub(crate) struct Face {
    pub fill: Color32,
    pub border: Color32,
    pub text: Color32,
    pub mark: Color32,
}

impl Face {
    /// Colour by colour blend from `self` (at 0) to `other` (at 1).
    pub(crate) fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            fill: self.fill.lerp_to_gamma(other.fill, t),
            border: self.border.lerp_to_gamma(other.border, t),
            text: self.text.lerp_to_gamma(other.text, t),
            mark: self.mark.lerp_to_gamma(other.mark, t),
        }
    }
}

pub fn lighten(color: Color32) -> Color32 {
    let [r, g, b, a] = color.to_array();
    let up = |c: u8| c.saturating_add(((255 - u16::from(c)) / 14) as u8);
    Color32::from_rgba_premultiplied(up(r), up(g), up(b), a)
}

pub(crate) fn paint_control(ui: &egui::Ui, rect: Rect, radius: u8, fill: Color32, border: Color32) {
    ui.painter().rect(
        rect,
        CornerRadius::same(radius),
        fill,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
}

pub fn ellipsize(ui: &egui::Ui, text: &str, font: FontId, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    let width_of = |value: &str| -> f32 {
        ui.painter()
            .layout_no_wrap(value.to_owned(), font.clone(), ui.theme().text.primary)
            .size()
            .x
    };
    if width_of(text) <= max_width + 0.5 {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let mut candidate: String = chars.iter().collect();
        candidate.push('…');
        if width_of(&candidate) <= max_width + 0.5 {
            return candidate;
        }
    }
    String::new()
}

pub fn paint_text(
    ui: &egui::Ui,
    rect: Rect,
    text: &str,
    font: FontId,
    color: Color32,
    align: Align2,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let shown = ellipsize(ui, text, font.clone(), rect.width());
    ui.painter()
        .with_clip_rect(rect)
        .text(align.pos_in_rect(&rect), align, shown, font, color);
}

/// Text wrapped to `rect`, as many whole lines as it holds. Returns whether some was cut.
pub(crate) fn paint_wrapped(
    ui: &egui::Ui,
    rect: Rect,
    text: &str,
    font: FontId,
    color: Color32,
) -> bool {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return false;
    }
    let line = ui.fonts_mut(|fonts| fonts.row_height(&font));
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, rect.width());
    job.wrap.max_rows = ((rect.height() / line) as usize).max(1);
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    ui.painter()
        .with_clip_rect(rect)
        .galley(rect.min, galley, color);
    cut
}

pub(crate) enum ClickKind {
    None,
    Single,
    Double,
}

/// What one frame says about a control: the one source of hover, press, focus and click.
pub(crate) struct State {
    pub response: egui::Response,
    enabled: bool,
    pub focused: bool,
    /// 0 to 1, fades in over the style's animation time. Only colours may use it.
    pub hover_t: f32,
}

impl State {
    /// A state for a widget that senses for itself (a text edit): only the focus is known.
    pub(crate) fn focused_only(response: &egui::Response) -> Self {
        Self {
            response: response.clone(),
            enabled: true,
            focused: response.has_focus(),
            hover_t: 0.0,
        }
    }

    pub(crate) fn click(&self) -> ClickKind {
        if !self.enabled {
            ClickKind::None
        } else if self.response.double_clicked() {
            ClickKind::Double
        } else if self.response.clicked() {
            ClickKind::Single
        } else {
            ClickKind::None
        }
    }
}

/// Names, for a screen reader, a rectangle that a view senses and paints itself.
pub fn name_button(response: &egui::Response, label: impl Into<String>) {
    let label = label.into();
    let enabled = response.sense.senses_click();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
}

/// For a rectangle that only takes the pointer, so what is behind it does not: a screen reader
/// is not offered it as something to press.
pub fn not_a_control(response: &egui::Response) {
    response.ctx.accesskit_node_builder(response.id, |node| {
        node.remove_action(egui::accesskit::Action::Click);
        node.remove_action(egui::accesskit::Action::Focus);
    });
}

/// Senses `rect` as a button: pointer, cursor, keyboard focus (Tab, then Space or Enter click)
/// and the accessibility label. A disabled control only hovers, so Tab skips it.
pub(crate) fn interact(
    ui: &egui::Ui,
    rect: Rect,
    id: egui::Id,
    enabled: bool,
    label: &str,
) -> State {
    interact_as(
        ui,
        rect,
        id,
        enabled,
        label,
        Sense::click(),
        egui::Role::Button,
    )
}

pub(crate) fn interact_as(
    ui: &egui::Ui,
    rect: Rect,
    id: egui::Id,
    enabled: bool,
    label: &str,
    sense: Sense,
    role: egui::Role,
) -> State {
    let sense = if enabled { sense } else { Sense::hover() };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(role, enabled, label));
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    let hovered = enabled && response.hovered();
    let hover_t = ui.ctx().animate_bool(id.with("hover"), hovered);
    State {
        focused: enabled && response.has_focus(),
        hover_t,
        enabled,
        response,
    }
}

/// [`allocate_interact`] for a control with a one-line `tip`: what it does while enabled, or
/// why it is dimmed. A dimmed one that says why takes Tab focus, so the reason shows there too,
/// and it still does nothing.
pub(crate) fn allocate_explained(
    ui: &mut egui::Ui,
    size: Vec2,
    enabled: bool,
    label: &str,
    tip: Option<&str>,
) -> (Rect, State) {
    let Some(tip) = tip.filter(|tip| !tip.is_empty()) else {
        return allocate_interact(ui, size, enabled, label);
    };
    if enabled {
        let (rect, state) = allocate_interact(ui, size, true, label);
        state.response.clone().on_hover_text(tip);
        return (rect, state);
    }
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    // Focusable from the first call: egui drops the focus of a widget it sees without it.
    let response = ui.interact(
        rect,
        ui.scope_id().with("hit"),
        Sense::focusable_noninteractive(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, false, label));
    let focused = response.has_focus();
    if focused {
        response.show_tooltip_text(tip);
    } else {
        response.clone().on_hover_text(tip);
    }
    let state = State {
        response,
        enabled: false,
        focused,
        hover_t: 0.0,
    };
    (rect, state)
}

/// Allocates a fixed box in the layout, then makes it interactive.
pub(crate) fn allocate_interact(
    ui: &mut egui::Ui,
    size: Vec2,
    enabled: bool,
    label: &str,
) -> (Rect, State) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let state = interact(ui, rect, ui.scope_id().with("hit"), enabled, label);
    (rect, state)
}

/// The 2 px focus ring. Painted over the border, so it never changes a rectangle.
pub(crate) fn focus_ring(ui: &egui::Ui, metrics: Metrics, rect: Rect, radius: u8, state: &State) {
    if state.focused {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(metrics.px(size::FOCUS_RING), ui.theme().border.focus),
            egui::StrokeKind::Inside,
        );
    }
}

/// Fill, border and the focus ring of one control.
pub(crate) fn paint_state(
    ui: &egui::Ui,
    metrics: Metrics,
    rect: Rect,
    radius: u8,
    face: &Face,
    state: &State,
) {
    paint_control(ui, rect, radius, face.fill, face.border);
    focus_ring(ui, metrics, rect, radius, state);
}

pub(crate) fn in_id<R>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.push_id(id, add).inner
}

pub(crate) fn width_of(ui: &egui::Ui) -> f32 {
    let width = ui.available_width();
    if width.is_finite() {
        width.max(0.0)
    } else {
        ui.max_rect().width().max(0.0)
    }
}

/// A small filled triangle: pointing down when closed, up when open.
pub(crate) fn caret_mark(
    painter: &egui::Painter,
    center: Pos2,
    size: f32,
    up: bool,
    color: Color32,
) {
    let half = size * 0.5;
    let tip = if up { -size * 0.3 } else { size * 0.3 };
    let base = -tip;
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(-half, base),
            center + Vec2::new(half, base),
            center + Vec2::new(0.0, tip),
        ],
        color,
        Stroke::NONE,
    ));
}

pub fn play_mark(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(-size * 0.35, -size * 0.5),
            center + Vec2::new(-size * 0.35, size * 0.5),
            center + Vec2::new(size * 0.55, 0.0),
        ],
        color,
        Stroke::NONE,
    ));
}

/// The one way to give a control a tooltip. It shows after the style's tooltip delay.
pub trait TooltipExt: Sized {
    fn tooltip(self, text: impl Into<egui::WidgetText>) -> Self;
}

impl TooltipExt for egui::Response {
    fn tooltip(self, text: impl Into<egui::WidgetText>) -> Self {
        self.on_hover_text(text)
    }
}

/// A colour a document chose (a template's text colour), from its stored bytes. Screens never
/// write their own colours; this is for data, not for the palette.
pub fn color_from_rgba([red, green, blue, alpha]: [u8; 4]) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}
