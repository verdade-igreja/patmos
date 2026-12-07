//! A media row opened in the centre: a video with its controls, an image, or a deck's slides.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never names the application
//! type. The rules a deck grid follows ([`grid`], [`zoom_step`], [`card_rects`], [`flow`]) are
//! pure functions, so they are tested without a window.
//!
//! A video shows its large thumbnail, or the playing frame when it is live (the frame returns
//! the stage rectangle, and the caller paints the output in it). The bottom of the viewer is a
//! control bar that stays there: a player for a video, Publicar and Remover for an image,
//! Publicar and Parar for an announcement, and previous, next and the auto controls for a deck.

use crate::i18n::Tr;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use patmos_kit::{self, Metrics};
use patmos_kit::{ThemeExt, TooltipExt};

use super::purpose::{Purpose, PurposeExt};
use super::run_order::{Kind, Swatch, kind_icon, paint_swatch};
use super::transport;
use super::{CHIP_H, RUN_KIND_W};

const CARD_LABEL_H: f32 = 26.0;
const CARD_LABEL_INSET: f32 = 10.0;
/// How opaque the card dragged by the pointer is drawn.
const DECK_GHOST_OPACITY: f32 = 0.7;
const REMOVE_STROKE: f32 = 1.4;
/// The live or previewed outline on a single image, as wide as on a deck card.
const STAGE_OUTLINE: f32 = 2.0;

const RUN_ICON_BUTTON: f32 = 22.0;
const SETUP_ICON_W: f32 = 30.0;
/// One row of the control bar at the bottom of the viewer, at scale 1.
const CONTROL_BAR_H: f32 = 48.0;
/// The encaixe choices and Publicar / Despublicar, at scale 1. Fixed, so the bar does not grow
/// with the language or with how many files are selected.
const ENCAIXE_ROW_H: f32 = 40.0;
const PUBLISH_BUTTON_W: f32 = 120.0;
/// The "vídeo pronto" plate. Its size does not follow the words.
const READY_W: f32 = 148.0;
const READY_H: f32 = 28.0;

/// Card width of the deck grid, at scale 1, with the smallest and the largest zoom and one step.
pub(crate) const ZOOM_MIN: u32 = 120;
pub(crate) const ZOOM_MAX: u32 = 560;
pub(crate) const ZOOM_STEP: u32 = 40;

/// One slide of a deck.
#[derive(Clone, Copy)]
pub(crate) struct Card<'a> {
    pub swatch: Swatch<'a>,
    /// This slide is on the output.
    pub live: bool,
    /// This slide is the one in the preview.
    pub previewed: bool,
    /// Selected in the current list. Colour only; the tile keeps its size.
    pub selected: bool,
    pub encaixe: patmos_core::Encaixe,
    /// Stored pixel size. Nothing is treated as 16:9 for the tile.
    pub pixels: Option<[u32; 2]>,
}

pub(crate) struct DeckIn<'a> {
    pub id: i64,
    pub cards: &'a [Card<'a>],
    /// Seconds per image, in milliseconds. Nothing: no automatic timing.
    pub interval_ms: Option<u32>,
    pub looping: bool,
    /// Seconds-per-image presets, each with its label.
    pub presets: &'a [(u32, String)],
    /// Card width at scale 1.
    pub zoom: u32,
    /// The slide the stage shows: the previewed one, else the live one, else the first.
    pub open: usize,
}

pub(crate) enum Content<'a> {
    Video {
        controls: transport::State,
        thumb: Option<Swatch<'a>>,
        encaixe: patmos_core::Encaixe,
        pixels: [u32; 2],
        /// The video is live and has a frame: the stage is left for the caller to paint.
        frame: bool,
    },
    Image {
        picture: Option<Swatch<'a>>,
        encaixe: patmos_core::Encaixe,
        pixels: [u32; 2],
        /// The image is on the output.
        live: bool,
        /// The image is on the preview monitor.
        previewed: bool,
    },
    /// A run-order announcement. `air` is the on-air key while it is published.
    Announcement {
        id: i64,
        text: &'a str,
        air: Option<u64>,
    },
    Deck(DeckIn<'a>),
}

pub(crate) struct State<'a> {
    pub name: &'a str,
    pub content: Content<'a>,
    /// Output width divided by output height. 16:9 when the output size is missing.
    pub output_aspect: f32,
    /// Output pixels. `[1920, 1080]` when the output size is missing.
    pub frame_px: [u32; 2],
    /// The open file's encaixe. Nothing when the selection mixes modes or there is no file.
    pub encaixe: Option<patmos_core::Encaixe>,
    pub can_publish: bool,
    pub can_unpublish: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Video(transport::Intent),
    /// The new card width of the deck grid.
    Zoom(u32),
    RenameDeck(i64),
    /// A double click on the title. A deck's button stays [`Intent::RenameDeck`].
    Rename,
    SetInterval {
        id: i64,
        interval_ms: Option<u32>,
    },
    PromptInterval(i64),
    ToggleLoop(i64),
    /// A click on a slide, or the second click of a double click.
    Slide {
        index: usize,
        double: bool,
    },
    Remove {
        id: i64,
        index: usize,
    },
    Reorder {
        id: i64,
        from: usize,
        to: usize,
    },
    /// "Publicar" on an announcement row opened in the centre.
    PublishAnnouncement(i64),
    /// "No ar" takes the published announcement off.
    StopAnnouncement(u64),
    /// "Despublicar" takes the open picture off the output.
    ClearLive,
    /// "Publicar" sends the open picture to the output.
    Publish,
    /// A click that changes which deck slides are selected. The set is not saved.
    Pick {
        index: usize,
        gesture: patmos_core::Gesture<usize>,
    },
    /// Write this encaixe onto every file in the selection.
    SetEncaixe(patmos_core::Encaixe),
    /// Files dropped on an open deck. They are appended; a video is not.
    DropOnDeck {
        id: i64,
        paths: Vec<std::path::PathBuf>,
    },
}

pub(super) struct Out {
    pub intents: Vec<Intent>,
    /// Where the live video's frame goes, when [`Content::Video::frame`] asked for it.
    pub frame: Option<Rect>,
    /// What the headless tests aim at.
    pub places: Places,
}

impl Default for Places {
    fn default() -> Self {
        let none = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
        Self {
            title: none,
            name: none,
            stage: none,
            controls: none,
            grid: none,
            zoom_out: none,
            zoom_in: none,
            rename: none,
            options: Vec::new(),
            cards: Vec::new(),
            removes: Vec::new(),
            prev: none,
            next: none,
            drop_slot: none,
        }
    }
}

impl Out {
    pub(super) fn empty() -> Self {
        Self {
            intents: Vec::new(),
            frame: None,
            places: Places::default(),
        }
    }
}

/// Rectangles of the viewer. Parts that are not drawn are empty.
#[derive(Clone, Debug)]
pub(super) struct Places {
    pub title: Rect,
    /// The title text, to the left of a deck's rename button, count and zoom.
    pub name: Rect,
    pub stage: Rect,
    pub controls: Rect,
    pub grid: Rect,
    pub zoom_out: Rect,
    pub zoom_in: Rect,
    pub rename: Rect,
    pub options: Vec<Rect>,
    pub cards: Vec<Rect>,
    pub removes: Vec<Rect>,
    /// Previous and next on a deck's control bar.
    pub prev: Rect,
    pub next: Rect,
    /// The card a dropped file would append. Empty when the centre is not a deck.
    pub drop_slot: Rect,
}

// Rules ------------------------------------------------------------------------------------

/// The next zoom, clamped to the range and kept on the step.
pub(crate) fn zoom_step(zoom: u32, up: bool) -> u32 {
    let zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    if up {
        (zoom + ZOOM_STEP).min(ZOOM_MAX)
    } else {
        zoom.saturating_sub(ZOOM_STEP).max(ZOOM_MIN)
    }
}

/// The zoom as the percentage the title shows: the card width at scale 1 over two.
pub(crate) fn zoom_percent(zoom: u32) -> u32 {
    zoom / 2
}

/// Columns that fit `width` with cards of at least `card` and `gap` between them, and the width
/// the cards then get so the row is full. At least one column.
#[allow(dead_code)]
pub(crate) fn grid(width: f32, card: f32, gap: f32) -> (usize, f32) {
    let card = card.max(1.0);
    let columns = (((width + gap) / (card + gap)).floor() as usize).max(1);
    let each = ((width - gap * (columns as f32 - 1.0)) / columns as f32).max(1.0);
    (columns, each)
}

/// Card rectangles in order, from `origin`, and the height they take together.
#[allow(dead_code)]
pub(crate) fn card_rects(
    origin: Pos2,
    columns: usize,
    card: Vec2,
    gap: f32,
    count: usize,
) -> (Vec<Rect>, f32) {
    let columns = columns.max(1);
    let rects = (0..count)
        .map(|index| {
            let x = origin.x + (index % columns) as f32 * (card.x + gap);
            let y = origin.y + (index / columns) as f32 * (card.y + gap);
            Rect::from_min_size(Pos2::new(x, y), card)
        })
        .collect();
    let rows = count.div_ceil(columns);
    let height = if rows == 0 {
        0.0
    } else {
        rows as f32 * card.y + (rows as f32 - 1.0) * gap
    };
    (rects, height)
}

/// Tiles of their own sizes, left to right, top-aligned on each row.
fn wrap_tiles(origin: Pos2, width: f32, sizes: &[(f32, f32)], gap: f32) -> (Vec<Rect>, f32) {
    let mut rects = Vec::with_capacity(sizes.len());
    let mut x = origin.x;
    let mut y = origin.y;
    let mut line_h = 0.0f32;
    let mut bottom = origin.y;
    for (tile_w, tile_h) in sizes {
        if x > origin.x && x + tile_w > origin.x + width + 0.5 {
            x = origin.x;
            y += line_h + gap;
            line_h = 0.0;
        }
        rects.push(Rect::from_min_size(
            Pos2::new(x, y),
            Vec2::new(*tile_w, *tile_h),
        ));
        x += tile_w + gap;
        line_h = line_h.max(*tile_h);
        bottom = y + line_h;
    }
    (rects, (bottom - origin.y).max(0.0))
}

/// Items of the given widths placed left to right, wrapping to a new line when one does not fit.
/// Returns the rectangles and the height of all the lines.
pub(crate) fn flow(
    origin: Pos2,
    width: f32,
    widths: &[f32],
    height: f32,
    gap: f32,
) -> (Vec<Rect>, f32) {
    let mut rects = Vec::with_capacity(widths.len());
    let mut x = 0.0;
    let mut line = 0usize;
    for item in widths {
        if x > 0.0 && x + item > width + 0.5 {
            x = 0.0;
            line += 1;
        }
        let y = origin.y + line as f32 * (height + gap);
        rects.push(Rect::from_min_size(
            Pos2::new(origin.x + x, y),
            Vec2::new(*item, height),
        ));
        x += item + gap;
    }
    let total = if widths.is_empty() {
        0.0
    } else {
        (line as f32 + 1.0) * height + line as f32 * gap
    };
    (rects, total)
}

/// The largest 16:9 rectangle that fits in `area`, centred.
#[allow(dead_code)]
pub(crate) fn fit_16_9(area: Rect) -> Rect {
    fit_aspect(area, 16.0 / 9.0)
}

/// The largest rectangle of `aspect` (width / height) that fits in `area`, centred.
pub(crate) fn fit_aspect(area: Rect, aspect: f32) -> Rect {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        16.0 / 9.0
    };
    let (w, h) = (area.width().max(0.0), area.height().max(0.0));
    let (fw, fh) = if w <= h * aspect {
        (w, w / aspect)
    } else {
        (h * aspect, h)
    };
    Rect::from_center_size(area.center(), Vec2::new(fw, fh))
}

// Drawing ----------------------------------------------------------------------------------

fn at(ui: &mut egui::Ui, rect: Rect, salt: &str) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    child
}

fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.theme().text.primary)
        .size()
        .x
}

fn button_width(ui: &egui::Ui, text: &str) -> f32 {
    text_width(
        ui,
        text,
        patmos_kit::regular(patmos_kit::TextRole::Body.size()),
    ) + patmos_kit::space::MD * 2.0
        + 2.0
}

fn chip_width(ui: &egui::Ui, text: &str) -> f32 {
    text_width(
        ui,
        text,
        patmos_kit::regular(patmos_kit::TextRole::Small.size()),
    ) + patmos_kit::space::MD * 2.0
        + 2.0
}

/// The picture in `rect` the way [`patmos_core::place`] puts it in `frame_px`.
fn paint_encaixe(
    ui: &egui::Ui,
    rect: Rect,
    swatch: &Swatch<'_>,
    encaixe: patmos_core::Encaixe,
    pixels: [u32; 2],
    frame_px: [u32; 2],
) {
    let Swatch::Image(texture) = swatch else {
        return;
    };
    ui.painter().rect_filled(rect, 0, Color32::BLACK);
    crate::output::paint_placed(ui.painter(), rect, frame_px, pixels, encaixe, texture, 1.0);
}

/// A picture of the swatch, fitted in `rect`: an image keeps its shape on black.
fn paint_picture(ui: &egui::Ui, rect: Rect, swatch: &Swatch<'_>, metrics: Metrics) {
    match swatch {
        Swatch::Image(texture) => {
            let radius = egui::CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
            ui.painter().rect_filled(rect, radius, Color32::BLACK);
            let size = texture.resolution_vec2();
            let inner = if size.x > 0.0 && size.y > 0.0 {
                let scale = (rect.width() / size.x).min(rect.height() / size.y);
                Rect::from_center_size(rect.center(), size * scale)
            } else {
                rect
            };
            ui.painter().image(
                texture.id(),
                inner,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, ui.theme().border.control),
                StrokeKind::Inside,
            );
        }
        other => paint_swatch(ui, rect, *other, metrics),
    }
}

/// "Vídeo pronto" on a thumbnail. A fixed plate, so it does not read as a play button.
fn paint_ready(ui: &egui::Ui, stage: Rect, metrics: Metrics, tr: &Tr) {
    let plate = Rect::from_center_size(
        stage.center(),
        Vec2::new(metrics.px(READY_W), metrics.px(READY_H)),
    );
    let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
    ui.painter()
        .rect_filled(plate, radius, ui.theme().surface.caption_plate);
    patmos_kit::paint_text(
        ui,
        plate,
        &tr.t("viewer-video-ready"),
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
        ui.theme().text.primary,
        Align2::CENTER_CENTER,
    );
}

/// The control bar, stuck to the bottom of `area`.
fn bar_rect(area: Rect, height: f32) -> Rect {
    let height = height.min(area.height()).max(0.0);
    Rect::from_min_max(
        Pos2::new(area.left(), area.bottom() - height),
        area.right_bottom(),
    )
}

/// Paints the next card slot while a file hovers the open deck, and reports a drop on the
/// deck. The hit stays `rect` (the viewer). A drop elsewhere is left in the input.
pub(super) fn take_deck_drop(
    ui: &mut egui::Ui,
    rect: Rect,
    slot: Rect,
    clip: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: i64,
) -> Option<Intent> {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    let pos = ui.input(|input| input.pointer.latest_pos());
    let over = pos.is_some_and(|pos| rect.contains(pos));
    if ui.input(|input| !input.raw.hovered_files.is_empty()) {
        let label = over.then(|| tr.t("drop-deck"));
        super::drop_paint::paint(ui, slot.intersect(clip), metrics, over, label.as_deref());
    }
    if !over {
        return None;
    }
    let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
    if files.is_empty() {
        return None;
    }
    Some(Intent::DropOnDeck {
        id: deck,
        paths: files.iter().map(|file| file.path().to_path_buf()).collect(),
    })
}

fn paint_bar(ui: &egui::Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 0, ui.theme().surface.panel);
    ui.painter().hline(
        rect.x_range(),
        rect.top(),
        Stroke::new(1.0, ui.theme().border.subtle),
    );
}

pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::empty();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut child = at(ui, rect, "viewer");
    let _ = child.allocate_rect(rect, Sense::hover());
    child.painter().rect_filled(rect, 0, ui.theme().surface.bg);
    let pad = metrics.px(patmos_kit::space::MD);
    let gap = metrics.px(patmos_kit::space::SM);
    let bar_h = match &state.content {
        Content::Video { .. } => {
            transport::height(&child, metrics, tr, (rect.width() - pad * 2.0).max(0.0))
                + metrics.space(patmos_kit::space::SM) * 2.0
                + metrics.px(ENCAIXE_ROW_H)
        }
        Content::Deck(deck) => {
            deck_bar_height(&child, metrics, tr, deck, rect.width()) + metrics.px(ENCAIXE_ROW_H)
        }
        Content::Image { .. } => metrics.px(ENCAIXE_ROW_H),
        Content::Announcement { .. } => metrics.px(CONTROL_BAR_H),
    };
    let bar = bar_rect(rect, bar_h);
    out.places.controls = bar;
    paint_bar(&child, bar);
    let above = Rect::from_min_max(rect.min, Pos2::new(rect.right(), bar.top()));
    let inner = above.shrink(pad);
    let title_h = metrics.px(patmos_kit::TITLE_H);
    let title = Rect::from_min_size(inner.min, Vec2::new(inner.width(), title_h));
    out.places.title = title;
    let below = Rect::from_min_max(Pos2::new(inner.left(), title.bottom() + gap), inner.max);

    let kind = match &state.content {
        Content::Video { .. } => Kind::Video,
        Content::Image { .. } => Kind::Image,
        Content::Announcement { .. } => Kind::Announcement,
        Content::Deck(_) => Kind::Deck,
    };
    let right = match &state.content {
        Content::Deck(deck) => deck_title(&mut child, title, metrics, tr, deck, &mut out),
        _ => title.right(),
    };
    let name = paint_title(&child, title, right, metrics, kind, state.name);
    out.places.name = name;
    let hit = child
        .interact(name, child.scope_id().with("viewer-title"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if hit.double_clicked() {
        out.intents.push(Intent::Rename);
    }

    match &state.content {
        Content::Video {
            controls,
            thumb,
            encaixe,
            pixels,
            frame,
        } => {
            let stage = fit_aspect(below, state.output_aspect);
            out.places.stage = stage;
            if *frame {
                out.frame = Some(stage);
            } else {
                match thumb {
                    Some(swatch) => {
                        paint_encaixe(&child, stage, swatch, *encaixe, *pixels, state.frame_px)
                    }
                    None => paint_swatch(&child, stage, Swatch::Pending, metrics),
                }
                if matches!(thumb, Some(Swatch::Image(_))) {
                    paint_ready(&child, stage, metrics, tr);
                }
            }
            let (transport_bar, _) = split_encaixe(bar, metrics);
            let inset = metrics.space(patmos_kit::space::SM);
            let shown = transport::show(
                &mut child,
                transport_bar.shrink(inset),
                metrics,
                tr,
                controls,
            );
            out.intents
                .extend(shown.intents.into_iter().map(Intent::Video));
            encaixe_row(&mut child, bar, metrics, tr, state, &mut out);
        }
        Content::Image {
            picture,
            encaixe,
            pixels,
            live,
            previewed,
        } => {
            let stage = fit_aspect(below, state.output_aspect);
            out.places.stage = stage;
            match picture {
                Some(swatch) => {
                    paint_encaixe(&child, stage, swatch, *encaixe, *pixels, state.frame_px)
                }
                None => paint_swatch(&child, stage, Swatch::Pending, metrics),
            }
            // Like a deck card: live is the strong outline, previewed the light one.
            if *live || *previewed {
                let colour = if *live && !*previewed {
                    child.theme().accent.base
                } else {
                    child.theme().accent.light
                };
                child.painter().rect_stroke(
                    stage,
                    0,
                    Stroke::new(metrics.px(STAGE_OUTLINE), colour),
                    StrokeKind::Inside,
                );
            }
            // The stage is the one target: click for one effect, double click for the other.
            let hit = child
                .interact(stage, child.scope_id().with("image-stage"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if hit.double_clicked() {
                out.intents.push(Intent::Slide {
                    index: 0,
                    double: true,
                });
            } else if hit.clicked() {
                out.intents.push(Intent::Slide {
                    index: 0,
                    double: false,
                });
            }
            encaixe_row(&mut child, bar, metrics, tr, state, &mut out);
        }
        Content::Announcement { id, text, air } => {
            let stage = fit_aspect(below, state.output_aspect);
            out.places.stage = stage;
            child
                .painter()
                .rect_filled(stage, 0, child.theme().surface.bg);
            patmos_kit::paint_text(
                &child,
                stage,
                text,
                metrics.font(patmos_kit::TextRole::Title),
                child.theme().text.primary,
                Align2::CENTER_CENTER,
            );
            announce_bar(&mut child, bar, metrics, tr, *id, *air, &mut out);
        }
        Content::Deck(deck) => {
            deck_bar(&mut child, bar, metrics, tr, deck, &mut out);
            encaixe_row(&mut child, bar, metrics, tr, state, &mut out);
            let band_h = below.height() * 0.45;
            let band = Rect::from_min_size(below.min, Vec2::new(below.width(), band_h));
            let stage = fit_aspect(band, state.output_aspect);
            out.places.stage = stage;
            if let Some(card) = deck.cards.get(deck.open) {
                paint_encaixe(
                    &child,
                    stage,
                    &card.swatch,
                    card.encaixe,
                    card.pixels.unwrap_or([0, 0]),
                    state.frame_px,
                );
            }
            let grid = Rect::from_min_max(Pos2::new(below.left(), band.bottom()), below.max);
            out.places.grid = grid;
            deck_grid(&mut child, grid, metrics, tr, deck, state.encaixe, &mut out);
        }
    }
    if !enabled {
        out.intents.clear();
    }
    out
}

fn paint_title(
    ui: &egui::Ui,
    title: Rect,
    right: f32,
    metrics: Metrics,
    kind: Kind,
    name: &str,
) -> Rect {
    let icon_w = metrics.px(RUN_KIND_W);
    let icon = Rect::from_min_size(title.min, Vec2::new(icon_w, title.height()));
    kind_icon(ui.painter(), icon, kind, ui.theme().text.soft, metrics);
    let gap = metrics.px(patmos_kit::space::SM);
    let text = Rect::from_min_max(
        Pos2::new(icon.right() + gap, title.top()),
        Pos2::new((right - gap).max(icon.right() + gap), title.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        text,
        name,
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Title.size())),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    text
}

/// The deck's title area: rename, the count, and the zoom. Returns where the name must stop.
fn deck_title(
    ui: &mut egui::Ui,
    title: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    out: &mut Out,
) -> f32 {
    let gap = metrics.px(patmos_kit::space::SM);
    let height = metrics.px(patmos_kit::size::CONTROL);
    let y = title.center().y - height / 2.0;
    let icon_w = metrics.px(SETUP_ICON_W);
    let rename_label = tr.t("deck-rename");
    let rename_w = metrics.px(button_width(ui, &rename_label));
    let count = deck.cards.len().to_string();
    let count_w = metrics.px(text_width(
        ui,
        &count,
        patmos_kit::regular(patmos_kit::TextRole::Body.size()),
    ) + 8.0);
    let percent = format!("{}%", zoom_percent(deck.zoom));
    let percent_w = metrics.px(text_width(
        ui,
        "100%",
        patmos_kit::regular(patmos_kit::TextRole::Body.size()),
    ) + 8.0);
    let mut x = title.right();
    let mut take = |width: f32| {
        x -= width;
        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height));
        x -= gap;
        rect
    };
    let zoom_in = take(icon_w);
    let percent_rect = take(percent_w);
    let zoom_out = take(icon_w);
    let count_rect = take(count_w);
    let rename = take(rename_w);
    out.places.zoom_in = zoom_in;
    out.places.zoom_out = zoom_out;
    out.places.rename = rename;

    let zoom = deck.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    let press = |ui: &mut egui::Ui, rect: Rect, salt: &str, label: &str, enabled: bool| {
        let mut child = at(ui, rect, salt);
        patmos_kit::Button::new(label)
            .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
            .enabled(enabled)
            .show(&mut child, metrics, salt)
            .intent
            .is_some()
    };
    if press(ui, rename, "deck-rename", &rename_label, true) {
        out.intents.push(Intent::RenameDeck(deck.id));
    }
    patmos_kit::paint_text(
        ui,
        count_rect,
        &count,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        ui.theme().text.muted,
        Align2::RIGHT_CENTER,
    );
    if press(ui, zoom_out, "deck-zoom-out", "−", zoom > ZOOM_MIN) {
        out.intents.push(Intent::Zoom(zoom_step(zoom, false)));
    }
    patmos_kit::paint_text(
        ui,
        percent_rect,
        &percent,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        ui.theme().text.soft,
        Align2::CENTER_CENTER,
    );
    if press(ui, zoom_in, "deck-zoom-in", "+", zoom < ZOOM_MAX) {
        out.intents.push(Intent::Zoom(zoom_step(zoom, true)));
    }
    rename.left()
}

/// The control row and, under it, the encaixe row.
fn split_encaixe(bar: Rect, metrics: Metrics) -> (Rect, Rect) {
    let row = metrics.px(ENCAIXE_ROW_H);
    let encaixe = Rect::from_min_max(
        Pos2::new(bar.left(), (bar.bottom() - row).max(bar.top())),
        bar.max,
    );
    let rest = Rect::from_min_max(bar.min, Pos2::new(bar.right(), encaixe.top()));
    (rest, encaixe)
}

/// Preencher, Ajustar, Esticar, Original, then Publicar and Despublicar. The row is the same
/// width for a video, an image and a deck.
fn encaixe_row(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let (_, row) = split_encaixe(bar, metrics);
    let gap = metrics.px(patmos_kit::space::SM);
    let pad = metrics.px(patmos_kit::space::SM);
    let height = metrics.px(patmos_kit::size::CONTROL);
    let y = row.center().y - height * 0.5;
    let button_w = metrics.px(PUBLISH_BUTTON_W);
    let unpublish = Rect::from_min_size(
        Pos2::new(row.right() - pad - button_w, y),
        Vec2::new(button_w, height),
    );
    let publish = Rect::from_min_size(
        Pos2::new(unpublish.left() - gap - button_w, y),
        Vec2::new(button_w, height),
    );
    let choice_w = (publish.left() - gap - (row.left() + pad)).max(0.0);
    let fill = tr.t("encaixe-fill");
    let fit = tr.t("encaixe-fit");
    let stretch = tr.t("encaixe-stretch");
    let original = tr.t("encaixe-original");
    let labels: [&str; 4] = [&fill, &fit, &stretch, &original];
    let modes = [
        patmos_core::Encaixe::Fill,
        patmos_core::Encaixe::Fit,
        patmos_core::Encaixe::Stretch,
        patmos_core::Encaixe::Original,
    ];
    let selected = state
        .encaixe
        .and_then(|mode| modes.iter().position(|stored| *stored == mode));
    let mut choice = at(
        ui,
        Rect::from_min_size(Pos2::new(row.left() + pad, y), Vec2::new(choice_w, height)),
        "encaixe",
    );
    let picked = patmos_kit::choice_grid(
        &mut choice,
        metrics,
        "encaixe",
        patmos_kit::ChoiceGrid {
            labels: &labels,
            selected,
            columns: 4,
            enabled: true,
            width: choice_w / metrics.scale,
        },
    );
    if let Some(patmos_kit::ChoiceIntent::Choose(index)) = picked.intent
        && let Some(mode) = modes.get(index)
    {
        out.intents.push(Intent::SetEncaixe(*mode));
    }
    let press = |ui: &mut egui::Ui,
                 rect: Rect,
                 label: &str,
                 purpose: Purpose,
                 enabled: bool,
                 salt: &str| {
        let mut child = at(ui, rect, salt);
        patmos_kit::Button::new(label)
            .purpose(purpose)
            .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
            .enabled(enabled)
            .show(&mut child, metrics, salt)
            .intent
            .is_some()
    };
    if press(
        ui,
        publish,
        &tr.t("run-announce-publish"),
        Purpose::Plain,
        state.can_publish,
        "viewer-publish",
    ) {
        out.intents.push(Intent::Publish);
    }
    if press(
        ui,
        unpublish,
        &tr.t("viewer-image-remove"),
        Purpose::Delete,
        state.can_unpublish,
        "viewer-unpublish",
    ) {
        out.intents.push(Intent::ClearLive);
    }
}

fn announce_bar(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    tr: &Tr,
    id: i64,
    air: Option<u64>,
    out: &mut Out,
) {
    let (label, purpose) = match air {
        Some(_) => (tr.t("run-announce-on"), Purpose::Save),
        None => (tr.t("run-announce-publish"), Purpose::Plain),
    };
    let height = metrics.px(patmos_kit::size::CONTROL);
    let width =
        metrics.px(button_width(ui, &label).max(button_width(ui, &tr.t("run-announce-on"))));
    let rect = Rect::from_min_size(
        Pos2::new(
            bar.left() + metrics.px(patmos_kit::space::SM),
            bar.center().y - height * 0.5,
        ),
        Vec2::new(width, height),
    );
    let mut child = at(ui, rect, "announce-air");
    let pressed = patmos_kit::Button::new(&label)
        .purpose(purpose)
        .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
        .show(&mut child, metrics, "announce-air");
    if pressed.intent.is_some() {
        out.intents.push(match air {
            Some(key) => Intent::StopAnnouncement(key),
            None => Intent::PublishAnnouncement(id),
        });
    }
}

fn deck_option_widths(ui: &egui::Ui, metrics: Metrics, tr: &Tr, deck: &DeckIn<'_>) -> Vec<f32> {
    let caption = tr.t("deck-time-per-image");
    let off = tr.t("deck-interval-off");
    let other = tr.t("deck-interval-other");
    let repeat = tr.t("deck-loop");
    let mut labels = vec![off];
    labels.extend(deck.presets.iter().map(|(_, label)| label.clone()));
    labels.push(other);
    labels.push(repeat.clone());
    let caption_w = metrics.px(text_width(
        ui,
        &caption,
        patmos_kit::regular(patmos_kit::TextRole::Body.size()),
    ) + 6.0);
    let mut widths = vec![caption_w];
    widths.extend(
        labels
            .iter()
            .take(labels.len() - 1)
            .map(|label| metrics.px(chip_width(ui, label))),
    );
    widths.push(metrics.px(button_width(ui, &repeat) + patmos_kit::MARK_W));
    widths
}

fn deck_bar_height(ui: &egui::Ui, metrics: Metrics, tr: &Tr, deck: &DeckIn<'_>, width: f32) -> f32 {
    let pad = metrics.px(patmos_kit::space::SM);
    let gap = metrics.px(patmos_kit::space::SM);
    let side = metrics.px(patmos_kit::size::CONTROL);
    let left = side * 2.0 + gap * 3.0;
    let rest = (width - pad * 2.0 - left).max(0.0);
    let widths = deck_option_widths(ui, metrics, tr, deck);
    let line = metrics.px(CHIP_H).max(side);
    let (_, options_h) = flow(Pos2::ZERO, rest, &widths, line, gap);
    (options_h + pad * 2.0).max(metrics.px(CONTROL_BAR_H))
}

/// Previous, next, and the auto controls, in the bar stuck to the bottom.
fn deck_bar(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    out: &mut Out,
) {
    let pad = metrics.space(patmos_kit::space::SM);
    let gap = metrics.px(patmos_kit::space::SM);
    let side = metrics.px(patmos_kit::size::CONTROL);
    let y = bar.top() + pad;
    let prev = Rect::from_min_size(Pos2::new(bar.left() + pad, y), Vec2::splat(side));
    let next = Rect::from_min_size(Pos2::new(prev.right() + gap, y), Vec2::splat(side));
    out.places.prev = prev;
    out.places.next = next;
    let current = deck
        .cards
        .iter()
        .position(|card| card.live)
        .or_else(|| deck.cards.iter().position(|card| card.previewed));
    let prev_index = current.and_then(|index| index.checked_sub(1));
    let next_index = current
        .map(|index| index + 1)
        .filter(|index| *index < deck.cards.len())
        .or_else(|| {
            current
                .is_none()
                .then_some(0)
                .filter(|_| !deck.cards.is_empty())
        });
    let mut step = |ui: &mut egui::Ui,
                    rect: Rect,
                    salt: &str,
                    icon: patmos_kit::Icon,
                    tip: &str,
                    index: Option<usize>| {
        let mut child = at(ui, rect, salt);
        let pressed = patmos_kit::IconButton::new(icon, tip)
            .size(patmos_kit::Size::Md)
            .enabled(index.is_some())
            .show(&mut child, metrics, salt);
        if pressed.intent.is_some()
            && let Some(index) = index
        {
            out.intents.push(Intent::Slide {
                index,
                double: false,
            });
        }
    };
    step(
        ui,
        prev,
        "deck-prev",
        patmos_kit::Icon::CaretLeft,
        &tr.t("song-thumb-prev"),
        prev_index,
    );
    step(
        ui,
        next,
        "deck-next",
        patmos_kit::Icon::CaretRight,
        &tr.t("song-thumb-next"),
        next_index,
    );

    let line_h = metrics.px(CHIP_H);
    let toggle_h = metrics.px(patmos_kit::size::CONTROL);
    // Time per image: a caption, one chip per preset, "Outro…", and the repeat switch.
    let caption = tr.t("deck-time-per-image");
    let off = tr.t("deck-interval-off");
    let other = tr.t("deck-interval-other");
    let repeat = tr.t("deck-loop");
    let mut labels: Vec<(&str, bool)> = vec![(off.as_str(), deck.interval_ms.is_none())];
    for (ms, label) in deck.presets {
        labels.push((label.as_str(), deck.interval_ms == Some(*ms)));
    }
    let custom = deck
        .interval_ms
        .is_some_and(|ms| !deck.presets.iter().any(|(preset, _)| *preset == ms));
    labels.push((other.as_str(), custom));
    let caption_w = metrics.px(text_width(
        ui,
        &caption,
        patmos_kit::regular(patmos_kit::TextRole::Body.size()),
    ) + 6.0);
    let mut widths = vec![caption_w];
    widths.extend(
        labels
            .iter()
            .map(|(label, _)| metrics.px(chip_width(ui, label))),
    );
    widths.push(metrics.px(button_width(ui, &repeat) + patmos_kit::MARK_W));
    let heights_match = line_h.max(toggle_h);
    let origin = Pos2::new(next.right() + gap, y);
    let rest = (bar.right() - pad - origin.x).max(0.0);
    let (rects, _) = flow(origin, rest, &widths, heights_match, gap);
    out.places.options = rects.clone();
    patmos_kit::paint_text(
        ui,
        rects[0],
        &caption,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        ui.theme().text.soft,
        Align2::LEFT_CENTER,
    );
    for (index, (label, on)) in labels.iter().enumerate() {
        let rect = rects[index + 1];
        let chip_rect =
            Rect::from_center_size(rect.center(), Vec2::new(rect.width(), metrics.px(CHIP_H)));
        let mut child = at(ui, chip_rect, "deck-chip");
        let salt = format!("deck-interval-{index}");
        let pressed = patmos_kit::Button::new(label)
            .size(patmos_kit::Size::Sm)
            .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
            .on(*on)
            .show(&mut child, metrics, &salt);
        if pressed.intent.is_some() {
            let last = index + 1 == labels.len();
            out.intents.push(if last {
                Intent::PromptInterval(deck.id)
            } else if index == 0 {
                Intent::SetInterval {
                    id: deck.id,
                    interval_ms: None,
                }
            } else {
                Intent::SetInterval {
                    id: deck.id,
                    interval_ms: deck.presets.get(index - 1).map(|(ms, _)| *ms),
                }
            });
        }
    }
    let toggle_rect = *rects.last().unwrap_or(&rects[0]);
    let mut child = at(ui, toggle_rect, "deck-loop");
    let pressed = patmos_kit::Button::new(&repeat)
        .width(patmos_kit::Width::Fixed(
            toggle_rect.width() / metrics.scale,
        ))
        .on(deck.looping)
        .show(&mut child, metrics, "deck-loop");
    if pressed.intent.is_some() {
        out.intents.push(Intent::ToggleLoop(deck.id));
    }
}

fn encaixe_menu(
    _ui: &mut egui::Ui,
    response: &egui::Response,
    metrics: Metrics,
    tr: &Tr,
    mode: Option<patmos_core::Encaixe>,
    intents: &mut Vec<Intent>,
) {
    let publish = tr.t("run-announce-publish");
    let unpublish = tr.t("viewer-image-remove");
    let fill = tr.t("encaixe-fill");
    let fit = tr.t("encaixe-fit");
    let stretch = tr.t("encaixe-stretch");
    let original = tr.t("encaixe-original");
    let modes = [
        (fill.as_str(), patmos_core::Encaixe::Fill),
        (fit.as_str(), patmos_core::Encaixe::Fit),
        (stretch.as_str(), patmos_core::Encaixe::Stretch),
        (original.as_str(), patmos_core::Encaixe::Original),
    ];
    let mut picked = Vec::new();
    patmos_kit::Menu::new(180.0).show(
        egui::Popup::context_menu(response),
        metrics,
        &response.theme(),
        |body| {
            if body.item(&publish).show().intent.is_some() {
                picked.push(Intent::Publish);
                body.close();
            }
            if body.item(&unpublish).show().intent.is_some() {
                picked.push(Intent::ClearLive);
                body.close();
            }
            for (index, (label, value)) in modes.iter().enumerate() {
                if body
                    .item(label)
                    .separator(index == 0)
                    .check(Some(mode == Some(*value)))
                    .show()
                    .intent
                    .is_some()
                {
                    picked.push(Intent::SetEncaixe(*value));
                    body.close();
                }
            }
        },
    );
    intents.extend(picked);
}

fn deck_grid(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    mode: Option<patmos_core::Encaixe>,
    out: &mut Out,
) {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let gap = metrics.px(patmos_kit::space::SM);
    let zoom = deck.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("deck-grid", deck.id))
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(area);
    let remove_tip = tr.t("deck-remove-image");
    let drag_key = child.scope_id().with(("deck-drag", deck.id));
    let mut released: Option<(usize, Pos2)> = None;
    let mut rects_seen: Vec<Rect> = Vec::new();
    let mut removes: Vec<Rect> = Vec::new();
    let mut intents: Vec<Intent> = Vec::new();
    let mut drop_slot = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
    egui::ScrollArea::vertical()
        .id_salt(("deck-scroll", deck.id))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let width = ui.available_width();
            let picture_w = metrics.px(zoom as f32);
            let row_h = picture_w * 9.0 / 16.0;
            let max_w = row_h * 2.0;
            let label_h = metrics.px(CARD_LABEL_H);
            let sizes: Vec<(f32, f32)> = deck
                .cards
                .iter()
                .map(|card| {
                    let (tile_w, tile_h) = patmos_core::thumbnail_size(row_h, card.pixels, max_w);
                    (tile_w, tile_h + label_h)
                })
                .collect();
            let origin = ui.cursor().min;
            let (next_w, next_h) = patmos_core::thumbnail_size(row_h, None, max_w);
            let mut with_landing = sizes.clone();
            with_landing.push((next_w, next_h + label_h));
            let (landing, _) = wrap_tiles(origin, width, &with_landing, gap);
            drop_slot = landing
                .last()
                .copied()
                .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, Vec2::ZERO));
            let (rects, height) = wrap_tiles(origin, width, &sizes, gap);
            let _ = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            let dragging: Option<usize> = ui.data(|data| data.get_temp(drag_key));
            let pointer = ui.input(|input| input.pointer.latest_pos());
            let can_remove = deck.cards.len() > 1;
            let mut drop_target = None;
            if dragging.is_some()
                && let Some(pos) = pointer
            {
                drop_target = rects.iter().position(|rect| rect.contains(pos));
            }
            let mut now_dragging = None;
            for (index, (rect, data)) in rects.iter().zip(deck.cards).enumerate() {
                if !ui.is_rect_visible(*rect) {
                    continue;
                }
                let response = ui
                    .interact(
                        *rect,
                        ui.scope_id().with(("deck-card", index)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(if dragging.is_some() {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::PointingHand
                    });
                paint_card(
                    ui,
                    metrics,
                    *rect,
                    index,
                    data,
                    dragging == Some(index),
                    drop_target == Some(index) && dragging != Some(index),
                );
                let remove = Rect::from_min_size(
                    Pos2::new(
                        rect.right()
                            - metrics.px(RUN_ICON_BUTTON)
                            - metrics.px(patmos_kit::space::SM),
                        rect.top() + metrics.px(patmos_kit::space::SM),
                    ),
                    Vec2::splat(metrics.px(RUN_ICON_BUTTON)),
                );
                let remove_response = if can_remove {
                    let hit = ui
                        .interact(
                            remove,
                            ui.scope_id().with(("deck-remove", index)),
                            Sense::click(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .tooltip(&remove_tip);
                    paint_remove(ui, remove, metrics, hit.hovered());
                    removes.push(remove);
                    Some(hit)
                } else {
                    None
                };
                rects_seen.push(*rect);
                if response.drag_started() {
                    now_dragging = Some(index);
                }
                if response.drag_stopped() {
                    released = Some((index, pointer.unwrap_or(rect.center())));
                }
                if remove_response.as_ref().is_some_and(|hit| hit.clicked()) {
                    intents.push(Intent::Remove { id: deck.id, index });
                } else if response.secondary_clicked() {
                    intents.push(Intent::Pick {
                        index,
                        gesture: patmos_core::Gesture::Right(index),
                    });
                } else if response.double_clicked() {
                    intents.push(Intent::Slide {
                        index,
                        double: true,
                    });
                } else if response.clicked() {
                    let mods = response.ctx.input(|input| input.modifiers);
                    if mods.command {
                        intents.push(Intent::Pick {
                            index,
                            gesture: patmos_core::Gesture::Toggle(index),
                        });
                    } else if mods.shift {
                        intents.push(Intent::Pick {
                            index,
                            gesture: patmos_core::Gesture::Range(index),
                        });
                    } else {
                        intents.push(Intent::Slide {
                            index,
                            double: false,
                        });
                    }
                }
                encaixe_menu(ui, &response, metrics, tr, mode, &mut intents);
            }
            if let (Some(index), Some(pos)) = (dragging, pointer)
                && let (Some(from), Some(data)) = (rects.get(index), deck.cards.get(index))
            {
                paint_card_ghost(ui, metrics, *from, pos, index, data);
            }
            if let Some(index) = now_dragging {
                ui.data_mut(|data| data.insert_temp(drag_key, index));
            }
            if released.is_some() {
                ui.data_mut(|data| data.remove_temp::<usize>(drag_key));
            }
        });
    if let Some((from, pos)) = released
        && let Some(to) = rects_seen.iter().position(|rect| rect.contains(pos))
        && from != to
    {
        intents.push(Intent::Reorder {
            id: deck.id,
            from,
            to,
        });
    }
    out.intents.extend(intents);
    out.places.cards = rects_seen;
    out.places.removes = removes;
    out.places.drop_slot = drop_slot;
}

/// The card being dragged, drawn translucent on the top layer under the pointer.
fn paint_card_ghost(
    ui: &mut egui::Ui,
    metrics: Metrics,
    from: Rect,
    pointer: Pos2,
    index: usize,
    card: &Card<'_>,
) {
    let rect = Rect::from_center_size(pointer, from.size());
    let layer = egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("deck-ghost"));
    let screen = ui.ctx().content_rect();
    let mut ghost = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(rect));
    ghost.set_clip_rect(screen);
    ghost.set_opacity(DECK_GHOST_OPACITY);
    paint_card(&ghost, metrics, rect, index, card, false, false);
    ui.ctx().request_repaint();
}

fn paint_card(
    ui: &egui::Ui,
    metrics: Metrics,
    rect: Rect,
    index: usize,
    card: &Card<'_>,
    dragged: bool,
    target: bool,
) {
    let radius = egui::CornerRadius::same(metrics.radius(patmos_kit::radius::LG));
    let (fill, border, width) = if card.live {
        (
            ui.theme().accent.bg,
            if card.previewed {
                ui.theme().accent.light
            } else {
                ui.theme().accent.base
            },
            2.0,
        )
    } else if card.selected {
        (ui.theme().accent.bg, ui.theme().accent.light, 1.0)
    } else if card.previewed {
        (ui.theme().surface.card, ui.theme().accent.light, 2.0)
    } else {
        (ui.theme().surface.card, ui.theme().border.subtle, 1.0)
    };
    let fill = if dragged {
        ui.theme().surface.hover
    } else {
        fill
    };
    ui.painter().rect_filled(rect, radius, fill);
    let pad = metrics.px(patmos_kit::space::XS);
    let thumb_w = rect.width() - pad * 2.0;
    let thumb = Rect::from_min_size(
        rect.min + Vec2::splat(pad),
        Vec2::new(thumb_w, thumb_w * 9.0 / 16.0),
    );
    paint_picture(ui, thumb, &card.swatch, metrics);
    let label = Rect::from_min_max(
        Pos2::new(rect.left() + metrics.px(CARD_LABEL_INSET), thumb.bottom()),
        Pos2::new(rect.right() - pad, rect.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        label,
        &(index + 1).to_string(),
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let stroke = if target {
        Stroke::new(metrics.px(patmos_kit::space::XXS), ui.theme().accent.base)
    } else {
        Stroke::new(metrics.px(width), border)
    };
    ui.painter()
        .rect_stroke(rect, radius, stroke, StrokeKind::Inside);
}

/// A small × on the card's top right, always shown.
fn paint_remove(ui: &egui::Ui, rect: Rect, metrics: Metrics, hovered: bool) {
    let fill = if hovered {
        ui.theme().tones.danger.hover
    } else {
        ui.theme().surface.scrim_strong
    };
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2.0, fill);
    let r = rect.width() * 0.2;
    let stroke = Stroke::new(
        metrics.px(REMOVE_STROKE).max(1.0),
        ui.theme().tones.danger.text,
    );
    let c = rect.center();
    ui.painter()
        .line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
    ui.painter()
        .line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(300.0, 48.0), Vec2::new(w, h))
    }

    #[test]
    fn zoom_steps_stay_in_range_and_read_as_a_percentage() {
        assert_eq!(zoom_step(200, true), 240);
        assert_eq!(zoom_step(200, false), 160);
        assert_eq!(zoom_step(ZOOM_MIN, false), ZOOM_MIN);
        assert_eq!(zoom_step(ZOOM_MAX, true), ZOOM_MAX);
        // A saved value outside the range comes back to it.
        assert_eq!(zoom_step(40, true), ZOOM_MIN + ZOOM_STEP);
        assert_eq!(zoom_step(2000, false), ZOOM_MAX - ZOOM_STEP);
        assert_eq!(zoom_percent(200), 100);
        assert_eq!(zoom_percent(ZOOM_MIN), 60);
        assert_eq!(zoom_percent(ZOOM_MAX), 280);
    }

    #[test]
    fn the_grid_has_as_many_columns_as_fit_at_two_widths_and_zooms() {
        let gap = 6.0;
        // The narrowest centre, and a wide one.
        for (width, zoom, columns) in [
            (700.0, 200.0, 3),
            (700.0, 120.0, 5),
            (700.0, 560.0, 1),
            (1100.0, 200.0, 5),
            (1100.0, 560.0, 1),
            (1100.0, 120.0, 8),
        ] {
            let (got, each) = grid(width, zoom, gap);
            assert_eq!(got, columns, "{width} wide at {zoom}");
            assert!(
                each >= zoom - 0.5 || got == 1,
                "cards never shrink below the zoom"
            );
            let used = each * got as f32 + gap * (got as f32 - 1.0);
            assert!(
                (used - width).abs() < 0.5,
                "the row is full: {used} of {width}"
            );
        }
        // A zoom wider than the centre still shows one column, as wide as the centre.
        let (one, each) = grid(300.0, 560.0, gap);
        assert_eq!((one, each), (1, 300.0));
    }

    #[test]
    fn cards_fill_rows_left_to_right_and_the_height_is_that_of_the_rows() {
        let card = Vec2::new(100.0, 70.0);
        let (rects, height) = card_rects(Pos2::new(10.0, 20.0), 3, card, 6.0, 7);
        assert_eq!(rects.len(), 7);
        assert_eq!(rects[0].min, Pos2::new(10.0, 20.0));
        assert_eq!(rects[2].min, Pos2::new(222.0, 20.0));
        assert_eq!(rects[3].min, Pos2::new(10.0, 96.0));
        assert_eq!(rects[6].min, Pos2::new(10.0, 172.0));
        assert_eq!(height, 3.0 * 70.0 + 2.0 * 6.0);
        assert_eq!(card_rects(Pos2::ZERO, 3, card, 6.0, 0).1, 0.0);
    }

    #[test]
    fn a_flow_wraps_when_an_item_does_not_fit() {
        let (rects, height) = flow(Pos2::new(0.0, 0.0), 100.0, &[40.0, 40.0, 40.0], 20.0, 5.0);
        assert_eq!(rects[0].min, Pos2::new(0.0, 0.0));
        assert_eq!(rects[1].min, Pos2::new(45.0, 0.0));
        assert_eq!(rects[2].min, Pos2::new(0.0, 25.0));
        assert_eq!(height, 45.0);
        assert_eq!(flow(Pos2::ZERO, 100.0, &[], 20.0, 5.0).1, 0.0);
    }

    #[test]
    fn the_stage_is_the_largest_sixteen_by_nine_that_fits() {
        let wide = fit_16_9(rect(800.0, 300.0));
        assert!((wide.height() - 300.0).abs() < 0.01);
        assert!((wide.width() / wide.height() - 16.0 / 9.0).abs() < 0.01);
        let tall = fit_16_9(rect(320.0, 600.0));
        assert!((tall.width() - 320.0).abs() < 0.01);
        assert!(rect(320.0, 600.0).contains_rect(tall));
        assert_eq!(wide.center(), rect(800.0, 300.0).center());
    }

    // Headless drawing ------------------------------------------------------------------

    fn card(swatch: Swatch<'static>, live: bool, previewed: bool) -> Card<'static> {
        Card {
            swatch,
            live,
            previewed,
            selected: false,
            encaixe: patmos_core::Encaixe::Fit,
            pixels: None,
        }
    }

    fn swatches() -> Vec<Card<'static>> {
        vec![
            card(Swatch::Pending, false, false),
            card(Swatch::Film, true, false),
            card(Swatch::Pending, false, true),
            card(Swatch::Film, false, false),
        ]
    }

    fn media_state<'a>(name: &'a str, content: Content<'a>) -> State<'a> {
        State {
            name,
            content,
            output_aspect: 16.0 / 9.0,
            frame_px: [1920, 1080],
            encaixe: Some(patmos_core::Encaixe::Fit),
            can_publish: true,
            can_unpublish: false,
        }
    }

    fn presets() -> Vec<(u32, String)> {
        vec![
            (5_000, "5 s".to_owned()),
            (8_000, "8 s".to_owned()),
            (10_000, "10 s".to_owned()),
            (15_000, "15 s".to_owned()),
        ]
    }

    fn drive(
        width: f32,
        lang: &str,
        state: &State<'_>,
        aim: impl Fn(&Places) -> Option<Pos2>,
    ) -> Out {
        drive_clicks(width, lang, state, 1, aim)
    }

    fn drive_clicks(
        width: f32,
        lang: &str,
        state: &State<'_>,
        clicks: usize,
        aim: impl Fn(&Places) -> Option<Pos2>,
    ) -> Out {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let area = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(width, 620.0));
        let tr = Tr::new(lang);
        let paint = |ui: &mut egui::Ui| show(ui, area, Metrics::new(1.0), true, &tr, state);
        let frame = |events: Vec<egui::Event>| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(paint(ui)),
            )
            .drop_without_applying_deltas();
            out.expect("viewer")
        };
        let _ = frame(Vec::new());
        let first = frame(Vec::new());
        let Some(pos) = aim(&first.places) else {
            return first;
        };
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = frame(vec![egui::Event::PointerMoved(pos)]);
        let mut last = None;
        for _ in 0..clicks {
            let _ = frame(vec![click(true)]);
            last = Some(frame(vec![click(false)]));
        }
        last.expect("a click")
    }

    fn deck<'a>(cards: &'a [Card<'a>], presets: &'a [(u32, String)], zoom: u32) -> State<'a> {
        media_state(
            "Palavra de domingo",
            Content::Deck(DeckIn {
                id: 7,
                cards,
                interval_ms: Some(8_000),
                looping: false,
                presets,
                zoom,
                open: 0,
            }),
        )
    }

    #[test]
    fn the_deck_grid_follows_the_width_and_the_zoom() {
        let cards = swatches();
        let presets = presets();
        for lang in ["pt-BR", "en"] {
            let narrow = drive(724.0, lang, &deck(&cards, &presets, 200), |_| None);
            let wide = drive(1100.0, lang, &deck(&cards, &presets, 200), |_| None);
            assert_eq!(narrow.places.cards.len(), 4);
            let row = |places: &Places| {
                places
                    .cards
                    .iter()
                    .take_while(|card| card.top() == places.cards[0].top())
                    .count()
            };
            assert_eq!(row(&narrow.places), 3, "{lang}: three at 724 and zoom 200");
            assert_eq!(row(&wide.places), 4, "{lang}: all four fit at 1100");
            let big = drive(724.0, lang, &deck(&cards, &presets, 400), |_| None);
            assert_eq!(row(&big.places), 1, "{lang}: one column at 400");
            // Every control sits inside the viewer, in both languages.
            let viewer = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
            for rect in narrow.places.options.iter().chain([
                &narrow.places.zoom_in,
                &narrow.places.zoom_out,
                &narrow.places.rename,
            ]) {
                assert!(
                    viewer.contains_rect(*rect),
                    "{lang}: {rect:?} leaves {viewer:?}"
                );
            }
            assert!(narrow.places.grid.bottom() <= narrow.places.controls.top() + 0.5);
            assert!(
                narrow.places.options.last().expect("options").bottom()
                    <= narrow.places.controls.bottom() + 0.5
            );
        }
    }

    #[test]
    fn zoom_buttons_change_by_a_step_and_stop_at_the_ends() {
        let cards = swatches();
        let presets = presets();
        let more = drive(724.0, "pt-BR", &deck(&cards, &presets, 200), |p| {
            Some(p.zoom_in.center())
        });
        assert_eq!(more.intents, vec![Intent::Zoom(240)]);
        let less = drive(724.0, "pt-BR", &deck(&cards, &presets, 200), |p| {
            Some(p.zoom_out.center())
        });
        assert_eq!(less.intents, vec![Intent::Zoom(160)]);
        let top = drive(724.0, "pt-BR", &deck(&cards, &presets, ZOOM_MAX), |p| {
            Some(p.zoom_in.center())
        });
        assert!(top.intents.is_empty(), "{:?}", top.intents);
        let bottom = drive(724.0, "pt-BR", &deck(&cards, &presets, ZOOM_MIN), |p| {
            Some(p.zoom_out.center())
        });
        assert!(bottom.intents.is_empty(), "{:?}", bottom.intents);
    }

    #[test]
    fn a_click_double_click_remove_and_the_title_controls_are_the_decks_actions() {
        let cards = swatches();
        let presets = presets();
        let state = deck(&cards, &presets, 200);
        let single = drive(724.0, "pt-BR", &state, |p| Some(p.cards[1].center()));
        assert_eq!(
            single.intents,
            vec![Intent::Slide {
                index: 1,
                double: false
            }]
        );
        let remove = drive(724.0, "pt-BR", &state, |p| Some(p.removes[2].center()));
        assert_eq!(remove.intents, vec![Intent::Remove { id: 7, index: 2 }]);
        let rename = drive(724.0, "pt-BR", &state, |p| Some(p.rename.center()));
        assert_eq!(rename.intents, vec![Intent::RenameDeck(7)]);
        let title = drive_clicks(724.0, "pt-BR", &state, 2, |p| Some(p.name.center()));
        assert_eq!(title.intents, vec![Intent::Rename]);
        // Time per image: "Desligado" is the first chip, then the presets, then "Outro…".
        let off = drive(724.0, "pt-BR", &state, |p| Some(p.options[1].center()));
        assert_eq!(
            off.intents,
            vec![Intent::SetInterval {
                id: 7,
                interval_ms: None
            }]
        );
        let ten = drive(724.0, "pt-BR", &state, |p| Some(p.options[4].center()));
        assert_eq!(
            ten.intents,
            vec![Intent::SetInterval {
                id: 7,
                interval_ms: Some(10_000)
            }]
        );
        let other = drive(724.0, "pt-BR", &state, |p| {
            Some(p.options[p.options.len() - 2].center())
        });
        assert_eq!(other.intents, vec![Intent::PromptInterval(7)]);
        let repeat = drive(724.0, "pt-BR", &state, |p| {
            Some(p.options.last().expect("repeat").center())
        });
        assert_eq!(repeat.intents, vec![Intent::ToggleLoop(7)]);
    }

    #[test]
    fn the_last_image_of_a_deck_has_no_remove_button() {
        let cards = vec![card(Swatch::Pending, false, false)];
        let presets = presets();
        let out = drive(724.0, "pt-BR", &deck(&cards, &presets, 200), |_| None);
        assert!(out.places.removes.is_empty());
    }

    #[test]
    fn a_video_has_a_stage_with_its_controls_below_and_the_live_frame_goes_to_the_stage() {
        let controls = transport::State {
            target: Some(transport::Target {
                item: patmos_library::ItemId(3),
                live: true,
                paused: false,
                ready: true,
                position_ms: 2_000,
                duration_ms: 10_000,
                end: patmos_library::VideoEnd::Loop,
                volume: 60,
            }),
            busy: super::super::shell::Busy::None,
            recording: false,
        };
        let state = |frame| {
            media_state(
                "Culto.mp4",
                Content::Video {
                    controls,
                    thumb: Some(Swatch::Film),
                    encaixe: patmos_core::Encaixe::Fit,
                    pixels: [0, 0],
                    frame,
                },
            )
        };
        let parked = drive(724.0, "pt-BR", &state(false), |_| None);
        assert!(parked.frame.is_none());
        let live = drive(724.0, "pt-BR", &state(true), |_| None);
        assert_eq!(live.frame, Some(live.places.stage));
        let stage = live.places.stage;
        assert!((stage.width() / stage.height() - 16.0 / 9.0).abs() < 0.02);
        assert!(stage.bottom() <= live.places.controls.top());
        // Pause, from the one button.
        let pause = drive(724.0, "pt-BR", &state(true), |p| {
            Some(p.controls.left_top() + Vec2::new(20.0, 16.0))
        });
        assert_eq!(
            pause.intents,
            vec![Intent::Video(transport::Intent::PlayPause)]
        );
    }

    #[test]
    fn an_image_is_shown_above_its_control_bar() {
        let state = media_state(
            "aviso.png",
            Content::Image {
                picture: None,
                encaixe: patmos_core::Encaixe::Fit,
                pixels: [0, 0],
                live: false,
                previewed: false,
            },
        );
        let out = drive(724.0, "pt-BR", &state, |p| Some(p.stage.center()));
        assert_eq!(
            out.intents,
            vec![Intent::Slide {
                index: 0,
                double: false
            }]
        );
        let twice = drive_clicks(724.0, "pt-BR", &state, 2, |p| Some(p.stage.center()));
        assert_eq!(
            twice.intents,
            vec![Intent::Slide {
                index: 0,
                double: true
            }]
        );
        assert!(out.frame.is_none());
        let viewer = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        assert!(viewer.contains_rect(out.places.stage));
        assert_eq!(out.places.controls.bottom(), viewer.bottom());
        assert!(out.places.controls.height() > 0.0);
        assert!(out.places.stage.bottom() <= out.places.controls.top());
    }

    #[test]
    fn a_file_dropped_on_the_deck_is_reported_and_one_outside_it_is_left() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let area = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        let dropped = |pos: Pos2, files: bool| {
            let mut intent = None;
            let mut full = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events: vec![egui::Event::PointerMoved(pos)],
                    dropped_files: if files {
                        vec![super::super::test_dropped_file("/a/slide.png")]
                    } else {
                        Vec::new()
                    },
                    ..Default::default()
                },
                |ui| {
                    intent = take_deck_drop(
                        ui,
                        area,
                        Rect::from_min_size(Pos2::ZERO, Vec2::ZERO),
                        area,
                        Metrics::new(1.0),
                        &tr,
                        7,
                    );
                },
            );
            full.textures_delta.clear();
            intent
        };
        match dropped(area.center(), true) {
            Some(Intent::DropOnDeck { id, paths }) => {
                assert_eq!(id, 7);
                assert_eq!(paths, vec![std::path::PathBuf::from("/a/slide.png")]);
            }
            other => panic!("expected a deck drop, got {other:?}"),
        }
        assert!(dropped(Pos2::new(20.0, 20.0), true).is_none());
    }

    #[test]
    fn the_preview_matches_the_output_and_a_thumbnail_keeps_its_picture() {
        let aspect = 4.0 / 3.0;
        let frame = [1600, 1200];
        let mut image = media_state(
            "aviso.png",
            Content::Image {
                picture: None,
                encaixe: patmos_core::Encaixe::Fit,
                pixels: [900, 1600],
                live: false,
                previewed: false,
            },
        );
        image.output_aspect = aspect;
        image.frame_px = frame;
        let image_out = drive(724.0, "pt-BR", &image, |_| None);
        let stage = image_out.places.stage;
        assert!((stage.width() / stage.height() - aspect).abs() < 0.02);

        let mut video = media_state(
            "Culto.mp4",
            Content::Video {
                controls: transport::State {
                    target: None,
                    busy: super::super::shell::Busy::None,
                    recording: false,
                },
                thumb: None,
                encaixe: patmos_core::Encaixe::Fit,
                pixels: [0, 0],
                frame: false,
            },
        );
        video.output_aspect = aspect;
        video.frame_px = frame;
        let video_out = drive(724.0, "pt-BR", &video, |_| None);
        let stage = video_out.places.stage;
        assert!((stage.width() / stage.height() - aspect).abs() < 0.02);

        let mut announcement = media_state(
            "Aviso",
            Content::Announcement {
                id: 1,
                text: "Bem-vindos",
                air: None,
            },
        );
        announcement.output_aspect = aspect;
        announcement.frame_px = frame;
        let announced = drive(724.0, "pt-BR", &announcement, |_| None);
        let stage = announced.places.stage;
        assert!((stage.width() / stage.height() - aspect).abs() < 0.02);

        let mut portrait = card(Swatch::Pending, false, false);
        portrait.pixels = Some([900, 1600]);
        let mut wide = card(Swatch::Pending, false, false);
        wide.pixels = Some([300, 100]);
        let cards = vec![portrait, wide];
        let presets = presets();
        let mut deck_state = deck(&cards, &presets, 200);
        deck_state.output_aspect = aspect;
        deck_state.frame_px = frame;
        let deck_out = drive(724.0, "pt-BR", &deck_state, |_| None);
        let stage = deck_out.places.stage;
        assert!((stage.width() / stage.height() - aspect).abs() < 0.02);
        assert_eq!(deck_out.places.cards.len(), 2);
        assert!(deck_out.places.cards[0].width() < deck_out.places.cards[1].width());
        let row = 200.0 * 9.0 / 16.0;
        let (portrait_w, _) = patmos_core::thumbnail_size(row, Some([900, 1600]), row * 2.0);
        let (wide_w, wide_h) = patmos_core::thumbnail_size(row, Some([300, 100]), row * 2.0);
        assert!((deck_out.places.cards[0].width() - portrait_w).abs() < 0.5);
        assert!((deck_out.places.cards[1].width() - wide_w).abs() < 0.5);
        assert!(wide_h < row);

        let song_area = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 500.0));
        let song =
            super::super::centre::preview_places(song_area, Metrics::new(1.0), false, aspect);
        assert!((song.stage.width() / song.stage.height() - aspect).abs() < 0.02);

        let hovered = drive(724.0, "pt-BR", &deck_state, |_| None);
        assert_eq!(
            hovered.places.cards[0].width(),
            deck_out.places.cards[0].width()
        );
    }
}
