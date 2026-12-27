//! Draft for ticket 79: one search over the whole library, and Ctrl/Cmd+K from anywhere.

use eframe::egui::{self, Pos2, Rect, Vec2};
use patmos_kit::{Elevation, Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, Pen, Row, bottom_bar, middle, page_head, say, window};
use super::service::{FOLDED_H, fundos, live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-search",
    states: &[
        "library-all",
        "library-songs",
        "global-empty",
        "global-results",
    ],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
const HIT_H: f32 = 40.0;

/// A thing found: its icon, its name, what is under it and its kind.
pub(super) struct Hit {
    icon: Icon,
    pub(super) name: &'static str,
    pub(super) note: &'static str,
    kind: &'static str,
}

const fn hit(icon: Icon, name: &'static str, note: &'static str, kind: &'static str) -> Hit {
    Hit {
        icon,
        name,
        note,
        kind,
    }
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let song = lyrics(lang);
    let page = state.starts_with("library");
    let mut right = parts.right;
    if page {
        library(&mut pen, parts.centre, state == "library-all", lang);
    } else {
        let mut centre = parts.centre;
        centre.max.y -= m.px(FOLDED_H);
        right.max.y -= m.px(FOLDED_H);
        song_centre(&mut pen, centre, &song, LIVE, Some(LIVE + 1), false, lang);
        let below = Rect::from_min_max(
            centre.left_bottom(),
            Pos2::new(parts.window.right(), parts.bottom.top()),
        );
        fundos(&mut pen, below, false, lang);
    }
    live_rows(&mut pen, right, &song, LIVE, Some(LIVE + 1), lang);
    let bar = Bar {
        page,
        ..Bar::at(parts.left.right())
    };
    bottom_bar(&mut pen, &parts, lang, bar);
    if !page {
        global(&mut pen, parts.centre, state == "global-empty", lang);
    }
}

fn library(pen: &mut Pen<'_>, rect: Rect, all: bool, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let body = page_head(pen, rect, say(lang, "Biblioteca", "Library"), lang);
    let foot = Rect::from_min_max(
        Pos2::new(
            body.left(),
            body.bottom() - m.px(size::ROW) - m.space(space::LG),
        ),
        body.max,
    );
    pen.hline(foot, foot.top());
    let mut inner = Rect::from_min_max(body.min, Pos2::new(body.right(), foot.top()))
        .shrink(m.space(space::LG));
    let field = Rect::from_min_size(inner.min, Vec2::new(inner.width(), m.px(size::CONTROL)));
    pen.field(field, say(lang, "ceia", "supper"), "", true);
    inner.min.y = field.bottom() + m.space(space::MD);
    let tabs = Rect::from_min_size(inner.min, Vec2::new(inner.width(), m.px(size::CONTROL)));
    let names = [
        (say(lang, "Tudo", "All"), "9"),
        (say(lang, "Músicas", "Songs"), "4"),
        ("Slides", "1"),
        (say(lang, "Mídia", "Media"), "3"),
        (say(lang, "Anúncios", "Notices"), "1"),
    ];
    let mut row = Row::new(tabs, m.space(space::XL));
    for (index, (name, count)) in names.iter().enumerate() {
        let word = pen.width(name, TextRole::Title);
        let at = row.take(word + m.px(size::ICON) + m.space(space::XS));
        let on = index == usize::from(!all);
        let ink = if on {
            theme.text.primary
        } else {
            theme.text.muted
        };
        pen.strong(at, name, TextRole::Title, ink);
        pen.right(at, count, TextRole::Small, theme.text.muted);
        if on {
            let line = Rect::from_min_max(Pos2::new(at.left(), at.bottom() - 2.0), at.max);
            pen.fill(line, theme.accent.base);
        }
    }
    pen.hline(tabs, tabs.bottom());
    inner.min.y = tabs.bottom() + m.space(space::MD);
    if all {
        everything(pen, inner, lang);
    } else {
        for (index, hit) in songs(lang).iter().enumerate() {
            let at = Rect::from_min_size(
                inner.min + Vec2::new(0.0, index as f32 * m.px(HIT_H)),
                Vec2::new(inner.width(), m.px(HIT_H)),
            );
            found(pen, at, hit, index == 0, false);
        }
    }
    let mut row = Row::new(
        middle(
            foot.shrink2(Vec2::new(m.space(space::LG), 0.0)),
            m.px(size::CONTROL),
        ),
        m.space(space::MD),
    );
    let add = say(lang, "Adicionar em Louvor", "Add to Singing");
    let at = row.take_right(m.px(260.0));
    pen.keyed(at, add, Variant::Default, None, Some("↵"), true);
    let at = row.take_right(m.px(200.0));
    let show = say(lang, "Mostrar agora", "Show now");
    pen.keyed(at, show, Variant::Secondary, None, Some("Ctrl ↵"), true);
}

pub(super) fn songs(lang: &str) -> [Hit; 4] {
    if lang == "en" {
        [
            hit(Icon::MusicNote, "Supper hymn", "Choir of the Square", ""),
            hit(
                Icon::MusicNote,
                "The Lord's supper",
                "Voices of the Hill",
                "",
            ),
            hit(
                Icon::MusicNote,
                "Bread and wine",
                "…at the supper he gave thanks",
                "",
            ),
            hit(
                Icon::MusicNote,
                "Table set",
                "…lamps are lit for supper",
                "",
            ),
        ]
    } else {
        [
            hit(Icon::MusicNote, "Ceia do Rei", "Coral da Praça", ""),
            hit(Icon::MusicNote, "Santa ceia", "Vozes do Morro", ""),
            hit(
                Icon::MusicNote,
                "Pão e vinho",
                "…na ceia ele deu graças",
                "",
            ),
            hit(Icon::MusicNote, "Mesa posta", "…a ceia está servida", ""),
        ]
    }
}

/// "Tudo": the best of each kind under its name, with the way to the rest.
fn everything(pen: &mut Pen<'_>, rect: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let [a, b, c, _] = songs(lang);
    let en = lang == "en";
    let deck = if en {
        hit(Icon::Copy, "Supper: the order", "6 images", "")
    } else {
        hit(Icon::Copy, "Ceia: a ordem", "6 imagens", "")
    };
    let media = if en {
        [
            hit(Icon::Image, "supper-table.jpg", "Image", ""),
            hit(Icon::Image, "supper-bread.jpg", "Image", ""),
        ]
    } else {
        [
            hit(Icon::Image, "ceia-mesa.jpg", "Imagem", ""),
            hit(Icon::Image, "ceia-pao.jpg", "Imagem", ""),
        ]
    };
    let notice = if en {
        hit(Icon::Info, "Supper this Sunday, 7 pm", "Notice", "")
    } else {
        hit(Icon::Info, "Ceia neste domingo, às 19h", "Anúncio", "")
    };
    let [m1, m2] = media;
    let groups = [
        (say(lang, "Músicas", "Songs"), Some("4"), vec![a, b, c]),
        ("Slides", None, vec![deck]),
        (say(lang, "Mídia", "Media"), Some("3"), vec![m1, m2]),
        (say(lang, "Anúncios", "Notices"), None, vec![notice]),
    ];
    let clip = pen.ui.clip_rect();
    pen.ui.set_clip_rect(clip.intersect(rect));
    let mut y = rect.top();
    for (group, (name, more, hits)) in groups.iter().enumerate() {
        let head = Rect::from_min_size(
            Pos2::new(rect.left(), y),
            Vec2::new(rect.width(), m.px(size::CONTROL_SM)),
        );
        pen.strong(head, name, TextRole::Caption, theme.text.soft);
        if let Some(count) = more {
            let text = format!("{} {count}", say(lang, "Ver todas as", "Show all"));
            pen.right(head, &text, TextRole::Small, theme.accent.light);
        }
        y = head.bottom();
        for (index, hit) in hits.iter().enumerate() {
            let at = Rect::from_min_size(
                Pos2::new(rect.left(), y),
                Vec2::new(rect.width(), m.px(HIT_H)),
            );
            found(pen, at, hit, group == 0 && index == 0, false);
            y = at.bottom();
        }
        y += m.space(space::SM);
    }
    pen.ui.set_clip_rect(clip);
}

fn found(pen: &mut Pen<'_>, rect: Rect, hit: &Hit, on: bool, keys: bool) {
    let theme = pen.theme();
    let m = pen.m;
    let box_ = rect.shrink2(Vec2::new(0.0, 1.0));
    if on {
        pen.boxed(box_, radius::MD, theme.accent.bg, 1.0, theme.accent.base);
    }
    let mut row = Row::new(
        box_.shrink2(Vec2::new(m.space(space::MD), 0.0)),
        m.space(space::MD),
    );
    let mark = row.take(m.px(size::ICON));
    pen.icon(mark, hit.icon, theme.text.soft);
    if on && keys {
        let left = row.take_right(m.px(size::CONTROL_SM));
        let _ = pen.cap(left.left_center(), "↵", theme.text.soft);
    }
    if !hit.kind.is_empty() {
        let kind = row.take_right(m.px(88.0));
        pen.right(kind, hit.kind, TextRole::Small, theme.text.muted);
    }
    let half = row.rest.height() * 0.5;
    let name = Rect::from_min_size(row.rest.min, Vec2::new(row.rest.width(), half));
    pen.strong(name, hit.name, TextRole::Body, theme.text.primary);
    let note = Rect::from_min_max(Pos2::new(row.rest.left(), name.bottom()), row.rest.max);
    pen.text(note, hit.note, TextRole::Small, theme.text.muted);
}

/// Ctrl/Cmd+K: over the centre, so Programa and the bottom keys stay in sight.
fn global(pen: &mut Pen<'_>, centre: Rect, empty: bool, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(centre, theme.surface.scrim_soft);
    let en = lang == "en";
    let hits = match (empty, en) {
        (true, false) => vec![
            hit(Icon::MusicNote, "Ceia do Rei", "Coral da Praça", "Música"),
            hit(Icon::List, "Culto de quarta", "23/12", "Roteiro"),
            hit(Icon::Copy, "Avisos da semana", "4 imagens", "Slides"),
            hit(Icon::Gear, "Telas", "Configurações", "Página"),
        ],
        (true, true) => vec![
            hit(
                Icon::MusicNote,
                "Supper hymn",
                "Choir of the Square",
                "Song",
            ),
            hit(Icon::List, "Wednesday service", "12/23", "Run order"),
            hit(Icon::Copy, "Notices of the week", "4 images", "Slides"),
            hit(Icon::Gear, "Screens", "Settings", "Page"),
        ],
        (false, false) => vec![
            hit(Icon::MusicNote, "Ceia do Rei", "Coral da Praça", "Música"),
            hit(Icon::Copy, "Ceia: a ordem", "6 imagens", "Slides"),
            hit(Icon::Image, "ceia-mesa.jpg", "Imagem", "Mídia"),
            hit(Icon::MusicNote, "Santa ceia", "Vozes do Morro", "Música"),
            hit(Icon::List, "Culto de ceia", "06/12", "Roteiro"),
            hit(
                Icon::MusicNote,
                "Mesa posta",
                "…a ceia está servida",
                "Música",
            ),
            hit(
                Icon::Plus,
                "Nova música \"ceia\"",
                "Abre a página, com o título",
                "Criar",
            ),
        ],
        (false, true) => vec![
            hit(
                Icon::MusicNote,
                "Supper hymn",
                "Choir of the Square",
                "Song",
            ),
            hit(Icon::Copy, "Supper: the order", "6 images", "Slides"),
            hit(Icon::Image, "supper-table.jpg", "Image", "Media"),
            hit(
                Icon::MusicNote,
                "The Lord's supper",
                "Voices of the Hill",
                "Song",
            ),
            hit(Icon::List, "Supper service", "12/06", "Run order"),
            hit(
                Icon::MusicNote,
                "Table set",
                "…lamps are lit for supper",
                "Song",
            ),
            hit(
                Icon::Plus,
                "New song \"supper\"",
                "Opens the page, with the title",
                "Create",
            ),
        ],
    };
    let width = m.px(560.0).min(centre.width() - m.space(space::XXL) * 2.0);
    let pad = m.space(space::MD);
    let foot = m.px(size::CONTROL);
    let caption = if empty { m.px(size::CONTROL_SM) } else { 0.0 };
    // Always as tall as eight rows, so nothing moves while typing.
    let height = pad * 3.0 + m.px(size::ROW) + m.px(HIT_H) * 8.0 + foot;
    let at = Rect::from_min_size(
        Pos2::new(
            centre.center().x - width * 0.5,
            centre.top() + m.space(space::XXL),
        ),
        Vec2::new(width, height),
    );
    pen.sheet(at, Elevation::Overlay);
    let inner = at.shrink(pad);
    let field = Rect::from_min_size(inner.min, Vec2::new(inner.width(), m.px(size::ROW)));
    let text = if empty {
        ""
    } else {
        say(lang, "ceia", "supper")
    };
    let hint = say(
        lang,
        "Buscar música, slide, mídia, roteiro ou página",
        "Search songs, slides, media, run orders or pages",
    );
    pen.field(field, text, hint, true);
    let mut y = field.bottom() + pad;
    if empty {
        let head = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), caption),
        );
        let text = say(lang, "Abertos por último", "Opened last");
        pen.strong(head, text, TextRole::Caption, theme.text.soft);
        y = head.bottom();
    }
    for (index, hit) in hits.iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), m.px(HIT_H)),
        );
        found(pen, row, hit, index == 0, true);
        y = row.bottom();
    }
    let foot = Rect::from_min_max(Pos2::new(at.left(), at.bottom() - foot), at.max);
    pen.hline(foot, foot.top());
    let mut row = Row::new(
        foot.shrink2(Vec2::new(m.space(space::LG), 0.0)),
        m.space(space::XL),
    );
    for (key, word) in [
        ("↵", say(lang, "Abrir", "Open")),
        (
            "Ctrl ↵",
            say(lang, "Adicionar ao roteiro", "Add to the run order"),
        ),
        ("Esc", say(lang, "Fechar", "Close")),
    ] {
        let cap = pen.cap(row.rest.left_center(), key, theme.text.soft);
        let _ = row.take(cap.width() - m.space(space::XL) + m.space(space::SM));
        let at = row.take(pen.width(word, TextRole::Small));
        pen.text(at, word, TextRole::Small, theme.text.soft);
    }
}
