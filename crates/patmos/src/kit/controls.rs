//! Text field, slider (also the seek bar), switch and segmented control.
//!
//! The outer rectangle is the allocated box. What is typed or how far the thumb sits
//! does not change it.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{
    self, ACCENT, COMMAND_H, CONTROL_BORDER, DIM, FIELD_H, FONT_BODY, FONT_SMALL, GAP, PAD, RADIUS,
    SLIDER_H, SWITCH_H,
};
use super::{Metrics, Response};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextIntent {
    Changed,
    /// Enter, or focus left the field. Settings that reconnect something save here, not on
    /// every key.
    Committed,
}

pub struct TextField<'a> {
    pub text: &'a mut String,
    pub hint: &'a str,
    pub enabled: bool,
    /// Accent border. The box stays the same size.
    pub on: bool,
    /// Width at scale 1.
    pub width: f32,
    /// Shows dots instead of what is typed.
    pub password: bool,
}

pub fn text_field(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    field: TextField<'_>,
) -> Response<TextIntent> {
    text_field_with(ui, metrics, id, field, false)
}

/// [`text_field`] that can take the keyboard focus (a prompt does when it opens).
pub(crate) fn text_field_with(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    field: TextField<'_>,
    grab_focus: bool,
) -> Response<TextIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(field.width), metrics.px(FIELD_H));
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let border = if field.on && field.enabled {
            ACCENT
        } else {
            CONTROL_BORDER
        };
        draw::paint_control(ui, rect, metrics.radius(RADIUS), tokens::CONTROL, border);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("value")
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.set_clip_rect(rect);
        let edit = child.add_enabled(
            field.enabled,
            egui::TextEdit::singleline(field.text)
                .hint_text(field.hint)
                .password(field.password)
                .desired_width(rect.width())
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::symmetric(8, 0))
                .font(tokens::regular(metrics.px(FONT_BODY)))
                .text_color(if field.enabled { tokens::TEXT } else { DIM }),
        );
        if grab_focus && field.enabled {
            edit.request_focus();
        }
        if field.enabled && edit.has_focus() {
            let state_ring = draw::State::focused_only(&edit);
            draw::focus_ring(ui, metrics, rect, metrics.radius(RADIUS), &state_ring);
        }
        let _ = response;
        Response {
            rect,
            intent: if !field.enabled {
                None
            } else if edit.changed() {
                Some(TextIntent::Changed)
            } else if edit.lost_focus() {
                Some(TextIntent::Committed)
            } else {
                None
            },
        }
    })
}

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
        let size = Vec2::new(metrics.px(slider.width), metrics.px(SLIDER_H));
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
        let pad = metrics.px(PAD);
        let track = Rect::from_min_size(
            Pos2::new(rect.left() + pad, rect.center().y - metrics.px(2.0)),
            Vec2::new((rect.width() - 2.0 * pad).max(1.0), metrics.px(4.0)),
        );
        ui.painter()
            .rect_filled(track, metrics.radius(2), CONTROL_BORDER);
        let value = slider.value.clamp(0.0, 1.0);
        let filled = Rect::from_min_max(
            track.left_top(),
            Pos2::new(track.left() + track.width() * value, track.bottom()),
        );
        let fill = if slider.enabled { ACCENT } else { DIM };
        ui.painter().rect_filled(filled, metrics.radius(2), fill);
        let thumb = Pos2::new(filled.right(), track.center().y);
        ui.painter().circle_filled(thumb, metrics.px(6.0), fill);
        draw::focus_ring(ui, metrics, rect, metrics.radius(RADIUS), &state);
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
        let size = Vec2::new(metrics.px(switch.width), metrics.px(SWITCH_H));
        let (rect, state) = draw::allocate_interact(ui, size, switch.enabled, switch.label);
        let colors = draw::face_state(switch.enabled, switch.on, false, &state);
        let track = Rect::from_min_size(
            Pos2::new(
                rect.left() + metrics.px(PAD),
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
            Pos2::new(track.right() + metrics.px(GAP), rect.top()),
            rect.right_bottom(),
        );
        draw::paint_text(
            ui,
            label,
            switch.label,
            tokens::regular(metrics.px(FONT_SMALL)),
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
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(control.width), metrics.px(COMMAND_H));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let count = control.labels.len();
        let mut intent = None;
        if count > 0 {
            let slice = rect.width() / count as f32;
            for (index, label) in control.labels.iter().enumerate() {
                let segment = Rect::from_min_size(
                    Pos2::new(rect.left() + index as f32 * slice, rect.top()),
                    Vec2::new(slice, rect.height()),
                );
                let state = draw::interact(
                    ui,
                    segment,
                    ui.scope_id().with(("segment", index)),
                    control.enabled,
                    label,
                );
                let on = index == control.selected;
                let colors = draw::face_state(control.enabled, on, false, &state);
                draw::paint_state(
                    ui,
                    metrics,
                    segment.shrink(0.5),
                    metrics.radius(RADIUS),
                    &colors,
                    &state,
                );
                draw::paint_text(
                    ui,
                    segment.shrink2(Vec2::new(metrics.px(4.0), 0.0)),
                    label,
                    tokens::regular(metrics.px(FONT_SMALL)),
                    colors.text,
                    Align2::CENTER_CENTER,
                );
                if intent.is_none() && !matches!(state.click(), ClickKind::None) {
                    intent = Some(SegmentIntent::Select(index));
                }
            }
        }
        Response { rect, intent }
    })
}
