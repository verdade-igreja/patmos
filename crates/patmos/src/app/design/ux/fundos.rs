//! Draft for tickets 89 and 35: Fundos with the search first, then filters, and a sort.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use patmos_kit::{Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::super::plugins::rgb;
use super::pen::{Bar, DESIGN, Pen, Row, bottom_bar, middle, say, window};
use super::service::{live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fundos",
    states: &[
        "all",
        "typed",
        "images",
        "made",
        "by-colour",
        "sort",
        "more",
    ],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
const STRIP_H: f32 = 196.0;
const BAR_H: f32 = 40.0;
/// From this width of the strip on, the colour, the sort and the rows are in the header.
const WIDE: f32 = 1300.0;
const SEARCH_W: f32 = 296.0;
const FILTER_W: f32 = 80.0;
const COLLECTION_W: f32 = 112.0;
const SMALL_W: f32 = 80.0;
const GOES_W: f32 = 232.0;
const NEW_W: f32 = 128.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Image,
    Video,
    Made,
}

pub(super) struct Tile {
    pub pt: &'static str,
    pub en: &'static str,
    pub kind: Kind,
    /// Around the wheel, then the greys: the order of "Cor".
    pub colour: (u8, [u8; 3]),
}

const fn tile(pt: &'static str, en: &'static str, kind: Kind, order: u8, rgb: [u8; 3]) -> Tile {
    Tile {
        pt,
        en,
        kind,
        colour: (order, rgb),
    }
}

/// By name in Portuguese.
pub(super) const TILES: [Tile; 12] = [
    tile("Aurora", "Aurora", Kind::Made, 5, [36, 110, 104]),
    tile("Céu azul", "Blue sky", Kind::Image, 6, [70, 128, 190]),
    tile("Chamas", "Flames", Kind::Video, 1, [178, 74, 32]),
    tile("Cruz", "Cross", Kind::Image, 9, [66, 66, 70]),
    tile("Estrelas", "Stars", Kind::Video, 7, [32, 38, 92]),
    tile(
        "Montanha azul",
        "Blue mountain",
        Kind::Image,
        6,
        [44, 82, 128],
    ),
    tile("Névoa", "Mist", Kind::Made, 8, [168, 172, 178]),
    tile("Ondas azuis", "Blue waves", Kind::Made, 6, [24, 88, 152]),
    tile(
        "Raios de luz",
        "Rays of light",
        Kind::Made,
        2,
        [196, 148, 52],
    ),
    tile("Rio", "River", Kind::Video, 4, [52, 112, 72]),
    tile("Trigo", "Wheat", Kind::Image, 2, [178, 142, 74]),
    tile("Uvas", "Grapes", Kind::Image, 8, [92, 48, 110]),
];

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let song = lyrics(lang);
    let strip = m.px(STRIP_H);
    let mut centre = parts.centre;
    let mut right = parts.right;
    centre.max.y -= strip;
    right.max.y -= strip;
    song_centre(&mut pen, centre, &song, LIVE, Some(LIVE + 1), false, lang);
    live_rows(&mut pen, right, &song, LIVE, Some(LIVE + 1), lang);
    bottom_bar(&mut pen, &parts, lang, Bar::at(parts.left.right()));

    let rect = Rect::from_min_max(
        centre.left_bottom(),
        Pos2::new(parts.window.right(), parts.bottom.top()),
    );
    pen.fill(rect, theme.surface.panel);
    pen.hline(rect, rect.top());
    let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(BAR_H)));
    let wide = rect.width() / m.scale >= WIDE;
    let menu_at = header(&mut pen, bar, state, wide, lang);

    let mut shown: Vec<&Tile> = TILES
        .iter()
        .filter(|tile| match state {
            "images" => tile.kind == Kind::Image,
            "made" => tile.kind == Kind::Made,
            "typed" => tile.pt.to_lowercase().contains("azu"),
            _ => true,
        })
        .collect();
    if state == "by-colour" {
        shown.sort_by_key(|tile| tile.colour.0);
    }
    let area = Rect::from_min_max(bar.left_bottom(), rect.max);
    tiles(&mut pen, area, &shown, lang);
    if state == "sort" || state == "more" && !wide {
        open_menu(&mut pen, menu_at, state == "sort", lang);
    }
}

/// Returns the control its menu opens from: the sort, or "⋯" in a narrow window.
fn header(pen: &mut Pen<'_>, bar: Rect, state: &str, wide: bool, lang: &str) -> Rect {
    let m = pen.m;
    let theme = pen.theme();
    let inner = bar.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), m.space(space::SM));
    let caret = row.take(m.px(size::ICON));
    pen.icon(caret, Icon::CaretDown, theme.text.soft);
    let title = row.take(m.px(if lang == "en" { 104.0 } else { 64.0 }));
    let name = say(lang, "Fundos", "Backgrounds");
    if wide {
        pen.strong(title, name, TextRole::Body, theme.text.primary);
    } else {
        // As today: where a click goes, under the name.
        let (top, under) = title.split_top_bottom_at_fraction(0.56);
        pen.strong(top, name, TextRole::Body, theme.text.primary);
        let goes = say(lang, "do roteiro", "run order");
        pen.text(under, goes, TextRole::Caption, theme.text.soft);
    }
    let search_w = if wide { SEARCH_W } else { 192.0 };
    let search = row.take(m.px(search_w));
    let typed = if state == "typed" {
        say(lang, "azu", "blu")
    } else {
        ""
    };
    let hint = say(lang, "Buscar em todos os fundos", "Search all backgrounds");
    pen.field(search, typed, hint, state == "typed");
    for (key, pt, en) in [
        ("images", "Imagens", "Images"),
        ("videos", "Vídeos", "Videos"),
        ("made", "Criados", "Made here"),
    ] {
        let at = row.take(m.px(FILTER_W));
        toggle(pen, at, say(lang, pt, en), state == key);
    }
    let at = row.take(m.px(COLLECTION_W));
    select(pen, at, say(lang, "Coleção", "Collection"), None);

    // From the right: expand, "Novo fundo", what is left.
    let expand = row.take_right(m.px(size::CONTROL_SM));
    pen.icon_button(expand, Icon::ArrowsOut, false);
    let more = if wide {
        let rows = row.take_right(m.px(SMALL_W));
        select(pen, rows, say(lang, "1 linha", "1 row"), None);
        rows
    } else {
        let more = row.take_right(m.px(size::CONTROL_SM));
        pen.icon_button(more, Icon::Dots, state == "more");
        more
    };
    let new = row.take_right(m.px(NEW_W));
    let word = say(lang, "Novo fundo", "New");
    pen.button(new, word, Variant::Default, Some(Icon::Plus));
    if wide {
        let colour = row.take(m.px(SMALL_W));
        select(pen, colour, say(lang, "Cor", "Colour"), None);
    }
    let sort = row.take(m.px(SMALL_W + 24.0));
    let by = if state == "by-colour" {
        say(lang, "Por cor", "By colour")
    } else {
        say(lang, "Por nome", "By name")
    };
    select(pen, sort, by, None);
    if !wide {
        return if state == "more" { more } else { sort };
    }
    let goes = row.take(m.px(GOES_W).min(row.rest.width()));
    pen.boxed(
        goes,
        radius::MD,
        theme.surface.card,
        1.0,
        theme.border.subtle,
    );
    let text = say(
        lang,
        "Fundo de todo o roteiro",
        "Background of the whole run order",
    );
    let inside = goes.shrink2(Vec2::new(m.space(space::MD), 0.0));
    pen.text(inside, text, TextRole::Small, theme.text.soft);
    sort
}

/// A filter: on, it has the soft blue of what is chosen.
fn toggle(pen: &Pen<'_>, rect: Rect, label: &str, on: bool) {
    let theme = pen.theme();
    let (fill, border, ink) = if on {
        (theme.accent.bg, theme.accent.base, theme.text.primary)
    } else {
        (theme.surface.control, theme.border.control, theme.text.soft)
    };
    pen.boxed(rect, radius::MD, fill, 1.0, border);
    pen.centred(rect, label, TextRole::Small, ink);
}

/// A button that opens a list.
fn select(pen: &Pen<'_>, rect: Rect, label: &str, dot: Option<Color32>) {
    let theme = pen.theme();
    let m = pen.m;
    let fill = theme.surface.control;
    pen.boxed(rect, radius::MD, fill, 1.0, theme.border.control);
    let mut row = Row::new(
        rect.shrink2(Vec2::new(m.space(space::SM), 0.0)),
        m.space(space::XS),
    );
    let caret = row.take_right(m.px(size::ICON_SM));
    pen.icon(caret, Icon::CaretDown, theme.text.soft);
    let ink = dot.unwrap_or(theme.text.primary);
    pen.text(row.rest, label, TextRole::Small, ink);
}

fn tiles(pen: &mut Pen<'_>, rect: Rect, shown: &[&Tile], lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let area = rect.shrink2(Vec2::new(m.space(space::LG), m.space(space::MD)));
    let mut row = Row::new(area, m.space(space::MD));
    for (index, tile) in shown.iter().enumerate() {
        let mut at = row.take((area.height() - m.px(size::CAPTION_H)) * 16.0 / 9.0);
        if at.right() > area.right() {
            break;
        }
        let caption = Rect::from_min_max(
            Pos2::new(at.left(), at.bottom() - m.px(size::CAPTION_H)),
            at.max,
        );
        at.max.y = caption.top();
        let live = tile.pt == "Céu azul";
        let (line, border, ink) = if live {
            (2.0, theme.emphasis, theme.emphasis)
        } else {
            (1.0, theme.border.control, theme.text.soft)
        };
        pen.boxed(at, radius::MD, rgb(tile.colour.1), line, border);
        // A video says so on its corner, as today.
        let mark = match tile.kind {
            Kind::Video => Some(Icon::Play),
            Kind::Image | Kind::Made => None,
        };
        let side = m.px(size::CAPTION_H);
        let inset = m.space(space::XS);
        if let Some(mark) = mark {
            let chip = Rect::from_min_size(at.min + Vec2::splat(inset), Vec2::splat(side));
            pen.boxed(
                chip,
                radius::SM,
                theme.surface.scrim,
                0.0,
                theme.surface.scrim,
            );
            pen.icon(chip.shrink(m.space(space::XXS)), mark, theme.text.primary);
        }
        // The pointer is on the third: its "⋯".
        if index == 2 {
            let dots = Rect::from_min_size(
                Pos2::new(at.right() - inset - side, at.top() + inset),
                Vec2::splat(side),
            );
            pen.boxed(
                dots,
                radius::SM,
                theme.surface.scrim,
                0.0,
                theme.surface.scrim,
            );
            pen.icon(
                dots.shrink(m.space(space::XXS)),
                Icon::Dots,
                theme.text.primary,
            );
        }
        let name = say(lang, tile.pt, tile.en);
        pen.text(caption, name, TextRole::Small, ink);
    }
}

fn open_menu(pen: &mut Pen<'_>, from: Rect, sort: bool, lang: &str) {
    let theme = pen.theme();
    let ink = theme.text.primary;
    let name = say(lang, "✓  Por nome", "✓  By name");
    let colour = say(lang, "     Por cor", "     By colour");
    if sort {
        let entries = [Some((name, ink)), Some((colour, ink))];
        let min = Pos2::new(from.left(), from.top() - pen.m.px(72.0));
        let _ = pen.menu(min, 160.0, &entries);
        return;
    }
    let entries = [
        Some((say(lang, "Só de uma cor…", "Only one colour…"), ink)),
        Some((say(lang, "Linhas…", "Rows…"), ink)),
    ];
    let min = Pos2::new(from.right() - pen.m.px(200.0), from.top() - pen.m.px(72.0));
    let _ = pen.menu(min, 200.0, &entries);
}
