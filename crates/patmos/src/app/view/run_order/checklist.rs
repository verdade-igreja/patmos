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

/// The progress line's gap above the control's bottom edge.
const LINE_INSET: f32 = 2.0;
/// The panel's outline.
const EDGE: f32 = 1.0;

pub(super) const CHECK_ITEM_H: f32 = 26.0;
pub(super) const CHECK_BOX: f32 = 18.0;
pub(super) const CHECK_STROKE: f32 = 1.5;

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

/// Where the open list keeps its key and the frame that last drew it, for Esc to close it from
/// outside the column.
fn shown_id() -> Id {
    Id::unique("run-checklist-shown")
}

/// The key of the list, while it is on screen.
fn on_screen(ctx: &egui::Context) -> Option<Id> {
    let shown: Option<(Id, u64)> = ctx.data(|data| data.get_temp(shown_id())).flatten();
    let (key, frame) = shown?;
    let open = ctx.data(|data| data.get_temp::<bool>(key)) == Some(true);
    (open && frame + 1 >= ctx.cumulative_frame_nr()).then_some(key)
}

pub(crate) fn is_open(ctx: &egui::Context) -> bool {
    on_screen(ctx).is_some()
}

pub(crate) fn close(ctx: &egui::Context) {
    if let Some(key) = on_screen(ctx) {
        ctx.data_mut(|data| data.insert_temp(key, false));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    ui: &mut egui::Ui,
    footer: Rect,
    base: Id,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    checks: &[Check<'_>],
    intents: &mut Vec<Intent>,
) {
    if footer.width() <= 0.0 || footer.height() <= 0.0 {
        return;
    }
    let open_key = base.with("open");
    let mut open: bool = ui.data(|data| data.get_temp(open_key)).unwrap_or(false);
    bar(ui, footer, metrics, enabled, tr, checks, base, &mut open);
    if open {
        let shown = (open_key, ui.ctx().cumulative_frame_nr());
        ui.data_mut(|data| data.insert_temp(shown_id(), Some(shown)));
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
    // One Ghost-style control inside the column's foot: icon, word, count, and the progress
    // line along its bottom. Its rectangle is the same open or shut, empty or done.
    let side = metrics.space(space::SM);
    let height = metrics
        .px(patmos_kit::size::CONTROL_SM)
        .min(footer.height());
    let button = Rect::from_min_max(
        Pos2::new(footer.left() + side, footer.center().y - height * 0.5),
        Pos2::new(
            (footer.right() - side).max(footer.left() + side),
            footer.center().y + height * 0.5,
        ),
    );
    let response = ui.interact(
        button,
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
    painter.rect_filled(footer, CornerRadius::ZERO, theme.surface.bg);
    // The foot of the column: its right edge is the column's divider, carried down.
    painter.vline(
        footer.right() - 0.5,
        footer.y_range(),
        Stroke::new(1.0, theme.border.subtle),
    );
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    if *open {
        painter.rect_filled(button, corner, theme.accent.bg);
    } else if enabled && response.hovered() {
        painter.rect_filled(button, corner, theme.surface.hover);
    }
    if response.has_focus() {
        painter.rect_stroke(
            button,
            corner,
            Stroke::new(1.0, theme.accent.base),
            StrokeKind::Inside,
        );
    }
    let pad = metrics.space(space::SM);
    let font = metrics.font(patmos_kit::TextRole::Small);
    let count_w = metrics.px(super::CHECK_COUNT_W);
    let count = Rect::from_min_size(
        Pos2::new(button.right() - pad - count_w, button.top()),
        Vec2::new(count_w, button.height()),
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
    // The icon's slot is always there; done turns it the tone's colour.
    let icon = Rect::from_min_size(
        Pos2::new(button.left() + pad, button.top()),
        Vec2::new(patmos_kit::icon_size(metrics), button.height()),
    );
    patmos_kit::paint_icon(
        ui,
        icon,
        patmos_kit::Icon::Check,
        metrics,
        if all { fill } else { theme.text.muted },
    );
    let text_left = icon.right() + metrics.space(space::XS);
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(text_left, button.top()),
            Pos2::new(count.left() - metrics.space(space::XS), button.bottom()),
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
    // The progress line along the bottom of the control, filled as far as the list is done.
    let line_h = metrics.px(super::CHECK_TRACK_H) * 0.5;
    let track = Rect::from_min_max(
        Pos2::new(text_left, button.bottom() - line_h - metrics.px(LINE_INSET)),
        Pos2::new(
            button.right() - pad,
            button.bottom() - metrics.px(LINE_INSET),
        ),
    );
    let fraction = if checks.is_empty() {
        0.0
    } else {
        done(checks) as f32 / checks.len() as f32
    };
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
    let gap = metrics.px(RUN_ROW_GAP);
    let row_h = metrics.px(CHECK_ITEM_H);
    // The height comes from the rows, never from the frame before: the panel is right as it opens.
    let width = (footer.width() - 2.0 * pad - 2.0 * EDGE).max(0.0);
    let empty = tr.t("check-foot-empty");
    let list_h = if checks.is_empty() {
        let font = metrics.font(patmos_kit::TextRole::Small);
        ctx.fonts_mut(|fonts| fonts.layout(empty.clone(), font, Color32::WHITE, width))
            .size()
            .y
    } else {
        checks.len() as f32 * (row_h + gap) - gap
    };
    let room = footer.top()
        - ctx.content_rect().top()
        - metrics.px(super::super::shell::TOP_H)
        - 2.0 * (pad + EDGE)
        - gap
        - row_h;
    let shown_h = list_h.min(room.max(row_h));
    let height = shown_h + gap + row_h + 2.0 * (pad + EDGE);
    let draft_key = base.with("draft");
    let mut draft: String = ctx
        .data(|data| data.get_temp(draft_key))
        .unwrap_or_default();
    egui::Area::new(base.with("pop"))
        .order(Order::Middle)
        .fixed_pos(Pos2::new(footer.left(), footer.top() - height))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(ui.theme().status.empty)
                .stroke(Stroke::new(EDGE, ui.theme().border.subtle))
                .inner_margin(Margin::from(pad))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, gap);
                    let (list, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), shown_h),
                        Sense::hover(),
                    );
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("check-list")
                            .max_rect(list)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    child.set_clip_rect(list);
                    // Scrolls only when the items need more than the window has.
                    patmos_kit::scroll_y(&mut child, "check-scroll", |ui| {
                        for (index, check) in checks.iter().enumerate() {
                            item(ui, metrics, enabled, tr, base, index, check, intents);
                        }
                        if checks.is_empty() {
                            hint(ui, metrics, &empty);
                        }
                    });
                    // Outside the list, so it stays in view.
                    add_field(ui, metrics, enabled, tr, &mut draft, intents);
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
