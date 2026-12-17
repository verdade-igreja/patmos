//! The redesigned screens, at the design size (1280×680): each is a page in the centre column
//! (724 points wide) of the live window. A 1920×1080 screen draws the same at scale 1.5.

use eframe::egui::{Align2, Pos2, Rect};
use patmos_kit::TextRole;

use super::chrome::{Run, l, window};
use super::kit::{Look, Mark, Wf, r};
use super::parts::{
    action, chip, footer, group_closed, group_open, monitor, row2, search, slider, tabs, thumb,
};

const PAD: f32 = 16.0;
const GAP: f32 = 12.0;

/// A settings page in the left list: its name, its state and the state's dot colour.
type Setting<'a> = (&'a str, &'a str, eframe::egui::Color32);

fn library_tabs(wf: &Wf<'_>, lang: &str, body: Rect, chosen: usize) -> f32 {
    tabs(
        wf,
        body.left() + PAD - 8.0,
        body.top() + 4.0,
        body.right() - PAD,
        &[
            l(lang, "Músicas", "Songs"),
            l(lang, "Slides", "Slides"),
            l(lang, "Mídia", "Media"),
            l(lang, "Anúncios", "Notices"),
        ],
        chosen,
    )
}

/// The "adding to" chip in the page header: where the chosen thing goes.
fn target(wf: &Wf<'_>, lang: &str, body: Rect, section: (&str, &str)) -> Rect {
    let label = if lang == "en" {
        format!("Adding to  {}  ▼", section.1)
    } else {
        format!("Adicionando em  {}  ▼", section.0)
    };
    let w = 216.0;
    let rect = r(body.right() - PAD - w, body.top() - 39.0, w, 32.0);
    wf.button(rect, &label, Look::Chosen);
    rect
}

/// The foot's main action, at the right; returns its rect.
fn main_action(wf: &Wf<'_>, bar: Rect, w: f32, label: &str, key: &str) -> Rect {
    let rect = r(bar.right() - PAD - w, bar.top() + 10.0, w, 36.0);
    action(wf, rect, label, key);
    rect
}

/// A secondary action left of `of`.
fn second_action(wf: &Wf<'_>, of: Rect, w: f32, label: &str) -> Rect {
    let rect = r(of.left() - GAP - w, of.top(), w, of.height());
    wf.button(rect, label, Look::Plain);
    rect
}

fn hint(wf: &Wf<'_>, bar: Rect, s: &str) {
    wf.muted(Pos2::new(bar.left() + PAD, bar.center().y - 7.0), s);
}

/// Thumbnails in `cols` columns from `top`, filling `width`.
fn thumbs(
    wf: &Wf<'_>,
    x: f32,
    top: f32,
    width: f32,
    cols: usize,
    slides: &[(&str, [&str; 2])],
    chosen: Option<usize>,
) {
    let gap = 10.0;
    let tw = (width - gap * (cols as f32 - 1.0)) / cols as f32;
    let th = tw * 9.0 / 16.0 + 18.0;
    for (i, (label, lines)) in slides.iter().enumerate() {
        let col = (i % cols) as f32;
        let rowi = (i / cols) as f32;
        let rect = r(x + col * (tw + gap), top + rowi * (th + gap), tw, th);
        let mark = if chosen == Some(i) {
            Mark::Selected
        } else {
            Mark::Rest
        };
        thumb(wf, rect, label, lines, mark);
    }
}

const LUZ: [(&str, [&str; 2]); 4] = [
    (
        "1 · Verso",
        ["A luz desce a escada", "e para em cada porta"],
    ),
    (
        "2 · Verso",
        ["quem desce não tem pressa", "quem sobe não tem medo"],
    ),
    (
        "3 · Refrão",
        ["Luz, luz na escada", "ninguém fica no escuro"],
    ),
    (
        "4 · Refrão",
        ["sobe, sobe devagar", "que a casa é de todos"],
    ),
];

const CASA: [(&str, [&str; 2]); 6] = [
    ("1 · V1", ["O vento abre a porta", "e a casa fica em paz"]),
    ("2 · V1", ["Uma luz na mesa", "espera quem chegar"]),
    ("3 · C", ["Canta, casa, canta", "o dia já chegou"]),
    ("4 · C", ["Há pão no meio da sala", "e lugar para os dois"]),
    ("5 · V2", ["A luz desce a escada", "e para em cada porta"]),
    ("6 · C", ["Canta, casa, canta", "o dia já chegou"]),
];

const CASA_LYRICS: [&str; 15] = [
    "[Verso 1]",
    "O vento abre a porta",
    "e a casa fica em paz",
    "Uma luz na mesa",
    "espera quem chegar",
    "",
    "[Refrão]",
    "Canta, casa, canta",
    "o dia já chegou",
    "Há pão no meio da sala",
    "e lugar para os dois",
    "",
    "[Verso 2]",
    "A luz desce a escada",
    "e para em cada porta",
];

// ---------------------------------------------------------------- library: songs

pub(super) fn library_songs(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    let t = target(wf, lang, body, ("LOUVOR", "WORSHIP"));
    wf.note(Pos2::new(t.left() - 14.0, t.center().y), 3);
    wf.note(Pos2::new(body.left() + 4.0, body.top() - 23.0), 1);
    let tabs_bottom = library_tabs(wf, lang, body, 0);
    wf.note(Pos2::new(body.right() - PAD - 8.0, body.top() + 24.0), 2);
    let (main, bar) = footer(wf, body);

    // Left: search, then the list; "+ Nova música" closes it.
    let x = main.left() + PAD;
    let lw = 290.0;
    let mut y = tabs_bottom + 12.0;
    search(
        wf,
        r(x, y, lw, 32.0),
        l(
            lang,
            "Buscar título, artista ou letra",
            "Search title, artist or lyrics",
        ),
    );
    y += 42.0;
    let songs = [
        ("Casa aberta", "Banda do Pátio", true),
        ("Luz na escada", "Vozes do Morro", false),
        ("Mesa do meio-dia", "Coral da Praça", true),
        ("Noite clara", "Coral da Noite", false),
        ("Pão na mesa", "Voz e Violão", false),
        ("Porta sem chave", "Duo da Janela", false),
        ("Rio pequeno", "Grupo do Rio", false),
    ];
    for (i, (title, artist, used)) in songs.iter().enumerate() {
        let rect = r(x, y, lw, 44.0);
        row2(
            wf,
            rect,
            title,
            artist,
            "",
            if i == 1 { Mark::Selected } else { Mark::Rest },
        );
        if *used {
            wf.badge(
                Pos2::new(rect.right() - 86.0, rect.top() + 13.0),
                l(lang, "no roteiro", "in run order"),
                false,
            );
        }
        y += 46.0;
    }
    wf.dashed(
        r(x, y + 2.0, lw, 34.0),
        l(lang, "+  Nova música", "+  New song"),
    );
    wf.note(Pos2::new(x + lw - 8.0, y + 19.0), 7);

    // Right: the chosen song, as it will look.
    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, tabs_bottom + 8.0, main.bottom() - 8.0);
    let mut y = tabs_bottom + 12.0;
    wf.title(Pos2::new(px, y), "Luz na escada");
    wf.button(
        r(px + pw - 72.0, y - 4.0, 72.0, 28.0),
        l(lang, "Editar", "Edit"),
        Look::Plain,
    );
    y += 24.0;
    wf.muted(
        Pos2::new(px, y),
        l(
            lang,
            "Vozes do Morro  ·  Tom G  ·  7 slides",
            "Vozes do Morro  ·  Key G  ·  7 slides",
        ),
    );
    y += 24.0;
    let mut cx = px;
    for (i, v) in [
        l(lang, "Original", "Original"),
        l(lang, "Acústica", "Acoustic"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, y), v, i == 0).right() + 6.0;
    }
    y += 36.0;
    wf.caption(
        Pos2::new(px, y),
        l(
            lang,
            "Arranjo   V1  C  V2  C  B  C",
            "Arrangement   V1  C  V2  C  B  C",
        ),
    );
    y += 22.0;
    thumbs(wf, px, y, pw, 2, &LUZ, None);
    wf.note(Pos2::new(px + pw - 6.0, y + 6.0), 4);

    // Foot: add (main) or show it now without adding (task 5).
    let a = main_action(
        wf,
        bar,
        210.0,
        l(lang, "Adicionar em Louvor", "Add to Worship"),
        "Enter",
    );
    let s = second_action(wf, a, 150.0, l(lang, "Mostrar agora", "Show now"));
    wf.note(Pos2::new(a.left() - 6.0, a.top() - 2.0), 5);
    wf.note(Pos2::new(s.left() - 6.0, s.top() - 2.0), 6);
    hint(
        wf,
        bar,
        l(
            lang,
            "Arraste para uma seção do roteiro.",
            "Drag onto a run order section.",
        ),
    );
}

// ---------------------------------------------------------------- one song page

pub(super) fn song(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Prep, "Casa aberta", true);
    // Version is a page-level switch: it sits in the header, with the rare actions in "•••".
    let mut cx = body.right() - PAD - 250.0;
    for (i, v) in [
        l(lang, "Original", "Original"),
        l(lang, "Acústica", "Acoustic"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, body.top() - 37.0), v, i == 1).right() + 6.0;
    }
    chip(wf, Pos2::new(cx, body.top() - 37.0), "+", false);
    wf.icon(
        r(body.right() - PAD - 32.0, body.top() - 39.0, 32.0, 32.0),
        "•••",
        false,
    );
    wf.note(Pos2::new(body.right() - PAD - 262.0, body.top() - 23.0), 8);
    let (main, bar) = footer(wf, body);

    let x = main.left() + PAD;
    let w = main.width() - 2.0 * PAD;
    let mut y = main.top() + 10.0;
    wf.field(
        r(x, y, 300.0, 50.0),
        Some(l(lang, "Título", "Title")),
        "Casa aberta",
        false,
    );
    wf.field(
        r(x + 312.0, y, 290.0, 50.0),
        Some(l(lang, "Artista", "Artist")),
        "Banda do Pátio",
        false,
    );
    wf.field(
        r(x + 614.0, y, w - 614.0, 50.0),
        Some(l(lang, "Tom", "Key")),
        "D",
        false,
    );
    y += 62.0;

    // Left: the lyrics, and how they split.
    let lw = 300.0;
    let tb = r(x, y, lw, main.bottom() - y - 52.0);
    wf.textbox(tb, &CASA_LYRICS);
    let qy = tb.bottom() + 10.0;
    wf.segmented(
        r(x, qy, lw, 32.0),
        &[
            l(lang, "Estrofe", "Stanza"),
            l(lang, "2 linhas", "2 lines"),
            "3",
            "4",
        ],
        1,
    );
    wf.note(Pos2::new(x + lw - 8.0, y + 8.0), 9);

    // Right: arrangement chips, then the slides they make.
    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.caption(
        Pos2::new(px, y),
        l(lang, "Arranjo · arraste", "Arrangement · drag"),
    );
    let mut cx = px;
    for (i, s) in ["V1", "C", "V2", "C", "B", "C"].iter().enumerate() {
        cx = chip(wf, Pos2::new(cx, y + 20.0), s, i == 2).right() + 5.0;
    }
    chip(wf, Pos2::new(cx + 4.0, y + 20.0), "+", false);
    wf.note(Pos2::new(px + pw - 6.0, y + 34.0), 10);
    let sy = y + 60.0;
    wf.caption(Pos2::new(px, sy), l(lang, "Slides · 9", "Slides · 9"));
    thumbs(wf, px, sy + 20.0, pw, 3, &CASA, Some(4));

    hint(
        wf,
        bar,
        l(
            lang,
            "Alterações salvas  ·  Ctrl+Z desfaz",
            "Changes saved  ·  Ctrl+Z undoes",
        ),
    );
    main_action(wf, bar, 140.0, l(lang, "Pronto", "Done"), "Esc");
}

// ---------------------------------------------------------------- a new song, pasted

pub(super) fn song_new(wf: &mut Wf<'_>, lang: &str) {
    let body = window(
        wf,
        lang,
        Run::Live,
        l(lang, "Nova música", "New song"),
        true,
    );
    let t = target(wf, lang, body, ("LOUVOR", "WORSHIP"));
    wf.note(Pos2::new(t.left() - 14.0, t.center().y), 3);
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let mut y = main.top() + 10.0;

    // Left: the paste box. Right: what Patmos understood, as you paste.
    let lw = 300.0;
    wf.caption(
        Pos2::new(x, y),
        l(lang, "1  Cole a letra", "1  Paste the lyrics"),
    );
    let tb = r(x, y + 20.0, lw, main.bottom() - y - 30.0);
    let pasted = [
        "Casa aberta",
        "",
        "O vento abre a porta",
        "e a casa fica em paz",
        "Uma luz na mesa",
        "espera quem chegar",
        "",
        "Refrão:",
        "Canta, casa, canta",
        "o dia já chegou",
        "Há pão no meio da sala",
        "e lugar para os dois",
        "",
        "O vento abre a porta…",
    ];
    wf.textbox(tb, &pasted);
    wf.note(Pos2::new(x + lw - 8.0, y + 28.0), 11);

    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.caption(Pos2::new(px, y), l(lang, "2  Confira", "2  Check"));
    y += 20.0;
    wf.field(
        r(px, y, pw - 96.0, 50.0),
        Some(l(lang, "Título (da 1ª linha)", "Title (from line 1)")),
        "Casa aberta",
        false,
    );
    wf.field(
        r(px + pw - 84.0, y, 84.0, 50.0),
        Some(l(lang, "Tom", "Key")),
        "—",
        true,
    );
    y += 62.0;
    wf.text(
        Pos2::new(px, y),
        l(lang, "Seções encontradas", "Sections found"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    y += 18.0;
    let found = [
        (l(lang, "Verso 1", "Verse 1"), "4"),
        (l(lang, "Refrão", "Chorus"), "4"),
        (l(lang, "Verso 1 (repetido)", "Verse 1 (repeat)"), "V1"),
    ];
    for (name, n) in found {
        wf.row(r(px, y, pw, 30.0), None, name, n, Mark::Rest);
        y += 32.0;
    }
    wf.note(Pos2::new(px + 140.0, y - 105.0), 12);
    y += 6.0;
    wf.text(
        Pos2::new(px, y),
        l(
            lang,
            "Fica assim · 2 linhas por slide",
            "Looks like this · 2 lines a slide",
        ),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    thumbs(wf, px, y + 18.0, pw, 2, &CASA[..2], None);

    hint(wf, bar, l(lang, "Esc descarta.", "Esc discards."));
    let a = main_action(
        wf,
        bar,
        250.0,
        l(
            lang,
            "Salvar e adicionar em Louvor",
            "Save and add to Worship",
        ),
        "Enter",
    );
    second_action(wf, a, 110.0, l(lang, "Só salvar", "Save only"));
}

// ---------------------------------------------------------------- a song shown, outside the run order

pub(super) fn outside(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, "Luz na escada", false);
    let b = wf.badge(
        Pos2::new(body.left() + 132.0, body.top() - 32.0),
        l(lang, "fora do roteiro", "not in the run order"),
        false,
    );
    wf.note(Pos2::new(b.right() + 14.0, b.center().y), 13);
    let a = r(body.right() - PAD - 190.0, body.top() - 39.0, 190.0, 32.0);
    wf.button(
        a,
        l(lang, "Adicionar em Louvor", "Add to Worship"),
        Look::Plain,
    );
    wf.note(Pos2::new(a.left() - 14.0, a.center().y), 14);
    let x = body.left() + PAD;
    let w = body.width() - 2.0 * PAD;
    let gap = 10.0;
    let tw = (w - 2.0 * gap) / 3.0;
    let th = tw * 9.0 / 16.0 + 18.0;
    let slides = [
        (
            "1 · Verso",
            ["A luz desce a escada", "e para em cada porta"],
        ),
        (
            "2 · Verso",
            ["quem desce não tem pressa", "quem sobe não tem medo"],
        ),
        (
            "3 · Refrão",
            ["Luz, luz na escada", "ninguém fica no escuro"],
        ),
        (
            "4 · Refrão",
            ["sobe, sobe devagar", "que a casa é de todos"],
        ),
        (
            "5 · Verso",
            ["A mão que segura o corrimão", "segura a minha também"],
        ),
        (
            "6 · Ponte",
            ["e quando a noite vem", "a escada ainda brilha"],
        ),
    ];
    let top = body.top() + 12.0;
    for (i, (label, lines)) in slides.iter().enumerate() {
        let col = (i % 3) as f32;
        let rowi = (i / 3) as f32;
        let rect = r(x + col * (tw + gap), top + rowi * (th + gap), tw, th);
        thumb(
            wf,
            rect,
            label,
            lines,
            if i == 2 { Mark::Live } else { Mark::Rest },
        );
    }
    wf.muted(
        Pos2::new(x, top + 2.0 * (th + gap) + 8.0),
        l(
            lang,
            "Ao voltar para o roteiro, esta música sai daqui; fica no histórico de hoje.",
            "Going back to the run order drops it from here; it stays in today's history.",
        ),
    );
}

// ---------------------------------------------------------------- library: media

pub(super) fn library_media(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    target(wf, lang, body, ("LOUVOR", "WORSHIP"));
    let tabs_bottom = library_tabs(wf, lang, body, 2);
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let w = main.width() - 2.0 * PAD;
    let mut y = tabs_bottom + 12.0;
    search(
        wf,
        r(x, y, 220.0, 32.0),
        l(lang, "Buscar mídia", "Search media"),
    );
    wf.segmented(
        r(x + 232.0, y, 240.0, 32.0),
        &[
            l(lang, "Tudo", "All"),
            l(lang, "Imagens", "Images"),
            l(lang, "Vídeos", "Videos"),
        ],
        0,
    );
    wf.button(
        r(x + w - 110.0, y, 110.0, 32.0),
        l(lang, "Importar…", "Import…"),
        Look::Plain,
    );
    y += 42.0;
    let mut cx = x;
    for (i, c) in [
        l(lang, "Toda a mídia · 8", "All media · 8"),
        l(lang, "Culto · 4", "Service · 4"),
        l(lang, "Infantil · 4", "Kids · 4"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, y), c, i == 0).right() + 6.0;
    }
    wf.dashed(
        r(cx + 4.0, y, 130.0, 28.0),
        l(lang, "+  Nova coleção", "+  New collection"),
    );
    wf.note(Pos2::new(cx + 148.0, y + 14.0), 15);
    y += 40.0;
    let cols = 3.0;
    let gap = 12.0;
    let tw = (w - gap * (cols - 1.0)) / cols;
    let ph = tw * 9.0 / 16.0;
    let items = [
        ("Abertura.mp4", "0:32", true),
        ("Recado.png", "", false),
        ("Ceia.png", "", false),
        ("Coro.mp4", "2:10", false),
        ("Fundo azul.png", "", true),
        ("Crianças.mp4", "1:05", false),
    ];
    for (i, (name, dur, used)) in items.iter().enumerate() {
        let col = (i % 3) as f32;
        let rowi = (i / 3) as f32;
        let pic = r(x + col * (tw + gap), y + rowi * (ph + 30.0 + gap), tw, ph);
        wf.picture(pic, i as u8);
        if !dur.is_empty() {
            wf.badge(
                Pos2::new(pic.right() - 52.0, pic.bottom() - 24.0),
                &format!("▶ {dur}"),
                false,
            );
        }
        if *used {
            wf.badge(
                Pos2::new(pic.left() + 6.0, pic.top() + 6.0),
                l(lang, "no roteiro", "in run order"),
                false,
            );
        }
        if i == 0 {
            wf.outline(pic.expand(3.0), wf.t.accent.base, 2.0, 6);
        }
        wf.text(
            Pos2::new(pic.left(), pic.bottom() + 8.0),
            name,
            wf.font(TextRole::Body),
            wf.t.text.primary,
        );
    }
    wf.note(Pos2::new(x + tw - 4.0, y + 4.0), 16);

    let a = main_action(
        wf,
        bar,
        210.0,
        l(lang, "Adicionar em Louvor", "Add to Worship"),
        "Enter",
    );
    let s = second_action(
        wf,
        a,
        150.0,
        l(lang, "Usar como fundo", "Use as background"),
    );
    wf.note(Pos2::new(s.left() - 6.0, s.top() - 2.0), 17);
    hint(wf, bar, "Abertura.mp4  ·  0:32");
}

// ---------------------------------------------------------------- library: announcements

pub(super) fn library_announcements(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    target(wf, lang, body, ("AVISOS", "NOTICES"));
    let tabs_bottom = library_tabs(wf, lang, body, 3);
    let (main, bar) = footer(wf, body);

    let x = main.left() + PAD;
    let lw = 250.0;
    let mut y = tabs_bottom + 12.0;
    let list = [
        (
            l(lang, "Portas da frente abertas", "Front doors open"),
            l(lang, "embaixo · fixo · 30 s", "bottom · still · 30 s"),
        ),
        (
            l(lang, "Berçário no salão 2", "Nursery in hall 2"),
            l(lang, "embaixo · rolando", "bottom · scrolling"),
        ),
        (
            l(lang, "Café depois do culto", "Coffee after the service"),
            l(lang, "em cima · fixo · 10 s", "top · still · 10 s"),
        ),
        (
            l(lang, "Estacionamento da rua", "Street parking"),
            l(lang, "embaixo · fixo · 60 s", "bottom · still · 60 s"),
        ),
        (
            l(lang, "Oferta de hoje", "Today's offering"),
            l(lang, "no meio · fixo", "middle · still"),
        ),
    ];
    for (i, (name, detail)) in list.iter().enumerate() {
        let rect = r(x, y, lw, 44.0);
        row2(
            wf,
            rect,
            name,
            detail,
            "",
            if i == 0 { Mark::Selected } else { Mark::Rest },
        );
        if i == 1 {
            wf.badge(
                Pos2::new(rect.right() - 56.0, rect.top() + 13.0),
                l(lang, "NO AR", "ON AIR"),
                true,
            );
            wf.note(Pos2::new(rect.right() + 8.0, rect.center().y), 18);
        }
        y += 46.0;
    }
    wf.dashed(
        r(x, y + 2.0, lw, 34.0),
        l(lang, "+  Novo anúncio", "+  New notice"),
    );

    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, tabs_bottom + 8.0, main.bottom() - 8.0);
    let mut y = tabs_bottom + 12.0;
    let pv = r(px, y, pw, (pw * 9.0 / 16.0).min(200.0));
    wf.picture(pv, 3);
    let strip = r(pv.left(), pv.bottom() - 34.0, pv.width(), 34.0);
    wf.fill(strip, wf.t.surface.scrim);
    wf.text_in(
        strip,
        l(
            lang,
            "As portas da frente ficam abertas até o fim da bênção.",
            "The front doors stay open until the end of the blessing.",
        ),
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.badge(
        Pos2::new(pv.left() + 6.0, pv.top() + 6.0),
        l(lang, "Prévia", "Preview"),
        false,
    );
    wf.note(Pos2::new(pv.right() - 8.0, pv.top() + 8.0), 19);
    y = pv.bottom() + 12.0;
    wf.field(
        r(px, y, pw, 50.0),
        Some(l(lang, "Texto", "Text")),
        l(
            lang,
            "As portas da frente ficam abertas até o fim da bênção.",
            "The front doors stay open until the end of the blessing.",
        ),
        false,
    );
    y += 60.0;
    wf.segmented(
        r(px, y, pw, 30.0),
        &[
            l(lang, "Em cima", "Top"),
            l(lang, "No meio", "Middle"),
            l(lang, "Embaixo", "Bottom"),
        ],
        2,
    );
    y += 40.0;
    let half = (pw - GAP) * 0.4;
    wf.segmented(
        r(px, y, half, 30.0),
        &[l(lang, "Fixo", "Still"), l(lang, "Rolando", "Scroll")],
        0,
    );
    wf.segmented(
        r(px + half + GAP, y, pw - half - GAP, 30.0),
        &["10 s", "30 s", "60 s", "∞"],
        1,
    );

    hint(
        wf,
        bar,
        l(
            lang,
            "Vai ao ar pelo roteiro. F6 tira todos.",
            "Goes on air from the run order. F6 clears all.",
        ),
    );
    main_action(
        wf,
        bar,
        210.0,
        l(lang, "Adicionar em Avisos", "Add to Notices"),
        "Enter",
    );
}

// ---------------------------------------------------------------- lyrics look

pub(super) fn text_look(wf: &mut Wf<'_>, lang: &str) {
    let body = window(
        wf,
        lang,
        Run::Prep,
        l(lang, "Aparência da letra", "Lyrics look"),
        true,
    );
    wf.icon(
        r(body.right() - PAD - 32.0, body.top() - 39.0, 32.0, 32.0),
        "•••",
        false,
    );
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let mut y = main.top() + 10.0;

    // The looks are chips on top: few, and named.
    let mut cx = x;
    for (i, name) in [
        l(lang, "Padrão", "Default"),
        l(lang, "Rodapé", "Footer"),
        l(lang, "Grande", "Large"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, y), name, i == 1).right() + 6.0;
    }
    wf.dashed(r(cx + 4.0, y, 110.0, 28.0), l(lang, "+  Novo", "+  New"));
    wf.muted(
        Pos2::new(cx + 128.0, y + 7.0),
        l(
            lang,
            "Rodapé · usado por 3 músicas",
            "Footer · used by 3 songs",
        ),
    );
    y += 40.0;

    let iw = 300.0;
    let ix = main.right() - PAD - iw;
    let pw = ix - PAD - x;
    let prev = r(x, y, pw, pw * 9.0 / 16.0);
    wf.picture(prev, 5);
    wf.text_in(
        r(prev.left(), prev.bottom() - 60.0, prev.width(), 48.0),
        l(
            lang,
            "Canta, casa, canta\no dia já chegou",
            "Sing, house, sing\nthe day has come",
        ),
        wf.strong(TextRole::Title),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.outline(prev, wf.t.border.subtle, 1.0, 4);
    wf.note(Pos2::new(prev.right() - 8.0, prev.top() + 8.0), 20);
    wf.segmented(
        r(x, prev.bottom() + 10.0, 220.0, 30.0),
        &[
            l(lang, "Verso curto", "Short line"),
            l(lang, "Verso longo", "Long line"),
        ],
        0,
    );

    wf.vline(ix - PAD / 2.0, main.top() + 48.0, main.bottom() - 8.0);
    let mut y = y - 4.0;
    y = group_open(wf, ix, y, iw, l(lang, "Texto", "Text"));
    wf.segmented(
        r(ix, y, iw, 30.0),
        &[
            l(lang, "Sem serifa", "Sans"),
            l(lang, "Serifada", "Serif"),
            "Display",
        ],
        0,
    );
    y += 38.0;
    slider(
        wf,
        r(ix, y, iw, 30.0),
        l(lang, "Tamanho", "Size"),
        0.5,
        "100%",
    );
    y += 34.0;
    slider(
        wf,
        r(ix, y, iw, 30.0),
        l(lang, "Linhas", "Lines"),
        0.25,
        "2",
    );
    y += 36.0;
    wf.switch(Pos2::new(ix, y), l(lang, "Negrito", "Bold"), true);
    wf.switch(
        Pos2::new(ix + 130.0, y),
        l(lang, "Maiúsculas", "Capitals"),
        false,
    );
    y += 38.0;
    for (name, summary) in [
        (
            l(lang, "Cores", "Colours"),
            l(lang, "branco · amarelo", "white · yellow"),
        ),
        (l(lang, "Contorno", "Outline"), "4%"),
        (
            l(lang, "Posição", "Position"),
            l(lang, "embaixo · 5%", "bottom · 5%"),
        ),
        (l(lang, "Fundo", "Background"), l(lang, "nenhum", "none")),
    ] {
        group_closed(wf, r(ix, y, iw, 38.0), name, summary);
        y += 38.0;
    }
    wf.hline(ix, ix + iw, y);
    wf.note(Pos2::new(ix + iw - 6.0, main.top() + 56.0), 21);

    hint(
        wf,
        bar,
        l(
            lang,
            "Alterações salvas  ·  Ctrl+Z desfaz",
            "Changes saved  ·  Ctrl+Z undoes",
        ),
    );
    main_action(wf, bar, 140.0, l(lang, "Pronto", "Done"), "Esc");
}

// ---------------------------------------------------------------- run orders

pub(super) fn run_orders(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Prep, l(lang, "Roteiros", "Run orders"), true);
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let lw = 270.0;
    let mut y = main.top() + 10.0;
    wf.caption(Pos2::new(x, y), l(lang, "Próximos", "Coming up"));
    y += 20.0;
    let coming = [
        (
            l(lang, "Culto de domingo", "Sunday service"),
            l(lang, "hoje · 09:00", "today · 09:00"),
            l(lang, "aberto", "open"),
        ),
        (
            l(lang, "Culto de domingo", "Sunday service"),
            l(lang, "hoje · 18:00", "today · 18:00"),
            "",
        ),
        (
            l(lang, "Culto de Natal", "Christmas service"),
            l(lang, "qua 25 dez · 19:30", "Wed 25 Dec · 19:30"),
            "",
        ),
    ];
    for (i, (name, when, tag)) in coming.iter().enumerate() {
        row2(
            wf,
            r(x, y, lw, 44.0),
            name,
            when,
            tag,
            if i == 0 { Mark::Live } else { Mark::Rest },
        );
        y += 46.0;
    }
    y += 8.0;
    wf.caption(Pos2::new(x, y), l(lang, "Anteriores", "Past"));
    y += 20.0;
    for (name, when) in [
        (
            l(lang, "Culto de quarta", "Wednesday service"),
            l(lang, "qua 18 dez · 19:30", "Wed 18 Dec · 19:30"),
        ),
        (
            l(lang, "Culto de domingo", "Sunday service"),
            l(lang, "dom 15 dez · 09:00", "Sun 15 Dec · 09:00"),
        ),
    ] {
        row2(wf, r(x, y, lw, 44.0), name, when, "", Mark::Rest);
        y += 46.0;
    }
    wf.note(Pos2::new(x + lw - 6.0, main.top() + 40.0), 22);

    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, main.top() + 8.0, main.bottom() - 8.0);
    let mut y = main.top() + 10.0;
    wf.caption(
        Pos2::new(px, y),
        l(
            lang,
            "Novo roteiro  ·  começar de",
            "New run order  ·  start from",
        ),
    );
    y += 20.0;
    let cards = [
        (
            l(lang, "Domingo", "Sunday"),
            l(
                lang,
                "Louvor · Palavra · Avisos",
                "Worship · Word · Notices",
            ),
            true,
        ),
        (
            l(lang, "Quarta", "Wednesday"),
            l(lang, "Louvor · Palavra", "Worship · Word"),
            false,
        ),
        (
            l(lang, "Ceia", "Communion"),
            l(
                lang,
                "Louvor · Ceia · Palavra",
                "Worship · Communion · Word",
            ),
            false,
        ),
        (
            l(lang, "Em branco", "Blank"),
            l(lang, "sem seções", "no sections"),
            false,
        ),
    ];
    let cw = (pw - 10.0) / 2.0;
    for (i, (name, outline, on)) in cards.iter().enumerate() {
        let col = (i % 2) as f32;
        let rowi = (i / 2) as f32;
        let rect = r(px + col * (cw + 10.0), y + rowi * 60.0, cw, 52.0);
        wf.card(rect, if *on { Mark::Selected } else { Mark::Rest });
        wf.text(
            Pos2::new(rect.left() + 12.0, rect.top() + 9.0),
            name,
            wf.strong(TextRole::Body),
            wf.t.text.primary,
        );
        wf.text(
            Pos2::new(rect.left() + 12.0, rect.top() + 29.0),
            outline,
            wf.font(TextRole::Small),
            wf.t.text.soft,
        );
    }
    y += 2.0 * 60.0 + 2.0;
    wf.text(
        Pos2::new(px, y),
        l(
            lang,
            "Copiar: botão direito num roteiro  ·  Editar modelos…",
            "Copy: right-click a run order  ·  Edit templates…",
        ),
        wf.font(TextRole::Small),
        wf.t.accent.light,
    );
    wf.note(Pos2::new(px + pw - 6.0, main.top() + 38.0), 23);
    y += 30.0;
    wf.field(
        r(px, y, 150.0, 50.0),
        Some(l(lang, "Dia", "Day")),
        l(lang, "dom 29 dez", "Sun 29 Dec"),
        false,
    );
    wf.text(
        Pos2::new(px + 162.0, y),
        l(lang, "Horário", "Time"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px + 162.0, y + 18.0, pw - 162.0, 32.0),
        &["09:00", "18:00", l(lang, "Outro", "Other")],
        0,
    );
    y += 62.0;
    wf.field(
        r(px, y, pw, 50.0),
        Some(l(lang, "Nome", "Name")),
        l(lang, "Culto de domingo", "Sunday service"),
        false,
    );

    hint(
        wf,
        bar,
        l(
            lang,
            "O roteiro aberto segue no ar.",
            "The open run order stays on air.",
        ),
    );
    main_action(wf, bar, 180.0, l(lang, "Criar roteiro", "Create"), "Enter");
}

// ---------------------------------------------------------------- settings

pub(super) fn settings(wf: &mut Wf<'_>, lang: &str) {
    let body = window(
        wf,
        lang,
        Run::Live,
        l(lang, "Configurações", "Settings"),
        true,
    );
    let x = body.left() + PAD;
    let nw = 200.0;
    let mut y = body.top() + 10.0;
    let ok = wf.t.tones.positive.fill;
    let warn = wf.t.emphasis;
    let bad = wf.t.tones.danger.fill;
    let off = wf.t.text.muted;
    let groups: [(&str, &[Setting<'_>]); 3] = [
        (
            l(lang, "Telas e som", "Screens and sound"),
            &[
                (
                    l(lang, "Telas", "Screens"),
                    l(lang, "Projetor", "Projector"),
                    ok,
                ),
                (l(lang, "Som", "Sound"), "USB", ok),
            ],
        ),
        (
            l(lang, "Conexões", "Connections"),
            &[
                (
                    l(lang, "Celular", "Phone"),
                    l(lang, "não pareado", "not paired"),
                    off,
                ),
                ("OBS", l(lang, "sem conexão", "offline"), bad),
                ("Plugins", "2", off),
            ],
        ),
        (
            l(lang, "Sistema", "System"),
            &[
                (
                    l(lang, "Atualizações", "Updates"),
                    l(lang, "nova versão", "new version"),
                    warn,
                ),
                (l(lang, "Diagnóstico", "Diagnostics"), "", off),
            ],
        ),
    ];
    let mut first = true;
    for (head, items) in groups {
        wf.caption(Pos2::new(x, y), head);
        y += 20.0;
        for (name, state, colour) in items {
            let rect = r(x, y, nw, 34.0);
            wf.row(
                rect,
                None,
                name,
                "",
                if first { Mark::Selected } else { Mark::Rest },
            );
            first = false;
            wf.ui.painter().circle_filled(
                Pos2::new(rect.right() - 12.0, rect.center().y),
                4.0,
                *colour,
            );
            wf.text_in(
                r(rect.right() - 120.0, rect.top(), 100.0, rect.height()),
                state,
                wf.font(TextRole::Small),
                wf.t.text.muted,
                Align2::RIGHT_CENTER,
            );
            y += 36.0;
        }
        y += 8.0;
    }
    wf.note(Pos2::new(x + nw - 6.0, body.top() + 20.0), 24);

    let px = x + nw + PAD;
    let pw = body.right() - PAD - px;
    wf.vline(px - PAD / 2.0, body.top() + 8.0, body.bottom() - 8.0);
    let mut y = body.top() + 10.0;
    wf.title(Pos2::new(px, y), l(lang, "Tela da igreja", "Church screen"));
    y += 26.0;
    let mw = 190.0;
    monitor(
        wf,
        r(px, y, mw, 150.0),
        l(lang, "Tela principal", "Main screen"),
        "1920×1080",
        false,
    );
    monitor(
        wf,
        r(px + mw + 30.0, y, mw, 150.0),
        l(lang, "Projetor", "Projector"),
        "1920×1080",
        true,
    );
    wf.note(Pos2::new(px + 2.0 * mw + 30.0 - 8.0, y + 6.0), 25);
    y += mw * 9.0 / 16.0 + 60.0;
    wf.button(
        r(px, y, 200.0, 30.0),
        l(lang, "Mostrar teste na tela", "Show a test pattern"),
        Look::Plain,
    );
    y += 44.0;
    slider(
        wf,
        r(px, y, pw.min(420.0), 30.0),
        l(lang, "Troca da letra", "Lyrics change"),
        0.36,
        "180 ms",
    );
    y += 48.0;
    wf.hline(px, px + pw, y);
    y += 12.0;
    wf.title(Pos2::new(px, y), l(lang, "Esta janela", "This window"));
    y += 26.0;
    wf.text(
        Pos2::new(px, y + 7.0),
        l(lang, "Tamanho", "Size"),
        wf.font(TextRole::Body),
        wf.t.text.primary,
    );
    wf.segmented(
        r(px + 132.0, y, 320.0, 30.0),
        &[l(lang, "Automático", "Automatic"), "100%", "125%", "150%"],
        0,
    );
    wf.note(Pos2::new(px + 132.0 + 320.0 + 14.0, y + 15.0), 26);
    y += 38.0;
    wf.muted(
        Pos2::new(px + 132.0, y),
        l(
            lang,
            "Automático: maior em telas grandes (1,5× em 1920×1080).",
            "Automatic: larger on big screens (1.5× on 1920×1080).",
        ),
    );
}

// ---------------------------------------------------------------- recording times

pub(super) fn recording(wf: &mut Wf<'_>, lang: &str) {
    let body = window(
        wf,
        lang,
        Run::Prep,
        l(
            lang,
            "Gravar tempos · Casa aberta",
            "Record timings · Casa aberta",
        ),
        true,
    );
    wf.segmented(
        r(body.right() - PAD - 240.0, body.top() - 38.0, 240.0, 30.0),
        &[
            l(lang, "Só o que falta", "Missing only"),
            l(lang, "Tudo", "All"),
        ],
        0,
    );
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let w = main.width() - 2.0 * PAD;
    let mut y = main.top() + 12.0;

    let card = r(x, y, w, 130.0);
    wf.card(card, Mark::Selected);
    wf.caption(
        Pos2::new(card.left() + 16.0, card.top() + 14.0),
        l(lang, "Agora · linha 3 de 6", "Now · line 3 of 6"),
    );
    wf.text(
        Pos2::new(card.left() + 16.0, card.top() + 34.0),
        "Uma luz na mesa",
        wf.strong(TextRole::Hero),
        wf.t.text.primary,
    );
    wf.text(
        Pos2::new(card.left() + 16.0, card.top() + 72.0),
        l(
            lang,
            "depois:  espera quem chegar",
            "then:  espera quem chegar",
        ),
        wf.font(TextRole::Body),
        wf.t.text.soft,
    );
    let prog = r(
        card.left() + 16.0,
        card.bottom() - 20.0,
        card.width() - 32.0,
        5.0,
    );
    wf.fill(prog, wf.t.surface.control);
    wf.fill(
        r(prog.left(), prog.top(), prog.width() * 0.4, 5.0),
        wf.t.accent.base,
    );
    wf.note(Pos2::new(card.right() - 8.0, card.top() + 8.0), 27);
    y = card.bottom() + 12.0;

    let mark = r(x, y, w - 150.0, 60.0);
    wf.button(mark, "", Look::Primary);
    let cap = r(mark.center().x - 110.0, mark.center().y - 14.0, 80.0, 28.0);
    wf.fill(cap, wf.t.surface.keycap);
    wf.text_in(
        cap,
        l(lang, "Espaço", "Space"),
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.text_in(
        r(cap.right() + 12.0, mark.top(), 200.0, mark.height()),
        l(lang, "Marcar a linha", "Mark the line"),
        wf.strong(TextRole::Title),
        wf.t.accent.on,
        Align2::LEFT_CENTER,
    );
    wf.button(
        r(mark.right() + GAP, y, 138.0, 60.0),
        l(lang, "Desfazer", "Undo"),
        Look::Plain,
    );
    y += 74.0;

    let lines = [
        ("O vento abre a porta", "0:04", 0),
        ("e a casa fica em paz", "0:11", 0),
        ("Uma luz na mesa", "", 1),
        ("espera quem chegar", "", 2),
        ("Canta, casa, canta", "", 2),
    ];
    for (text, time, state) in lines {
        let rect = r(x, y, w, 32.0);
        wf.row(
            rect,
            None,
            "",
            "",
            if state == 1 {
                Mark::Selected
            } else {
                Mark::Rest
            },
        );
        let colour = match state {
            0 => wf.t.text.soft,
            1 => wf.t.text.primary,
            _ => wf.t.text.muted,
        };
        wf.text_in(
            r(rect.left() + 12.0, rect.top(), 400.0, rect.height()),
            text,
            wf.font(TextRole::Body),
            colour,
            Align2::LEFT_CENTER,
        );
        let right = match state {
            0 => format!("✓  {time}"),
            1 => l(lang, "marcando…", "marking…").to_owned(),
            _ => "—".to_owned(),
        };
        wf.text_in(
            r(rect.right() - 130.0, rect.top(), 118.0, rect.height()),
            &right,
            wf.font(TextRole::Body),
            colour,
            Align2::RIGHT_CENTER,
        );
        y += 34.0;
    }

    hint(
        wf,
        bar,
        l(
            lang,
            "Toque a música; Espaço quando cada linha começa.",
            "Play the song; Space as each line starts.",
        ),
    );
    let a = main_action(wf, bar, 140.0, l(lang, "Concluir", "Finish"), "");
    second_action(wf, a, 100.0, l(lang, "Cancelar", "Cancel"));
}
