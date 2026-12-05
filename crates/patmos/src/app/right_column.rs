//! The live and preview pictures, the clear badge and the monitor caption.

mod graph;

use crate::kit::ThemeExt;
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
        let resolve = |key| self.texture(key);
        let template_of = |key| self.templates.lookup(key);
        let video = |item: i64| frames.get(&item);
        output::paint_fade(
            &ui.painter_at(rect),
            rect,
            fade,
            Instant::now(),
            &resolve,
            &template_of,
            &video,
        );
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
        output::paint(
            &ui.painter_at(rect),
            rect,
            &picture,
            1.0,
            &resolve,
            &template_of,
            &|_: i64| None,
        );
        if slide.is_none()
            && let Some(empty) = empty
        {
            paint_monitor_caption(ui, rect, empty, true);
        }
        monitor_frame(ui, rect);
    }

    /// The preview picture in a rectangle the new frame already sized.
    pub(in crate::app) fn paint_preview_at(&self, ui: &mut egui::Ui, rect: egui::Rect) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let item = self.selection_item();
        let template = self.selection_template();
        if let Some(deck) = self.selected_deck() {
            // A deck image is fitted on black. No texture yet leaves that black.
            ui.painter().rect_filled(rect, 0, egui::Color32::BLACK);
            let shown = self
                .preview
                .as_ref()
                .and_then(|slide| slide.row)
                .and_then(|index| deck.images.get(index).copied());
            if let Some(id) = shown {
                let texture = self
                    .texture(crate::background::media_background_key(id))
                    .or_else(|| self.thumb_textures.get(&id));
                if let Some(texture) = texture {
                    output::paint_letterboxed(&ui.painter_at(rect), rect, texture);
                }
            } else {
                paint_monitor_caption(ui, rect, &self.tr.t("preview-empty"), true);
            }
            monitor_frame(ui, rect);
            return;
        }
        if let Some(media) = self.selected_video_media() {
            // A selected video previews its thumbnail, letterboxed on black. Sending it
            // live opens the file at 0; this picture is not a frame from the player.
            ui.painter().rect_filled(rect, 0, egui::Color32::BLACK);
            if let Some(texture) = self.thumb_textures.get(&media) {
                output::paint_letterboxed(&ui.painter_at(rect), rect, texture);
            }
            monitor_frame(ui, rect);
            return;
        }
        let picture = preview_picture(
            self.preview.as_ref(),
            self.resolution_for(item).key,
            template.key,
        );
        let resolve = |key| self.texture(key);
        let template_of = |key| self.templates.lookup(key);
        output::paint(
            &ui.painter_at(rect),
            rect,
            &picture,
            1.0,
            &resolve,
            &template_of,
            &|_: i64| None,
        );
        if self.preview.is_none() {
            paint_monitor_caption(ui, rect, &self.tr.t("preview-empty"), true);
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
        egui::Color32::from_rgba_unmultiplied(0x0E, 0x10, 0x14, 180),
    );
    ui.painter().galley(pos, galley, ui.theme().text.muted);
}
