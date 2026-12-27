//! Ticket 25 as built: the real window in the states of the draft `ux-start`.

use eframe::egui;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::FRAMES;
use crate::app::view::{Busy, Centre, OpenItem, StartState, Visibility, frame};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-start-built",
    states: &["step-1", "testing", "no-screen", "step-2", "step-3"],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let name = if lang == "en" {
        "Projector (1920 × 1080)"
    } else {
        "Projetor (1920 × 1080)"
    };
    with_fixture(&tr, false, |mut input| {
        input.run_order.rows = &[];
        input.start = Some(StartState {
            screen: (state != "no-screen").then_some(name),
            testing: state == "testing",
            screen_done: matches!(state, "step-2" | "step-3"),
            songs_done: state == "step-3",
        });
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: ui.ctx().content_rect().height() >= 760.0,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Nothing,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
