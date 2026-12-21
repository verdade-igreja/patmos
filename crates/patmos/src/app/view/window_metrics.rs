//! The operator window's fit model: how the app turns a window size into the kit's scale.

use eframe::egui::Vec2;
use serde::{Deserialize, Serialize};

use patmos_kit::Metrics;

/// Window size, in points, at which the design is drawn at scale 1.
pub const DESIGN_W: f32 = 1280.0;
pub const DESIGN_H: f32 = 680.0;

/// The most the operator window draws, whatever the window or the stored choice. Raise it to
/// let big screens draw larger again (the kit's range ends at [`Metrics::MAX_SCALE`]).
const MAX_OPERATOR_SCALE: f32 = 1.0;

/// The stored `ui_size`. A fixed size is a ceiling: the window never draws larger than the
/// fit. The settings page does not offer it while [`MAX_OPERATOR_SCALE`] is 1; the type stays
/// so that saved state loads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeChoice {
    /// `min(width / 1280, height / 680)`, clamped to the kit's range.
    #[default]
    Auto,
    /// At most 1×.
    #[serde(rename = "100")]
    P100,
    /// At most 1.25×.
    #[serde(rename = "125")]
    P125,
    /// At most 1.5×.
    #[serde(rename = "150")]
    P150,
}

impl SizeChoice {
    /// The ceiling a fixed choice sets. `None` for Automático.
    pub fn ceiling(self) -> Option<f32> {
        match self {
            Self::Auto => None,
            Self::P100 => Some(1.0),
            Self::P125 => Some(1.25),
            Self::P150 => Some(1.5),
        }
    }
}

/// The fit of `size`: `min(width / 1280, height / 680)`.
fn fit(size: Vec2) -> f32 {
    (size.x / DESIGN_W).min(size.y / DESIGN_H)
}

/// The fit, under the choice's ceiling and [`MAX_OPERATOR_SCALE`], then clamped to at least
/// [`Metrics::MIN_SCALE`]: a window smaller than the 1280×680 design shrinks, a larger one
/// does not grow. egui's zoom would also scale the output viewport, so the operator window is
/// fitted with this factor instead.
pub fn window_metrics(size: Vec2, choice: SizeChoice) -> Metrics {
    let ceiling = choice
        .ceiling()
        .unwrap_or(MAX_OPERATOR_SCALE)
        .min(MAX_OPERATOR_SCALE);
    Metrics::new(fit(size).min(ceiling))
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    use super::*;

    fn scale(w: f32, h: f32, choice: SizeChoice) -> f32 {
        window_metrics(egui::vec2(w, h), choice).scale
    }

    const CHOICES: [SizeChoice; 4] = [
        SizeChoice::Auto,
        SizeChoice::P100,
        SizeChoice::P125,
        SizeChoice::P150,
    ];

    #[test]
    fn a_large_window_stays_at_100_for_every_choice() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
            for choice in CHOICES {
                assert_eq!(scale(w, h, choice), 1.0, "{w}x{h} {choice:?}");
            }
        }
    }

    #[test]
    fn a_window_smaller_than_the_design_shrinks_for_every_choice() {
        let laptop = (1093.0_f32 / 1280.0).min(545.0 / 680.0);
        for choice in CHOICES {
            assert!((scale(1093.0, 545.0, choice) - laptop).abs() < 1.0e-5);
            assert_eq!(scale(100.0, 100.0, choice), 0.75, "{choice:?}");
        }
    }
}
