//! Modal dialogs: [`modal`], [`confirm`], [`prompt`] and the older [`confirm_dialog`].
//!
//! A modal covers the whole window with [`tokens::BACKDROP`] and shows one card at
//! [`Elevation::Overlay`]. The card is [`DIALOG_W`] by [`DIALOG_H`] whatever its title or body
//! say (the Still rule), and its action row is pinned to the bottom right: cancel on the left,
//! confirm on the right. Long text is clipped, so it cannot move a button.
//!
//! Esc answers no; a click on the backdrop does nothing, so a stray click never decides. Enter answers yes through the focused button.
//! The confirm button is asked to take the focus when the dialog opens, except for a danger
//! confirm, where the safe button (cancel) is, so a stray Enter never deletes. When no button
//! has the focus, Enter takes that same default answer.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};

use super::buttons::{Button, Tone, Width};
use super::controls::{TextField, text_field_with};
use super::draw;
use super::tokens::{
    self, BUTTON_W, DANGER_FILL, DIALOG_H, DIALOG_W, Elevation, FIELD_H, GAP, PAD, TEXT, TEXT_SOFT,
    TextRole, size, space,
};
use super::{Metrics, TextIntent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmIntent {
    Confirm,
    Cancel,
}

/// Rectangles of a dialog card and what the user answered this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConfirmResponse {
    pub rect: Rect,
    pub confirm: Rect,
    pub cancel: Rect,
    pub intent: Option<ConfirmIntent>,
}

/// The parts of a card every dialog shares.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Card<'a> {
    pub title: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// [`Tone::Danger`] for delete and remove, [`Tone::Accent`] otherwise.
    pub tone: Tone,
    /// Both buttons answer. Off, the dialog only shows.
    pub enabled: bool,
    /// Only the confirm button, for a prompt whose text is not valid yet.
    pub confirm_enabled: bool,
}

/// The card: title, `body` in the room between, and the action row.
///
/// Painted at the top of `ui` with a fixed size. It draws no background; the caller puts it
/// in an [`Elevation::Overlay`] frame. `focus_safe` gives the safe button the keyboard focus.
pub(crate) fn card(
    ui: &mut egui::Ui,
    metrics: Metrics,
    card: Card<'_>,
    focus_safe: bool,
    body: impl FnOnce(&mut egui::Ui, Rect),
) -> ConfirmResponse {
    let dims = Vec2::new(metrics.px(DIALOG_W), metrics.px(DIALOG_H));
    let (rect, _) = ui.allocate_exact_size(dims, Sense::hover());
    let pad = metrics.px(PAD);
    let button_w = metrics.px(BUTTON_W);
    let button_h = metrics.px(super::tokens::COMMAND_H);
    let confirm = Rect::from_min_size(
        Pos2::new(
            rect.right() - pad - button_w,
            rect.bottom() - pad - button_h,
        ),
        Vec2::new(button_w, button_h),
    );
    let cancel = Rect::from_min_size(
        Pos2::new(confirm.left() - metrics.px(GAP) - button_w, confirm.top()),
        Vec2::new(button_w, button_h),
    );
    let title = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top() + pad),
        Pos2::new(
            rect.right() - pad,
            rect.top() + pad + metrics.px(size::CONTROL_SM),
        ),
    );
    draw::paint_text(
        ui,
        title,
        card.title,
        metrics.font(TextRole::Title),
        TEXT,
        Align2::LEFT_CENTER,
    );
    let room = Rect::from_min_max(
        Pos2::new(rect.left() + pad, title.bottom() + metrics.space(space::XS)),
        Pos2::new(rect.right() - pad, confirm.top() - metrics.px(GAP)),
    );
    body(ui, room);

    let button = |ui: &mut egui::Ui, at: Rect, salt: &str, label: &str, tone, enabled, focus| {
        ui.scope_builder(egui::UiBuilder::new().id_salt(salt).max_rect(at), |ui| {
            // The id Button gives its hit area: scope, then the id passed to `show`, then "hit".
            let hit = ui.scope_id().with("button").with("hit");
            if focus && enabled {
                ui.memory_mut(|memory| memory.request_focus(hit));
            }
            Button::new(label)
                .tone(tone)
                .width(Width::Fixed(BUTTON_W))
                .enabled(enabled)
                .show(ui, metrics, "button")
                .intent
                .is_some()
        })
        .inner
    };
    let danger = card.tone == Tone::Danger;
    let cancelled = button(
        ui,
        cancel,
        "cancel",
        card.cancel_label,
        Tone::Neutral,
        card.enabled,
        focus_safe && danger,
    );
    let confirmed = button(
        ui,
        confirm,
        "confirm",
        card.confirm_label,
        card.tone,
        card.enabled && card.confirm_enabled,
        focus_safe && !danger,
    );
    let intent = if confirmed {
        Some(ConfirmIntent::Confirm)
    } else if cancelled {
        Some(ConfirmIntent::Cancel)
    } else {
        None
    };
    ConfirmResponse {
        rect,
        confirm,
        cancel,
        intent,
    }
}

/// Wraps `text` in `rect`, clipped at the bottom.
pub(crate) fn paint_body(ui: &egui::Ui, metrics: Metrics, rect: Rect, text: &str) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let galley = ui.painter().layout(
        text.to_owned(),
        metrics.font(TextRole::Body),
        TEXT_SOFT,
        rect.width(),
    );
    ui.painter()
        .with_clip_rect(rect)
        .galley(rect.min, galley, TEXT_SOFT);
}

/// True for the first frames of a modal. egui sizes a new area over its first frames and may
/// drop a focus requested before the area settles, so the request is repeated until then.
fn opened(ctx: &egui::Context, id: egui::Id) -> bool {
    const SETTLE_FRAMES: u64 = 4;
    let now = ctx.cumulative_frame_nr();
    let key = id.with("shown");
    let (first, last) = ctx
        .data_mut(|data| data.get_temp::<(u64, u64)>(key))
        .unwrap_or((now, now));
    let first = if last + 1 < now { now } else { first };
    ctx.data_mut(|data| data.insert_temp(key, (first, now)));
    now - first < SETTLE_FRAMES
}

/// A modal over the whole window. `body` fills the room between the title and the actions.
///
/// Esc answers [`ConfirmIntent::Cancel`]; the backdrop only blocks. With no button focused, Enter
/// answers [`ConfirmIntent::Confirm`], or [`ConfirmIntent::Cancel`] for a danger confirm.
#[allow(dead_code, reason = "taken up by the migration tickets that follow")]
pub(crate) fn modal(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    spec: Card<'_>,
    focus_safe: bool,
    body: impl FnOnce(&mut egui::Ui, Rect, bool),
) -> ConfirmResponse {
    let id = egui::Id::NULL.with(id);
    let fresh = opened(ctx, id);
    let shown = egui::Modal::new(id)
        .backdrop_color(tokens::BACKDROP)
        .frame(Elevation::Overlay.frame(metrics))
        .show(ctx, |ui| {
            card(ui, metrics, spec, fresh && focus_safe, |ui, room| {
                body(ui, room, fresh);
            })
        });
    let mut response = shown.inner;
    if response.intent.is_none() && spec.enabled {
        if shown.should_close() && !shown.backdrop_response.clicked() {
            response.intent = Some(ConfirmIntent::Cancel);
        } else if ctx.input(|input| input.key_pressed(egui::Key::Enter))
            && ctx.memory(|memory| memory.focused().is_none())
        {
            // No button holds the focus: Enter takes the default answer, which for a danger
            // confirm is the safe one.
            if spec.tone == Tone::Danger {
                response.intent = Some(ConfirmIntent::Cancel);
            } else if spec.confirm_enabled {
                response.intent = Some(ConfirmIntent::Confirm);
            }
        }
    }
    response
}

/// A question with a title, a body and two answers.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code, reason = "taken up by the migration tickets that follow")]
pub struct Confirm<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// Delete and remove: a red confirm, and the focus starts on cancel.
    pub danger: bool,
}

#[allow(dead_code, reason = "taken up by the migration tickets that follow")]
pub(crate) fn confirm(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    question: Confirm<'_>,
) -> ConfirmResponse {
    ask(
        ctx,
        metrics,
        id,
        question,
        if question.danger {
            Tone::Danger
        } else {
            Tone::Accent
        },
        true,
    )
}

fn ask(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    question: Confirm<'_>,
    tone: Tone,
    enabled: bool,
) -> ConfirmResponse {
    let spec = Card {
        title: question.title,
        confirm_label: question.confirm_label,
        cancel_label: question.cancel_label,
        tone,
        enabled,
        confirm_enabled: true,
    };
    modal(ctx, metrics, id, spec, true, |ui, room, _| {
        paint_body(ui, metrics, room, question.body);
    })
}

#[derive(Clone, Copy, Debug)]
pub struct ConfirmDialog<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    pub enabled: bool,
    /// Accent on the confirm button.
    pub confirm_on: bool,
}

/// [`confirm`] for the callers that still pass a [`ConfirmDialog`]; `ui` only gives the context.
pub fn confirm_dialog(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    dialog: ConfirmDialog<'_>,
) -> ConfirmResponse {
    ask(
        &ui.ctx().clone(),
        metrics,
        id,
        Confirm {
            title: dialog.title,
            body: dialog.body,
            confirm_label: dialog.confirm_label,
            cancel_label: dialog.cancel_label,
            danger: false,
        },
        if dialog.confirm_on {
            Tone::Accent
        } else {
            Tone::Neutral
        },
        dialog.enabled,
    )
}

/// A question answered with one line of text.
#[allow(dead_code, reason = "taken up by the migration tickets that follow")]
pub struct Prompt<'a> {
    pub title: &'a str,
    pub label: &'a str,
    pub hint: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// Why the text is not valid. The confirm button is off while this is set.
    pub error: Option<&'a str>,
}

/// A modal with a text field. Enter in the field confirms when there is no error.
#[allow(dead_code, reason = "taken up by the migration tickets that follow")]
pub(crate) fn prompt(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    text: &mut String,
    question: Prompt<'_>,
) -> ConfirmResponse {
    let spec = Card {
        title: question.title,
        confirm_label: question.confirm_label,
        cancel_label: question.cancel_label,
        tone: Tone::Accent,
        enabled: true,
        confirm_enabled: question.error.is_none(),
    };
    let mut entered = false;
    let mut response = modal(ctx, metrics, id, spec, false, |ui, room, fresh| {
        let caption = Rect::from_min_size(
            room.min,
            Vec2::new(room.width(), metrics.px(size::CAPTION_H)),
        );
        draw::paint_text(
            ui,
            caption,
            question.label,
            metrics.strong(TextRole::Caption),
            TEXT_SOFT,
            Align2::LEFT_CENTER,
        );
        let field = ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(
                Pos2::new(room.left(), caption.bottom()),
                Vec2::new(room.width(), metrics.px(FIELD_H)),
            )),
            |ui| {
                text_field_with(
                    ui,
                    metrics,
                    "text",
                    TextField {
                        text,
                        hint: question.hint,
                        enabled: true,
                        on: false,
                        width: room.width() / metrics.scale,
                        password: false,
                    },
                    fresh,
                )
            },
        );
        entered = field.inner.intent == Some(TextIntent::Committed);
        let help = Rect::from_min_size(
            Pos2::new(room.left(), field.inner.rect.bottom()),
            Vec2::new(room.width(), metrics.px(size::HELP_H)),
        );
        if let Some(error) = question.error {
            draw::paint_text(
                ui,
                help,
                error,
                metrics.font(TextRole::Small),
                DANGER_FILL,
                Align2::LEFT_CENTER,
            );
        }
    });
    if response.intent.is_none() && entered && question.error.is_none() {
        response.intent = Some(ConfirmIntent::Confirm);
    }
    response
}
