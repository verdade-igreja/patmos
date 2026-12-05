//! The notice bar.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{self, ui.theme().emphasis, TextRole, border, radius, size, space, surface, text};
use super::{Button, Metrics, Size, Width};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeIntent {
    Close,
    Action,
}

/// What a notice says about itself. Only colours differ: the bar keeps its height and red stays
/// with Close and Delete.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeTone {
    #[default]
    Info,
    Warning,
    Success,
}

#[derive(Clone, Copy, Debug)]
pub struct Notice<'a> {
    pub text: &'a str,
    /// Accessibility label of the close button.
    pub close_label: &'a str,
    pub enabled: bool,
    pub tone: NoticeTone,
    /// Label of an optional button left of the close button. The bar stays the same height.
    pub action: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoticeResponse {
    pub rect: Rect,
    pub close: Rect,
    pub action: Option<Rect>,
    pub intent: Option<NoticeIntent>,
}

pub fn notice(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    notice: Notice<'_>,
) -> NoticeResponse {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(draw::width_of(ui), metrics.px(size::ROW));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let (fill, border) = match notice.tone {
            NoticeTone::Info => (ui.theme().surface.panel, ui.theme().border.subtle),
            NoticeTone::Warning => (ui.theme().warm_fill, ui.theme().emphasis),
            NoticeTone::Success => (ui.theme().surface.panel, ui.theme().tones.positive.border()),
        };
        draw::paint_control(ui, rect, 0, fill, border);
        let side = metrics.px(size::CONTROL_SM);
        let close = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.px(space::MD) - side,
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
        let colors = super::buttons::lit_state(notice.enabled, false, false, &state);
        draw::paint_state(
            ui,
            metrics,
            close,
            metrics.radius(radius::MD),
            &colors,
            &state,
        );
        draw::paint_text(
            ui,
            close,
            "×",
            metrics.strong(TextRole::Body),
            colors.text,
            Align2::CENTER_CENTER,
        );
        let mut right = close.left() - metrics.px(space::SM);
        let mut action_rect = None;
        let mut action_pressed = false;
        if let Some(label) = notice.action {
            let width = Button::new(label)
                .size(Size::Sm)
                .width(Width::Fit)
                .fit_width(ui, metrics);
            let area = Rect::from_min_size(
                Pos2::new(right - width, rect.center().y - side * 0.5),
                Vec2::new(width, side),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("action")
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let pressed = Button::new(label)
                .size(Size::Sm)
                .width(Width::Fit)
                .enabled(notice.enabled)
                .show(&mut child, metrics, "action");
            action_pressed = pressed.intent.is_some();
            action_rect = Some(area);
            right = area.left() - metrics.px(space::SM);
        }
        let text = Rect::from_min_max(
            Pos2::new(rect.left() + metrics.px(space::MD), rect.top()),
            Pos2::new(right, rect.bottom()),
        );
        draw::paint_text(
            ui,
            text,
            notice.text,
            metrics.font(TextRole::Body),
            if notice.enabled {
                ui.theme().text.primary
            } else {
                ui.theme().text.disabled
            },
            Align2::LEFT_CENTER,
        );
        NoticeResponse {
            rect,
            close,
            action: action_rect,
            intent: if action_pressed {
                Some(NoticeIntent::Action)
            } else {
                match state.click() {
                    ClickKind::None => None,
                    ClickKind::Single | ClickKind::Double => Some(NoticeIntent::Close),
                }
            },
        }
    })
}
