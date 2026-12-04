//! Notice bar, confirm dialog and editor frame.
//!
//! The dialog and the editor pin their buttons to a fixed rectangle. Content and long
//! titles are clipped, so they cannot move Salvar or Cancelar.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::Metrics;
use super::draw::{self, ClickKind};
use super::tokens::{
    self, BORDER, BUTTON_W, COMMAND_H, DIALOG_H, DIALOG_W, EMPHASIS, GAP, NOTICE_H, PAD, PANEL,
    RADIUS, RADIUS_LG, TEXT, TextRole, size, space,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeIntent {
    Close,
}

#[derive(Clone, Copy, Debug)]
pub struct Notice<'a> {
    pub text: &'a str,
    pub enabled: bool,
    /// Warning colours. The bar stays the same height.
    pub warning: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoticeResponse {
    pub rect: Rect,
    pub close: Rect,
    pub intent: Option<NoticeIntent>,
}

pub fn notice(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    notice: Notice<'_>,
) -> NoticeResponse {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(draw::width_of(ui), metrics.px(NOTICE_H));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let fill = if notice.warning {
            tokens::WARM_FILL
        } else {
            PANEL
        };
        let border = if notice.warning { EMPHASIS } else { BORDER };
        draw::paint_control(ui, rect, 0, fill, border);
        let side = metrics.px(size::CONTROL_SM);
        let close = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.px(PAD) - side,
                rect.center().y - side * 0.5,
            ),
            Vec2::splat(side),
        );
        let close_response = ui.interact(
            close,
            ui.scope_id().with("close"),
            draw::sense(notice.enabled),
        );
        let close_response = draw::hand(notice.enabled, close_response);
        let colors = draw::face(notice.enabled, false, false, close_response.hovered());
        draw::paint_control(
            ui,
            close,
            metrics.radius(RADIUS),
            colors.fill,
            colors.border,
        );
        draw::paint_text(
            ui,
            close,
            "×",
            metrics.strong(TextRole::Body),
            colors.text,
            Align2::CENTER_CENTER,
        );
        let text = Rect::from_min_max(
            Pos2::new(rect.left() + metrics.px(PAD), rect.top()),
            Pos2::new(close.left() - metrics.px(GAP), rect.bottom()),
        );
        draw::paint_text(
            ui,
            text,
            notice.text,
            metrics.font(TextRole::Body),
            if notice.enabled { TEXT } else { tokens::DIM },
            Align2::LEFT_CENTER,
        );
        NoticeResponse {
            rect,
            close,
            intent: match draw::click_kind(notice.enabled, &close_response) {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(NoticeIntent::Close),
            },
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmIntent {
    Confirm,
    Cancel,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConfirmResponse {
    pub rect: Rect,
    pub confirm: Rect,
    pub cancel: Rect,
    pub intent: Option<ConfirmIntent>,
}

pub fn confirm_dialog(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    dialog: ConfirmDialog<'_>,
) -> ConfirmResponse {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(DIALOG_W), metrics.px(DIALOG_H));
        let bounds = Rect::from_center_size(ui.max_rect().center(), size);
        let rect = ui.allocate_rect(bounds, egui::Sense::hover()).rect;
        draw::paint_control(ui, rect, metrics.radius(RADIUS_LG), tokens::CONTROL, BORDER);
        let pad = metrics.px(PAD);
        let button_w = metrics.px(BUTTON_W);
        let button_h = metrics.px(COMMAND_H);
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
            dialog.title,
            metrics.font(TextRole::Title),
            TEXT,
            Align2::LEFT_CENTER,
        );
        let body = Rect::from_min_max(
            Pos2::new(rect.left() + pad, title.bottom() + metrics.space(space::XS)),
            Pos2::new(rect.right() - pad, confirm.top() - metrics.px(GAP)),
        );
        draw::paint_text(
            ui,
            body,
            dialog.body,
            metrics.font(TextRole::Body),
            tokens::TEXT_SOFT,
            Align2::LEFT_TOP,
        );
        let cancel_intent = labeled_button(
            ui,
            metrics,
            ui.scope_id().with("cancel"),
            cancel,
            dialog.cancel_label,
            false,
            dialog.enabled,
        );
        let confirm_intent = labeled_button(
            ui,
            metrics,
            ui.scope_id().with("confirm"),
            confirm,
            dialog.confirm_label,
            dialog.confirm_on,
            dialog.enabled,
        );
        let intent = if dialog.enabled && confirm_intent {
            Some(ConfirmIntent::Confirm)
        } else if dialog.enabled && cancel_intent {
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
    })
}

fn labeled_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: egui::Id,
    rect: Rect,
    label: &str,
    on: bool,
    enabled: bool,
) -> bool {
    let response = ui.interact(rect, id, draw::sense(enabled));
    let response = draw::hand(enabled, response);
    let colors = draw::face(enabled, on, false, response.hovered());
    draw::paint_control(ui, rect, metrics.radius(RADIUS), colors.fill, colors.border);
    draw::paint_text(
        ui,
        rect.shrink2(Vec2::new(metrics.space(space::XS), 0.0)),
        label,
        metrics.font(TextRole::Small),
        colors.text,
        Align2::CENTER_CENTER,
    );
    matches!(
        draw::click_kind(enabled, &response),
        ClickKind::Single | ClickKind::Double
    )
}
