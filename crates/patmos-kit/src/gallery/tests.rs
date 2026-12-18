//! The gallery fits its window on every page, scale and language.
//!
//! Scale 1 is the 1280×680 design. A larger scale draws that design bigger, so the window
//! grows with it. A smaller scale still has to fit the design window.

use egui::{self, Pos2, Rect};

use super::super::{Metrics, apply_style};
use super::{Gallery, Language, Page, SCALES};

const DESIGN: egui::Vec2 = egui::vec2(1280.0, 680.0);

/// The window a scale is reviewed in. Above 1, the design window times the scale.
fn window_for(scale: f32) -> egui::Vec2 {
    let factor = scale.max(1.0);
    egui::vec2(DESIGN.x * factor, DESIGN.y * factor)
}

const LANGUAGES: [Language; 2] = [Language::PtBr, Language::En];

fn gallery(page: Page, scale: usize, language: Language) -> Gallery {
    Gallery {
        page,
        scale,
        ..Gallery::new(language)
    }
}

/// Rectangle the gallery's content takes in a headless frame at the design size.
fn content_rect(gallery: &mut Gallery, screen: egui::Vec2) -> Rect {
    let ctx = egui::Context::default();
    apply_style(&ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.0);
    let mut used = Rect::NOTHING;
    // The second frame lets the fonts that the first one loaded take effect.
    for _ in 0..2 {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                ..Default::default()
            },
            |ui| {
                gallery.show(ui);
                used = ui.min_rect();
            },
        )
        .drop_without_applying_deltas();
    }
    used
}

#[test]
fn every_page_fits_the_design_window_without_scrolling() {
    for page in Page::ALL {
        for (scale, factor) in SCALES.iter().enumerate() {
            let screen = window_for(*factor);
            let window = Rect::from_min_size(Pos2::ZERO, screen);
            for language in LANGUAGES {
                let used = content_rect(&mut gallery(page, scale, language), screen);
                assert!(
                    window.contains_rect(used),
                    "{page:?} at scale {} in {language:?} takes {used:?}, past {window:?}",
                    factor,
                );
            }
        }
    }
}

#[test]
fn smaller_scale_takes_less_room() {
    for page in Page::ALL {
        let full = content_rect(&mut gallery(page, 0, Language::PtBr), window_for(SCALES[0]));
        let small = content_rect(&mut gallery(page, 1, Language::PtBr), window_for(SCALES[1]));
        assert!(
            small.height() < full.height(),
            "{page:?}: {small:?} is not smaller than {full:?}"
        );
    }
}

#[test]
fn an_out_of_range_scale_index_falls_back_to_the_smallest() {
    let mut g = Gallery::new(Language::En);
    g.scale = 9;
    assert_eq!(g.metrics().scale, Metrics::MIN_SCALE);
}
