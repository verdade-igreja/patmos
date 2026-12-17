//! The eight redesigned screens. Each is a page in the centre column of the live window.

use eframe::egui::{Align2, Pos2, Rect};
use patmos_kit::TextRole;

use super::chrome::{Run, l, window};
use super::kit::{Look, Mark, Wf, r};
use super::parts::{
    action, chip, footer, group_closed, group_open, monitor, row2, search, slider, tabs, thumb,
};

const PAD: f32 = 24.0;

/// A settings page in the left list: its name, its state and the state's dot colour.
type Setting<'a> = (&'a str, &'a str, eframe::egui::Color32);

fn library_tabs(wf: &Wf<'_>, lang: &str, body: Rect, chosen: usize) -> f32 {
    tabs(
        wf,
        body.left() + PAD - 8.0,
        body.top() + 8.0,
        body.right() - PAD,
        &[
            l(lang, "Músicas", "Songs"),
            l(lang, "Slides", "Slides"),
            l(lang, "Mídia", "Media"),
            l(lang, "Anúncios", "Announcements"),
        ],
        chosen,
    )
}

/// The "adding to" chip in the library header: where the chosen thing goes.
fn target(wf: &Wf<'_>, lang: &str, right: f32, y: f32) -> Rect {
    let label = l(lang, "Adicionando em  LOUVOR  ▼", "Adding to  WORSHIP  ▼");
    let w = 236.0;
    let rect = r(right - w, y, w, 32.0);
    wf.button(rect, label, Look::Chosen);
    rect
}

// ---------------------------------------------------------------- library: songs

pub(super) fn library_songs(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    let t = target(wf, lang, body.right() - PAD, body.top() - 39.0);
    wf.note(Pos2::new(t.left() - 14.0, t.center().y), 3);
    let tabs_bottom = library_tabs(wf, lang, body, 0);
    wf.note(Pos2::new(body.left() + 10.0, body.top() + 28.0), 2);
    let (main, bar) = footer(wf, body);

    // Left: search and the list.
    let list_w = 470.0;
    let lx = main.left() + PAD;
    let mut y = tabs_bottom + 16.0;
    search(
        wf,
        r(lx, y, list_w - 110.0, 36.0),
        l(
            lang,
            "Buscar título, artista ou letra",
            "Search title, artist or lyrics",
        ),
    );
    wf.button(
        r(lx + list_w - 100.0, y, 100.0, 36.0),
        l(lang, "+ Nova", "+ New"),
        Look::Plain,
    );
    y += 48.0;
    wf.caption(Pos2::new(lx, y), l(lang, "8 músicas", "8 songs"));
    y += 22.0;
    let songs = [
        ("Casa aberta", "Banda do Pátio", "D · 9 slides", true),
        ("Luz na escada", "Vozes do Morro", "G · 7 slides", false),
        ("Mesa do meio-dia", "Coral da Praça", "E · 8 slides", true),
        ("Noite clara", "Coral da Noite", "A · 6 slides", false),
        ("Pão na mesa", "Voz e Violão", "C · 10 slides", false),
        ("Porta sem chave", "Duo da Janela", "F · 6 slides", false),
        ("Rio pequeno", "Grupo do Rio", "D · 8 slides", false),
        ("Janela alta", "Quarteto da Serra", "Bb · 9 slides", false),
    ];
    for (i, (title, artist, detail, used)) in songs.iter().enumerate() {
        let rect = r(lx, y, list_w, 52.0);
        row2(
            wf,
            rect,
            title,
            artist,
            detail,
            if i == 1 { Mark::Selected } else { Mark::Rest },
        );
        if *used {
            wf.badge(
                Pos2::new(rect.right() - 210.0, rect.top() + 17.0),
                l(lang, "no roteiro", "in run order"),
                false,
            );
        }
        y += 56.0;
    }
    wf.note(Pos2::new(lx + list_w + 12.0, tabs_bottom + 104.0), 4);

    // Right: the chosen song, as it will look.
    let px = lx + list_w + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, tabs_bottom + 12.0, main.bottom() - 12.0);
    let mut y = tabs_bottom + 16.0;
    wf.text(
        Pos2::new(px, y),
        "Luz na escada",
        wf.strong(TextRole::Hero),
        wf.t.text.primary,
    );
    wf.button(
        r(px + pw - 132.0, y + 2.0, 132.0, 32.0),
        l(lang, "Editar", "Edit"),
        Look::Plain,
    );
    y += 36.0;
    wf.soft(
        Pos2::new(px, y),
        l(
            lang,
            "Vozes do Morro  ·  Tom G  ·  7 slides",
            "Vozes do Morro  ·  Key G  ·  7 slides",
        ),
    );
    y += 34.0;
    wf.caption(Pos2::new(px, y + 6.0), l(lang, "Versão", "Version"));
    let mut cx = px + 116.0;
    for (i, v) in [
        l(lang, "Original", "Original"),
        l(lang, "Acústica", "Acoustic"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, y), v, i == 0).right() + 8.0;
    }
    y += 40.0;
    wf.caption(Pos2::new(px, y + 6.0), l(lang, "Arranjo", "Arrangement"));
    let mut cx = px + 116.0;
    for s in ["V1", "C", "V2", "C", "B", "C"] {
        cx = chip(wf, Pos2::new(cx, y), s, false).right() + 6.0;
    }
    y += 48.0;
    let cols = 3.0;
    let gap = 14.0;
    let tw = (pw - gap * (cols - 1.0)) / cols;
    let th = tw * 9.0 / 16.0 + 18.0;
    let slides: [(&str, [&str; 2]); 6] = [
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
    for (i, (label, lines)) in slides.iter().enumerate() {
        let col = (i % 3) as f32;
        let rowi = (i / 3) as f32;
        thumb(
            wf,
            r(px + col * (tw + gap), y + rowi * (th + gap), tw, th),
            label,
            lines,
            Mark::Rest,
        );
    }
    wf.note(Pos2::new(px + pw - 6.0, y + 10.0), 5);

    // Foot: one main action.
    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "Duplo clique ou Enter adiciona. Arraste para uma seção do roteiro.",
            "Double-click or Enter adds it. Drag it onto a run order section.",
        ),
    );
    let a = r(bar.right() - PAD - 300.0, bar.top() + 12.0, 300.0, 40.0);
    action(
        wf,
        a,
        l(lang, "Adicionar em Louvor", "Add to Worship"),
        "Enter",
    );
    wf.note(Pos2::new(a.left() - 14.0, a.center().y), 6);
    wf.note(Pos2::new(body.left() + 6.0, body.top() - 30.0), 1);
}

// ---------------------------------------------------------------- one song sheet

pub(super) fn song(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Prep, "Casa aberta", true);
    wf.status(
        Pos2::new(body.right() - PAD - 190.0, body.top() - 31.0),
        l(lang, "Alterações salvas", "Changes saved"),
        wf.t.tones.positive.fill,
    );
    wf.icon(
        r(body.right() - PAD - 32.0, body.top() - 39.0, 32.0, 32.0),
        "•••",
        false,
    );
    wf.note(Pos2::new(body.right() - PAD - 214.0, body.top() - 23.0), 9);
    let (main, bar) = footer(wf, body);

    // Meta line.
    let x = main.left() + PAD;
    let mut y = main.top() + 18.0;
    wf.field(
        r(x, y, 330.0, 54.0),
        Some(l(lang, "Título", "Title")),
        "Casa aberta",
        false,
    );
    wf.field(
        r(x + 346.0, y, 260.0, 54.0),
        Some(l(lang, "Artista", "Artist")),
        "Banda do Pátio",
        false,
    );
    wf.field(
        r(x + 622.0, y, 72.0, 54.0),
        Some(l(lang, "Tom", "Key")),
        "D",
        false,
    );
    wf.text(
        Pos2::new(x + 712.0, y),
        l(lang, "Versão", "Version"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    let mut cx = x + 712.0;
    for (i, v) in [
        l(lang, "Original", "Original"),
        l(lang, "Acústica", "Acoustic"),
    ]
    .iter()
    .enumerate()
    {
        cx = chip(wf, Pos2::new(cx, y + 22.0), v, i == 1).right() + 8.0;
    }
    chip(wf, Pos2::new(cx, y + 22.0), "+", false);
    y += 74.0;
    wf.hline(main.left() + PAD, main.right() - PAD, y);
    y += 16.0;

    // Left: the lyrics.
    let lw = 470.0;
    wf.caption(Pos2::new(x, y), l(lang, "Letra", "Lyrics"));
    wf.muted(
        Pos2::new(x + 70.0, y + 1.0),
        l(
            lang,
            "[Verso] [Refrão] [Ponte] abrem uma seção",
            "[Verse] [Chorus] [Bridge] start a section",
        ),
    );
    let tb = r(x, y + 24.0, lw, main.bottom() - y - 24.0 - 64.0);
    let lyrics_pt = [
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
        "",
        "[Ponte]",
        "Ninguém fica de fora",
        "quando a mesa está posta",
    ];
    wf.textbox(tb, &lyrics_pt);
    let qy = tb.bottom() + 14.0;
    wf.text(
        Pos2::new(x, qy + 9.0),
        l(lang, "Cada slide:", "Each slide:"),
        wf.font(TextRole::Body),
        wf.t.text.soft,
    );
    wf.segmented(
        r(x + 96.0, qy, lw - 96.0, 34.0),
        &[
            l(lang, "Estrofe", "Stanza"),
            l(lang, "2 linhas", "2 lines"),
            l(lang, "3 linhas", "3 lines"),
            l(lang, "4 linhas", "4 lines"),
        ],
        1,
    );
    wf.note(Pos2::new(x + lw - 8.0, y + 30.0), 7);

    // Right: arrangement, then the slides it makes.
    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.caption(Pos2::new(px, y), l(lang, "Arranjo", "Arrangement"));
    wf.muted(
        Pos2::new(px + 96.0, y + 1.0),
        l(lang, "arraste para reordenar", "drag to reorder"),
    );
    let mut cx = px;
    for (i, s) in ["V1", "C", "V2", "C", "B", "C"].iter().enumerate() {
        cx = chip(wf, Pos2::new(cx, y + 24.0), s, i == 2).right() + 6.0;
    }
    chip(
        wf,
        Pos2::new(cx + 6.0, y + 24.0),
        l(lang, "+ seção", "+ section"),
        false,
    );
    wf.note(Pos2::new(px + pw - 6.0, y + 38.0), 8);
    let sy = y + 72.0;
    wf.caption(Pos2::new(px, sy), l(lang, "Slides  ·  9", "Slides  ·  9"));
    let cols = 3.0;
    let gap = 12.0;
    let tw = (pw - gap * (cols - 1.0)) / cols;
    let th = tw * 9.0 / 16.0 + 18.0;
    let slides: [(&str, [&str; 2]); 9] = [
        ("1 · V1", ["O vento abre a porta", "e a casa fica em paz"]),
        ("2 · V1", ["Uma luz na mesa", "espera quem chegar"]),
        ("3 · C", ["Canta, casa, canta", "o dia já chegou"]),
        ("4 · C", ["Há pão no meio da sala", "e lugar para os dois"]),
        ("5 · V2", ["A luz desce a escada", "e para em cada porta"]),
        ("6 · C", ["Canta, casa, canta", "o dia já chegou"]),
        ("7 · C", ["Há pão no meio da sala", "e lugar para os dois"]),
        (
            "8 · B",
            ["Ninguém fica de fora", "quando a mesa está posta"],
        ),
        ("9 · C", ["Canta, casa, canta", "o dia já chegou"]),
    ];
    for (i, (label, lines)) in slides.iter().enumerate() {
        let col = (i % 3) as f32;
        let rowi = (i / 3) as f32;
        thumb(
            wf,
            r(px + col * (tw + gap), sy + 24.0 + rowi * (th + gap), tw, th),
            label,
            lines,
            if i == 4 { Mark::Selected } else { Mark::Rest },
        );
    }

    // Foot.
    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "Salva sozinho. Ctrl+Z desfaz.",
            "Saves by itself. Ctrl+Z undoes.",
        ),
    );
    let a = r(bar.right() - PAD - 200.0, bar.top() + 12.0, 200.0, 40.0);
    action(wf, a, l(lang, "Pronto", "Done"), "Esc");
    wf.note(Pos2::new(body.left() + 6.0, body.top() - 30.0), 1);
}

// ---------------------------------------------------------------- library: media

pub(super) fn library_media(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    target(wf, lang, body.right() - PAD, body.top() - 39.0);
    let tabs_bottom = library_tabs(wf, lang, body, 2);
    let (main, bar) = footer(wf, body);

    // Left rail: collections.
    let x = main.left() + PAD;
    let rail = 200.0;
    let mut y = tabs_bottom + 16.0;
    wf.caption(Pos2::new(x, y), l(lang, "Coleções", "Collections"));
    y += 22.0;
    for (i, (name, n)) in [
        (l(lang, "Toda a mídia", "All media"), "8"),
        (l(lang, "Culto", "Service"), "4"),
        (l(lang, "Infantil", "Kids"), "4"),
    ]
    .iter()
    .enumerate()
    {
        let rect = r(x, y, rail, 36.0);
        wf.row(
            rect,
            None,
            name,
            "",
            if i == 0 { Mark::Selected } else { Mark::Rest },
        );
        wf.text_in(
            r(rect.right() - 40.0, rect.top(), 28.0, rect.height()),
            n,
            wf.font(TextRole::Small),
            wf.t.text.muted,
            Align2::RIGHT_CENTER,
        );
        y += 40.0;
    }
    wf.dashed(
        r(x, y, rail, 36.0),
        l(lang, "+ Nova coleção", "+ New collection"),
    );
    wf.note(Pos2::new(x + rail - 4.0, tabs_bottom + 24.0), 10);

    // Right: toolbar and grid.
    let gx = x + rail + PAD;
    let gw = main.right() - PAD - gx;
    wf.vline(gx - PAD / 2.0, tabs_bottom + 12.0, main.bottom() - 12.0);
    let mut y = tabs_bottom + 16.0;
    search(
        wf,
        r(gx, y, 300.0, 36.0),
        l(lang, "Buscar mídia", "Search media"),
    );
    wf.segmented(
        r(gx + 316.0, y, 270.0, 36.0),
        &[
            l(lang, "Tudo", "All"),
            l(lang, "Imagens", "Images"),
            l(lang, "Vídeos", "Videos"),
        ],
        0,
    );
    wf.button(
        r(gx + gw - 150.0, y, 150.0, 36.0),
        l(lang, "Importar…", "Import…"),
        Look::Plain,
    );
    y += 52.0;
    let cols = 4.0;
    let gap = 16.0;
    let tw = (gw - gap * (cols - 1.0)) / cols;
    let ph = tw * 9.0 / 16.0;
    let items = [
        ("Abertura.mp4", "0:32", true),
        ("Recado.png", "", false),
        ("Ceia.png", "", false),
        ("Coro.mp4", "2:10", false),
        ("Fundo azul.png", "", true),
        ("Crianças.mp4", "1:05", false),
        ("Aviso.png", "", false),
        ("Ensaio.mp4", "4:48", false),
    ];
    for (i, (name, dur, used)) in items.iter().enumerate() {
        let col = (i % 4) as f32;
        let rowi = (i / 4) as f32;
        let pic = r(gx + col * (tw + gap), y + rowi * (ph + 46.0 + gap), tw, ph);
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
        wf.text(
            Pos2::new(pic.left(), pic.bottom() + 26.0),
            if dur.is_empty() {
                l(lang, "Imagem", "Image")
            } else {
                l(lang, "Vídeo", "Video")
            },
            wf.font(TextRole::Small),
            wf.t.text.muted,
        );
    }
    wf.note(Pos2::new(gx + tw - 4.0, y + 4.0), 11);

    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(lang, "Abertura.mp4  ·  vídeo 0:32  ·  Culto   —   arraste uma imagem para Fundos para usar como fundo", "Abertura.mp4  ·  video 0:32  ·  Service   —   drag an image onto Backgrounds to use it there"),
    );
    action(
        wf,
        r(bar.right() - PAD - 300.0, bar.top() + 12.0, 300.0, 40.0),
        l(lang, "Adicionar em Louvor", "Add to Worship"),
        "Enter",
    );
}

// ---------------------------------------------------------------- library: announcements

pub(super) fn library_announcements(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Live, l(lang, "Biblioteca", "Library"), true);
    target(wf, lang, body.right() - PAD, body.top() - 39.0);
    let tabs_bottom = library_tabs(wf, lang, body, 3);
    let (main, bar) = footer(wf, body);

    let x = main.left() + PAD;
    let lw = 330.0;
    let mut y = tabs_bottom + 16.0;
    search(
        wf,
        r(x, y, lw, 36.0),
        l(lang, "Buscar anúncio", "Search announcements"),
    );
    y += 50.0;
    let list = [
        (
            l(lang, "Portas da frente abertas", "Front doors open"),
            l(lang, "Embaixo · fixo · 30 s", "Bottom · still · 30 s"),
        ),
        (
            l(lang, "Berçário no salão 2", "Nursery in hall 2"),
            l(lang, "Embaixo · rolando", "Bottom · scrolling"),
        ),
        (
            l(lang, "Café depois do culto", "Coffee after the service"),
            l(lang, "Em cima · fixo · 10 s", "Top · still · 10 s"),
        ),
        (
            l(lang, "Estacionamento da rua", "Street parking"),
            l(lang, "Embaixo · fixo · 60 s", "Bottom · still · 60 s"),
        ),
        (
            l(lang, "Oferta de hoje", "Today's offering"),
            l(lang, "No meio · fixo", "Middle · still"),
        ),
    ];
    for (i, (name, detail)) in list.iter().enumerate() {
        let rect = r(x, y, lw, 52.0);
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
                Pos2::new(rect.right() - 74.0, rect.top() + 17.0),
                l(lang, "NO AR", "ON AIR"),
                true,
            );
        }
        y += 56.0;
    }
    wf.dashed(
        r(x, y, lw, 40.0),
        l(lang, "+ Novo anúncio", "+ New announcement"),
    );
    wf.note(
        Pos2::new(x + lw + 12.0, tabs_bottom + 66.0 + 56.0 + 26.0),
        12,
    );

    // Right: preview on top, then the few settings.
    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, tabs_bottom + 12.0, main.bottom() - 12.0);
    let mut y = tabs_bottom + 16.0;
    let prev_w = pw;
    let prev = r(px, y, prev_w, prev_w * 9.0 / 16.0 * 0.62);
    wf.picture(prev, 3);
    let strip = r(prev.left(), prev.bottom() - 46.0, prev.width(), 46.0);
    wf.fill(strip, wf.t.surface.scrim);
    wf.text_in(
        strip,
        l(
            lang,
            "As portas da frente ficam abertas até o fim da bênção.",
            "The front doors stay open until the end of the blessing.",
        ),
        wf.strong(TextRole::Title),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.badge(
        Pos2::new(prev.left() + 8.0, prev.top() + 8.0),
        l(lang, "Prévia", "Preview"),
        false,
    );
    y = prev.bottom() + 20.0;
    wf.field(
        r(px, y, pw, 54.0),
        Some(l(lang, "Texto", "Text")),
        l(
            lang,
            "As portas da frente ficam abertas até o fim da bênção.",
            "The front doors stay open until the end of the blessing.",
        ),
        false,
    );
    y += 72.0;
    let half = (pw - 24.0) / 2.0;
    wf.text(
        Pos2::new(px, y),
        l(lang, "Onde", "Where"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px, y + 20.0, half, 34.0),
        &[
            l(lang, "Em cima", "Top"),
            l(lang, "No meio", "Middle"),
            l(lang, "Embaixo", "Bottom"),
        ],
        2,
    );
    wf.text(
        Pos2::new(px + half + 24.0, y),
        l(lang, "Como", "How"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px + half + 24.0, y + 20.0, half, 34.0),
        &[l(lang, "Fixo", "Still"), l(lang, "Rolando", "Scrolling")],
        0,
    );
    y += 72.0;
    wf.text(
        Pos2::new(px, y),
        l(lang, "Quanto tempo", "How long"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px, y + 20.0, half, 34.0),
        &[
            "10 s",
            "30 s",
            "60 s",
            l(lang, "Até tirar", "Until cleared"),
        ],
        1,
    );
    wf.note(Pos2::new(px + pw - 6.0, tabs_bottom + 24.0), 13);

    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "Vai ao ar pelo roteiro. F6 tira todos os anúncios.",
            "Goes on air from the run order. F6 clears every announcement.",
        ),
    );
    let a = r(bar.right() - PAD - 300.0, bar.top() + 12.0, 300.0, 40.0);
    action(
        wf,
        a,
        l(lang, "Adicionar em Avisos", "Add to Announcements"),
        "Enter",
    );
    wf.note(Pos2::new(a.left() - 14.0, a.center().y), 14);
}

// ---------------------------------------------------------------- text look (models)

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

    // Left: the looks.
    let x = main.left() + PAD;
    let lw = 190.0;
    let mut y = main.top() + 18.0;
    wf.caption(Pos2::new(x, y), l(lang, "Modelos", "Looks"));
    y += 22.0;
    for (i, (name, used)) in [
        (
            l(lang, "Padrão", "Default"),
            l(lang, "12 músicas", "12 songs"),
        ),
        (l(lang, "Rodapé", "Footer"), l(lang, "3 músicas", "3 songs")),
        (l(lang, "Grande", "Large"), l(lang, "nenhuma", "none")),
    ]
    .iter()
    .enumerate()
    {
        row2(
            wf,
            r(x, y, lw, 52.0),
            name,
            used,
            "",
            if i == 1 { Mark::Selected } else { Mark::Rest },
        );
        y += 56.0;
    }
    wf.dashed(r(x, y, lw, 40.0), l(lang, "+ Novo modelo", "+ New look"));

    // Inspector on the right, preview in the middle.
    let iw = 380.0;
    let ix = main.right() - PAD - iw;
    let px = x + lw + PAD;
    let pw = ix - PAD - px;
    let ph = pw * 9.0 / 16.0;
    let prev = r(px, main.top() + 40.0, pw, ph);
    wf.caption(
        Pos2::new(px, main.top() + 18.0),
        l(lang, "Prévia na saída", "Preview on the output"),
    );
    wf.picture(prev, 5);
    wf.text_in(
        r(prev.left(), prev.bottom() - 96.0, prev.width(), 80.0),
        l(
            lang,
            "Canta, casa, canta\no dia já chegou",
            "Sing, house, sing\nthe day has come",
        ),
        wf.strong(TextRole::Hero),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.outline(prev, wf.t.border.subtle, 1.0, 4);
    wf.note(Pos2::new(prev.right() - 10.0, prev.top() + 10.0), 15);
    let sy = prev.bottom() + 14.0;
    wf.text(
        Pos2::new(px, sy + 8.0),
        l(lang, "Testar com", "Try with"),
        wf.font(TextRole::Body),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px + 86.0, sy, 240.0, 32.0),
        &[
            l(lang, "Verso curto", "Short line"),
            l(lang, "Verso longo", "Long line"),
        ],
        0,
    );
    wf.muted(
        Pos2::new(px + pw - 170.0, sy + 9.0),
        l(lang, "Saída 1920×1080", "Output 1920×1080"),
    );

    // The inspector: one group open at a time.
    wf.vline(ix - PAD / 2.0, main.top() + 12.0, main.bottom() - 12.0);
    let mut y = main.top() + 18.0;
    wf.field(
        r(ix, y, iw, 54.0),
        Some(l(lang, "Nome", "Name")),
        l(lang, "Rodapé", "Footer"),
        false,
    );
    y += 70.0;
    y = group_open(wf, ix, y, iw, l(lang, "Texto", "Text"));
    wf.segmented(
        r(ix, y, iw, 32.0),
        &[
            l(lang, "Sem serifa", "Sans"),
            l(lang, "Serifada", "Serif"),
            "Display",
        ],
        0,
    );
    y += 44.0;
    slider(
        wf,
        r(ix, y, iw, 32.0),
        l(lang, "Tamanho", "Size"),
        0.5,
        "100%",
    );
    y += 40.0;
    slider(
        wf,
        r(ix, y, iw, 32.0),
        l(lang, "Linhas por slide", "Lines per slide"),
        0.25,
        "2",
    );
    y += 40.0;
    slider(
        wf,
        r(ix, y, iw, 32.0),
        l(lang, "Entrelinha", "Line spacing"),
        0.4,
        "1,2×",
    );
    y += 42.0;
    wf.switch(Pos2::new(ix, y), l(lang, "Negrito", "Bold"), true);
    wf.switch(
        Pos2::new(ix + 150.0, y),
        l(lang, "Maiúsculas", "Capitals"),
        false,
    );
    y += 44.0;
    for (name, summary) in [
        (
            l(lang, "Cores", "Colours"),
            l(lang, "branco · ênfase amarela", "white · yellow emphasis"),
        ),
        (
            l(lang, "Contorno e sombra", "Outline and shadow"),
            l(lang, "contorno 4%", "outline 4%"),
        ),
        (
            l(lang, "Posição", "Position"),
            l(
                lang,
                "embaixo · centro · margem 5%",
                "bottom · centre · margin 5%",
            ),
        ),
        (l(lang, "Fundo", "Background"), l(lang, "nenhum", "none")),
    ] {
        group_closed(wf, r(ix, y, iw, 44.0), name, summary);
        y += 44.0;
    }
    wf.hline(ix, ix + iw, y);
    wf.note(Pos2::new(ix + iw - 6.0, main.top() + 112.0), 16);

    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "Salva sozinho. Usado por 3 músicas.",
            "Saves by itself. Used by 3 songs.",
        ),
    );
    action(
        wf,
        r(bar.right() - PAD - 200.0, bar.top() + 12.0, 200.0, 40.0),
        l(lang, "Pronto", "Done"),
        "Esc",
    );
}

// ---------------------------------------------------------------- run orders (events)

pub(super) fn run_orders(wf: &mut Wf<'_>, lang: &str) {
    let body = window(wf, lang, Run::Prep, l(lang, "Roteiros", "Run orders"), true);
    let (main, bar) = footer(wf, body);

    // Left: the run orders by date.
    let x = main.left() + PAD;
    let lw = 360.0;
    let mut y = main.top() + 18.0;
    wf.button(
        r(x, y, lw, 40.0),
        l(lang, "+  Novo roteiro", "+  New run order"),
        Look::Chosen,
    );
    y += 56.0;
    wf.caption(Pos2::new(x, y), l(lang, "Próximos", "Coming up"));
    y += 22.0;
    let coming = [
        (
            l(lang, "Culto de domingo", "Sunday service"),
            l(lang, "dom 22 dez · 09:00", "Sun 22 Dec · 09:00"),
            l(lang, "aberto", "open"),
        ),
        (
            l(lang, "Culto de domingo", "Sunday service"),
            l(lang, "dom 22 dez · 18:00", "Sun 22 Dec · 18:00"),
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
            r(x, y, lw, 52.0),
            name,
            when,
            tag,
            if i == 0 { Mark::Live } else { Mark::Rest },
        );
        y += 56.0;
    }
    y += 10.0;
    wf.caption(Pos2::new(x, y), l(lang, "Anteriores", "Past"));
    y += 22.0;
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
        row2(wf, r(x, y, lw, 52.0), name, when, "", Mark::Rest);
        y += 56.0;
    }
    wf.note(Pos2::new(x + lw - 6.0, main.top() + 96.0), 17);

    // Right: making a new one.
    let px = x + lw + PAD;
    let pw = main.right() - PAD - px;
    wf.vline(px - PAD / 2.0, main.top() + 12.0, main.bottom() - 12.0);
    let mut y = main.top() + 18.0;
    wf.title(Pos2::new(px, y), l(lang, "Novo roteiro", "New run order"));
    y += 34.0;
    wf.caption(Pos2::new(px, y), l(lang, "1  Começar de", "1  Start from"));
    y += 24.0;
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
        (
            l(lang, "Copiar um anterior", "Copy a past one"),
            l(lang, "escolha na lista", "pick from the list"),
            false,
        ),
    ];
    let cw = (pw - 12.0) / 2.0;
    for (i, (name, outline, on)) in cards.iter().enumerate() {
        let col = (i % 2) as f32;
        let rowi = (i / 2) as f32;
        let rect = r(px + col * (cw + 12.0), y + rowi * 76.0, cw, 66.0);
        wf.card(rect, if *on { Mark::Selected } else { Mark::Rest });
        wf.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 14.0),
            name,
            wf.strong(TextRole::Title),
            wf.t.text.primary,
        );
        wf.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 38.0),
            outline,
            wf.font(TextRole::Small),
            wf.t.text.soft,
        );
    }
    y += 3.0 * 76.0 + 10.0;
    wf.text(
        Pos2::new(px, y),
        l(lang, "Editar modelos…", "Edit templates…"),
        wf.font(TextRole::Body),
        wf.t.accent.light,
    );
    wf.note(Pos2::new(px + pw - 6.0, main.top() + 86.0), 18);
    y += 36.0;
    wf.caption(Pos2::new(px, y), l(lang, "2  Quando", "2  When"));
    y += 24.0;
    wf.field(
        r(px, y, 220.0, 54.0),
        Some(l(lang, "Dia", "Day")),
        l(lang, "dom 29 dez", "Sun 29 Dec"),
        false,
    );
    wf.text(
        Pos2::new(px + 240.0, y),
        l(lang, "Horário", "Time"),
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    wf.segmented(
        r(px + 240.0, y + 18.0, 300.0, 36.0),
        &["09:00", "18:00", l(lang, "Outro", "Other")],
        0,
    );
    y += 76.0;
    wf.field(
        r(px, y, pw, 54.0),
        Some(l(lang, "Nome", "Name")),
        l(lang, "Culto de domingo", "Sunday service"),
        false,
    );

    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "O roteiro aberto continua no ar enquanto você prepara outro.",
            "The open run order stays on air while you prepare another.",
        ),
    );
    action(
        wf,
        r(bar.right() - PAD - 260.0, bar.top() + 12.0, 260.0, 40.0),
        l(lang, "Criar roteiro", "Create run order"),
        "Enter",
    );
}

// ---------------------------------------------------------------- settings

pub(super) fn settings(wf: &mut Wf<'_>, lang: &str) {
    let body = window(
        wf,
        lang,
        Run::Prep,
        l(lang, "Configurações", "Settings"),
        true,
    );
    let x = body.left() + PAD;
    let nw = 250.0;
    let mut y = body.top() + 18.0;
    let ok = wf.t.tones.positive.fill;
    let warn = wf.t.emphasis;
    let bad = wf.t.tones.danger.fill;
    let off = wf.t.text.muted;
    let groups: [(&str, &[Setting<'_>]); 3] = [
        (
            l(lang, "Telas e som", "Screens and sound"),
            &[
                (
                    l(lang, "Tela de saída", "Output screen"),
                    l(lang, "Projetor", "Projector"),
                    ok,
                ),
                (l(lang, "Som", "Sound"), l(lang, "Mesa USB", "USB desk"), ok),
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
                ("OBS", l(lang, "sem conexão", "not connected"), bad),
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
        y += 22.0;
        for (name, state, colour) in items {
            let rect = r(x, y, nw, 40.0);
            wf.row(
                rect,
                None,
                name,
                "",
                if first { Mark::Selected } else { Mark::Rest },
            );
            first = false;
            wf.ui.painter().circle_filled(
                Pos2::new(rect.right() - 14.0, rect.center().y),
                4.0,
                *colour,
            );
            wf.text_in(
                r(rect.right() - 140.0, rect.top(), 116.0, rect.height()),
                state,
                wf.font(TextRole::Small),
                wf.t.text.muted,
                Align2::RIGHT_CENTER,
            );
            y += 44.0;
        }
        y += 12.0;
    }
    wf.note(Pos2::new(x + nw - 6.0, body.top() + 30.0), 19);

    // The chosen page: output screen.
    let px = x + nw + PAD;
    let pw = body.right() - PAD - px;
    wf.vline(px - PAD / 2.0, body.top() + 12.0, body.bottom() - 12.0);
    let mut y = body.top() + 18.0;
    wf.title(Pos2::new(px, y), l(lang, "Tela de saída", "Output screen"));
    y += 28.0;
    wf.soft(
        Pos2::new(px, y),
        l(
            lang,
            "Escolha a tela que a igreja vê. O Patmos lembra da escolha.",
            "Choose the screen the church sees. Patmos remembers it.",
        ),
    );
    y += 40.0;
    let mw = 240.0;
    monitor(
        wf,
        r(px, y, mw, 200.0),
        l(lang, "Tela principal", "Main screen"),
        "1920×1080",
        false,
    );
    monitor(
        wf,
        r(px + mw + 40.0, y, mw, 200.0),
        l(lang, "Projetor", "Projector"),
        "1920×1080",
        true,
    );
    wf.dashed(
        r(px + 2.0 * (mw + 40.0), y, mw, mw * 9.0 / 16.0),
        l(lang, "Nenhuma outra tela", "No other screen"),
    );
    wf.note(Pos2::new(px + mw + 40.0 + mw - 8.0, y + 8.0), 20);
    y += mw * 9.0 / 16.0 + 70.0;
    wf.button(
        r(px, y, 240.0, 36.0),
        l(
            lang,
            "Mostrar teste nesta tela",
            "Show a test on this screen",
        ),
        Look::Plain,
    );
    y += 64.0;
    wf.hline(px, px + pw, y);
    y += 20.0;
    wf.title(Pos2::new(px, y), l(lang, "Troca da letra", "Lyrics change"));
    y += 34.0;
    slider(
        wf,
        r(px, y, 560.0, 32.0),
        l(lang, "Duração", "Duration"),
        0.36,
        "180 ms",
    );
    y += 38.0;
    wf.muted(
        Pos2::new(px + 132.0, y),
        l(
            lang,
            "0 troca na hora. A letra que sai some, e só então a nova aparece.",
            "0 changes at once. The old lyrics fade out, then the new ones fade in.",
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
            "Gravar tempos  ·  Casa aberta",
            "Record timings  ·  Casa aberta",
        ),
        true,
    );
    wf.segmented(
        r(body.right() - PAD - 300.0, body.top() - 39.0, 300.0, 32.0),
        &[
            l(lang, "Só o que falta", "Only the missing"),
            l(lang, "Regravar tudo", "Record all again"),
        ],
        0,
    );
    let (main, bar) = footer(wf, body);
    let x = main.left() + PAD;
    let w = main.width() - 2.0 * PAD;
    let mut y = main.top() + 20.0;

    // The line to mark now, big.
    let card = r(x, y, w, 190.0);
    wf.card(card, Mark::Selected);
    wf.caption(
        Pos2::new(card.left() + 20.0, card.top() + 18.0),
        l(lang, "Agora  ·  linha 3 de 6", "Now  ·  line 3 of 6"),
    );
    wf.text(
        Pos2::new(card.left() + 20.0, card.top() + 44.0),
        "Uma luz na mesa",
        wf.strong(TextRole::Hero),
        wf.t.text.primary,
    );
    wf.text(
        Pos2::new(card.left() + 20.0, card.top() + 84.0),
        l(
            lang,
            "depois:  espera quem chegar",
            "then:  espera quem chegar",
        ),
        wf.font(TextRole::Title),
        wf.t.text.soft,
    );
    let prog = r(
        card.left() + 20.0,
        card.bottom() - 28.0,
        card.width() - 40.0,
        6.0,
    );
    wf.fill(prog, wf.t.surface.control);
    wf.fill(
        r(prog.left(), prog.top(), prog.width() * 0.4, 6.0),
        wf.t.accent.base,
    );
    wf.note(Pos2::new(card.right() - 10.0, card.top() + 10.0), 21);
    y = card.bottom() + 16.0;

    // The one big key.
    let mark = r(x, y, w - 236.0, 72.0);
    wf.button(mark, "", Look::Primary);
    let cap = r(mark.center().x - 150.0, mark.center().y - 16.0, 96.0, 32.0);
    wf.fill(cap, wf.t.surface.keycap);
    wf.text_in(
        cap,
        l(lang, "Espaço", "Space"),
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::CENTER_CENTER,
    );
    wf.text_in(
        r(cap.right() + 14.0, mark.top(), 260.0, mark.height()),
        l(lang, "Marcar a linha", "Mark the line"),
        wf.strong(TextRole::Title),
        wf.t.accent.on,
        Align2::LEFT_CENTER,
    );
    wf.button(
        r(mark.right() + 16.0, y, 220.0, 72.0),
        l(lang, "Desfazer", "Undo"),
        Look::Plain,
    );
    wf.note(Pos2::new(mark.left() + 10.0, mark.top() + 10.0), 22);
    y += 96.0;

    // All the lines with their times.
    wf.caption(Pos2::new(x, y), l(lang, "Linhas", "Lines"));
    y += 22.0;
    let lines = [
        ("O vento abre a porta", "0:04", 0),
        ("e a casa fica em paz", "0:11", 0),
        ("Uma luz na mesa", "", 1),
        ("espera quem chegar", "", 2),
        ("Canta, casa, canta", "", 2),
        ("o dia já chegou", "", 2),
    ];
    for (text, time, state) in lines {
        let rect = r(x, y, w, 40.0);
        let mark = if state == 1 {
            Mark::Selected
        } else {
            Mark::Rest
        };
        wf.row(rect, None, "", "", mark);
        let colour = match state {
            0 => wf.t.text.soft,
            1 => wf.t.text.primary,
            _ => wf.t.text.muted,
        };
        wf.text_in(
            r(rect.left() + 14.0, rect.top(), 600.0, rect.height()),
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
            r(rect.right() - 160.0, rect.top(), 146.0, rect.height()),
            &right,
            wf.font(TextRole::Body),
            colour,
            Align2::RIGHT_CENTER,
        );
        y += 44.0;
    }

    wf.muted(
        Pos2::new(bar.left() + PAD, bar.center().y - 7.0),
        l(
            lang,
            "Toque a música e aperte Espaço quando cada linha começa. Esc cancela.",
            "Play the song and press Space as each line starts. Esc cancels.",
        ),
    );
    wf.button(
        r(bar.right() - PAD - 340.0, bar.top() + 12.0, 120.0, 40.0),
        l(lang, "Cancelar", "Cancel"),
        Look::Plain,
    );
    action(
        wf,
        r(bar.right() - PAD - 200.0, bar.top() + 12.0, 200.0, 40.0),
        l(lang, "Concluir", "Finish"),
        "",
    );
}
