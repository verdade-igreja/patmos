//! Draft for tickets 09, 10, 11 and 13: the main screen while a song is sung.

use eframe::egui::{self, Pos2, Rect, Vec2};
use patmos_kit::{Icon, Metrics, TextRole, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, FRAMES, HEAD_H, Pen, Row, bottom_bar, middle, page_head, say, window};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-service",
    states: &["live", "strip-open", "last", "search", "page"],
    frames: FRAMES,
    draw,
};

pub(super) const FOLDED_H: f32 = 40.0;
const STRIP_H: f32 = 196.0;
const SECTIONS_H: f32 = 40.0;
/// A card is never narrower, so a line of the lyrics is never cut.
const CARD_MIN_W: f32 = 220.0;
const LINE_H: f32 = 19.0;

/// A slide: its section and its lines.
type Slide = (usize, [&'static str; 2]);

pub(super) struct Lyrics {
    pub title: &'static str,
    pub sections: [&'static str; 5],
    pub slides: [Slide; 12],
}

pub(super) fn lyrics(lang: &str) -> Lyrics {
    if lang == "en" {
        let chorus = (1, ["Sing, sing, all the earth", "lift a song of gladness"]);
        return Lyrics {
            title: "Great is the Lord",
            sections: ["Verse 1", "Chorus", "Verse 2", "Verse 3", "Bridge"],
            slides: [
                (0, ["Morning light upon the hill", "every field is waking"]),
                (
                    0,
                    ["Open hands and open hearts", "we come with our singing"],
                ),
                chorus,
                (2, ["Through the valley, the rain", "you walked beside us"]),
                (2, ["When the road was long", "your kindness found us"]),
                chorus,
                (
                    3,
                    ["Evening falls across the sea", "lamps are lit for supper"],
                ),
                (3, ["Bread is broken, cup is shared", "no one eats alone"]),
                chorus,
                (
                    4,
                    ["Stay with us, the day is done", "stay until the morning"],
                ),
                (
                    4,
                    ["Stay with us, and we will sing", "stay until the morning"],
                ),
                chorus,
            ],
        };
    }
    let chorus = (1, ["Canta, canta, toda a terra", "um cântico de alegria"]);
    Lyrics {
        title: "Grande é o Senhor",
        sections: ["Verso 1", "Refrão", "Verso 2", "Verso 3", "Ponte"],
        slides: [
            (0, ["Luz da manhã sobre o monte", "todo campo desperta"]),
            (0, ["Mãos abertas, coração", "viemos com nosso canto"]),
            chorus,
            (2, ["Pelo vale, pela chuva", "caminhaste ao nosso lado"]),
            (
                2,
                ["Quando a estrada foi cinzenta", "tua bondade nos achou"],
            ),
            chorus,
            (3, ["Cai a tarde sobre o mar", "acendemos as candeias"]),
            (3, ["Pão partido, mesa posta", "ninguém come sozinho"]),
            chorus,
            (4, ["Fica, que já vai o dia", "fica até de manhã"]),
            (4, ["Fica, e nós cantaremos", "fica até de manhã"]),
            chorus,
        ],
    }
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let song = lyrics(lang);
    let live = if state == "last" { 11 } else { 2 };
    let next = (live + 1 < song.slides.len()).then_some(live + 1);
    let page = state == "page";
    let strip = if page {
        0.0
    } else if state == "strip-open" {
        m.px(STRIP_H)
    } else {
        m.px(FOLDED_H)
    };
    let mut centre = parts.centre;
    let mut right = parts.right;
    centre.max.y -= strip;
    if page {
        let _ = page_head(&mut pen, centre, say(lang, "Biblioteca", "Library"), lang);
    } else {
        song_centre(&mut pen, centre, &song, live, next, state == "search", lang);
        let below = Rect::from_min_max(
            Pos2::new(parts.left.right(), parts.bottom.top() - strip),
            Pos2::new(parts.window.right(), parts.bottom.top()),
        );
        right.max.y -= strip;
        fundos(&mut pen, below, state == "strip-open", lang);
    }
    live_rows(&mut pen, right, &song, live, next, lang);
    let bar = Bar {
        page,
        next: next.is_some(),
        ..Bar::at(parts.left.right())
    };
    bottom_bar(&mut pen, &parts, lang, bar);
}

/// The song in the centre: header, section buttons, slides.
pub(super) fn song_centre(
    pen: &mut Pen<'_>,
    rect: Rect,
    song: &Lyrics,
    live: usize,
    next: Option<usize>,
    search: bool,
    lang: &str,
) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(rect, theme.surface.bg);
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(HEAD_H)));
    pen.hline(rect, head.bottom());
    let mut row = Row::new(
        middle(
            head.shrink2(Vec2::new(m.space(space::LG), 0.0)),
            m.px(size::CONTROL),
        ),
        m.space(space::SM),
    );
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::Dots, false);
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::Info, false);
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::Search, search);
    let at = row.take_right(m.px(180.0));
    let one_click = say(lang, "Publicar com um clique", "Publish with one click");
    pen.switch(at, one_click, true, true);
    pen.strong(row.rest, song.title, TextRole::Title, theme.text.primary);

    let sections = Rect::from_min_size(
        Pos2::new(rect.left(), head.bottom()),
        Vec2::new(rect.width(), m.px(SECTIONS_H)),
    );
    section_buttons(pen, sections, song, song.slides[live].0);
    let grid = Rect::from_min_max(
        Pos2::new(rect.left(), sections.bottom()),
        rect.right_bottom(),
    )
    .shrink2(Vec2::new(m.space(space::LG), 0.0));
    slides(pen, grid, song, live, next, lang);
    if search {
        find(pen, head, lang);
    }
}

fn section_buttons(pen: &mut Pen<'_>, rect: Rect, song: &Lyrics, now: usize) {
    let theme = pen.theme();
    let m = pen.m;
    let inner = middle(
        rect.shrink2(Vec2::new(m.space(space::LG), 0.0)),
        m.px(size::CONTROL_SM),
    );
    let mut row = Row::new(inner, m.space(space::SM));
    for (index, name) in song.sections.iter().enumerate() {
        let width = pen.width(name, TextRole::Small)
            + m.px(size::CAPTION_H)
            + m.space(space::SM) * 2.0
            + m.space(space::XS);
        let at = row.take(width);
        let on = index == now;
        let (fill, border, ink) = if on {
            (theme.warm_fill, theme.emphasis, theme.text.primary)
        } else {
            (theme.surface.card, theme.border.control, theme.text.soft)
        };
        pen.boxed(at, radius::SM, fill, 1.0, border);
        let left = Pos2::new(at.left() + m.space(space::XS), at.center().y);
        let cap = pen.cap(left, &(index + 1).to_string(), theme.text.soft);
        let word = Rect::from_min_max(
            Pos2::new(cap.right() + m.space(space::SM), at.top()),
            at.max,
        );
        pen.text(word, name, TextRole::Small, ink);
    }
}

pub(super) fn card_height(m: Metrics) -> f32 {
    m.space(space::MD) * 2.0 + m.px(size::CAPTION_H) + m.space(space::XS) + m.px(LINE_H) * 2.0
}

fn slides(
    pen: &mut Pen<'_>,
    rect: Rect,
    song: &Lyrics,
    live: usize,
    next: Option<usize>,
    lang: &str,
) {
    let theme = pen.theme();
    let m = pen.m;
    let gap = m.space(space::MD);
    let columns = ((rect.width() + gap) / (m.px(CARD_MIN_W) + gap))
        .floor()
        .clamp(1.0, 4.0);
    let width = (rect.width() - gap * (columns - 1.0)) / columns;
    let height = card_height(m);
    for (index, (section, lines)) in song.slides.iter().enumerate() {
        let (row, column) = (index / columns as usize, index % columns as usize);
        let at = Rect::from_min_size(
            rect.min + Vec2::new(column as f32 * (width + gap), row as f32 * (height + gap)),
            Vec2::new(width, height),
        );
        if at.top() >= rect.bottom() {
            break;
        }
        let clip = pen.ui.clip_rect();
        pen.ui.set_clip_rect(clip.intersect(rect));
        let on = index == live;
        let (line, border) = if on {
            (2.0, theme.emphasis)
        } else {
            (1.0, theme.border.subtle)
        };
        pen.boxed(at, radius::MD, theme.surface.card, line, border);
        let inner = at.shrink(m.space(space::MD));
        let heading =
            Rect::from_min_size(inner.min, Vec2::new(inner.width(), m.px(size::CAPTION_H)));
        pen.strong(
            heading,
            song.sections[*section],
            TextRole::Caption,
            theme.text.step,
        );
        mark(pen, heading.right_top(), on, next == Some(index), lang);
        for (number, line) in lines.iter().enumerate() {
            let top = heading.bottom() + m.space(space::XS) + number as f32 * m.px(LINE_H);
            let row = Rect::from_min_size(
                Pos2::new(inner.left(), top),
                Vec2::new(inner.width(), m.px(LINE_H)),
            );
            pen.text(row, line, TextRole::Body, theme.text.primary);
        }
        pen.ui.set_clip_rect(clip);
    }
}

/// "AO VIVO" in amber or "Próximo →" in grey, at the right end of a slide's first line.
fn mark(pen: &Pen<'_>, right: Pos2, live: bool, next: bool, lang: &str) {
    let theme = pen.theme();
    if live {
        let text = say(lang, "AO VIVO", "LIVE");
        let width = pen.width(text, TextRole::Caption) + pen.m.space(space::MD) * 2.0;
        let rect = Rect::from_min_size(
            Pos2::new(right.x - width, right.y),
            Vec2::new(width, pen.m.px(size::CAPTION_H)),
        );
        pen.boxed(rect, radius::SM, theme.emphasis, 1.0, theme.emphasis);
        pen.centred(rect, text, TextRole::Caption, theme.surface.bg);
    } else if next {
        let text = say(lang, "Próximo →", "Next →");
        let _ = pen.tag(right, text, theme.text.primary, theme.text.muted);
    }
}

/// The rows under Programa, with the next one marked.
pub(super) fn live_rows(
    pen: &mut Pen<'_>,
    column: Rect,
    song: &Lyrics,
    live: usize,
    next: Option<usize>,
    lang: &str,
) {
    let theme = pen.theme();
    let m = pen.m;
    let picture = (column.width() - m.space(space::MD)) * 9.0 / 16.0;
    let top = column.top() + m.px(size::CONTROL) + picture + m.px(size::CONTROL_SM);
    let rect = Rect::from_min_max(Pos2::new(column.left(), top), column.max);
    pen.fill(rect, theme.surface.bg);
    let clip = pen.ui.clip_rect();
    pen.ui.set_clip_rect(clip.intersect(rect));
    let inner = rect.shrink2(Vec2::new(m.space(space::MD), 0.0));
    let head = Rect::from_min_size(
        inner.min + Vec2::new(0.0, m.space(space::SM)),
        Vec2::new(inner.width(), m.px(size::CAPTION_H)),
    );
    pen.strong(head, song.title, TextRole::Small, theme.text.soft);
    pen.right(
        head,
        &format!("{} / {}", live + 1, song.slides.len()),
        TextRole::Small,
        theme.text.muted,
    );
    let mut y = head.bottom() + m.space(space::XS);
    let height = m.space(space::SM) * 2.0 + m.px(size::CAPTION_H) + m.px(size::ICON) * 2.0;
    // The live row and the next one stay in sight; the one before it too, where it fits.
    let before = usize::from(rect.bottom() - y > height * 3.0).min(live);
    for (index, (section, lines)) in song.slides.iter().enumerate().skip(live - before) {
        if y > rect.bottom() {
            break;
        }
        let at = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), height));
        let on = index == live;
        let (fill, line, border, ink) = if on {
            (theme.warm_fill, 2.0, theme.emphasis, theme.emphasis)
        } else {
            (
                theme.surface.card,
                1.0,
                theme.border.subtle,
                theme.text.muted,
            )
        };
        pen.boxed(at, radius::MD, fill, line, border);
        let text = at.shrink2(Vec2::new(m.space(space::MD), m.space(space::SM)));
        let heading = Rect::from_min_size(text.min, Vec2::new(text.width(), m.px(size::CAPTION_H)));
        pen.strong(heading, song.sections[*section], TextRole::Caption, ink);
        mark(pen, heading.right_top(), false, next == Some(index), lang);
        for (number, line) in lines.iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(
                    text.left(),
                    heading.bottom() + number as f32 * m.px(size::ICON),
                ),
                Vec2::new(text.width(), m.px(size::ICON)),
            );
            pen.text(row, line, TextRole::Small, theme.text.primary);
        }
        y = at.bottom() + m.space(space::XS);
    }
    if live + 1 == song.slides.len() {
        let end = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), m.px(size::CONTROL)),
        );
        let text = say(lang, "Fim da música", "End of the song");
        pen.centred(end, text, TextRole::Small, theme.text.muted);
    }
    pen.ui.set_clip_rect(clip);
}

/// The slide search, open under its button. It covers the section buttons and moves nothing.
fn find(pen: &mut Pen<'_>, head: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let width = m.px(380.0).min(head.width() - m.space(space::LG) * 2.0);
    let height = m.px(size::CONTROL) + m.space(space::MD) * 2.0;
    let at = Rect::from_min_size(
        Pos2::new(
            head.right() - m.space(space::LG) - width,
            head.bottom() + m.space(space::XS),
        ),
        Vec2::new(width, height),
    );
    pen.sheet(at, patmos_kit::Elevation::Raised);
    let mut row = Row::new(at.shrink(m.space(space::MD)), m.space(space::XS));
    let button = m.px(size::CONTROL);
    let down = row.take_right(button);
    pen.icon_button(down, Icon::ArrowDown, false);
    let up = row.take_right(button);
    pen.icon_button(up, Icon::ArrowUp, false);
    let count = row.take_right(m.px(size::ROW));
    pen.centred(count, "1 / 4", TextRole::Small, theme.text.muted);
    pen.field(row.rest, say(lang, "alegria", "gladness"), "", true);
}

/// The Fundos strip, folded or with one row of pictures.
pub(super) fn fundos(pen: &mut Pen<'_>, rect: Rect, open: bool, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(rect, theme.surface.panel);
    pen.hline(rect, rect.top());
    let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(FOLDED_H)));
    let mut row = Row::new(
        middle(
            bar.shrink2(Vec2::new(m.space(space::LG), 0.0)),
            m.px(size::CONTROL),
        ),
        m.space(space::MD),
    );
    let caret = row.take(m.px(size::ICON));
    let mark = if open {
        Icon::CaretDown
    } else {
        Icon::CaretRight
    };
    pen.icon(caret, mark, theme.text.soft);
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::ArrowsOut, false);
    let title = say(lang, "Fundos", "Backgrounds");
    pen.strong(row.rest, title, TextRole::Body, theme.text.primary);
    if !open {
        return;
    }
    let mut row = Row::new(row.rest, m.space(space::MD));
    let _ = row.take(m.px(96.0));
    for name in [
        say(lang, "Imagens", "Images"),
        say(lang, "Vídeos", "Videos"),
        say(lang, "Animados", "Animated"),
    ] {
        let on = name == say(lang, "Imagens", "Images");
        let at = row.take(m.px(80.0));
        if on {
            pen.boxed(at, radius::MD, theme.accent.bg, 1.0, theme.accent.base);
        }
        pen.centred(at, name, TextRole::Body, theme.text.soft);
    }
    let names = if lang == "en" {
        ["Cross", "Sky", "Hills", "Wheat", "River", "Stars"]
    } else {
        ["Cruz", "Céu", "Montes", "Trigo", "Rio", "Estrelas"]
    };
    let tiles = Rect::from_min_max(Pos2::new(rect.left(), bar.bottom()), rect.max)
        .shrink2(Vec2::new(m.space(space::LG), m.space(space::MD)));
    let mut row = Row::new(tiles, m.space(space::MD));
    for (index, name) in names.iter().enumerate() {
        let mut at = row.take((tiles.height() - m.px(size::CAPTION_H)) * 16.0 / 9.0);
        if at.left() > tiles.right() {
            break;
        }
        let caption = Rect::from_min_max(
            Pos2::new(at.left(), at.bottom() - m.px(size::CAPTION_H)),
            at.max,
        );
        at.max.y = caption.top();
        let on = index == 0;
        let (line, border, ink) = if on {
            (2.0, theme.emphasis, theme.emphasis)
        } else {
            (1.0, theme.border.control, theme.text.soft)
        };
        pen.boxed(at, radius::MD, theme.surface.control, line, border);
        pen.text(caption, name, TextRole::Small, ink);
    }
}
