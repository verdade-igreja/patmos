//! The slide shadow on the output, for the owner's look at a change of it. The slide is painted
//! by the output's own [`paint_slide`](crate::output::paint_slide), at 1920×1080.
//!
//! `light` and `dark` are the background, with the text model's default shadow. `glow` is the
//! widest blur a model can have, in yellow on dark: any copy that shows, shows there.

use eframe::egui;
use patmos_core::{Rgba, Template};

use super::plugins::rgb;
use super::{Frame, Screen};
use crate::app::template_editor::DEFAULT_SHADOW;

const FRAMES: &[Frame] = &[Frame {
    w: 1920.0,
    h: 1080.0,
    tag: "1080",
}];

pub(super) const SCREEN: Screen = Screen {
    name: "slide-shadow",
    states: &[
        "light-large",
        "light-small",
        "dark-large",
        "dark-small",
        "glow-large",
        "glow-small",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (look, size) = state
        .split_once('-')
        .unwrap_or_else(|| panic!("design screen slide-shadow has no state {state}"));
    let mut template = Template::standard();
    template.size = if size == "large" {
        1.0 / 8.0
    } else {
        1.0 / 26.0
    };
    template.shadow = Some(match look {
        "glow" => ([0.0, 0.0], 0.5, Rgba([255, 208, 0, 255])),
        _ => DEFAULT_SHADOW,
    });
    let background = if look == "light" {
        rgb([217, 212, 199])
    } else {
        rgb([27, 42, 65])
    };
    let text = if lang == "en" {
        "When the night falls\nyour light guides me"
    } else {
        "Quando a noite cai\ntua luz me guiará"
    };
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, background);
    crate::output::paint_slide(ui.painter(), rect, text, &template, 1.0);
}
