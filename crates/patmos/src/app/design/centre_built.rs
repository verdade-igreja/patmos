//! Part 03, Centre: today's window with the real centre view, for the look checks.
//!
//! Same states, frame and fixture as `centre` (`design/centre.rs`). The body under the header is
//! still today's content; later tickets replace it. The header, the hint and the item menu are
//! the real ones.

use eframe::egui;

use super::super::view::{centre_hint_open, centre_item_menu};
use super::{Screen, centre, centre_today};

pub(super) const SCREEN: Screen = Screen {
    name: "centre-built",
    states: centre::STATES,
    frames: centre::FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let shown = centre::scene(state);
    // Loaded so this screen and `centre` share one fixture. Today's body does not paint it yet.
    let _fix = centre::fixture(state, lang);
    centre_hint_open(ui.ctx(), shown.hint);
    centre_item_menu(ui.ctx(), shown.menu);
    // The switch is on when a single click publishes, which is preview mode turned round.
    centre_today::draw_at(ui, shown.today, lang, !shown.single_click);
}
