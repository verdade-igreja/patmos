//! Scale for the new operator interface.
//!
//! egui's zoom would also scale the output viewport, so the redesign fits the operator
//! window with this factor instead. Design sizes elsewhere in the kit are at scale 1.

use eframe::egui::{FontId, Vec2};

use super::tokens::{TextRole, radius, space};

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

    /// A step of the [`space`] scale at this scale. Anything off the scale is a bug in the caller.
    pub fn space(self, step: f32) -> f32 {
        debug_assert!(space::SCALE.contains(&step), "{step} is not a space step");
        self.px(step)
    }

    /// A corner radius at this scale. [`radius::FULL`] stays full at every scale.
    pub fn radius(self, design: u8) -> u8 {
        if design == radius::FULL {
            return radius::FULL;
        }
        (f32::from(design) * self.scale).round().clamp(0.0, 254.0) as u8
    }

    /// The semibold of a role's size, for the one label that must stand out (a highlighted button).
    pub fn strong(self, role: TextRole) -> FontId {
        super::tokens::semibold(self.px(role.size()))
    }

    /// The font of a text role at this scale.
    pub fn font(self, role: TextRole) -> FontId {
        role.font(self.px(role.size()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_radius_survives_every_scale() {
        for scale in [0.75, 1.0] {
            assert_eq!(Metrics::new(scale).radius(radius::FULL), 255);
        }
        assert_eq!(Metrics::new(0.75).radius(radius::LG), 6);
    }

    #[test]
    fn font_follows_the_scale_and_keeps_the_role_face() {
        let metrics = Metrics::new(0.75);
        assert_eq!(metrics.font(TextRole::Body).size, 9.75);
        assert_eq!(
            metrics.font(TextRole::Body).family,
            super::super::tokens::regular(1.0).family
        );
        assert_eq!(
            metrics.font(TextRole::Title).family,
            super::super::tokens::semibold(1.0).family
        );
        assert_eq!(metrics.space(space::LG), 9.0);
    }
}
