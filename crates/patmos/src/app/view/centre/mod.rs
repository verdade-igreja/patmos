//! Centre split. A song fills the bands; with no song open each band is a labelled placeholder.
//! A full-centre editor replaces all of them.

use eframe::egui::{self, Align2, Pos2, Rect};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics};

pub(super) mod graph;
mod song;

pub(crate) use song::lyric_job;
#[cfg(test)]
pub(crate) use song::preview_places;
pub(crate) use song::{
    Card as SongCard, ChipIn as SongChip, EditIn as SongEdit, GraphIn as SongGraph,
    Intent as SongIntent, ModelChoice as SongModel, Out as SongOut, Pictures as SongPictures,
    SongIn,
};

pub(super) struct Split {
    pub hint: Rect,
    pub slides: Rect,
    pub graph: Rect,
    pub preview: Rect,
}

pub(super) fn show_split(
    ui: &mut egui::Ui,
    split: Split,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    click_mode: &str,
    song: Option<&SongIn<'_>>,
) -> SongOut {
    let mut out = SongOut::empty();
    let hint = tr.t("shell-hint");
    let slides = tr.t("shell-slides");
    let graph = tr.t("shell-graph");
    let preview = tr.t("shell-preview");
    super::placeholder::show(
        ui,
        split.hint,
        metrics,
        enabled,
        &hint,
        "shell-hint",
        ui.theme().surface.bg,
    );
    paint_click_mode(ui, split.hint, metrics, click_mode);
    match song {
        Some(song) => {
            song::show_slides(ui, split.slides, metrics, tr, song, &mut out);
            song::show_graph(ui, split.graph, metrics, tr, song, &mut out);
            song::show_preview(ui, split.preview, metrics, tr, song, &mut out);
            // A busy centre draws the same picture, and nothing in it is acted on.
            if !enabled {
                out.intents.clear();
            }
        }
        None => {
            super::placeholder::show(
                ui,
                split.slides,
                metrics,
                enabled,
                &slides,
                "shell-slides",
                ui.theme().surface.bg,
            );
            super::placeholder::show(
                ui,
                split.graph,
                metrics,
                enabled,
                &graph,
                "shell-graph",
                ui.theme().surface.card,
            );
            super::placeholder::show(
                ui,
                split.preview,
                metrics,
                enabled,
                &preview,
                "shell-preview",
                ui.theme().surface.card,
            );
            paint_click_mode(ui, split.preview, metrics, click_mode);
        }
    }
    out
}

/// The click-mode sentence, on the right of the hint or the slide preview.
fn paint_click_mode(ui: &egui::Ui, host: Rect, metrics: Metrics, click_mode: &str) {
    if host.width() <= 0.0 || host.height() <= 0.0 || click_mode.is_empty() {
        return;
    }
    let pad = metrics.px(patmos_kit::space::MD);
    let text = Rect::from_min_max(
        Pos2::new(host.left() + host.width() * 0.32, host.top()),
        Pos2::new(host.right() - pad, host.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        text,
        click_mode,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        ui.theme().text.soft,
        Align2::RIGHT_CENTER,
    );
}

pub(super) fn show_editor(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, enabled: bool, tr: &Tr) {
    let label = tr.t("shell-editor");
    super::placeholder::show(
        ui,
        rect,
        metrics,
        enabled,
        &label,
        "shell-editor",
        ui.theme().surface.card,
    );
}
