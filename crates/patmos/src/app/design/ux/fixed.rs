//! Draft for ticket 73: a section that is in every run order.

use eframe::egui::{self, Rect, Vec2};
use patmos_kit::{Icon, TextRole, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, HEAD_H, Parts, Pen, Row, bottom_bar, middle, say, window};
use super::service::{FOLDED_H, fundos, live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fixed",
    states: &["menu", "fixed", "remove", "add"],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
const ROW_H: f32 = 35.0;

/// The window around the run order, the same in the draft and in the built screen.
pub(super) fn around(pen: &mut Pen<'_>, parts: &Parts, lang: &str) {
    let song = lyrics(lang);
    let strip = pen.m.px(FOLDED_H);
    let (mut centre, mut right) = (parts.centre, parts.right);
    centre.max.y -= strip;
    right.max.y -= strip;
    song_centre(pen, centre, &song, LIVE, Some(LIVE + 1), false, lang);
    live_rows(pen, right, &song, LIVE, Some(LIVE + 1), lang);
    let below = Rect::from_min_max(
        centre.left_bottom(),
        egui::Pos2::new(parts.window.right(), parts.bottom.top()),
    );
    fundos(pen, below, false, lang);
    bottom_bar(pen, parts, lang, Bar::at(parts.left.right()));
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let song = lyrics(lang);
    around(&mut pen, &parts, lang);

    let list = Rect::from_min_max(
        parts.left.min + Vec2::new(1.0, m.px(HEAD_H)),
        parts.left.max - Vec2::new(1.0, 0.0),
    );
    pen.fill(list, theme.surface.bg);
    let pinned = state != "menu";
    let gone = state == "add";
    let mut rows = Vec::new();
    if !gone {
        rows.push((None, say(lang, "Boas-vindas", "Welcome")));
        rows.push((Some(Icon::Play), say(lang, "Abertura", "Opening loop")));
        rows.push((
            Some(Icon::Copy),
            say(lang, "Wi-Fi e ofertas", "Wi-Fi and offering"),
        ));
    }
    rows.push((None, say(lang, "Louvor", "Singing")));
    rows.push((Some(Icon::MusicNote), song.title));
    rows.push((
        Some(Icon::MusicNote),
        say(lang, "Quão grande é o meu Deus", "How great is our God"),
    ));
    let mut dots = Rect::NOTHING;
    let mut end = list.top();
    for (index, (icon, name)) in rows.iter().enumerate() {
        let at = Rect::from_min_size(
            list.min + Vec2::new(m.space(space::XS), index as f32 * m.px(ROW_H) + 4.0),
            Vec2::new(list.width() - m.space(space::MD), m.px(size::CONTROL)),
        );
        end = at.bottom();
        let first = index == 0 && !gone;
        if *name == song.title {
            pen.boxed(at, radius::MD, theme.surface.card, 2.0, theme.emphasis);
        }
        let mut row = Row::new(
            at.shrink2(Vec2::new(m.space(space::SM), 0.0)),
            m.space(space::SM),
        );
        let more = middle(
            row.take_right(m.px(size::CONTROL_SM)),
            m.px(size::CONTROL_SM),
        );
        pen.icon_button(more, Icon::Dots, first && state == "menu");
        if first {
            dots = more;
        }
        if let Some(icon) = icon {
            let mark = row.take(m.px(size::ICON));
            pen.icon(mark, *icon, theme.text.soft);
            pen.text(row.rest, name, TextRole::Body, theme.text.primary);
        } else {
            let mark = row.take(m.px(size::ICON));
            pen.icon(mark, Icon::CaretDown, theme.text.muted);
            let word = row.take(pen.width(name, TextRole::Body));
            pen.strong(word, name, TextRole::Body, theme.text.soft);
            if first && pinned {
                let pin = row.take(m.px(size::ICON));
                pen.icon(pin, Icon::PushPin, theme.text.soft);
            }
        }
    }
    let add = Rect::from_min_size(
        egui::Pos2::new(list.left() + m.space(space::XS), end + m.space(space::XS)),
        Vec2::new(list.width() - m.space(space::MD), m.px(size::CONTROL)),
    );
    pen.button(
        add,
        say(lang, "Adicionar", "Add"),
        patmos_kit::Variant::Outline,
        Some(Icon::Plus),
    );
    let ink = theme.text.primary;
    match state {
        "menu" => {
            let entries = [
                Some((say(lang, "Renomear", "Rename"), ink)),
                Some((say(lang, "Autoplay da seção…", "Section autoplay…"), ink)),
                Some((
                    say(
                        lang,
                        "Fixar em todos os roteiros",
                        "Keep in every run order",
                    ),
                    ink,
                )),
                None,
                Some((say(lang, "Remover…", "Remove…"), theme.tones.danger.fill)),
            ];
            let _ = pen.menu(dots.left_bottom(), 232.0, &entries);
        }
        "add" => {
            let back = say(lang, "Boas-vindas (fixa)", "Welcome (in every one)");
            let entries = [
                Some((say(lang, "Música", "Song"), ink)),
                Some((say(lang, "Mídia", "Media"), ink)),
                Some(("Slide", ink)),
                None,
                Some((say(lang, "Seção", "Section"), ink)),
                Some((back, ink)),
            ];
            let _ = pen.menu(add.left_bottom(), 232.0, &entries);
        }
        "remove" => {
            let _ = patmos_kit::choose(
                pen.ui.ctx(),
                m,
                "ux-fixed-remove",
                patmos_kit::Choice {
                    title: say(
                        lang,
                        "Remover a seção Boas-vindas?",
                        "Remove the section Welcome?",
                    ),
                    body: say(
                        lang,
                        "Ela está em todos os roteiros, com 2 itens. As músicas, os slides e a mídia ficam na Biblioteca.",
                        "It is in every run order, with 2 items. The songs, slides and media stay in the Library.",
                    ),
                    confirm_label: say(lang, "Só neste roteiro", "Only from this one"),
                    cancel_label: say(lang, "Cancelar", "Cancel"),
                    aside_label: say(lang, "De todos os roteiros", "From every run order"),
                },
            );
        }
        _ => {}
    }
}
