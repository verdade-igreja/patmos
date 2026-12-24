//! Part 13 draft: the Fundos panel, full width under the centre, with rows, search and expand.
//!
//! Drawn by the design screens `fundos-a` (position bar) and `fundos-b` (tile-size slider).
//! Layout code here is meant to move into `backgrounds.rs` and `shell.rs` after the owner
//! picks a variant. It paints one still frame and pushes no intents.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Icon, IconButton, Metrics, Segmented, Size, TextInput, TextRole, ThemeExt, Variant,
    Width, size, space,
};

use super::fundo::{self, TileIn as LookTile};
use super::monitors::{self, LIVE_STROKE};
use super::purpose::{Purpose, PurposeExt};
use super::run_order::{Swatch, paint_swatch};
use super::window_metrics::DESIGN_W;
use super::{SizeChoice, window_metrics};
use crate::i18n::Tr;

/// Padding around the strip, at scale 1. Same as today's `space::MD`.
pub(crate) const PAD: f32 = space::MD;
/// Gap between tiles, header and grid, and tiles and the bar.
pub(crate) const GAP: f32 = space::SM;
/// Header row, one line when docked.
pub(crate) const HEADER_H: f32 = size::CONTROL;
/// Name under a tile.
pub(crate) const CAPTION_H: f32 = size::CAPTION_H;
/// Picture height of a default 16:9 tile. Same as today's one-row strip.
pub(crate) const PIC_H: f32 = 104.0;
/// Position bar (`fundos-a`) or tile-size slider track (`fundos-b`).
pub(crate) const BAR_H: f32 = 16.0;
/// Painted track of the position bar and the tile-size slider.
const TRACK_H: f32 = space::XS;
/// Shortest thumb of the position bar.
const THUMB_MIN: f32 = size::CONTROL_SM;
/// Radius of the tile-size slider thumb.
const THUMB_R: f32 = space::SM;
/// Up and down arrows, a column on the right of the grid.
pub(crate) const ARROW_W: f32 = size::CONTROL_SM;
/// Smallest picture height the tile-size slider (`fundos-b`) reaches.
pub(crate) const PIC_MIN: f32 = 72.0;
/// Largest picture height the tile-size slider reaches.
pub(crate) const PIC_MAX: f32 = 140.0;
/// Centre keeps at least its header plus this, at scale 1.
pub(crate) const CENTRE_MIN: f32 = 160.0;
/// Live rows under Programa keep at least this, at scale 1. 2 rows at 1280×680 leave 48.
pub(crate) const LIVE_ROWS_MIN: f32 = 48.0;
/// Search field, at scale 1, when the header has room.
pub(crate) const SEARCH_W: f32 = 148.0;
/// Search field when the header is tight (English at 1280).
pub(crate) const SEARCH_MIN: f32 = 96.0;
/// Playlist button, at scale 1.
pub(crate) const PLAYLIST_W: f32 = 112.0;
/// Playlist button when the header is tight.
pub(crate) const PLAYLIST_MIN: f32 = 88.0;
/// "Novo fundo" / "New background".
pub(crate) const NEW_W: f32 = 132.0;
/// Rows button.
pub(crate) const ROWS_W: f32 = 96.0;
/// Colour button.
pub(crate) const COLOUR_W: f32 = 72.0;
/// Kind tabs, four labels: Imagens / Vídeos / Animados / Gerados.
pub(crate) const KIND_W: f32 = 400.0;
/// Kind tabs when the header is tight. "Generated" is the longest label; 328 is the most the
/// 1280 header can give the four tabs without moving search.
pub(crate) const KIND_MIN: f32 = 328.0;
/// Heading "Fundos" / "Backgrounds".
pub(crate) const LABEL_W: f32 = 108.0;

const TOP_H: f32 = 36.0;
const BOTTOM_H: f32 = 32.0;
const PANEL_MIN: f32 = 252.0;
const PANEL_MAX: f32 = 320.0;
const RIGHT_MIN: f32 = 304.0;
const RIGHT_MAX: f32 = 384.0;
const RIGHT_RATE: f32 = 8.0;

/// Which of the two readings of the horizontal slider this screen draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VariantKind {
    /// Position bar under the tiles.
    Position,
    /// Tile-size slider under the tiles.
    Size,
}

/// Docked, expanded, or hidden because a page is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Docked { rows: usize },
    Expanded,
    Page,
}

/// One file tile in the fixture.
#[derive(Clone, Copy)]
pub(crate) struct Tile<'a> {
    pub name: &'a str,
    pub video: bool,
    pub on_air: bool,
    pub fill: Color32,
    /// Bottom of a generated still. Equal to [`Self::fill`] for a flat colour.
    pub bottom: Color32,
}

/// What the draft panel draws.
pub(crate) struct Panel<'a> {
    pub mode: Mode,
    pub kind: VariantKind,
    pub tab: usize,
    pub playlist: &'a str,
    pub search: &'a str,
    pub colour_on: bool,
    pub tiles: &'a [Tile<'a>],
    pub looks: &'a [LookTile],
    pub empty: Option<&'a str>,
    pub first_row: usize,
    /// 0 to 1. Tile size on `fundos-b`; unused on `fundos-a`.
    pub size: f32,
}

/// Regions of the redesigned window. Product `shell::layout` is unchanged.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub(crate) struct Regions {
    pub window: Rect,
    pub panel: Rect,
    pub centre: Rect,
    pub monitors: Rect,
    pub live_monitor: Rect,
    pub live_rows: Rect,
    pub fundos: Rect,
    pub shown_rows: usize,
}

/// How many rows of default tiles fit, and the strip height that uses.
pub(crate) fn strip_height(metrics: Metrics, rows: usize, two_line: bool, pic_h: f32) -> f32 {
    let rows = rows.max(1);
    let header = if two_line {
        metrics.px(HEADER_H) * 2.0 + metrics.space(GAP)
    } else {
        metrics.px(HEADER_H)
    };
    let row = metrics.px(pic_h) + metrics.px(CAPTION_H);
    let grid = row * rows as f32 + metrics.space(GAP) * (rows.saturating_sub(1) as f32);
    metrics.space(PAD) * 2.0
        + header
        + metrics.space(GAP)
        + grid
        + metrics.space(GAP)
        + metrics.px(BAR_H)
        + metrics.space(space::XS)
}

fn column_width(window_width: f32, metrics: Metrics, min: f32, max: f32) -> f32 {
    let design_w = window_width / metrics.scale;
    metrics.px((min + (design_w - DESIGN_W) / RIGHT_RATE).clamp(min, max))
}

fn max_rows_that_fit(
    body_h: f32,
    programa_h: f32,
    centre_min: f32,
    live_min: f32,
    metrics: Metrics,
    pic_h: f32,
    cap: usize,
) -> usize {
    let mut best = 1;
    for rows in 1..=cap {
        let strip = strip_height(metrics, rows, false, pic_h);
        let centre = body_h - strip;
        let live = body_h - programa_h - strip;
        if centre + 0.5 >= centre_min && live + 0.5 >= live_min {
            best = rows;
        }
    }
    best
}

/// New outer regions: the strip runs from the roteiro to the right edge.
pub(crate) fn regions(window: Rect, mode: Mode, metrics: Metrics, pic_h: f32) -> Regions {
    let metrics = Metrics::new(metrics.scale);
    let top_h = metrics.px(TOP_H);
    let bottom_h = metrics.px(BOTTOM_H);
    let body = Rect::from_min_max(
        Pos2::new(window.left(), window.top() + top_h),
        Pos2::new(window.right(), window.bottom() - bottom_h),
    );
    let panel_w = column_width(window.width(), metrics, PANEL_MIN, PANEL_MAX);
    let panel = Rect::from_min_size(body.min, Vec2::new(panel_w, body.height()));
    let monitor_w = column_width(window.width(), metrics, RIGHT_MIN, RIGHT_MAX);
    let programa_h = monitors::live_slot_height(monitor_w, metrics);
    let centre_min = metrics.px(CENTRE_MIN);
    let live_min = metrics.px(LIVE_ROWS_MIN);

    match mode {
        Mode::Page | Mode::Expanded => {
            let monitors = Rect::from_min_size(
                Pos2::new(body.right() - monitor_w, body.top()),
                Vec2::new(monitor_w, body.height()),
            );
            let live_monitor = Rect::from_min_size(
                monitors.min,
                Vec2::new(monitor_w, programa_h.min(monitors.height())),
            );
            let live_rows = Rect::from_min_max(
                Pos2::new(monitors.left(), live_monitor.bottom()),
                monitors.max,
            );
            let middle =
                Rect::from_min_max(panel.right_top(), Pos2::new(monitors.left(), body.bottom()));
            let shown = if matches!(mode, Mode::Expanded) {
                rows_in(middle.height(), metrics, true, pic_h)
            } else {
                0
            };
            Regions {
                window,
                panel,
                centre: middle,
                monitors,
                live_monitor,
                live_rows,
                fundos: if matches!(mode, Mode::Expanded) {
                    middle
                } else {
                    Rect::from_min_size(middle.left_bottom(), Vec2::ZERO)
                },
                shown_rows: shown,
            }
        }
        Mode::Docked { rows } => {
            let fit = max_rows_that_fit(
                body.height(),
                programa_h,
                centre_min,
                live_min,
                metrics,
                pic_h,
                4,
            );
            let shown = rows.clamp(1, 4).min(fit);
            let strip_h = strip_height(metrics, shown, false, pic_h);
            let fundos = Rect::from_min_max(
                Pos2::new(panel.right(), body.bottom() - strip_h),
                body.right_bottom(),
            );
            let centre = Rect::from_min_max(
                panel.right_top(),
                Pos2::new(fundos.right() - monitor_w, fundos.top()),
            );
            let monitors = Rect::from_min_max(
                Pos2::new(body.right() - monitor_w, body.top()),
                Pos2::new(body.right(), fundos.top()),
            );
            let live_monitor = Rect::from_min_size(
                monitors.min,
                Vec2::new(monitor_w, programa_h.min(monitors.height())),
            );
            let live_rows = Rect::from_min_max(
                Pos2::new(monitors.left(), live_monitor.bottom()),
                monitors.max,
            );
            Regions {
                window,
                panel,
                centre,
                monitors,
                live_monitor,
                live_rows,
                fundos,
                shown_rows: shown,
            }
        }
    }
}

fn rows_in(height: f32, metrics: Metrics, two_line: bool, pic_h: f32) -> usize {
    let mut best = 1;
    for rows in 1..=12 {
        if strip_height(metrics, rows, two_line, pic_h) <= height + 0.5 {
            best = rows;
        }
    }
    best
}

fn picture_h(kind: VariantKind, size: f32, metrics: Metrics) -> f32 {
    match kind {
        VariantKind::Position => metrics.px(PIC_H),
        VariantKind::Size => {
            let t = size.clamp(0.0, 1.0);
            metrics.px(PIC_MIN + (PIC_MAX - PIC_MIN) * t)
        }
    }
}

/// Default slider value that matches [`PIC_H`].
pub(crate) fn default_size() -> f32 {
    (PIC_H - PIC_MIN) / (PIC_MAX - PIC_MIN)
}

/// Draw the draft panel in `rect`.
pub(crate) fn show(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, panel: &Panel<'_>) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.panel);
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let expanded = matches!(panel.mode, Mode::Expanded);
    let pic = picture_h(panel.kind, panel.size, metrics);
    let pad = metrics.space(PAD);
    let gap = metrics.space(GAP);
    let inner = rect.shrink(pad);
    let header_h = if expanded {
        metrics.px(HEADER_H) * 2.0 + gap
    } else {
        metrics.px(HEADER_H)
    };
    let head = Rect::from_min_size(inner.min, Vec2::new(inner.width(), header_h));
    header(ui, head, metrics, tr, panel, expanded);

    let bar = Rect::from_min_size(
        Pos2::new(inner.left(), inner.bottom() - metrics.px(BAR_H)),
        Vec2::new(inner.width(), metrics.px(BAR_H)),
    );
    let grid_top = head.bottom() + gap;
    let grid = Rect::from_min_max(
        Pos2::new(inner.left(), grid_top),
        Pos2::new(inner.right(), bar.top() - gap),
    );
    let arrows = Rect::from_min_size(
        Pos2::new(grid.right() - metrics.px(ARROW_W), grid.top()),
        Vec2::new(metrics.px(ARROW_W), grid.height()),
    );
    let tiles = Rect::from_min_max(grid.min, Pos2::new(arrows.left() - gap, grid.bottom()));
    draw_arrows(ui, arrows, metrics, tr, panel);
    draw_grid(ui, tiles, metrics, tr, panel, pic);
    draw_bar(ui, bar, metrics, tr, panel);
}

fn header(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    panel: &Panel<'_>,
    expanded: bool,
) {
    let tight = rect.width() / metrics.scale < 1040.0;
    let search_w = if tight { SEARCH_MIN } else { SEARCH_W };
    let playlist_w = if tight { PLAYLIST_MIN } else { PLAYLIST_W };
    let kind_w = if tight { KIND_MIN } else { KIND_W };
    if expanded {
        let gap = metrics.space(GAP);
        let line1 = Rect::from_min_size(rect.min, Vec2::new(rect.width(), metrics.px(HEADER_H)));
        let line2 = Rect::from_min_size(
            Pos2::new(rect.left(), line1.bottom() + gap),
            Vec2::new(rect.width(), metrics.px(HEADER_H)),
        );
        header_line(
            ui, line1, metrics, tr, panel, true, playlist_w, kind_w, search_w,
        );
        header_line(
            ui, line2, metrics, tr, panel, false, playlist_w, kind_w, search_w,
        );
    } else {
        header_line(
            ui, rect, metrics, tr, panel, true, playlist_w, kind_w, search_w,
        );
        // Docked: the rest of the controls share the same line, packed from the right.
        header_tail(ui, rect, metrics, tr, panel, search_w, false);
    }
}

#[allow(clippy::too_many_arguments)]
fn header_line(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    panel: &Panel<'_>,
    first: bool,
    playlist_w: f32,
    kind_w: f32,
    search_w: f32,
) {
    if !first {
        header_tail(ui, rect, metrics, tr, panel, search_w, true);
        return;
    }
    let mut row = at(ui, rect, "fundos-design-head");
    let heading = tr.t("bg-heading");
    let fold = IconButton::new(Icon::CaretDown, &heading)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut row, metrics, "fundos-design-fold");
    let _ = fold;
    row.add_space(metrics.space(GAP));
    let theme = ui.theme();
    patmos_kit::paint_text(
        &row,
        Rect::from_min_size(
            row.cursor().min,
            Vec2::new(metrics.px(LABEL_W), rect.height()),
        ),
        &heading,
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    row.add_space(metrics.px(LABEL_W));
    let images = tr.t("bg-tab-images");
    let videos = tr.t("bg-tab-videos");
    let animated = tr.t("bg-tab-animated");
    // Ticket 09 adds the key. The drawings write the label here.
    let generated = if tr.lang() == "en" {
        "Generated"
    } else {
        "Gerados"
    };
    let labels = [
        images.as_str(),
        videos.as_str(),
        animated.as_str(),
        generated,
    ];
    let _ = patmos_kit::segmented(
        &mut row,
        metrics,
        "fundos-design-kind",
        Segmented {
            labels: &labels,
            selected: panel.tab,
            enabled: true,
            width: kind_w,
        },
    );
    row.add_space(metrics.space(GAP));
    if panel.tab == 2 {
        row.add_space(metrics.px(playlist_w));
    } else {
        let _ = Button::new(panel.playlist)
            .size(Size::Sm)
            .width(Width::Fixed(playlist_w))
            .icon(Icon::CaretDown)
            .purpose(Purpose::Plain)
            .show(&mut row, metrics, "fundos-design-playlist");
    }
    if matches!(panel.mode, Mode::Expanded) {
        // Expand sits at the right of the first line.
        let expand = Rect::from_min_size(
            Pos2::new(
                rect.right() - metrics.px(size::CONTROL_SM),
                rect.top() + (rect.height() - metrics.px(size::CONTROL_SM)) * 0.5,
            ),
            Vec2::splat(metrics.px(size::CONTROL_SM)),
        );
        let mut slot = at(ui, expand, "fundos-design-expand");
        let _ = IconButton::new(Icon::ArrowsIn, &tr.t("bg-heading"))
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .show(&mut slot, metrics, "fundos-design-collapse");
    }
}

fn header_tail(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    panel: &Panel<'_>,
    search_w: f32,
    expanded_second: bool,
) {
    let gap = metrics.space(GAP);
    let sm = metrics.px(size::CONTROL_SM);
    let mut right = rect.right();
    if !expanded_second {
        right -= sm;
        let expand = Rect::from_min_size(
            Pos2::new(right, rect.center().y - sm * 0.5),
            Vec2::splat(sm),
        );
        let mut slot = at(ui, expand, "fundos-design-expand-dock");
        let _ = IconButton::new(Icon::ArrowsOut, &tr.t("bg-heading"))
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .show(&mut slot, metrics, "fundos-design-expand");
        right -= gap;
    }
    let new_w = metrics.px(NEW_W);
    right -= new_w;
    let new_rect = Rect::from_min_size(
        Pos2::new(right, rect.center().y - metrics.px(size::CONTROL_SM) * 0.5),
        Vec2::new(new_w, metrics.px(size::CONTROL_SM)),
    );
    let mut slot = at(ui, new_rect, "fundos-design-new");
    let _ = Button::new(&tr.t("bg-new-look"))
        .size(Size::Sm)
        .width(Width::Fixed(NEW_W))
        .icon(Icon::Plus)
        .purpose(Purpose::Plain)
        .show(&mut slot, metrics, "fundos-design-new-btn");
    right -= gap;
    if !expanded_second && !matches!(panel.mode, Mode::Expanded) {
        let rows_w = metrics.px(ROWS_W);
        right -= rows_w;
        let rows_rect = Rect::from_min_size(
            Pos2::new(right, rect.center().y - metrics.px(size::CONTROL_SM) * 0.5),
            Vec2::new(rows_w, metrics.px(size::CONTROL_SM)),
        );
        let mut slot = at(ui, rows_rect, "fundos-design-rows");
        let label = rows_label(tr, requested_rows(panel.mode));
        let _ = Button::new(&label)
            .size(Size::Sm)
            .width(Width::Fixed(ROWS_W))
            .icon(Icon::CaretDown)
            .purpose(Purpose::Plain)
            .show(&mut slot, metrics, "fundos-design-rows-btn");
        right -= gap;
    } else if expanded_second {
        // Rows slot stays empty (Still).
        right -= metrics.px(ROWS_W) + gap;
    }
    let colour_w = metrics.px(COLOUR_W);
    right -= colour_w;
    let colour_rect = Rect::from_min_size(
        Pos2::new(right, rect.center().y - metrics.px(size::CONTROL_SM) * 0.5),
        Vec2::new(colour_w, metrics.px(size::CONTROL_SM)),
    );
    let mut slot = at(ui, colour_rect, "fundos-design-colour");
    let colour = if tr.lang() == "en" { "Colour" } else { "Cor" };
    let _ = Button::new(colour)
        .size(Size::Sm)
        .width(Width::Fixed(COLOUR_W))
        .purpose(Purpose::Plain)
        .on(panel.colour_on)
        .show(&mut slot, metrics, "fundos-design-colour-btn");
    right -= gap;
    let search = metrics.px(search_w);
    right -= search;
    let search_rect = Rect::from_min_size(
        Pos2::new(right, rect.top()),
        Vec2::new(search, rect.height()),
    );
    let mut text = panel.search.to_owned();
    let hint = if tr.lang() == "en" {
        "Search"
    } else {
        "Buscar"
    };
    let mut child = at(ui, search_rect, "fundos-design-search");
    let _ = patmos_kit::edit_in(
        &mut child,
        metrics,
        search_rect,
        TextInput {
            text: &mut text,
            hint,
            enabled: true,
            on: !panel.search.is_empty(),
            width: search_w,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
}

fn requested_rows(mode: Mode) -> usize {
    match mode {
        Mode::Docked { rows } => rows,
        _ => 1,
    }
}

fn rows_label(tr: &Tr, rows: usize) -> String {
    if tr.lang() == "en" {
        if rows == 1 {
            "1 row".to_owned()
        } else {
            format!("{rows} rows")
        }
    } else if rows == 1 {
        "1 linha".to_owned()
    } else {
        format!("{rows} linhas")
    }
}

fn draw_arrows(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, panel: &Panel<'_>) {
    let sm = metrics.px(size::CONTROL_SM);
    let up = Rect::from_min_size(rect.min, Vec2::splat(sm));
    let down = Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - sm), Vec2::splat(sm));
    let at_start = panel.first_row == 0;
    let mut up_ui = at(ui, up, "fundos-design-up");
    let _ = IconButton::new(Icon::ArrowUp, &tr.t("bg-heading"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(!at_start)
        .show(&mut up_ui, metrics, "fundos-design-up-btn");
    let mut down_ui = at(ui, down, "fundos-design-down");
    let _ = IconButton::new(Icon::ArrowDown, &tr.t("bg-heading"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut down_ui, metrics, "fundos-design-down-btn");
}

fn draw_grid(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    panel: &Panel<'_>,
    pic_h: f32,
) {
    if let Some(message) = panel.empty {
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), metrics.px(size::CONTROL))),
            message,
            metrics.font(TextRole::Small),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        return;
    }
    let gap = metrics.space(GAP);
    let caption = metrics.px(CAPTION_H);
    let tile_w = pic_h * 16.0 / 9.0;
    let stride_x = tile_w + gap;
    let stride_y = pic_h + caption + gap;
    let cols = (((rect.width() + gap) / stride_x).floor() as usize).max(1);
    let rows = match panel.mode {
        Mode::Docked { .. } => {
            // shown rows already baked into the rect; fill what the rect holds
            (((rect.height() + gap) / stride_y).floor() as usize).max(1)
        }
        Mode::Expanded => (((rect.height() + gap) / stride_y).floor() as usize).max(1),
        Mode::Page => 0,
    };
    let start = panel.first_row * cols;
    let clip = ui.painter().with_clip_rect(rect);
    if panel.tab == 2 {
        for (index, look) in panel.looks.iter().enumerate() {
            if index < start {
                continue;
            }
            let vis = index - start;
            if vis >= cols * rows {
                break;
            }
            let col = vis % cols;
            let row = vis / cols;
            let picture = Rect::from_min_size(
                Pos2::new(
                    rect.left() + col as f32 * stride_x,
                    rect.top() + row as f32 * stride_y,
                ),
                Vec2::new(tile_w, pic_h),
            );
            fundo::paint_picture(ui, picture, metrics, &look.picture);
            let (width, colour) = if look.live {
                (LIVE_STROKE, ui.theme().emphasis)
            } else {
                (1.0, ui.theme().border.subtle)
            };
            clip.rect_stroke(
                picture,
                metrics.radius(patmos_kit::radius::SM),
                Stroke::new(width, colour),
                StrokeKind::Inside,
            );
            let name = Rect::from_min_size(
                Pos2::new(picture.left(), picture.bottom()),
                Vec2::new(tile_w, caption),
            );
            let fitted =
                patmos_kit::ellipsize(ui, &look.name, metrics.font(TextRole::Small), tile_w);
            clip.text(
                name.left_center(),
                Align2::LEFT_CENTER,
                fitted,
                metrics.font(TextRole::Small),
                if look.live {
                    ui.theme().emphasis
                } else {
                    ui.theme().text.soft
                },
            );
        }
        return;
    }
    for (index, tile) in panel.tiles.iter().enumerate() {
        if index < start {
            continue;
        }
        let vis = index - start;
        if vis >= cols * rows {
            break;
        }
        let col = vis % cols;
        let row = vis / cols;
        let picture = Rect::from_min_size(
            Pos2::new(
                rect.left() + col as f32 * stride_x,
                rect.top() + row as f32 * stride_y,
            ),
            Vec2::new(tile_w, pic_h),
        );
        paint_swatch(ui, picture, Swatch::Pending, metrics);
        paint_still(
            ui,
            picture,
            metrics.radius(patmos_kit::radius::SM),
            tile.fill,
            tile.bottom,
        );
        ui.painter().rect_stroke(
            picture,
            metrics.radius(patmos_kit::radius::SM),
            Stroke::new(1.0, ui.theme().border.control),
            StrokeKind::Inside,
        );
        let (width, colour) = if tile.on_air {
            (LIVE_STROKE, ui.theme().emphasis)
        } else {
            (1.0, ui.theme().border.subtle)
        };
        clip.rect_stroke(
            picture,
            metrics.radius(patmos_kit::radius::SM),
            Stroke::new(width, colour),
            StrokeKind::Inside,
        );
        if tile.video {
            let pill = metrics.px(monitors::PILL_H);
            let inset = metrics.space(space::XS);
            let chip = Rect::from_min_size(
                picture.min + Vec2::splat(inset),
                Vec2::new(pill * 1.2, pill),
            );
            ui.painter().rect_filled(
                chip,
                metrics.radius(patmos_kit::radius::SM),
                ui.theme().surface.scrim,
            );
            patmos_kit::play_mark(
                ui.painter(),
                chip.center(),
                metrics.px(TextRole::Small.size()) * 0.8,
                ui.theme().text.primary,
            );
        }
        let name = Rect::from_min_size(
            Pos2::new(picture.left(), picture.bottom()),
            Vec2::new(tile_w, caption),
        );
        let fitted = patmos_kit::ellipsize(ui, tile.name, metrics.font(TextRole::Small), tile_w);
        clip.text(
            name.left_center(),
            Align2::LEFT_CENTER,
            fitted,
            metrics.font(TextRole::Small),
            if tile.on_air {
                ui.theme().emphasis
            } else {
                ui.theme().text.soft
            },
        );
    }
    let _ = tr;
}

fn paint_still(ui: &egui::Ui, rect: Rect, corner: u8, top: Color32, bottom: Color32) {
    ui.painter().rect_filled(rect, corner, top);
    if top == bottom {
        return;
    }
    let inset = f32::from(corner);
    let inner = rect.shrink(inset);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(inner.left_top(), top);
    mesh.colored_vertex(inner.right_top(), top);
    mesh.colored_vertex(inner.right_bottom(), bottom);
    mesh.colored_vertex(inner.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn draw_bar(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, panel: &Panel<'_>) {
    match panel.kind {
        VariantKind::Position => {
            let theme = ui.theme();
            let track =
                Rect::from_center_size(rect.center(), Vec2::new(rect.width(), metrics.px(TRACK_H)));
            ui.painter().rect_filled(
                track,
                metrics.radius(patmos_kit::radius::SM),
                theme.border.control,
            );
            let thumb_w = (rect.width() * 0.28).max(metrics.px(THUMB_MIN));
            let travel = (rect.width() - thumb_w).max(0.0);
            let t = if panel.first_row == 0 { 0.0 } else { 0.35 };
            let thumb = Rect::from_min_size(
                Pos2::new(rect.left() + travel * t, rect.top()),
                Vec2::new(thumb_w, rect.height()),
            );
            ui.painter().rect_filled(
                thumb,
                metrics.radius(patmos_kit::radius::SM),
                theme.accent.base,
            );
        }
        VariantKind::Size => {
            // The kit slider is CONTROL tall; the bar is BAR_H. Paint a slim track so the
            // strip height stays the same as fundos-a. Ticket 04 can swap in the kit slider.
            let theme = ui.theme();
            let track =
                Rect::from_center_size(rect.center(), Vec2::new(rect.width(), metrics.px(TRACK_H)));
            ui.painter().rect_filled(
                track,
                metrics.radius(patmos_kit::radius::SM),
                theme.border.control,
            );
            let filled = Rect::from_min_max(
                track.left_top(),
                Pos2::new(
                    track.left() + track.width() * panel.size.clamp(0.0, 1.0),
                    track.bottom(),
                ),
            );
            ui.painter().rect_filled(
                filled,
                metrics.radius(patmos_kit::radius::SM),
                theme.accent.base,
            );
            let thumb = Pos2::new(filled.right(), track.center().y);
            ui.painter()
                .circle_filled(thumb, metrics.px(THUMB_R), theme.accent.base);
            let _ = tr;
        }
    }
}

fn at(ui: &mut egui::Ui, rect: Rect, salt: &str) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    child
}

/// Window metrics at this design frame.
pub(crate) fn metrics_of(window: Rect) -> Metrics {
    window_metrics(window.size(), SizeChoice::Auto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Pos2, Rect, Vec2};

    fn window(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    #[test]
    fn the_strip_is_1028_wide_at_1280() {
        let metrics = Metrics::new(1.0);
        let laid = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 1 },
            metrics,
            PIC_H,
        );
        assert!(
            (laid.fundos.width() - 1028.0).abs() < 0.5,
            "{}",
            laid.fundos.width()
        );
        assert!((laid.fundos.right() - 1280.0).abs() < 0.5);
    }

    #[test]
    fn two_rows_fit_at_1280_and_four_do_not() {
        let metrics = Metrics::new(1.0);
        let two = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 2 },
            metrics,
            PIC_H,
        );
        assert_eq!(two.shown_rows, 2);
        let four = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 4 },
            metrics,
            PIC_H,
        );
        assert_eq!(four.shown_rows, 2);
        let four_big = regions(
            window(1920.0, 1080.0),
            Mode::Docked { rows: 4 },
            metrics,
            PIC_H,
        );
        assert_eq!(four_big.shown_rows, 4);
    }

    #[test]
    fn programa_keeps_its_place_when_the_strip_grows() {
        let metrics = Metrics::new(1.0);
        let one = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 1 },
            metrics,
            PIC_H,
        );
        let two = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 2 },
            metrics,
            PIC_H,
        );
        assert_eq!(one.live_monitor, two.live_monitor);
    }

    #[test]
    fn measured_heights_at_the_two_frames() {
        let metrics = Metrics::new(1.0);
        let one = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 1 },
            metrics,
            PIC_H,
        );
        let two = regions(
            window(1280.0, 680.0),
            Mode::Docked { rows: 2 },
            metrics,
            PIC_H,
        );
        let four = regions(
            window(1920.0, 1080.0),
            Mode::Docked { rows: 4 },
            metrics,
            PIC_H,
        );
        assert!(
            (one.fundos.height() - 202.0).abs() < 0.5,
            "{}",
            one.fundos.height()
        );
        assert!(
            (two.fundos.height() - 330.0).abs() < 0.5,
            "{}",
            two.fundos.height()
        );
        assert!(
            (four.fundos.height() - 586.0).abs() < 0.5,
            "{}",
            four.fundos.height()
        );
        assert!(
            (two.live_rows.height() - 48.0).abs() < 0.5,
            "{}",
            two.live_rows.height()
        );
        assert!(four.live_rows.height() + 0.5 >= LIVE_ROWS_MIN);
        assert!(one.centre.height() + 0.5 >= CENTRE_MIN);
        assert!(two.centre.height() + 0.5 >= CENTRE_MIN);
        assert!(four.centre.height() + 0.5 >= CENTRE_MIN);
        assert_eq!(one.live_monitor, two.live_monitor);
        let page = regions(window(1280.0, 680.0), Mode::Page, metrics, PIC_H);
        assert_eq!(page.fundos.height(), 0.0);
        assert!((page.monitors.height() - (680.0 - 36.0 - 32.0)).abs() < 0.5);
    }
}
