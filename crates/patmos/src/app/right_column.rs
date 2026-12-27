//! The live picture, the slide picture, the clear badge and the monitor caption.

mod graph;

use patmos_kit::{Metrics, TextRole, ThemeExt, space};
use std::time::Instant;

use eframe::egui::{self, Rect, Vec2};
use patmos_core::{Clear, Fade};

use crate::i18n::Tr;
use crate::output;
use crate::session::preview_picture;

use super::shared::with_shared;

impl super::PatmosApp {
    /// The live picture in a rectangle the new frame already sized.
    /// `program` is Programa: the shell draws its outline, and a closed projector dims the
    /// picture. The centre's video frame passes `program: false` and keeps its own frame.
    pub(in crate::app) fn paint_live_at(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        fade: &Fade,
        clear: Clear,
        program: bool,
        projection_open: bool,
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
        let picture = self.shown_backdrop();
        crate::backdrop::paint_with(&picture, now, |generated| {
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
        if !super::shared::with_shared(&self.shared, |shared| super::shared::output_blacked(shared))
        {
            output::paint_announcements(&ui.painter_at(rect), rect, &on_air, Instant::now());
        }
        let live = self.output_on_air();
        if program {
            let caption = live_monitor_caption(
                &self.tr,
                live,
                projection_open,
                clear,
                self.projector_gone(),
            );
            let metrics =
                super::view::window_metrics(ui.ctx().content_rect().size(), self.ui.state.size);
            let dim = !projection_open || self.projector_gone();
            let _ = paint_program_status(ui, rect, metrics, caption.as_deref(), dim);
        } else if let Some(caption) = centre_picture_caption(&self.tr, live, clear) {
            // The centre video keeps today's caption. Programa's badge is not on that frame.
            paint_monitor_caption(ui, rect, &caption, caption_sits_in_the_middle(live, clear));
        }
        if !program {
            monitor_frame(ui, rect);
        }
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
        let backdrop = self.shown_backdrop();
        crate::backdrop::paint_with(&backdrop, Instant::now(), |generated| {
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

impl super::PatmosApp {
    /// The live backdrop this window paints. Holds the previous one until the operator
    /// engine can draw the look that is live.
    fn shown_backdrop(&self) -> crate::backdrop::Picture {
        let wanted = self.backdrop.picture();
        let mut shown = self
            .backdrop_shown
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match &self.gpu {
            Some(gpu) => crate::backdrop::with_engine(gpu, |engine| shown.choose(&wanted, engine)),
            None => shown.choose(&wanted, None),
        }
    }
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

/// Caption on the centre video: nothing on air, otherwise the cleared flags. A background
/// cleared alone sits at the bottom so the lyric stays clear.
pub(in crate::app) fn centre_picture_caption(tr: &Tr, live: bool, clear: Clear) -> Option<String> {
    if !live {
        Some(tr.t("nothing-live"))
    } else {
        clear_badge(tr, clear)
    }
}

fn caption_sits_in_the_middle(live: bool, clear: Clear) -> bool {
    !live || clear.black || clear.text
}

/// Caption inside Programa, first match: the projector is closed, nothing is on air, black.
/// Text cleared and background cleared have no caption; the heading badge names them.
pub(in crate::app) fn live_monitor_caption(
    tr: &Tr,
    live: bool,
    projection_open: bool,
    clear: Clear,
    projector_gone: bool,
) -> Option<String> {
    if projector_gone {
        Some(tr.t("projector-disconnected"))
    } else if !projection_open {
        Some(tr.t("projection-off"))
    } else if !live {
        Some(tr.t("nothing-live"))
    } else if clear.black {
        Some(tr.t("badge-black"))
    } else {
        None
    }
}

/// Dims Programa when the projector is closed, then paints `caption` in the middle.
/// The plate, when a caption was painted.
pub(in crate::app) fn paint_program_status(
    ui: &egui::Ui,
    picture: Rect,
    metrics: Metrics,
    caption: Option<&str>,
    dim: bool,
) -> Option<Rect> {
    if picture.width() <= 0.0 || picture.height() <= 0.0 {
        return None;
    }
    let theme = ui.theme();
    if dim {
        ui.painter()
            .rect_filled(picture, 0, theme.surface.bg.gamma_multiply(0.9));
    }
    let caption = caption.filter(|text| !text.is_empty())?;
    let font = metrics.strong(TextRole::Body);
    let pad = metrics.space(space::SM);
    let room = (picture.width() - pad * 2.0).max(0.0);
    let fitted = patmos_kit::ellipsize(ui, caption, font.clone(), room);
    if fitted.is_empty() {
        return None;
    }
    let galley = ui
        .painter()
        .layout_no_wrap(fitted, font, theme.text.primary);
    let back = Rect::from_center_size(picture.center(), galley.size() + Vec2::new(pad * 2.0, pad));
    ui.painter().rect_filled(
        back,
        egui::CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
        theme.surface.scrim,
    );
    ui.painter().galley(
        back.center() - galley.size() * 0.5,
        galley,
        theme.text.primary,
    );
    Some(back)
}
