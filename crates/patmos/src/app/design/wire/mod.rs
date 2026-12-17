//! Wireframes of every prep screen, redesigned at the design size (1280×680): each opens as a
//! page in the centre column,
//! so the run order and Programa stay in view. Numbered markers are explained in
//! `docs/design/wireframes/notes.md`.

mod chrome;
mod kit;
mod parts;
mod screens;

use eframe::egui;

use super::{Frame, Screen};

const FRAMES: &[Frame] = &[Frame {
    w: 1280.0,
    h: 680.0,
    tag: "680",
}];

const STATES: &[&str] = &[
    "library-songs",
    "song",
    "song-new",
    "outside",
    "library-media",
    "library-announcements",
    "text-look",
    "run-orders",
    "settings",
    "recording",
];

pub(super) const SCREEN: Screen = Screen {
    name: "wire",
    states: STATES,
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let mut wf = kit::Wf::new(ui);
    match state {
        "library-songs" => screens::library_songs(&mut wf, lang),
        "song" => screens::song(&mut wf, lang),
        "song-new" => screens::song_new(&mut wf, lang),
        "outside" => screens::outside(&mut wf, lang),
        "library-media" => screens::library_media(&mut wf, lang),
        "library-announcements" => screens::library_announcements(&mut wf, lang),
        "text-look" => screens::text_look(&mut wf, lang),
        "run-orders" => screens::run_orders(&mut wf, lang),
        "settings" => screens::settings(&mut wf, lang),
        "recording" => screens::recording(&mut wf, lang),
        other => panic!("design screen wire has no state {other}"),
    }
    wf.finish();
}
