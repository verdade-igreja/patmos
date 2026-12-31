//! A media row opened in the centre: a video card, an image card, an announcement card, or a
//! deck's slides.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never names the application
//! type. The rules a deck grid follows ([`grid`], [`zoom_step`], [`card_rects`]) are pure
//! functions, so they are tested without a window.
//!
//! A deck is a grid of 16:9 cards under the header. A video, an image and an announcement are
//! one card at the top of the body. A click on any of them is [`Intent::Slide`]; the app
//! decides select or on air. A video's picture is the playing frame when that video is live
//! (the frame returns the picture rectangle, and the caller paints the output in it). Its
//! transport stays where it is and is dimmed until the video is on air.

use super::centre::{BADGE_H, LINE_H, LIVE_STROKE};
use crate::i18n::Tr;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use patmos_kit::ThemeExt;
use patmos_kit::{self, Icon, Metrics, TextRole, radius, space};

use super::deck_fit;
use super::run_order::Swatch;
use super::transport;
use patmos_kit::arrows;

/// How opaque the card dragged by the pointer is drawn.
const DECK_GHOST_OPACITY: f32 = 0.7;

/// Card width of the deck grid, at scale 1, with the smallest and the largest zoom and one step.
pub(crate) const ZOOM_MIN: u32 = 120;
pub(crate) const ZOOM_MAX: u32 = 560;
pub(crate) const ZOOM_STEP: u32 = 40;
/// The narrowest deck card at the default zoom, at scale 1. That zoom is 100%.
pub(crate) const DECK_MIN_W: f32 = 200.0;
/// The number chip on a deck card, at scale 1.
pub(crate) const NUMBER_W: f32 = 22.0;
/// One dash of the add tile's outline, at scale 1.
pub(crate) const DASH: f32 = 4.0;
/// The video picture, at scale 1. Never more than 45 % of the card.
pub(crate) const VIDEO_THUMB_W: f32 = 320.0;
/// The image picture, at scale 1. Shorter when the body is shorter.
pub(crate) const IMAGE_H: f32 = 360.0;
/// An announcement card is never wider than this, so its lines stay readable.
pub(crate) const NOTICE_MAX_W: f32 = 720.0;
/// The play mark on a video that has no frame yet, at scale 1.
pub(crate) const PLAY_MARK: f32 = 28.0;

/// One slide of a deck.
#[derive(Clone, Copy)]
pub(crate) struct Card<'a> {
    pub swatch: Swatch<'a>,
    /// This slide is on the output.
    pub live: bool,
    /// Live while the wall is frozen on another slide.
    pub waiting: bool,
    /// This slide is the one in the preview.
    pub previewed: bool,
    /// Selected in the current list. Colour only; the tile keeps its size.
    pub selected: bool,
    /// How this image meets the screen. It is this deck's, not the file's.
    #[allow(dead_code)]
    pub encaixe: patmos_core::Encaixe,
    /// Stored pixel size. The grid is 16:9 and does not follow it.
    #[allow(dead_code)]
    pub pixels: Option<[u32; 2]>,
}

pub(crate) struct DeckIn<'a> {
    pub id: i64,
    pub cards: &'a [Card<'a>],
    /// Seconds per image, in milliseconds. Nothing: no automatic timing.
    /// The item menu reads this (ticket 06); the grid does not.
    #[allow(dead_code)]
    pub interval_ms: Option<u32>,
    /// The item menu reads this (ticket 06); the grid does not.
    #[allow(dead_code)]
    pub looping: bool,
    /// Seconds-per-image presets, each with its label. The item menu reads them.
    #[allow(dead_code)]
    pub presets: &'a [(u32, String)],
    /// Card width at scale 1.
    pub zoom: u32,
    /// The previewed slide, else the live one, else the first. The app reads it.
    #[allow(dead_code)]
    pub open: usize,
}

pub(crate) enum Content<'a> {
    Video {
        controls: transport::State,
        thumb: Option<Swatch<'a>>,
        /// The item menu reads this (ticket 06). The card does not.
        #[allow(dead_code)]
        encaixe: patmos_core::Encaixe,
        /// Stored pixel size. The picture is 16:9 and does not follow it.
        #[allow(dead_code)]
        pixels: [u32; 2],
        /// The video is live and has a frame: the picture is left for the caller to paint.
        frame: bool,
        /// Blue outline. The amber live outline wins.
        selected: bool,
    },
    Image {
        picture: Option<Swatch<'a>>,
        /// The item menu reads this (ticket 06). The card does not.
        #[allow(dead_code)]
        encaixe: patmos_core::Encaixe,
        pixels: [u32; 2],
        /// The image is on the output.
        live: bool,
        /// Blue outline. The amber live outline wins.
        selected: bool,
    },
    /// A run-order announcement. `air` is the on-air key while it is published.
    Announcement {
        #[allow(dead_code)]
        id: i64,
        text: &'a str,
        air: Option<u64>,
        /// Blue outline. The amber live outline wins.
        selected: bool,
    },
    Deck(DeckIn<'a>),
}

pub(crate) struct State<'a> {
    pub name: &'a str,
    pub content: Content<'a>,
    /// Output width divided by output height. 16:9 when the output size is missing.
    /// An image with no pixel size uses this as its picture's aspect.
    pub output_aspect: f32,
    /// Output pixels. `[1920, 1080]` when the output size is missing.
    /// The item menu reads this (ticket 06). The cards do not.
    #[allow(dead_code)]
    pub frame_px: [u32; 2],
    /// The church can see the output. Off keeps the live outline and drops the amber badge.
    pub projection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Video(transport::Intent),
    /// The new card width of the deck grid.
    Zoom(u32),
    /// The item menu sends this (ticket 06). The deck grid no longer does.
    #[allow(dead_code)]
    RenameDeck(i64),
    /// The item menu sends this (ticket 06). The deck grid no longer does.
    #[allow(dead_code)]
    SetInterval {
        id: i64,
        interval_ms: Option<u32>,
    },
    /// The item menu sends this (ticket 06). The deck grid no longer does.
    #[allow(dead_code)]
    PromptInterval(i64),
    /// The item menu sends this (ticket 06). The deck grid no longer does.
    #[allow(dead_code)]
    ToggleLoop(i64),
    /// A click on a card, or the second click of a double click.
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
    /// A click that changes which deck slides are selected. The set is not saved.
    Pick {
        index: usize,
        gesture: patmos_core::Gesture<usize>,
    },
    /// How images of a deck meet the screen: those at `slides`, or every one.
    Fit {
        id: i64,
        slides: Option<Vec<usize>>,
        mode: patmos_core::Encaixe,
    },
    /// Files dropped on an open deck. They are appended; a video is not.
    DropOnDeck {
        id: i64,
        paths: Vec<std::path::PathBuf>,
    },
    /// "Adicionar imagens". The app opens the image picker and appends the choice.
    AddImages {
        id: i64,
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
            cards: Vec::new(),
            drop_slot: none,
            remove_item: None,
            card: none,
            transport: transport::Places::empty(),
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
    /// Empty. A deck test checks that the viewer no longer draws its own title.
    #[allow(dead_code)]
    pub title: Rect,
    /// Empty. The header shows the name.
    #[allow(dead_code)]
    pub name: Rect,
    pub stage: Rect,
    pub controls: Rect,
    pub grid: Rect,
    pub cards: Vec<Rect>,
    /// The add tile, where a dropped file would append. Empty when the centre is not a deck.
    pub drop_slot: Rect,
    /// "Remover imagem", while that menu is open.
    pub remove_item: Option<Rect>,
    /// The video, image or announcement card. Empty for a deck.
    pub card: Rect,
    /// The video transport, so a test can aim at Tocar and Pausar. Empty otherwise.
    pub transport: transport::Places,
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

/// Columns that fit `width` with cards of at least `card` and `gap` between them, and the width
/// the cards then get so the row is full. At least one column.
pub(crate) fn grid(width: f32, card: f32, gap: f32) -> (usize, f32) {
    let card = card.max(1.0);
    let columns = (((width + gap) / (card + gap)).floor() as usize).max(1);
    let each = ((width - gap * (columns as f32 - 1.0)) / columns as f32).max(1.0);
    (columns, each)
}

/// Card rectangles in order, from `origin`, and the height they take together.
/// The origin is the top of the grid. The last rectangle is the add tile when the caller
/// counts it.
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
    if let Content::Deck(deck) = &state.content {
        show_deck(
            &mut child,
            rect,
            metrics,
            tr,
            deck,
            state.frame_px,
            state.projection,
            &mut out,
        );
    } else {
        let body = rect.shrink(metrics.space(space::LG));
        match &state.content {
            Content::Video {
                controls,
                thumb,
                encaixe,
                pixels,
                frame,
                selected,
            } => show_video(
                &mut child,
                body,
                metrics,
                tr,
                state.name,
                controls,
                thumb.as_ref(),
                Placing {
                    output_aspect: state.output_aspect,
                    frame_px: state.frame_px,
                    encaixe: *encaixe,
                    pixels: *pixels,
                },
                *frame,
                *selected,
                state.projection,
                &mut out,
            ),
            Content::Image {
                picture,
                encaixe,
                pixels,
                live,
                selected,
                ..
            } => show_image(
                &mut child,
                body,
                metrics,
                tr,
                state.name,
                picture.as_ref(),
                Placing {
                    output_aspect: state.output_aspect,
                    frame_px: state.frame_px,
                    encaixe: *encaixe,
                    pixels: *pixels,
                },
                *live,
                *selected,
                state.projection,
                &mut out,
            ),
            Content::Announcement {
                text,
                air,
                selected,
                ..
            } => show_announcement(
                &mut child,
                body,
                metrics,
                tr,
                text,
                air.is_some(),
                *selected,
                state.projection,
                &mut out,
            ),
            Content::Deck(_) => {}
        }
    }
    if !enabled {
        out.intents.clear();
    }
    out
}

/// How a file meets the screen, for its preview.
#[derive(Clone, Copy)]
struct Placing {
    output_aspect: f32,
    frame_px: [u32; 2],
    encaixe: patmos_core::Encaixe,
    pixels: [u32; 2],
}

/// The video card: the picture on the left, the transport on the right. A click on the card,
/// outside the transport, is the go-live gesture. The transport keeps its rows while dimmed.
#[allow(clippy::too_many_arguments)]
fn show_video(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    tr: &Tr,
    name: &str,
    controls: &transport::State,
    thumb: Option<&Swatch<'_>>,
    placing: Placing,
    frame: bool,
    selected: bool,
    projection: bool,
    out: &mut Out,
) {
    let pad = metrics.space(space::MD);
    let thumb_w = metrics.px(VIDEO_THUMB_W).min(body.width() * 0.45).max(0.0);
    let thumb_h = thumb_w / placing.output_aspect.max(0.1);
    let rows = transport::rows_height(metrics);
    let card_h = (thumb_h + pad * 2.0).max(rows + pad * 2.0);
    let card = Rect::from_min_size(body.min, Vec2::new(body.width().max(0.0), card_h));
    out.places.card = card;
    let live = controls.target.is_some_and(|target| target.live);
    paint_deck_outline(ui, card, metrics, live, false, selected, false, false);
    let picture = Rect::from_min_size(card.min + Vec2::splat(pad), Vec2::new(thumb_w, thumb_h));
    out.places.stage = picture;
    let column = Rect::from_min_max(
        Pos2::new(picture.right() + metrics.space(space::LG), picture.top()),
        Pos2::new(
            (card.right() - pad).max(picture.right()),
            picture.top() + rows,
        ),
    );
    out.places.controls = column;
    paint_video_picture(ui, picture, metrics, thumb, placing, frame);
    if frame {
        out.frame = Some(picture);
    }
    if live && projection {
        let corner =
            picture.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = deck_badge(ui, corner, metrics, &tr.t("song-live-tag"));
    }
    let placed = transport::places(column, metrics);
    let over_control = ui.input(|input| {
        input
            .pointer
            .latest_pos()
            .is_some_and(|pos| placed.covers(pos))
    });
    if let Some(double) = card_click(ui, card, ("video-card", name), over_control) {
        out.intents.push(Intent::Slide { index: 0, double });
    }
    let shown = transport::show(ui, column, metrics, tr, controls);
    out.places.transport = shown.places;
    out.intents
        .extend(shown.intents.into_iter().map(Intent::Video));
}

fn paint_video_picture(
    ui: &egui::Ui,
    picture: Rect,
    metrics: Metrics,
    thumb: Option<&Swatch<'_>>,
    placing: Placing,
    frame: bool,
) {
    let radius = CornerRadius::same(metrics.radius(radius::SM));
    if frame {
        ui.painter()
            .rect_filled(picture, radius, ui.theme().surface.control);
        return;
    }
    match thumb {
        Some(Swatch::Image(texture)) => paint_screen(
            ui,
            picture,
            radius,
            texture,
            placing.pixels,
            placing.frame_px,
            placing.encaixe,
        ),
        _ => {
            ui.painter()
                .rect_filled(picture, radius, ui.theme().surface.control);
            patmos_kit::play_mark(
                ui.painter(),
                picture.center(),
                metrics.px(PLAY_MARK),
                ui.theme().text.soft,
            );
        }
    }
}

/// The image card: the screen with the picture on it, and the whole card is the gesture.
#[allow(clippy::too_many_arguments)]
fn show_image(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    tr: &Tr,
    name: &str,
    picture: Option<&Swatch<'_>>,
    placing: Placing,
    live: bool,
    selected: bool,
    projection: bool,
    out: &mut Out,
) {
    let pad = metrics.space(space::MD);
    let aspect = placing.output_aspect.max(0.1);
    let max_h = (body.height() - pad * 2.0).max(0.0);
    let max_w = (body.width() - pad * 2.0).max(0.0);
    let mut pic_h = metrics.px(IMAGE_H).min(max_h);
    let mut pic_w = pic_h * aspect;
    if pic_w > max_w && aspect > 0.0 {
        pic_w = max_w;
        pic_h = pic_w / aspect;
    }
    let card = Rect::from_min_size(
        body.min,
        Vec2::new((pic_w + pad * 2.0).max(0.0), (pic_h + pad * 2.0).max(0.0)),
    );
    out.places.card = card;
    paint_deck_outline(ui, card, metrics, live, false, selected, false, false);
    let photo = Rect::from_min_size(
        card.min + Vec2::splat(pad),
        Vec2::new(pic_w.max(0.0), pic_h.max(0.0)),
    );
    out.places.stage = photo;
    let radius = CornerRadius::same(metrics.radius(radius::SM));
    match picture {
        Some(Swatch::Image(texture)) => paint_screen(
            ui,
            photo,
            radius,
            texture,
            placing.pixels,
            placing.frame_px,
            placing.encaixe,
        ),
        _ => {
            ui.painter()
                .rect_filled(photo, radius, ui.theme().surface.control);
        }
    }
    if live && projection {
        let corner =
            photo.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = deck_badge(ui, corner, metrics, &tr.t("song-live-tag"));
    }
    if let Some(double) = card_click(ui, card, ("image-card", name), false) {
        out.intents.push(Intent::Slide { index: 0, double });
    }
}

/// The announcement card. The badge slot stays above the text whether or not it is on air.
#[allow(clippy::too_many_arguments)]
fn show_announcement(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    tr: &Tr,
    text: &str,
    live: bool,
    selected: bool,
    projection: bool,
    out: &mut Out,
) {
    let theme = ui.theme();
    let pad = metrics.space(space::LG);
    let width = body.width().min(metrics.px(NOTICE_MAX_W)).max(0.0);
    let wrap = (width - pad * 2.0).max(0.0);
    let galley = ui.painter().layout(
        text.to_owned(),
        metrics.font(TextRole::Title),
        theme.text.primary,
        wrap,
    );
    let badge_room = metrics.px(BADGE_H) + metrics.space(space::SM);
    let card = Rect::from_min_size(
        body.min,
        Vec2::new(width, galley.size().y + pad * 2.0 + badge_room),
    );
    out.places.card = card;
    out.places.stage = card;
    paint_deck_outline(ui, card, metrics, live, false, selected, false, false);
    if live && projection {
        let corner = card.right_top() + Vec2::new(-pad, pad);
        let _ = deck_badge(ui, corner, metrics, &tr.t("song-live-tag"));
    }
    ui.painter().galley(
        card.min + Vec2::new(pad, pad + badge_room),
        galley,
        theme.text.primary,
    );
    if let Some(double) = card_click(ui, card, ("announcement-card", text), false) {
        out.intents.push(Intent::Slide { index: 0, double });
    }
}

/// A click or a double click on `card`. `blocked` is a transport control under the pointer:
/// that click belongs to the control.
fn card_click(
    ui: &mut egui::Ui,
    card: Rect,
    (salt, name): (&str, &str),
    blocked: bool,
) -> Option<bool> {
    if blocked || card.width() <= 0.0 || card.height() <= 0.0 {
        return None;
    }
    let hit = ui
        .interact(card, ui.scope_id().with(salt), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    patmos_kit::name_button(&hit, name);
    if hit.double_clicked() {
        Some(true)
    } else if hit.clicked() {
        Some(false)
    } else {
        None
    }
}

/// A deck fills the centre under the header: a scrolling grid, and no control bar.
#[allow(clippy::too_many_arguments)]
fn show_deck(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    frame_px: [u32; 2],
    projection: bool,
    out: &mut Out,
) {
    let grid = rect.shrink(metrics.space(space::LG));
    out.places.grid = grid;
    if grid.width() <= 0.0 || grid.height() <= 0.0 {
        return;
    }
    if let Some(zoom) = deck_zoom_wheel(ui, grid, deck.zoom) {
        out.intents.push(Intent::Zoom(zoom));
    }
    deck_grid(ui, grid, metrics, tr, deck, frame_px, projection, out);
}

/// Ctrl or Cmd and the wheel, over the grid, steps the zoom. One step per frame.
///
/// egui treats Command as its zoom modifier, so that wheel never becomes a scroll. A raw
/// Ctrl on macOS does: a notch larger than a few points is smoothed over later frames,
/// which have no wheel event. While Ctrl or Cmd is still held over the grid, that
/// remainder is cleared so the grid does not scroll after the zoom step.
fn deck_zoom_wheel(ui: &mut egui::Ui, grid: Rect, zoom: u32) -> Option<u32> {
    let up = ui.input_mut(|input| {
        let over = input
            .pointer
            .latest_pos()
            .is_some_and(|pos| grid.contains(pos));
        let held = input.modifiers.command || input.modifiers.ctrl;
        if over && held {
            input.smooth_scroll_delta = Vec2::ZERO;
        }
        if !over {
            return None;
        }
        let mut delta = 0.0;
        for event in &input.events {
            if let egui::Event::MouseWheel {
                delta: wheel,
                modifiers,
                ..
            } = event
                && (modifiers.command || modifiers.ctrl)
            {
                delta += wheel.y;
            }
        }
        if delta == 0.0 {
            return None;
        }
        input.smooth_scroll_delta = Vec2::ZERO;
        Some(delta > 0.0)
    })?;
    let next = zoom_step(zoom, up);
    (next != zoom.clamp(ZOOM_MIN, ZOOM_MAX)).then_some(next)
}

/// Card width at scale 1. The default zoom is [`DECK_MIN_W`].
fn deck_card_min(zoom: u32) -> f32 {
    if zoom == DECK_MIN_W as u32 {
        DECK_MIN_W
    } else {
        zoom.clamp(ZOOM_MIN, ZOOM_MAX) as f32
    }
}

#[allow(clippy::too_many_arguments)]
fn deck_grid(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    frame_px: [u32; 2],
    projection: bool,
    out: &mut Out,
) {
    let gap = metrics.space(space::MD);
    let (cols, _) = grid(area.width(), metrics.px(deck_card_min(deck.zoom)), gap);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("deck-grid", deck.id))
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(area);
    let drag_key = child.scope_id().with(("deck-drag", deck.id));
    let mut released: Option<(usize, Pos2)> = None;
    let mut rects_seen: Vec<Rect> = Vec::new();
    let mut add = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
    let mut intents: Vec<Intent> = Vec::new();
    patmos_kit::scroll_y(&mut child, ("deck-scroll", deck.id), |ui| {
        let width = ui.available_width().max(1.0);
        let card_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).max(1.0);
        let pad = metrics.space(space::XS);
        let card_h = (card_w - pad * 2.0).max(0.0) * frame_px[1] as f32 / frame_px[0].max(1) as f32
            + pad * 2.0;
        let tiles = deck.cards.len() + 1;
        let rows = tiles.div_ceil(cols);
        let content_h = if rows == 0 {
            0.0
        } else {
            card_h * rows as f32 + gap * rows.saturating_sub(1) as f32
        };
        let (placed, _) = ui.allocate_exact_size(Vec2::new(width, content_h), Sense::hover());
        let (rects, _) = card_rects(placed.min, cols, Vec2::new(card_w, card_h), gap, tiles);
        let dragging: Option<usize> = ui.data(|data| data.get_temp(drag_key));
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let images: Vec<Rect> = rects.iter().take(deck.cards.len()).copied().collect();
        let drop_target = dragging.and_then(|_| {
            pointer.and_then(|pos| images.iter().position(|rect| rect.contains(pos)))
        });
        let mut now_dragging = None;
        // The arrows only move the keyboard: choosing a slide may put it on air. With Shift they
        // choose several, which never does.
        let list = egui::Id::unique(("deck-arrows", deck.id));
        let scope = ui.scope_id();
        let moved = arrows::moved(ui, list, images.len(), cols, |index| {
            scope.with(("deck-card", index))
        });
        if let Some(moved) = moved {
            arrows::reveal(ui, images[moved.to]);
            if moved.extend {
                intents.push(Intent::Pick {
                    index: moved.to,
                    gesture: patmos_core::Gesture::Range(moved.to),
                });
            }
        }
        for (index, rect) in images.iter().copied().enumerate() {
            let data = &deck.cards[index];
            let response = ui
                .interact(
                    rect,
                    ui.scope_id().with(("deck-card", index)),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(if dragging.is_some() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::PointingHand
                });
            let number = [("n", (index + 1).to_string())];
            patmos_kit::name_button(&response, tr.t_args("deck-card-name", &number));
            arrows::row(list, index, cols, &response);
            let enter = !data.live && arrows::enter_pressed(&response);
            paint_deck_card(
                ui,
                metrics,
                tr,
                rect,
                index,
                data,
                frame_px,
                dragging == Some(index),
                drop_target == Some(index) && dragging != Some(index),
                projection,
            );
            arrows::ring(ui, rect, metrics, metrics.radius(radius::MD), &response);
            rects_seen.push(rect);
            card_menu(ui, metrics, tr, deck, index, &response, &mut intents, out);
            if response.drag_started() {
                now_dragging = Some(index);
            }
            if response.drag_stopped() {
                released = Some((index, pointer.unwrap_or(rect.center())));
            }
            // A right click opens the menu and is not a slide. `clicked` is the primary button.
            if enter || !response.secondary_clicked() && response.double_clicked() {
                intents.push(Intent::Slide {
                    index,
                    double: true,
                });
            } else if !response.secondary_clicked() && response.clicked() {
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
        }
        if let Some(rect) = rects.last().copied() {
            add = rect;
            paint_add_tile(ui, metrics, tr, deck.id, rect, &mut intents);
        }
        if let (Some(index), Some(pos)) = (dragging, pointer)
            && let (Some(from), Some(data)) = (images.get(index), deck.cards.get(index))
        {
            paint_card_ghost(
                ui, metrics, tr, *from, pos, index, data, frame_px, projection,
            );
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
    out.places.drop_slot = add;
}

/// "Ajustar imagem" and "Remover imagem". A right click opens it; the click that opened it is
/// not a slide. The last image of a deck stays: the row is there and does not report a press.
#[allow(clippy::too_many_arguments)]
fn card_menu(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
    index: usize,
    response: &egui::Response,
    intents: &mut Vec<Intent>,
    out: &mut Out,
) {
    let open = if response.secondary_clicked() {
        Some(egui::SetOpenCommand::Bool(true))
    } else if response.clicked() {
        Some(egui::SetOpenCommand::Bool(false))
    } else {
        None
    };
    let popup = egui::Popup::context_menu(response).open_memory(open);
    #[cfg(feature = "design")]
    let popup = if deck_fit::drawn_card(ui.ctx()) == Some(index) {
        popup.at_position(response.rect.center()).open(true)
    } else {
        popup
    };
    let theme = ui.theme();
    let label = tr.t("deck-remove-image");
    let shown = patmos_kit::Menu::new(deck_fit::MENU_W).show(popup, metrics, &theme, |body| {
        let fit = deck_fit::card_entry(body, tr, deck, index);
        let pressed = body
            .item(&label)
            .danger(true)
            .separator(true)
            .enabled(deck.cards.len() > 1)
            .show();
        (pressed.rect, pressed.intent.is_some(), fit)
    });
    if let Some(shown) = shown {
        out.places.remove_item = Some(shown.inner.0);
        if shown.inner.1 {
            intents.push(Intent::Remove { id: deck.id, index });
        }
        intents.extend(shown.inner.2);
    }
}

/// The dashed tile that adds images, last in the grid.
fn paint_add_tile(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    deck: i64,
    rect: Rect,
    intents: &mut Vec<Intent>,
) {
    let response = ui
        .interact(rect, ui.scope_id().with(("deck-add", deck)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    patmos_kit::name_button(&response, tr.t("deck-add-images"));
    if ui.is_rect_visible(rect) {
        let theme = ui.theme();
        let stroke = Stroke::new(1.0, theme.border.control);
        let edge = rect.shrink(0.5);
        let corners = [
            edge.left_top(),
            edge.right_top(),
            edge.right_bottom(),
            edge.left_bottom(),
            edge.left_top(),
        ];
        let dash = metrics.px(DASH);
        let mut shapes = Vec::new();
        for pair in corners.windows(2) {
            shapes.extend(Shape::dashed_line(&[pair[0], pair[1]], stroke, dash, dash));
        }
        ui.painter().extend(shapes);
        let icon_edge = patmos_kit::icon_size(metrics);
        let icon = Rect::from_center_size(
            rect.center() - Vec2::new(0.0, metrics.space(space::MD)),
            Vec2::splat(icon_edge),
        );
        patmos_kit::paint_icon(ui, icon, Icon::Plus, metrics, theme.text.soft);
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(
                Pos2::new(rect.left(), icon.bottom() + metrics.space(space::XS)),
                Vec2::new(rect.width(), metrics.px(LINE_H)),
            ),
            &tr.t("deck-add-images"),
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::CENTER_CENTER,
        );
    }
    if response.clicked() {
        intents.push(Intent::AddImages { id: deck });
    }
}

/// The card being dragged, drawn translucent on the top layer under the pointer.
#[allow(clippy::too_many_arguments)]
fn paint_card_ghost(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    from: Rect,
    pointer: Pos2,
    index: usize,
    card: &Card<'_>,
    frame_px: [u32; 2],
    projection: bool,
) {
    let rect = Rect::from_center_size(pointer, from.size());
    let layer = egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("deck-ghost"));
    let screen = ui.ctx().content_rect();
    let mut ghost = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(rect));
    ghost.set_clip_rect(screen);
    ghost.set_opacity(DECK_GHOST_OPACITY);
    paint_deck_card(
        &ghost, metrics, tr, rect, index, card, frame_px, false, false, projection,
    );
    ui.ctx().request_repaint();
}

/// A card's outline: amber 2 px when live, blue 1 px when selected, a hairline at rest.
/// A drop target changes colour only. Dragging changes the fill only.
#[allow(clippy::too_many_arguments)]
fn paint_deck_outline(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    live: bool,
    waiting: bool,
    marked: bool,
    dragged: bool,
    target: bool,
) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(radius::MD));
    let (stroke, color) = if live {
        (LIVE_STROKE, theme.emphasis)
    } else if waiting {
        (1.0, theme.emphasis)
    } else if marked || target {
        (1.0, theme.accent.base)
    } else {
        (1.0, theme.border.subtle)
    };
    let fill = if dragged {
        theme.surface.hover
    } else {
        theme.surface.card
    };
    ui.painter().rect(
        rect,
        corner,
        fill,
        Stroke::new(stroke, color),
        StrokeKind::Inside,
    );
}

/// The "AO VIVO" badge, its top-right corner at `corner`.
fn deck_badge(ui: &egui::Ui, corner: Pos2, metrics: Metrics, label: &str) -> Rect {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Caption);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.surface.bg)
        .size()
        .x;
    let h = metrics.px(BADGE_H);
    let rect = Rect::from_min_size(
        Pos2::new(corner.x - text_w - metrics.space(space::MD) * 2.0, corner.y),
        Vec2::new(text_w + metrics.space(space::MD) * 2.0, h),
    );
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(metrics.radius(radius::SM)),
        theme.emphasis,
    );
    patmos_kit::paint_text(
        ui,
        rect,
        label,
        font,
        theme.surface.bg,
        Align2::CENTER_CENTER,
    );
    rect
}

/// Where the screen shows a picture of `pixels`, drawn small inside `card`, and the part of it
/// that shows. A card with other proportions than the screen keeps black around it.
pub(super) fn fitted(
    card: Rect,
    pixels: [u32; 2],
    frame_px: [u32; 2],
    mode: patmos_core::Encaixe,
) -> Option<(Rect, Rect)> {
    let placed = patmos_core::place(pixels, frame_px, mode)?;
    let screen = fit_aspect(card, frame_px[0] as f32 / frame_px[1] as f32);
    let scale = screen.width() / frame_px[0] as f32;
    let to = placed.destination;
    Some((
        Rect::from_min_size(
            screen.min + Vec2::new(to.x, to.y) * scale,
            Vec2::new(to.w, to.h) * scale,
        ),
        Rect::from_min_max(
            Pos2::new(placed.uv.min_x, placed.uv.min_y),
            Pos2::new(placed.uv.max_x, placed.uv.max_y),
        ),
    ))
}

/// A small picture of the screen in `rect`, which has the output's shape: black, and the file
/// placed on it as its encaixe says. `pixels` is the file's size, or the texture's.
fn paint_screen(
    ui: &egui::Ui,
    rect: Rect,
    radius: CornerRadius,
    texture: &egui::TextureHandle,
    pixels: [u32; 2],
    frame_px: [u32; 2],
    encaixe: patmos_core::Encaixe,
) {
    ui.painter().rect_filled(rect, radius, Color32::BLACK);
    let thumb = texture.resolution();
    let pixels = if pixels[0] > 0 && pixels[1] > 0 {
        pixels
    } else {
        [thumb[0] as u32, thumb[1] as u32]
    };
    if let Some((inner, uv)) = fitted(rect, pixels, frame_px, encaixe) {
        // The same rounding as the screen. A square picture would cover those corners.
        ui.painter().add(
            egui::epaint::RectShape::filled(inner, radius, Color32::WHITE)
                .with_texture(texture.id(), uv),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_deck_card(
    ui: &egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    rect: Rect,
    index: usize,
    card: &Card<'_>,
    frame_px: [u32; 2],
    dragged: bool,
    target: bool,
    projection: bool,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    paint_deck_outline(
        ui,
        rect,
        metrics,
        card.live,
        card.waiting,
        card.previewed || card.selected,
        dragged,
        target,
    );
    // The live stroke sits in this padding, so a live card keeps the same picture rectangle.
    let picture = rect.shrink(metrics.space(space::XS));
    let picture_radius = CornerRadius::same(metrics.radius(radius::SM));
    match &card.swatch {
        Swatch::Image(texture) => paint_screen(
            ui,
            picture,
            picture_radius,
            texture,
            card.pixels.unwrap_or([0, 0]),
            frame_px,
            card.encaixe,
        ),
        Swatch::Pending | Swatch::Film => {
            ui.painter()
                .rect_filled(picture, picture_radius, ui.theme().surface.control);
        }
    }
    let number = Rect::from_min_size(
        picture.min + Vec2::splat(metrics.space(space::XS)),
        Vec2::new(metrics.px(NUMBER_W), metrics.px(BADGE_H)),
    );
    ui.painter().rect_filled(
        number,
        CornerRadius::same(metrics.radius(radius::SM)),
        ui.theme().surface.scrim,
    );
    patmos_kit::paint_text(
        ui,
        number,
        &(index + 1).to_string(),
        metrics.strong(TextRole::Caption),
        ui.theme().text.primary,
        Align2::CENTER_CENTER,
    );
    if card.live && projection {
        let corner =
            picture.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = deck_badge(ui, corner, metrics, &tr.t("song-live-tag"));
    } else if card.waiting {
        let corner =
            picture.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let tag = tr.t("song-waiting-tag");
        let _ = super::live_rows::next_tag(ui, corner, metrics, &tag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(300.0, 48.0), Vec2::new(w, h))
    }

    #[test]
    fn zoom_steps_stay_in_range() {
        assert_eq!(zoom_step(200, true), 240);
        assert_eq!(zoom_step(200, false), 160);
        assert_eq!(zoom_step(ZOOM_MIN, false), ZOOM_MIN);
        assert_eq!(zoom_step(ZOOM_MAX, true), ZOOM_MAX);
        // A saved value outside the range comes back to it.
        assert_eq!(zoom_step(40, true), ZOOM_MIN + ZOOM_STEP);
        assert_eq!(zoom_step(2000, false), ZOOM_MAX - ZOOM_STEP);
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
    fn cards_start_at_the_top_and_the_add_tile_is_last() {
        let card = Vec2::new(100.0, 70.0);
        let origin = Pos2::new(10.0, 20.0);
        // Seven images and the add tile.
        let (rects, height) = card_rects(origin, 3, card, 6.0, 8);
        assert_eq!(rects.len(), 8);
        assert_eq!(
            rects[0].min, origin,
            "the first card is at the top, not centred"
        );
        assert_eq!(rects[2].min, Pos2::new(222.0, 20.0));
        assert_eq!(rects[3].min, Pos2::new(10.0, 96.0));
        assert_eq!(rects[6].min, Pos2::new(10.0, 172.0));
        assert_eq!(
            rects[7].min,
            Pos2::new(116.0, 172.0),
            "the add tile follows the images"
        );
        assert!(rects[7].top() >= rects[0].top());
        assert_eq!(height, 3.0 * 70.0 + 2.0 * 6.0);
        assert_eq!(card_rects(Pos2::ZERO, 3, card, 6.0, 0).1, 0.0);
    }

    #[test]
    fn a_card_shows_what_the_screen_shows() {
        use patmos_core::Encaixe;
        let card = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(160.0, 90.0));
        let at = |mode, pixels, frame| fitted(card, pixels, frame, mode).expect("a picture");
        let wide = [1600, 900];
        let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        // An upright photo, whole and with black at its sides.
        let (inner, uv) = at(Encaixe::Fit, [900, 1800], wide);
        assert_eq!(inner.center(), card.center());
        assert_eq!((inner.width(), inner.height()), (45.0, 90.0));
        assert_eq!(uv, whole);
        let (inner, uv) = at(Encaixe::Fill, [900, 1800], wide);
        assert_eq!(inner, card);
        assert!(uv.height() < 0.5 && uv.width() == 1.0, "{uv:?}");
        assert_eq!(at(Encaixe::Stretch, [900, 1800], wide), (card, whole));
        let (inner, _) = at(Encaixe::Original, [160, 90], wide);
        assert_eq!((inner.width(), inner.height()), (16.0, 9.0));
        // A 4:3 projector is drawn in the middle of the card.
        let (inner, _) = at(Encaixe::Stretch, [900, 1800], [1024, 768]);
        assert_eq!((inner.width(), inner.height()), (120.0, 90.0));
        assert!(fitted(card, [0, 0], wide, Encaixe::Fit).is_none());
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
            waiting: false,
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
            projection: true,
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
        let viewer = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        for lang in ["pt-BR", "en"] {
            let narrow = drive(724.0, lang, &deck(&cards, &presets, 200), |_| None);
            let wide = drive(1100.0, lang, &deck(&cards, &presets, 200), |_| None);
            assert_eq!(narrow.places.cards.len(), 4);
            let row = |places: &Places| {
                places
                    .cards
                    .iter()
                    .take_while(|card| (card.top() - places.cards[0].top()).abs() < 0.5)
                    .count()
            };
            assert_eq!(row(&narrow.places), 3, "{lang}: three at 724 and zoom 200");
            assert_eq!(row(&wide.places), 4, "{lang}: all four fit at 1100");
            let big = drive(724.0, lang, &deck(&cards, &presets, 400), |_| None);
            assert_eq!(row(&big.places), 1, "{lang}: one column at 400");
            let width = narrow.places.cards[0].width();
            let height = narrow.places.cards[0].height();
            assert!(narrow.places.cards.iter().all(|card| {
                (card.width() - width).abs() < 0.5 && (card.height() - height).abs() < 0.5
            }));
            let pad = patmos_kit::space::XS;
            let picture_w = width - pad * 2.0;
            let picture_h = height - pad * 2.0;
            assert!((picture_w / picture_h - 16.0 / 9.0).abs() < 0.02);
            assert!(
                (narrow.places.cards[0].top() - (viewer.top() + patmos_kit::space::LG)).abs() < 0.5
            );
            assert!(narrow.places.drop_slot.width() > 1.0, "{lang}: add tile");
            assert!((narrow.places.drop_slot.width() - width).abs() < 0.5);
            assert!(narrow.places.controls.width() == 0.0);
            assert!(narrow.places.title.width() == 0.0);
            for card in &narrow.places.cards {
                assert!(!card.intersects(narrow.places.drop_slot));
            }
        }
    }

    #[test]
    fn ctrl_and_command_wheel_over_the_grid_steps_the_zoom() {
        let cards = swatches();
        let presets = presets();
        let state = deck(&cards, &presets, 200);
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let area = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        let tr = Tr::new("pt-BR");
        let paint = |events: Vec<egui::Event>| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(show(ui, area, Metrics::new(1.0), true, &tr, &state)),
            )
            .drop_without_applying_deltas();
            out.expect("viewer")
        };
        let first = paint(Vec::new());
        let over = first.places.cards[0].center();
        let wheel = |pos: Pos2, delta: f32, modifiers: egui::Modifiers| {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, delta),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers,
                },
            ]
        };
        let more = paint(wheel(over, 40.0, egui::Modifiers::COMMAND));
        assert_eq!(more.intents, vec![Intent::Zoom(240)]);
        let ctrl = egui::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let less = paint(wheel(over, -40.0, ctrl));
        assert_eq!(less.intents, vec![Intent::Zoom(160)]);
        let plain = paint(wheel(over, 40.0, egui::Modifiers::NONE));
        assert!(
            plain
                .intents
                .iter()
                .all(|intent| !matches!(intent, Intent::Zoom(_))),
            "{:?}",
            plain.intents
        );
        let outside = paint(wheel(Pos2::new(8.0, 8.0), 40.0, egui::Modifiers::COMMAND));
        assert!(outside.intents.is_empty(), "{:?}", outside.intents);
        let topped = deck(&cards, &presets, ZOOM_MAX);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                events: wheel(over, 40.0, egui::Modifiers::COMMAND),
                ..Default::default()
            },
            |ui| out = Some(show(ui, area, Metrics::new(1.0), true, &tr, &topped)),
        )
        .drop_without_applying_deltas();
        let top = out.expect("viewer");
        assert!(
            top.intents
                .iter()
                .all(|intent| !matches!(intent, Intent::Zoom(_))),
            "{:?}",
            top.intents
        );

        // A Ctrl notch is smoothed over the next frames. Those frames must not scroll.
        let many: Vec<_> = (0..30)
            .map(|_| card(Swatch::Pending, false, false))
            .collect();
        let crowded = deck(&many, &presets, 200);
        let short = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 180.0));
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let held = egui::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let frame = |events: Vec<egui::Event>, time: f64| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    time: Some(time),
                    predicted_dt: 0.1,
                    events,
                    ..Default::default()
                },
                |ui| out = Some(show(ui, short, Metrics::new(1.0), true, &tr, &crowded)),
            )
            .drop_without_applying_deltas();
            out.expect("viewer").places.cards[0].top()
        };
        let over_grid = Pos2::new(400.0, 80.0);
        let mods = |modifiers| egui::Event::ModifiersChanged(modifiers);
        let top = frame(vec![egui::Event::PointerMoved(over_grid)], 1.0);
        let zoomed = frame(
            vec![
                mods(held),
                egui::Event::PointerMoved(over_grid),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -40.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: held,
                },
            ],
            1.1,
        );
        assert!((zoomed - top).abs() < 0.5, "the zoom frame scrolled");
        let later = frame(vec![mods(held), egui::Event::PointerMoved(over_grid)], 1.3);
        assert!(
            (later - top).abs() < 0.5,
            "the smoothed remainder scrolled: {top} then {later}"
        );
        let _ = frame(
            vec![
                mods(egui::Modifiers::NONE),
                egui::Event::PointerMoved(over_grid),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -40.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            1.5,
        );
        // The wheel moves the offset at the end of its frame. The next frame shows it.
        let scrolled = frame(
            vec![
                mods(egui::Modifiers::NONE),
                egui::Event::PointerMoved(over_grid),
            ],
            1.7,
        );
        assert!(
            (scrolled - top).abs() > 1.0,
            "a wheel without Ctrl still scrolls: {top} then {scrolled}"
        );
    }

    #[test]
    fn a_click_asks_for_the_slide_and_the_add_tile_asks_for_images() {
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
        let twice = drive_clicks(724.0, "pt-BR", &state, 2, |p| Some(p.cards[0].center()));
        assert_eq!(
            twice.intents,
            vec![Intent::Slide {
                index: 0,
                double: true
            }]
        );
        let add = drive(724.0, "en", &state, |p| Some(p.drop_slot.center()));
        assert_eq!(add.intents, vec![Intent::AddImages { id: 7 }]);
    }

    #[test]
    fn the_card_menu_removes_that_image_and_the_last_one_does_not() {
        let cards = swatches();
        let presets = presets();
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let area = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        let paint = |lang: &str, events: Vec<egui::Event>, cards: &[Card<'_>]| {
            let tr = Tr::new(lang);
            let state = deck(cards, &presets, 200);
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(show(ui, area, Metrics::new(1.0), true, &tr, &state)),
            )
            .drop_without_applying_deltas();
            out.expect("viewer")
        };
        let laid = paint("pt-BR", Vec::new(), &cards);
        let pos = laid.places.cards[2].center();
        let secondary = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint("pt-BR", vec![egui::Event::PointerMoved(pos)], &cards);
        let _ = paint("pt-BR", vec![secondary(true)], &cards);
        let opened = paint("pt-BR", vec![secondary(false)], &cards);
        assert!(
            opened.intents.iter().all(|intent| !matches!(
                intent,
                Intent::Slide { .. } | Intent::Pick { .. } | Intent::Remove { .. }
            )),
            "{:?}",
            opened.intents
        );
        let settled = paint("pt-BR", Vec::new(), &cards);
        let item = settled.places.remove_item.expect("Remover imagem");
        let primary = |pressed| egui::Event::PointerButton {
            pos: item.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint(
            "pt-BR",
            vec![egui::Event::PointerMoved(item.center())],
            &cards,
        );
        let _ = paint("pt-BR", vec![primary(true)], &cards);
        let picked = paint("pt-BR", vec![primary(false)], &cards);
        assert_eq!(picked.intents, vec![Intent::Remove { id: 7, index: 2 }]);

        let only = vec![card(Swatch::Pending, false, false)];
        let laid = paint("en", Vec::new(), &only);
        let pos = laid.places.cards[0].center();
        let secondary = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint("en", vec![secondary(true)], &only);
        let _ = paint("en", vec![secondary(false)], &only);
        let settled = paint("en", Vec::new(), &only);
        let item = settled.places.remove_item.expect("Remove image");
        let primary = |pressed| egui::Event::PointerButton {
            pos: item.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint("en", vec![primary(true)], &only);
        let picked = paint("en", vec![primary(false)], &only);
        assert!(
            picked
                .intents
                .iter()
                .all(|intent| !matches!(intent, Intent::Remove { .. })),
            "{:?}",
            picked.intents
        );
    }

    fn video_content(controls: transport::State, frame: bool, selected: bool) -> Content<'static> {
        Content::Video {
            controls,
            thumb: Some(Swatch::Film),
            encaixe: patmos_core::Encaixe::Fit,
            pixels: [0, 0],
            frame,
            selected,
        }
    }

    #[test]
    fn a_video_card_keeps_a_sixteen_by_nine_picture_and_the_transport_beside_it() {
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
        let state = |frame| media_state("Culto.mp4", video_content(controls, frame, false));
        let parked = drive(724.0, "pt-BR", &state(false), |_| None);
        assert!(parked.frame.is_none());
        let live = drive(724.0, "pt-BR", &state(true), |_| None);
        assert_eq!(live.frame, Some(live.places.stage));
        let stage = live.places.stage;
        assert!((stage.width() / stage.height() - 16.0 / 9.0).abs() < 0.02);
        assert!(stage.right() < live.places.controls.left());
        assert!(live.places.card.contains_rect(stage));
        assert!(
            live.places
                .card
                .contains_rect(live.places.transport.caption)
        );
        // Pausar, while it plays. Tocar does nothing, and neither click is the card.
        let pause = drive(724.0, "pt-BR", &state(true), |p| {
            Some(p.transport.pause.center())
        });
        assert_eq!(
            pause.intents,
            vec![Intent::Video(transport::Intent::PlayPause)]
        );
        let play = drive(724.0, "pt-BR", &state(true), |p| {
            Some(p.transport.play.center())
        });
        assert!(play.intents.is_empty(), "{:?}", play.intents);
        let card = drive(724.0, "pt-BR", &state(true), |p| Some(p.stage.center()));
        assert_eq!(
            card.intents,
            vec![Intent::Slide {
                index: 0,
                double: false
            }]
        );
    }

    #[test]
    fn an_image_card_and_an_announcement_card_are_the_gesture() {
        let image = media_state(
            "aviso.png",
            Content::Image {
                picture: None,
                encaixe: patmos_core::Encaixe::Fit,
                pixels: [1080, 1350],
                live: false,
                selected: true,
            },
        );
        let out = drive(724.0, "pt-BR", &image, |p| Some(p.card.center()));
        assert_eq!(
            out.intents,
            vec![Intent::Slide {
                index: 0,
                double: false
            }]
        );
        let twice = drive_clicks(724.0, "pt-BR", &image, 2, |p| Some(p.card.center()));
        assert_eq!(
            twice.intents,
            vec![Intent::Slide {
                index: 0,
                double: true
            }]
        );
        assert!(out.frame.is_none());
        let viewer = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        assert!(viewer.contains_rect(out.places.card));
        let picture = out.places.stage;
        assert!((picture.width() / picture.height() - 16.0 / 9.0).abs() < 0.02);
        assert!(out.places.controls.width() == 0.0);

        let announcement = media_state(
            "Aviso",
            Content::Announcement {
                id: 1,
                text: "Retiro de jovens de 10 a 12 de janeiro, no sítio da igreja. Inscrições na \
                       recepção até domingo; vagas limitadas.",
                air: None,
                selected: true,
            },
        );
        let announced = drive(724.0, "pt-BR", &announcement, |p| Some(p.card.center()));
        assert_eq!(
            announced.intents,
            vec![Intent::Slide {
                index: 0,
                double: false
            }]
        );
        assert!(announced.places.card.width() <= NOTICE_MAX_W + 0.5);
        assert!(viewer.contains_rect(announced.places.card));
    }

    fn viewer_marks(state: &State<'_>) -> (Rect, Rect, Vec<String>, Vec<(Rect, egui::Color32)>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let area = Rect::from_min_size(Pos2::new(252.0, 48.0), Vec2::new(724.0, 620.0));
        let tr = Tr::new("pt-BR");
        let mut card = Rect::NOTHING;
        let mut stage = Rect::NOTHING;
        let mut full = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                ..Default::default()
            },
            |ui| {
                let places = show(ui, area, Metrics::new(1.0), true, &tr, state).places;
                card = places.card;
                stage = places.stage;
            },
        );
        full.textures_delta.clear();
        let mut texts = Vec::new();
        let mut fills = Vec::new();
        fn walk(
            shape: &egui::Shape,
            texts: &mut Vec<String>,
            fills: &mut Vec<(Rect, egui::Color32)>,
        ) {
            match shape {
                egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
                egui::Shape::Rect(rect) if rect.fill != egui::Color32::TRANSPARENT => {
                    fills.push((rect.rect, rect.fill));
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, texts, fills);
                    }
                }
                _ => {}
            }
        }
        for clipped in &full.shapes {
            walk(&clipped.shape, &mut texts, &mut fills);
        }
        (card, stage, texts, fills)
    }

    #[test]
    fn a_live_video_or_announcement_card_drops_the_amber_badge_when_the_church_cannot_see() {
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
        let mut video = media_state("Culto.mp4", video_content(controls, false, false));
        video.projection = true;
        let mut video_off = media_state("Culto.mp4", video_content(controls, false, false));
        video_off.projection = false;
        let (video_card, video_stage, video_texts, video_fills) = viewer_marks(&video);
        let (video_off_card, _, video_off_texts, video_off_fills) = viewer_marks(&video_off);
        assert_eq!(video_card, video_off_card, "the video card moved");
        let tag = Tr::new("pt-BR").t("song-live-tag");
        assert!(
            video_texts.iter().any(|text| text == &tag),
            "{video_texts:?}"
        );
        assert!(
            !video_off_texts.iter().any(|text| text == &tag),
            "{video_off_texts:?}"
        );
        let amber = patmos_kit::Theme::patmos().emphasis;
        let on_picture = |fills: &[(Rect, egui::Color32)], stage: Rect| {
            fills
                .iter()
                .any(|(rect, fill)| *fill == amber && stage.intersects(*rect))
        };
        assert!(on_picture(&video_fills, video_stage));
        assert!(
            !on_picture(&video_off_fills, video_stage),
            "{video_off_fills:?}"
        );

        let mut notice = media_state(
            "Aviso",
            Content::Announcement {
                id: 1,
                text: "Farol",
                air: Some(1),
                selected: true,
            },
        );
        notice.projection = true;
        let mut notice_off = media_state(
            "Aviso",
            Content::Announcement {
                id: 1,
                text: "Farol",
                air: Some(1),
                selected: true,
            },
        );
        notice_off.projection = false;
        let (notice_card, notice_stage, notice_texts, notice_fills) = viewer_marks(&notice);
        assert!(
            notice_fills
                .iter()
                .any(|(rect, fill)| *fill == amber && notice_stage.intersects(*rect))
        );
        let (notice_off_card, notice_off_stage, notice_off_texts, notice_off_fills) =
            viewer_marks(&notice_off);
        assert_eq!(notice_card, notice_off_card, "the announcement card moved");
        assert!(notice_texts.iter().any(|text| text == &tag));
        assert!(!notice_off_texts.iter().any(|text| text == &tag));
        assert!(
            !notice_off_fills
                .iter()
                .any(|(rect, fill)| *fill == amber && notice_off_stage.intersects(*rect))
        );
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
    fn image_and_video_previews_take_the_screens_shape() {
        let aspect = 4.0 / 3.0;
        let frame = [1600, 1200];
        let mut image = media_state(
            "aviso.png",
            Content::Image {
                picture: None,
                encaixe: patmos_core::Encaixe::Fit,
                pixels: [900, 1600],
                live: false,
                selected: false,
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
                selected: false,
            },
        );
        video.output_aspect = aspect;
        video.frame_px = frame;
        let video_out = drive(724.0, "pt-BR", &video, |_| None);
        let stage = video_out.places.stage;
        assert!((stage.width() / stage.height() - aspect).abs() < 0.02);
        assert!(stage.right() < video_out.places.controls.left());

        let mut announcement = media_state(
            "Aviso",
            Content::Announcement {
                id: 1,
                text: "Bem-vindos",
                air: None,
                selected: false,
            },
        );
        announcement.output_aspect = aspect;
        announcement.frame_px = frame;
        let announced = drive(724.0, "pt-BR", &announcement, |_| None);
        assert!(announced.places.card.width() <= NOTICE_MAX_W + 0.5);
        assert!(announced.places.card.height() > 1.0);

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
        assert_eq!(
            deck_out.places.stage.width(),
            0.0,
            "a deck has no preview stage"
        );
        assert_eq!(deck_out.places.cards.len(), 2);
        assert!((deck_out.places.cards[0].width() - deck_out.places.cards[1].width()).abs() < 0.5);
        let pad = patmos_kit::space::XS;
        let picture_w = deck_out.places.cards[0].width() - pad * 2.0;
        let picture_h = deck_out.places.cards[0].height() - pad * 2.0;
        assert!((picture_w / picture_h - aspect).abs() < 0.02);
        assert!((deck_out.places.drop_slot.width() - deck_out.places.cards[0].width()).abs() < 0.5);

        let hovered = drive(724.0, "pt-BR", &deck_state, |_| None);
        assert_eq!(
            hovered.places.cards[0].width(),
            deck_out.places.cards[0].width()
        );
    }

    #[test]
    fn the_grid_scrolls_under_the_header_at_both_window_sizes() {
        use super::super::shell::{Busy, Centre, OpenItem, Visibility, regions};
        use super::super::window_metrics::{SizeChoice, window_metrics};
        let presets = presets();
        let cards: Vec<_> = (0..40)
            .map(|index| card(Swatch::Pending, index == 2, false))
            .collect();
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            let mut seen = Vec::new();
            for lang in ["pt-BR", "en"] {
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                patmos_kit::scroll_probe_reset(&ctx);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let laid = regions(
                    window,
                    Visibility {
                        panel: true,
                        live_monitor: true,
                        strip: true,
                        graph: false,
                        fundos: true,
                        fundos_rows: 1,
                        preview: false,
                    },
                    metrics,
                    Centre {
                        open: OpenItem::Deck,
                        busy: Busy::None,
                        page: false,
                        fundos_expanded: false,
                    },
                );
                let tr = Tr::new(lang);
                let state = deck(&cards, &presets, 200);
                let mut out = None;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(window),
                        ..Default::default()
                    },
                    |ui| {
                        out = Some(show(ui, laid.viewer, metrics, true, &tr, &state));
                    },
                )
                .drop_without_applying_deltas();
                let out = out.expect("viewer");
                let over = patmos_kit::scroll_overflow(&ctx);
                assert!(over > 0.0, "{w}x{h} {lang} scrolls, overflow {over}");
                assert!(laid.viewer.top() + 0.5 >= laid.header.bottom());
                assert!(!out.places.cards.is_empty());
                let first = out.places.cards[0].top();
                let inset = laid.viewer.top() + metrics.space(patmos_kit::space::LG);
                // A fractional scale lands the inset on a half point; the scroll area rounds
                // that to the next pixel. One point still shows the grid starts at the top.
                assert!(
                    (first - inset).abs() < 1.0,
                    "{w}x{h} {lang}: first card {first}, inset {inset}"
                );
                let height = out.places.cards[0].height();
                let width = out.places.cards[0].width();
                for (i, card) in out.places.cards.iter().enumerate() {
                    assert!(card.top() + 0.5 >= laid.header.bottom(), "{card:?}");
                    assert!((card.height() - height).abs() < 0.5);
                    assert!((card.width() - width).abs() < 0.5);
                    for other in out.places.cards.iter().skip(i + 1) {
                        assert!(!card.intersects(*other), "{card:?} overlaps {other:?}");
                    }
                }
                seen.push(out.places.cards);
            }
            assert_eq!(seen[0], seen[1], "{w}x{h} pt and en");
        }
    }

    #[test]
    fn the_transport_keeps_its_rows_and_a_long_announcement_wraps() {
        use super::super::shell::{Busy, Centre, OpenItem, Visibility, regions};
        use super::super::window_metrics::{SizeChoice, window_metrics};
        let controls = transport::State {
            target: Some(transport::Target {
                item: patmos_library::ItemId(3),
                live: true,
                paused: false,
                ready: true,
                position_ms: 83_000,
                duration_ms: 250_000,
                end: patmos_library::VideoEnd::Background,
                volume: 80,
            }),
            busy: Busy::None,
            recording: false,
        };
        let long = "Retiro de jovens de 10 a 12 de janeiro, no sítio da igreja. Inscrições na \
            recepção até domingo; vagas limitadas. Youth retreat on 10–12 January, at the \
            church's farm. Sign up at the welcome desk by Sunday; places are limited.";
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            let mut video_rows = Vec::new();
            let mut notice_widths = Vec::new();
            for lang in ["pt-BR", "en"] {
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                patmos_kit::scroll_probe_reset(&ctx);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let laid = regions(
                    window,
                    Visibility {
                        panel: true,
                        live_monitor: true,
                        strip: true,
                        graph: false,
                        fundos: true,
                        fundos_rows: 1,
                        preview: false,
                    },
                    metrics,
                    Centre {
                        open: OpenItem::Video,
                        busy: Busy::None,
                        page: false,
                        fundos_expanded: false,
                    },
                );
                let tr = Tr::new(lang);
                let video = media_state("Vinheta", video_content(controls, false, false));
                let mut out = None;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(window),
                        ..Default::default()
                    },
                    |ui| out = Some(show(ui, laid.viewer, metrics, true, &tr, &video)),
                )
                .drop_without_applying_deltas();
                let out = out.expect("video");
                let transport = &out.places.transport;
                assert!(
                    (transport.play.top() - transport.pause.top()).abs() < 0.5
                        && (transport.pause.top() - transport.restart.top()).abs() < 0.5,
                    "{w}x{h} {lang}: the buttons share a row"
                );
                assert!(transport.seek.top() >= transport.play.bottom() - 0.5);
                assert!(transport.volume.top() >= transport.seek.bottom() - 0.5);
                assert!(transport.caption.top() >= transport.volume.bottom() - 0.5);
                assert!(out.places.card.contains_rect(transport.play));
                assert!(out.places.card.contains_rect(transport.caption));
                assert!(out.places.stage.right() <= transport.play.left());
                assert!(
                    patmos_kit::scroll_overflow(&ctx) <= 0.0,
                    "{w}x{h} {lang}: the transport does not scroll"
                );
                video_rows.push((transport.play.top(), transport.caption.bottom()));

                let notice = media_state(
                    "Aviso",
                    Content::Announcement {
                        id: 5,
                        text: long,
                        air: None,
                        selected: true,
                    },
                );
                let mut announced = None;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(window),
                        ..Default::default()
                    },
                    |ui| {
                        announced = Some(show(ui, laid.viewer, metrics, true, &tr, &notice));
                    },
                )
                .drop_without_applying_deltas();
                let announced = announced.expect("announcement");
                let limit = metrics.px(NOTICE_MAX_W);
                assert!(announced.places.card.width() <= limit + 0.5);
                assert!(announced.places.card.right() <= laid.viewer.right() + 0.5);
                assert!(
                    announced.places.card.height()
                        > metrics.px(patmos_kit::TextRole::Title.size()) * 2.0
                );
                assert!(
                    patmos_kit::scroll_overflow(&ctx) <= 0.0,
                    "{w}x{h} {lang}: the announcement does not scroll"
                );
                notice_widths.push(announced.places.card.width());
            }
            assert_eq!(video_rows[0], video_rows[1], "{w}x{h} pt and en");
            assert!((notice_widths[0] - notice_widths[1]).abs() < 0.5);
        }
    }
}
