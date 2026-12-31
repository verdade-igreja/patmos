//! Centre. A header sits on every kind. Under it a song is a slide grid, with the graph as a
//! band under the grid when that is on, and a deck is a card grid. A video, an image or an
//! announcement is one card. Nothing open is the header and one sentence. A full-centre
//! editor replaces all of them.

use eframe::egui::{self, Align2, Rect};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, TextRole};

pub(super) mod graph;
mod header;
pub(super) mod sections;
mod song;

pub(crate) use header::HEADER_H;
#[cfg(test)]
pub(crate) use header::one_click_on;
pub(super) use header::{AddIn, Heading, Out as HeaderOut, Shown, paint_hint, show as show_header};
#[cfg(feature = "design")]
pub(crate) use header::{CLICK_W, HINT_W, TILE};
#[cfg(feature = "design")]
pub(crate) use header::{set_hint_open, set_item_menu};

pub(crate) use sections::SectionKey;
pub(crate) use song::{
    BADGE_H, Card as SongCard, ChipIn as SongChip, EditIn as SongEdit, GraphIn as SongGraph,
    Intent as SongIntent, LINE_H, LIVE_STROKE, ModelChoice as SongModel, Out as SongOut,
    Pictures as SongPictures, SongIn, after_live,
};
#[cfg(feature = "design")]
pub(crate) use song::{HEADING_H, columns};
pub(crate) use song::{find_focused, lyric_job};

pub(super) struct Split {
    pub hint: Rect,
    pub slides: Rect,
    pub graph: Rect,
}

pub(super) fn show_split(
    ui: &mut egui::Ui,
    split: Split,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    song: Option<&SongIn<'_>>,
) -> SongOut {
    let mut out = SongOut::empty();
    match song {
        Some(song) => {
            song::show_slides(ui, split.slides, metrics, tr, song, &mut out);
            song::show_graph(ui, split.graph, metrics, song, &mut out);
            // A busy centre draws the same picture, and nothing in it is acted on.
            if !enabled {
                out.intents.clear();
            }
        }
        None => nothing(ui, split.hint, metrics, tr),
    }
    out
}

/// "Clique em um item do roteiro para abri-lo aqui.", centred in the body under the header.
fn nothing(ui: &egui::Ui, body: Rect, metrics: Metrics, tr: &Tr) {
    if body.width() <= 0.0 || body.height() <= 0.0 {
        return;
    }
    ui.painter()
        .rect_filled(body, egui::CornerRadius::ZERO, ui.theme().surface.bg);
    patmos_kit::paint_text(
        ui,
        body,
        &tr.t("centre-nothing-body"),
        metrics.font(TextRole::Body),
        ui.theme().text.muted,
        Align2::CENTER_CENTER,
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
