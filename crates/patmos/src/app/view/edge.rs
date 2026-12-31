//! A minimized side panel: a narrow bar at the window's edge with its name and a button that
//! opens it. A click anywhere on it opens it too. Its rectangle does not depend on what is on
//! air ([`super::shell::regions`]).

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Vec2};
use patmos_kit::{Icon, IconButton, Metrics, TextRole, ThemeExt, Variant, size, space};

/// Width of the bar, at scale 1.
pub(super) const EDGE_W: f32 = 36.0;
/// The amber line of Programa's bar while something is on air.
const LIVE_W: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

pub(super) struct Edge<'a> {
    pub side: Side,
    pub name: &'a str,
    /// The tip of the button.
    pub open: &'a str,
    /// The church sees something: the bar's inner edge is amber.
    pub on_air: bool,
    /// Checklist items left. `None` without a checklist.
    pub left: Option<usize>,
}

/// Draws the bar. True when it was clicked.
pub(super) fn show(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, edge: &Edge<'_>) -> bool {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return false;
    }
    let salt = match edge.side {
        Side::Left => "edge-left",
        Side::Right => "edge-right",
    };
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(salt).max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let ui = &mut child;
    let theme = ui.theme();
    // Under the button, which takes its own click.
    let bar = ui
        .interact(rect, ui.scope_id().with("bar"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    patmos_kit::name_button(&bar, edge.open);
    let fill = if bar.hovered() {
        theme.surface.card
    } else {
        theme.surface.panel
    };
    ui.painter().rect_filled(rect, 0, fill);
    let (icon, inner) = match edge.side {
        Side::Left => (Icon::CaretRight, rect.right() - 0.5),
        Side::Right => (Icon::CaretLeft, rect.left() + 0.5),
    };
    ui.painter().vline(
        inner,
        rect.y_range(),
        egui::Stroke::new(1.0, theme.border.subtle),
    );
    if edge.on_air {
        let width = metrics.px(LIVE_W);
        let left = match edge.side {
            Side::Left => rect.right() - width,
            Side::Right => rect.left(),
        };
        let line =
            Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(width, rect.height()));
        ui.painter().rect_filled(line, 0, theme.emphasis);
    }

    let head = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), metrics.px(super::centre::HEADER_H)),
    );
    let button = Rect::from_center_size(head.center(), Vec2::splat(metrics.px(size::CONTROL)));
    let mut place = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("open")
            .max_rect(button)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let pressed = IconButton::new(icon, edge.open)
        .variant(Variant::Ghost)
        .show(&mut place, metrics, "open")
        .intent
        .is_some();

    let count_h = edge.left.map_or(0.0, |_| metrics.px(size::ROW));
    let count = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - count_h), rect.max);
    let name_top = head.bottom() + metrics.space(space::MD);
    let room = (count.top() - metrics.space(space::SM) - name_top).max(0.0);
    let font = metrics.strong(TextRole::Body);
    let name = patmos_kit::ellipsize(ui, edge.name, font.clone(), room);
    let galley = ui
        .painter()
        .layout_no_wrap(name, font, Color32::PLACEHOLDER);
    let at = Pos2::new(rect.center().x + galley.size().y * 0.5, name_top);
    ui.painter().add(
        egui::epaint::TextShape::new(at, galley, theme.text.soft)
            .with_angle(std::f32::consts::FRAC_PI_2),
    );
    if let Some(left) = edge.left {
        let half = count.height() * 0.5;
        let mark = Rect::from_min_size(count.min, Vec2::new(count.width(), half));
        let number = mark.translate(Vec2::new(0.0, half));
        let (icon, colour) = if left == 0 {
            (Icon::Check, theme.status.good)
        } else {
            (Icon::ListChecks, theme.text.soft)
        };
        patmos_kit::paint_icon(ui, mark, icon, metrics, colour);
        patmos_kit::paint_text(
            ui,
            number,
            &left.to_string(),
            metrics.font(TextRole::Small),
            colour,
            Align2::CENTER_CENTER,
        );
    }
    bar.clicked() || pressed
}
