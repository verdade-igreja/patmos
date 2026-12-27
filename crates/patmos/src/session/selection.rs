//! Clicks that choose a slide: a row, a graph node, a chip, and the preview picture.

use patmos_core::{BackgroundKey, OutputState, Row, Song, TemplateKey};
use patmos_library::{ItemId, SongId};

/// What the operator is looking at: a run-order item, or a song that is not in the run order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Item(ItemId),
    Song(SongId),
}

/// A slide, chip or node click on the selection, before playback moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activation {
    /// The selection is already this run-order item. Show `row`.
    GoLive { item: ItemId, row: usize },
    /// A library song. Append it, then show `row` of the new item.
    AppendThenLive { song: SongId, row: usize },
    /// A library song with the run order locked, or one already on air this way. Show `row` and
    /// leave the run order as it is.
    LiveOutside { song: SongId, row: usize },
}

/// Where a graph-node click goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTarget {
    /// A row of the arrangement.
    Row(usize),
    /// The selection is live and the section has no later row: a detour.
    Detour(usize),
    /// The section has no row to show.
    Missing,
}

/// Slide click: a library song is appended, a run-order item goes live at `row`. `outside`: the
/// library song must not join the run order.
pub fn activate(selection: Selection, row: usize, outside: bool) -> Activation {
    match selection {
        Selection::Item(item) => Activation::GoLive { item, row },
        Selection::Song(song) if outside => Activation::LiveOutside { song, row },
        Selection::Song(song) => Activation::AppendThenLive { song, row },
    }
}

/// Graph node click.
///
/// `from` is the live row, or a detour's `left`, when the selection is the live item. `None`
/// means it is not: use the section's first row. A live selection with no later row is a detour.
pub fn node_target(rows: &[Row], from: Option<usize>, section: usize) -> NodeTarget {
    match from {
        Some(from) => rows
            .iter()
            .enumerate()
            .find_map(|(index, row)| {
                (index > from && row.first_of_step && row.section == Some(section)).then_some(index)
            })
            .map_or(NodeTarget::Detour(section), NodeTarget::Row),
        None => rows
            .iter()
            .position(|row| row.first_of_step && row.section == Some(section))
            .map_or(NodeTarget::Missing, NodeTarget::Row),
    }
}

/// The first row of one arrangement step.
pub fn chip_row(rows: &[Row], step: usize) -> Option<usize> {
    rows.iter()
        .position(|row| row.step == step && row.first_of_step)
}

/// What one click on a slide row, graph node or chip does.
///
/// With preview mode off, a click puts the slide on the output. With it on, a
/// click shows the slide on the preview monitor and the second click of a
/// double click puts it on the output. Keys never use this: they always move
/// the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEffect {
    Preview,
    Live,
}

/// `double_click` is the second click of a double click. The first click is not.
pub fn pointer_effect(preview_mode: bool, double_click: bool) -> PointerEffect {
    if preview_mode && !double_click {
        PointerEffect::Preview
    } else {
        PointerEffect::Live
    }
}

/// A slide on the preview monitor.
///
/// The monitor paints [`PreviewSlide::output`]: the text over `background`,
/// never black and never cleared. An empty `text` is an instrumental row
/// (background only). `row` is the slide-list row to outline. A detour is not
/// a row of the arrangement, so it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewSlide {
    pub row: Option<usize>,
    pub text: String,
}

impl PreviewSlide {
    /// The picture the preview monitor paints: the text over `background`, with `template`.
    ///
    /// Never black and never cleared. An empty text is the background alone.
    pub fn output(&self, background: BackgroundKey, template: TemplateKey) -> OutputState {
        OutputState::Show {
            text: Some(self.text.clone()).filter(|text| !text.is_empty()),
            background: Some(background),
            template,
        }
    }
}

/// The preview picture for `slide`, or the background alone when nothing is
/// previewed yet. Never [`OutputState::Black`].
pub fn preview_picture(
    slide: Option<&PreviewSlide>,
    background: BackgroundKey,
    template: TemplateKey,
) -> OutputState {
    match slide {
        Some(slide) => slide.output(background, template),
        None => OutputState::Show {
            text: None,
            background: Some(background),
            template,
        },
    }
}

/// The preview of one arrangement row. `None` when `index` is not a row.
pub fn preview_of_row(rows: &[Row], index: usize) -> Option<PreviewSlide> {
    let row = rows.get(index)?;
    Some(PreviewSlide {
        row: Some(index),
        text: row.text.clone(),
    })
}

/// The preview of a detour into `section`: its first slide, with no row to outline.
///
/// `max_lines` is the selection's template. `None` when that section has no slide. A double
/// click still sends `GoToSection`, which does nothing in that case.
pub fn preview_of_detour(song: &Song, section: usize, max_lines: usize) -> Option<PreviewSlide> {
    let text = song
        .sections
        .get(section)?
        .slides(max_lines)
        .into_iter()
        .next()?
        .text;
    Some(PreviewSlide { row: None, text })
}
