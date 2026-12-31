//! The notice card and the progress bar.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{TextRole, radius, size, space};
use super::{Button, Icon, Metrics, Size, Variant, Width, paint_icon};

/// Room for "99 of 99" beside the buttons.
const COUNT_W: f32 = 64.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeIntent {
    Close,
    Action,
}

/// What a notice says about itself. Only colours differ: the card keeps its height and red stays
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
    /// A first line ending in "\n" is shown as the card's title.
    pub text: &'a str,
    /// Accessibility label of the close button.
    pub close_label: &'a str,
    pub enabled: bool,
    pub tone: NoticeTone,
    /// Label of an optional button across the bottom. The card stays the same height.
    pub action: Option<&'a str>,
    /// How many wait, such as "1 of 3". It stands left of the buttons.
    pub count: Option<&'a str>,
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
        let size = Vec2::new(draw::width_of(ui), metrics.px(size::NOTICE_CARD));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        // The card lies over the column: a click on it must not reach the rows under it.
        let body = ui.interact(rect, ui.scope_id().with("card"), egui::Sense::CLICK);
        let (fill, border) = match notice.tone {
            NoticeTone::Info => (ui.theme().surface.panel, ui.theme().border.control),
            NoticeTone::Warning => (ui.theme().warm_fill, ui.theme().emphasis),
            NoticeTone::Success => (ui.theme().surface.panel, ui.theme().tones.positive.border()),
        };
        draw::paint_control(ui, rect, metrics.radius(radius::MD), fill, border);
        let pad = metrics.px(space::MD);
        let side = metrics.px(size::CONTROL);
        let close = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.px(space::SM) - side,
                rect.top() + metrics.px(space::SM),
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
        // The count's room is kept with or without one, so the button never moves.
        let count_room = metrics.px(COUNT_W) + metrics.px(space::SM);
        let button = Rect::from_min_max(
            Pos2::new(
                rect.left() + pad,
                rect.bottom() - pad - metrics.px(size::CONTROL_SM),
            ),
            Pos2::new(rect.right() - pad - count_room, rect.bottom() - pad),
        );
        let mut action_rect = None;
        let mut action_pressed = false;
        if let Some(label) = notice.action {
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("action")
                    .max_rect(button)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let pressed = Button::new(label)
                .size(Size::Sm)
                .width(Width::Fill)
                .enabled(notice.enabled)
                .show(&mut child, metrics, "action");
            action_pressed = pressed.intent.is_some();
            action_rect = Some(pressed.rect);
        }
        let color = if notice.enabled {
            ui.theme().text.primary
        } else {
            ui.theme().text.disabled
        };
        let beside_close = close.left() - metrics.px(space::XS);
        let top = rect.top() + pad;
        let bottom = button.top() - metrics.px(space::SM);
        let mut left = rect.left() + pad;
        if notice.tone == NoticeTone::Warning {
            let area = Rect::from_min_size(
                Pos2::new(left, top),
                Vec2::splat(metrics.px(size::CONTROL_SM)),
            );
            let color = ui.theme().emphasis;
            paint_icon(ui, area, Icon::Warning, metrics, color);
            left = area.right() + metrics.px(space::XS);
        }
        let (detail, area) = match notice.text.split_once('\n') {
            Some((title, detail)) => {
                let line = Rect::from_min_max(
                    Pos2::new(left, top),
                    Pos2::new(beside_close, top + metrics.px(size::CONTROL_SM)),
                );
                let font = metrics.strong(TextRole::Body);
                draw::paint_text(ui, line, title, font, color, Align2::LEFT_CENTER);
                let area = Rect::from_min_max(
                    Pos2::new(rect.left() + pad, close.bottom() + metrics.px(space::XS)),
                    Pos2::new(rect.right() - pad, bottom),
                );
                (detail, area)
            }
            None => {
                let area =
                    Rect::from_min_max(Pos2::new(left, top), Pos2::new(beside_close, bottom));
                (notice.text, area)
            }
        };
        if draw::paint_wrapped(ui, area, detail, metrics.font(TextRole::Body), color) {
            body.on_hover_text(notice.text);
        }
        if let Some(count) = notice.count {
            let area = Rect::from_min_max(
                Pos2::new(rect.right() - pad - metrics.px(COUNT_W), button.top()),
                button.right_bottom() + Vec2::new(count_room, 0.0),
            );
            draw::paint_text(
                ui,
                area,
                count,
                metrics.font(TextRole::Small),
                ui.theme().text.muted,
                Align2::RIGHT_CENTER,
            );
        }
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

/// Work that takes a while: what it is doing, how far it is, and a button that stops it. One
/// row high.
#[derive(Clone, Copy, Debug)]
pub struct Progress<'a> {
    pub text: &'a str,
    /// 0 to 1.
    pub fraction: f32,
    pub cancel_label: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressResponse {
    pub rect: Rect,
    pub cancel: Rect,
    pub cancelled: bool,
}

/// Height of the filled line along the bottom of [`progress`].
const PROGRESS_LINE: f32 = space::XS;

pub fn progress(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    progress: Progress<'_>,
) -> ProgressResponse {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(draw::width_of(ui), metrics.px(size::ROW));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let (fill, border) = (ui.theme().surface.panel, ui.theme().border.subtle);
        draw::paint_control(ui, rect, 0, fill, border);
        let line = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - metrics.px(PROGRESS_LINE)),
            Vec2::new(
                rect.width() * progress.fraction.clamp(0.0, 1.0),
                metrics.px(PROGRESS_LINE),
            ),
        );
        ui.painter()
            .rect_filled(line, 0.0, ui.theme().tones.accent.fill);
        let width = Button::new(progress.cancel_label)
            .size(Size::Sm)
            .width(Width::Fit)
            .fit_width(ui, metrics);
        let side = metrics.px(size::CONTROL_SM);
        let cancel = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.px(space::MD) - width,
                rect.center().y - side * 0.5,
            ),
            Vec2::new(width, side),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("cancel")
                .max_rect(cancel)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let pressed = Button::new(progress.cancel_label)
            .size(Size::Sm)
            .width(Width::Fit)
            .variant(Variant::Secondary)
            .show(&mut child, metrics, "cancel");
        let text = Rect::from_min_max(
            Pos2::new(rect.left() + metrics.px(space::MD), rect.top()),
            Pos2::new(cancel.left() - metrics.px(space::SM), rect.bottom()),
        );
        let shown = draw::ellipsize(
            ui,
            progress.text,
            metrics.font(TextRole::Body),
            text.width(),
        );
        draw::paint_text(
            ui,
            text,
            &shown,
            metrics.font(TextRole::Body),
            ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
        ProgressResponse {
            rect,
            cancel,
            cancelled: pressed.intent.is_some(),
        }
    })
}
