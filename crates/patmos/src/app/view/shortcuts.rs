//! "Atalhos": every key, in four groups. The lines are [`SHORTCUTS`], so they follow the key
//! handling; a live video shows its own.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{Metrics, TextRole, ThemeExt, radius, size, space};

use crate::i18n::Tr;
use crate::shortcuts::{Group, SHORTCUTS};

/// One line, and a group's name over its lines.
const LINE_H: f32 = 22.0;
const TITLE_H: f32 = 28.0;
/// The room for a line's key caps, so the words start on one edge.
const CAPS_W: f32 = 150.0;

const COLUMNS: [[(Group, &str); 2]; 2] = [
    [
        (Group::Slides, "shortcuts-slides"),
        (Group::Find, "shortcuts-find"),
    ],
    [
        (Group::Screen, "shortcuts-screen"),
        (Group::Build, "shortcuts-build"),
    ],
];

/// What one group shows with this kind of item live: the caps and the words of each line.
pub(super) fn lines(group: Group, video: bool, tr: &Tr) -> Vec<(Vec<String>, String)> {
    let cmd = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    };
    SHORTCUTS
        .iter()
        .filter(|line| line.group == group)
        .filter_map(|line| {
            let what = if video { line.video } else { line.song }?;
            let caps = line
                .caps
                .iter()
                .map(|cap| {
                    cap.replace("{cmd}", cmd)
                        .replace("{space}", &tr.t("key-space"))
                })
                .collect();
            Some((caps, tr.t(what)))
        })
        .collect()
}

/// Paints the page's body. Returns every word's box, for the fit test.
pub(super) fn show(ui: &egui::Ui, body: Rect, metrics: Metrics, tr: &Tr, video: bool) -> Vec<Rect> {
    let area = body.shrink(metrics.space(space::LG));
    let mut boxes = Vec::new();
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return boxes;
    }
    let theme = ui.theme();
    let gap = metrics.space(space::XL);
    let column_w = (area.width() - gap) / 2.0;
    let font = metrics.font(TextRole::Small);
    let cap_font = metrics.strong(TextRole::Caption);
    let text = |rect: Rect, words: &str, font: egui::FontId, color| {
        patmos_kit::paint_text(ui, rect, words, font, color, Align2::LEFT_CENTER);
    };
    for (column, groups) in COLUMNS.iter().enumerate() {
        let left = area.left() + column as f32 * (column_w + gap);
        let mut top = area.top();
        for (group, title) in groups {
            let title_rect = Rect::from_min_size(
                Pos2::new(left, top),
                Vec2::new(column_w, metrics.px(TITLE_H)),
            );
            text(
                title_rect,
                &tr.t(title),
                metrics.strong(TextRole::Body),
                theme.emphasis,
            );
            top = title_rect.bottom();
            for (caps, what) in lines(*group, video, tr) {
                let line = Rect::from_min_size(
                    Pos2::new(left, top),
                    Vec2::new(column_w, metrics.px(LINE_H)),
                );
                let mut x = left;
                for cap in caps {
                    let width = ui
                        .painter()
                        .layout_no_wrap(cap.clone(), cap_font.clone(), theme.text.primary)
                        .size()
                        .x
                        + metrics.space(space::SM) * 2.0;
                    let rect = Rect::from_min_size(
                        Pos2::new(x, line.center().y - metrics.px(size::CAPTION_H) / 2.0),
                        Vec2::new(width, metrics.px(size::CAPTION_H)),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        metrics.radius(radius::SM),
                        Stroke::new(1.0, theme.text.muted),
                        StrokeKind::Inside,
                    );
                    patmos_kit::paint_text(
                        ui,
                        rect,
                        &cap,
                        cap_font.clone(),
                        theme.text.primary,
                        Align2::CENTER_CENTER,
                    );
                    boxes.push(rect);
                    x = rect.right() + metrics.space(space::XS);
                }
                let words_left = (left + metrics.px(CAPS_W)).max(x);
                let words = Rect::from_min_max(Pos2::new(words_left, line.top()), line.max);
                text(words, &what, font.clone(), theme.text.primary);
                let needed = ui
                    .painter()
                    .layout_no_wrap(what, font.clone(), theme.text.primary)
                    .size()
                    .x;
                boxes.push(Rect::from_min_size(
                    words.min,
                    Vec2::new(needed, words.height()),
                ));
                top = line.bottom();
            }
            top += metrics.space(space::LG);
        }
    }
    // Ticket 65: a clicker's forward and back are Page Down and Page Up.
    let note = Rect::from_min_max(
        Pos2::new(area.left(), area.bottom() - metrics.px(LINE_H)),
        area.max,
    );
    text(note, &tr.t("shortcuts-clicker"), font, theme.text.muted);
    boxes.push(note);
    boxes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 15-ux/30: at 1280x680 the middle column holds every line, in both languages.
    #[test]
    fn the_page_fits_without_scrolling_and_cuts_no_line() {
        let body = Rect::from_min_max(Pos2::new(252.0, 84.0), Pos2::new(976.0, 636.0));
        for lang in ["pt-BR", "en"] {
            for video in [false, true] {
                let tr = Tr::new(lang);
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
                let mut boxes = Vec::new();
                for _ in 0..2 {
                    ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        },
                        |ui| boxes = show(ui, body, Metrics::new(1.0), &tr, video),
                    )
                    .drop_without_applying_deltas();
                }
                assert!(boxes.len() > 20, "{lang} {video}: {}", boxes.len());
                let middle = body.center().x;
                for (at, one) in boxes.iter().enumerate() {
                    assert!(body.contains_rect(*one), "{lang} {video}: {one:?} leaves");
                    // The note at the bottom is as wide as the page.
                    if at + 1 < boxes.len() && one.left() < middle {
                        assert!(one.right() <= middle, "{lang} {video}: {one:?} crosses");
                    }
                }
            }
        }
    }
}
