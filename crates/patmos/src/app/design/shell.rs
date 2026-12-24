//! Part 01, Shell: the approved layout, at 1920×1080 (the target) and at 1280×680.
//! Spec and reference PNGs: `docs/design/01-shell/`.

use eframe::egui;

use super::super::view::{Busy, Centre, OpenItem, Visibility, frame};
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

pub(super) const SCREEN: Screen = Screen {
    name: "shell",
    states: &["live"],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    assert_eq!(state, "live", "design screen shell has no state {state}");
    let tr = Tr::new(lang);
    with_fixture(&tr, true, |input| {
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
