//! Outer regions and the centre split.
//!
//! `regions` is a pure function of the window, which regions are open, the scale, and what the
//! centre is showing. The menu bar is the top band. The run order is the left column. The fundos
//! strip runs from the roteiro to the window's right edge; the centre and the right column use
//! what is above it. The right column is Programa over the live rows. There is no rail and no
//! video bar. A song fills the centre under the header with the slide grid; the graph, when that
//! flag is on, is a band under the grid. A deck, video or image takes the whole centre; nothing
//! open is one hint. Floating panels sit on top and do not move those regions. The centre keeps
//! a header; the bands below it are what is open. A page ([`page::Page`]) covers the whole
//! middle column. The strip is not drawn then, and the right column goes back to full height.
//! Recording keeps the strip.

use eframe::egui::{self, CornerRadius, Pos2, Rect, Stroke, Vec2};
use patmos_library::Library;

use super::programa::Shown;
use super::{DESIGN_W, SizeChoice, window_metrics};
use crate::i18n::Tr;
use patmos_kit::{self, Metrics, ThemeExt};

use super::centre::{self, Split};
use super::floating::{self, Floating as FloatingState};
use super::{
    announcements, backgrounds, bg_preview, compare, edge, edit_deck, edit_file, library,
    live_rows, monitors, new_song, page, recording, run_order, run_setup, run_templates, settings,
    song_page, text_models, top_bar, viewer,
};

const SHEET_MARGIN: f32 = 48.0;

/// How big an opened window is. Small and medium stay their design size, centred, and only
/// shrink when the window cannot hold them. Big is the workspace: the window minus the margin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Span {
    /// A few controls: sound, the output monitor, diagnostics.
    Small,
    /// A form with notes or a short list. No topic asks for it; the sheet-size tests still do.
    #[allow(dead_code)]
    Medium,
    /// Lists, grids and editors.
    #[default]
    Big,
}

const SMALL_W: f32 = 520.0;
const SMALL_H: f32 = 400.0;
const MEDIUM_W: f32 = 840.0;
const MEDIUM_H: f32 = 600.0;

pub(super) const TOP_H: f32 = 36.0;
/// The bottom bar: the checklist under the run order, then the F-key commands.
pub(super) const BOTTOM_H: f32 = 44.0;
/// Run order column: `clamp(252 + (w − 1280) / 8, 252, 320)`, `w` in design points.
pub(super) const PANEL_MIN: f32 = 252.0;
const PANEL_MAX: f32 = 320.0;
const RIGHT_MIN: f32 = 304.0;
/// The right column holds Programa and the live rows, so it stops growing early.
const RIGHT_MAX: f32 = 384.0;
/// Design points of window width per point the run order and the right column grow above 1280.
const RIGHT_RATE: f32 = 8.0;
/// Picture height of a default 16:9 fundos tile, at scale 1. Same as the design.
pub(crate) const FUNDOS_PIC_H: f32 = 104.0;
/// Position bar under the fundos grid, at scale 1.
/// Centre keeps at least its header plus this, at scale 1.
const FUNDOS_CENTRE_MIN: f32 = 160.0;
/// Live rows under Programa keep at least this, at scale 1. Two rows at 1280×680 leave 36.
const FUNDOS_LIVE_ROWS_MIN: f32 = 36.0;
/// Saved rows choice, 1 to 4.
pub(crate) const FUNDOS_ROWS_MAX: u8 = 4;
/// Height of the progress bar's row.
const PROGRESS_H: f32 = 40.0;
/// The notice card's width when Programa is minimized and the column cannot hold it.
const NOTICE_W: f32 = 288.0;
const FLOAT_MARGIN: f32 = 24.0;
const SHEET_WIDE_W: f32 = 1120.0;
const SHEET_WIDE_H: f32 = 680.0;
/// The graph's share of the song body. It sits under the slide grid.
const SONG_SIDE: f32 = 0.3;

const KEY_PANEL: &str = "ui_panel";
const KEY_LIVE: &str = "ui_live_monitor";
const KEY_STRIP: &str = "ui_strip";
pub(crate) const KEY_FUNDOS: &str = "ui_fundos";
const KEY_GRAPH: &str = "ui_graph";

/// The column beside expanded Fundos, wide enough for a row of swatches, and what the grid
/// needs for the column to be beside it.
const SIDE_W: f32 = 340.0;
const STRIP_MIN_W: f32 = 600.0;

/// What the centre is showing. Outer regions ignore it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenItem {
    Nothing,
    Song,
    Deck,
    Video,
    /// A still image opened from the run order. Same centre as a deck or a video.
    Image,
    /// An announcement opened from the run order. Same centre as an image.
    Announcement,
}

/// What keeps the centre busy. Editors open as a [`Centre::page`], not as a busy state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Busy {
    None,
    /// Timing recording.
    Recording,
}

/// Saved visibility, plus the open item and whether a full-centre surface covers the centre.
///
/// The five `ui_*` keys and `preview` are the saved part. `open`, `busy` and `page` are not
/// saved: they are how the centre split hears about a song and about full-centre mode without
/// a second geometry function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Visibility {
    pub panel: bool,
    pub live_monitor: bool,
    pub strip: bool,
    pub graph: bool,
    pub fundos: bool,
    /// How many fundos rows the operator asked for, 1 to 4. The strip shows the lower of
    /// this and what fits. Saved as `ui_fundos_rows`.
    pub fundos_rows: u8,
    /// Existing session flag. Not written by [`Visibility::save`].
    pub preview: bool,
}

/// Item in the centre, or a surface that replaces the centre split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Centre {
    pub open: OpenItem,
    pub busy: Busy,
    pub page: bool,
    /// Fundos fills the middle column. Memory only: never saved, never starts on.
    pub fundos_expanded: bool,
}

impl Centre {
    fn replaces_centre(self) -> bool {
        self.page || matches!(self.busy, Busy::Recording)
    }

    fn fundos_fills_middle(self) -> bool {
        self.fundos_expanded && !self.page && !matches!(self.busy, Busy::Recording)
    }
}

/// Whole enabled flags for the regions, from what keeps the centre busy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RegionFlags {
    pub top: bool,
    pub panel: bool,
    pub centre: bool,
    pub monitors: bool,
    pub video: bool,
    pub editor: bool,
}

impl RegionFlags {
    /// Rail and monitors stay usable. The editor surface stays usable because it is the busy
    /// centre. Top-bar commands stay up during an edit and turn off while recording. The panel
    /// and the centre split turn off whenever the centre is busy. `video` is that coarse switch;
    /// the video bar does not read it, so volume and mute stay on while recording.
    pub(super) fn from_busy(busy: Busy) -> Self {
        let idle = matches!(busy, Busy::None);
        let recording = matches!(busy, Busy::Recording);
        Self {
            top: !recording,
            panel: idle,
            centre: idle,
            monitors: true,
            video: !recording,
            editor: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Regions {
    pub window: Rect,
    pub top: Rect,
    /// The bottom bar, the full width under everything else.
    pub bottom: Rect,
    /// Kept at zero width. The mock has no rail.
    pub rail: Rect,
    pub panel: Rect,
    pub run_order: Rect,
    pub topic: Rect,
    pub sheet: Rect,
    pub centre: Rect,
    /// The centre's header. Zero while a recording or a page replaces the centre.
    pub header: Rect,
    /// The centre under the header when nothing is open.
    pub hint: Rect,
    pub slides: Rect,
    pub graph: Rect,
    pub preview: Rect,
    pub viewer: Rect,
    /// The notice card, over the bottom of the right column. It does not take space from the
    /// split.
    pub notice: Rect,
    /// The progress bar, over the bottom of the middle column. It takes no space either.
    pub progress: Rect,
    pub monitors: Rect,
    /// Programa, on top of the right column, as tall as the column's width needs.
    pub live_monitor: Rect,
    /// The live item as text rows (05-song/05): from Programa's bottom to the column's bottom.
    pub live_rows: Rect,
    /// Fundos, from the roteiro to the window's right edge, under the centre and the right
    /// column. Open, the height follows the shown rows (180 at one row, scale 1). Folded, it
    /// is the header row plus padding. Zero while a page is open.
    pub fundos: Rect,
    /// Kept at zero size. The viewer holds these controls.
    pub video_bar: Rect,
    /// The whole centre while recording; the middle column at full height while a page is open.
    pub editor: Rect,
    /// Fundos fills the middle column. The centre slides are hidden under it.
    pub fundos_expanded: bool,
}

/// Floating panels. Each is zero unless its flag is set. They do not move the regions under them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Floating {
    pub topic: bool,
    pub topic_span: Span,
    pub sheet: bool,
    pub sheet_span: Span,
}

impl Visibility {
    /// Missing keys use the defaults (panel, "Ao vivo", the strip and fundos on, the graph off).
    /// A value other than `"1"` or `"0"`, and a failed read, do too, and are logged.
    /// `preview` is the session's preview mode, not a `ui_*` key.
    pub(crate) fn load(library: &Library, preview: bool) -> Self {
        Self {
            panel: flag(library, KEY_PANEL, true),
            live_monitor: flag(library, KEY_LIVE, true),
            strip: flag(library, KEY_STRIP, true),
            graph: flag(library, KEY_GRAPH, false),
            fundos: flag(library, KEY_FUNDOS, true),
            fundos_rows: 1,
            preview,
        }
    }

    /// The five `ui_*` keys and their stored text. Preview mode stays on the session.
    pub(crate) fn entries(&self) -> [(&'static str, String); 5] {
        let bit = |on| String::from(if on { "1" } else { "0" });
        [
            (KEY_PANEL, bit(self.panel)),
            (KEY_LIVE, bit(self.live_monitor)),
            (KEY_STRIP, bit(self.strip)),
            (KEY_GRAPH, bit(self.graph)),
            (KEY_FUNDOS, bit(self.fundos)),
        ]
    }
}

fn flag(library: &Library, key: &str, default: bool) -> bool {
    match library.setting(key) {
        Ok(None) => default,
        Ok(Some(value)) => match value.as_str() {
            "1" => true,
            "0" => false,
            other => {
                log::warn!("{key}: expected 0 or 1, found {other:?}; using the default");
                default
            }
        },
        Err(err) => {
            log::warn!("{key}: {err}; using the default");
            default
        }
    }
}

/// Every region of the operator window, in points.
///
/// `centre` says what the centre is showing. The graph flag in `visibility` decides whether a
/// song keeps a graph band; the other saved flags size the columns around the centre.
// The frame calls `layout` with the open floating panels. This is the same layout with none open.
#[cfg(test)]
pub(crate) fn regions(
    window: Rect,
    visibility: Visibility,
    metrics: Metrics,
    centre_mode: Centre,
) -> Regions {
    layout(
        window,
        visibility,
        metrics,
        centre_mode,
        Floating::default(),
    )
}

pub(super) fn layout(
    window: Rect,
    visibility: Visibility,
    metrics: Metrics,
    centre_mode: Centre,
    floating: Floating,
) -> Regions {
    let metrics = Metrics::new(metrics.scale);
    let top = Rect::from_min_size(window.min, Vec2::new(window.width(), metrics.px(TOP_H)));
    let bottom_h = metrics
        .px(BOTTOM_H)
        .min((window.height() - top.height()).max(0.0));
    let bottom = Rect::from_min_max(
        Pos2::new(window.left(), window.bottom() - bottom_h),
        window.right_bottom(),
    );
    let body = Rect::from_min_max(top.left_bottom(), bottom.right_top());
    let rail = Rect::from_min_size(body.min, Vec2::ZERO);
    // A minimized panel is a narrow bar ([`edge`]).
    let edge_w = metrics.px(edge::EDGE_W);
    let panel_w = if visibility.panel {
        column_width(window.width(), metrics, PANEL_MIN, PANEL_MAX)
    } else {
        edge_w
    };
    let panel = Rect::from_min_size(body.min, Vec2::new(panel_w, body.height()));
    let monitor_w = if visibility.live_monitor {
        column_width(window.width(), metrics, RIGHT_MIN, RIGHT_MAX)
    } else {
        edge_w
    };
    // Everything right of the roteiro. The strip is cut from this first, then the centre and
    // the right column are measured in what is left. A page hides the strip, so the cut is
    // skipped and the right column keeps the body's full height.
    let rest = Rect::from_min_max(panel.right_top(), body.right_bottom());
    let (above, mut fundos) = split_fundos(window, rest, visibility, metrics);
    let expanded = centre_mode.fundos_fills_middle() && visibility.fundos;
    // A page or the expanded panel takes the middle column at full height, so the right
    // column keeps the body's full height and the strip is not cut from `rest`.
    let column_area = if centre_mode.page || expanded {
        rest
    } else {
        above
    };
    let monitors = Rect::from_min_size(
        Pos2::new(column_area.right() - monitor_w, column_area.top()),
        Vec2::new(monitor_w, column_area.height()),
    );
    let centre_right = monitors.left().max(panel.right());
    let centre = if expanded {
        Rect::from_min_max(panel.right_top(), Pos2::new(centre_right, body.bottom()))
    } else {
        Rect::from_min_max(panel.right_top(), Pos2::new(centre_right, above.bottom()))
    };
    let middle = Rect::from_min_max(panel.right_top(), Pos2::new(centre_right, body.bottom()));
    if centre_mode.page {
        fundos = zero_at(fundos.min);
    } else if expanded {
        fundos = middle;
    }
    let (live_monitor, live_rows) = split_monitors(monitors, visibility, metrics);
    let centre_parts = split_centre(centre, centre_mode, visibility, metrics);
    let (topic, sheet) = place_floating(window, metrics, floating);
    // A page and the expanded Fundos are the middle column at full height.
    let under = if centre_mode.page || expanded {
        middle
    } else {
        centre
    };
    let progress = bottom_row(under, metrics.px(PROGRESS_H));
    let notice = notice_rect(monitors, visibility, metrics);
    Regions {
        window,
        top,
        bottom,
        rail,
        panel,
        run_order: if visibility.panel {
            panel
        } else {
            zero_at(panel.min)
        },
        topic,
        sheet,
        centre,
        header: centre_parts.header,
        hint: centre_parts.hint,
        slides: centre_parts.slides,
        graph: centre_parts.graph,
        preview: centre_parts.preview,
        viewer: centre_parts.viewer,
        notice,
        progress,
        monitors,
        live_monitor,
        live_rows,
        fundos,
        video_bar: Rect::from_min_size(window.left_bottom(), Vec2::ZERO),
        // A page is the middle column at full height. The strip is not drawn under it.
        editor: if centre_mode.page {
            middle
        } else {
            centre_parts.editor
        },
        fundos_expanded: expanded,
    }
}

/// `clamp(min + (width / scale − 1280) / 8, min, max)`, in points.
fn column_width(window_width: f32, metrics: Metrics, min: f32, max: f32) -> f32 {
    let design_w = window_width / metrics.scale;
    metrics.px((min + (design_w - DESIGN_W) / RIGHT_RATE).clamp(min, max))
}

/// Height of the open fundos strip for `rows` shown rows, at this scale.
pub(crate) fn fundos_strip_height(metrics: Metrics, rows: usize) -> f32 {
    let rows = rows.max(1);
    let header = metrics.px(patmos_kit::size::CONTROL);
    let row = metrics.px(FUNDOS_PIC_H) + metrics.px(patmos_kit::size::CAPTION_H);
    let grid =
        row * rows as f32 + metrics.space(patmos_kit::space::SM) * (rows.saturating_sub(1) as f32);
    metrics.space(patmos_kit::space::MD) * 2.0
        + header
        + metrics.space(patmos_kit::space::SM)
        + grid
        + metrics.space(patmos_kit::space::XS)
}

/// How many rows fit before the centre or Programa would go under its minimum.
pub(crate) fn fundos_rows_that_fit(
    window: Rect,
    body_h: f32,
    visibility: Visibility,
    metrics: Metrics,
) -> usize {
    let centre_min = metrics.px(FUNDOS_CENTRE_MIN);
    let live_min = metrics.px(FUNDOS_LIVE_ROWS_MIN);
    let programa_h = if visibility.live_monitor {
        let monitor_w = column_width(window.width(), metrics, RIGHT_MIN, RIGHT_MAX);
        super::monitors::live_slot_height(monitor_w, metrics)
    } else {
        0.0
    };
    let mut best = 1;
    for rows in 1..=FUNDOS_ROWS_MAX as usize {
        let strip = fundos_strip_height(metrics, rows);
        let centre = body_h - strip;
        let live = body_h - programa_h - strip;
        let live_ok = !visibility.live_monitor || live + 0.5 >= live_min;
        if centre + 0.5 >= centre_min && live_ok {
            best = rows;
        }
    }
    best
}

/// Shown rows: the saved choice, capped by what fits.
pub(crate) fn fundos_shown_rows(
    window: Rect,
    body_h: f32,
    visibility: Visibility,
    metrics: Metrics,
) -> usize {
    let asked = visibility.fundos_rows.clamp(1, FUNDOS_ROWS_MAX) as usize;
    asked.min(fundos_rows_that_fit(window, body_h, visibility, metrics))
}

/// What is left above the strip, and the fundos strip along the bottom of `rest` (everything
/// right of the roteiro). Open, the strip is as tall as the shown rows. Folded, it is the
/// header row plus padding.
fn split_fundos(
    window: Rect,
    rest: Rect,
    visibility: Visibility,
    metrics: Metrics,
) -> (Rect, Rect) {
    let wanted = if visibility.fundos {
        fundos_strip_height(
            metrics,
            fundos_shown_rows(window, rest.height(), visibility, metrics),
        )
    } else {
        metrics.space(patmos_kit::space::MD) * 2.0 + metrics.px(patmos_kit::size::CONTROL)
    };
    let strip_h = wanted.clamp(0.0, rest.height().max(0.0));
    let fundos = Rect::from_min_max(Pos2::new(rest.left(), rest.bottom() - strip_h), rest.max);
    let above = Rect::from_min_max(rest.min, Pos2::new(rest.right(), fundos.top()));
    (above, fundos)
}

/// Programa on top, as tall as its width needs, and the live rows under it, down to the
/// column's bottom. The rows are zero when nothing is left under Programa.
fn split_monitors(column: Rect, visibility: Visibility, metrics: Metrics) -> (Rect, Rect) {
    if !visibility.live_monitor || column.width() <= 0.0 {
        let at = column.min;
        return (zero_at(at), zero_at(at));
    }
    let height = monitors::live_slot_height(column.width(), metrics).max(0.0);
    let live_h = height.min(column.height()).max(0.0);
    let live = Rect::from_min_size(column.min, Vec2::new(column.width(), live_h));
    let rows = Rect::from_min_max(Pos2::new(column.left(), live.bottom()), column.max);
    let rows = if height > 0.0 && rows.height() > 0.0 {
        rows
    } else {
        zero_at(rows.min)
    };
    (live, rows)
}

struct CentreParts {
    header: Rect,
    hint: Rect,
    slides: Rect,
    graph: Rect,
    preview: Rect,
    viewer: Rect,
    editor: Rect,
}

fn split_centre(
    centre: Rect,
    centre_mode: Centre,
    visibility: Visibility,
    metrics: Metrics,
) -> CentreParts {
    let gone = zero_at(centre.min);
    let mut parts = CentreParts {
        header: gone,
        hint: gone,
        slides: gone,
        graph: gone,
        preview: gone,
        viewer: gone,
        editor: gone,
    };
    if centre_mode.replaces_centre() {
        parts.editor = centre;
        return parts;
    }
    if centre_mode.fundos_fills_middle() {
        return parts;
    }
    let header_h = metrics
        .px(centre::HEADER_H)
        .clamp(0.0, centre.height().max(0.0));
    parts.header = Rect::from_min_size(centre.min, Vec2::new(centre.width(), header_h));
    let body = Rect::from_min_max(
        Pos2::new(centre.left(), centre.top() + header_h),
        centre.max,
    );
    match centre_mode.open {
        OpenItem::Song => {
            // The preview band is gone. A zero rect keeps the field, and tiling skips it.
            parts.preview = zero_at(body.min);
            if visibility.graph {
                let graph_h = (body.height() * SONG_SIDE)
                    .round()
                    .clamp(0.0, body.height());
                let slides_h = (body.height() - graph_h).max(0.0);
                parts.slides = Rect::from_min_size(body.min, Vec2::new(body.width(), slides_h));
                parts.graph = Rect::from_min_size(
                    Pos2::new(body.left(), body.top() + slides_h),
                    Vec2::new(body.width(), graph_h),
                );
            } else {
                parts.slides = body;
                parts.graph = zero_at(body.min);
            }
        }
        OpenItem::Deck | OpenItem::Video | OpenItem::Image | OpenItem::Announcement => {
            parts.viewer = body
        }
        OpenItem::Nothing => parts.hint = body,
    }
    parts
}

fn place_floating(window: Rect, metrics: Metrics, flags: Floating) -> (Rect, Rect) {
    let zero = zero_at(window.min);
    let topic = if flags.topic {
        span_rect(window, metrics, flags.topic_span)
    } else {
        zero
    };
    let sheet = if flags.sheet {
        span_rect(window, metrics, flags.sheet_span)
    } else {
        zero
    };
    (topic, sheet)
}

/// The rectangle of a [`Span`], centred on `window`.
fn span_rect(window: Rect, metrics: Metrics, span: Span) -> Rect {
    match span {
        Span::Small => fitted(window, metrics, SMALL_W, SMALL_H),
        Span::Medium => fitted(window, metrics, MEDIUM_W, MEDIUM_H),
        Span::Big => work_sheet(window, metrics, SHEET_WIDE_W, SHEET_WIDE_H),
    }
}

/// A big sheet: the window minus [`SHEET_MARGIN`] on every side, centred. It is never smaller
/// than the old design-sized panel (`design_w` by `design_h`, shrunk to keep a 24px margin), which
/// matters only on a small window. A function of the window and the scale, nothing else.
fn work_sheet(window: Rect, metrics: Metrics, design_w: f32, design_h: f32) -> Rect {
    let old = fitted(window, metrics, design_w, design_h);
    let margin = metrics.px(SHEET_MARGIN);
    let width = (window.width() - margin * 2.0).max(old.width());
    let height = (window.height() - margin * 2.0).max(old.height());
    let x = window.left() + ((window.width() - width) * 0.5).round();
    let y = window.top() + ((window.height() - height) * 0.5).round();
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height))
}

/// A design-sized panel, centred, and shrunk so a 24px margin remains on a small window. This is
/// the floor of [`work_sheet`].
fn fitted(window: Rect, metrics: Metrics, design_w: f32, design_h: f32) -> Rect {
    let margin = metrics.px(FLOAT_MARGIN);
    let width = metrics
        .px(design_w)
        .min((window.width() - margin * 2.0).max(0.0));
    let height = metrics
        .px(design_h)
        .min((window.height() - margin * 2.0).max(0.0));
    let x = window.left() + ((window.width() - width) * 0.5).round();
    let y = window.top() + ((window.height() - height) * 0.5).round();
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height))
}

/// The sheet over the panels, for the tests of what is drawn in it.
#[cfg(any(test, feature = "design"))]
pub(crate) fn sheet_rect(window: Rect, metrics: Metrics) -> Rect {
    span_rect(window, metrics, Span::Big)
}

/// Which floating region a fit test wants the body of.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) enum Slot {
    Topic,
    SheetWide,
}

/// The body rectangle (inside title row and padding) a panel of `slot` gives its content in a
/// window of `size`, and the metrics of that window. What the fit tests draw into.
#[cfg(test)]
pub(super) fn body_of(size: Vec2, slot: Slot) -> (Rect, Metrics) {
    let window = Rect::from_min_size(Pos2::ZERO, size);
    let metrics = window_metrics(size, SizeChoice::Auto);
    let (topic, wide) = place_floating(
        window,
        metrics,
        Floating {
            topic: true,
            topic_span: Span::Big,
            sheet: true,
            sheet_span: Span::Big,
        },
    );
    let panel = match slot {
        Slot::Topic => topic,
        Slot::SheetWide => wide,
    };
    (patmos_kit::sheet_parts(panel, metrics).2, metrics)
}

fn zero_at(origin: Pos2) -> Rect {
    Rect::from_min_size(origin, Vec2::ZERO)
}

fn notice_rect(monitors: Rect, visibility: Visibility, metrics: Metrics) -> Rect {
    let pad = metrics.space(patmos_kit::space::SM);
    let (right, width) = if visibility.live_monitor {
        (monitors.right() - pad, monitors.width() - 2.0 * pad)
    } else {
        (monitors.left() - pad, metrics.px(NOTICE_W))
    };
    let bottom = monitors.bottom() - pad;
    let top = (bottom - metrics.px(patmos_kit::size::NOTICE_CARD)).max(monitors.top());
    Rect::from_min_max(Pos2::new(right - width, top), Pos2::new(right, bottom))
}

fn bottom_row(centre: Rect, height: f32) -> Rect {
    let top = (centre.bottom() - height).max(centre.top());
    Rect::from_min_max(
        Pos2::new(centre.left(), top),
        Pos2::new(centre.right(), centre.bottom().max(top)),
    )
}

/// The centre's rectangle with nothing floating: for the part 03 design screen, which paints
/// its draft centre over it.
#[cfg(feature = "design")]
pub(crate) fn centre_rect(window: Rect, visibility: Visibility, centre: Centre) -> Rect {
    let metrics = window_metrics(window.size(), SizeChoice::Auto);
    layout(window, visibility, metrics, centre, Floating::default()).centre
}

/// The right column and the Fundos strip with nothing floating: for the part 04 design
/// screen, which paints its draft over them.
#[cfg(feature = "design")]
pub(crate) fn column_and_strip_rects(
    window: Rect,
    visibility: Visibility,
    centre: Centre,
) -> (Rect, Rect) {
    let metrics = window_metrics(window.size(), SizeChoice::Auto);
    let laid = layout(window, visibility, metrics, centre, Floating::default());
    (laid.monitors, laid.fundos)
}

/// What every region of the frame draws this frame.
pub(crate) struct FrameIn<'a> {
    /// The search of everything, while it is open.
    pub find_any: Option<super::find_any::State<'a>>,
    pub bar: top_bar::BarState<'a>,
    pub notice: Option<&'a str>,
    pub notice_warning: bool,
    /// "1 de 3" when more notices wait.
    pub notice_count: Option<&'a str>,
    /// "Adicionar em <seção>", when what is open is outside the run order.
    pub add_in: Option<&'a str>,
    /// Where the operator put Programa.
    pub programa: super::programa::Programa,
    /// The look beside expanded Fundos.
    pub fundo_side: Option<&'a super::fundo::PluginsIn>,
    /// Label of the notice bar's action, when the notice has one.
    pub notice_action: Option<&'a str>,
    /// An import or another long job: its words and how far it is, from 0 to 1.
    pub progress: Option<(&'a str, f32)>,
    pub monitors: monitors::State<'a>,
    /// The live item as rows, under Programa. `None` when nothing is live.
    pub live_rows: Option<live_rows::State>,
    /// The media row opened in the centre, when there is one.
    pub viewer: Option<viewer::State<'a>>,
    /// Floating panels that are open. Each sits over a dimmed backdrop.
    pub floating: FloatingState,
    /// What the Configurações page in the topic panel shows, when one is open.
    pub settings: Option<settings::Page>,
    /// The grouped list beside that page. Drawn whenever a settings topic is open.
    pub settings_nav: Option<settings::Nav>,
    /// "Desfazer" of the pages of Configurações has something to give back.
    pub settings_can_undo: bool,
    /// The stored size choice. The window never draws above scale 1 (`window_metrics`).
    pub size_choice: SizeChoice,
    /// The page of the "Roteiro" topic, when one is open.
    pub setup: Option<run_setup::Page>,
    /// The fundo animado sheet: the Plugins page with its editor, when that sheet is open.
    pub fundo: Option<super::fundo::PluginsIn>,
    /// The text models sheet, when it is open.
    pub text_models: Option<text_models::State<'a>>,
    /// The library page (Músicas, Slides, Mídia) of the topic panel, when one is open.
    pub library: Option<library::State<'a>>,
    /// The page over the middle column, when one is open. Its content is `song_editor` or
    /// `arrangement`.
    pub page: Option<page::Page>,
    /// The song editor page, when it is open.
    /// The song page, when it is open.
    pub song_page: Option<song_page::State<'a>>,
    pub new_song: Option<new_song::State<'a>>,
    pub compare: Option<compare::State<'a>>,
    pub edit_file: Option<edit_file::State<'a>>,
    pub edit_deck: Option<edit_deck::State<'a>>,
    pub edit_fundo: Option<&'a super::PluginsIn>,
    /// A confirmation dialog is open over the floating panels.
    pub dialog: bool,
    /// The run-order column.
    pub run_order: run_order::State<'a>,
    /// Run-order id of the item the centre has open, when that item is a row.
    /// `None` with nothing open and for a library song. The header's "⋯" is enabled
    /// only when this is the selected row; otherwise the button stays dimmed.
    pub open_item: Option<i64>,
    /// The first steps of a new install, drawn while nothing is open.
    pub start: Option<super::start::State<'a>>,
    /// The song open in the centre, when there is one.
    pub song: Option<centre::SongIn<'a>>,
    /// The backgrounds panel, drawn in the fundos strip. Its contents stay as they are until
    /// the strip is redrawn.
    pub backgrounds: backgrounds::State<'a>,
    /// The background video player, when "Pré-visualizar" opened one.
    pub bg_preview: Option<bg_preview::State<'a>>,
    /// Timing recording, when it is open: it fills the centre.
    pub recording: Option<recording::State<'a>>,
}

pub(crate) struct FrameOut {
    pub find_any: Vec<super::find_any::Intent>,
    pub intents: Vec<top_bar::Intent>,
    pub viewer: Vec<viewer::Intent>,
    /// Where the live video's frame goes, when the viewer asked for it.
    pub viewer_frame: Option<Rect>,
    pub notice_closed: bool,
    /// The notice bar's action was clicked.
    pub notice_action: bool,
    /// The pointer is on the notice bar, which holds its time.
    pub notice_hovered: bool,
    /// "Adicionar em <seção>" on the centre header.
    pub add_outside: bool,
    /// What was asked beside expanded Fundos.
    pub fundo_side: Vec<super::settings::Intent>,
    /// "Cancelar" on the progress bar.
    pub progress_cancelled: bool,
    pub live_picture: Option<Rect>,
    /// Programa floats: the caller draws the window after its own pictures.
    pub floating_programa: Option<super::programa::Floating>,
    pub programa: Vec<super::programa::Intent>,
    /// A row under Programa was clicked.
    pub live_rows: Vec<live_rows::Intent>,
    pub floating: Vec<floating::Intent>,
    pub settings: Vec<settings::Intent>,
    pub announcements: Vec<announcements::Intent>,
    pub setup: Vec<run_setup::Intent>,
    pub text_models: Vec<text_models::Intent>,
    pub library: Vec<library::Intent>,
    /// Rows side by side in the library's list; 0 when it is not drawn.
    pub library_across: usize,
    /// The library's search field has the keyboard.
    pub library_searching: bool,
    pub song_page: Vec<song_page::Intent>,
    pub new_song: Vec<new_song::Intent>,
    pub compare: Vec<compare::Intent>,
    pub edit_file: Vec<edit_file::Intent>,
    pub edit_deck: Vec<edit_deck::Intent>,
    pub edit_fundo: Vec<settings::Intent>,
    /// "Voltar" on the page was pressed.
    pub page_back: bool,
    /// Where the page over the middle column is, while one is open.
    pub panel_rect: Option<Rect>,
    pub run_order: Vec<run_order::Intent>,
    pub song: Vec<centre::SongIntent>,
    pub start: Vec<super::start::Intent>,
    pub backgrounds: Vec<backgrounds::Intent>,
    pub bg_preview: Vec<bg_preview::Intent>,
    pub recording: Vec<recording::Intent>,
    /// Where the song's preview and its two thumbnails are painted by the caller.
    pub song_pictures: centre::SongPictures,
    /// The header's kind and title, when the centre has something open.
    #[cfg(test)]
    pub centre_heading: Option<(run_order::Kind, String)>,
    /// Whether the header's "⋯" can be pressed.
    #[cfg(test)]
    pub centre_dots: bool,
}

/// The bottom bar's two parts: the checklist under the run order column, and the F-key
/// commands from the centre column's left edge plus `space::LG` to the bar's right end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BottomParts {
    pub checklist: Rect,
    pub commands: Rect,
}

pub(super) fn bottom_parts(laid: &Regions, metrics: Metrics) -> BottomParts {
    let bar = laid.bottom;
    let split = laid.panel.right().clamp(bar.left(), bar.right());
    let start = (split + metrics.space(patmos_kit::space::LG)).min(bar.right());
    let checklist_w = laid.run_order.width();
    BottomParts {
        checklist: Rect::from_min_size(bar.min, Vec2::new(checklist_w, bar.height())),
        commands: Rect::from_min_max(Pos2::new(start, bar.top()), bar.max),
    }
}

/// The new frame. Commands and toggles come back as intents. The notice overlays the centre.
pub(crate) fn frame(
    ui: &mut egui::Ui,
    visibility: Visibility,
    centre: Centre,
    tr: &Tr,
    input: &FrameIn<'_>,
) -> FrameOut {
    let window = ui.max_rect();
    let _ = ui.allocate_rect(window, egui::Sense::hover());
    let metrics = window_metrics(window.size(), input.size_choice);
    // A topic of the menu is a page in the middle column, like the song pages.
    let centre = Centre {
        page: centre.page || input.floating.topic().is_some(),
        ..centre
    };
    let mut laid = layout(window, visibility, metrics, centre, input.floating.flags());
    let shown_programa = input.programa.shown(visibility);
    let programa_header = super::programa::arrange(&mut laid, shown_programa, visibility, metrics);
    let laid = laid;
    let flags = RegionFlags::from_busy(centre.busy);
    let mut top = top_bar::show(ui, laid.top, metrics, tr, &input.bar);
    let bottom = bottom_parts(&laid, metrics);
    let theme = ui.theme();
    ui.painter()
        .rect_filled(laid.bottom, CornerRadius::ZERO, theme.surface.bg);
    ui.painter().hline(
        laid.bottom.x_range(),
        laid.bottom.top() + 0.5,
        egui::Stroke::new(1.0, theme.border.subtle),
    );
    top_bar::show_commands(ui, bottom.commands, metrics, tr, &input.bar, &mut top);
    top_bar::show_steps(
        ui,
        bottom.commands,
        metrics,
        tr,
        &input.bar,
        centre.page,
        &mut top,
    );
    let run_order = run_order::show(
        ui,
        laid.run_order,
        bottom.checklist,
        metrics,
        flags.panel,
        tr,
        &input.run_order,
    );
    let open_row = run_order::open_row(ui, &input.run_order);
    let mut dropped = None;
    if !visibility.panel {
        dropped = run_order::take_edge_drop(ui, laid.panel, metrics, flags.panel, &input.run_order);
        let checks = input.run_order.checks;
        let bar = edge::Edge {
            side: edge::Side::Left,
            name: &tr.t("view-panel"),
            open: &tr.t("panel-open"),
            on_air: false,
            left: (!checks.is_empty() && !input.run_order.locked)
                .then(|| checks.iter().filter(|check| !check.done).count()),
        };
        if edge::show(ui, laid.panel, metrics, &bar) {
            top.intents.push(top_bar::Intent::Panel);
        }
    }
    let heading = centre_heading(centre.open, input);
    // The column turns its controls off while its confirm is up. The header uses that same
    // check, on top of the centre's own enabled flag.
    let centre_on = flags.centre && input.run_order.confirm.is_none();
    // "⋯" follows the open item. A selected row of the same kind is not enough: a library
    // song can be open while a run-order song is selected, and then the button stays dimmed.
    let menu_row = open_row
        .filter(|row| input.open_item == Some(row.id) && Some(row.kind) == kind_of(centre.open));
    #[cfg(test)]
    let centre_heading_shown = heading
        .as_ref()
        .map(|heading| (heading.kind, heading.title.to_owned()));
    let starting = input
        .start
        .as_ref()
        .filter(|_| centre.open == OpenItem::Nothing && laid.hint.height() > 0.0);
    let centre_header = if laid.fundos_expanded || starting.is_some() {
        centre::HeaderOut::empty()
    } else {
        centre::show_header(
            ui,
            laid.header,
            metrics,
            centre_on,
            tr,
            input.bar.preview,
            centre::Shown {
                heading,
                row: menu_row.as_ref(),
                find: input.song.as_ref().map(|song| song.find.is_some()),
                deck: input
                    .viewer
                    .as_ref()
                    .and_then(|state| match &state.content {
                        viewer::Content::Deck(deck) => Some(deck),
                        _ => None,
                    }),
                add: input.add_in.map(|label| centre::AddIn {
                    label,
                    enabled: !input.run_order.locked,
                }),
            },
        )
    };
    let mut song = if laid.fundos_expanded {
        centre::SongOut::empty()
    } else {
        centre::show_split(
            ui,
            Split {
                hint: laid.hint,
                slides: laid.slides,
                graph: laid.graph,
            },
            metrics,
            flags.centre,
            tr,
            input.song.as_ref(),
        )
    };
    let started = starting.map(|state| {
        super::start::show(
            ui,
            laid.header.union(laid.hint),
            metrics,
            flags.centre,
            tr,
            state,
        )
        .intents
    });
    let mut viewed = if laid.fundos_expanded {
        viewer::Out::empty()
    } else {
        match &input.viewer {
            Some(state) => viewer::show(ui, laid.viewer, metrics, flags.centre, tr, state),
            None => viewer::Out::empty(),
        }
    };
    viewed.intents.extend(centre_header.fit.clone());
    let deck = if flags.centre && !input.run_order.locked && !laid.fundos_expanded {
        input
            .viewer
            .as_ref()
            .and_then(|state| match &state.content {
                viewer::Content::Deck(deck) => Some(deck.id),
                _ => None,
            })
    } else {
        None
    };
    if let Some(deck) = deck
        && let Some(intent) = viewer::take_deck_drop(
            ui,
            laid.viewer,
            viewed.places.drop_slot,
            viewed.places.grid,
            metrics,
            tr,
            deck,
        )
    {
        viewed.intents.push(intent);
    }
    let mut paged = PageOut::default();
    let mut topic_out = TopicOut::default();
    let recorded = match (&input.recording, input.page, input.floating.topic()) {
        (Some(state), _, _) => recording::show(ui, laid.editor, metrics, tr, state).intents,
        (None, Some(open), _) if centre.page => {
            paged = show_page(ui, laid.editor, metrics, tr, open, input);
            Vec::new()
        }
        (None, None, Some(topic)) if centre.page => {
            topic_out = show_topic(ui, laid.editor, metrics, tr, topic, input);
            Vec::new()
        }
        _ if laid.fundos_expanded => Vec::new(),
        _ => {
            centre::show_editor(ui, laid.editor, metrics, flags.editor, tr);
            Vec::new()
        }
    };
    if let Some(hint) = &centre_header.hint {
        centre::paint_hint(ui, hint, metrics);
    }
    let theme = ui.theme();
    let mut programa_asked = Vec::new();
    if let Some(header) = programa_header {
        ui.painter()
            .rect_filled(laid.monitors, 0, ui.theme().surface.bg);
        if monitors::show_minimize(ui, header, metrics, &tr.t("panel-minimize")) {
            top.intents.push(top_bar::Intent::LiveMonitor);
        }
    }
    let live_picture = monitors::show(
        ui,
        laid.live_monitor,
        metrics,
        &input.monitors,
        "monitor-live",
    );
    // Amber only while something is on the output and the projector is open.
    let live = monitors::program_is_live(
        !matches!(input.bar.kind, top_bar::Kind::Nothing),
        input.bar.projection,
    );
    if live_picture.is_some() {
        let index = if shown_programa == Shown::Panel {
            if monitors::show_minimize(ui, laid.live_monitor, metrics, &tr.t("panel-minimize")) {
                top.intents.push(top_bar::Intent::LiveMonitor);
            }
            1
        } else {
            0
        };
        programa_asked.extend(super::programa::place_button(
            ui,
            laid.live_monitor,
            metrics,
            tr,
            index,
            shown_programa,
        ));
    }
    if shown_programa == Shown::Under {
        let line = ui.theme().border.subtle;
        let slot = laid.live_monitor;
        ui.painter()
            .hline(slot.x_range(), slot.top(), Stroke::new(1.0, line));
        ui.painter()
            .vline(slot.right() - 0.5, slot.y_range(), Stroke::new(1.0, line));
    }
    if let Some(picture) = live_picture {
        // Outside the picture. A hairline control border when nothing is live.
        super::programa::outline(ui, picture, live);
    }
    let live_rows = if laid.live_rows.width() > 0.0 && laid.live_rows.height() > 0.0 {
        live_rows::show(ui, laid.live_rows, metrics, input.live_rows.as_ref())
    } else {
        Vec::new()
    };
    // The panel has no frame and the window clear is black, so any space left under
    // Programa is filled here.
    if laid.monitors.width() > 0.0 {
        let used = if laid.live_rows.height() > 0.0 {
            laid.live_rows.bottom()
        } else if shown_programa == Shown::Panel {
            laid.live_monitor.bottom()
        } else {
            laid.monitors.bottom()
        };
        let gap = Rect::from_min_max(Pos2::new(laid.monitors.left(), used), laid.monitors.max);
        if gap.width() > 0.0 && gap.height() > 0.0 {
            ui.painter().rect_filled(gap, 0, theme.surface.bg);
        }
    }
    if !visibility.live_monitor {
        let bar = edge::Edge {
            side: edge::Side::Right,
            name: &tr.t("view-live"),
            open: &tr.t("panel-open"),
            on_air: live,
            left: None,
        };
        if edge::show(ui, laid.monitors, metrics, &bar) {
            top.intents.push(top_bar::Intent::LiveMonitor);
        }
    }
    // A page covers the fundos strip, so the strip is not drawn under it.
    let mut beside = super::settings::Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    let picked = if centre.page {
        Vec::new()
    } else {
        let mut strip = laid.fundos;
        if laid.fundos_expanded
            && let Some(page) = input.fundo_side
        {
            // A column where the grid keeps room for its header, else a band under it.
            let side = if strip.width() >= metrics.px(SIDE_W + STRIP_MIN_W) {
                strip.max.x -= metrics.px(SIDE_W);
                Rect::from_min_max(Pos2::new(strip.max.x, strip.top()), laid.fundos.max)
            } else {
                let height = super::fundo::side_band_h(metrics).min(strip.height() / 2.0);
                strip.max.y -= height;
                Rect::from_min_max(Pos2::new(strip.left(), strip.max.y), laid.fundos.max)
            };
            super::fundo::side(ui, side, metrics, tr, page, &mut beside);
        }
        let picked = backgrounds::show(
            ui,
            strip,
            metrics,
            tr,
            &backgrounds::State {
                enabled: flags.monitors && input.backgrounds.enabled,
                expanded: laid.fundos_expanded,
                ..input.backgrounds
            },
        );
        paint_library_drop(ui, laid.fundos, picked.drop_slot, laid.fundos, metrics, tr);
        picked.intents
    };
    // Painted after the column and the strip, so neither covers the card.
    let (notice_closed, notice_action, notice_hovered) = paint_notice(
        ui,
        laid.notice,
        metrics,
        input.notice,
        input.notice_warning,
        input.notice_count,
        input.notice_action,
        &tr.t("floating-close"),
    );
    let progress_cancelled = paint_progress(ui, laid.progress, metrics, tr, input.progress);
    let shown = floating::show(
        ui.ctx(),
        &laid,
        input.floating,
        metrics,
        tr,
        floating::Content {
            fundo: input.fundo.as_ref(),
            dialog: input.dialog,
        },
    );
    // A look's "Apagar" from the strip, with neither the sheet nor the Plugins page open: the
    // confirmation still shows.
    let mut fundo_asked = Vec::new();
    if let Some(page) = &input.fundo
        && input.floating.sheet() != Some(floating::Sheet::Fundo)
    {
        let mut asked = super::settings::Out {
            intents: Vec::new(),
            controls: Vec::new(),
        };
        super::fundo::dialogs(ui, metrics, tr, page, &mut asked);
        fundo_asked = asked.intents;
    }
    let previewed = match &input.bg_preview {
        Some(state) => bg_preview::show(ui.ctx(), laid.window, metrics, tr, state),
        None => Vec::new(),
    };
    if centre_header.toggle_find {
        let open = input.song.as_ref().is_some_and(|song| song.find.is_some());
        song.intents.push(centre::SongIntent::Find(!open));
    }
    if centre_header.toggle_preview {
        top.intents.push(top_bar::Intent::Preview);
    }
    let find_any = match &input.find_any {
        Some(state) => {
            // From the header down to the command keys, a page or not.
            let middle = Rect::from_min_max(
                Pos2::new(
                    laid.header.left().min(laid.editor.left()),
                    laid.top.bottom(),
                ),
                Pos2::new(laid.monitors.left().max(laid.top.left()), laid.bottom.top()),
            );
            super::find_any::show(ui.ctx(), middle, metrics, tr, state)
        }
        None => Vec::new(),
    };
    let floating_programa = (shown_programa == Shown::Float).then(|| {
        // Under the top bar and over the bottom one, and above a notice while there is one.
        let mut floor = laid.bottom.top();
        if input.notice.is_some_and(|text| !text.is_empty()) {
            floor = floor.min(laid.notice.top());
        }
        if input.progress.is_some() {
            floor = floor.min(laid.progress.top());
        }
        super::programa::Floating {
            room: Rect::from_min_max(
                Pos2::new(laid.window.left(), laid.top.bottom()),
                Pos2::new(laid.window.right(), floor),
            ),
            home: Rect::from_min_max(
                laid.centre.min,
                Pos2::new(laid.centre.right(), floor.min(laid.centre.bottom())),
            ),
            right: visibility.live_monitor.then_some(laid.monitors),
            left: visibility.panel.then_some(laid.panel),
            live,
        }
    });
    FrameOut {
        find_any,
        intents: top.intents,
        viewer: viewed.intents,
        viewer_frame: viewed.frame,
        notice_closed,
        notice_action,
        notice_hovered,
        progress_cancelled,
        live_picture,
        floating_programa,
        programa: programa_asked,
        live_rows,
        floating: shown.intents,
        settings: {
            let mut settings = topic_out.settings;
            settings.extend(shown.fundo);
            settings.extend(fundo_asked);
            settings
        },
        announcements: topic_out.announce,
        setup: topic_out.setup,
        text_models: paged.text_models,
        library: topic_out.library,
        library_across: topic_out.library_across,
        library_searching: topic_out.library_searching,
        song_page: paged.song_page,
        new_song: paged.new_song,
        compare: paged.compare,
        edit_file: paged.edit_file,
        edit_deck: paged.edit_deck,
        edit_fundo: paged.edit_fundo,
        page_back: paged.back || topic_out.back,
        panel_rect: centre.page.then_some(laid.editor),
        run_order: run_order
            .intents
            .into_iter()
            .chain(centre_header.menu)
            .chain(dropped)
            .collect(),
        song: song.intents,
        add_outside: centre_header.add,
        backgrounds: picked,
        fundo_side: beside.intents,
        start: started.unwrap_or_default(),
        bg_preview: previewed,
        recording: recorded,
        song_pictures: song.pictures,
        #[cfg(test)]
        centre_heading: centre_heading_shown,
        #[cfg(test)]
        centre_dots: centre_header.dots_enabled,
    }
}

/// What a topic drawn as a page asked for this frame.
#[derive(Default)]
struct TopicOut {
    back: bool,
    settings: Vec<settings::Intent>,
    setup: Vec<run_setup::Intent>,
    library: Vec<library::Intent>,
    library_across: usize,
    library_searching: bool,
    announce: Vec<announcements::Intent>,
}

/// A topic of the menu (the library, Roteiro, Configurações) as a page over the middle column:
/// the page's frame with the topic's title, then today's panel body in it. "Voltar" and Esc
/// close it; the output, the run order and the command keys keep working.
fn show_topic(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    topic: floating::Topic,
    input: &FrameIn<'_>,
) -> TopicOut {
    let mut out = TopicOut::default();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let orders = match &input.setup {
        Some(run_setup::Page::Orders(state)) => Some(state),
        _ => None,
    };
    let framed = page::frame_with(
        ui,
        rect,
        metrics,
        tr,
        // Of the library only Anúncios has a foot: the others have the side panel.
        input
            .library
            .as_ref()
            .is_some_and(|state| state.kind == run_order::Library::Announcements)
            || orders.is_some()
            || matches!(input.setup, Some(run_setup::Page::Templates(_))),
        match &input.setup {
            Some(run_setup::Page::Templates(state)) => Some(state.can_undo),
            _ => match &input.library {
                Some(state) => state.can_undo,
                None => input.settings.is_some().then_some(input.settings_can_undo),
            },
        },
        // The library's four topics are one page, titled "Biblioteca". The settings
        // topics are one page, titled "Configurações".
        &tr.t(if input.library.is_some() {
            "library"
        } else if topic.is_settings() {
            "menubar-settings"
        } else {
            topic.title_id()
        }),
    );
    out.back = framed.back;
    if let Some(state) = orders {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("topic-body", topic.title_id()))
                .max_rect(rect),
        );
        child.set_clip_rect(rect);
        out.setup = run_setup::orders_page(&mut child, framed.parts, metrics, tr, state).intents;
        return out;
    }
    if let Some(state) = &input.library {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("topic-body", topic.title_id()))
                .max_rect(rect),
        );
        child.set_clip_rect(rect);
        let shown = library::show(&mut child, framed.parts, metrics, tr, state);
        out.library = shown.intents;
        out.library_across = shown.across;
        out.library_searching = shown.searching;
        out.announce = shown.announce;
        if framed.undo {
            out.library.push(library::Intent::Undo);
        }
        return out;
    }
    if let Some(run_setup::Page::Templates(state)) = &input.setup {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("topic-body", topic.title_id()))
                .max_rect(rect),
        );
        child.set_clip_rect(rect);
        out.setup = run_templates::show(&mut child, framed.parts, metrics, tr, state)
            .intents
            .into_iter()
            .chain(framed.undo.then_some(run_templates::Intent::Undo))
            .map(run_setup::Intent::Template)
            .collect();
        return out;
    }
    let body = framed.parts.body;
    if let Some(page) = &input.settings {
        if body.width() <= 0.0 || body.height() <= 0.0 {
            return out;
        }
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("topic-body", topic.title_id()))
                .max_rect(body)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(body);
        let nav = input.settings_nav.clone().unwrap_or_else(|| {
            settings::Nav::quiet(settings::row_of(topic).unwrap_or(settings::Row::Output))
        });
        out.settings = settings::body(&mut child, body, metrics, tr, page, &nav).intents;
        if framed.undo {
            out.settings.push(settings::Intent::SettingsUndo);
        }
        return out;
    }
    out
}

/// What the page asked for this frame.
#[derive(Default)]
struct PageOut {
    back: bool,
    song_page: Vec<song_page::Intent>,
    new_song: Vec<new_song::Intent>,
    compare: Vec<compare::Intent>,
    edit_file: Vec<edit_file::Intent>,
    edit_fundo: Vec<settings::Intent>,
    edit_deck: Vec<edit_deck::Intent>,
    text_models: Vec<text_models::Intent>,
}

/// The page over the middle column: its frame, then today's editor in its body.
fn show_page(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    open: page::Page,
    input: &FrameIn<'_>,
) -> PageOut {
    let mut out = PageOut::default();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let title = match open {
        // The song page draws its own title and author, edited in place.
        page::Page::Song => String::new(),
        page::Page::NewSong => tr.t("new-song-title"),
        page::Page::TextLook => tr.t("text-look-title"),
        page::Page::Shortcuts => tr.t("shortcuts-title"),
        page::Page::Compare => input
            .compare
            .as_ref()
            .map(|state| state.song.to_owned())
            .unwrap_or_default(),
        page::Page::EditFile => input
            .edit_file
            .as_ref()
            .map(|state| state.title.to_owned())
            .unwrap_or_default(),
        page::Page::EditDeck => input
            .edit_deck
            .as_ref()
            .map(|state| state.title.to_owned())
            .unwrap_or_default(),
        page::Page::EditFundo => input
            .edit_fundo
            .and_then(|state| state.editor.as_ref())
            .map(|editor| editor.name.clone())
            .unwrap_or_default(),
    };
    let can_undo = match open {
        page::Page::Song => Some(input.song_page.as_ref().is_some_and(|state| state.can_undo)),
        page::Page::EditFundo => Some(
            input
                .edit_fundo
                .and_then(|state| state.editor.as_ref())
                .is_some_and(|editor| editor.can_undo),
        ),
        page::Page::TextLook => Some(
            input
                .text_models
                .as_ref()
                .is_some_and(|state| state.can_undo),
        ),
        _ => None,
    };
    let framed = match can_undo {
        Some(can_undo) => page::frame_editing(ui, rect, metrics, tr, open, can_undo, &title),
        None => page::frame(ui, rect, metrics, tr, open, &title),
    };
    out.back = framed.back;
    if open == page::Page::Song {
        if let Some(state) = &input.song_page {
            out.song_page =
                song_page::show(ui, framed.parts, framed.title_left, metrics, tr, state).intents;
            if framed.undo {
                out.song_page.push(song_page::Intent::Undo);
            }
        }
        return out;
    }
    if open == page::Page::TextLook {
        if let Some(state) = &input.text_models {
            out.text_models = text_models::show(ui, framed.parts, metrics, tr, state).intents;
            if framed.undo {
                out.text_models.push(text_models::Intent::Undo);
            }
        }
        return out;
    }
    if open == page::Page::Compare {
        if let Some(state) = &input.compare {
            out.compare = compare::show(ui, framed.parts, metrics, tr, state).intents;
        }
        return out;
    }
    if open == page::Page::EditFile {
        if let Some(state) = &input.edit_file {
            // A name still in the box is not stored yet.
            if state.name == state.title {
                saved_mark(ui, framed.parts.header, metrics, tr);
            }
            out.edit_file = edit_file::show(ui, framed.parts.body, metrics, tr, state).intents;
        }
        return out;
    }
    if open == page::Page::EditFundo {
        if let Some(state) = input.edit_fundo {
            let mut page_out = settings::Out {
                intents: Vec::new(),
                controls: Vec::new(),
            };
            let body = framed.parts.body;
            super::fundo::library_page(ui, body, metrics, tr, state, &mut page_out);
            if state.editor.as_ref().is_some_and(|editor| editor.saved) {
                saved_mark(ui, framed.parts.header, metrics, tr);
            }
            out.edit_fundo = page_out.intents;
            if framed.undo {
                out.edit_fundo.push(settings::Intent::BackdropUndo);
            }
        }
        return out;
    }
    if open == page::Page::EditDeck {
        if let Some(state) = &input.edit_deck {
            // A name still in the box is not stored yet.
            if state.name == state.title {
                saved_mark(ui, framed.parts.header, metrics, tr);
            }
            out.edit_deck = edit_deck::show(ui, framed.parts.body, metrics, tr, state).intents;
        }
        return out;
    }
    if open == page::Page::NewSong {
        if let Some(state) = &input.new_song {
            out.new_song = new_song::show(ui, framed.parts, metrics, tr, state).intents;
        }
        return out;
    }
    if open == page::Page::Shortcuts {
        let video = input.bar.kind == super::Kind::Video;
        super::shortcuts::show(ui, framed.parts.body, metrics, tr, video);
        return out;
    }
    out
}

/// Kind and title of whatever the centre is showing. A library song has a song and no row.
fn centre_heading<'a>(open: OpenItem, input: &'a FrameIn<'a>) -> Option<centre::Heading<'a>> {
    let kind = kind_of(open)?;
    let title = match open {
        OpenItem::Song => input.song.as_ref().map(|song| song.title).unwrap_or(""),
        OpenItem::Deck | OpenItem::Video | OpenItem::Image | OpenItem::Announcement => input
            .viewer
            .as_ref()
            .map(|viewer| viewer.name)
            .unwrap_or(""),
        OpenItem::Nothing => "",
    };
    Some(centre::Heading { kind, title })
}

fn kind_of(open: OpenItem) -> Option<run_order::Kind> {
    Some(match open {
        OpenItem::Nothing => return None,
        OpenItem::Song => run_order::Kind::Song,
        OpenItem::Deck => run_order::Kind::Deck,
        OpenItem::Video => run_order::Kind::Video,
        OpenItem::Image => run_order::Kind::Image,
        OpenItem::Announcement => run_order::Kind::Announcement,
    })
}

/// The fundos strip is the library drop. The highlight is the next fundos tile, clipped to the
/// strip. A file released there is left in the input, and the frame imports it without adding
/// a run-order item.
fn paint_library_drop(ui: &egui::Ui, hit: Rect, slot: Rect, clip: Rect, metrics: Metrics, tr: &Tr) {
    if hit.width() <= 0.0 || hit.height() <= 0.0 {
        return;
    }
    if ui.input(|input| input.raw.hovered_files.is_empty()) {
        return;
    }
    let hot = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| hit.contains(pos));
    let label = hot.then(|| tr.t("media-drop"));
    super::drop_paint::paint(ui, slot.intersect(clip), metrics, hot, label.as_deref());
}

/// The notice card at the bottom of the right column. An empty message is not drawn, so it does
/// not cover anything. Closing returns true.
#[allow(clippy::too_many_arguments)]
fn paint_notice(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    text: Option<&str>,
    warning: bool,
    count: Option<&str>,
    action: Option<&str>,
    close_label: &str,
) -> (bool, bool, bool) {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return (false, false, false);
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return (false, false, false);
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("notice-card")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    let response = patmos_kit::notice(
        &mut child,
        metrics,
        "column-notice",
        patmos_kit::Notice {
            text,
            close_label,
            enabled: true,
            tone: if warning {
                patmos_kit::NoticeTone::Warning
            } else {
                patmos_kit::NoticeTone::Info
            },
            action,
            count,
        },
    );
    (
        matches!(response.intent, Some(patmos_kit::NoticeIntent::Close)),
        matches!(response.intent, Some(patmos_kit::NoticeIntent::Action)),
        ui.rect_contains_pointer(rect),
    )
}

/// The progress bar has its own row, so no notice replaces it. Returns whether "Cancelar" was
/// clicked.
fn paint_progress(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    progress: Option<(&str, f32)>,
) -> bool {
    let Some((text, fraction)) = progress else {
        return false;
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return false;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("progress-bar")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    patmos_kit::progress(
        &mut child,
        metrics,
        "centre-progress",
        patmos_kit::Progress {
            text,
            fraction,
            cancel_label: &tr.t("import-cancel"),
        },
    )
    .cancelled
}

/// Which line the notice bar shows. A notice wins. The `--background` error stays until the
/// operator closes it, and that close lasts until the next start.
pub(crate) fn notice_line<'a>(
    notice: Option<&'a str>,
    background_error: Option<&'a str>,
    background_hidden: bool,
) -> Option<(&'a str, bool)> {
    if let Some(text) = notice.filter(|text| !text.is_empty()) {
        return Some((text, false));
    }
    if background_hidden {
        return None;
    }
    background_error
        .filter(|text| !text.is_empty())
        .map(|text| (text, true))
}

/// "Salvo" at the right of a page that saves by itself.
fn saved_mark(ui: &egui::Ui, header: Rect, metrics: Metrics, tr: &Tr) {
    ui.painter().text(
        egui::pos2(
            header.right() - metrics.space(patmos_kit::space::LG),
            header.center().y,
        ),
        egui::Align2::RIGHT_CENTER,
        tr.t("edit-saved"),
        metrics.font(patmos_kit::TextRole::Small),
        ui.theme().text.muted,
    );
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use eframe::egui::{self, Pos2, Rect, Vec2};

    use super::*;

    fn window(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
    }

    fn shown(preview: bool) -> Visibility {
        Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview,
        }
    }

    fn showing(open: OpenItem) -> Centre {
        Centre {
            open,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        }
    }

    fn laid(window: Rect, visibility: Visibility, centre: Centre) -> Regions {
        regions(
            window,
            visibility,
            window_metrics(window.size(), SizeChoice::Auto),
            centre,
        )
    }

    fn chrome(regions: &Regions) -> [Rect; 10] {
        [
            regions.top,
            regions.bottom,
            regions.rail,
            regions.panel,
            regions.run_order,
            regions.centre,
            regions.monitors,
            regions.video_bar,
            regions.live_rows,
            regions.fundos,
        ]
    }

    fn centre_of(regions: &Regions) -> [Rect; 6] {
        [
            regions.header,
            regions.hint,
            regions.slides,
            regions.graph,
            regions.preview,
            regions.viewer,
        ]
    }

    /// The centre under its header.
    fn under_header(centre: Rect, metrics: Metrics) -> Rect {
        Rect::from_min_max(
            Pos2::new(centre.left(), centre.top() + metrics.px(centre::HEADER_H)),
            centre.max,
        )
    }

    fn with_floating(
        window: Rect,
        visibility: Visibility,
        centre: Centre,
        floating: Floating,
    ) -> Regions {
        layout(
            window,
            visibility,
            window_metrics(window.size(), SizeChoice::Auto),
            centre,
            floating,
        )
    }

    /// Nothing open, a song, a deck, a video, an image, and recording.
    /// A page is not here: it hides the strip and gives the right column its full height.
    /// A live slide and a long title are not inputs: both are "a song is open".
    fn situations() -> [Centre; 6] {
        [
            showing(OpenItem::Nothing),
            showing(OpenItem::Song),
            showing(OpenItem::Deck),
            showing(OpenItem::Video),
            showing(OpenItem::Image),
            Centre {
                open: OpenItem::Video,
                busy: Busy::Recording,
                page: false,
                fundos_expanded: false,
            },
        ]
    }

    fn page_open() -> Centre {
        Centre {
            open: OpenItem::Nothing,
            busy: Busy::None,
            page: true,
            fundos_expanded: false,
        }
    }

    fn expanded() -> Centre {
        Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: false,
            fundos_expanded: true,
        }
    }

    #[test]
    fn outer_rectangles_stay_put_across_content_and_busy() {
        for (w, h) in [
            (1280.0, 680.0),
            (1920.0, 1080.0),
            (1920.0, 1010.0),
            (1093.0, 545.0),
        ] {
            let window = window(w, h);
            let visibility = shown(true);
            let idle = laid(window, visibility, showing(OpenItem::Nothing));
            let reference = chrome(&idle);
            for centre in situations() {
                let got = laid(window, visibility, centre);
                assert_eq!(chrome(&got), reference, "{w}x{h} {centre:?}");
            }
            // A page hides the strip. Programa stays; the right column grows back to the
            // body; the strip rectangle is empty so the bottom-right is not left blank.
            let page = laid(window, visibility, page_open());
            assert_eq!(page.live_monitor, idle.live_monitor, "{w}x{h} page");
            assert_eq!(page.fundos.height(), 0.0, "{w}x{h} page strip");
            assert_eq!(page.monitors.bottom(), idle.bottom.top(), "{w}x{h} page");
            assert!(
                page.monitors.height() > idle.monitors.height(),
                "{w}x{h} page column"
            );
            assert_eq!(page.editor.left(), page.run_order.right(), "{w}x{h} page");
            assert_eq!(page.editor.right(), page.monitors.left(), "{w}x{h} page");
            assert_eq!(page.editor.top(), page.top.bottom(), "{w}x{h} page");
            assert_eq!(page.editor.bottom(), page.bottom.top(), "{w}x{h} page");
        }
    }

    #[test]
    fn the_strip_reaches_the_right_edge_folded_and_open() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1080.0), (960.0, 510.0)] {
            let screen = window(w, h);
            for fundos_open in [true, false] {
                for live in [true, false] {
                    let mut visibility = shown(true);
                    visibility.fundos = fundos_open;
                    visibility.live_monitor = live;
                    let got = laid(screen, visibility, showing(OpenItem::Song));
                    assert_eq!(
                        got.fundos.right(),
                        screen.right(),
                        "{w}x{h} open={fundos_open} live={live}"
                    );
                    assert_eq!(got.fundos.left(), got.panel.right(), "{w}x{h}");
                    assert_eq!(got.fundos.bottom(), got.bottom.top(), "{w}x{h}");
                }
            }
        }
        let at_1280 = laid(window(1280.0, 680.0), shown(true), showing(OpenItem::Song));
        assert_eq!(at_1280.fundos.width(), 1028.0);
    }

    #[test]
    fn programa_keeps_its_place_when_the_strip_folds_or_a_page_opens() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1080.0)] {
            let screen = window(w, h);
            let open = laid(screen, shown(true), showing(OpenItem::Song));
            let mut folded_vis = shown(true);
            folded_vis.fundos = false;
            let folded = laid(screen, folded_vis, showing(OpenItem::Song));
            let page = laid(screen, shown(true), page_open());
            assert_eq!(folded.live_monitor, open.live_monitor, "{w}x{h} folded");
            assert_eq!(page.live_monitor, open.live_monitor, "{w}x{h} page");
        }
    }

    #[test]
    fn the_notice_is_a_card_at_the_bottom_of_the_right_column() {
        for centre in [showing(OpenItem::Song), expanded(), page_open()] {
            let got = laid(window(1280.0, 680.0), shown(true), centre);
            assert!(got.notice.left() > got.monitors.left());
            assert!(got.notice.right() < got.monitors.right());
            assert!(got.notice.bottom() < got.monitors.bottom());
            assert!(got.monitors.bottom() - got.notice.bottom() <= 8.0);
            assert_eq!(got.notice.height(), 156.0);
            assert!(got.notice.top() >= got.live_monitor.bottom());
        }
        let mut minimized = shown(true);
        minimized.live_monitor = false;
        let got = laid(window(1280.0, 680.0), minimized, showing(OpenItem::Song));
        assert!(got.notice.right() < got.monitors.left());
        assert_eq!(got.notice.width(), 288.0);
    }

    #[test]
    fn the_progress_bar_is_at_the_bottom_of_a_page_not_where_the_strip_would_be() {
        let got = laid(window(1280.0, 680.0), shown(true), page_open());
        assert_eq!(got.progress.bottom(), got.editor.bottom());
    }

    #[test]
    fn expanded_fundos_is_the_middle_column_and_the_right_column_is_full_height() {
        for (w, h, middle) in [
            (1280.0, 680.0, at(252.0, 36.0, 724.0, 600.0)),
            (1920.0, 1080.0, at(320.0, 36.0, 1216.0, 1000.0)),
        ] {
            let window = window(w, h);
            let visibility = shown(true);
            let closed = laid(window, visibility, showing(OpenItem::Song));
            let open = laid(window, visibility, expanded());
            assert_eq!(open.fundos, middle, "{w}x{h}");
            assert_eq!(open.centre, middle, "{w}x{h}");
            assert_eq!(open.fundos.left(), open.run_order.right());
            assert_eq!(open.fundos.right(), open.monitors.left());
            assert_eq!(open.fundos.top(), open.top.bottom());
            assert_eq!(open.fundos.bottom(), open.bottom.top());
            assert_eq!(open.live_monitor, closed.live_monitor, "{w}x{h}");
            assert_eq!(open.monitors.bottom(), open.bottom.top(), "{w}x{h}");
            assert!(
                open.live_rows.height() > closed.live_rows.height(),
                "{w}x{h}"
            );
            // The card follows the column down to its new bottom.
            assert!(open.notice.bottom() > closed.notice.bottom(), "{w}x{h}");
            assert!(open.notice.bottom() < open.monitors.bottom(), "{w}x{h}");
            assert_eq!(open.notice.x_range(), closed.notice.x_range(), "{w}x{h}");
            assert_eq!(open.progress.bottom(), open.fundos.bottom(), "{w}x{h}");
            assert_eq!(open.progress.left(), open.fundos.left());
            assert_eq!(open.header.height(), 0.0);
            assert_eq!(open.slides.height(), 0.0);
            for (a, b) in [
                (open.run_order, closed.run_order),
                (open.top, closed.top),
                (open.bottom, closed.bottom),
            ] {
                assert_eq!(a, b, "{w}x{h}");
            }
        }
    }

    #[test]
    fn selecting_an_item_changes_only_the_centre() {
        let window = window(1280.0, 680.0);
        let visibility = shown(true);
        let nothing = laid(window, visibility, showing(OpenItem::Nothing));
        let song = laid(window, visibility, showing(OpenItem::Song));
        assert_eq!(chrome(&song), chrome(&nothing));
        assert_eq!(song.hint.width(), 0.0);
        assert_eq!(song.header, at(252.0, 36.0, 724.0, 46.0));
        assert_eq!(song.slides, at(252.0, 82.0, 724.0, 374.0));
        assert_eq!(song.graph, at(252.0, 82.0, 0.0, 0.0));
        assert_eq!(song.preview, at(252.0, 82.0, 0.0, 0.0));
        assert_eq!(song.viewer.width(), 0.0);

        for open in [
            OpenItem::Deck,
            OpenItem::Video,
            OpenItem::Image,
            OpenItem::Announcement,
        ] {
            let media = laid(window, visibility, showing(open));
            assert_eq!(chrome(&media), chrome(&nothing));
            assert_eq!(
                media.viewer,
                under_header(
                    media.centre,
                    window_metrics(window.size(), SizeChoice::Auto)
                )
            );
            assert_eq!(media.header, at(252.0, 36.0, 724.0, 46.0));
            assert_eq!(media.slides.width(), 0.0);
            assert_eq!(media.graph.width(), 0.0);
            assert_eq!(media.preview.width(), 0.0);
            assert_eq!(media.hint.width(), 0.0);
        }

        assert_eq!(
            nothing.hint,
            under_header(
                nothing.centre,
                window_metrics(window.size(), SizeChoice::Auto)
            )
        );
        assert_eq!(nothing.header.bottom(), nothing.hint.top());
        assert_eq!(nothing.slides.width(), 0.0);

        let mut graph_on_flag = visibility;
        graph_on_flag.graph = true;
        let graph_on = laid(window, graph_on_flag, showing(OpenItem::Song));
        assert_eq!(chrome(&graph_on), chrome(&nothing));
        assert_eq!(graph_on.slides, at(252.0, 82.0, 724.0, 262.0));
        assert_eq!(graph_on.graph, at(252.0, 344.0, 724.0, 112.0));
        assert_eq!(graph_on.preview, at(252.0, 82.0, 0.0, 0.0));
        let mut strip_off = visibility;
        strip_off.strip = false;
        assert_eq!(
            chrome(&laid(window, strip_off, showing(OpenItem::Nothing))),
            chrome(&nothing)
        );
        assert_eq!(
            centre_of(&laid(window, strip_off, showing(OpenItem::Nothing))),
            centre_of(&nothing),
            "the strip toggle does not move the centre"
        );
        assert_eq!(
            laid(window, strip_off, showing(OpenItem::Nothing)).fundos,
            nothing.fundos,
            "the strip toggle is the preview strip, not the fundos"
        );
    }

    #[test]
    fn recording_and_pages_replace_the_split() {
        let window = window(1280.0, 680.0);
        let mut visibility = shown(true);
        visibility.graph = true;
        for centre in [
            Centre {
                open: OpenItem::Song,
                busy: Busy::Recording,
                page: false,
                fundos_expanded: false,
            },
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: true,
                fundos_expanded: false,
            },
        ] {
            let got = laid(window, visibility, centre);
            if centre.page {
                // A page is the middle column at full height. The strip is not drawn.
                assert_eq!(got.editor, at(252.0, 36.0, 724.0, 600.0));
                assert_eq!(got.fundos.height(), 0.0);
                assert_eq!(got.monitors, at(976.0, 36.0, 304.0, 600.0));
            } else {
                assert_eq!(got.editor, got.centre);
                assert_eq!(got.fundos, at(252.0, 456.0, 1028.0, 180.0));
            }
            for band in [
                got.header,
                got.hint,
                got.slides,
                got.graph,
                got.preview,
                got.viewer,
            ] {
                assert_eq!(band.width(), 0.0);
                assert_eq!(band.height(), 0.0);
            }
            // The column runs to the bottom bar on a page, and the card with it.
            let card_top = if centre.page { 474.0 } else { 294.0 };
            assert_eq!(got.notice, at(982.0, card_top, 292.0, 156.0));
            let bar_top = if centre.page { 596.0 } else { 416.0 };
            assert_eq!(got.progress, at(252.0, bar_top, 724.0, 40.0));
        }
    }

    #[test]
    fn a_page_is_the_middle_column_and_moves_nothing_around_it() {
        let page = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: true,
            fundos_expanded: false,
        };
        for (w, h, middle) in [
            (1280.0, 680.0, at(252.0, 36.0, 724.0, 600.0)),
            (1920.0, 1080.0, at(320.0, 36.0, 1216.0, 1000.0)),
        ] {
            let window = window(w, h);
            let visibility = shown(true);
            let closed = laid(window, visibility, showing(OpenItem::Song));
            let open = laid(window, visibility, page);
            assert_eq!(open.editor, middle, "{w}x{h}");
            assert_eq!(open.editor.left(), open.run_order.right());
            assert_eq!(open.editor.right(), open.monitors.left());
            assert_eq!(open.editor.top(), open.top.bottom());
            assert_eq!(open.editor.bottom(), open.bottom.top());
            assert_eq!(open.fundos.height(), 0.0, "{w}x{h}");
            assert_eq!(open.live_monitor, closed.live_monitor, "{w}x{h}");
            assert_eq!(open.monitors.bottom(), open.bottom.top(), "{w}x{h}");
            assert!(
                open.live_rows.height() > closed.live_rows.height(),
                "{w}x{h}"
            );
            for (a, b) in [
                (open.run_order, closed.run_order),
                (open.top, closed.top),
                (open.bottom, closed.bottom),
            ] {
                assert_eq!(a, b, "{w}x{h}");
            }
        }
    }

    #[test]
    fn voltar_on_the_page_asks_to_close_it_and_the_run_order_still_draws() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = crate::i18n::Tr::new("pt-BR");
        let page = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: true,
            fundos_expanded: false,
        };
        let size = window(1280.0, 680.0);
        let regions = laid(size, shown(true), page);
        let metrics = window_metrics(size.size(), SizeChoice::Auto);
        let header = page::parts(regions.editor, metrics, false).header;
        // "Voltar" starts one large space in and is vertically centred in the header.
        let on_back = Pos2::new(
            header.left() + metrics.space(patmos_kit::space::LG) + 20.0,
            header.center().y,
        );
        let mut input = sample_frame();
        input.page = Some(page::Page::Song);
        let mut outs = Vec::new();
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(on_back)],
            vec![egui::Event::PointerButton {
                pos: on_back,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos: on_back,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(size),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(frame(ui, shown(true), page, &tr, &input)),
            )
            .drop_without_applying_deltas();
            outs.push(out.expect("frame"));
        }
        assert!(outs[..3].iter().all(|out| !out.page_back));
        assert!(outs[3].page_back, "the click on Voltar closes the page");
        assert!(outs[3].live_picture.is_some(), "Programa still draws");
    }

    #[test]
    fn the_bottom_bar_holds_the_checklist_under_the_column_then_the_commands() {
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0), (1920.0, 1080.0)] {
            let window = window(w, h);
            let regions = laid(window, shown(true), showing(OpenItem::Nothing));
            let metrics = window_metrics(window.size(), SizeChoice::Auto);
            let parts = bottom_parts(&regions, metrics);
            assert_eq!(regions.bottom.height(), metrics.px(BOTTOM_H), "{w}x{h}");
            assert_eq!(parts.checklist.left(), regions.panel.left());
            assert_eq!(parts.checklist.right(), regions.panel.right());
            assert_eq!(parts.checklist.top(), regions.panel.bottom());
            assert_eq!(
                parts.commands.left(),
                regions.panel.right() + metrics.space(patmos_kit::space::LG)
            );
            assert_eq!(parts.commands.right(), window.right());
            // No run order column: no checklist, and the commands start near the left edge.
            let mut hidden = shown(true);
            hidden.panel = false;
            let bare = laid(window, hidden, showing(OpenItem::Nothing));
            let parts = bottom_parts(&bare, metrics);
            assert_eq!(parts.checklist.width(), 0.0);
            assert_eq!(
                parts.commands.left(),
                bare.panel.right() + metrics.space(patmos_kit::space::LG)
            );
        }
    }

    #[test]
    fn design_window_matches_the_spec() {
        let regions = laid(
            window(1280.0, 680.0),
            shown(true),
            showing(OpenItem::Nothing),
        );
        assert_eq!(regions.top, at(0.0, 0.0, 1280.0, 36.0));
        assert_eq!(regions.video_bar.width(), 0.0);
        assert_eq!(regions.video_bar.height(), 0.0);
        assert_eq!(regions.rail.width(), 0.0);
        assert_eq!(regions.panel, at(0.0, 36.0, 252.0, 600.0));
        assert_eq!(regions.run_order, regions.panel);
        assert_eq!(regions.monitors, at(976.0, 36.0, 304.0, 420.0));
        assert_eq!(regions.centre, at(252.0, 36.0, 724.0, 420.0));
        assert_eq!(regions.header, at(252.0, 36.0, 724.0, 46.0));
        assert_eq!(
            regions.hint,
            under_header(
                regions.centre,
                window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto)
            )
        );
        assert_eq!(regions.notice, at(982.0, 294.0, 292.0, 156.0));
        assert_eq!(regions.progress, at(252.0, 416.0, 724.0, 40.0));
        assert_eq!(regions.live_monitor, at(976.0, 36.0, 304.0, 234.0));
        assert_eq!(regions.live_rows, at(976.0, 270.0, 304.0, 186.0));
        assert_eq!(regions.fundos, at(252.0, 456.0, 1028.0, 180.0));
        assert_eq!(regions.editor.width(), 0.0);
        assert_eq!(regions.topic.width(), 0.0);
        assert_eq!(regions.live_monitor.top(), regions.top.bottom());
        assert_eq!(regions.live_rows.top(), regions.live_monitor.bottom());
        assert_eq!(regions.fundos.top(), regions.centre.bottom());
        assert_eq!(regions.progress.bottom(), regions.centre.bottom());
    }

    #[test]
    fn wide_window_caps_the_columns_and_gives_the_rest_to_the_centre() {
        let regions = laid(
            window(1920.0, 1080.0),
            shown(true),
            showing(OpenItem::Nothing),
        );
        // 1920×1080 draws at scale 1, so the columns grow to their maximum.
        assert_eq!(regions.top, at(0.0, 0.0, 1920.0, 36.0));
        assert_eq!(regions.video_bar.height(), 0.0);
        assert_eq!(regions.rail.width(), 0.0);
        assert_eq!(regions.panel, at(0.0, 36.0, 320.0, 1000.0));
        assert_eq!(regions.monitors, at(1536.0, 36.0, 384.0, 820.0));
        assert_eq!(regions.centre, at(320.0, 36.0, 1216.0, 820.0));
        assert_eq!(regions.fundos, at(320.0, 856.0, 1600.0, 180.0));
        assert_eq!(regions.header, at(320.0, 36.0, 1216.0, 46.0));
        assert_eq!(
            regions.hint,
            under_header(
                regions.centre,
                window_metrics(Vec2::new(1920.0, 1080.0), SizeChoice::Auto)
            )
        );
        assert_eq!(regions.live_monitor.width(), regions.monitors.width());
        assert_eq!(regions.live_monitor.top(), regions.monitors.top());
        assert_eq!(regions.live_rows.top(), regions.live_monitor.bottom());
        assert_eq!(regions.live_rows.bottom(), regions.monitors.bottom());
        assert!(regions.live_rows.height() > 0.0);
    }

    #[test]
    fn column_widths_at_1280_and_1920() {
        let small = laid(window(1280.0, 680.0), shown(true), showing(OpenItem::Song));
        assert_eq!(small.panel.width(), 252.0);
        assert_eq!(small.monitors.width(), 304.0);
        assert_eq!(small.live_rows.top(), small.live_monitor.bottom());
        assert!(small.live_rows.height() > 0.0);

        let wide = laid(window(1920.0, 1080.0), shown(true), showing(OpenItem::Song));
        assert_eq!(wide.panel.width(), 320.0);
        assert_eq!(wide.monitors.width(), 384.0);
        assert_eq!(wide.centre.width(), 1216.0);
        assert_eq!(wide.fundos.height(), 180.0);
        assert_eq!(wide.live_rows.top(), wide.live_monitor.bottom());
        assert_eq!(wide.live_rows.bottom(), wide.monitors.bottom());
    }

    #[test]
    fn laptop_window_scales_from_the_shorter_side() {
        let regions = laid(window(1093.0, 545.0), shown(true), showing(OpenItem::Song));
        let near = |actual: f32, expected: f32| {
            assert!((actual - expected).abs() < 1e-3, "{actual} vs {expected}");
        };
        near(regions.top.height(), 28.852_94);
        near(regions.video_bar.height(), 0.0);
        near(regions.rail.width(), 0.0);
        near(regions.panel.width(), 210.360_29);
        near(regions.monitors.width(), 252.036_76);
        near(regions.centre.width(), 630.602_94);
        near(regions.fundos.height(), 144.264_71);
        near(regions.slides.width(), 630.602_94);
        near(regions.graph.height(), 0.0);
        near(regions.live_monitor.height(), 192.705_88);
        let mut graph_on = shown(true);
        graph_on.graph = true;
        let on = laid(window(1093.0, 545.0), graph_on, showing(OpenItem::Song));
        near(on.graph.height(), 90.0);
        near(on.slides.width(), regions.slides.width());
        near(on.panel.width(), regions.panel.width());
        near(on.monitors.width(), regions.monitors.width());
        near(regions.progress.height(), 32.058_82);
        near(regions.notice.height(), 125.029_41);
        assert_eq!(regions.live_monitor.top(), regions.top.bottom());
    }

    #[test]
    fn a_minimized_panel_is_a_bar_that_opens_it_wherever_it_is_clicked() {
        for (w, h) in [(1920.0, 1080.0), (1280.0, 680.0), (960.0, 510.0)] {
            for lang in ["pt-BR", "en"] {
                let tr = crate::i18n::Tr::new(lang);
                let size = window(w, h);
                let mut visibility = shown(true);
                visibility.panel = false;
                visibility.live_monitor = false;
                let centre = showing(OpenItem::Nothing);
                let bars = laid(size, visibility, centre);
                let bare = sample_frame();
                let frame_at = |at: Option<Pos2>, visibility| {
                    let ctx = egui::Context::default();
                    crate::operator::apply_style(&ctx);
                    let button = |pos, pressed| egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    };
                    let mut script = vec![Vec::new(), Vec::new()];
                    if let Some(pos) = at {
                        script.push(vec![egui::Event::PointerMoved(pos)]);
                        script.push(vec![button(pos, true)]);
                        script.push(vec![button(pos, false)]);
                    }
                    let mut asked = Vec::new();
                    for events in script {
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(size),
                                events,
                                ..Default::default()
                            },
                            |ui| {
                                let out = frame(ui, visibility, centre, &tr, &bare);
                                asked.extend(out.intents);
                                asked.extend(
                                    out.run_order
                                        .iter()
                                        .filter(|intent| {
                                            matches!(intent, super::run_order::Intent::Minimize)
                                        })
                                        .map(|_| super::top_bar::Intent::Panel),
                                );
                            },
                        )
                        .drop_without_applying_deltas();
                    }
                    asked
                };
                let top = |rect: Rect| Pos2::new(rect.center().x, rect.top() + 20.0);
                for (rect, intent) in [
                    (bars.panel, super::top_bar::Intent::Panel),
                    (bars.monitors, super::top_bar::Intent::LiveMonitor),
                ] {
                    for at in [rect.center(), top(rect)] {
                        assert_eq!(frame_at(Some(at), visibility), vec![intent], "{w} {lang}");
                    }
                }
                assert!(frame_at(None, visibility).is_empty());
                // The buttons that minimize them ask for the same.
                let open = laid(size, shown(true), centre);
                let metrics = window_metrics(size.size(), SizeChoice::Auto);
                let bar = Rect::from_min_size(
                    open.panel.min,
                    Vec2::new(open.panel.width(), metrics.px(super::centre::HEADER_H)),
                );
                let left = super::run_order::header_parts(bar, metrics).minimize;
                let right = super::monitors::minimize_rect(open.live_monitor, metrics);
                for (rect, intent) in [
                    (left, super::top_bar::Intent::Panel),
                    (right, super::top_bar::Intent::LiveMonitor),
                ] {
                    let got = frame_at(Some(rect.center()), shown(true));
                    assert_eq!(got, vec![intent], "{w} {lang}");
                }
            }
        }
    }

    #[test]
    fn toggles_change_only_the_region_the_spec_names() {
        let window = window(1280.0, 680.0);
        let full = laid(window, shown(true), showing(OpenItem::Nothing));

        let mut hidden_panel = shown(true);
        hidden_panel.panel = false;
        let no_panel = laid(window, hidden_panel, showing(OpenItem::Nothing));
        assert_eq!(no_panel.rail, full.rail);
        assert_eq!(no_panel.top, full.top);
        assert_eq!(no_panel.video_bar, full.video_bar);
        assert_eq!(no_panel.monitors, full.monitors);
        assert_eq!(no_panel.panel, at(0.0, 36.0, 36.0, 600.0));
        assert_eq!(no_panel.run_order.width(), 0.0);
        assert_eq!(no_panel.centre, at(36.0, 36.0, 940.0, 420.0));
        assert_eq!(no_panel.fundos, at(36.0, 456.0, 1244.0, 180.0));
        assert_eq!(no_panel.monitors.height(), 420.0);

        let mut no_live_flag = shown(true);
        no_live_flag.live_monitor = false;
        let no_live = laid(window, no_live_flag, showing(OpenItem::Nothing));
        assert_eq!(no_live.monitors, at(1244.0, 36.0, 36.0, 420.0));
        assert_eq!(no_live.live_monitor.width(), 0.0);
        assert_eq!(no_live.live_rows.width(), 0.0);
        assert_eq!(no_live.fundos, at(252.0, 456.0, 1028.0, 180.0));

        // Preview mode has no box of its own: the column is the same with it on or off.
        let mut no_preview_flag = shown(true);
        no_preview_flag.preview = false;
        let no_preview = laid(window, no_preview_flag, showing(OpenItem::Nothing));
        assert_eq!(no_preview.monitors, full.monitors);
        assert_eq!(no_preview.live_monitor, full.live_monitor);
        assert_eq!(no_preview.live_rows, full.live_rows);
        assert_eq!(no_preview.fundos, full.fundos);

        let mut neither = shown(false);
        neither.live_monitor = false;
        let no_monitors = laid(window, neither, showing(OpenItem::Nothing));
        assert_eq!(no_monitors.monitors.width(), 36.0);
        assert_eq!(no_monitors.centre, at(252.0, 36.0, 992.0, 420.0));
        assert_eq!(no_monitors.fundos, at(252.0, 456.0, 1028.0, 180.0));
        assert_eq!(no_monitors.top, full.top);
        assert_eq!(no_monitors.rail, full.rail);
        assert_eq!(no_monitors.panel, full.panel);
        assert_eq!(no_monitors.video_bar, full.video_bar);
    }

    #[test]
    fn folded_fundos_is_48_tall_and_the_centre_grows_by_the_difference() {
        for (w, h) in [(1920.0, 1080.0), (1280.0, 680.0)] {
            let screen = window(w, h);
            let open = laid(screen, shown(true), showing(OpenItem::Nothing));
            let mut folded_vis = shown(true);
            folded_vis.fundos = false;
            let folded = laid(screen, folded_vis, showing(OpenItem::Nothing));
            let metrics = window_metrics(screen.size(), SizeChoice::Auto);
            let folded_h =
                metrics.space(patmos_kit::space::MD) * 2.0 + metrics.px(patmos_kit::size::CONTROL);
            assert_eq!(folded.fundos.height(), folded_h, "{w}x{h}");
            assert_eq!(
                folded.centre.height() - open.centre.height(),
                fundos_strip_height(metrics, 1) - folded_h,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn strip_heights_follow_the_shown_rows_and_keep_the_minima() {
        let metrics = Metrics::new(1.0);
        assert!((fundos_strip_height(metrics, 1) - 180.0).abs() < 0.5);
        assert!((fundos_strip_height(metrics, 2) - 308.0).abs() < 0.5);
        assert!((fundos_strip_height(metrics, 4) - 564.0).abs() < 0.5);

        let mut two = shown(true);
        two.fundos_rows = 2;
        let at_680 = laid(window(1280.0, 680.0), two, showing(OpenItem::Song));
        assert!((at_680.fundos.height() - 308.0).abs() < 0.5);
        assert!(at_680.centre.height() + 0.5 >= FUNDOS_CENTRE_MIN);
        assert!((at_680.live_rows.height() - 58.0).abs() < 0.5);

        let mut four = shown(true);
        four.fundos_rows = 4;
        let small = laid(window(1280.0, 680.0), four, showing(OpenItem::Song));
        assert!(
            (small.fundos.height() - 308.0).abs() < 0.5,
            "1280×680 fits 2 rows, saved 4 stays 4"
        );
        assert!(small.centre.height() + 0.5 >= FUNDOS_CENTRE_MIN);
        assert!(small.live_rows.height() + 0.5 >= FUNDOS_LIVE_ROWS_MIN);

        let wide = laid(window(1920.0, 1080.0), four, showing(OpenItem::Song));
        assert!((wide.fundos.height() - 564.0).abs() < 0.5);
        assert!(wide.centre.height() + 0.5 >= FUNDOS_CENTRE_MIN);
        assert!(wide.live_rows.height() + 0.5 >= FUNDOS_LIVE_ROWS_MIN);
        assert_eq!(four.fundos_rows, 4);
    }

    #[test]
    fn floating_regions_are_zero_unless_asked_and_do_not_move_the_body() {
        let screen = window(1280.0, 680.0);
        let body = laid(screen, shown(true), showing(OpenItem::Song));
        assert_eq!(body.topic.width(), 0.0);
        assert_eq!(body.sheet.width(), 0.0);

        let asked = with_floating(
            screen,
            shown(true),
            showing(OpenItem::Song),
            Floating {
                topic: true,
                topic_span: Span::Big,
                sheet: true,
                sheet_span: Span::Big,
            },
        );
        assert_eq!(chrome(&asked), chrome(&body));
        assert_eq!(centre_of(&asked), centre_of(&body));
        // Big is the window minus the margin, floored at the wide design size: 1184×632.
        assert_eq!(asked.topic, at(48.0, 24.0, 1184.0, 632.0));
        assert_eq!(asked.sheet, at(48.0, 24.0, 1184.0, 632.0));
        assert_inside(screen, asked.topic);
        assert_inside(screen, asked.sheet);

        for (w, h) in [(1280.0, 680.0), (1920.0, 1010.0), (960.0, 510.0)] {
            let small = with_floating(
                window(w, h),
                shown(true),
                showing(OpenItem::Nothing),
                Floating {
                    topic: true,
                    sheet: true,
                    ..Floating::default()
                },
            );
            for rect in [small.topic, small.sheet] {
                assert_inside(window(w, h), rect);
            }
        }
    }

    #[test]
    fn regions_follow_a_window_that_is_not_at_the_origin() {
        let origin = laid(window(1280.0, 680.0), shown(true), showing(OpenItem::Song));
        let moved = laid(
            Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(1280.0, 680.0)),
            shown(true),
            showing(OpenItem::Song),
        );
        let by = Vec2::new(10.0, 20.0);
        assert_eq!(moved.top, origin.top.translate(by));
        assert_eq!(moved.rail, origin.rail.translate(by));
        assert_eq!(moved.panel, origin.panel.translate(by));
        assert_eq!(moved.centre, origin.centre.translate(by));
        assert_eq!(moved.header, origin.header.translate(by));
        assert_eq!(moved.slides, origin.slides.translate(by));
        assert_eq!(moved.graph, origin.graph.translate(by));
        assert_eq!(moved.preview, origin.preview.translate(by));
        assert_eq!(moved.monitors, origin.monitors.translate(by));
        assert_eq!(moved.live_monitor, origin.live_monitor.translate(by));
        assert_eq!(moved.live_rows, origin.live_rows.translate(by));
        assert_eq!(moved.fundos, origin.fundos.translate(by));
        assert_eq!(moved.video_bar, origin.video_bar.translate(by));
        assert_eq!(moved.notice, origin.notice.translate(by));
    }

    #[test]
    fn regions_tile_the_window_and_stay_inside_it() {
        let sizes = [
            (1280.0, 680.0),
            (1920.0, 1080.0),
            (1920.0, 1010.0),
            (960.0, 510.0),
        ];
        let mut layouts = Vec::new();
        for &(w, h) in &sizes {
            let base = shown(true);
            layouts.push((window(w, h), base, showing(OpenItem::Nothing), true));
            layouts.push((window(w, h), base, showing(OpenItem::Song), true));
            let mut panel_off = shown(true);
            panel_off.panel = false;
            layouts.push((window(w, h), panel_off, showing(OpenItem::Deck), true));
            layouts.push((window(w, h), base, showing(OpenItem::Image), true));
            let mut monitors_off = shown(false);
            monitors_off.live_monitor = false;
            layouts.push((window(w, h), monitors_off, showing(OpenItem::Nothing), true));
            let mut backgrounds = shown(true);
            backgrounds.preview = false;
            layouts.push((window(w, h), backgrounds, showing(OpenItem::Song), true));
            let mut preview_only = shown(true);
            preview_only.live_monitor = false;
            layouts.push((window(w, h), preview_only, showing(OpenItem::Video), true));
            layouts.push((
                window(w, h),
                shown(true),
                Centre {
                    open: OpenItem::Song,
                    busy: Busy::Recording,
                    page: false,
                    fundos_expanded: false,
                },
                true,
            ));
            layouts.push((
                window(w, h),
                shown(true),
                Centre {
                    open: OpenItem::Song,
                    busy: Busy::None,
                    page: true,
                    fundos_expanded: false,
                },
                true,
            ));
            layouts.push((
                window(w, h),
                shown(true),
                Centre {
                    open: OpenItem::Song,
                    busy: Busy::None,
                    page: false,
                    fundos_expanded: true,
                },
                true,
            ));
        }
        for (window, visibility, centre, covers) in layouts {
            let regions = laid(window, visibility, centre);
            assert_tiled(window, &regions, covers);
        }
    }

    fn assert_tiled(window: Rect, regions: &Regions, covers: bool) {
        for rect in [
            regions.top,
            regions.bottom,
            regions.rail,
            regions.panel,
            regions.run_order,
            regions.topic,
            regions.sheet,
            regions.centre,
            regions.header,
            regions.hint,
            regions.graph,
            regions.slides,
            regions.preview,
            regions.viewer,
            regions.notice,
            regions.progress,
            regions.monitors,
            regions.live_monitor,
            regions.live_rows,
            regions.fundos,
            regions.video_bar,
            regions.editor,
        ] {
            assert_inside(window, rect);
        }
        // The progress bar is under the centre, or under a page's editor.
        let holds = |room: Rect| room.expand(0.1).contains_rect(regions.progress);
        assert!(holds(regions.centre) || holds(regions.editor));
        assert!(regions.notice.right() <= regions.monitors.right() + 0.1);
        assert!(regions.notice.top() >= regions.monitors.top() - 0.1);
        assert!(regions.notice.bottom() <= regions.monitors.bottom() + 0.1);
        if regions.fundos_expanded {
            assert_eq!(regions.fundos, regions.centre);
            assert!((regions.fundos.left() - regions.centre.left()).abs() < 0.1);
            assert!(
                (regions.fundos.right() - regions.monitors.left()).abs() < 0.1
                    || regions.monitors.width() <= 0.5
            );
            assert!((regions.fundos.bottom() - regions.bottom.top()).abs() < 0.1);
            if regions.monitors.width() > 0.5 {
                assert!((regions.monitors.bottom() - regions.bottom.top()).abs() < 0.1);
            }
        } else if regions.fundos.height() > 0.1 {
            assert!((regions.fundos.top() - regions.centre.bottom()).abs() < 0.1);
            assert!((regions.fundos.left() - regions.centre.left()).abs() < 0.1);
            assert!((regions.fundos.right() - window.right()).abs() < 0.1);
            assert!((regions.fundos.bottom() - regions.bottom.top()).abs() < 0.1);
            if regions.monitors.width() > 0.5 {
                assert!((regions.monitors.bottom() - regions.fundos.top()).abs() < 0.1);
            }
        } else {
            assert!(regions.editor.height() > 0.5, "a hidden strip is a page");
            if regions.monitors.width() > 0.5 {
                assert!((regions.monitors.bottom() - regions.bottom.top()).abs() < 0.1);
            }
        }
        assert!((regions.bottom.bottom() - window.bottom()).abs() < 0.1);
        assert!((regions.bottom.left() - window.left()).abs() < 0.1);
        assert!((regions.bottom.right() - window.right()).abs() < 0.1);
        let mut leaves = leaves(regions);
        if regions.run_order.width() <= 0.5 {
            leaves.push(regions.panel);
        }
        if let Some(gap) = monitor_gap(regions) {
            assert_inside(window, gap);
            leaves.push(gap);
        }
        for (i, a) in leaves.iter().enumerate() {
            for b in leaves.iter().skip(i + 1) {
                let inter = a.intersect(*b);
                assert!(
                    inter.width() <= 0.5 || inter.height() <= 0.5,
                    "{a:?} overlaps {b:?}"
                );
            }
        }
        if covers {
            let sum: f32 = leaves.iter().map(|rect| rect.width() * rect.height()).sum();
            let all = window.width() * window.height();
            assert!((sum - all).abs() < 1.0, "covered {sum} of {all}");
        }
    }

    /// The empty space under the live rows (or under Programa, when the rows do not fit).
    fn monitor_gap(regions: &Regions) -> Option<Rect> {
        if regions.monitors.width() <= 0.5 || regions.monitors.height() <= 0.5 {
            return None;
        }
        let used = if regions.live_rows.height() > 0.5 {
            regions.live_rows.bottom()
        } else if regions.live_monitor.height() > 0.5 {
            regions.live_monitor.bottom()
        } else {
            regions.monitors.top()
        };
        let gap = Rect::from_min_max(
            Pos2::new(regions.monitors.left(), used),
            regions.monitors.max,
        );
        (gap.height() > 0.5).then_some(gap)
    }

    fn leaves(regions: &Regions) -> Vec<Rect> {
        let mut out = vec![regions.top, regions.bottom];
        for rect in [
            regions.run_order,
            regions.header,
            regions.hint,
            regions.graph,
            regions.slides,
            regions.preview,
            regions.viewer,
            regions.live_monitor,
            regions.live_rows,
            regions.fundos,
            regions.editor,
        ] {
            if rect.width() > 0.5 && rect.height() > 0.5 {
                out.push(rect);
            }
        }
        out
    }

    fn assert_inside(window: Rect, rect: Rect) {
        let edge = 0.1;
        assert!(rect.left() >= window.left() - edge, "left {rect:?}");
        assert!(rect.top() >= window.top() - edge, "top {rect:?}");
        if rect.width() > 0.0 {
            assert!(rect.right() <= window.right() + edge, "right {rect:?}");
        }
        if rect.height() > 0.0 {
            assert!(rect.bottom() <= window.bottom() + edge, "bottom {rect:?}");
        }
    }

    #[test]
    fn placeholders_take_enabled_flags_from_busy() {
        let idle = RegionFlags::from_busy(Busy::None);
        assert!(idle.top && idle.panel && idle.centre && idle.monitors && idle.video);
        assert!(idle.editor);

        let recording = RegionFlags::from_busy(Busy::Recording);
        assert!(recording.monitors && recording.editor);
        assert!(!recording.top && !recording.panel && !recording.centre && !recording.video);
    }

    #[test]
    fn visibility_defaults_when_the_keys_are_missing_and_round_trips() {
        let mut library = patmos_library::Library::open_in_memory().expect("library");
        let loaded = Visibility::load(&library, true);
        assert_eq!(
            loaded,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview: true,
            }
        );

        let stored = Visibility {
            panel: false,
            live_monitor: true,
            strip: false,
            graph: true,
            fundos: true,
            fundos_rows: 1,
            preview: true,
        };
        for (key, value) in stored.entries() {
            library.set_setting(key, &value).expect("save");
        }
        assert_eq!(library.setting(KEY_PANEL).unwrap().as_deref(), Some("0"));
        assert_eq!(library.setting(KEY_LIVE).unwrap().as_deref(), Some("1"));
        assert_eq!(library.setting(KEY_STRIP).unwrap().as_deref(), Some("0"));
        assert_eq!(library.setting(KEY_GRAPH).unwrap().as_deref(), Some("1"));
        assert_eq!(library.setting("preview_mode").unwrap(), None);
        let again = Visibility::load(&library, false);
        assert!(!again.panel && again.live_monitor && !again.strip && again.graph);
        assert!(!again.preview);
    }

    #[test]
    fn fundos_entries_are_one_when_open_and_zero_when_folded() {
        let open = shown(true);
        assert!(open.entries().contains(&("ui_fundos", "1".to_string())));
        let mut folded = shown(true);
        folded.fundos = false;
        assert!(folded.entries().contains(&("ui_fundos", "0".to_string())));
    }

    #[test]
    fn unreadable_visibility_uses_the_default() {
        let mut library = patmos_library::Library::open_in_memory().expect("library");
        library.set_setting(KEY_PANEL, "yes").unwrap();
        library.set_setting(KEY_GRAPH, "2").unwrap();
        library.set_setting(KEY_STRIP, "").unwrap();
        library.set_setting(KEY_LIVE, "0").unwrap();
        let loaded = Visibility::load(&library, false);
        assert!(loaded.panel);
        assert!(!loaded.graph);
        assert!(loaded.strip);
        assert!(!loaded.live_monitor);
    }

    #[test]
    fn the_program_outline_is_amber_only_while_live_and_the_projector_is_open() {
        use patmos_kit::ThemeExt;

        for (kind, projection, live) in [
            (super::top_bar::Kind::Nothing, true, false),
            (super::top_bar::Kind::Song, false, false),
            (super::top_bar::Kind::Song, true, true),
            (super::top_bar::Kind::Video, true, true),
        ] {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let tr = crate::i18n::Tr::new("pt-BR");
            let mut input = sample_frame();
            input.bar.kind = kind;
            input.bar.projection = projection;
            let mut picture = None;
            let mut emphasis = egui::Color32::TRANSPARENT;
            let mut quiet = egui::Color32::TRANSPARENT;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(window(1280.0, 680.0)),
                    ..Default::default()
                },
                |ui| {
                    let theme = ui.theme();
                    emphasis = theme.emphasis;
                    quiet = theme.border.control;
                    let out = frame(ui, shown(true), showing(OpenItem::Nothing), &tr, &input);
                    picture = out.live_picture;
                },
            );
            let picture = picture.expect("picture");
            let target = if live { picture.expand(1.0) } else { picture };
            let stroke = outline_at(&output.shapes, target).unwrap_or_else(|| {
                panic!("no outline at {target:?} for {kind:?} projection {projection}")
            });
            if live {
                assert!(
                    (stroke.width - super::monitors::LIVE_STROKE).abs() < 0.1,
                    "{stroke:?}"
                );
                assert_eq!(stroke.color, emphasis);
            } else {
                assert!((stroke.width - 1.0).abs() < 0.1, "{stroke:?}");
                assert_eq!(stroke.color, quiet);
            }
            output.textures_delta.clear();
        }
    }

    fn outline_at(shapes: &[egui::epaint::ClippedShape], target: Rect) -> Option<egui::Stroke> {
        fn walk(shape: &egui::Shape, target: Rect, found: &mut Option<egui::Stroke>) {
            match shape {
                egui::Shape::Rect(rect) => {
                    let same = (rect.rect.left() - target.left()).abs() < 1.5
                        && (rect.rect.top() - target.top()).abs() < 1.5
                        && (rect.rect.width() - target.width()).abs() < 1.5
                        && (rect.rect.height() - target.height()).abs() < 1.5;
                    if same && rect.stroke.width > 0.0 {
                        *found = Some(rect.stroke);
                    }
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, target, found);
                    }
                }
                _ => {}
            }
        }
        let mut found = None;
        for clipped in shapes {
            walk(&clipped.shape, target, &mut found);
        }
        found
    }

    #[test]
    fn a_notice_action_is_reported_and_does_not_close_the_bar() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = crate::i18n::Tr::new("pt-BR");
        let size = window(1280.0, 680.0);
        let regions = laid(size, shown(true), showing(OpenItem::Song));
        let mut input = sample_frame();
        input.notice = Some("Exportação pronta.");
        input.notice_action = Some("Mostrar na pasta");
        let metrics = window_metrics(size.size(), SizeChoice::Auto);
        let action = {
            // The kit puts the action across the bottom of the card.
            Pos2::new(
                regions.notice.center().x,
                regions.notice.bottom()
                    - metrics.space(patmos_kit::space::MD)
                    - metrics.px(patmos_kit::size::CONTROL_SM) * 0.5,
            )
        };
        let mut outs = Vec::new();
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(action)],
            vec![egui::Event::PointerButton {
                pos: action,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos: action,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(size),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(frame(ui, shown(true), showing(OpenItem::Song), &tr, &input)),
            )
            .drop_without_applying_deltas();
            outs.push(out.expect("frame"));
        }
        assert!(
            outs.iter().any(|out| out.notice_action),
            "Mostrar na pasta reports the action"
        );
        assert!(
            outs.iter().all(|out| !out.notice_closed),
            "the action does not close the bar by itself"
        );
    }

    #[test]
    fn frame_paints_without_a_gpu() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = crate::i18n::Tr::new("pt-BR");
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(window(1280.0, 680.0)),
                ..Default::default()
            },
            |ui| {
                let input = sample_frame();
                let _ = frame(ui, shown(true), showing(OpenItem::Song), &tr, &input);
            },
        )
        .drop_without_applying_deltas();
    }

    #[test]
    fn the_split_puts_the_rows_under_programa() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1080.0)] {
            let regions = laid(window(w, h), shown(true), showing(OpenItem::Song));
            assert_eq!(
                regions.live_rows.top(),
                regions.live_monitor.bottom(),
                "{w}x{h}"
            );
            assert_eq!(
                regions.live_rows.bottom(),
                regions.monitors.bottom(),
                "{w}x{h}"
            );
            assert_eq!(
                regions.live_rows.width(),
                regions.monitors.width(),
                "{w}x{h}"
            );
            assert!(regions.live_rows.height() > 0.0, "{w}x{h}");
        }
        let mut no_monitor = shown(true);
        no_monitor.live_monitor = false;
        let hidden = laid(window(1280.0, 680.0), no_monitor, showing(OpenItem::Song));
        assert_eq!(hidden.live_rows.height(), 0.0);
    }

    #[test]
    fn the_live_rows_fill_the_column_under_programa_in_every_size() {
        for (w, h) in [
            (1280.0, 680.0),
            (1920.0, 1080.0),
            (1280.0, 480.0),
            (1280.0, 320.0),
        ] {
            let regions = laid(window(w, h), shown(true), showing(OpenItem::Song));
            assert_eq!(
                regions.live_rows.top(),
                regions.live_monitor.bottom(),
                "{w}x{h}"
            );
            if (w, h) == (1280.0, 320.0) {
                // Scale stays 0.75. The one-row strip takes 151.5 of the 269-tall body, and
                // Programa takes what remains, so the rows have no room.
                assert_eq!(regions.live_rows.height(), 0.0, "{w}x{h}");
                assert_eq!(regions.live_rows.width(), 0.0, "{w}x{h}");
            } else {
                assert_eq!(
                    regions.live_rows.bottom(),
                    regions.monitors.bottom(),
                    "{w}x{h}"
                );
                assert_eq!(
                    regions.live_rows.width(),
                    regions.monitors.width(),
                    "{w}x{h}"
                );
                assert!(regions.live_rows.height() > 0.0, "{w}x{h}");
            }
        }
        let mut no_monitor = shown(true);
        no_monitor.live_monitor = false;
        let hidden = laid(window(1280.0, 680.0), no_monitor, showing(OpenItem::Song));
        assert_eq!(hidden.live_rows.height(), 0.0);
    }

    #[test]
    fn zoom_factor_is_never_set_and_the_output_reads_no_metrics() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let banned = concat!("set_zoom", "_factor");
        let mut files = Vec::new();
        collect_rust(&src, &mut files);
        assert!(files.len() > 20, "expected the crate sources");
        // The design harness zooms its own window to one pixel per point so its PNGs are
        // the frame's size; it never runs in the operator app.
        let harness = src.join("app").join("design");
        for path in files.iter().filter(|path| !path.starts_with(&harness)) {
            let text = std::fs::read_to_string(path).expect("read source");
            assert!(!text.contains(banned), "{}", path.display());
        }
        let output = std::fs::read_to_string(src.join("output.rs")).expect("output.rs");
        let metrics = concat!("Me", "trics");
        assert!(
            !output.contains(metrics),
            "output.rs names the operator scale"
        );
    }

    fn sample_frame() -> FrameIn<'static> {
        FrameIn {
            find_any: None,
            bar: super::top_bar::BarState {
                kind: super::top_bar::Kind::Nothing,
                motion: super::top_bar::Motion {
                    previous: false,
                    next: false,
                },
                auto_running: false,
                auto_mark: super::top_bar::AutoMark::Off,
                recording: false,
                next_item: false,
                black: false,
                hide_text: false,
                hide_background: false,
                title: None,
                place: None,
                panel: true,
                live_monitor: true,
                preview: false,
                graph: false,
                projection: true,
                projection_hidden: false,
                projector_gone: false,
                run_order: true,
                frozen: false,
                announcements: 0,
                on_output: false,
                wired: super::top_bar::Wired {
                    auto: false,
                    freeze: false,
                    announce: false,
                },
                floating: FloatingState::default(),
                marks: super::settings::Marks::default(),
                native_menu: false,
                window_drag: false,
                left_inset: 0.0,
                captions: false,
            },
            notice: Some("O item no ar não está mais no roteiro."),
            notice_warning: false,
            notice_count: None,
            add_in: None,
            fundo_side: None,
            programa: Default::default(),
            notice_action: None,
            progress: None,
            monitors: super::monitors::State {
                live_heading: "Ao vivo · —",
                live_badge: None,
                frozen: None,
                background: None,
                auto_mark: super::top_bar::AutoMark::Off,
                auto_label: "",
                waiting: "Auto aguardando · aperte →",
                output_aspect: 16.0 / 9.0,
            },
            live_rows: None,
            floating: FloatingState::default(),
            settings: None,
            settings_nav: None,
            settings_can_undo: false,
            size_choice: SizeChoice::Auto,
            setup: None,
            fundo: None,
            text_models: None,
            library: None,
            page: None,
            song_page: None,
            new_song: None,
            compare: None,
            edit_file: None,
            edit_deck: None,
            edit_fundo: None,
            dialog: false,
            viewer: None,
            run_order: super::run_order::State {
                rows: &[],
                heading: "",
                date: "",
                count: "",
                template: None,
                locked: false,
                can_close: false,
                confirm: None,
                checks: &[],
                name_edit: None,
                ready: Default::default(),
                projection: true,
                pick: &super::run_order::NO_PICK,
                one_open: true,
                missing: &[],
            },
            open_item: None,
            song: None,
            backgrounds: super::backgrounds::State {
                playlists: &[],
                playlist: 0,
                filter: None,
                sort: Default::default(),
                order: &[],
                tiles: &[],
                chosen: None,
                scope: super::backgrounds::Scope::default(),
                hidden: false,
                selected: &[],
                enabled: true,
                encaixe: None,
                looks: &[],
                rows: 1,
                search: "",
                colour_on: false,
                expanded: false,
            },
            bg_preview: None,
            start: None,
            recording: None,
        }
    }

    fn drop_highlight_in(
        shapes: &[egui::epaint::ClippedShape],
        strip: Rect,
        tint: egui::Color32,
    ) -> Option<Rect> {
        fn walk(shape: &egui::Shape, strip: Rect, tint: egui::Color32, found: &mut Option<Rect>) {
            match shape {
                egui::Shape::Rect(rect)
                    if rect.fill == tint
                        && rect.rect.width() > 8.0
                        && rect.rect.height() > 8.0
                        && strip.intersects(rect.rect) =>
                {
                    *found = Some(rect.rect);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, strip, tint, found);
                    }
                }
                _ => {}
            }
        }
        let mut found = None;
        for clipped in shapes {
            walk(&clipped.shape, strip, tint, &mut found);
        }
        found
    }

    #[test]
    fn a_library_drop_highlight_lands_in_the_strip_out_to_the_right_edge() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = crate::i18n::Tr::new("pt-BR");
        let size = window(1280.0, 680.0);
        let regions = laid(size, shown(true), showing(OpenItem::Song));
        assert_eq!(regions.fundos.right(), size.right());
        assert!(regions.notice.bottom() <= regions.fundos.top());
        let mut input = sample_frame();
        input.notice = None;
        let hover = regions.fundos.center();
        let tint = patmos_kit::Theme::patmos().drop_tint;
        let mut highlight = None;
        for events in [Vec::new(), vec![egui::Event::PointerMoved(hover)]] {
            let raw = egui::RawInput {
                screen_rect: Some(size),
                events,
                hovered_files: vec![egui::HoveredFile::default()],
                ..Default::default()
            };
            let mut output = ctx.run_ui(raw, |ui| {
                let _ = frame(ui, shown(true), showing(OpenItem::Song), &tr, &input);
            });
            highlight = drop_highlight_in(&output.shapes, regions.fundos, tint);
            output.textures_delta.clear();
        }
        let slot = highlight.expect("the drop highlight is painted in the strip");
        assert!(regions.fundos.contains_rect(slot.shrink(0.5)), "{slot:?}");
        assert!(slot.right() <= regions.fundos.right() + 0.5);
    }

    #[test]
    fn the_notice_bar_prefers_a_notice_and_keeps_the_background_error() {
        let recovery = "O item no ar não está mais no roteiro.";
        let background = "background: missing.png: no such file";
        assert_eq!(
            notice_line(Some(recovery), Some(background), false),
            Some((recovery, false))
        );
        assert_eq!(
            notice_line(None, Some(background), false),
            Some((background, true))
        );
        assert_eq!(notice_line(None, Some(background), true), None);
        assert_eq!(notice_line(Some(""), Some(""), false), None);
        assert_eq!(
            notice_line(Some(""), Some(background), false),
            Some((background, true))
        );
    }

    fn click_frame(
        ctx: &egui::Context,
        size: Rect,
        centre: Centre,
        input: &FrameIn<'_>,
        pos: Pos2,
    ) -> FrameOut {
        let tr = crate::i18n::Tr::new("pt-BR");
        let mut last = None;
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(size),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(frame(ui, shown(true), centre, &tr, input)),
            )
            .drop_without_applying_deltas();
            last = out;
        }
        last.expect("frame")
    }

    #[test]
    fn expanded_keeps_programa_live_rows_roteiro_and_the_bottom_bar_clickable() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let size = window(1280.0, 680.0);
        let centre = expanded();
        let regions = laid(size, shown(true), centre);
        let metrics = window_metrics(size.size(), SizeChoice::Auto);
        let rows = [super::run_order::Row {
            id: 1,
            kind: super::run_order::Kind::Song,
            title: "Hino",
            live: true,
            selected: true,
            swatch: None,
            menu: super::run_order::Menu::default(),
            air: None,
            special: false,
            fixed: false,
            auto: None,
        }];
        let live = super::live_rows::State {
            title: "Hino".to_owned(),
            rows: vec![
                super::live_rows::Row {
                    heading: "Verso".to_owned(),
                    lines: vec!["um".to_owned()],
                },
                super::live_rows::Row {
                    heading: "Refrão".to_owned(),
                    lines: vec!["dois".to_owned()],
                },
            ],
            live: Some(0),
            next: Some((1, "Próximo →".to_owned())),
            end: None,
            clickable: true,
            video: None,
        };
        let mut input = sample_frame();
        input.bar.kind = super::top_bar::Kind::Song;
        input.bar.on_output = true;
        input.run_order.rows = &rows;
        input.run_order.heading = "Culto";
        input.run_order.locked = true;
        input.live_rows = Some(live);
        input.notice = Some("Aviso");

        let idle = click_frame(
            &ctx,
            size,
            centre,
            &input,
            Pos2::new(regions.fundos.center().x, regions.fundos.top() + 8.0),
        );
        assert!(idle.live_picture.is_some(), "Programa stays visible");
        assert!(regions.live_rows.height() > 0.5);
        assert!(regions.run_order.width() > 0.5);
        assert!(regions.bottom.height() > 0.5);

        let parts = super::run_order::parts(regions.run_order, metrics);
        // The first row is under the list's "Seções" header.
        let row = Pos2::new(
            parts.list.left() + 24.0,
            parts.list.top() + metrics.px(55.0),
        );
        let roteiro = click_frame(&ctx, size, centre, &input, row);
        assert!(
            roteiro
                .run_order
                .iter()
                .any(|intent| matches!(intent, super::run_order::Intent::Select { id: 1, .. })),
            "{:?}",
            roteiro.run_order
        );

        let mut live_hit = false;
        let mut y = regions.live_rows.top() + 8.0;
        while y < regions.live_rows.bottom() {
            let live_out = click_frame(
                &ctx,
                size,
                centre,
                &input,
                Pos2::new(regions.live_rows.center().x, y),
            );
            if live_out
                .live_rows
                .iter()
                .any(|intent| matches!(intent, super::live_rows::Intent::GoTo(1)))
            {
                live_hit = true;
                break;
            }
            y += 8.0;
        }
        assert!(live_hit, "a live row under Programa takes a click");

        let commands = bottom_parts(&regions, metrics).commands;
        let mut black = false;
        let mut x = commands.left() + 8.0;
        while x < commands.right() {
            let out = click_frame(
                &ctx,
                size,
                centre,
                &input,
                Pos2::new(x, commands.center().y),
            );
            if out
                .intents
                .iter()
                .any(|intent| matches!(intent, super::top_bar::Intent::Black))
            {
                black = true;
                break;
            }
            x += 8.0;
        }
        assert!(black, "F3 on the bottom bar still takes a click");
    }

    #[test]
    fn a_notice_paints_on_the_expanded_panel() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = crate::i18n::Tr::new("pt-BR");
        let size = window(1280.0, 680.0);
        let centre = expanded();
        let regions = laid(size, shown(true), centre);
        let mut input = sample_frame();
        input.notice = Some("O item no ar não está mais no roteiro.");
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(size),
                    ..Default::default()
                },
                |ui| {
                    let _ = frame(ui, shown(true), centre, &tr, &input);
                },
            );
            shapes = output.shapes;
            output.textures_delta.clear();
        }
        let painted = shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => {
                regions.notice.contains_rect(rect.rect.shrink(1.0))
                    || (rect.rect.intersects(regions.notice)
                        && rect.rect.bottom() <= regions.fundos.bottom() + 0.5
                        && rect.rect.top() >= regions.notice.top() - 0.5)
            }
            egui::Shape::Text(text) => regions.notice.contains(text.pos),
            _ => false,
        });
        assert!(painted, "the notice is painted over the expanded panel");
        assert!(regions.notice.bottom() <= regions.fundos.bottom() + 0.1);
        assert!(regions.notice.top() >= regions.fundos.top());
    }

    fn collect_rust(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                collect_rust(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
}

#[cfg(test)]
mod sheet_size_tests {
    use super::*;

    fn win(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    const SIZES: [(f32, f32); 4] = [
        (1280.0, 680.0),
        (1920.0, 1080.0),
        (960.0, 510.0),
        (1600.0, 680.0),
    ];

    #[test]
    fn a_work_sheet_is_the_window_minus_the_margin_and_centred() {
        for (w, h) in SIZES {
            let window = win(w, h);
            let metrics = window_metrics(window.size(), SizeChoice::Auto);
            let margin = metrics.px(SHEET_MARGIN);
            let rect = sheet_rect(window, metrics);
            assert_eq!(rect.center().x, w * 0.5, "{w}x{h}");
            assert!((rect.center().y - h * 0.5).abs() <= 1.0, "{w}x{h}");
            assert!(rect.width() >= w - margin * 2.0 - 0.5, "{w}x{h}");
            assert!(rect.height() >= h - margin * 2.0 - 0.5, "{w}x{h}");
        }
        // 1920×1080 draws at scale 1: the window minus the 48-point margin on each side.
        let big = sheet_rect(
            win(1920.0, 1080.0),
            window_metrics(Vec2::new(1920.0, 1080.0), SizeChoice::Auto),
        );
        assert_eq!(
            big,
            Rect::from_min_size(Pos2::new(48.0, 48.0), Vec2::new(1824.0, 984.0))
        );
    }

    #[test]
    fn a_work_sheet_depends_on_the_window_only_and_is_never_smaller_than_before() {
        let kinds = [(440.0, 480.0), (560.0, 520.0), (SHEET_WIDE_W, SHEET_WIDE_H)];
        for (w, h) in SIZES {
            let window = win(w, h);
            let metrics = window_metrics(window.size(), SizeChoice::Auto);
            for (dw, dh) in kinds {
                let now = work_sheet(window, metrics, dw, dh);
                assert_eq!(now, work_sheet(window, metrics, dw, dh));
                let old = fitted(window, metrics, dw, dh);
                assert!(
                    now.width() >= old.width() && now.height() >= old.height(),
                    "{w}x{h}"
                );
                assert!(window.expand(0.5).contains_rect(now), "{w}x{h}");
            }
            let small = span_rect(window, metrics, Span::Small);
            let medium = span_rect(window, metrics, Span::Medium);
            let big = span_rect(window, metrics, Span::Big);
            assert!(
                small.width() + 0.5 < medium.width() && medium.width() + 0.5 < big.width(),
                "{w}x{h}: {small:?} {medium:?} {big:?}"
            );
            assert!(
                small.height() + 0.5 < medium.height() && medium.height() <= big.height() + 0.5,
                "{w}x{h}: {small:?} {medium:?} {big:?}"
            );
            for rect in [small, medium, big] {
                assert!(
                    (rect.center().x - window.center().x).abs() <= 1.0,
                    "{w}x{h}"
                );
                assert!(window.expand(0.5).contains_rect(rect), "{w}x{h}");
            }
            // The window moved: the sheet moves with it and keeps its size.
            let moved = Rect::from_min_size(Pos2::new(10.0, 20.0), window.size());
            let a = work_sheet(window, metrics, SHEET_WIDE_W, SHEET_WIDE_H);
            let b = work_sheet(moved, metrics, SHEET_WIDE_W, SHEET_WIDE_H);
            assert_eq!(b, a.translate(Vec2::new(10.0, 20.0)));
        }
    }
}
