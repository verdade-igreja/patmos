//! The notice bar.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::Metrics;
use super::draw::{self, ClickKind};
use super::tokens::{
    self, BORDER, EMPHASIS, GAP, NOTICE_H, PAD, PANEL, RADIUS, TEXT, TextRole, size,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeIntent {
    Close,
}

#[derive(Clone, Copy, Debug)]
pub struct Notice<'a> {
    pub text: &'a str,
    /// Accessibility label of the close button.
    pub close_label: &'a str,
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
        let state = draw::interact(
            ui,
            close,
            ui.scope_id().with("close"),
            notice.enabled,
            notice.close_label,
        );
        let colors = draw::face_state(notice.enabled, false, false, &state);
        draw::paint_state(ui, metrics, close, metrics.radius(RADIUS), &colors, &state);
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
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(NoticeIntent::Close),
            },
        }
    })
}
