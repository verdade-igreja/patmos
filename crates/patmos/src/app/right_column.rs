//! The live picture, the slide picture, the clear badge and the monitor caption.

mod graph;

use patmos_kit::ThemeExt;
use std::time::Instant;

use eframe::egui;
use patmos_core::{Clear, Fade};

use crate::i18n::Tr;
use crate::output;
use crate::session::preview_picture;

use super::shared::with_shared;

impl super::PatmosApp {
    /// The live picture in a rectangle the new frame already sized.
    pub(in crate::app) fn paint_live_at(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        fade: &Fade,
        clear: Clear,
    ) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let frames = with_shared(&self.shared, |shared| shared.video_frames.clone());
        let resolve = |key| self.playing_background(key);
        let template_of = |key| self.templates.lookup(key);
        let video = |item: i64| frames.get(&item);
        let frame_px = self.output_frame_px();
        let fit = output::FitSource {
            frame_px,
            key: &|key| self.encaixe_of_key(key),
            video: &|item| self.encaixe_of_item(item),
        };
        let now = Instant::now();
        crate::backdrop::paint_with(&self.backdrop.picture(), now, |generated| {
            output::paint_fade(
                &ui.painter_at(rect),
                rect,
                fade,
                now,
                &resolve,
                &template_of,
                &video,
                &fit,
                generated,
            );
        });
        let on_air = super::shared::on_air_frame(
            &self.shared,
            ui.ctx(),
            &[egui::ViewportId::ROOT],
            Instant::now(),
        );
        output::paint_announcements(&ui.painter_at(rect), rect, &on_air, Instant::now());
        if let Some(caption) = live_monitor_caption(&self.tr, self.live.is_some(), clear) {
            paint_monitor_caption(
                ui,
                rect,
                &caption,
                caption_sits_in_the_middle(self.live.is_some(), clear),
            );
        }
        monitor_frame(ui, rect);
    }

    /// One slide over the background and template of the selection, in a rectangle. No slide
    /// is the background alone, with `empty` as its caption when there is one.
    pub(in crate::app) fn paint_slide_at(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        slide: Option<&crate::session::PreviewSlide>,
        empty: Option<&str>,
    ) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let item = self.selection_item();
        let template = self.selection_template();
        let picture = preview_picture(slide, self.resolution_for(item).key, template.key);
        let resolve = |key| self.texture(key);
        let template_of = |key| self.templates.lookup(key);
        let frame_px = self.output_frame_px();
        let fit = output::FitSource {
            frame_px,
            key: &|key| self.encaixe_of_key(key),
            video: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
        };
        crate::backdrop::paint_with(&self.backdrop.picture(), Instant::now(), |generated| {
            output::paint(
                &ui.painter_at(rect),
                rect,
                &picture,
                1.0,
                &resolve,
                &template_of,
                &|_: i64| None,
                &fit,
                generated,
            );
        });
        if slide.is_none()
            && let Some(empty) = empty
        {
            paint_monitor_caption(ui, rect, empty, true);
        }
        monitor_frame(ui, rect);
    }
}

fn monitor_frame(ui: &egui::Ui, rect: egui::Rect) {
    ui.painter().rect_stroke(
        rect,
        2,
        egui::Stroke::new(1.0, ui.theme().border.subtle),
        egui::StrokeKind::Outside,
    );
}

/// Which clear flags are on, in the order black, text, background.
pub(in crate::app) fn clear_badge(tr: &Tr, clear: Clear) -> Option<String> {
    let mut parts = Vec::new();
    if clear.black {
        parts.push(tr.t("badge-black"));
    }
    if clear.text {
        parts.push(tr.t("badge-clear-text"));
    }
    if clear.background {
        parts.push(tr.t("badge-clear-background"));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(&tr.t("list-joiner")))
    }
}

/// Caption inside the live monitor. Nothing live says so; a clear flag names itself.
pub(in crate::app) fn live_monitor_caption(tr: &Tr, live: bool, clear: Clear) -> Option<String> {
    if !live {
        Some(tr.t("nothing-live"))
    } else {
        clear_badge(tr, clear)
    }
}

/// Centre the caption when the picture has no lyric. A cleared background still shows text,
/// so the caption sits at the bottom and leaves the lyric alone.
pub(in crate::app) fn caption_sits_in_the_middle(live: bool, clear: Clear) -> bool {
    !live || clear.black || clear.text
}

fn paint_monitor_caption(ui: &egui::Ui, rect: egui::Rect, text: &str, middle: bool) {
    if !ui.is_rect_visible(rect) || rect.width() < 8.0 || rect.height() < 8.0 {
        return;
    }
    let max_width = (rect.width() - 24.0).max(1.0);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = max_width;
    job.halign = egui::Align::Center;
    job.append(
        text,
        0.0,
        egui::text::TextFormat {
            font_id: egui::FontId::proportional(13.0),
            color: ui.theme().text.muted,
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    let top = if middle {
        rect.center().y - galley.size().y * 0.5
    } else {
        rect.bottom() - galley.size().y - 12.0
    };
    // A centred galley's origin is the horizontal centre of the text.
    let pos = egui::pos2(rect.center().x, top);
    let pad = egui::vec2(8.0, 4.0);
    ui.painter().rect_filled(
        galley.rect.translate(pos.to_vec2()).expand2(pad),
        6,
        ui.theme().surface.caption_plate,
    );
    ui.painter().galley(pos, galley, ui.theme().text.muted);
}
