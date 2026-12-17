//! A row of colour swatches and an "Other…" button.
//!
//! The chosen swatch has a ring just outside it, so the row's rectangle is the same whichever
//! colour is chosen, or none (a colour typed under "Other…").

use std::fmt::Debug;
use std::hash::Hash;

use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{radius, size, space};
use super::{Button, Metrics, Response, Size, ThemeExt, Variant, Width};

/// One swatch, at scale 1.
pub const SWATCH: f32 = 28.0;
/// The ring around the chosen swatch, outside it.
pub const SWATCH_RING: f32 = 3.0;
/// The "Other…" button after the swatches.
pub const OTHER_W: f32 = 72.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwatchIntent {
    Pick(usize),
    Other,
}

#[derive(Clone, Copy, Debug)]
pub struct Swatches<'a> {
    pub colors: &'a [Color32],
    /// The swatch that is the current colour. `None` for a colour from "Other…".
    pub chosen: Option<usize>,
    /// Each swatch's name, for the screen reader.
    pub names: &'a [&'a str],
    pub other_label: &'a str,
    pub enabled: bool,
}

impl Swatches<'_> {
    /// The row's width at scale 1.
    pub fn width(count: usize) -> f32 {
        count as f32 * (SWATCH + space::MD) + OTHER_W
    }
}

pub fn swatches(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    row: Swatches<'_>,
) -> Response<SwatchIntent> {
    draw::in_id(ui, id, |ui| {
        let theme = ui.theme();
        let size_px = Vec2::new(
            metrics.px(Swatches::width(row.colors.len())),
            metrics.px(SWATCH),
        );
        let (rect, _) = ui.allocate_exact_size(size_px, egui::Sense::hover());
        let side = metrics.px(SWATCH);
        let gap = metrics.space(space::MD);
        let corner = CornerRadius::same(metrics.radius(radius::SM));
        let mut intent = None;
        for (index, color) in row.colors.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + index as f32 * (side + gap), rect.top()),
                Vec2::splat(side),
            );
            let name = row.names.get(index).copied().unwrap_or("");
            let state = draw::interact(
                ui,
                cell,
                ui.scope_id().with(("swatch", index)),
                row.enabled,
                name,
            );
            ui.painter().rect(
                cell,
                corner,
                *color,
                Stroke::new(1.0, theme.border.control),
                StrokeKind::Inside,
            );
            let ring = if row.chosen == Some(index) {
                Some(theme.accent.base)
            } else if state.focused {
                Some(theme.border.focus)
            } else if state.hover_t > 0.0 {
                Some(theme.border.control)
            } else {
                None
            };
            if let Some(ring) = ring {
                ui.painter().rect_stroke(
                    cell.expand(metrics.px(SWATCH_RING)),
                    corner,
                    Stroke::new(metrics.px(size::FOCUS_RING), ring),
                    StrokeKind::Inside,
                );
            }
            if intent.is_none() && !matches!(state.click(), ClickKind::None) {
                intent = Some(SwatchIntent::Pick(index));
            }
        }
        let other = Rect::from_min_size(
            Pos2::new(
                rect.left() + row.colors.len() as f32 * (side + gap),
                rect.top(),
            ),
            Vec2::new(metrics.px(OTHER_W), side),
        );
        let mut at = super::place(ui, other, "other");
        let pressed = Button::new(row.other_label)
            .variant(Variant::Outline)
            .size(Size::Sm)
            .width(Width::Fixed(OTHER_W))
            .enabled(row.enabled)
            .show(&mut at, metrics, "other")
            .intent
            .is_some();
        if pressed {
            intent = Some(SwatchIntent::Other);
        }
        Response { rect, intent }
    })
}
