//! The built "Nova música" (ticket 81) on the drafts' pastes.

use eframe::egui;

use super::super::Screen;
use super::pen::FRAMES;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-new-song-built",
    states: &["author", "no-author", "lyrics-first", "empty"],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let text = if state == "empty" {
        String::new()
    } else {
        super::new_song::pasted(state, lang).join("\n")
    };
    super::super::song::new_song_page(ui, lang, text, state == "lyrics-first");
}
