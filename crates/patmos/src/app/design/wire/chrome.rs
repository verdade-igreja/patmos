//! The operator window around every wireframe: top bar, run order, Programa and Próximo.
//!
//! Every prep screen opens inside this window, so the run order and the output stay in view.
//! Only the centre column changes; `window` returns it.

use eframe::egui::{Align2, Pos2, Rect};
use patmos_kit::TextRole;

use super::kit::{Look, Mark, Wf, r};

pub(super) const W: f32 = 1920.0;
pub(super) const H: f32 = 1080.0;
pub(super) const BAR_H: f32 = 48.0;
pub(super) const RUN_W: f32 = 320.0;
pub(super) const OUT_W: f32 = 384.0;
pub(super) const HEAD_H: f32 = 46.0;

/// Picks the pt-BR or the English string.
pub(super) fn l<'s>(lang: &str, pt: &'s str, en: &'s str) -> &'s str {
    if lang == "en" { en } else { pt }
}

/// What the run order shows: which row is live and which is open.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Run {
    /// A service in progress: the second song live.
    Live,
    /// Getting ready: nothing live yet.
    Prep,
}

/// Draws the window and returns the centre column under its header.
/// `head` is the centre header's title; `back` adds the "← Voltar" that closes the page.
pub(super) fn window(wf: &mut Wf<'_>, lang: &str, run: Run, head: &str, back: bool) -> Rect {
    wf.fill(r(0.0, 0.0, W, H), wf.t.surface.bg);
    top_bar(wf, lang, run);
    run_order(wf, lang, run);
    output(wf, lang, run);

    let centre = Rect::from_min_max(Pos2::new(RUN_W, BAR_H), Pos2::new(W - OUT_W, H));
    wf.fill(centre, wf.t.surface.bg);
    let header = r(centre.left(), centre.top(), centre.width(), HEAD_H);
    wf.fill(header, wf.t.surface.panel);
    wf.hline(header.left(), header.right(), header.bottom() - 1.0);
    let mut x = header.left() + 12.0;
    if back {
        wf.button(
            r(x, header.top() + 7.0, 92.0, 32.0),
            l(lang, "←  Voltar", "←  Back"),
            Look::Ghost,
        );
        x += 104.0;
        wf.vline(x - 6.0, header.top() + 10.0, header.bottom() - 10.0);
        x += 6.0;
    }
    wf.text_in(
        r(x, header.top(), 600.0, HEAD_H),
        head,
        wf.strong(TextRole::Title),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    wf.vline(centre.left(), centre.top(), centre.bottom());
    wf.vline(centre.right(), centre.top(), centre.bottom());
    Rect::from_min_max(
        Pos2::new(centre.left() + 1.0, header.bottom()),
        Pos2::new(centre.right() - 1.0, H),
    )
}

/// Brand, three menus, the tally and the command keys.
fn top_bar(wf: &mut Wf<'_>, lang: &str, run: Run) {
    let bar = r(0.0, 0.0, W, BAR_H);
    wf.panel(bar);
    wf.hline(0.0, W, BAR_H - 1.0);
    wf.text_in(
        r(16.0, 0.0, 100.0, BAR_H),
        "Patmos",
        wf.strong(TextRole::Title),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    let menus = [
        l(lang, "Roteiro", "Run order"),
        l(lang, "Biblioteca", "Library"),
        l(lang, "Configurações", "Settings"),
        l(lang, "Ver", "View"),
    ];
    let mut x = 110.0;
    for m in menus {
        let w = 18.0 + m.len() as f32 * 7.4;
        wf.button(r(x, 8.0, w, 32.0), m, Look::Ghost);
        x += w + 4.0;
    }
    if run == Run::Live {
        let b = wf.badge(Pos2::new(470.0, 15.0), l(lang, "AO VIVO", "LIVE"), true);
        wf.text_in(
            r(b.right() + 10.0, 0.0, 300.0, BAR_H),
            l(
                lang,
                "Quão grande é o meu Deus   2 / 6",
                "How great is our God   2 / 6",
            ),
            wf.strong(TextRole::Body),
            wf.t.emphasis,
            Align2::LEFT_CENTER,
        );
    }
    let keys = [
        ("F1", l(lang, "Reiniciar", "Restart")),
        ("F2", l(lang, "Esconder texto", "Hide text")),
        ("F3", l(lang, "Esconder tudo", "Hide all")),
        ("F4", l(lang, "Tirar fundo", "Clear bg")),
        ("F5", l(lang, "Congelar", "Freeze")),
        ("F6", l(lang, "Tirar anúncios", "Clear announcements")),
        ("A", "Auto"),
    ];
    let kw = 128.0;
    let mut kx = W - 12.0 - kw * keys.len() as f32 - 4.0 * (keys.len() - 1) as f32;
    for (cap, label) in keys {
        wf.key(r(kx, 8.0, kw, 32.0), cap, label, false);
        kx += kw + 4.0;
    }
}

/// The run order, as part 02 froze it.
fn run_order(wf: &mut Wf<'_>, lang: &str, run: Run) {
    let col = r(0.0, BAR_H, RUN_W, H - BAR_H);
    wf.panel(col);
    wf.text_in(
        r(16.0, BAR_H, 220.0, HEAD_H),
        l(lang, "Culto de domingo", "Sunday service"),
        wf.strong(TextRole::Title),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    wf.icon(r(RUN_W - 44.0, BAR_H + 7.0, 32.0, 32.0), "•••", false);
    wf.hline(0.0, RUN_W, BAR_H + HEAD_H - 1.0);
    let live = run == Run::Live;
    let rows: [(Option<&str>, &str, Mark); 9] = [
        (None, l(lang, "LOUVOR", "WORSHIP"), Mark::Rest),
        (
            Some("♪"),
            l(lang, "Grande é o Senhor", "Great is the Lord"),
            Mark::Rest,
        ),
        (
            Some("♪"),
            l(lang, "Quão grande é o meu Deus", "How great is our God"),
            if live { Mark::Live } else { Mark::Rest },
        ),
        (
            Some("♪"),
            l(lang, "Tu és fiel, Senhor", "You are faithful, Lord"),
            Mark::Rest,
        ),
        (None, l(lang, "PALAVRA", "WORD"), Mark::Rest),
        (
            Some("¶"),
            l(lang, "Sermão: Romanos 8", "Sermon: Romans 8"),
            Mark::Rest,
        ),
        (
            Some("▶"),
            l(lang, "Vinheta da série", "Series opener"),
            Mark::Rest,
        ),
        (None, l(lang, "AVISOS", "ANNOUNCEMENTS"), Mark::Rest),
        (
            Some("i"),
            l(lang, "Retiro de jovens", "Youth retreat"),
            Mark::Rest,
        ),
    ];
    let mut y = BAR_H + HEAD_H + 8.0;
    for (glyph, title, mark) in rows {
        match glyph {
            None => {
                wf.caption(Pos2::new(20.0, y + 10.0), title);
                y += 32.0;
            }
            Some(g) => {
                wf.row(r(8.0, y, RUN_W - 16.0, 34.0), Some(g), title, "", mark);
                y += 36.0;
            }
        }
    }
}

/// Programa and Próximo, stacked, with the slide on each.
fn output(wf: &mut Wf<'_>, lang: &str, run: Run) {
    let x = W - OUT_W;
    let col = r(x, BAR_H, OUT_W, H - BAR_H);
    wf.panel(col);
    let pw = OUT_W - 24.0;
    let ph = pw * 9.0 / 16.0;
    wf.text(
        Pos2::new(x + 12.0, BAR_H + 14.0),
        l(lang, "Programa", "Program"),
        wf.strong(TextRole::Body),
        wf.t.text.primary,
    );
    let prog = r(x + 12.0, BAR_H + 38.0, pw, ph);
    let next = r(x + 12.0, prog.bottom() + 44.0, pw, ph);
    if run == Run::Live {
        wf.slide(
            prog,
            &[
                l(lang, "Quão grande é o meu Deus", "How great is our God"),
                l(lang, "cantarei, quão grande", "sing with me, how great"),
            ],
            TextRole::Body,
        );
        wf.outline(prog.expand(2.0), wf.t.emphasis, 2.0, 6);
        wf.slide(
            next,
            &[
                l(lang, "Ele é o princípio e o fim", "He is the start and end"),
                l(lang, "Cordeiro e Leão", "the lamb and lion"),
            ],
            TextRole::Body,
        );
    } else {
        wf.fill(prog, wf.t.surface.card);
        wf.outline(prog, wf.t.border.subtle, 1.0, 4);
        wf.fill(next, wf.t.surface.card);
        wf.outline(next, wf.t.border.subtle, 1.0, 4);
    }
    wf.text(
        Pos2::new(x + 12.0, prog.bottom() + 20.0),
        l(lang, "Próximo", "Next"),
        wf.strong(TextRole::Body),
        wf.t.text.primary,
    );
}
