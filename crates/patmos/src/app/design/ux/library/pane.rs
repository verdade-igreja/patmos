//! The right side of the draft: what is chosen, and its tools while it is worked on.

use eframe::egui::{Color32, Pos2, Rect, Vec2};
use patmos_kit::{Icon, TextRole, Variant, radius, size, space};

use super::super::pen::{Pen, Row, middle, say};
use super::fixture::{CHOSEN_SONG, ITEMS, Item, Kind, SLIDES, Words};
use super::pictures::{self, Picture};
use super::{cut, picture, word};

const CHIP_H: f32 = 28.0;
const EDIT_W: f32 = 88.0;
const LINE_H: f32 = 19.0;
const TARGET_W: f32 = 32.0;
const SHOW_W: f32 = 148.0;
const STAGE_SHARE: f32 = 0.6;
const CARD_MIN_W: f32 = 150.0;
const SWATCH_H: f32 = 52.0;

/// The pane of the page where things are found. Returns the button that opens the sections.
pub(super) fn show(
    pen: &mut Pen<'_>,
    rect: Rect,
    wide: bool,
    item: &Item,
    lang: &str,
) -> Option<Rect> {
    let theme = pen.theme();
    let m = pen.m;
    let (mut rest, split) = plate(pen, rect, wide, item, lang);
    let high = rest.width() * 9.0 / 16.0;
    let stage = cut(&mut rest, high, m.space(space::LG));
    let [a, b] = item.lines.map(|line| word(lang, line));
    let role = if wide {
        TextRole::Title
    } else {
        TextRole::Body
    };
    picture(pen, stage, item, a, b, role, lang);

    let title = cut(&mut rest, m.px(size::ROW), m.space(space::LG));
    let mut row = Row::new(title, m.space(space::MD));
    let edit = row.take_right(m.px(EDIT_W));
    let label = say(lang, "Editar", "Edit");
    pen.button(
        middle(edit, m.px(size::CONTROL)),
        label,
        Variant::Secondary,
        Some(Icon::Pencil),
    );
    let (top, under) = row.rest.split_top_bottom_at_fraction(0.54);
    pen.strong(
        top,
        word(lang, item.name),
        TextRole::Title,
        theme.text.primary,
    );
    let who = if item.author.is_empty() {
        word(lang, item.kind.name())
    } else {
        item.author
    };
    let when = if wide {
        say(lang, "usado em 21 dez", "used on 21 Dec")
    } else {
        say(lang, "21 dez", "21 Dec")
    };
    let line = format!("{who} · {when}");
    pen.text(under, &line, TextRole::Small, theme.text.muted);

    // What it makes and what it goes with come first: the lyrics take what is left.
    let mut foot = rest;
    foot.min.y = rest.bottom() - below_h(pen, item, wide);
    let mut lyrics = rest;
    lyrics.max.y = foot.top() - m.space(space::MD);
    if item.kind == Kind::Song {
        words(pen, lyrics, item, lang);
    } else {
        foot = foot.translate(Vec2::new(0.0, rest.top() - foot.top()));
    }
    below(pen, foot, item, wide, lang);
    split
}

/// The plate, and the actions on its foot. Returns the room inside, and the sections' button.
fn plate(
    pen: &mut Pen<'_>,
    rect: Rect,
    wide: bool,
    item: &Item,
    lang: &str,
) -> (Rect, Option<Rect>) {
    let theme = pen.theme();
    let m = pen.m;
    let none = Color32::TRANSPARENT;
    pen.boxed(rect, radius::LG, theme.surface.panel, 0.0, none);
    let mut inner = rect.shrink(m.space(if wide { space::XL } else { space::LG }));
    let control = m.px(size::CONTROL);
    let gap = m.space(space::MD);
    let now = match item.kind {
        Kind::Image | Kind::Video => say(lang, "Usar como fundo", "Use as background"),
        _ => say(lang, "Mostrar agora", "Show now"),
    };
    let mut line = inner;
    line.min.y = line.bottom() - control;
    inner.max.y = line.top() - m.space(space::LG);
    if item.kind == Kind::Fundo {
        let label = say(lang, "Usar como fundo", "Use as background");
        pen.keyed(line, label, Variant::Default, None, Some("↵"), true);
        return (inner, None);
    }
    let mut row = Row::new(line, gap);
    if wide {
        let at = row.take(m.px(SHOW_W));
        pen.button(at, now, Variant::Secondary, None);
    } else {
        let above = line.translate(Vec2::new(0.0, -(control + gap)));
        pen.button(above, now, Variant::Secondary, None);
        inner.max.y -= control + gap;
    }
    row = Row::new(row.rest, 1.0);
    let split = row.take_right(m.px(TARGET_W));
    pen.button(split, "", Variant::Default, Some(Icon::CaretDown));
    let label = say(lang, "Adicionar em Louvor", "Add to Worship");
    pen.keyed(row.rest, label, Variant::Default, None, Some("↵"), true);
    (inner, Some(split))
}

fn makes(item: &Item) -> &'static [Words] {
    match item.kind {
        Kind::Song => &[("Nova versão", "New version")],
        Kind::Fundo => &[
            ("Imagem", "Image"),
            ("Vídeo", "Video"),
            ("Variação", "Variation"),
        ],
        Kind::Image => &[("Slides", "Slides"), ("Letra", "Lyrics")],
        Kind::Video => &[("Letra", "Lyrics")],
        Kind::Deck | Kind::Notice => &[("Cópia", "Copy")],
    }
}

/// A song in a small window leaves its room to the lyrics.
fn links(item: &Item, wide: bool) -> &'static [Words] {
    match item.kind {
        Kind::Song if !wide || item.picture == Picture::Black => &[],
        Kind::Song => &[("Aurora da noite", "Night aurora")],
        Kind::Fundo => &[
            ("Luz na escada", "Light on the stairs"),
            ("Aurora da noite (imagem)", "Night aurora (image)"),
        ],
        Kind::Image => &[("Aurora da noite", "Night aurora")],
        _ => &[],
    }
}

fn below_h(pen: &Pen<'_>, item: &Item, wide: bool) -> f32 {
    let m = pen.m;
    let title = m.px(size::CAPTION_H) + m.space(space::XS);
    let make = title + m.px(size::CONTROL);
    if links(item, wide).is_empty() {
        return make;
    }
    make + title + m.px(CHIP_H) + m.space(space::LG)
}

/// "Ligado a" and "Criar a partir deste".
fn below(pen: &mut Pen<'_>, rect: Rect, item: &Item, wide: bool, lang: &str) {
    let m = pen.m;
    let mut rest = rect;
    let linked = links(item, wide);
    if !linked.is_empty() {
        label(pen, &mut rest, say(lang, "Ligado a", "Goes with"));
        let line = cut(&mut rest, m.px(CHIP_H), m.space(space::LG));
        let names: Vec<_> = linked.iter().map(|name| word(lang, *name)).collect();
        chips(pen, line, &names, None);
    }
    make_from(pen, &mut rest, item, lang);
}

fn make_from(pen: &mut Pen<'_>, rest: &mut Rect, item: &Item, lang: &str) {
    let m = pen.m;
    label(
        pen,
        rest,
        say(lang, "Criar a partir deste", "Make from this"),
    );
    let line = cut(rest, m.px(size::CONTROL), m.space(space::LG));
    let mut row = Row::new(line, m.space(space::SM));
    let all = makes(item);
    for name in all {
        let text = word(lang, *name);
        let width = pen.width(text, TextRole::Body) + m.space(space::XXL);
        let at = row.take(width);
        pen.button(at, text, Variant::Secondary, None);
    }
}

fn label(pen: &Pen<'_>, rest: &mut Rect, text: &str) {
    let m = pen.m;
    let at = cut(rest, m.px(size::CAPTION_H), m.space(space::XS));
    pen.strong(at, text, TextRole::Caption, pen.theme().text.muted);
}

/// Pick-one pills, or links when nothing is chosen.
fn chips(pen: &Pen<'_>, line: Rect, names: &[&str], on: Option<usize>) {
    let theme = pen.theme();
    let m = pen.m;
    let mut row = Row::new(line, m.space(space::SM));
    for (index, name) in names.iter().enumerate() {
        let wanted = pen.width(name, TextRole::Small) + m.space(space::LG) * 2.0;
        if row.rest.width() < m.px(CHIP_H) * 2.0 {
            break;
        }
        let at = row.take(wanted.min(row.rest.width()));
        let (fill, ink) = if on == Some(index) {
            (theme.accent.bg, theme.accent.light)
        } else {
            (theme.surface.control, theme.text.soft)
        };
        pen.boxed(at, radius::FULL, fill, 0.0, Color32::TRANSPARENT);
        let text = at.shrink2(Vec2::new(m.space(space::MD), 0.0));
        pen.centred(text, name, TextRole::Small, ink);
    }
}

/// The lyrics, as far as there is room.
fn words(pen: &Pen<'_>, rect: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = rect;
    let whole = item.name == ITEMS[CHOSEN_SONG].name;
    let short = [(("Refrão", "Chorus"), item.lines)];
    let slides: &[_] = if whole { &SLIDES } else { &short };
    for (section, lines) in slides {
        let height = m.px(size::CAPTION_H) + m.px(LINE_H) * 2.0;
        if rest.height() < height {
            break;
        }
        let at = cut(&mut rest, m.px(size::CAPTION_H), 0.0);
        pen.strong(
            at,
            word(lang, *section),
            TextRole::Caption,
            theme.text.muted,
        );
        for (index, line) in lines.iter().enumerate() {
            let gap = if index == 1 { m.space(space::MD) } else { 0.0 };
            let at = cut(&mut rest, m.px(LINE_H), gap);
            pen.text(at, word(lang, *line), TextRole::Body, theme.text.soft);
        }
    }
}

/// Work on one item: how it will look on the left, its tools on the right.
pub(super) fn edit(pen: &mut Pen<'_>, area: Rect, wide: bool, item: &Item, lang: &str) {
    let m = pen.m;
    let mut rest = area;
    rest.min.y += m.space(space::XS);
    rest.max.y -= m.space(space::LG);
    let mut side = rest;
    let pane_w = if wide {
        super::PANE_W
    } else {
        super::PANE_SMALL_W
    };
    side.min.x = side.right() - m.px(pane_w);
    let mut left = rest;
    left.max.x = side.left() - m.space(space::XL);
    stage(pen, left, item, lang);

    let (mut rest, _) = plate(pen, side, wide, item, lang);
    label(pen, &mut rest, say(lang, "Nome", "Name"));
    let name = cut(&mut rest, m.px(size::CONTROL), m.space(space::LG));
    pen.field(name, word(lang, item.name), "", false);
    match item.kind {
        Kind::Song => song_tools(pen, rest, item, lang),
        Kind::Fundo => fundo_tools(pen, rest, wide, item, lang),
        _ => media_tools(pen, rest, item, lang),
    }
}

fn stage(pen: &mut Pen<'_>, area: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = area;
    // Slides under it need room. A picture alone takes the whole width.
    let share = if matches!(item.kind, Kind::Song | Kind::Fundo) {
        STAGE_SHARE
    } else {
        1.0 - NOTE_SHARE
    };
    let height = (area.width() * 9.0 / 16.0).min(area.height() * share);
    let line = cut(&mut rest, height, m.space(space::SM));
    let screen = Rect::from_center_size(line.center(), Vec2::new(height * 16.0 / 9.0, height));
    let slide = if item.kind == Kind::Song {
        SLIDES[1].1
    } else {
        item.lines
    };
    let [a, b] = slide.map(|line| word(lang, line));
    picture(pen, screen, item, a, b, TextRole::Hero, lang);
    let note = cut(&mut rest, m.px(size::CAPTION_H), m.space(space::LG));
    let text = say(
        lang,
        "Prévia. O projetor não muda enquanto você edita.",
        "Preview. The projector does not change while you edit.",
    );
    pen.centred(note, text, TextRole::Small, theme.text.muted);
    if item.kind == Kind::Song {
        cards(pen, rest, item, lang);
    }
    if item.kind == Kind::Fundo {
        models(pen, rest, lang);
    }
}

/// Under the stage of a fundo animado: the shipped looks, to start again from one.
fn models(pen: &mut Pen<'_>, area: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = area;
    let line = cut(&mut rest, m.px(size::CONTROL_SM), m.space(space::MD));
    let mut row = Row::new(line, m.space(space::MD));
    let all = row.take_right(m.px(EDIT_W));
    let text = say(lang, "Ver os 136", "See all 136");
    pen.right(all, text, TextRole::Small, theme.accent.light);
    let title = say(lang, "Começar de um modelo", "Start from a look");
    pen.strong(row.rest, title, TextRole::Small, theme.text.muted);
    let gap = m.space(space::LG);
    let least = m.px(CARD_MIN_W);
    let across = ((area.width() + gap) / (least + gap)).floor().max(1.0);
    let width = (area.width() - gap * (across - 1.0)) / across;
    let high = width * 9.0 / 16.0;
    let step = high + m.px(size::CAPTION_H) + gap;
    let lines = ((rest.height() + gap) / step).floor().max(1.0);
    let fits = (lines * across) as usize;
    for (index, look) in MODELS.into_iter().take(fits).enumerate() {
        let column = (index % across as usize) as f32;
        let row = (index / across as usize) as f32;
        let min = rest.min + Vec2::new(column * (width + gap), row * step);
        let at = Rect::from_min_size(min, Vec2::new(width, high));
        pictures::paint(pen.ui, at, Picture::Look(look.0), m.radius(radius::MD));
        let name = Rect::from_min_size(
            at.left_bottom() + Vec2::new(0.0, m.space(space::XXS)),
            Vec2::new(width, m.px(size::CAPTION_H)),
        );
        pen.text(name, word(lang, look), TextRole::Small, theme.text.soft);
    }
}

const NOTE_SHARE: f32 = 0.08;
const MODELS: [Words; 15] = [
    ("Aurora esmeralda", "Emerald Aurora"),
    ("Raios dourados", "Golden Rays"),
    ("Vitral de catedral", "Cathedral Glass"),
    ("Seda real", "Royal Silk"),
    ("Nebulosa oceânica", "Ocean Nebula"),
    ("Nuvens douradas", "Golden Clouds"),
    ("Ondas do mar", "Sea Waves"),
    ("Mandala dourada", "Golden Mandala"),
    ("Piscina dourada", "Golden Pool"),
    ("Bokeh rosa", "Rose Bokeh"),
    ("Luz celestial", "Heavenly Light"),
    ("Neve de Natal", "Christmas Snow"),
    ("Malha esmeralda", "Emerald Mesh"),
    ("Nascer do sol", "Sunrise"),
    ("Constelação azul", "Blue Constellation"),
];

fn cards(pen: &mut Pen<'_>, area: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let gap = m.space(space::LG);
    let clip = pen.ui.clip_rect();
    pen.ui
        .set_clip_rect(clip.intersect(area.expand(m.space(space::XS))));
    let least = m.px(CARD_MIN_W);
    let across = ((area.width() + gap) / (least + gap))
        .floor()
        .clamp(1.0, SLIDES.len() as f32);
    let width = (area.width() - gap * (across - 1.0)) / across;
    let caption = m.px(size::CAPTION_H);
    let step = width * 9.0 / 16.0 + caption + gap;
    for (index, (section, lines)) in SLIDES.into_iter().enumerate() {
        let column = (index % across as usize) as f32;
        let row = (index / across as usize) as f32;
        let min = area.min + Vec2::new(column * (width + gap), row * step);
        let head = Rect::from_min_size(min, Vec2::new(width, caption));
        let on = index == 1;
        let ink = if on {
            theme.text.primary
        } else {
            theme.text.muted
        };
        pen.strong(head, word(lang, section), TextRole::Caption, ink);
        let at = Rect::from_min_size(head.left_bottom(), Vec2::new(width, width * 9.0 / 16.0));
        let [a, b] = lines.map(|line| word(lang, line));
        picture(pen, at, item, a, b, TextRole::Small, lang);
        if on {
            let ring = at.expand(m.space(space::XXS) + 1.0);
            let line = m.space(space::XXS);
            let none = Color32::TRANSPARENT;
            pen.boxed(ring, radius::LG, none, line, theme.accent.base);
        }
    }
    pen.ui.set_clip_rect(clip);
}

fn song_tools(pen: &mut Pen<'_>, rect: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = rect;
    let own = m.px(size::CAPTION_H) + m.space(space::XS) + m.px(size::ROW);
    let mut foot = rest;
    foot.min.y = foot.bottom() - own;
    rest.max.y = foot.top() - m.space(space::LG);

    let text = say(
        lang,
        "Letra: uma linha em branco separa os slides",
        "Lyrics: an empty line starts a new slide",
    );
    label(pen, &mut rest, text);
    let field = theme.surface.bg;
    pen.boxed(rest, radius::MD, field, 1.0, theme.border.control);
    words(pen, rest.shrink(m.space(space::LG)), item, lang);

    label(
        pen,
        &mut foot,
        say(lang, "Fundo desta música", "Background of this song"),
    );
    let mut row = Row::new(foot, m.space(space::LG));
    let small = row.take(foot.height() * 16.0 / 9.0);
    pictures::paint(pen.ui, small, item.picture, m.radius(radius::SM));
    let change = row.take_right(m.px(EDIT_W));
    let word_change = say(lang, "Trocar…", "Change…");
    let change = middle(change, m.px(size::CONTROL));
    pen.button(change, word_change, Variant::Secondary, None);
    let name = say(lang, "Aurora da noite", "Night aurora");
    pen.text(row.rest, name, TextRole::Body, theme.text.primary);
}

const SCHEMES: [(Words, &str); 6] = [
    (("Noite", "Night"), "Aurora azul profunda"),
    (("Mata", "Forest"), "Aurora esmeralda"),
    (("Realeza", "Royal"), "Aurora real"),
    (("Brasa", "Embers"), "Envio · Brasas quentes"),
    (("Trigo", "Wheat"), "Nuvens douradas"),
    (("Rosa", "Rose"), "Seda rosa"),
];

fn fundo_tools(pen: &mut Pen<'_>, rect: Rect, wide: bool, item: &Item, lang: &str) {
    let m = pen.m;
    let mut rest = rect;
    label(pen, &mut rest, say(lang, "Movimento", "Movement"));
    let moves = [
        ("Aurora", "Aurora azul profunda"),
        (say(lang, "Ondas", "Waves"), "Ondas do mar"),
        (say(lang, "Raios", "Rays"), "Raios dourados"),
        (say(lang, "Vitral", "Glass"), "Vitral de catedral"),
        (say(lang, "Seda", "Silk"), "Seda real"),
        (say(lang, "Todos…", "All…"), ""),
    ];
    let pictures = moves.map(|(name, look)| {
        let shown = if look.is_empty() {
            Picture::Black
        } else {
            Picture::Tinted(look, "Aurora azul profunda")
        };
        (name, shown)
    });
    swatches(pen, &mut rest, &pictures);
    label(pen, &mut rest, say(lang, "Cores", "Colours"));
    let pictures = SCHEMES.map(|(name, look)| {
        let shown = Picture::Tinted("Aurora azul profunda", look);
        (word(lang, name), shown)
    });
    swatches(pen, &mut rest, &pictures);
    if wide {
        let text = say(lang, "Uma volta em 20 segundos", "One loop in 20 seconds");
        label(pen, &mut rest, text);
        let line = cut(&mut rest, m.px(size::CONTROL_SM), m.space(space::LG));
        slider(pen, line);
    }
    let line = cut(&mut rest, m.px(size::CONTROL), m.space(space::LG));
    let (left, right) = line.split_left_right_at_fraction(0.5);
    let half = m.space(space::XS);
    let left = Rect::from_min_max(left.min, left.max - Vec2::new(half, 0.0));
    let right = Rect::from_min_max(right.min + Vec2::new(half, 0.0), right.max);
    let shuffle = say(lang, "Sortear", "Shuffle");
    pen.button(left, shuffle, Variant::Secondary, Some(Icon::Shuffle));
    let more = say(lang, "Ajustes…", "Adjust…");
    pen.button(right, more, Variant::Secondary, Some(Icon::Sliders));
    if wide {
        pen.hline(rest, rest.top());
        rest.min.y += m.space(space::LG);
        make_from(pen, &mut rest, item, lang);
    }
}

/// Two rows of three pictures with their names. The first is the one in use.
fn swatches(pen: &Pen<'_>, rest: &mut Rect, all: &[(&str, Picture); 6]) {
    let theme = pen.theme();
    let m = pen.m;
    let gap = m.space(space::MD);
    let width = (rest.width() - gap * 2.0) / 3.0;
    for (number, line) in all.chunks(3).enumerate() {
        let end = if number == 1 { space::LG } else { space::MD };
        let row = cut(rest, m.px(SWATCH_H), m.space(end));
        let mut row = Row::new(row, gap);
        for (index, (name, shown)) in line.iter().enumerate() {
            let at = row.take(width);
            let fill = theme.surface.control;
            pen.boxed(at, radius::MD, fill, 0.0, Color32::TRANSPARENT);
            pictures::paint(pen.ui, at, *shown, m.radius(radius::MD));
            if *shown == Picture::Black {
                pen.centred(at, name, TextRole::Small, theme.text.primary);
                continue;
            }
            let height = m.px(size::CAPTION_H);
            let words = pen.width(name, TextRole::Small) + m.space(space::MD);
            let min = Pos2::new(at.left(), at.bottom() - height) + Vec2::new(half(m), -half(m));
            let plate = Rect::from_min_size(min, Vec2::new(words, height));
            let scrim = theme.surface.scrim_strong;
            pen.boxed(plate, radius::SM, scrim, 0.0, Color32::TRANSPARENT);
            pen.centred(plate, name, TextRole::Small, theme.text.primary);
            if number == 0 && index == 0 {
                let ring = m.space(space::XXS);
                let none = Color32::TRANSPARENT;
                pen.boxed(at, radius::MD, none, ring, theme.accent.base);
            }
        }
    }
}

fn half(m: patmos_kit::Metrics) -> f32 {
    m.space(space::XS)
}

fn slider(pen: &Pen<'_>, line: Rect) {
    let theme = pen.theme();
    let m = pen.m;
    let track = middle(line, m.space(space::XS));
    pen.boxed(
        track,
        radius::FULL,
        theme.surface.hover,
        0.0,
        Color32::TRANSPARENT,
    );
    let mut done = track;
    done.set_width(track.width() * 0.3);
    pen.boxed(
        done,
        radius::FULL,
        theme.accent.base,
        0.0,
        Color32::TRANSPARENT,
    );
    let knob = Rect::from_center_size(done.right_center(), Vec2::splat(m.px(size::ICON)));
    pen.boxed(
        knob,
        radius::FULL,
        theme.text.primary,
        0.0,
        Color32::TRANSPARENT,
    );
}

fn media_tools(pen: &mut Pen<'_>, rect: Rect, item: &Item, lang: &str) {
    let m = pen.m;
    let mut rest = rect;
    label(
        pen,
        &mut rest,
        say(lang, "Encaixe na tela", "Fit on the screen"),
    );
    let fits = [
        say(lang, "Ajustar", "Fit"),
        say(lang, "Preencher", "Fill"),
        say(lang, "Esticar", "Stretch"),
    ];
    let line = cut(&mut rest, m.px(CHIP_H), m.space(space::LG));
    chips(pen, line, &fits, Some(1));
    label(pen, &mut rest, say(lang, "Coleções", "Collections"));
    let line = cut(&mut rest, m.px(CHIP_H), m.space(space::LG));
    let collections = [
        say(lang, "Culto", "Service"),
        say(lang, "Infantil", "Kids"),
        say(lang, "+ Nova", "+ New"),
    ];
    chips(pen, line, &collections, Some(0));
    make_from(pen, &mut rest, item, lang);
}
