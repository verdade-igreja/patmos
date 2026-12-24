//! Position bar: a slim track whose thumb shows which slice of a list is in view.
//!
//! The outer rectangle is the allocated box. The thumb's length and place do not change it.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Pos2, Rect, Vec2};

use super::draw;
use super::tokens::{radius, size, space};
use super::{Metrics, Response};

/// Height of the position bar at scale 1.
pub const BAR_H: f32 = 16.0;
/// Painted track, centred in [`BAR_H`].
const TRACK_H: f32 = space::XS;
/// Shortest thumb, so it stays easy to grab.
const THUMB_MIN: f32 = size::CONTROL_SM;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionBarIntent {
    /// The first visible step the user asked for.
    Set(usize),
}

/// Slim horizontal track with a thumb. Input is plain counts; the bar does not know the list.
#[derive(Clone, Copy, Debug)]
pub struct PositionBar<'a> {
    /// Accessibility label: what the bar moves.
    pub label: &'a str,
    /// How many steps the list has.
    pub total: usize,
    /// How many steps are on screen.
    pub visible: usize,
    /// First step on screen.
    pub first: usize,
    /// Width at scale 1.
    pub width: f32,
    pub enabled: bool,
}

/// Last first-step the thumb can sit on. Zero when everything is visible.
fn last_first(total: usize, visible: usize) -> usize {
    total.saturating_sub(visible)
}

fn live(bar: PositionBar<'_>) -> bool {
    bar.enabled && last_first(bar.total, bar.visible) > 0
}

fn thumb_width(metrics: Metrics, width: f32, total: usize, visible: usize) -> f32 {
    let share = if total == 0 {
        1.0
    } else {
        (visible.min(total) as f32) / (total as f32)
    };
    (width * share)
        .max(metrics.px(THUMB_MIN))
        .min(width.max(1.0))
}

fn step_at(pos_x: f32, rect: Rect, thumb_w: f32, last: usize) -> usize {
    let travel = (rect.width() - thumb_w).max(0.0);
    if travel <= 0.0 || last == 0 {
        return 0;
    }
    let left = (pos_x - thumb_w * 0.5).clamp(rect.left(), rect.right() - thumb_w);
    let t = ((left - rect.left()) / travel).clamp(0.0, 1.0);
    (t * last as f32).round() as usize
}

pub fn position_bar(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    bar: PositionBar<'_>,
) -> Response<PositionBarIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(bar.width), metrics.px(BAR_H));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let enabled = live(bar);
        let state = draw::interact_as(
            ui,
            rect,
            ui.scope_id().with("hit"),
            enabled,
            bar.label,
            egui::Sense::click_and_drag(),
            egui::Role::Slider,
        );
        let response = &state.response;
        let last = last_first(bar.total, bar.visible);
        let first = bar.first.min(last);
        let thumb_w = thumb_width(metrics, rect.width(), bar.total, bar.visible);
        let travel = (rect.width() - thumb_w).max(0.0);
        let t = if last == 0 {
            0.0
        } else {
            first as f32 / last as f32
        };
        let theme = ui.theme();
        let track =
            Rect::from_center_size(rect.center(), Vec2::new(rect.width(), metrics.px(TRACK_H)));
        ui.painter()
            .rect_filled(track, metrics.radius(radius::SM), theme.border.control);
        let thumb = Rect::from_min_size(
            Pos2::new(rect.left() + travel * t, rect.top()),
            Vec2::new(thumb_w, rect.height()),
        );
        let fill = if !enabled {
            theme.text.disabled
        } else if response.dragged() {
            theme.accent.light
        } else if state.hover_t > 0.0 {
            theme
                .accent
                .base
                .lerp_to_gamma(theme.accent.light, state.hover_t)
        } else {
            theme.accent.base
        };
        ui.painter()
            .rect_filled(thumb, metrics.radius(radius::SM), fill);
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::SM), &state);
        let intent = if enabled && (response.clicked() || response.dragged()) {
            response
                .interact_pointer_pos()
                .map(|pos| PositionBarIntent::Set(step_at(pos.x, rect, thumb_w, last)))
        } else if state.focused {
            let delta = ui.input(|input| {
                i32::from(input.key_pressed(egui::Key::ArrowRight))
                    - i32::from(input.key_pressed(egui::Key::ArrowLeft))
            });
            if delta == 0 {
                None
            } else {
                let next = (first as i32 + delta).clamp(0, last as i32) as usize;
                (next != first).then_some(PositionBarIntent::Set(next))
            }
        } else {
            None
        };
        Response { rect, intent }
    })
}
