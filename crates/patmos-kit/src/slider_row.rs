//! A labelled slider with its value as text.
//!
//! The caller gives the range (linear or logarithmic), the default, the formatted value
//! and the widest text that value can take. The value's room is that widest text, so
//! digits never move the track. A double click goes back to the default.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Vec2};

use super::controls::{Slider, SliderIntent, slider};
use super::draw;
use super::tokens::{TextRole, size};
use super::{Metrics, Response};

/// Label column at scale 1. Wide enough for "Suavizar faixas" and "Band smoothing".
pub const SLIDER_ROW_LABEL_W: f32 = 96.0;

/// How the slider maps its track onto `[min, max]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderScale {
    Linear,
    Logarithmic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderRowIntent {
    Set(f32),
}

/// Label, kit slider and value text. `value` is in `[min, max]`.
#[derive(Clone, Copy, Debug)]
pub struct SliderRow<'a> {
    /// Accessibility label: what it sets.
    pub label: &'a str,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    /// Double click returns here.
    pub default: f32,
    pub scale: SliderScale,
    /// Formatted value, e.g. `"16 s"` or `"120 %"`.
    pub text: &'a str,
    /// Widest text [`Self::text`] can take. Reserves the value's room.
    pub widest: &'a str,
    pub enabled: bool,
    /// Whole row width at scale 1.
    pub width: f32,
}

pub fn slider_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    row: SliderRow<'_>,
) -> Response<SliderRowIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(row.width), metrics.px(size::CONTROL));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let theme = ui.theme();
        let color = if row.enabled {
            theme.text.soft
        } else {
            theme.text.disabled
        };
        let label_w = metrics.px(SLIDER_ROW_LABEL_W);
        let font = metrics.font(TextRole::Small);
        let value_w = ui
            .painter()
            .layout_no_wrap(row.widest.to_owned(), font.clone(), color)
            .size()
            .x
            .max(1.0);
        let label_rect = Rect::from_min_size(rect.min, Vec2::new(label_w, rect.height()));
        let value_rect = Rect::from_min_max(
            Pos2::new((rect.right() - value_w).max(label_rect.right()), rect.top()),
            rect.max,
        );
        let track = Rect::from_min_max(
            Pos2::new(label_rect.right(), rect.top()),
            Pos2::new(value_rect.left(), rect.bottom()),
        );
        draw::paint_text(
            ui,
            label_rect,
            row.label,
            font.clone(),
            color,
            Align2::LEFT_CENTER,
        );
        let unit = to_unit(row.value, row.min, row.max, row.scale);
        let slider_w = (track.width() / metrics.scale).max(1.0);
        let mut at = super::place(ui, track, "track");
        let shown = slider(
            &mut at,
            metrics,
            "slider",
            Slider {
                label: row.label,
                value: unit,
                enabled: row.enabled,
                width: slider_w,
            },
        );
        draw::paint_text(ui, value_rect, row.text, font, color, Align2::RIGHT_CENTER);
        let reset = row.enabled
            && ui.input(|input| {
                input
                    .pointer
                    .button_double_clicked(egui::PointerButton::Primary)
                    && input
                        .pointer
                        .interact_pos()
                        .is_some_and(|pos| shown.rect.contains(pos))
            });
        let intent = if reset {
            Some(SliderRowIntent::Set(clamp_value(
                row.default,
                row.min,
                row.max,
            )))
        } else {
            shown.intent.map(|SliderIntent::Set(next)| {
                SliderRowIntent::Set(from_unit(next, row.min, row.max, row.scale))
            })
        };
        Response { rect, intent }
    })
}

fn clamp_value(value: f32, min: f32, max: f32) -> f32 {
    if min <= max {
        value.clamp(min, max)
    } else {
        value.clamp(max, min)
    }
}

fn to_unit(value: f32, min: f32, max: f32, scale: SliderScale) -> f32 {
    let value = clamp_value(value, min, max);
    match scale {
        SliderScale::Linear => {
            let span = max - min;
            if span.abs() < f32::EPSILON {
                0.0
            } else {
                ((value - min) / span).clamp(0.0, 1.0)
            }
        }
        SliderScale::Logarithmic => {
            let min = min.max(f32::MIN_POSITIVE);
            let max = max.max(min * (1.0 + f32::EPSILON));
            let value = value.max(min);
            ((value / min).ln() / (max / min).ln()).clamp(0.0, 1.0)
        }
    }
}

fn from_unit(unit: f32, min: f32, max: f32, scale: SliderScale) -> f32 {
    let unit = unit.clamp(0.0, 1.0);
    match scale {
        SliderScale::Linear => min + (max - min) * unit,
        SliderScale::Logarithmic => {
            let min = min.max(f32::MIN_POSITIVE);
            let max = max.max(min * (1.0 + f32::EPSILON));
            min * (max / min).powf(unit)
        }
    }
}
