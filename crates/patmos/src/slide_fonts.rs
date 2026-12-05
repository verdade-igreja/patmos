//! The faces the output window draws slides with, and the style install that registers them.
//!
//! Slide fonts are an output concern, not part of the kit: Inter comes from the kit, Source Serif
//! and Montserrat ship under `assets/fonts/`.

use std::sync::Arc;

use eframe::egui::{self, FontId};
use patmos_core::FontFamily;

use patmos_kit::{self, Fonts};

const SERIF: &str = "source-serif";
const SERIF_BOLD: &str = "source-serif-bold";
const DISPLAY: &str = "montserrat";
const DISPLAY_BOLD: &str = "montserrat-bold";

/// The kit fonts plus the slide families. egui's own fonts stay as fallbacks.
///
/// Serif is Source Serif 4.005 (Regular and Bold). Display is Montserrat 7.222 (Regular and Bold).
fn fonts() -> egui::FontDefinitions {
    let mut fonts = Fonts::bundled().definitions();
    // Fallbacks are what follows Inter in the proportional family.
    let fallbacks: Vec<String> = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .map(|list| list.iter().skip(1).cloned().collect())
        .unwrap_or_default();
    for (name, bytes) in [
        (
            SERIF,
            &include_bytes!("../assets/fonts/SourceSerif4-Regular.ttf")[..],
        ),
        (
            SERIF_BOLD,
            &include_bytes!("../assets/fonts/SourceSerif4-Bold.ttf")[..],
        ),
        (
            DISPLAY,
            &include_bytes!("../assets/fonts/Montserrat-Regular.ttf")[..],
        ),
        (
            DISPLAY_BOLD,
            &include_bytes!("../assets/fonts/Montserrat-Bold.ttf")[..],
        ),
    ] {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
        let mut list = vec![name.to_owned()];
        list.extend(fallbacks.iter().cloned());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), list);
    }
    fonts
}

/// [`patmos_kit::apply_style`] with the slide families registered too. Both windows call this once at
/// startup.
pub fn apply_style(ctx: &egui::Context) {
    patmos_kit::apply_style_with_fonts(ctx, fonts());
}

/// A slide face. Bold is that family's bold file. Italic is faux, set on the text format.
/// Needs [`apply_style`] to have run on the context.
///
/// The output window draws with this. The family files and the sizes callers pass are unchanged
/// by [`patmos_kit::Metrics`]: projector text does not follow the operator scale.
pub fn slide_font(family: FontFamily, bold: bool, size: f32) -> FontId {
    match (family, bold) {
        (FontFamily::Sans, false) => patmos_kit::regular(size),
        (FontFamily::Sans, true) => patmos_kit::bold(size),
        (FontFamily::Serif, false) => named(SERIF, size),
        (FontFamily::Serif, true) => named(SERIF_BOLD, size),
        (FontFamily::Display, false) => named(DISPLAY, size),
        (FontFamily::Display, true) => named(DISPLAY_BOLD, size),
    }
}

fn named(name: &str, size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(name.into()))
}
