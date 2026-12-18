//! The operator window's fit model: how the app turns a window size into the kit's scale.

use eframe::egui::Vec2;
use serde::{Deserialize, Serialize};

use patmos_kit::Metrics;

/// Window size, in points, at which the design is drawn at scale 1.
pub const DESIGN_W: f32 = 1280.0;
pub const DESIGN_H: f32 = 680.0;

/// How large the operator window draws. A fixed size is a ceiling: the window never draws
/// larger than the fit.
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
    pub const ALL: [Self; 4] = [Self::Auto, Self::P100, Self::P125, Self::P150];

    /// The ceiling a fixed choice sets. `None` for Automático.
    pub fn ceiling(self) -> Option<f32> {
        match self {
            Self::Auto => None,
            Self::P100 => Some(1.0),
            Self::P125 => Some(1.25),
            Self::P150 => Some(1.5),
        }
    }

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|choice| *choice == self)
            .unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Auto)
    }
}

/// The fit of `size`: `min(width / 1280, height / 680)`.
fn fit(size: Vec2) -> f32 {
    (size.x / DESIGN_W).min(size.y / DESIGN_H)
}

/// Automático is the fit, clamped to [`Metrics::MIN_SCALE`]..=[`Metrics::MAX_SCALE`].
/// A fixed size is a ceiling: `min(fit, choice)`, then the same clamp. A 1920×1080 window
/// on Automático draws the 1280×680 design at 1.5×. egui's zoom would also scale the output
/// viewport, so the operator window is fitted with this factor instead.
pub fn window_metrics(size: Vec2, choice: SizeChoice) -> Metrics {
    let fitted = fit(size);
    let scale = match choice.ceiling() {
        Some(ceiling) => fitted.min(ceiling),
        None => fitted,
    };
    Metrics::new(scale)
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    use super::*;

    fn scale(w: f32, h: f32, choice: SizeChoice) -> f32 {
        window_metrics(egui::vec2(w, h), choice).scale
    }

    #[test]
    fn scale_follows_the_operator_window() {
        assert_eq!(scale(1280.0, 680.0, SizeChoice::Auto), 1.0);
        assert_eq!(scale(1920.0, 1080.0, SizeChoice::Auto), 1.5);
        assert_eq!(scale(2560.0, 1440.0, SizeChoice::Auto), 1.5);
        assert_eq!(scale(100.0, 100.0, SizeChoice::Auto), 0.75);
        let laptop = (1093.0_f32 / 1280.0).min(545.0 / 680.0);
        assert!((scale(1093.0, 545.0, SizeChoice::Auto) - laptop).abs() < 1.0e-5);
    }

    #[test]
    fn each_choice_at_the_three_windows() {
        let windows = [(1280.0, 680.0), (1920.0, 1080.0), (2560.0, 1440.0)];
        let expected = [
            // Auto, 100, 125, 150
            [1.0, 1.0, 1.0, 1.0],
            [1.5, 1.0, 1.25, 1.5],
            [1.5, 1.0, 1.25, 1.5],
        ];
        for ((w, h), row) in windows.into_iter().zip(expected) {
            for (choice, want) in SizeChoice::ALL.into_iter().zip(row) {
                assert_eq!(scale(w, h, choice), want, "{w}x{h} {choice:?}");
            }
        }
    }

    #[test]
    fn a_fixed_size_never_exceeds_the_fit() {
        for (w, h) in [
            (1280.0, 680.0),
            (1920.0, 1080.0),
            (2560.0, 1440.0),
            (1093.0, 545.0),
            (960.0, 510.0),
            (1600.0, 900.0),
        ] {
            let fitted = window_metrics(egui::vec2(w, h), SizeChoice::Auto).scale;
            for choice in [SizeChoice::P100, SizeChoice::P125, SizeChoice::P150] {
                let drawn = scale(w, h, choice);
                assert!(
                    drawn <= fitted + 1.0e-5,
                    "{w}x{h} {choice:?}: {drawn} > {fitted}"
                );
                if let Some(ceiling) = choice.ceiling() {
                    assert!(drawn <= ceiling + 1.0e-5, "{w}x{h} {choice:?}");
                }
            }
        }
    }
}
