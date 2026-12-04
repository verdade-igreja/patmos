//! The checklist at the foot of the run-order column.
//!
//! A bar that says how far the checklist is: green with a check when everything is ticked,
//! yellow when some is, a soft red when none is, plain dark when the run order has no checklist.
//! A click opens the items upward, over the rows (they do not move). An item is ticked by its
//! box or its text and removed by its small x; the field at the bottom adds one on Enter. Nothing
//! here looks at the lock: a locked run order still takes checklist items.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Margin, Order, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};

use super::{Check, Intent, chevron};
use crate::i18n::Tr;
use crate::kit::{self, Metrics};

/// How far the checklist is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// No checklist.
    Empty,
    None,
    Some,
    All,
}

pub(crate) fn tone(checks: &[Check<'_>]) -> Tone {
    let done = done(checks);
    if checks.is_empty() {
        Tone::Empty
    } else if done == checks.len() {
        Tone::All
    } else if done == 0 {
        Tone::None
    } else {
        Tone::Some
    }
}

pub(crate) fn done(checks: &[Check<'_>]) -> usize {
    checks.iter().filter(|check| check.done).count()
}

pub(super) fn colors(tone: Tone) -> (Color32, Color32) {
    match tone {
        Tone::Empty => (kit::CHECK_EMPTY, kit::MUTED),
        Tone::None => (kit::CHECK_NONE, kit::CLOSE_TEXT),
        Tone::Some => (kit::CHECK_SOME, kit::CHECK_SOME_TEXT),
        Tone::All => (kit::CHECK_ALL, kit::CLOSE_TEXT),
    }
}

pub(super) fn show(
    ui: &mut egui::Ui,
    footer: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    checks: &[Check<'_>],
    intents: &mut Vec<Intent>,
) {
    if footer.width() <= 0.0 || footer.height() <= 0.0 {
        return;
    }
    let base = ui.scope_id().with("checklist");
    let open_key = base.with("open");
    let mut open: bool = ui.data(|data| data.get_temp(open_key)).unwrap_or(false);
    bar(ui, footer, metrics, enabled, tr, checks, base, &mut open);
    if open {
        popup(
            ui.ctx(),
            footer,
            metrics,
            enabled,
            tr,
            checks,
            base,
            intents,
        );
    }
    ui.data_mut(|data| data.insert_temp(open_key, open));
}

#[allow(clippy::too_many_arguments)]
fn bar(
    ui: &mut egui::Ui,
    footer: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    checks: &[Check<'_>],
    base: Id,
    open: &mut bool,
) {
    let tone = tone(checks);
    let (fill, text) = colors(tone);
    let response = ui.interact(
        footer,
        base.with("bar"),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let label = tr.t("check-foot");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
    if enabled && response.clicked() {
        *open = !*open;
    }
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    let painter = ui.painter();
    painter.rect_filled(footer, CornerRadius::ZERO, fill);
    if response.has_focus() {
        painter.rect_stroke(
            footer,
            CornerRadius::ZERO,
            Stroke::new(1.0, kit::ACCENT),
            StrokeKind::Inside,
        );
    }
    painter.rect_filled(
        Rect::from_min_size(footer.left_top(), Vec2::new(footer.width(), 1.0)),
        CornerRadius::ZERO,
        kit::BORDER,
    );
    let pad = metrics.px(kit::PAD);
    let icon = metrics.px(kit::CHECK_BOX) * 0.7;
    let caret = Pos2::new(footer.right() - pad - icon * 0.5, footer.center().y);
    let stroke = Stroke::new(metrics.px(1.5).max(1.0), text);
    chevron(painter, caret, icon * 0.35, !*open, stroke);
    let mut right = caret.x - icon * 0.5 - metrics.px(kit::GAP);
    if tone == Tone::All {
        tick(
            painter,
            Pos2::new(right - icon * 0.5, footer.center().y),
            icon,
            stroke,
        );
        right -= icon + metrics.px(kit::GAP);
    }
    let mut words = label;
    if !checks.is_empty() {
        words = format!("{words} · {}/{}", done(checks), checks.len());
    }
    let font = if tone == Tone::Empty {
        kit::regular(metrics.px(kit::FONT_SMALL))
    } else {
        kit::semibold(metrics.px(kit::FONT_SMALL))
    };
    kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(footer.left() + pad, footer.top()),
            Pos2::new(right.max(footer.left() + pad), footer.bottom()),
        ),
        &words,
        font,
        text,
        Align2::LEFT_CENTER,
    );
}

/// A check mark centred on `c`, `size` wide.
fn tick(painter: &egui::Painter, c: Pos2, size: f32, stroke: Stroke) {
    let u = size * 0.5;
    painter.add(Shape::line(
        vec![
            c + Vec2::new(-u * 0.8, 0.0),
            c + Vec2::new(-u * 0.25, u * 0.6),
            c + Vec2::new(u * 0.85, -u * 0.55),
        ],
        stroke,
    ));
}

#[allow(clippy::too_many_arguments)]
fn popup(
    ctx: &egui::Context,
    footer: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    checks: &[Check<'_>],
    base: Id,
    intents: &mut Vec<Intent>,
) {
    let pad = metrics.px(kit::PAD) * 0.75;
    let max_height = ctx.content_rect().height() * kit::CHECK_POP_SHARE;
    let draft_key = base.with("draft");
    let mut draft: String = ctx
        .data(|data| data.get_temp(draft_key))
        .unwrap_or_default();
    egui::Area::new(base.with("pop"))
        .order(Order::Middle)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(footer.left_top())
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(kit::CHECK_EMPTY)
                .stroke(Stroke::new(1.0, kit::BORDER))
                .inner_margin(Margin::same(pad.round() as i8))
                .show(ui, |ui| {
                    ui.set_width((footer.width() - 2.0 * pad).max(0.0));
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(3.0));
                    egui::ScrollArea::vertical()
                        .id_salt("check-scroll")
                        .max_height((max_height - 2.0 * pad).max(0.0))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (index, check) in checks.iter().enumerate() {
                                item(ui, metrics, enabled, tr, base, index, check, intents);
                            }
                            if checks.is_empty() {
                                hint(ui, metrics, &tr.t("check-foot-empty"));
                            }
                            add_field(ui, metrics, enabled, tr, &mut draft, intents);
                        });
                });
        });
    ctx.data_mut(|data| data.insert_temp(draft_key, draft));
}

fn hint(ui: &mut egui::Ui, metrics: Metrics, text: &str) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(kit::regular(metrics.px(kit::FONT_SMALL)))
                .color(kit::MUTED),
        )
        .wrap(),
    );
}

#[allow(clippy::too_many_arguments)]
fn item(
    ui: &mut egui::Ui,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    base: Id,
    index: usize,
    check: &Check<'_>,
    intents: &mut Vec<Intent>,
) {
    let row_h = metrics.px(kit::CHECK_ITEM_H);
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::hover());
    let gap = metrics.px(kit::GAP);
    let box_side = metrics.px(kit::CHECK_BOX);
    let x_side = metrics.px(kit::CHECK_X);
    let box_rect = Rect::from_min_size(
        Pos2::new(row.left(), row.center().y - box_side * 0.5),
        Vec2::splat(box_side),
    );
    let x_rect = Rect::from_min_size(
        Pos2::new(row.right() - x_side, row.center().y - x_side * 0.5),
        Vec2::splat(x_side),
    );
    let label_rect = Rect::from_min_max(
        Pos2::new(box_rect.right() + gap, row.top()),
        Pos2::new(
            (x_rect.left() - gap).max(box_rect.right() + gap),
            row.bottom(),
        ),
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let id = base.with(("item", index));
    let toggle = ui.interact(
        Rect::from_min_max(row.min, Pos2::new(x_rect.left() - gap * 0.5, row.max.y)),
        id.with("toggle"),
        sense,
    );
    toggle.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, check.done, check.label)
    });
    let remove = ui.interact(x_rect, id.with("remove"), sense);
    let hovered = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| row.contains(pos));
    if enabled && toggle.clicked() {
        intents.push(Intent::CheckToggle(index));
    }
    if enabled && remove.clicked() {
        intents.push(Intent::CheckRemove(index));
    }
    let painter = ui.painter();
    let radius = CornerRadius::same(metrics.radius(2));
    if check.done {
        painter.rect_filled(box_rect, radius, kit::CHECK_ALL);
        tick(
            painter,
            box_rect.center(),
            box_side * 0.7,
            Stroke::new(metrics.px(1.5).max(1.0), kit::CLOSE_TEXT),
        );
    } else {
        painter.rect_stroke(
            box_rect,
            radius,
            Stroke::new(metrics.px(1.5).max(1.0), kit::CONTROL_BORDER),
            StrokeKind::Inside,
        );
    }
    if toggle.has_focus() {
        painter.rect_stroke(
            box_rect.expand(1.0),
            radius,
            Stroke::new(1.0, kit::ACCENT),
            StrokeKind::Outside,
        );
    }
    let font = kit::regular(metrics.px(kit::FONT_SMALL));
    let color = if check.done { kit::MUTED } else { kit::TEXT };
    kit::paint_text(
        ui,
        label_rect,
        check.label,
        font.clone(),
        color,
        Align2::LEFT_CENTER,
    );
    if check.done {
        let width = ui
            .painter()
            .layout_no_wrap(check.label.to_owned(), font, color)
            .size()
            .x
            .min(label_rect.width());
        let y = label_rect.center().y;
        ui.painter().line_segment(
            [
                Pos2::new(label_rect.left(), y),
                Pos2::new(label_rect.left() + width, y),
            ],
            Stroke::new(1.0, color),
        );
    }
    if enabled && (hovered || remove.has_focus()) {
        let hot = remove.hovered() || remove.has_focus();
        let c = x_rect.center();
        let r = x_side * 0.25;
        let stroke = Stroke::new(
            metrics.px(1.4).max(1.0),
            if hot { kit::TEXT } else { kit::MUTED },
        );
        let painter = ui.painter();
        painter.line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
        painter.line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
        remove.on_hover_text(tr.t("check-remove"));
    }
    if enabled {
        toggle.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
}

fn add_field(
    ui: &mut egui::Ui,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    draft: &mut String,
    intents: &mut Vec<Intent>,
) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), metrics.px(kit::CHECK_ITEM_H)),
        Sense::hover(),
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(metrics.radius(2)),
        Stroke::new(1.0, kit::CONTROL_BORDER),
        StrokeKind::Inside,
    );
    let mut field = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("check-new")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    field.set_clip_rect(rect);
    let edit = field.add_enabled(
        enabled,
        egui::TextEdit::singleline(draft)
            .hint_text(tr.t("check-new-ph"))
            .desired_width(rect.width())
            .frame(egui::Frame::NONE)
            .margin(Margin::symmetric(metrics.px(6.0).round() as i8, 0))
            .font(kit::regular(metrics.px(kit::FONT_SMALL)))
            .text_color(kit::TEXT),
    );
    let entered = edit.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if entered {
        // The field keeps the focus, so the next item can be typed at once.
        edit.request_focus();
        if !draft.trim().is_empty() {
            intents.push(Intent::CheckAdd(std::mem::take(draft)));
        }
    }
}
