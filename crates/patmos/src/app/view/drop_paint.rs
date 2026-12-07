//! The outline drawn on a place a file from the computer can land.
//!
//! Every valid place is stroked while a file is dragged. The one under the pointer is also
//! filled. The rectangle is chosen by the caller; this only paints it.

use eframe::egui::{self, Align2, CornerRadius, Rect, Stroke, StrokeKind};
use patmos_kit::{Metrics, ThemeExt};

pub(super) fn paint(ui: &egui::Ui, rect: Rect, metrics: Metrics, hot: bool, label: Option<&str>) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let painter = ui.painter().with_clip_rect(rect);
    if hot {
        painter.rect_filled(rect, CornerRadius::ZERO, ui.theme().drop_tint);
    }
    let border = metrics.px(patmos_kit::DROP_BORDER);
    let inner = rect.shrink(border * 0.5);
    // A landing line can be only the gap between rows. Shrinking that by the border would
    // leave nothing to stroke, so the outline stays on the line itself.
    let stroke_rect = if inner.width() > 0.0 && inner.height() > 0.0 {
        inner
    } else {
        rect
    };
    painter.rect_stroke(
        stroke_rect,
        CornerRadius::ZERO,
        Stroke::new(border, ui.theme().accent.base),
        StrokeKind::Inside,
    );
    if hot && let Some(label) = label {
        patmos_kit::paint_text(
            ui,
            rect,
            label,
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size())),
            ui.theme().text.primary,
            Align2::CENTER_CENTER,
        );
    }
}
