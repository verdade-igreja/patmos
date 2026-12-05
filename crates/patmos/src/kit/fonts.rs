//! The fonts the kit draws with: Inter in three weights and the Phosphor icon font.
//!
//! egui has no font weights, so each weight is its own named family. The kit bundles its own
//! copies under `assets/fonts/`; a caller may hand over other bytes through [`Fonts`].

use std::sync::Arc;

use eframe::egui;

pub(super) const SANS: &str = "inter";
pub(super) const SEMIBOLD: &str = "inter-semibold";
pub(super) const BOLD: &str = "inter-bold";
/// Family of the Phosphor icon font. Registered alone, never a fallback of another family.
pub(super) const ICONS: &str = "icons";

/// The font files the kit needs.
#[derive(Clone, Copy)]
pub struct Fonts {
    pub inter_regular: &'static [u8],
    pub inter_semibold: &'static [u8],
    pub inter_bold: &'static [u8],
    pub phosphor: &'static [u8],
}

impl Fonts {
    /// The OFL Inter faces and the MIT Phosphor font shipped inside the kit folder.
    pub fn bundled() -> Self {
        Self {
            inter_regular: include_bytes!("assets/fonts/Inter-Regular.ttf"),
            inter_semibold: include_bytes!("assets/fonts/Inter-SemiBold.ttf"),
            inter_bold: include_bytes!("assets/fonts/Inter-Bold.ttf"),
            phosphor: include_bytes!("assets/fonts/Phosphor.ttf"),
        }
    }

    /// The families of the kit on top of egui's defaults, which stay as fallbacks. The
    /// proportional family is Inter Regular, which is the operator UI.
    pub fn definitions(&self) -> egui::FontDefinitions {
        let mut fonts = egui::FontDefinitions::default();
        for (name, bytes) in [
            (SANS, self.inter_regular),
            (SEMIBOLD, self.inter_semibold),
            (BOLD, self.inter_bold),
            (ICONS, self.phosphor),
        ] {
            fonts.font_data.insert(
                name.to_owned(),
                Arc::new(egui::FontData::from_static(bytes)),
            );
        }
        fonts
            .families
            .insert(egui::FontFamily::Name(ICONS.into()), vec![ICONS.to_owned()]);
        let fallbacks = fonts
            .families
            .get(&egui::FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        for (family, first) in [
            (egui::FontFamily::Proportional, SANS),
            (egui::FontFamily::Name(SANS.into()), SANS),
            (egui::FontFamily::Name(SEMIBOLD.into()), SEMIBOLD),
            (egui::FontFamily::Name(BOLD.into()), BOLD),
        ] {
            let mut list = vec![first.to_owned()];
            list.extend(fallbacks.iter().cloned());
            fonts.families.insert(family, list);
        }
        fonts
    }
}
