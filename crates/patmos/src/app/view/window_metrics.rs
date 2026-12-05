//! The operator window's fit model: how the app turns a window size into the kit's scale.

use eframe::egui::Vec2;

use crate::kit::Metrics;

/// Window size, in points, at which the design is drawn at scale 1.
pub const DESIGN_W: f32 = 1280.0;
pub const DESIGN_H: f32 = 680.0;

/// `scale = clamp(min(width / 1280, height / 680), 0.75, 1.0)` from the operator window's inner
/// size in points. egui's zoom would also scale the output viewport, so the operator window is
/// fitted with this factor instead.
pub fn window_metrics(size: Vec2) -> Metrics {
    Metrics::new((size.x / DESIGN_W).min(size.y / DESIGN_H))
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    use super::*;

    #[test]
    fn scale_follows_the_operator_window() {
        let scale = |w, h| window_metrics(egui::vec2(w, h)).scale;
        assert_eq!(scale(1280.0, 680.0), 1.0);
        assert_eq!(scale(2560.0, 1360.0), 1.0);
        assert_eq!(scale(100.0, 100.0), 0.75);
        let laptop = (1093.0_f32 / 1280.0).min(545.0 / 680.0);
        assert!((scale(1093.0, 545.0) - laptop).abs() < 1.0e-5);
    }
}
