//! Tickets 09, 10, 11 and 13 as built: the real window with the song of the draft `ux-service`.

use eframe::egui;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::FRAMES;
use super::service::lyrics;
use crate::app::view::{
    Busy, Centre, LiveRow, LiveRowsState, OpenItem, Page, RunCheck, SongCard, SongIn, SongSection,
    Visibility, frame,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-service-built",
    states: &["live", "strip-open", "last", "search", "page"],
    frames: FRAMES,
    draw,
};

/// Ticket 83 as built.
pub(in crate::app::design) const PANELS: Screen = Screen {
    name: "ux-panels-built",
    states: &["left-min", "right-min", "both-min", "both-min-page"],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let song = lyrics(lang);
    let live = if state == "last" { 11 } else { 2 };
    let next = (live + 1 < song.slides.len()).then_some(live + 1);
    let page = matches!(state, "page" | "both-min-page");
    let cards: Vec<SongCard> = song
        .slides
        .iter()
        .enumerate()
        .map(|(index, (section, lines))| SongCard {
            heading: song.sections[*section].to_owned(),
            text: lines.join("\n"),
            note: false,
            timing: None,
            live: index == live,
            waiting: false,
            next: next == Some(index),
        })
        .collect();
    let sections: Vec<SongSection> = song
        .sections
        .iter()
        .enumerate()
        .map(|(section, name)| SongSection {
            section,
            name: (*name).to_owned(),
            current: song.slides[live].0 == section,
        })
        .collect();
    let word = if lang == "en" { "gladness" } else { "alegria" };
    let check = |label, done| RunCheck { label, done };
    let checks = [
        check("Projetor", true),
        check("Som", false),
        check("Avisos", false),
        check("Letras", false),
    ];
    with_fixture(&tr, true, |input| {
        // Shortened, so it can borrow the cards of this screen.
        let mut input = input;
        input.bar.place = Some((live, cards.len()));
        input.bar.motion.next = next.is_some();
        input.live_rows = Some(LiveRowsState {
            title: song.title.to_owned(),
            rows: cards
                .iter()
                .map(|card| LiveRow {
                    heading: card.heading.clone(),
                    lines: card.text.lines().map(str::to_owned).collect(),
                })
                .collect(),
            live: Some(live),
            next: next.map(|next| (next, tr.t("song-next-tag"))),
            end: next.is_none().then(|| tr.t("song-end")),
            clickable: true,
            video: None,
        });
        input.song = input.song.take().map(|built| SongIn {
            title: song.title,
            cards: &cards,
            sections: &sections,
            chosen: Some(live),
            search: if state == "search" { word } else { "" },
            find: (state == "search").then_some(false),
            found: (state == "search").then_some(live + 3),
            ..built
        });
        input.run_order.checks = &checks;
        input.page = page.then_some(Page::NewSong);
        let visibility = Visibility {
            panel: !matches!(state, "left-min" | "both-min" | "both-min-page"),
            live_monitor: !matches!(state, "right-min" | "both-min" | "both-min-page"),
            strip: true,
            graph: false,
            fundos: state == "strip-open",
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
