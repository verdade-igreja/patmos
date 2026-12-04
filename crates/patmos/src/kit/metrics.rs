//! Scale for the new operator interface.
//!
//! egui's zoom would also scale the output viewport, so the redesign fits the operator
//! window with this factor instead. Design sizes elsewhere in the kit are at scale 1.

use eframe::egui::Vec2;

/// `scale = clamp(min(width / 1280, height / 680), 0.75, 1.0)` from the operator
/// window's inner size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub scale: f32,
}

impl Metrics {
    pub const DESIGN_W: f32 = 1280.0;
    pub const DESIGN_H: f32 = 680.0;
    pub const MIN_SCALE: f32 = 0.75;
    pub const MAX_SCALE: f32 = 1.0;

    /// A scale already computed, clamped to the design range. Non-finite input is 1.
    pub fn new(scale: f32) -> Self {
        let scale = if scale.is_finite() {
            scale.clamp(Self::MIN_SCALE, Self::MAX_SCALE)
        } else {
            Self::MAX_SCALE
        };
        Self { scale }
    }

    pub fn from_window(size: Vec2) -> Self {
        Self::new((size.x / Self::DESIGN_W).min(size.y / Self::DESIGN_H))
    }

    /// A design-pixel length at this scale.
    pub fn px(self, design: f32) -> f32 {
        design * self.scale
    }

    pub fn radius(self, design: u8) -> u8 {
        (f32::from(design) * self.scale).round().clamp(0.0, 255.0) as u8
    }
}
