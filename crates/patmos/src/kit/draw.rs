//! Shared painting. Widget rectangles are allocated by the caller; text is ellipsized into them.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use super::Metrics;
use super::tokens::{
    ACCENT, ACCENT_BG, CONTROL, CONTROL_BORDER, DIM, EMPHASIS, HOVER, TEXT, WARM_FILL, border, size,
};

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

/// The face of a control under the pointer's fade: only colours change with state.
pub(crate) fn face_state(enabled: bool, on: bool, warm: bool, state: &State) -> Face {
    face(enabled, on, warm, false).mix(face(enabled, on, warm, true), state.hover_t)
}

pub(crate) fn face(enabled: bool, on: bool, warm: bool, hovered: bool) -> Face {
    if !enabled {
        return Face {
            fill: CONTROL,
            border: CONTROL_BORDER,
            text: DIM,
            mark: DIM,
        };
    }
    let (fill, border, mark) = if on && warm {
        (
            if hovered {
                lighten(WARM_FILL)
            } else {
                WARM_FILL
            },
            EMPHASIS,
            EMPHASIS,
        )
    } else if on {
        (
            if hovered {
                lighten(ACCENT_BG)
            } else {
                ACCENT_BG
            },
            ACCENT,
            ACCENT,
        )
    } else if hovered {
        (HOVER, CONTROL_BORDER, TEXT)
    } else {
        (CONTROL, CONTROL_BORDER, TEXT)
    };
    Face {
        fill,
        border,
        text: TEXT,
        mark,
    }
}

pub(crate) fn lighten(color: Color32) -> Color32 {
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

pub(crate) fn ellipsize(ui: &egui::Ui, text: &str, font: FontId, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    let width_of = |value: &str| -> f32 {
        ui.painter()
            .layout_no_wrap(value.to_owned(), font.clone(), TEXT)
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

pub(crate) fn paint_text(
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

pub(crate) enum ClickKind {
    None,
    Single,
    Double,
}

/// What one frame says about a control: the one source of hover, press, focus and click.
pub(crate) struct State {
    pub response: egui::Response,
    enabled: bool,
    #[allow(dead_code, reason = "read by the component tickets that follow")]
    pub hovered: bool,
    #[allow(dead_code, reason = "read by the component tickets that follow")]
    pub pressed: bool,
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
            hovered: false,
            pressed: false,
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
        hovered,
        pressed: enabled && response.is_pointer_button_down_on(),
        focused: enabled && response.has_focus(),
        hover_t,
        enabled,
        response,
    }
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
            Stroke::new(metrics.px(size::FOCUS_RING), border::FOCUS),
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

pub(crate) fn menu_mark(painter: &egui::Painter, rect: Rect, color: Color32) {
    let radius = (rect.height() * 0.07).clamp(1.5, 2.25);
    let step = radius * 3.0;
    let center = rect.center();
    for dx in [-step, 0.0, step] {
        painter.circle_filled(Pos2::new(center.x + dx, center.y), radius, color);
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

pub(crate) fn play_mark(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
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
