//! Larger pieces the wireframe screens share: tabs, chips, a footer bar, sliders, thumbnails.

use eframe::egui::{Align2, CornerRadius, Pos2, Rect, Stroke};
use patmos_kit::{TextRole, radius};

use super::kit::{Look, Mark, Wf, r};

/// Underlined tabs on one line, with a rule under all of them. Returns the rule's y.
pub(super) fn tabs(wf: &Wf<'_>, x: f32, y: f32, right: f32, labels: &[&str], chosen: usize) -> f32 {
    let h = 40.0;
    let mut tx = x;
    for (i, label) in labels.iter().enumerate() {
        let on = i == chosen;
        let font = if on {
            wf.strong(TextRole::Title)
        } else {
            wf.font(TextRole::Title)
        };
        let w = wf
            .ui
            .painter()
            .layout_no_wrap((*label).to_owned(), font.clone(), wf.t.text.primary)
            .size()
            .x
            + 28.0;
        let rect = r(tx, y, w, h);
        wf.text_in(
            rect,
            label,
            font,
            if on {
                wf.t.text.primary
            } else {
                wf.t.text.soft
            },
            Align2::CENTER_CENTER,
        );
        if on {
            wf.fill(r(tx + 8.0, y + h - 3.0, w - 16.0, 3.0), wf.t.accent.base);
        }
        tx += w + 4.0;
    }
    wf.hline(x, right, y + h);
    y + h
}

/// A pill chip. `on` is the chosen one. Returns its rect.
pub(super) fn chip(wf: &Wf<'_>, pos: Pos2, label: &str, on: bool) -> Rect {
    let font = if on {
        wf.strong(TextRole::Body)
    } else {
        wf.font(TextRole::Body)
    };
    let w = wf
        .ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), wf.t.text.primary)
        .size()
        .x
        + 24.0;
    let rect = r(pos.x, pos.y, w, 28.0);
    let p = wf.ui.painter();
    if on {
        p.rect_filled(rect, CornerRadius::same(radius::FULL), wf.t.accent.bg);
        wf.outline(rect, wf.t.accent.base, 1.0, radius::FULL);
    } else {
        p.rect_filled(rect, CornerRadius::same(radius::FULL), wf.t.surface.control);
        wf.outline(rect, wf.t.border.control, 1.0, radius::FULL);
    }
    wf.text_in(rect, label, font, wf.t.text.primary, Align2::CENTER_CENTER);
    rect
}

/// A search field with its glyph.
pub(super) fn search(wf: &Wf<'_>, rect: Rect, placeholder: &str) {
    wf.field(rect, None, placeholder, true);
}

/// The action bar at the foot of a page. Returns the rect left above it.
pub(super) fn footer(wf: &Wf<'_>, body: Rect) -> (Rect, Rect) {
    let h = 56.0;
    let bar = Rect::from_min_max(Pos2::new(body.left(), body.bottom() - h), body.max);
    wf.fill(bar, wf.t.surface.panel);
    wf.hline(bar.left(), bar.right(), bar.top());
    let above = Rect::from_min_max(body.min, Pos2::new(body.right(), bar.top()));
    (above, bar)
}

/// A button with its keyboard key at the right, for the one main action of a page.
pub(super) fn action(wf: &Wf<'_>, rect: Rect, label: &str, key: &str) {
    wf.button(rect, "", Look::Primary);
    let font = wf.strong(TextRole::Body);
    let p = wf.ui.painter();
    let label_w = p
        .layout_no_wrap(label.to_owned(), font.clone(), wf.t.text.primary)
        .size()
        .x;
    let key_w = if key.is_empty() {
        0.0
    } else {
        p.layout_no_wrap(key.to_owned(), wf.strong(TextRole::Key), wf.t.text.primary)
            .size()
            .x
            + 12.0
    };
    // Label and key cap are centred together, so neither covers the other.
    let total = label_w + if key.is_empty() { 0.0 } else { key_w + 10.0 };
    let x = rect.center().x - total / 2.0;
    wf.text_in(
        r(x, rect.top(), label_w + 2.0, rect.height()),
        label,
        font,
        wf.t.accent.on,
        Align2::LEFT_CENTER,
    );
    if !key.is_empty() {
        let cap = r(x + label_w + 10.0, rect.center().y - 9.0, key_w, 18.0);
        p.rect_filled(cap, CornerRadius::same(radius::SM), wf.t.surface.keycap);
        wf.text_in(
            cap,
            key,
            wf.strong(TextRole::Key),
            wf.t.text.primary,
            Align2::CENTER_CENTER,
        );
    }
}

/// A slider: label left, track, value box right.
pub(super) fn slider(wf: &Wf<'_>, rect: Rect, label: &str, frac: f32, value: &str) {
    let label_w = 132.0;
    let value_w = 76.0;
    wf.text_in(
        r(rect.left(), rect.top(), label_w, rect.height()),
        label,
        wf.font(TextRole::Body),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    let track = r(
        rect.left() + label_w,
        rect.center().y - 2.0,
        rect.width() - label_w - value_w - 12.0,
        4.0,
    );
    let p = wf.ui.painter();
    p.rect_filled(
        track,
        CornerRadius::same(radius::FULL),
        wf.t.surface.control,
    );
    let filled = r(track.left(), track.top(), track.width() * frac, 4.0);
    p.rect_filled(filled, CornerRadius::same(radius::FULL), wf.t.accent.base);
    p.circle_filled(
        Pos2::new(filled.right(), track.center().y),
        7.0,
        wf.t.text.primary,
    );
    let vbox = r(
        rect.right() - value_w,
        rect.center().y - 14.0,
        value_w,
        28.0,
    );
    wf.field(vbox, None, value, false);
}

/// A collapsed inspector group: its name, a one-line summary and a chevron.
pub(super) fn group_closed(wf: &Wf<'_>, rect: Rect, name: &str, summary: &str) {
    wf.hline(rect.left(), rect.right(), rect.top());
    wf.text_in(
        r(rect.left(), rect.top(), 160.0, rect.height()),
        name,
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    wf.text_in(
        r(
            rect.left() + 150.0,
            rect.top(),
            rect.width() - 180.0,
            rect.height(),
        ),
        summary,
        wf.font(TextRole::Small),
        wf.t.text.muted,
        Align2::RIGHT_CENTER,
    );
    wf.text_in(
        r(rect.right() - 20.0, rect.top(), 20.0, rect.height()),
        "›",
        wf.strong(TextRole::Title),
        wf.t.text.soft,
        Align2::CENTER_CENTER,
    );
}

/// An open inspector group's head: name and a turned chevron. Returns the y under it.
pub(super) fn group_open(wf: &Wf<'_>, x: f32, y: f32, w: f32, name: &str) -> f32 {
    wf.hline(x, x + w, y);
    wf.text_in(
        r(x, y, 160.0, 44.0),
        name,
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::LEFT_CENTER,
    );
    wf.text_in(
        r(x + w - 20.0, y, 20.0, 44.0),
        "⌄",
        wf.strong(TextRole::Title),
        wf.t.text.soft,
        Align2::CENTER_CENTER,
    );
    y + 44.0
}

/// A 16:9 slide thumbnail with its number and section over it.
pub(super) fn thumb(wf: &Wf<'_>, rect: Rect, label: &str, lines: &[&str], mark: Mark) {
    let pic = r(
        rect.left(),
        rect.top() + 18.0,
        rect.width(),
        rect.height() - 18.0,
    );
    wf.text(
        rect.left_top(),
        label,
        wf.strong(TextRole::Small),
        wf.t.text.soft,
    );
    wf.slide(pic, lines, TextRole::Small);
    match mark {
        Mark::Rest => wf.outline(pic, wf.t.border.subtle, 1.0, radius::SM),
        Mark::Selected => wf.outline(pic.expand(2.0), wf.t.accent.base, 2.0, radius::MD),
        Mark::Live => wf.outline(pic.expand(2.0), wf.t.emphasis, 2.0, radius::MD),
    }
}

/// A two-line list row: title over a detail, with an optional badge on the right.
pub(super) fn row2(wf: &Wf<'_>, rect: Rect, title: &str, detail: &str, right: &str, mark: Mark) {
    wf.row(rect, None, "", "", mark);
    wf.text(
        Pos2::new(rect.left() + 14.0, rect.top() + 9.0),
        title,
        wf.strong(TextRole::Body),
        wf.t.text.primary,
    );
    wf.text(
        Pos2::new(rect.left() + 14.0, rect.top() + 29.0),
        detail,
        wf.font(TextRole::Small),
        wf.t.text.soft,
    );
    if !right.is_empty() {
        wf.text_in(
            r(rect.right() - 160.0, rect.top(), 146.0, rect.height()),
            right,
            wf.font(TextRole::Small),
            wf.t.text.muted,
            Align2::RIGHT_CENTER,
        );
    }
}

/// A small drawing of a screen: a monitor with its name and size under it.
pub(super) fn monitor(wf: &Wf<'_>, rect: Rect, name: &str, size: &str, chosen: bool) {
    let screen = r(
        rect.left(),
        rect.top(),
        rect.width(),
        rect.width() * 9.0 / 16.0,
    );
    let p = wf.ui.painter();
    p.rect_filled(screen, CornerRadius::same(radius::MD), wf.t.surface.keycap);
    let stand = r(screen.center().x - 20.0, screen.bottom(), 40.0, 10.0);
    p.rect_filled(stand, CornerRadius::ZERO, wf.t.surface.control);
    if chosen {
        p.rect_stroke(
            screen.expand(3.0),
            CornerRadius::same(radius::LG),
            Stroke::new(2.0, wf.t.accent.base),
            eframe::egui::StrokeKind::Outside,
        );
    } else {
        wf.outline(screen, wf.t.border.control, 1.0, radius::MD);
    }
    wf.text_in(
        r(rect.left(), stand.bottom() + 8.0, rect.width(), 20.0),
        name,
        wf.strong(TextRole::Body),
        wf.t.text.primary,
        Align2::CENTER_TOP,
    );
    wf.text_in(
        r(rect.left(), stand.bottom() + 28.0, rect.width(), 18.0),
        size,
        wf.font(TextRole::Small),
        wf.t.text.muted,
        Align2::CENTER_TOP,
    );
}
