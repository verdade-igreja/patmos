//! Part 02 draft: the run order column drawn from a fixture, for the design screens
//! `run-order-a` and `run-order-b`. It paints one still frame and pushes no intents.
//!
//! What changes from today's column (`run_order.rs`):
//! - Live is amber: a 2 px `emphasis` outline and an amber tile. No badge, so the title keeps
//!   its width.
//! - Tiles are grey. The icon says the kind.
//! - The lock sits in the header, left of "⋯", and names the mode: open is Montar, locked is Rodar.
//! - One add pattern: an "Adicionar" row at the end of each section and of a free list.
//! - A running autoplay keeps its gear lit and an "Auto" mark at rest.
//! - A folded section that holds the live item shows an amber dot.
//! - An announcement row has no button: a click opens it, like every row.
//! - The section count is gone. The date and the count move to the "⋯" menu's header.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use patmos_kit::{Icon, IconButton, Metrics, Size, TextRole, ThemeExt, Variant, radius, space};

use super::RUN_KIND_W;
use super::run_order::{Kind, kind_icon};

pub(crate) const HEADER_H: f32 = 46.0;
pub(crate) const FOOTER_H: f32 = 30.0;
pub(crate) const ROW_H: f32 = 32.0;
pub(crate) const SECTION_H: f32 = 28.0;
pub(crate) const ADD_H: f32 = 26.0;
pub(crate) const GAP: f32 = 3.0;
pub(crate) const INDENT: f32 = 14.0;
pub(crate) const GRIP_W: f32 = 14.0;
pub(crate) const TILE: f32 = 22.0;
/// The grip: dot radius, and the spacing of its two columns and three lines.
pub(crate) const GRIP_DOT: f32 = 1.2;
pub(crate) const GRIP_DX: f32 = 2.5;
pub(crate) const GRIP_DY: f32 = 4.0;
/// Dash length of the add row.
pub(crate) const DASH: f32 = 3.0;
/// Room for "99/99" in the checklist bar.
pub(crate) const COUNT_W: f32 = 56.0;
/// The live row's outline, as wide as Programa's.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// The dot on a folded header that holds the live item.
pub(crate) const LIVE_DOT: f32 = 3.0;
pub(crate) const TRACK_W: f32 = 72.0;
pub(crate) const TRACK_H: f32 = 4.0;
pub(crate) const MENU_W: f32 = 232.0;
pub(crate) const MENU_ITEM_H: f32 = 28.0;
pub(crate) const MENU_HEAD_H: f32 = 44.0;

/// Where the row controls show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Controls {
    /// Locked: no grip, no row menu, no add rows.
    None,
    /// Every row shows its grip and its "⋯" (variant A, Montar).
    Always,
    /// Only the hovered row (variant B).
    Hover,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Line<'a> {
    Section {
        name: &'a str,
        folded: bool,
        /// The live item is in this section.
        holds_live: bool,
        /// `None` for the announcements, which have no autoplay. `Some(running)` otherwise.
        auto: Option<bool>,
    },
    Item {
        kind: Kind,
        title: &'a str,
        live: bool,
        selected: bool,
        hovered: bool,
    },
}

/// The words the draft paints. The tickets turn them into i18n keys.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Labels<'a> {
    pub add: &'a str,
    pub auto: &'a str,
    pub checklist: &'a str,
    pub lock: &'a str,
    pub unlock: &'a str,
    pub event: &'a str,
    pub row: &'a str,
    pub autoplay: &'a str,
    pub empty: &'a str,
}

/// The "⋯" menu, drawn open.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EventMenu<'a> {
    pub date: &'a str,
    pub count: &'a str,
    pub entries: &'a [&'a str],
    pub close: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Draft<'a> {
    pub heading: &'a str,
    pub lines: &'a [Line<'a>],
    pub locked: bool,
    pub controls: Controls,
    /// Done and total. `None` hides the footer, and the list takes its room.
    pub checks: Option<(usize, usize)>,
    pub menu: Option<EventMenu<'a>>,
    pub labels: Labels<'a>,
}

/// The three stacked regions. The footer is empty when the draft has no checklist.
pub(crate) fn parts(column: Rect, metrics: Metrics, footer: bool) -> (Rect, Rect, Option<Rect>) {
    let header = Rect::from_min_size(column.min, Vec2::new(column.width(), metrics.px(HEADER_H)));
    let footer_h = if footer { metrics.px(FOOTER_H) } else { 0.0 };
    let list = Rect::from_min_max(
        Pos2::new(column.left(), header.bottom()),
        Pos2::new(column.right(), column.bottom() - footer_h),
    );
    let footer = footer.then(|| {
        Rect::from_min_max(
            Pos2::new(column.left(), list.bottom()),
            column.right_bottom(),
        )
    });
    (header, list, footer)
}

pub(crate) fn show(ui: &mut egui::Ui, column: Rect, metrics: Metrics, draft: &Draft<'_>) {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(column, CornerRadius::ZERO, theme.surface.panel);
    let (header_rect, list, footer) = parts(column, metrics, draft.checks.is_some());
    let dots = header(ui, header_rect, metrics, draft);
    rows(ui, list, metrics, draft);
    if let (Some(footer), Some(checks)) = (footer, draft.checks) {
        checklist(ui, footer, metrics, draft.labels.checklist, checks);
    }
    if let Some(menu) = draft.menu {
        event_menu(ui, dots, metrics, &menu);
    }
}

/// The event name, the lock and "⋯". Returns the "⋯" rectangle.
fn header(ui: &mut egui::Ui, bar: Rect, metrics: Metrics, draft: &Draft<'_>) -> Rect {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(bar, CornerRadius::ZERO, theme.surface.bg);
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(bar.left(), bar.bottom() - 1.0),
            Vec2::new(bar.width(), 1.0),
        ),
        CornerRadius::ZERO,
        theme.border.subtle,
    );
    let side = metrics.px(patmos_kit::size::CONTROL);
    let pad = metrics.space(space::LG);
    let dots = Rect::from_min_size(
        Pos2::new(bar.right() - pad - side, bar.center().y - side * 0.5),
        Vec2::splat(side),
    );
    // The lock's slot is always there. Its icon and its lit face say the mode.
    let lock = dots.translate(Vec2::new(-(side + metrics.space(space::XXS)), 0.0));
    let title = Rect::from_min_max(
        Pos2::new(bar.left() + pad, bar.top()),
        Pos2::new(lock.left() - metrics.space(space::SM), bar.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        title,
        draft.heading,
        metrics.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let (icon, tip) = if draft.locked {
        (Icon::Lock, draft.labels.unlock)
    } else {
        (Icon::LockOpen, draft.labels.lock)
    };
    button(
        ui,
        metrics,
        lock,
        "lock",
        IconButton::new(icon, tip)
            .variant(Variant::Ghost)
            .on(draft.locked),
    );
    button(
        ui,
        metrics,
        dots,
        "dots",
        IconButton::new(Icon::Dots, draft.labels.event)
            .variant(Variant::Ghost)
            .on(draft.menu.is_some()),
    );
    dots
}

fn button(ui: &mut egui::Ui, metrics: Metrics, rect: Rect, id: &str, button: IconButton<'_>) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("run-draft", id, rect.min.x as i32, rect.min.y as i32))
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let _ = button.show(&mut child, metrics, id);
}

fn rows(ui: &mut egui::Ui, list: Rect, metrics: Metrics, draft: &Draft<'_>) {
    let pad = metrics.space(space::XS);
    let inner = list.shrink(pad);
    let gap = metrics.px(GAP);
    let indent = metrics.px(INDENT);
    let edit = draft.controls != Controls::None;
    let mut y = inner.top();
    let mut in_section = false;
    let mut section_open = true;
    let theme = ui.theme();

    if draft.lines.is_empty() {
        let hint = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), metrics.px(ROW_H)),
        );
        patmos_kit::paint_text(
            ui,
            hint.shrink2(Vec2::new(metrics.space(space::SM), 0.0)),
            draft.labels.empty,
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        y = hint.bottom() + gap;
    }

    for (index, line) in draft.lines.iter().enumerate() {
        match *line {
            Line::Section {
                name,
                folded,
                holds_live,
                auto,
            } => {
                let rect = Rect::from_min_size(
                    Pos2::new(inner.left(), y),
                    Vec2::new(inner.width(), metrics.px(SECTION_H)),
                );
                section(
                    ui, rect, metrics, draft, index, name, folded, holds_live, auto,
                );
                y = rect.bottom() + gap;
                in_section = true;
                section_open = !folded;
            }
            Line::Item {
                kind,
                title,
                live,
                selected,
                hovered,
            } => {
                if in_section && !section_open {
                    continue;
                }
                let left = inner.left() + if in_section { indent } else { 0.0 };
                let rect = Rect::from_min_max(
                    Pos2::new(left, y),
                    Pos2::new(inner.right(), y + metrics.px(ROW_H)),
                );
                let controls = match draft.controls {
                    Controls::None => false,
                    Controls::Always => true,
                    Controls::Hover => hovered,
                };
                item(
                    ui, rect, metrics, draft, index, kind, title, live, selected, hovered, controls,
                );
                y = rect.bottom() + gap;
            }
        }
        // The add row closes each open section, and the free list.
        let next_is_section = matches!(draft.lines.get(index + 1), Some(Line::Section { .. }));
        let last = index + 1 == draft.lines.len();
        if edit && section_open && (next_is_section || last) {
            let left = inner.left() + if in_section { indent } else { 0.0 };
            let rect = Rect::from_min_max(
                Pos2::new(left, y),
                Pos2::new(inner.right(), y + metrics.px(ADD_H)),
            );
            add_row(ui, rect, metrics, draft.labels.add);
            y = rect.bottom() + gap;
        }
    }
    if edit && draft.lines.is_empty() {
        let rect = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), metrics.px(ADD_H)),
        );
        add_row(ui, rect, metrics, draft.labels.add);
    }
}

#[allow(clippy::too_many_arguments)]
fn section(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    index: usize,
    name: &str,
    folded: bool,
    holds_live: bool,
    auto: Option<bool>,
) {
    let theme = ui.theme();
    let side = metrics.px(patmos_kit::size::CONTROL_SM).min(rect.height());
    let mut left = rect.left() + metrics.space(space::SM);
    if draft.controls == Controls::Always {
        grip(ui, rect, metrics);
        left =
            rect.left() + metrics.space(space::XS) + metrics.px(GRIP_W) + metrics.space(space::XXS);
    }
    let caret = Rect::from_min_size(
        Pos2::new(left, rect.center().y - side * 0.5),
        Vec2::splat(side),
    );
    patmos_kit::paint_icon(
        ui,
        caret,
        if folded {
            Icon::CaretRight
        } else {
            Icon::CaretDown
        },
        metrics,
        theme.text.soft,
    );
    let mut right = rect.right() - metrics.space(space::XXS);
    if let Some(running) = auto {
        let gear = Rect::from_min_size(
            Pos2::new(right - side, rect.center().y - side * 0.5),
            Vec2::splat(side),
        );
        button(
            ui,
            metrics,
            gear,
            &format!("gear-{index}"),
            IconButton::new(Icon::Gear, draft.labels.autoplay)
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .warm(running),
        );
        right = gear.left() - metrics.space(space::XS);
        // The mark keeps its slot whether or not it shows.
        let font = patmos_kit::semibold(metrics.px(TextRole::Small.size()));
        let slot_w = ui
            .painter()
            .layout_no_wrap(draft.labels.auto.to_owned(), font.clone(), theme.emphasis)
            .size()
            .x;
        let slot = Rect::from_min_max(
            Pos2::new(right - slot_w, rect.top()),
            Pos2::new(right, rect.bottom()),
        );
        if running {
            patmos_kit::paint_text(
                ui,
                slot,
                draft.labels.auto,
                font,
                theme.emphasis,
                Align2::RIGHT_CENTER,
            );
        }
        right = slot.left() - metrics.space(space::XS);
    }
    let dot_r = metrics.px(LIVE_DOT);
    let dot = Pos2::new(right - dot_r, rect.center().y);
    if folded && holds_live {
        ui.painter().circle_filled(dot, dot_r, theme.emphasis);
    }
    right = dot.x - dot_r - metrics.space(space::XS);
    let title = Rect::from_min_max(
        Pos2::new(caret.right() + metrics.space(space::XXS), rect.top()),
        Pos2::new(right.max(caret.right()), rect.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        title,
        &name.to_uppercase(),
        patmos_kit::semibold(metrics.px(TextRole::Small.size())),
        theme.text.step,
        Align2::LEFT_CENTER,
    );
}

#[allow(clippy::too_many_arguments)]
fn item(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    index: usize,
    kind: Kind,
    title: &str,
    live: bool,
    selected: bool,
    hovered: bool,
    controls: bool,
) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(radius::MD));
    if live {
        ui.painter().rect(
            rect,
            corner,
            theme.surface.card,
            Stroke::new(metrics.px(LIVE_STROKE), theme.emphasis),
            StrokeKind::Inside,
        );
    } else if selected {
        ui.painter().rect(
            rect,
            corner,
            theme.surface.card,
            Stroke::new(1.0, theme.accent.base),
            StrokeKind::Inside,
        );
    } else if hovered {
        ui.painter().rect_filled(rect, corner, theme.surface.hover);
    }
    let mut left = rect.left() + metrics.space(space::SM);
    if draft.controls != Controls::None {
        // The grip's slot is kept while the run order is open, so a hover moves nothing.
        if controls {
            grip(ui, rect, metrics);
        }
        left =
            rect.left() + metrics.space(space::XS) + metrics.px(GRIP_W) + metrics.space(space::XXS);
    }
    let side = metrics
        .px(TILE)
        .min(rect.height() - metrics.space(space::XS));
    let tile = Rect::from_min_size(
        Pos2::new(left, rect.center().y - side * 0.5),
        Vec2::splat(side),
    );
    let (well, ink) = if live {
        (theme.emphasis, theme.surface.bg)
    } else {
        (theme.surface.control, theme.text.soft)
    };
    ui.painter().rect_filled(tile, corner, well);
    kind_icon(
        ui.painter(),
        Rect::from_center_size(tile.center(), Vec2::splat(metrics.px(RUN_KIND_W))),
        kind,
        ink,
        metrics,
    );
    let mut right = rect.right() - metrics.space(space::SM);
    if draft.controls != Controls::None {
        let side = metrics.px(patmos_kit::size::CONTROL_SM).min(rect.height());
        let menu = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.space(space::XXS) - side,
                rect.center().y - side * 0.5,
            ),
            Vec2::splat(side),
        );
        if controls {
            button(
                ui,
                metrics,
                menu,
                &format!("row-{index}"),
                IconButton::new(Icon::Dots, draft.labels.row)
                    .variant(Variant::Ghost)
                    .size(Size::Sm),
            );
        }
        right = menu.left() - metrics.space(space::XS);
    }
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(tile.right() + metrics.space(space::SM), rect.top()),
            Pos2::new(right, rect.bottom()),
        ),
        title,
        metrics.font(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
}

/// Six dots in the grip's slot: the row can be dragged.
fn grip(ui: &egui::Ui, row: Rect, metrics: Metrics) {
    let slot = Rect::from_min_size(
        Pos2::new(row.left() + metrics.space(space::XS), row.top()),
        Vec2::new(metrics.px(GRIP_W), row.height()),
    );
    let r = metrics.px(GRIP_DOT);
    let dx = metrics.px(GRIP_DX);
    let dy = metrics.px(GRIP_DY);
    for col in [-1.0, 1.0] {
        for line in [-1.0, 0.0, 1.0] {
            ui.painter().circle_filled(
                slot.center() + Vec2::new(col * dx, line * dy),
                r,
                ui.theme().text.step,
            );
        }
    }
}

/// The one way to add: a dashed row with a plus. It opens the same menu (Música, Mídia, Slide).
fn add_row(ui: &egui::Ui, rect: Rect, metrics: Metrics, label: &str) {
    let theme = ui.theme();
    let stroke = Stroke::new(1.0, theme.border.control);
    for edge in [
        [rect.left_top(), rect.right_top()],
        [rect.right_top(), rect.right_bottom()],
        [rect.right_bottom(), rect.left_bottom()],
        [rect.left_bottom(), rect.left_top()],
    ] {
        ui.painter().extend(Shape::dashed_line(
            &edge,
            stroke,
            metrics.px(DASH),
            metrics.space(space::XXS),
        ));
    }
    let icon = Rect::from_min_size(
        Pos2::new(rect.left() + metrics.space(space::SM), rect.top()),
        Vec2::new(metrics.px(TILE), rect.height()),
    );
    patmos_kit::paint_icon(ui, icon, Icon::Plus, metrics, theme.text.soft);
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(icon.right() + metrics.space(space::SM), rect.top()),
            rect.right_bottom(),
        ),
        label,
        patmos_kit::semibold(metrics.px(TextRole::Small.size())),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
}

/// The checklist bar: neutral while open items remain, green with a check when all are done.
fn checklist(
    ui: &egui::Ui,
    footer: Rect,
    metrics: Metrics,
    label: &str,
    (done, total): (usize, usize),
) {
    let theme = ui.theme();
    let painter = ui.painter();
    painter.rect_filled(footer, CornerRadius::ZERO, theme.surface.bg);
    painter.rect_filled(
        Rect::from_min_size(footer.left_top(), Vec2::new(footer.width(), 1.0)),
        CornerRadius::ZERO,
        theme.border.subtle,
    );
    let pad = metrics.space(space::MD);
    let complete = total > 0 && done == total;
    let font = metrics.font(TextRole::Small);
    let count_w = metrics.px(COUNT_W);
    let count = Rect::from_min_size(
        Pos2::new(footer.right() - pad - count_w, footer.top()),
        Vec2::new(count_w, footer.height()),
    );
    patmos_kit::paint_text(
        ui,
        count,
        &format!("{done}/{total}"),
        font.clone(),
        if complete {
            theme.status.good
        } else {
            theme.text.muted
        },
        Align2::RIGHT_CENTER,
    );
    let track = Rect::from_center_size(
        Pos2::new(
            count.left() - metrics.space(space::SM) - metrics.px(TRACK_W) * 0.5,
            footer.center().y,
        ),
        Vec2::new(metrics.px(TRACK_W), metrics.px(TRACK_H)),
    );
    let full = CornerRadius::same(metrics.radius(radius::FULL));
    painter.rect_filled(track, full, theme.surface.control);
    let fraction = if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    };
    painter.rect_filled(
        Rect::from_min_size(
            track.min,
            Vec2::new(track.width() * fraction, track.height()),
        ),
        full,
        if complete {
            theme.status.good
        } else {
            theme.text.soft
        },
    );
    let mut left = footer.left() + pad;
    if complete {
        let icon = Rect::from_min_size(
            Pos2::new(left, footer.top()),
            Vec2::new(patmos_kit::icon_size(metrics), footer.height()),
        );
        patmos_kit::paint_icon(ui, icon, Icon::Check, metrics, theme.status.good);
        left = icon.right() + metrics.space(space::XS);
    }
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(left, footer.top()),
            Pos2::new(track.left() - metrics.space(space::SM), footer.bottom()),
        ),
        label,
        font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
}

/// The "⋯" menu, open under its button: the date and the count head it.
fn event_menu(ui: &egui::Ui, dots: Rect, metrics: Metrics, menu: &EventMenu<'_>) {
    let theme = ui.theme();
    let item_h = metrics.px(MENU_ITEM_H);
    let head_h = metrics.px(MENU_HEAD_H);
    let pad = metrics.space(space::XS);
    let rows = menu.entries.len() + 1;
    let height = pad * 2.0 + head_h + 1.0 + item_h * rows as f32 + 1.0 + metrics.space(space::XS);
    let panel = Rect::from_min_size(
        Pos2::new(
            dots.right() - metrics.px(MENU_W),
            dots.bottom() + metrics.space(space::XXS),
        ),
        Vec2::new(metrics.px(MENU_W), height),
    );
    let painter = ui.painter();
    painter.rect(
        panel,
        CornerRadius::same(metrics.radius(radius::MD)),
        theme.surface.card,
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Inside,
    );
    let text_x = panel.left() + metrics.space(space::MD);
    let text_w = panel.width() - metrics.space(space::MD) * 2.0;
    let mut y = panel.top() + pad;
    let line = |top: f32, h: f32| Rect::from_min_size(Pos2::new(text_x, top), Vec2::new(text_w, h));
    patmos_kit::paint_text(
        ui,
        line(y, head_h * 0.5),
        menu.date,
        metrics.strong(TextRole::Small),
        theme.text.primary,
        Align2::LEFT_BOTTOM,
    );
    patmos_kit::paint_text(
        ui,
        line(y + head_h * 0.5, head_h * 0.5),
        menu.count,
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_TOP,
    );
    y += head_h;
    let rule = |y: f32| {
        Rect::from_min_size(
            Pos2::new(panel.left() + pad, y),
            Vec2::new(panel.width() - pad * 2.0, 1.0),
        )
    };
    painter.rect_filled(rule(y), CornerRadius::ZERO, theme.border.subtle);
    y += 1.0;
    for entry in menu.entries {
        patmos_kit::paint_text(
            ui,
            line(y, item_h),
            entry,
            metrics.font(TextRole::Body),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        y += item_h;
    }
    y += metrics.space(space::XXS);
    painter.rect_filled(rule(y), CornerRadius::ZERO, theme.border.subtle);
    y += 1.0 + metrics.space(space::XXS);
    patmos_kit::paint_text(
        ui,
        line(y, item_h),
        menu.close,
        metrics.font(TextRole::Body),
        theme.tones.danger.fill,
        Align2::LEFT_CENTER,
    );
}
