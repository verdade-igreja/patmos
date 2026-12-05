//! A labelled rectangle clipped to itself, for a surface that has no content yet.

use eframe::egui::{self, Align2, Rect};
use patmos_kit::ThemeExt;

use patmos_kit::{self, Metrics};

pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    label: &str,
    salt: &str,
    fill: egui::Color32,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = egui::Vec2::ZERO;
    let _ = child.allocate_rect(rect, egui::Sense::hover());
    child.painter().rect(
        rect,
        egui::CornerRadius::ZERO,
        fill,
        egui::Stroke::new(1.0, ui.theme().border.subtle),
        egui::StrokeKind::Inside,
    );
    let pad = metrics.px(patmos_kit::space::MD);
    let text_rect = if rect.width() > pad * 2.0 {
        rect.shrink2(egui::vec2(pad, 0.0))
    } else {
        rect
    };
    let color = if enabled {
        ui.theme().text.primary
    } else {
        ui.theme().text.disabled
    };
    patmos_kit::paint_text(
        &child,
        text_rect,
        label,
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
        color,
        Align2::LEFT_CENTER,
    );
}
