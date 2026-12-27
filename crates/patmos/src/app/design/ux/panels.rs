//! Draft for tickets 83 and 84: the side panels minimized, and Programa in its three places.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use patmos_kit::{Elevation, Icon, TextRole, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, FRAMES, HEAD_H, Parts, Pen, Row, bottom_bar, middle, say, window};
use super::service::{FOLDED_H, fundos, live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-panels",
    states: &[
        "open",
        "place-menu",
        "right-min",
        "left-min",
        "both-min",
        "under-roteiro",
        "off-air",
    ],
    frames: FRAMES,
    draw,
};

/// A minimized panel.
const EDGE_W: f32 = 36.0;
const MINI_W: f32 = 320.0;
const MINI_HEAD_H: f32 = 32.0;
const LIVE: usize = 2;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let on_air = state != "off-air";
    let (parts, m) = window(ui, lang, on_air);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let left_min = matches!(state, "left-min" | "both-min" | "off-air");
    let right_min = matches!(state, "right-min" | "both-min" | "off-air");
    let under = state == "under-roteiro";
    let edge = m.px(EDGE_W);
    let mut left = parts.left;
    let mut right = parts.right;
    if left_min {
        left.max.x = left.left() + edge;
    }
    if right_min {
        right.min.x = right.right() - edge;
    }
    let strip = m.px(FOLDED_H);
    let song = lyrics(lang);
    let mut centre = Rect::from_min_max(
        Pos2::new(left.right(), parts.centre.top()),
        Pos2::new(right.left(), parts.centre.bottom() - strip),
    );
    if on_air {
        song_centre(&mut pen, centre, &song, LIVE, Some(LIVE + 1), false, lang);
    } else {
        pen.fill(centre, theme.surface.bg);
        let text = say(lang, "Nada aberto", "Nothing open");
        pen.centred(centre, text, TextRole::Body, theme.text.muted);
    }
    let below = Rect::from_min_max(
        Pos2::new(left.right(), centre.bottom()),
        Pos2::new(parts.window.right(), parts.bottom.top()),
    );
    fundos(&mut pen, below, false, lang);
    if left_min {
        let name = say(lang, "Roteiro", "Run order");
        edge_bar(&mut pen, left, name, Icon::CaretRight, false);
        let count = Rect::from_min_max(
            Pos2::new(left.left(), left.bottom() - m.px(size::ROW)),
            left.max,
        );
        let mark = Rect::from_min_max(count.min, Pos2::new(count.right(), count.center().y));
        pen.icon(mark, Icon::ListChecks, theme.text.soft);
        let number = Rect::from_min_max(Pos2::new(count.left(), count.center().y), count.max);
        pen.centred(number, "3", TextRole::Small, theme.text.soft);
        pen.vline(left, left.right());
    } else {
        roteiro_head(&mut pen, left, lang);
    }
    if right_min {
        right.max.y -= strip;
        edge_bar(
            &mut pen,
            right,
            say(lang, "Programa", "Program"),
            Icon::CaretLeft,
            on_air,
        );
        pen.vline(right, right.left());
    } else {
        right.max.y -= strip;
        if under {
            next_only(&mut pen, right, &song, lang);
        } else {
            live_rows(&mut pen, right, &song, LIVE, Some(LIVE + 1), lang);
            programa_head(&mut pen, right, state == "place-menu", lang);
        }
    }
    if right_min && on_air || state == "off-air" {
        let width = m.px(MINI_W);
        let height = m.px(MINI_HEAD_H) + width * 9.0 / 16.0;
        centre.max -= Vec2::splat(m.space(space::LG));
        let at = Rect::from_min_max(centre.max - Vec2::new(width, height), centre.max);
        pen.sheet(at, Elevation::Raised);
        mini(&mut pen, at, true, on_air, &song.slides[LIVE].1, lang);
    }
    if under {
        let width = left.width() - m.space(space::MD) * 2.0;
        let height = m.px(MINI_HEAD_H) + width * 9.0 / 16.0 + m.space(space::MD);
        let slot = Rect::from_min_max(Pos2::new(left.left(), left.bottom() - height), left.max);
        pen.fill(slot, theme.surface.bg);
        pen.hline(slot, slot.top());
        let at = Rect::from_min_size(
            Pos2::new(slot.left() + m.space(space::MD), slot.top()),
            Vec2::new(width, height - m.space(space::MD)),
        );
        mini(&mut pen, at, false, true, &song.slides[LIVE].1, lang);
        pen.vline(left, left.right());
    }
    bottom(&mut pen, &parts, left, on_air, lang);
}

fn bottom(pen: &mut Pen<'_>, parts: &Parts, left: Rect, on_air: bool, lang: &str) {
    let bar = Bar {
        previous: on_air,
        next: on_air,
        ..Bar::at(left.right())
    };
    bottom_bar(pen, parts, lang, bar);
}

/// A minimized panel: a button to open it, its name upright, and an amber edge while on air.
fn edge_bar(pen: &mut Pen<'_>, rect: Rect, name: &str, icon: Icon, on_air: bool) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(rect, theme.surface.panel);
    let button = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + m.px(HEAD_H) * 0.5),
        Vec2::splat(m.px(size::CONTROL)),
    );
    pen.icon_button(button, icon, false);
    let galley = pen.ui.painter().layout_no_wrap(
        name.to_owned(),
        m.strong(TextRole::Body),
        Color32::PLACEHOLDER,
    );
    let at = Pos2::new(
        rect.center().x + galley.size().y * 0.5,
        rect.top() + m.px(HEAD_H) + m.space(space::MD),
    );
    let shape = egui::epaint::TextShape::new(at, galley, theme.text.soft)
        .with_angle(std::f32::consts::FRAC_PI_2);
    pen.ui.painter().add(shape);
    if on_air {
        let line = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        pen.fill(line, theme.emphasis);
    }
}

/// The run order's header, with the button that minimizes it at the end.
fn roteiro_head(pen: &mut Pen<'_>, left: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let head = Rect::from_min_size(left.min, Vec2::new(left.width() - 1.0, m.px(HEAD_H) - 1.0));
    pen.fill(head, theme.surface.bg);
    let inner = Rect::from_min_max(
        head.min + Vec2::new(m.space(space::LG), 0.0),
        head.max - Vec2::new(m.space(space::XS), 0.0),
    );
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), 0.0);
    for icon in [Icon::CaretLeft, Icon::Dots, Icon::LockOpen] {
        let at = row.take_right(m.px(size::CONTROL));
        pen.icon_button(at, icon, false);
    }
    let title = say(lang, "Culto de domingo", "Sunday service");
    pen.strong(row.rest, title, TextRole::Title, theme.text.primary);
}

/// Programa's header: where it goes, and the button that minimizes the column.
fn programa_head(pen: &mut Pen<'_>, right: Rect, menu: bool, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let head = Rect::from_min_size(right.min, Vec2::new(right.width(), m.px(size::CONTROL)));
    pen.fill(head, theme.surface.bg);
    let inner = Rect::from_min_max(
        head.min + Vec2::new(m.space(space::MD), 0.0),
        head.max - Vec2::new(m.space(space::XS), 0.0),
    );
    let mut row = Row::new(inner, 0.0);
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::CaretRight, false);
    let place = row.take_right(m.px(size::CONTROL));
    pen.icon_button(place, Icon::PictureInPicture, menu);
    let title = say(lang, "Programa", "Program");
    pen.strong(row.rest, title, TextRole::Body, theme.text.primary);
    if menu {
        places(pen, place, lang);
    }
}

fn places(pen: &mut Pen<'_>, button: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let rows = [
        say(lang, "Neste painel", "In this panel"),
        say(lang, "Janela flutuante", "Floating window"),
        say(lang, "Abaixo do roteiro", "Under the run order"),
    ];
    let row_h = m.px(size::CONTROL);
    let width = m.px(208.0);
    let at = Rect::from_min_size(
        Pos2::new(button.right() - width, button.bottom()),
        Vec2::new(width, row_h * 3.0 + m.space(space::XS) * 2.0),
    );
    pen.sheet(at, Elevation::Raised);
    for (index, word) in rows.iter().enumerate() {
        let row = Rect::from_min_size(
            at.min + Vec2::new(0.0, m.space(space::XS) + row_h * index as f32),
            Vec2::new(width, row_h),
        );
        let mut cut = Row::new(
            row.shrink2(Vec2::new(m.space(space::MD), 0.0)),
            m.space(space::SM),
        );
        let mark = cut.take(m.px(size::ICON));
        if index == 0 {
            pen.icon(mark, Icon::Check, theme.accent.light);
        }
        pen.text(cut.rest, word, TextRole::Body, theme.text.primary);
    }
}

/// Programa as a small window: the header it is dragged by, and the picture.
fn mini(pen: &mut Pen<'_>, rect: Rect, closes: bool, on_air: bool, lines: &[&str; 2], lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(MINI_HEAD_H)));
    let inner = head.shrink2(Vec2::new(
        if closes { m.space(space::MD) } else { 0.0 },
        0.0,
    ));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL_SM)), m.space(space::XS));
    if closes {
        let at = row.take_right(m.px(size::CONTROL_SM));
        pen.icon_button(at, Icon::Close, false);
    }
    let at = row.take_right(m.px(size::CONTROL_SM));
    pen.icon_button(at, Icon::PictureInPicture, false);
    let title = say(lang, "Programa", "Program");
    pen.strong(row.rest, title, TextRole::Small, theme.text.primary);
    let picture = Rect::from_min_max(Pos2::new(rect.left(), head.bottom()), rect.max);
    let (line, border) = if on_air {
        (2.0, theme.emphasis)
    } else {
        (1.0, theme.border.control)
    };
    pen.boxed(picture, radius::SM, Color32::BLACK, line, border);
    if on_air {
        let middle = middle(picture, m.px(size::ROW));
        for (index, text) in lines.iter().enumerate() {
            let at = Rect::from_min_size(
                middle.min + Vec2::new(0.0, index as f32 * m.px(size::ROW) * 0.5),
                Vec2::new(middle.width(), m.px(size::ROW) * 0.5),
            );
            pen.centred(at, text, TextRole::Title, theme.text.primary);
        }
    }
    if closes {
        // The corner it is resized by.
        let corner = picture.max - Vec2::splat(m.space(space::XS));
        for step in [space::SM, space::LG] {
            let far = m.space(step);
            pen.ui.painter().line_segment(
                [corner - Vec2::new(far, 0.0), corner - Vec2::new(0.0, far)],
                Stroke::new(1.0, theme.text.muted),
            );
        }
    }
}

/// The right column when Programa has moved out: the live rows take all of it.
fn next_only(pen: &mut Pen<'_>, right: Rect, song: &super::service::Lyrics, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(right, theme.surface.bg);
    let picture = (right.width() - m.space(space::MD)) * 9.0 / 16.0 + m.px(size::CONTROL_SM);
    let column = right.translate(Vec2::new(0.0, -picture));
    let clip = pen.ui.clip_rect();
    pen.ui.set_clip_rect(clip.intersect(right));
    let column = Rect::from_min_max(column.min, right.max);
    live_rows(pen, column, song, LIVE, Some(LIVE + 1), lang);
    pen.ui.set_clip_rect(clip);
    let head = Rect::from_min_size(
        right.min,
        Vec2::new(right.width() - m.space(space::XS), m.px(size::CONTROL)),
    );
    let mut row = Row::new(head, 0.0);
    let at = row.take_right(m.px(size::CONTROL));
    pen.icon_button(at, Icon::CaretRight, false);
}
