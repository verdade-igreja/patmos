//! Draft for ticket 20: a song with its own background.

use eframe::egui::{self, Pos2, Rect, Vec2};
use patmos_kit::{Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, Pen, Row, bottom_bar, middle, say, window};
use super::service::{live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-background",
    states: &["run-order", "tile-menu", "choosing", "own"],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
const STRIP_H: f32 = 196.0;
const BAR_H: f32 = 40.0;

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
    let choosing = state == "choosing";
    let own = state == "own";
    pen.fill(rect, theme.surface.panel);
    pen.hline(rect, rect.top());
    let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(BAR_H)));
    let inner = bar.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), m.space(space::MD));
    let caret = row.take(m.px(size::ICON));
    pen.icon(caret, Icon::CaretDown, theme.text.soft);
    let title = row.take(m.px(say(lang, "72", "112").parse().unwrap_or_default()));
    let name = say(lang, "Fundos", "Backgrounds");
    pen.strong(title, name, TextRole::Body, theme.text.primary);

    // Where a click goes. The same place and size in every state.
    let goes = row.take(m.px(GOES_W));
    let (text, on) = if choosing {
        (
            say(
                lang,
                "Escolha o fundo só desta música",
                "Choose a background for this song only",
            ),
            true,
        )
    } else if own {
        (
            say(
                lang,
                "Fundo só de Grande é o Senhor",
                "Background of Great is the Lord only",
            ),
            false,
        )
    } else {
        (
            say(
                lang,
                "Fundo de todo o roteiro",
                "Background of the whole run order",
            ),
            false,
        )
    };
    let (fill, border, ink) = if on {
        (theme.accent.bg, theme.accent.base, theme.text.primary)
    } else {
        (theme.surface.card, theme.border.subtle, theme.text.soft)
    };
    pen.boxed(goes, radius::MD, fill, 1.0, border);
    let mut inside = Row::new(
        goes.shrink2(Vec2::new(m.space(space::MD), 0.0)),
        m.space(space::SM),
    );
    if choosing {
        let cap = inside.take_right(m.px(28.0));
        let _ = pen.cap(cap.left_center(), "Esc", theme.text.soft);
    }
    pen.text(inside.rest, text, TextRole::Small, ink);
    if own {
        let at = row.take(m.px(180.0));
        let back = say(lang, "Usar o do roteiro", "Use the run order's");
        pen.button(at, back, Variant::Ghost, Some(Icon::Undo));
    }
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::ArrowsOut, false);

    let chosen = usize::from(own) * 3;
    let tile = tiles(
        &mut pen,
        Rect::from_min_max(bar.left_bottom(), rect.max),
        chosen,
        own,
        lang,
    );
    if state == "tile-menu" {
        let ink = theme.text.primary;
        let only = say(
            lang,
            "Usar só em Grande é o Senhor",
            "Use only in Great is the Lord",
        );
        let entries = [
            Some((
                say(lang, "Usar em todo o roteiro", "Use in the whole run order"),
                ink,
            )),
            Some((only, ink)),
            None,
            Some((say(lang, "Renomear…", "Rename…"), ink)),
            Some((say(lang, "Excluir…", "Delete…"), theme.tones.danger.fill)),
        ];
        let min = Pos2::new(tile.left() + m.space(space::LG), tile.top() - m.px(76.0));
        let _ = pen.menu(min, 248.0, &entries);
    }
}

const GOES_W: f32 = 272.0;

/// One row of pictures. Returns the fourth, the one a menu is opened on.
fn tiles(pen: &mut Pen<'_>, rect: Rect, chosen: usize, own: bool, lang: &str) -> Rect {
    let theme = pen.theme();
    let m = pen.m;
    let names = if lang == "en" {
        [
            "Cross", "Sky", "Hills", "Wheat", "River", "Stars", "Candles", "Sea",
        ]
    } else {
        [
            "Cruz", "Céu", "Montes", "Trigo", "Rio", "Estrelas", "Velas", "Mar",
        ]
    };
    let area = rect.shrink2(Vec2::new(m.space(space::LG), m.space(space::MD)));
    let mut row = Row::new(area, m.space(space::MD));
    let mut fourth = Rect::NOTHING;
    for (index, name) in names.iter().enumerate() {
        let mut at = row.take((area.height() - m.px(size::CAPTION_H)) * 16.0 / 9.0);
        if at.right() > area.right() {
            break;
        }
        let caption = Rect::from_min_max(
            Pos2::new(at.left(), at.bottom() - m.px(size::CAPTION_H)),
            at.max,
        );
        at.max.y = caption.top();
        let on = index == chosen;
        let (line, border, ink) = if on {
            (2.0, theme.emphasis, theme.emphasis)
        } else {
            (1.0, theme.border.control, theme.text.soft)
        };
        pen.boxed(at, radius::MD, theme.surface.control, line, border);
        // The run order's own stays marked while a song shows another.
        if own && index == 0 {
            let corner = at.right_top() + Vec2::new(-m.space(space::XS), m.space(space::XS));
            let word = say(lang, "Do roteiro", "Run order");
            let _ = pen.tag(corner, word, theme.text.soft, theme.border.control);
        }
        pen.text(caption, name, TextRole::Small, ink);
        if index == 3 {
            fourth = at;
        }
    }
    fourth
}
