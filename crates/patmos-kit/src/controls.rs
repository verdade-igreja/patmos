//! Slider (also the seek bar), switch and segmented control.
//!
//! The outer rectangle is the allocated box. What is typed or how far the thumb sits
//! does not change it.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{self, TextRole, radius, size, space};
use super::{Metrics, Response};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderIntent {
    Set(f32),
}

/// Slider and seek bar. `value` is 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Slider<'a> {
    /// Accessibility label: what it sets.
    pub label: &'a str,
    pub value: f32,
    pub enabled: bool,
    /// Width at scale 1.
    pub width: f32,
}

pub fn slider(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    slider: Slider<'_>,
) -> Response<SliderIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(slider.width), metrics.px(size::CONTROL));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let state = draw::interact_as(
            ui,
            rect,
            ui.scope_id().with("hit"),
            slider.enabled,
            slider.label,
            egui::Sense::click_and_drag(),
            egui::Role::Slider,
        );
        let response = &state.response;
        let pad = metrics.px(space::MD);
        let track = Rect::from_min_size(
            Pos2::new(rect.left() + pad, rect.center().y - metrics.px(2.0)),
            Vec2::new((rect.width() - 2.0 * pad).max(1.0), metrics.px(4.0)),
        );
        ui.painter()
            .rect_filled(track, metrics.radius(2), ui.theme().border.control);
        let value = slider.value.clamp(0.0, 1.0);
        let filled = Rect::from_min_max(
            track.left_top(),
            Pos2::new(track.left() + track.width() * value, track.bottom()),
        );
        let fill = if slider.enabled {
            ui.theme().accent.base
        } else {
            ui.theme().text.disabled
        };
        ui.painter().rect_filled(filled, metrics.radius(2), fill);
        let thumb = Pos2::new(filled.right(), track.center().y);
        ui.painter().circle_filled(thumb, metrics.px(6.0), fill);
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::MD), &state);
        let intent = if slider.enabled && (response.clicked() || response.dragged()) {
            response.interact_pointer_pos().map(|pos| {
                let next = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
                SliderIntent::Set(next)
            })
        } else if state.focused {
            // Arrow keys nudge a focused slider by a twentieth.
            let step = ui.input(|input| {
                f32::from(i8::from(input.key_pressed(egui::Key::ArrowRight)))
                    - f32::from(i8::from(input.key_pressed(egui::Key::ArrowLeft)))
            });
            (step != 0.0).then(|| SliderIntent::Set((value + step * 0.05).clamp(0.0, 1.0)))
        } else {
            None
        };
        Response { rect, intent }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchIntent {
    Toggle,
}

#[derive(Clone, Copy, Debug)]
pub struct Switch<'a> {
    pub label: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Width at scale 1.
    pub width: f32,
}

pub fn switch(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    switch: Switch<'_>,
) -> Response<SwitchIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(switch.width), metrics.px(size::CONTROL));
        let (rect, state) = draw::allocate_interact(ui, size, switch.enabled, switch.label);
        // A screen reader says whether it is on, not only its name.
        ui.ctx().accesskit_node_builder(state.response.id, |node| {
            node.set_role(egui::Role::CheckBox);
            node.set_toggled(switch.on.into());
        });
        let colors = super::buttons::lit_state(switch.enabled, switch.on, false, &state);
        let track = Rect::from_min_size(
            Pos2::new(
                rect.left() + metrics.px(space::MD),
                rect.center().y - metrics.px(10.0),
            ),
            Vec2::new(metrics.px(36.0), metrics.px(20.0)),
        );
        draw::paint_state(ui, metrics, track, metrics.radius(10), &colors, &state);
        let knob_x = if switch.on {
            track.right() - metrics.px(10.0)
        } else {
            track.left() + metrics.px(10.0)
        };
        ui.painter().circle_filled(
            Pos2::new(knob_x, track.center().y),
            metrics.px(7.0),
            colors.text,
        );
        let label = Rect::from_min_max(
            Pos2::new(track.right() + metrics.px(space::SM), rect.top()),
            rect.right_bottom(),
        );
        draw::paint_text(
            ui,
            label,
            switch.label,
            tokens::regular(metrics.px(TextRole::Small.size())),
            colors.text,
            Align2::LEFT_CENTER,
        );
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(SwitchIntent::Toggle),
            },
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentIntent {
    Select(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Segmented<'a> {
    pub labels: &'a [&'a str],
    pub selected: usize,
    pub enabled: bool,
    /// Total width at scale 1.
    pub width: f32,
}

pub fn segmented(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    control: Segmented<'_>,
) -> Response<SegmentIntent> {
    // One joined well with the chosen segment lit: the same look as a one-row choice grid.
    let picked = super::button::choice_grid(
        ui,
        metrics,
        id,
        super::button::ChoiceGrid {
            labels: control.labels,
            selected: Some(control.selected),
            columns: control.labels.len().max(1),
            enabled: control.enabled,
            item_enabled: &[],
            width: control.width,
        },
    );
    Response {
        rect: picked.rect,
        intent: picked
            .intent
            .map(|super::button::ChoiceIntent::Choose(index)| SegmentIntent::Select(index)),
    }
}
