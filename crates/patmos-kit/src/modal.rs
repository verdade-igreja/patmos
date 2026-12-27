//! Modal dialogs: [`modal`], [`confirm`], [`choose`], [`prompt`].
//!
//! A modal covers the whole window with [`ui.theme().surface.backdrop`] and shows one card at
//! [`Elevation::Overlay`]. The card is [`DIALOG_W`] by [`DIALOG_H`] whatever its title or body
//! say (the Still rule), and its action row is pinned to the bottom right: cancel on the left,
//! confirm on the right. Long text is clipped, so it cannot move a button.
//!
//! Esc and a click on the backdrop both answer no (a stray click never says yes, even on a danger
//! confirm). Enter answers yes through the focused button.
//! The confirm button is asked to take the focus when the dialog opens, except for a danger
//! confirm, where the safe button (cancel) is, so a stray Enter never deletes. When no button
//! has the focus, Enter takes that same default answer.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Sense, Vec2};

use super::buttons::BUTTON_W;
use super::buttons::{Button, Variant, Width};
use super::draw;
use super::field::{Field, TextInput, TextIntent, edit_in};
use super::tokens::{Elevation, TextRole, size, space};
use super::{Metrics, Theme};

pub const DIALOG_W: f32 = 440.0;
pub const DIALOG_H: f32 = 200.0;
/// The button at the end of a [`report`] line, wide enough for "Abrir em Nova música".
const REPORT_ACTION_W: f32 = 168.0;
/// The card of a [`choose`] dialog, with room for a third button at the bottom left.
pub const WIDE_DIALOG_W: f32 = 500.0;
const ASIDE_W: f32 = 200.0;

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
    /// The third button of [`choose`], and whether it was clicked. No key answers with it.
    pub aside: Option<(Rect, bool)>,
}

/// The parts of a card every dialog shares.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DialogSpec<'a> {
    pub title: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// [`Variant::Destructive`] for a dangerous answer, [`Variant::Default`] otherwise.
    pub variant: Variant,
    /// Both buttons answer. Off, the dialog only shows.
    pub enabled: bool,
    /// Only the confirm button, for a prompt whose text is not valid yet.
    pub confirm_enabled: bool,
    /// Only the confirm button, for a notice with nothing to decline.
    pub single: bool,
    /// A third, red button at the bottom left. With it the keyboard starts on cancel.
    pub aside: Option<&'a str>,
}

impl DialogSpec<'_> {
    /// The default answer is no: Enter must not delete.
    fn safe_first(&self) -> bool {
        self.variant == Variant::Destructive || self.aside.is_some()
    }

    fn width(&self) -> f32 {
        if self.aside.is_some() {
            WIDE_DIALOG_W
        } else {
            DIALOG_W
        }
    }
}

/// The card: title, `body` in the room between, and the action row.
///
/// Painted at the top of `ui` with a fixed size. It draws no background; the caller puts it
/// in an [`Elevation::Overlay`] frame. `focus_safe` gives the safe button the keyboard focus.
pub(crate) fn card(
    ui: &mut egui::Ui,
    metrics: Metrics,
    card: DialogSpec<'_>,
    focus_safe: bool,
    body: impl FnOnce(&mut egui::Ui, Rect),
) -> ConfirmResponse {
    let dims = Vec2::new(metrics.px(card.width()), metrics.px(DIALOG_H));
    let (rect, _) = ui.allocate_exact_size(dims, Sense::hover());
    let pad = metrics.px(space::MD);
    let button_w = metrics.px(BUTTON_W);
    let button_h = metrics.px(size::CONTROL);
    let confirm = Rect::from_min_size(
        Pos2::new(
            rect.right() - pad - button_w,
            rect.bottom() - pad - button_h,
        ),
        Vec2::new(button_w, button_h),
    );
    let cancel = Rect::from_min_size(
        Pos2::new(
            confirm.left() - metrics.px(space::SM) - button_w,
            confirm.top(),
        ),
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
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let room = Rect::from_min_max(
        Pos2::new(rect.left() + pad, title.bottom() + metrics.space(space::XS)),
        Pos2::new(rect.right() - pad, confirm.top() - metrics.px(space::SM)),
    );
    body(ui, room);

    let button = |ui: &mut egui::Ui, at: Rect, salt: &str, label: &str, variant, enabled, focus| {
        let width = at.width() / metrics.scale;
        ui.scope_builder(egui::UiBuilder::new().id_salt(salt).max_rect(at), |ui| {
            // The id Button gives its hit area: scope, then the id passed to `show`, then "hit".
            let hit = ui.scope_id().with("button").with("hit");
            if focus && enabled {
                ui.memory_mut(|memory| memory.request_focus(hit));
            }
            Button::new(label)
                .variant(variant)
                .width(Width::Fixed(width))
                .enabled(enabled)
                .show(ui, metrics, "button")
                .intent
                .is_some()
        })
        .inner
    };
    let safe_first = card.safe_first();
    let aside = card.aside.map(|label| {
        let at = Rect::from_min_size(
            Pos2::new(rect.left() + pad, confirm.top()),
            Vec2::new(metrics.px(ASIDE_W), button_h),
        );
        let clicked = button(
            ui,
            at,
            "aside",
            label,
            Variant::Destructive,
            card.enabled,
            false,
        );
        (at, clicked)
    });
    let cancelled = !card.single
        && button(
            ui,
            cancel,
            "cancel",
            card.cancel_label,
            Variant::Secondary,
            card.enabled,
            focus_safe && safe_first,
        );
    let confirmed = button(
        ui,
        confirm,
        "confirm",
        card.confirm_label,
        card.variant,
        card.enabled && card.confirm_enabled,
        focus_safe && !safe_first,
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
        aside,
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
        ui.theme().text.soft,
        rect.width(),
    );
    ui.painter()
        .with_clip_rect(rect)
        .galley(rect.min, galley, ui.theme().text.soft);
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
/// Esc and a click on the backdrop answer [`ConfirmIntent::Cancel`]. With no button focused, Enter
/// answers [`ConfirmIntent::Confirm`], or [`ConfirmIntent::Cancel`] for a danger confirm.
pub(crate) fn modal(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    spec: DialogSpec<'_>,
    focus_safe: bool,
    body: impl FnOnce(&mut egui::Ui, Rect, bool),
) -> ConfirmResponse {
    let id = egui::Id::NULL.with(id);
    let fresh = opened(ctx, id);
    let shown = egui::Modal::new(id)
        .backdrop_color(Theme::of(ctx).surface.backdrop)
        .frame(Elevation::Overlay.frame(metrics, &Theme::of(ctx)))
        .show(ctx, |ui| {
            card(ui, metrics, spec, fresh && focus_safe, |ui, room| {
                body(ui, room, fresh);
            })
        });
    let mut response = shown.inner;
    let answered = response.intent.is_some() || response.aside.is_some_and(|(_, clicked)| clicked);
    if !answered && spec.enabled {
        if shown.should_close() {
            response.intent = Some(ConfirmIntent::Cancel);
        } else if ctx.input(|input| input.key_pressed(egui::Key::Enter))
            && ctx.memory(|memory| memory.focused().is_none())
        {
            // No button holds the focus: Enter takes the default answer, which for a danger
            // confirm is the safe one.
            if spec.safe_first() {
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
pub struct Confirm<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// Delete and remove: a red confirm, and the focus starts on cancel.
    pub danger: bool,
}

pub fn confirm(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    question: Confirm<'_>,
) -> ConfirmResponse {
    let spec = DialogSpec {
        title: question.title,
        confirm_label: question.confirm_label,
        cancel_label: question.cancel_label,
        variant: if question.danger {
            Variant::Destructive
        } else {
            Variant::Default
        },
        enabled: true,
        confirm_enabled: true,
        single: false,
        aside: None,
    };
    modal(ctx, metrics, id, spec, true, |ui, room, _| {
        paint_body(ui, metrics, room, question.body);
    })
}

/// A question with two things to do and a way out: [`choose`].
#[derive(Clone, Copy, Debug)]
pub struct Choice<'a> {
    pub title: &'a str,
    pub body: &'a str,
    /// The bottom right button.
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    /// The red button at the bottom left, the one that takes more away.
    pub aside_label: &'a str,
}

/// A modal with three buttons. Esc, a click outside and Enter as it opens answer cancel;
/// [`ConfirmResponse::aside`] is only ever a click, or Enter with the focus moved to it.
pub fn choose(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    question: Choice<'_>,
) -> ConfirmResponse {
    let spec = DialogSpec {
        title: question.title,
        confirm_label: question.confirm_label,
        cancel_label: question.cancel_label,
        variant: Variant::Default,
        enabled: true,
        confirm_enabled: true,
        single: false,
        aside: Some(question.aside_label),
    };
    modal(ctx, metrics, id, spec, true, |ui, room, _| {
        paint_body(ui, metrics, room, question.body);
    })
}

/// A message with one button. `body` scrolls when it is longer than the card.
#[derive(Clone, Copy, Debug)]
pub struct Alert<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub close_label: &'a str,
}

/// A modal with one button. Any answer (the button, Enter, Esc, a click on the backdrop) comes
/// back as an intent; the caller closes it.
pub fn alert(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    message: Alert<'_>,
) -> ConfirmResponse {
    let spec = DialogSpec {
        title: message.title,
        confirm_label: message.close_label,
        cancel_label: message.close_label,
        variant: Variant::Default,
        enabled: true,
        confirm_enabled: true,
        single: true,
        aside: None,
    };
    modal(ctx, metrics, id, spec, true, |ui, room, _| {
        if room.width() <= 0.0 || room.height() <= 0.0 {
            return;
        }
        let mut body = ui.new_child(egui::UiBuilder::new().id_salt("alert-body").max_rect(room));
        body.set_clip_rect(room);
        super::sheet::scroll_y(&mut body, "alert-scroll", |ui| {
            ui.set_width(room.width());
            let color = ui.theme().text.soft;
            ui.add(egui::Label::new(
                egui::RichText::new(message.body)
                    .font(metrics.font(TextRole::Body))
                    .color(color),
            ));
        });
    })
}

/// One line of a [`report`]: what happened, and what can be done about it.
#[derive(Clone, Copy, Debug)]
pub struct ReportRow<'a> {
    pub text: &'a str,
    /// The label of the button at the end of the line. `None` draws no button.
    pub action: Option<&'a str>,
}

/// An [`alert`] whose body is a list. Its lines scroll under the first paragraph (`body`).
#[derive(Clone, Copy, Debug)]
pub struct Report<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub rows: &'a [ReportRow<'a>],
    pub close_label: &'a str,
}

/// The dialog's answer, and the row whose button was pressed.
pub fn report(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    message: Report<'_>,
) -> (ConfirmResponse, Option<usize>) {
    let spec = DialogSpec {
        title: message.title,
        confirm_label: message.close_label,
        cancel_label: message.close_label,
        aside: None,
        variant: Variant::Default,
        enabled: true,
        confirm_enabled: true,
        single: true,
    };
    let mut pressed = None;
    let shown = modal(ctx, metrics, id, spec, true, |ui, room, _| {
        if room.width() <= 0.0 || room.height() <= 0.0 {
            return;
        }
        let mut body = ui.new_child(egui::UiBuilder::new().id_salt("report-body").max_rect(room));
        body.set_clip_rect(room);
        super::sheet::scroll_y(&mut body, "report-scroll", |ui| {
            // Room for the scroll bar, so it never lies over a button.
            let width = room.width() - metrics.space(space::MD);
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = metrics.space(space::XS);
            let theme = ui.theme();
            ui.add(egui::Label::new(
                egui::RichText::new(message.body)
                    .font(metrics.font(TextRole::Body))
                    .color(theme.text.soft),
            ));
            for (index, row) in message.rows.iter().enumerate() {
                let line = Vec2::new(width, metrics.px(size::CONTROL_SM));
                let (rect, _) = ui.allocate_exact_size(line, Sense::hover());
                let button = Rect::from_min_max(
                    Pos2::new(rect.right() - metrics.px(REPORT_ACTION_W), rect.top()),
                    rect.max,
                );
                let text = Rect::from_min_max(
                    rect.min,
                    Pos2::new(button.left() - metrics.space(space::SM), rect.bottom()),
                );
                let text = if row.action.is_some() { text } else { rect };
                draw::paint_text(
                    ui,
                    text,
                    row.text,
                    metrics.font(TextRole::Small),
                    theme.text.primary,
                    Align2::LEFT_CENTER,
                );
                ui.interact(
                    text,
                    ui.scope_id().with(("report-row", index)),
                    Sense::hover(),
                )
                .on_hover_text(row.text);
                let Some(action) = row.action else { continue };
                let mut at = super::place(ui, button, ("report-action", index));
                let shown = Button::new(action)
                    .variant(Variant::Outline)
                    .size(super::Size::Sm)
                    .width(Width::Fill)
                    .show(&mut at, metrics, "report-action");
                if shown.intent.is_some() {
                    pressed = Some(index);
                }
            }
        });
    });
    (shown, pressed)
}

/// A question answered with one line of text.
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
pub fn prompt(
    ctx: &egui::Context,
    metrics: Metrics,
    id: impl Hash + Debug,
    text: &mut String,
    question: Prompt<'_>,
) -> ConfirmResponse {
    let spec = DialogSpec {
        title: question.title,
        confirm_label: question.confirm_label,
        cancel_label: question.cancel_label,
        variant: Variant::Default,
        enabled: true,
        confirm_enabled: question.error.is_none(),
        single: false,
        aside: None,
    };
    let mut entered = false;
    let mut response = modal(ctx, metrics, id, spec, false, |ui, room, fresh| {
        let field = Field {
            label: question.label,
            help: None,
            error: question.error,
            inline: false,
            no_help: false,
        };
        let shown = field.show(
            ui,
            metrics,
            "field",
            room.width() / metrics.scale,
            size::CONTROL,
            |ui, control, invalid| {
                edit_in(
                    ui,
                    metrics,
                    control,
                    TextInput {
                        text,
                        hint: question.hint,
                        enabled: true,
                        on: false,
                        width: control.width() / metrics.scale,
                        password: false,
                        number: false,
                        focus: fresh,
                        select_all: false,
                        invalid,
                    },
                )
            },
        );
        entered = shown.inner.intent == Some(TextIntent::Committed);
    });
    if response.intent.is_none() && entered && question.error.is_none() {
        response.intent = Some(ConfirmIntent::Confirm);
    }
    response
}
