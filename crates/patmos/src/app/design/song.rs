//! Part 05 draft: one song page in the centre column, and the "Nova música" paste page
//! (owner's answers, `docs/design/05-song/session.md`). Drawn inside the approved frame
//! (`bars.rs`): the run order stays on the left and the monitors on the right.
//!
//! The lyrics, title and artist are invented.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{Cut, TextRole, ThemeExt, radius, size, space};

use super::super::view::{self, live_slot_height};
use super::Screen;
use super::bars::{Middle, in_frame};
use super::centre_today::FRAMES;
use super::main_screen::{LIVE_SLIDE, fixture_cards, fixture_song};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "song",
    states: &[
        "page",
        "page-item",
        "page-search",
        "new",
        "new-known",
        "compare",
    ],
    frames: FRAMES,
    draw,
};

/// A live slide row in the right column: its section, then its lines.
const LIVE_ROW_PAD: f32 = 6.0;
const LIVE_LINE_H: f32 = 16.0;

fn l<'s>(en: bool, pt: &'s str, english: &'s str) -> &'s str {
    if en { english } else { pt }
}

/// A section: its name and its lines.
struct Section {
    name: &'static str,
    lines: [&'static str; 4],
    count: usize,
}

fn sections(en: bool) -> [Section; 4] {
    if en {
        [
            Section {
                name: "Verse 1",
                lines: [
                    "The wind opens the door",
                    "and the house is at peace",
                    "A light on the table",
                    "waits for who will come",
                ],
                count: 4,
            },
            Section {
                name: "Chorus",
                lines: [
                    "Sing, house, sing",
                    "the day has come",
                    "There is bread in the room",
                    "and a place for us two",
                ],
                count: 4,
            },
            Section {
                name: "Verse 2",
                lines: [
                    "The light comes down the stairs",
                    "and stops at every door",
                    "No one is left outside",
                    "when the table is laid",
                ],
                count: 4,
            },
            Section {
                name: "Bridge",
                lines: [
                    "Open the window, let in",
                    "the morning come to stay",
                    "",
                    "",
                ],
                count: 2,
            },
        ]
    } else {
        [
            Section {
                name: "Verso 1",
                lines: [
                    "O vento abre a porta",
                    "e a casa fica em paz",
                    "Uma luz na mesa",
                    "espera quem chegar",
                ],
                count: 4,
            },
            Section {
                name: "Refrão",
                lines: [
                    "Canta, casa, canta",
                    "o dia já chegou",
                    "Há pão no meio da sala",
                    "e lugar para os dois",
                ],
                count: 4,
            },
            Section {
                name: "Verso 2",
                lines: [
                    "A luz desce a escada",
                    "e para em cada porta",
                    "Ninguém fica de fora",
                    "quando a mesa é posta",
                ],
                count: 4,
            },
            Section {
                name: "Ponte",
                lines: [
                    "Abre a janela, deixa entrar",
                    "a manhã que veio ficar",
                    "",
                    "",
                ],
                count: 2,
            },
        ]
    }
}

/// The arrangement: indexes into [`sections`].
const ORDER: [usize; 6] = [0, 1, 2, 1, 3, 1];
/// The chip the volunteer clicked: the second verse.
const CHOSEN_CHIP: usize = 2;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let new = match state {
        "page" | "page-item" | "page-search" | "compare" => false,
        "new" | "new-known" => true,
        other => panic!("design screen song has no state {other}"),
    };
    in_frame(ui, lang, true, false, true, |ui, middle, tr| {
        live_list(ui, middle, tr);
        if new {
            paste_page(ui, middle, tr, state == "new-known");
        } else if state == "compare" {
            compare_page(ui, middle, tr);
        } else {
            if state == "page-search" {
                let word = l(tr.lang() == "en", "casa", "house");
                view::design_text_find(ui.ctx(), word);
            }
            real_page(ui, middle, tr, state == "page-item");
        }
    });
}

/// "Comparar": the page's song beside the same one with a word, and a last section, changed.
fn compare_page(ui: &mut egui::Ui, middle: Middle, tr: &Tr) {
    let en = tr.lang() == "en";
    let mut lines = Vec::new();
    for section in sections(en) {
        lines.push(format!("[{}]", section.name));
        lines.extend(
            section.lines[..section.count]
                .iter()
                .map(|x| (*x).to_owned()),
        );
        lines.push(String::new());
    }
    let patmos = lines.join("\n");
    lines[2] = l(
        en,
        "e a casa se enche de luz",
        "and the house fills with light",
    )
    .to_owned();
    lines.extend([
        format!("[{}]", l(en, "Final", "Outro")),
        l(en, "Há paz nesta casa", "There is peace in this house").to_owned(),
    ]);
    let rows = super::super::compare::diff(&patmos, &lines.join("\n"));
    let state = view::CompareState {
        song: l(en, "Casa aberta", "Open house"),
        rows: &rows,
    };
    view::compare_design(ui, middle.rect, middle.metrics, tr, &state);
}

/// The built "Nova música" with `text` pasted.
pub(super) fn new_song_page(ui: &mut egui::Ui, lang: &str, text: String, lyrics_first: bool) {
    in_frame(ui, lang, true, false, true, |ui, middle, tr| {
        live_list(ui, middle, tr);
        show_new_song(ui, middle, tr, text, lyrics_first, false);
    });
}

/// The built page (`view/song_page.rs`) on the draft's invented song: the second verse is the
/// chosen row and "Acústica" the version shown.
fn real_page(ui: &mut egui::Ui, middle: Middle, tr: &Tr, of_item: bool) {
    let en = tr.lang() == "en";
    let all = sections(en);
    let mut lines: Vec<String> = Vec::new();
    for (i, s) in all.iter().enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        lines.push(format!("[{}]", s.name));
        lines.extend(s.lines[..s.count].iter().map(|x| (*x).to_owned()));
    }
    let text = lines.join("\n");
    let rows: Vec<view::SongPageRow> = ORDER
        .iter()
        .map(|&i| view::SongPageRow {
            name: all[i].name.to_owned(),
            first: all[i].lines[0].to_owned(),
        })
        .collect();
    let mut slides = Vec::new();
    for (row, &si) in ORDER.iter().enumerate() {
        let s = &all[si];
        for pair in s.lines[..s.count].chunks(2) {
            slides.push(view::SongPageSlide {
                caption: format!("{} · {}", slides.len() + 1, s.name),
                text: pair.join("\n"),
                row,
            });
        }
    }
    let mut names: Vec<String> = all.iter().map(|s| s.name.to_owned()).collect();
    names.push(tr.t("instrumental"));
    let versions = [
        l(en, "Original", "Original").to_owned(),
        l(en, "Acústica", "Acoustic").to_owned(),
    ];
    let status = tr.t("song-page-saved");
    let state = view::SongPageState {
        can_undo: true,
        look: crate::app::view::SlideLook::sample(),
        scope: of_item.then_some(view::SongPageScope {
            here: true,
            own: true,
        }),
        can_compare: false,
        on_air: true,
        title: l(en, "Casa aberta", "Open house"),
        artist: l(en, "Banda do Pátio", "The Yard Band"),
        versions: &versions,
        version: 1,
        text: &text,
        lines: 2,
        rows: &rows,
        chosen: Some(CHOSEN_CHIP),
        sections: &names,
        slides: &slides,
        status: &status,
        problem: false,
    };
    let _ = view::song_page_design(ui, middle.rect, middle.metrics, tr, &state);
}

/// "Nova música" with a paste already in: the real view, fed by the real parser.
fn paste_page(ui: &mut egui::Ui, middle: Middle, tr: &Tr, known: bool) {
    let en = tr.lang() == "en";
    let all = sections(en);
    let mut pasted: Vec<String> =
        vec![l(en, "Casa aberta", "Open house").to_owned(), String::new()];
    pasted.extend(all[0].lines.iter().map(|x| (*x).to_owned()));
    pasted.push(String::new());
    pasted.push(l(en, "Refrão:", "Chorus:").to_owned());
    pasted.extend(all[1].lines.iter().map(|x| (*x).to_owned()));
    pasted.push(String::new());
    pasted.push(format!("{}…", all[0].lines[0]));
    show_new_song(ui, middle, tr, pasted.join("\n"), false, known);
}

fn show_new_song(
    ui: &mut egui::Ui,
    middle: Middle,
    tr: &Tr,
    text: String,
    lyrics_first: bool,
    known: bool,
) {
    let en = tr.lang() == "en";
    let page = super::super::new_song::NewSong {
        text,
        lyrics_first,
        same: super::super::new_song::Same::design(known.then(|| {
            l(
                en,
                "Casa aberta · Banda do Pátio",
                "Open house · Patio Band",
            )
            .to_owned()
        })),
        ..Default::default()
    };
    let targets = vec![
        l(en, "Louvor", "Worship").to_owned(),
        l(en, "Palavra", "Word").to_owned(),
    ];
    let data = super::super::new_song::data_of(tr, &page, targets, Some(0), Default::default());
    let _ = view::new_song_design(ui, middle.rect, middle.metrics, tr, &data.state());
}

fn live_list(ui: &egui::Ui, middle: Middle, tr: &Tr) {
    let theme = ui.theme();
    let m = middle.inner;
    let side = middle.side;
    let en = tr.lang() == "en";
    let top = side.top() + live_slot_height(side.width(), m);
    let area = Rect::from_min_max(Pos2::new(side.left(), top), side.max);
    ui.painter().rect_filled(area, 0, theme.surface.bg);
    let pad = m.space(space::MD);
    let inner = area.shrink2(Vec2::new(pad, 0.0));
    let mut cut = Cut::new(inner);
    let _ = cut.top(m.space(space::SM));
    let song = fixture_song(en);
    let cards = fixture_cards(tr, &song, Some(LIVE_SLIDE));
    let head = cut.top(m.px(size::CAPTION_H));
    patmos_kit::paint_text(
        ui,
        head,
        &song.title,
        m.strong(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    patmos_kit::paint_text(
        ui,
        head,
        &format!("{} / {}", LIVE_SLIDE + 1, cards.len()),
        m.font(TextRole::Small),
        theme.text.muted,
        Align2::RIGHT_CENTER,
    );
    let _ = cut.top(m.space(space::XS));
    for card in &cards {
        let lines: Vec<&str> = card.text.lines().collect();
        let h = m.px(LIVE_ROW_PAD) * 2.0
            + m.px(size::CAPTION_H)
            + m.px(LIVE_LINE_H) * lines.len() as f32;
        let row = cut.top(h);
        let (fill, border) = if card.live {
            (theme.warm_fill, theme.emphasis)
        } else {
            (theme.surface.card, theme.border.subtle)
        };
        ui.painter().rect(
            row,
            m.radius(radius::MD),
            fill,
            Stroke::new(if card.live { 2.0 } else { 1.0 }, border),
            StrokeKind::Inside,
        );
        let text = row.shrink2(Vec2::new(m.space(space::MD), m.px(LIVE_ROW_PAD)));
        let mut rc = Cut::new(text);
        patmos_kit::paint_text(
            ui,
            rc.top(m.px(size::CAPTION_H)),
            &card.heading,
            m.strong(TextRole::Caption),
            if card.live {
                theme.emphasis
            } else {
                theme.text.muted
            },
            Align2::LEFT_CENTER,
        );
        for line in lines {
            let r = rc.top(m.px(LIVE_LINE_H));
            let shown = patmos_kit::ellipsize(ui, line, m.font(TextRole::Small), r.width());
            patmos_kit::paint_text(
                ui,
                r,
                &shown,
                m.font(TextRole::Small),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
        }
        let _ = cut.top(m.space(space::XS));
    }
    let _ = en;
}
