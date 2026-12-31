//! Draft of part 16: one library for everything that can be projected. Find it, work on it and
//! make something new from it, in one page.

mod fixture;
mod pane;
mod pictures;

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use patmos_kit::{Elevation, Icon, TextRole, Variant, radius, size, space};

use self::fixture::{CHOSEN_FUNDO, CHOSEN_IMAGE, CHOSEN_SONG, ITEMS, Item, Kind, TABS, Words};
use super::super::Screen;
use super::pen::{Bar, DESIGN, HEAD_H, Pen, Row, bottom_bar, middle, say, window};
use super::service::{live_rows, lyrics};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "library-new",
    states: &[
        "all",
        "typed",
        "nothing",
        "songs",
        "fundo",
        "create",
        "order",
        "target",
        "made",
        "edit-song",
        "edit-fundo",
        "edit-image",
    ],
    frames: DESIGN,
    draw,
};

const SEARCH_H: f32 = 40.0;
const CREATE_W: f32 = 116.0;
const ORDER_W: f32 = 156.0;
/// The room of the page from which the pane is wide and its two buttons stand side by side.
const WIDE: f32 = 1000.0;
const PANE_W: f32 = 400.0;
const PANE_SMALL_W: f32 = 264.0;
const TILE_MIN_W: f32 = 176.0;
const TILE_SMALL_MIN_W: f32 = 132.0;
const TILE_TEXT_H: f32 = 36.0;
const LIST_ROW_H: f32 = 48.0;
const LIST_PICTURE_W: f32 = 64.0;
const MENU_ITEM_H: f32 = 48.0;
const CREATE_MENU_W: f32 = 312.0;
const ORDER_MENU_W: f32 = 220.0;
const NOTICE_W: f32 = 400.0;
/// Text on a picture stands off it by this much.
const SHADOW: f32 = 1.0;

/// Where the page is, and what is around it.
struct Page {
    rect: Rect,
    wide: bool,
}

fn word(lang: &str, words: Words) -> &'static str {
    say(lang, words.0, words.1)
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let id = egui::Id::unique("library-draft-typed");
    pen.ui
        .ctx()
        .data_mut(|data| data.insert_temp(id, state == "typed"));
    let page = Page {
        rect: parts.centre,
        wide: parts.centre.width() / m.scale >= WIDE,
    };
    let bar = Bar {
        page: true,
        ..Bar::at(parts.left.right())
    };
    let chosen = match state {
        "fundo" | "edit-fundo" => CHOSEN_FUNDO,
        "edit-image" => CHOSEN_IMAGE,
        "typed" => CEIA_FIRST,
        // The image just made from the fundo animado.
        "made" => MADE,
        _ => CHOSEN_SONG,
    };
    // A page hides the Fundos strip, so the column of Programa goes to the bottom.
    live_rows(
        &mut pen,
        parts.right,
        &lyrics(lang),
        LIVE,
        Some(LIVE + 1),
        lang,
    );
    if state.starts_with("edit-") {
        let under = head(&mut pen, &page, Some(word(lang, ITEMS[chosen].name)), lang);
        pane::edit(&mut pen, under, page.wide, &ITEMS[chosen], lang);
    } else {
        browse(&mut pen, &page, state, chosen, lang);
    }
    bottom_bar(&mut pen, &parts, lang, bar);
}

const LIVE: usize = 2;
/// "Ceia do Rei": its name starts with what was typed.
const CEIA_FIRST: usize = 11;
/// "Aurora da noite (imagem)".
const MADE: usize = 9;

/// "Voltar", and the page's name or what is open for work. Returns what is under it.
fn head(pen: &mut Pen<'_>, page: &Page, open: Option<&str>, lang: &str) -> Rect {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(page.rect, theme.surface.bg);
    let bar = Rect::from_min_size(page.rect.min, Vec2::new(page.rect.width(), m.px(HEAD_H)));
    let inner = bar.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), m.space(space::LG));
    let library = say(lang, "Biblioteca", "Library");
    let back = if open.is_some() {
        library
    } else {
        say(lang, "Voltar", "Back")
    };
    let at = row.take(m.px(BACK_W));
    let (icon, key) = (Some(Icon::CaretLeft), Some("Esc"));
    pen.keyed(at, back, Variant::Secondary, icon, key, true);
    if open.is_some() {
        let saved = row.take_right(m.px(SAVED_W));
        let text = say(lang, "Salvo", "Saved");
        pen.right(saved, text, TextRole::Small, theme.text.muted);
    }
    let title = open.unwrap_or(library);
    pen.strong(row.rest, title, TextRole::Title, theme.text.primary);
    let mut under = page.rect;
    under.min.y = bar.bottom();
    under.shrink2(Vec2::new(m.space(space::LG), 0.0))
}

const BACK_W: f32 = 144.0;
const SAVED_W: f32 = 64.0;

fn browse(pen: &mut Pen<'_>, page: &Page, state: &str, chosen: usize, lang: &str) {
    let m = pen.m;
    let mut rest = head(pen, page, None, lang);
    let typed = match state {
        "typed" => say(lang, "ceia", "supper"),
        "nothing" => say(lang, "maré", "tide"),
        _ => "",
    };

    let search = cut(&mut rest, m.px(SEARCH_H), m.space(space::MD));
    let mut row = Row::new(search, m.space(space::MD));
    let create = middle(row.take_right(m.px(CREATE_W)), m.px(size::CONTROL));
    let label = say(lang, "Criar", "Create");
    pen.button(create, label, Variant::Secondary, Some(Icon::Plus));
    search_field(pen, row.rest, typed, lang);

    let line = cut(&mut rest, m.px(size::CONTROL), m.space(space::LG));
    let mut row = Row::new(line, m.space(space::XS));
    let list = state == "songs";
    let as_list = row.take_right(m.px(size::CONTROL));
    pen.icon_button(as_list, Icon::Rows, list);
    let as_tiles = row.take_right(m.px(size::CONTROL));
    pen.icon_button(as_tiles, Icon::SquaresFour, !list);
    let order = if page.wide {
        let at = row.take_right(m.px(ORDER_W));
        let by = say(lang, "Usados há pouco", "Last used");
        drop_down(pen, at, by);
        at
    } else {
        // The seven kinds need the line: the order is behind its icon.
        let at = row.take_right(m.px(size::CONTROL));
        pen.icon_button(at, Icon::Sliders, state == "order");
        at
    };
    let tab = if list { Some(Kind::Song) } else { None };
    tabs(pen, row.rest, tab, state, lang);

    rest.max.y -= m.space(space::LG);
    let pane_w = m.px(if page.wide { PANE_W } else { PANE_SMALL_W });
    let mut side = rest;
    side.min.x = side.right() - pane_w;
    let mut left = rest;
    left.max.x = side.left() - m.space(space::XL);

    if state == "nothing" {
        nothing(pen, left, typed, lang);
        pen.boxed(
            side,
            radius::LG,
            pen.theme().surface.panel,
            0.0,
            Color32::TRANSPARENT,
        );
        let text = say(lang, "Nada escolhido", "Nothing chosen");
        pen.centred(side, text, TextRole::Body, pen.theme().text.muted);
        return;
    }
    let shown = found(state, lang);
    let clip = pen.ui.clip_rect();
    // The ring of a chosen tile is outside its picture.
    pen.ui
        .set_clip_rect(clip.intersect(left.expand(m.space(space::XS))));
    if list {
        rows(pen, left, &shown, chosen, lang);
    } else {
        tiles(pen, left, page.wide, &shown, chosen, lang);
    }
    pen.ui.set_clip_rect(clip);
    let split = pane::show(pen, side, page.wide, &ITEMS[chosen], lang);

    match state {
        "create" => create_menu(pen, create, lang),
        "order" => order_menu(pen, order, lang),
        "target" => {
            if let Some(split) = split {
                target_menu(pen, split, lang);
            }
        }
        "made" => notice(pen, left, lang),
        _ => {}
    }
}

/// `height` from the top of `rest`, then `gap`.
fn cut(rest: &mut Rect, height: f32, gap: f32) -> Rect {
    let piece = Rect::from_min_size(rest.min, Vec2::new(rest.width(), height));
    rest.min.y += height + gap;
    piece
}

/// What the state shows: indices into [`ITEMS`], the best first.
fn found(state: &str, lang: &str) -> Vec<usize> {
    let word_typed = say(lang, "ceia", "supper");
    let mut shown: Vec<usize> = (0..ITEMS.len())
        .filter(|index| {
            let item = &ITEMS[*index];
            match state {
                "songs" => item.kind == Kind::Song,
                "typed" => {
                    item.hit.is_some() || word(lang, item.name).to_lowercase().contains(word_typed)
                }
                _ => true,
            }
        })
        .collect();
    if state == "typed" {
        shown.sort_by_key(|index| (ITEMS[*index].hit.is_some(), *index != CEIA_FIRST));
    }
    shown
}

fn search_field(pen: &mut Pen<'_>, rect: Rect, typed: &str, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    // The page opens with the cursor here.
    pen.boxed(
        rect,
        radius::LG,
        theme.surface.card,
        size::FOCUS_RING,
        theme.border.focus,
    );
    let inner = rect.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(inner, m.space(space::MD));
    let glass = row.take(m.px(size::ICON));
    pen.icon(glass, Icon::Search, theme.text.muted);
    if !typed.is_empty() {
        let clear = row.take_right(m.px(size::CONTROL));
        pen.icon_button(middle(clear, m.px(size::CONTROL)), Icon::Close, false);
    }
    let left = row.rest.left();
    let caret = if typed.is_empty() {
        let hint = say(
            lang,
            "Buscar em tudo: nome, um verso da letra, uma cor",
            "Search everything: a name, a line of the lyrics, a colour",
        );
        pen.text(row.rest, hint, TextRole::Body, theme.text.muted);
        left - 1.0
    } else {
        pen.strong(row.rest, typed, TextRole::Title, theme.text.primary);
        left + pen.width(typed, TextRole::Title) + 1.0
    };
    let mark = Rect::from_center_size(
        Pos2::new(caret, rect.center().y),
        Vec2::new(1.0, m.px(size::CAPTION_H)),
    );
    pen.fill(mark, theme.text.primary);
}

/// The kinds. The one shown has a soft plate; no line and no blue.
fn tabs(pen: &Pen<'_>, rect: Rect, on: Option<Kind>, state: &str, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut row = Row::new(rect, m.space(space::XXS));
    let typed = matches!(state, "typed" | "nothing");
    let shown = found(state, lang);
    let pad = m.space(if rect.width() / m.scale > TABS_WIDE {
        space::LG
    } else {
        space::MD
    });
    for (kind, pt, en) in TABS {
        let label = say(lang, pt, en);
        let count = if state == "nothing" {
            0
        } else {
            shown
                .iter()
                .filter(|index| kind.is_none_or(|kind| ITEMS[**index].kind == kind))
                .count()
        };
        // While something is typed a kind with nothing says so by being dim.
        let empty = typed && count == 0;
        let at = row.take(pen.width(label, TextRole::Body) + pad * 2.0);
        if kind == on {
            let fill = theme.surface.control;
            pen.boxed(at, radius::MD, fill, 0.0, Color32::TRANSPARENT);
        }
        let ink = if kind == on {
            theme.text.primary
        } else if empty {
            theme.text.disabled
        } else {
            theme.text.soft
        };
        let text = Rect::from_center_size(at.center(), at.size() - Vec2::new(pad, 0.0));
        pen.centred(text, label, TextRole::Body, ink);
    }
}

const TABS_WIDE: f32 = 640.0;

fn drop_down(pen: &Pen<'_>, rect: Rect, label: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let inner = rect.shrink2(Vec2::new(m.space(space::MD), 0.0));
    let mut row = Row::new(inner, m.space(space::SM));
    let caret = row.take_right(m.px(size::ICON_SM));
    pen.icon(caret, Icon::CaretDown, theme.text.muted);
    pen.right(row.rest, label, TextRole::Body, theme.text.soft);
}

fn tiles(pen: &mut Pen<'_>, area: Rect, wide: bool, shown: &[usize], chosen: usize, lang: &str) {
    let m = pen.m;
    let gap = m.space(space::LG);
    let least = m.px(if wide { TILE_MIN_W } else { TILE_SMALL_MIN_W });
    let across = ((area.width() + gap) / (least + gap)).floor().max(1.0);
    let width = (area.width() - gap * (across - 1.0)) / across;
    let picture_h = width * 9.0 / 16.0;
    let step = picture_h + m.px(TILE_TEXT_H) + m.space(space::XL);
    for (place, index) in shown.iter().enumerate() {
        let column = (place % across as usize) as f32;
        let line = (place / across as usize) as f32;
        let min = area.min + Vec2::new(column * (width + gap), line * step);
        if min.y > area.bottom() {
            break;
        }
        let at = Rect::from_min_size(min, Vec2::new(width, picture_h));
        tile(pen, at, &ITEMS[*index], *index == chosen, lang);
    }
}

fn tile(pen: &mut Pen<'_>, at: Rect, item: &Item, on: bool, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let [a, b] = item.lines.map(|line| word(lang, line));
    picture(pen, at, item, a, b, TextRole::Small, lang);
    if on {
        let ring = at.expand(m.space(space::XXS) + 1.0);
        let none = Color32::TRANSPARENT;
        pen.boxed(
            ring,
            radius::LG,
            none,
            m.space(space::XXS),
            theme.accent.base,
        );
    }
    let text = Rect::from_min_size(
        at.left_bottom() + Vec2::new(0.0, m.space(space::SM)),
        Vec2::new(at.width(), m.px(TILE_TEXT_H)),
    );
    // The pointer is on the chosen tile. Over the picture, "+" takes no room from the name.
    if on {
        let side = Vec2::splat(m.px(size::CONTROL_SM));
        let inset = m.space(space::XS);
        let min = Pos2::new(at.right() - inset - side.x, at.top() + inset);
        let plate = Rect::from_min_size(min, side);
        let fill = theme.surface.scrim_strong;
        pen.boxed(plate, radius::SM, fill, 0.0, Color32::TRANSPARENT);
        pen.icon(plate, Icon::Plus, theme.text.primary);
    }
    caption(pen, text, item, lang);
}

/// Name, and under it what it is, or the line of the lyrics that was found.
fn caption(pen: &Pen<'_>, rect: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let (name, under) = two_lines(rect);
    pen.strong(
        name,
        word(lang, item.name),
        TextRole::Body,
        theme.text.primary,
    );
    let mut row = Row::new(under, m.space(space::XS));
    let mark = row.take(m.px(size::ICON_SM));
    pen.icon(mark, item.kind.icon(), theme.text.muted);
    about(pen, row.rest, item, lang);
}

fn two_lines(rect: Rect) -> (Rect, Rect) {
    rect.split_top_bottom_at_fraction(0.5)
}

fn about(pen: &Pen<'_>, rect: Rect, item: &Item, lang: &str) {
    let theme = pen.theme();
    if let Some(hit) = item.hit.filter(|_| pen_typed(pen)) {
        let mut row = Row::new(rect, 0.0);
        for (index, piece) in hit.iter().enumerate() {
            let text = word(lang, *piece);
            let ink = if index == 1 {
                theme.text.primary
            } else {
                theme.text.muted
            };
            let at = row.take(regular_width(pen, text).min(row.rest.width()));
            pen.text(at, text, TextRole::Small, ink);
        }
        return;
    }
    let what = if item.author.is_empty() {
        word(lang, item.kind.name())
    } else {
        item.author
    };
    if item.in_run_order {
        let there = say(lang, "No roteiro", "In the run order");
        pen.text(rect, there, TextRole::Small, theme.accent.light);
    } else {
        pen.text(rect, what, TextRole::Small, theme.text.muted);
    }
}

fn regular_width(pen: &Pen<'_>, text: &str) -> f32 {
    let font = pen.m.font(TextRole::Small);
    let painter = pen.ui.painter();
    let galley = painter.layout_no_wrap(text.to_owned(), font, Color32::WHITE);
    galley.size().x.ceil() + 1.0
}

/// Whether the state drawn is the one with a word typed. Only there a found line shows.
fn pen_typed(pen: &Pen<'_>) -> bool {
    pen.ui
        .ctx()
        .data(|data| data.get_temp::<bool>(egui::Id::unique("library-draft-typed")))
        .unwrap_or(false)
}

/// What the projector would show: the picture, two lines, and a mark for what moves.
fn picture(pen: &Pen<'_>, at: Rect, item: &Item, a: &str, b: &str, role: TextRole, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let corner = m.radius(radius::MD);
    pen.boxed(at, radius::MD, Color32::BLACK, 0.0, Color32::TRANSPARENT);
    pictures::paint(pen.ui, at, item.picture, corner);
    if item.kind == Kind::Song && item.picture != pictures::Picture::Black {
        pen.boxed(
            at,
            radius::MD,
            theme.surface.scrim_soft,
            0.0,
            Color32::TRANSPARENT,
        );
    }
    pen.boxed(
        at,
        radius::MD,
        Color32::TRANSPARENT,
        1.0,
        theme.border.subtle,
    );
    if item.kind == Kind::Notice {
        let band = at.height() * NOTICE_BAND;
        let line = Rect::from_min_size(at.min, Vec2::new(at.width(), band)).shrink(1.0);
        pen.fill(line, theme.surface.hover);
        let text = line.shrink2(Vec2::new(m.space(space::SM), 0.0));
        pen.centred(text, word(lang, item.name), role, theme.text.primary);
    }
    let height = pen_line(pen, role);
    for (index, line) in [a, b].iter().enumerate() {
        let y = at.center().y + (index as f32 - 0.5) * height;
        let row = Rect::from_center_size(
            Pos2::new(at.center().x, y),
            Vec2::new(at.width() - m.space(space::MD), height),
        );
        pen.centred(
            row.translate(Vec2::splat(SHADOW)),
            line,
            role,
            Color32::BLACK,
        );
        pen.centred(row, line, role, theme.text.primary);
    }
    let mark = match item.kind {
        Kind::Fundo => Some(Icon::Waves),
        Kind::Video => Some(Icon::Play),
        Kind::Deck => Some(Icon::Copy),
        _ => None,
    };
    if let Some(icon) = mark {
        corner_mark(pen, at, icon, item.mark);
    }
}

const NOTICE_BAND: f32 = 0.26;

fn pen_line(pen: &Pen<'_>, role: TextRole) -> f32 {
    pen.m.px(role.size()) * LINE_SPACE
}

const LINE_SPACE: f32 = 1.45;

/// Bottom right: moves, plays for so long, or has so many pictures.
fn corner_mark(pen: &Pen<'_>, at: Rect, icon: Icon, text: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let height = m.px(size::CAPTION_H);
    let pad = m.space(space::XS);
    let words = if text.is_empty() {
        0.0
    } else {
        pen.width(text, TextRole::Small) + pad
    };
    let width = m.px(size::ICON_SM) + pad * 2.0 + words;
    let max = at.max - Vec2::splat(pad);
    let plate = Rect::from_min_max(max - Vec2::new(width, height), max);
    let fill = theme.surface.scrim_strong;
    pen.boxed(plate, radius::SM, fill, 0.0, Color32::TRANSPARENT);
    let mut row = Row::new(plate.shrink2(Vec2::new(pad, 0.0)), pad);
    let mark = row.take(m.px(size::ICON_SM));
    pen.icon(mark, icon, theme.text.primary);
    pen.text(row.rest, text, TextRole::Small, theme.text.primary);
}

/// Letras: a list, because a song is known by its name.
fn rows(pen: &mut Pen<'_>, area: Rect, shown: &[usize], chosen: usize, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = area;
    for index in shown {
        let item = &ITEMS[*index];
        let at = cut(&mut rest, m.px(LIST_ROW_H), m.space(space::XXS));
        let on = *index == chosen;
        if on {
            pen.boxed(at, radius::MD, theme.accent.bg, 0.0, Color32::TRANSPARENT);
        }
        let mut row = Row::new(
            at.shrink2(Vec2::new(m.space(space::SM), 0.0)),
            m.space(space::LG),
        );
        let width = m.px(LIST_PICTURE_W);
        let small = middle(row.take(width), width * 9.0 / 16.0);
        let blank = Item {
            kind: Kind::Image,
            name: item.name,
            author: item.author,
            picture: item.picture,
            lines: item.lines,
            mark: "",
            in_run_order: false,
            hit: None,
        };
        picture(pen, small, &blank, "", "", TextRole::Small, lang);
        let add = middle(
            row.take_right(m.px(size::CONTROL_SM)),
            m.px(size::CONTROL_SM),
        );
        if on {
            pen.icon_button(add, Icon::Plus, false);
        }
        let text = middle(row.rest, m.px(TILE_TEXT_H));
        let (name, under) = two_lines(text);
        pen.strong(
            name,
            word(lang, item.name),
            TextRole::Body,
            theme.text.primary,
        );
        if item.in_run_order {
            about(pen, under, item, lang);
        } else {
            let [a, b] = item.lines.map(|line| word(lang, line));
            let line = format!("{} · {a} / {b}", item.author);
            pen.text(under, &line, TextRole::Small, theme.text.muted);
        }
    }
}

/// Nothing has the word: offer to make it.
fn nothing(pen: &mut Pen<'_>, area: Rect, typed: &str, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let mut rest = area;
    rest.min.y += m.space(space::XXL);
    let line = cut(&mut rest, m.px(size::CONTROL_SM), m.space(space::LG));
    let text = if lang == "en" {
        format!("Nothing has “{typed}”")
    } else {
        format!("Nada com “{typed}”")
    };
    pen.strong(line, &text, TextRole::Title, theme.text.primary);
    let labels = if lang == "en" {
        [
            format!("Create the lyrics “{typed}”"),
            format!("Create the background “{typed}”"),
        ]
    } else {
        [
            format!("Criar a letra “{typed}”"),
            format!("Criar o fundo “{typed}”"),
        ]
    };
    for (label, icon) in labels.iter().zip([Icon::MusicNote, Icon::Waves]) {
        let mut at = cut(&mut rest, m.px(size::CONTROL), m.space(space::MD));
        at.set_width(m.px(NOTHING_W));
        pen.button(at, label, Variant::Secondary, Some(icon));
    }
}

const NOTHING_W: f32 = 240.0;

fn create_menu(pen: &mut Pen<'_>, from: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let entries = [
        (
            Icon::MusicNote,
            ("Letra", "Lyrics"),
            ("Escreva ou cole", "Write or paste"),
        ),
        (
            Icon::Waves,
            ("Fundo animado", "Moving background"),
            (
                "Escolha o movimento e as cores",
                "Choose the movement and the colours",
            ),
        ),
        (
            Icon::Copy,
            ("Slides", "Slides"),
            ("Junte imagens em ordem", "Put images in order"),
        ),
        (
            Icon::Megaphone,
            ("Anúncio", "Notice"),
            ("Um texto por cima da tela", "Words over the screen"),
        ),
        (
            Icon::FolderOpen,
            ("Trazer do computador…", "Bring from the computer…"),
            ("Fotos, vídeos e letras", "Photos, videos and lyrics"),
        ),
    ];
    let pad = m.space(space::XS);
    let height = m.px(MENU_ITEM_H) * entries.len() as f32 + pad * 2.0;
    let min = Pos2::new(
        from.right() - m.px(CREATE_MENU_W),
        from.bottom() + m.space(space::XS),
    );
    let at = Rect::from_min_size(min, Vec2::new(m.px(CREATE_MENU_W), height));
    pen.sheet(at, Elevation::Raised);
    let mut rest = at.shrink(pad);
    for (index, (icon, name, how)) in entries.into_iter().enumerate() {
        let line = cut(&mut rest, m.px(MENU_ITEM_H), 0.0);
        if index == 0 {
            pen.boxed(
                line,
                radius::MD,
                theme.surface.hover,
                0.0,
                Color32::TRANSPARENT,
            );
        }
        let mut row = Row::new(
            line.shrink2(Vec2::new(m.space(space::LG), 0.0)),
            m.space(space::LG),
        );
        let mark = row.take(m.px(size::ICON));
        pen.icon(mark, icon, theme.text.soft);
        let (top, under) = two_lines(middle(row.rest, m.px(TILE_TEXT_H)));
        pen.strong(top, word(lang, name), TextRole::Body, theme.text.primary);
        pen.text(under, word(lang, how), TextRole::Small, theme.text.muted);
    }
}

/// The order, and the two things that narrow the wall: a collection and a colour.
fn order_menu(pen: &mut Pen<'_>, from: Rect, lang: &str) {
    let theme = pen.theme();
    let ink = theme.text.primary;
    let muted = theme.text.muted;
    let entries = [
        Some((say(lang, "Ordem", "Order"), muted)),
        Some((say(lang, "✓  Usados há pouco", "✓  Last used"), ink)),
        Some((say(lang, "     Por nome", "     By name"), ink)),
        None,
        Some((say(lang, "Mostrar só", "Show only"), muted)),
        Some((say(lang, "     Uma coleção…", "     One collection…"), ink)),
        Some((say(lang, "     Uma cor…", "     One colour…"), ink)),
    ];
    let min = Pos2::new(
        from.right() - pen.m.px(ORDER_MENU_W),
        from.bottom() + pen.m.space(space::XS),
    );
    let _ = pen.menu(min, ORDER_MENU_W, &entries);
}

fn target_menu(pen: &mut Pen<'_>, from: Rect, lang: &str) {
    let ink = pen.theme().text.primary;
    let entries = [
        Some((say(lang, "     Abertura", "     Opening"), ink)),
        Some((say(lang, "✓  Louvor", "✓  Worship"), ink)),
        Some((say(lang, "     Palavra", "     Message"), ink)),
        Some((say(lang, "     Avisos", "     Notices"), ink)),
        None,
        Some((
            say(lang, "     Fim do roteiro", "     End of the run order"),
            ink,
        )),
    ];
    let m = pen.m;
    let min = Pos2::new(
        from.right() - m.px(TARGET_MENU_W),
        from.top() - m.px(TARGET_MENU_H),
    );
    let _ = pen.menu(min, TARGET_MENU_W, &entries);
}

const TARGET_MENU_W: f32 = 200.0;
/// Five rows, a line between them, and the gap to the button.
const TARGET_MENU_H: f32 = 160.0;

fn notice(pen: &mut Pen<'_>, area: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let size_ = Vec2::new(m.px(NOTICE_W).min(area.width()), m.px(size::ROW));
    let at = Rect::from_min_size(Pos2::new(area.left(), area.bottom() - size_.y), size_);
    pen.sheet(at, Elevation::Raised);
    let mut row = Row::new(
        middle(
            at.shrink2(Vec2::new(m.space(space::SM), 0.0)),
            m.px(size::CONTROL_SM),
        ),
        m.space(space::SM),
    );
    let undo = row.take_right(m.px(UNDO_W));
    pen.button(
        undo,
        say(lang, "Desfazer", "Undo"),
        Variant::Secondary,
        None,
    );
    let mark = row.take(m.px(size::CONTROL_SM));
    pen.icon(mark, Icon::CheckCircle, theme.text.soft);
    let text = say(
        lang,
        "Imagem criada na Biblioteca",
        "Image added to the library",
    );
    pen.text(row.rest, text, TextRole::Body, theme.text.primary);
}

const UNDO_W: f32 = 88.0;
