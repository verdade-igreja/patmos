//! Position bar: a slim upright track whose thumb shows which rows of a list are in view.
//!
//! The outer rectangle is the allocated box. The thumb's length and place do not change it.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Pos2, Rect, Vec2};

use super::draw;
use super::tokens::{radius, size, space};
use super::{Metrics, Response};

/// Width of the position bar at scale 1.
pub const BAR_W: f32 = 16.0;
/// Painted track, centred in [`BAR_W`].
const TRACK_W: f32 = space::XS;
/// Painted thumb. All of [`BAR_W`] grabs it.
const THUMB_W: f32 = space::SM;
/// Shortest thumb, so it stays easy to grab.
const THUMB_MIN: f32 = size::CONTROL_SM;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionBarIntent {
    /// The first visible step the user asked for.
    Set(usize),
}

/// Slim track beside the rows it moves. Its thumb goes down as later rows show. Input is plain counts; the bar does not know the list.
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
    /// Height at scale 1.
    pub height: f32,
    pub enabled: bool,
}

/// Last first-step the thumb can sit on. Zero when everything is visible.
fn last_first(total: usize, visible: usize) -> usize {
    total.saturating_sub(visible)
}

fn live(bar: PositionBar<'_>) -> bool {
    bar.enabled && last_first(bar.total, bar.visible) > 0
}

fn thumb_height(metrics: Metrics, height: f32, total: usize, visible: usize) -> f32 {
    let share = if total == 0 {
        1.0
    } else {
        (visible.min(total) as f32) / (total as f32)
    };
    (height * share)
        .max(metrics.px(THUMB_MIN))
        .min(height.max(1.0))
}

fn step_at(pos_y: f32, rect: Rect, thumb_h: f32, last: usize) -> usize {
    let travel = (rect.height() - thumb_h).max(0.0);
    if travel <= 0.0 || last == 0 {
        return 0;
    }
    let top = (pos_y - thumb_h * 0.5).clamp(rect.top(), rect.bottom() - thumb_h);
    let t = ((top - rect.top()) / travel).clamp(0.0, 1.0);
    (t * last as f32).round() as usize
}

pub fn position_bar(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    bar: PositionBar<'_>,
) -> Response<PositionBarIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(BAR_W), metrics.px(bar.height));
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
        let thumb_h = thumb_height(metrics, rect.height(), bar.total, bar.visible);
        let travel = (rect.height() - thumb_h).max(0.0);
        let t = if last == 0 {
            0.0
        } else {
            first as f32 / last as f32
        };
        let theme = ui.theme();
        let track =
            Rect::from_center_size(rect.center(), Vec2::new(metrics.px(TRACK_W), rect.height()));
        let thumb = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + travel * t + thumb_h * 0.5),
            Vec2::new(metrics.px(THUMB_W), thumb_h),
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
        // Everything in view: the room stays, with nothing in it.
        if last > 0 {
            let corner = metrics.radius(radius::SM);
            ui.painter()
                .rect_filled(track, corner, theme.border.control);
            ui.painter().rect_filled(thumb, corner, fill);
        }
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::SM), &state);
        let intent = if enabled && (response.clicked() || response.dragged()) {
            response
                .interact_pointer_pos()
                .map(|pos| PositionBarIntent::Set(step_at(pos.y, rect, thumb_h, last)))
        } else if state.focused {
            let delta = ui.input(|input| {
                i32::from(input.key_pressed(egui::Key::ArrowDown))
                    - i32::from(input.key_pressed(egui::Key::ArrowUp))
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
