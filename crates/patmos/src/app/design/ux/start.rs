//! Draft for ticket 25: a new install, from nothing to the first run order.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use patmos_kit::{Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, HEAD_H, Pen, Row, bottom_bar, middle, page_head, say, window_with};
use super::service::{FOLDED_H, fundos};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-start",
    states: &["step-1", "step-2", "step-3", "nothing-found"],
    frames: DESIGN,
    draw,
};

const STEP_H: f32 = 112.0;
const WIDE: f32 = 620.0;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window_with(ui, lang, false, |input| input.run_order.rows = &[]);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let bar = Bar {
        previous: false,
        next: false,
        page: state == "nothing-found",
        ..Bar::at(parts.left.right())
    };
    bottom_bar(&mut pen, &parts, lang, bar);
    let list = Rect::from_min_max(
        parts.left.min + Vec2::new(0.0, m.px(HEAD_H)),
        parts.left.max,
    );
    pen.fill(list.shrink(1.0), theme.surface.bg);
    let button = Rect::from_center_size(
        Pos2::new(list.center().x, list.top() + m.px(96.0)),
        Vec2::new(list.width() - m.space(space::LG) * 2.0, m.px(size::CONTROL)),
    );
    let text = Rect::from_min_max(
        list.min + Vec2::splat(m.space(space::LG)),
        Pos2::new(list.right(), button.top() - m.space(space::MD)),
    );
    let empty = say(
        lang,
        "Nada no roteiro ainda",
        "Nothing in the run order yet",
    );
    pen.centred(text, empty, TextRole::Body, theme.text.muted);
    let add = say(lang, "Adicionar música", "Add a song");
    pen.button(button, add, Variant::Secondary, Some(Icon::Plus));

    // Nothing is live: the right panel is Programa and empty under it.
    let picture = parts.right.width() * 9.0 / 16.0 + m.px(HEAD_H);
    let under = Rect::from_min_max(parts.right.min + Vec2::new(0.0, picture), parts.right.max);
    pen.fill(under, theme.surface.bg);
    if state == "nothing-found" {
        nothing_found(&mut pen, parts.centre, lang);
        return;
    }
    let mut centre = parts.centre;
    centre.max.y -= m.px(FOLDED_H);
    let below = Rect::from_min_max(
        centre.left_bottom(),
        Pos2::new(parts.window.right(), parts.bottom.top()),
    );
    fundos(&mut pen, below, false, lang);
    let now = match state {
        "step-1" => 0,
        "step-2" => 1,
        _ => 2,
    };
    steps(&mut pen, centre, now, lang);
}

fn steps(pen: &mut Pen<'_>, centre: Rect, now: usize, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(centre, theme.surface.bg);
    let width = m.px(WIDE).min(centre.width() - m.space(space::XXL) * 2.0);
    let total = m.px(HEAD_H) + (m.px(STEP_H) + m.space(space::MD)) * 3.0 + m.px(size::CONTROL);
    let mut at = Rect::from_center_size(centre.center(), Vec2::new(width, total));
    let head = Rect::from_min_size(at.min, Vec2::new(width, m.px(HEAD_H)));
    let title = say(lang, "Três passos para começar", "Three steps to start");
    pen.strong(head, title, TextRole::Title, theme.text.primary);
    let skip = Rect::from_min_max(
        Pos2::new(
            head.right() - m.px(72.0),
            head.center().y - m.px(size::CONTROL) * 0.5,
        ),
        Pos2::new(head.right(), head.center().y + m.px(size::CONTROL) * 0.5),
    );
    pen.button(skip, say(lang, "Pular", "Skip"), Variant::Ghost, None);
    at.min.y = head.bottom();
    let steps = [
        (
            say(lang, "Tela da igreja", "The church's screen"),
            [
                say(
                    lang,
                    "Encontramos: Projetor (1920 × 1080).",
                    "Found: Projector (1920 × 1080).",
                ),
                say(
                    lang,
                    "Mostre a imagem de teste e veja se ela aparece na parede.",
                    "Show the test picture and see if it is on the wall.",
                ),
            ],
            say(lang, "Mostrar teste", "Show the test"),
            Some(say(lang, "Outra tela…", "Another screen…")),
        ),
        (
            say(lang, "Músicas", "Songs"),
            [
                say(
                    lang,
                    "Cole a letra de uma música,",
                    "Paste the lyrics of a song,",
                ),
                say(
                    lang,
                    "ou importe uma pasta com os arquivos de letra que você já tem.",
                    "or import a folder with the lyrics files you already have.",
                ),
            ],
            say(lang, "Colar uma letra", "Paste lyrics"),
            Some(say(lang, "Importar pasta…", "Import a folder…")),
        ),
        (
            say(lang, "Primeiro roteiro", "First run order"),
            [
                say(
                    lang,
                    "Coloque as músicas na ordem do culto.",
                    "Put the songs in the order of the service.",
                ),
                say(
                    lang,
                    "Depois é só clicar em cada slide.",
                    "Then click each slide to show it.",
                ),
            ],
            say(lang, "Montar o roteiro", "Make the run order"),
            None,
        ),
    ];
    for (index, (name, lines, main, other)) in steps.iter().enumerate() {
        let card = Rect::from_min_size(
            at.min + Vec2::new(0.0, index as f32 * (m.px(STEP_H) + m.space(space::MD))),
            Vec2::new(width, m.px(STEP_H)),
        );
        let done = index < now;
        let on = index == now;
        let border = if on {
            theme.accent.base
        } else {
            theme.border.subtle
        };
        pen.boxed(card, radius::LG, theme.surface.card, 1.0, border);
        let mut row = Row::new(card.shrink(m.space(space::LG)), m.space(space::LG));
        let mark = row.take(m.px(size::CONTROL));
        let circle = Rect::from_min_size(mark.min, Vec2::splat(m.px(size::CONTROL)));
        if done {
            pen.boxed(
                circle,
                radius::FULL,
                theme.status.good,
                1.0,
                theme.status.good,
            );
            pen.icon(circle, Icon::Check, Color32::WHITE);
        } else {
            let fill = if on {
                theme.accent.base
            } else {
                theme.surface.control
            };
            pen.boxed(circle, radius::FULL, fill, 1.0, border);
            let ink = if on { theme.accent.on } else { theme.text.soft };
            pen.centred(circle, &(index + 1).to_string(), TextRole::Title, ink);
        }
        let ink = if on || done {
            theme.text.primary
        } else {
            theme.text.muted
        };
        let line_h = m.px(20.0);
        let title = Rect::from_min_size(row.rest.min, Vec2::new(row.rest.width(), line_h));
        pen.strong(title, name, TextRole::Title, ink);
        for (number, line) in lines.iter().enumerate() {
            let at = title.translate(Vec2::new(0.0, line_h * (number + 1) as f32));
            pen.text(at, line, TextRole::Body, theme.text.muted);
        }
        let foot = Rect::from_min_max(
            Pos2::new(row.rest.left(), row.rest.bottom() - m.px(size::CONTROL_SM)),
            row.rest.max,
        );
        let mut row = Row::new(foot, m.space(space::MD));
        let variant = if on {
            Variant::Default
        } else {
            Variant::Secondary
        };
        let button = row.take(m.px(160.0));
        pen.keyed(button, main, variant, None, None, on || done);
        if let Some(other) = other {
            let button = row.take(m.px(140.0));
            pen.keyed(button, other, Variant::Ghost, None, None, on || done);
        }
    }
    let emet = Rect::from_min_max(
        Pos2::new(at.left(), at.bottom() - m.px(size::CONTROL)),
        at.max,
    );
    let text = say(
        lang,
        "A igreja usa o Emet? Conecte e ele traz as músicas e o roteiro do culto.",
        "Does the church use Emet? Connect it for the songs and the run order.",
    );
    pen.centred(emet, text, TextRole::Small, theme.accent.light);
}

fn nothing_found(pen: &mut Pen<'_>, rect: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let body =
        page_head(pen, rect, say(lang, "Biblioteca", "Library"), lang).shrink(m.space(space::LG));
    let field = Rect::from_min_size(body.min, Vec2::new(body.width(), m.px(size::CONTROL)));
    pen.field(
        field,
        say(lang, "manhã no monte", "morning on the hill"),
        "",
        true,
    );
    let text = Rect::from_min_size(
        field.left_bottom() + Vec2::new(0.0, m.px(64.0)),
        Vec2::new(body.width(), m.px(size::CONTROL)),
    );
    let none = say(
        lang,
        "Nenhuma música com esse nome.",
        "No song with that name.",
    );
    pen.centred(text, none, TextRole::Body, theme.text.muted);
    let button = Rect::from_center_size(
        text.center_bottom() + Vec2::new(0.0, m.px(size::CONTROL)),
        Vec2::new(m.px(280.0), m.px(size::CONTROL)),
    );
    let make = say(
        lang,
        "Criar \"manhã no monte\"",
        "Create \"morning on the hill\"",
    );
    pen.button(
        middle(button, m.px(size::CONTROL)),
        make,
        Variant::Default,
        Some(Icon::Plus),
    );
}
