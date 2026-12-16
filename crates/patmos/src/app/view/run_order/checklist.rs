//! The checklist at the foot of the run-order column.
//!
//! A quiet bar that says how far the checklist is: a neutral track that fills as items are
//! ticked, turning green with a check when everything is. A click opens the items upward, over
//! the rows (they do not move). An item is ticked by its box or its text and removed by its small
//! x; the field at the bottom adds one on Enter. The checklist belongs to Montar: [`super::parts`]
//! gives a locked run order no footer, so this is never drawn there.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Margin, Order, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};

use super::RUN_ROW_GAP;
use super::{Check, Intent};
use crate::i18n::Tr;
use patmos_kit::{self, Metrics, Theme, ThemeExt, space};

pub(super) const CHECK_ITEM_H: f32 = 26.0;
pub(super) const CHECK_BOX: f32 = 18.0;
pub(super) const CHECK_STROKE: f32 = 1.5;
pub(super) const CHECK_POP_SHARE: f32 = 0.6;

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

/// The colour of the track's filled part, and of the count: neutral until everything is done.
pub(super) fn fill(theme: &Theme, tone: Tone) -> Color32 {
    match tone {
        Tone::Empty | Tone::None | Tone::Some => theme.text.soft,
        Tone::All => theme.status.good,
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
    let theme = ui.theme();
    let fill = fill(&theme, tone);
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
    painter.rect_filled(footer, CornerRadius::ZERO, ui.theme().surface.bg);
    if response.has_focus() {
        painter.rect_stroke(
            footer,
            CornerRadius::ZERO,
            Stroke::new(1.0, ui.theme().accent.base),
            StrokeKind::Inside,
        );
    }
    painter.rect_filled(
        Rect::from_min_size(footer.left_top(), Vec2::new(footer.width(), 1.0)),
        CornerRadius::ZERO,
        ui.theme().border.subtle,
    );
    let pad = metrics.space(space::MD);
    let font = metrics.font(patmos_kit::TextRole::Small);
    let count_w = metrics.px(super::CHECK_COUNT_W);
    let count = Rect::from_min_size(
        Pos2::new(footer.right() - pad - count_w, footer.top()),
        Vec2::new(count_w, footer.height()),
    );
    let all = tone == Tone::All;
    if !checks.is_empty() {
        patmos_kit::paint_text(
            ui,
            count,
            &tr.t_args(
                "check-foot-count",
                &[
                    ("done", done(checks).to_string()),
                    ("total", checks.len().to_string()),
                ],
            ),
            font.clone(),
            if all { fill } else { theme.text.muted },
            Align2::RIGHT_CENTER,
        );
    }
    let track = Rect::from_center_size(
        Pos2::new(
            count.left() - metrics.space(space::SM) - metrics.px(super::CHECK_TRACK_W) * 0.5,
            footer.center().y,
        ),
        Vec2::new(
            metrics.px(super::CHECK_TRACK_W),
            metrics.px(super::CHECK_TRACK_H),
        ),
    );
    let fraction = if checks.is_empty() {
        0.0
    } else {
        done(checks) as f32 / checks.len() as f32
    };
    // A quiet track, filled from the left as far as the checklist is done.
    let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::FULL));
    painter.rect_filled(track, radius, theme.surface.control);
    if fraction > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(
                track.min,
                Vec2::new(track.width() * fraction, track.height()),
            ),
            radius,
            fill,
        );
    }
    // All done: a check before the label. Its slot is there only then; nothing else moves.
    let mut left = footer.left() + pad;
    if all {
        let icon = Rect::from_min_size(
            Pos2::new(left, footer.top()),
            Vec2::new(patmos_kit::icon_size(metrics), footer.height()),
        );
        patmos_kit::paint_icon(ui, icon, patmos_kit::Icon::Check, metrics, fill);
        left = icon.right() + metrics.space(space::XS);
    }
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(left, footer.top()),
            Pos2::new(track.left() - metrics.space(space::SM), footer.bottom()),
        ),
        &label,
        font,
        if *open {
            theme.accent.light
        } else if tone == Tone::Empty {
            theme.text.muted
        } else {
            theme.text.primary
        },
        Align2::LEFT_CENTER,
    );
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
    let pad = metrics.space(space::SM);
    let max_height = ctx.content_rect().height() * CHECK_POP_SHARE;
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
                .fill(ui.theme().status.empty)
                .stroke(Stroke::new(1.0, ui.theme().border.subtle))
                .inner_margin(Margin::same(pad.round() as i8))
                .show(ui, |ui| {
                    ui.set_width((footer.width() - 2.0 * pad).max(0.0));
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(RUN_ROW_GAP));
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
                .font(patmos_kit::regular(
                    metrics.px(patmos_kit::TextRole::Small.size()),
                ))
                .color(ui.theme().text.muted),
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
    let row_h = metrics.px(CHECK_ITEM_H);
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::hover());
    let gap = metrics.px(patmos_kit::space::SM);
    let box_side = metrics.px(CHECK_BOX);
    let x_side = metrics.px(patmos_kit::size::CONTROL_SM);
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
    let hovered = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| row.contains(pos));
    if enabled && toggle.clicked() {
        intents.push(Intent::CheckToggle(index));
    }
    let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
    if check.done {
        ui.painter()
            .rect_filled(box_rect, radius, ui.theme().status.good);
        patmos_kit::paint_icon(
            ui,
            box_rect,
            patmos_kit::Icon::Check,
            metrics,
            ui.theme().tones.danger.text,
        );
    } else {
        ui.painter().rect_stroke(
            box_rect,
            radius,
            Stroke::new(metrics.px(CHECK_STROKE).max(1.0), ui.theme().border.control),
            StrokeKind::Inside,
        );
    }
    if toggle.has_focus() {
        ui.painter().rect_stroke(
            box_rect.expand(1.0),
            radius,
            Stroke::new(1.0, ui.theme().accent.base),
            StrokeKind::Outside,
        );
    }
    let font = patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size()));
    let color = if check.done {
        ui.theme().text.muted
    } else {
        ui.theme().text.primary
    };
    patmos_kit::paint_text(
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
    // The x shows while the pointer is over the row or the keyboard is on the row's controls.
    // Once focused it stays, so Tab reaches it from the tick box.
    let focus_key = id.with("x-focus");
    let x_focused: bool = ui.data(|data| data.get_temp(focus_key)).unwrap_or(false);
    let mut now_focused = false;
    if enabled && (hovered || toggle.has_focus() || x_focused) {
        let tip = tr.t("check-remove");
        let button =
            patmos_kit::IconButton::new(patmos_kit::Icon::Close, &tip).size(patmos_kit::Size::Sm);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(id.with("remove"))
                .max_rect(x_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let (shown, focused) = button.show_focus(&mut child, metrics, "check-remove");
        now_focused = focused;
        if shown.intent.is_some() {
            intents.push(Intent::CheckRemove(index));
        }
    }
    ui.data_mut(|data| data.insert_temp(focus_key, now_focused));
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
        Vec2::new(ui.available_width(), metrics.px(CHECK_ITEM_H)),
        Sense::hover(),
    );
    let (_, edit) = ui
        .push_id("check-new", |ui| {
            patmos_kit::edit_raw(
                ui,
                metrics,
                rect,
                patmos_kit::TextInput {
                    text: draft,
                    hint: &tr.t("check-new-ph"),
                    enabled,
                    on: false,
                    width: rect.width() / metrics.scale,
                    password: false,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid: false,
                },
            )
        })
        .inner;
    let entered = edit.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if entered {
        // The field keeps the focus, so the next item can be typed at once.
        edit.request_focus();
        if !draft.trim().is_empty() {
            intents.push(Intent::CheckAdd(std::mem::take(draft)));
        }
    }
}
