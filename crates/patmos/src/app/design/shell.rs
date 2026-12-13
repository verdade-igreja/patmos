//! Part 01, Shell: three candidate layouts (C mixes A and B), at 1080p and at the 1280×680 design size.

use eframe::egui;

use super::super::view::{ShellVariant, shell_design};
use super::main_screen::with_fixture;
use super::{Frame, Screen};
use crate::i18n::Tr;

const FRAMES: &[Frame] = &[
    Frame {
        w: 1920.0,
        h: 1080.0,
        tag: "1080",
    },
    Frame {
        w: 1280.0,
        h: 680.0,
        tag: "680",
    },
];

pub(super) const SHELL_A: Screen = Screen {
    name: "shell-a",
    states: &["live"],
    frames: FRAMES,
    draw: draw_a,
};

pub(super) const SHELL_B: Screen = Screen {
    name: "shell-b",
    states: &["live"],
    frames: FRAMES,
    draw: draw_b,
};

pub(super) const SHELL_C: Screen = Screen {
    name: "shell-c",
    states: &["live"],
    frames: FRAMES,
    draw: draw_c,
};

fn draw_c(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, ShellVariant::C, state, lang);
}

fn draw_a(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, ShellVariant::A, state, lang);
}

fn draw_b(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, ShellVariant::B, state, lang);
}

fn draw(ui: &mut egui::Ui, variant: ShellVariant, state: &str, lang: &str) {
    assert_eq!(state, "live", "design screen shell has no state {state}");
    let tr = Tr::new(lang);
    with_fixture(&tr, true, |input| shell_design(ui, variant, &tr, input));
}
