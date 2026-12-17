//! A media row opened in the centre: a video with its controls, an image, or a deck's slides.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never names the application
//! type. The rules a deck grid follows ([`grid`], [`zoom_step`], [`card_rects`]) are pure
//! functions, so they are tested without a window.
//!
//! A deck is a grid of 16:9 cards under the header. A click is [`Intent::Slide`]; the app
//! decides select or on air. A video shows its large thumbnail, or the playing frame when it
//! is live (the frame returns the stage rectangle, and the caller paints the output in it).
//! The bottom of the viewer is a control bar for a video, an image or an announcement.

use super::centre::{BADGE_H, LINE_H, LIVE_STROKE};
use crate::i18n::Tr;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use patmos_kit::ThemeExt;
use patmos_kit::{self, Icon, Metrics, TextRole, radius, space};

use super::RUN_KIND_W;
use super::purpose::{Purpose, PurposeExt};
use super::run_order::{Kind, Swatch, kind_icon, paint_swatch};
use super::transport;

/// How opaque the card dragged by the pointer is drawn.
const DECK_GHOST_OPACITY: f32 = 0.7;
/// The live or previewed outline on a single image.
const STAGE_OUTLINE: f32 = 2.0;
/// "Remover imagem" on a card. The row stays this wide in either language.
const REMOVE_MENU_W: f32 = 200.0;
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
/// The narrowest deck card at the default zoom, at scale 1. That zoom is 100%.
pub(crate) const DECK_MIN_W: f32 = 200.0;
/// The number chip on a deck card, at scale 1.
pub(crate) const NUMBER_W: f32 = 22.0;
/// One dash of the add tile's outline, at scale 1.
pub(crate) const DASH: f32 = 4.0;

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
    /// The file's encaixe. The item menu reads it (ticket 06); the grid does not.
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
    /// The item menu sends this (ticket 06). The deck grid no longer does.
    #[allow(dead_code)]
    RenameDeck(i64),
    /// A double click on the title.
    Rename,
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
    /// The title text, to the left of the viewer's own controls.
    pub name: Rect,
    pub stage: Rect,
    pub controls: Rect,
    pub grid: Rect,
    pub cards: Vec<Rect>,
    /// The add tile, where a dropped file would append. Empty when the centre is not a deck.
    pub drop_slot: Rect,
    /// "Remover imagem", while that menu is open.
    pub remove_item: Option<Rect>,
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
    if let Content::Deck(deck) = &state.content {
        show_deck(&mut child, rect, metrics, tr, deck, &mut out);
        if !enabled {
            out.intents.clear();
        }
        return out;
    }
    let pad = metrics.px(patmos_kit::space::MD);
    let gap = metrics.px(patmos_kit::space::SM);
    let bar_h = match &state.content {
        Content::Video { .. } => {
            transport::height(&child, metrics, tr, (rect.width() - pad * 2.0).max(0.0))
                + metrics.space(patmos_kit::space::SM) * 2.0
                + metrics.px(ENCAIXE_ROW_H)
        }
        Content::Deck(_) => 0.0,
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
    let right = title.right();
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
        Content::Deck(_) => {}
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

/// A deck fills the centre under the header: a scrolling grid, and no control bar.
fn show_deck(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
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
    deck_grid(ui, grid, metrics, tr, deck, out);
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

fn deck_grid(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    deck: &DeckIn<'_>,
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
        let card_h = (card_w - pad * 2.0).max(0.0) * 9.0 / 16.0 + pad * 2.0;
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
            paint_deck_card(
                ui,
                metrics,
                tr,
                rect,
                index,
                data,
                dragging == Some(index),
                drop_target == Some(index) && dragging != Some(index),
            );
            rects_seen.push(rect);
            remove_menu(ui, metrics, tr, deck, index, &response, &mut intents, out);
            if response.drag_started() {
                now_dragging = Some(index);
            }
            if response.drag_stopped() {
                released = Some((index, pointer.unwrap_or(rect.center())));
            }
            // A right click opens the menu and is not a slide. `clicked` is the primary button.
            if !response.secondary_clicked() && response.double_clicked() {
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
            paint_card_ghost(ui, metrics, tr, *from, pos, index, data);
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

/// "Remover imagem". A right click opens it; the click that opened it is not a slide.
/// The last image of a deck stays: the row is there and does not report a press.
#[allow(clippy::too_many_arguments)]
fn remove_menu(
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
    let theme = ui.theme();
    let label = tr.t("deck-remove-image");
    let shown = patmos_kit::Menu::new(REMOVE_MENU_W).show(popup, metrics, &theme, |body| {
        let pressed = body
            .item(&label)
            .danger(true)
            .enabled(deck.cards.len() > 1)
            .show();
        (pressed.rect, pressed.intent.is_some())
    });
    if let Some(shown) = shown {
        out.places.remove_item = Some(shown.inner.0);
        if shown.inner.1 {
            intents.push(Intent::Remove { id: deck.id, index });
        }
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
fn paint_card_ghost(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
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
    paint_deck_card(&ghost, metrics, tr, rect, index, card, false, false);
    ui.ctx().request_repaint();
}

/// A card's outline: amber 2 px when live, blue 1 px when selected, a hairline at rest.
/// A drop target changes colour only. Dragging changes the fill only.
fn paint_deck_outline(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    live: bool,
    marked: bool,
    dragged: bool,
    target: bool,
) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(radius::MD));
    let (stroke, color) = if live {
        (LIVE_STROKE, theme.emphasis)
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

#[allow(clippy::too_many_arguments)]
fn paint_deck_card(
    ui: &egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    rect: Rect,
    index: usize,
    card: &Card<'_>,
    dragged: bool,
    target: bool,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    paint_deck_outline(
        ui,
        rect,
        metrics,
        card.live,
        card.previewed || card.selected,
        dragged,
        target,
    );
    // The live stroke sits in this padding, so a live card keeps the same picture rectangle.
    let picture = rect.shrink(metrics.space(space::XS));
    let picture_radius = CornerRadius::same(metrics.radius(radius::SM));
    match &card.swatch {
        Swatch::Image(texture) => {
            ui.painter()
                .rect_filled(picture, picture_radius, Color32::BLACK);
            let size = texture.resolution_vec2();
            let inner = if size.x > 0.0 && size.y > 0.0 {
                let scale = (picture.width() / size.x).min(picture.height() / size.y);
                Rect::from_center_size(picture.center(), size * scale)
            } else {
                picture
            };
            // The same rounding as the picture. A square image would cover those corners.
            ui.painter().add(
                egui::epaint::RectShape::filled(inner, picture_radius, Color32::WHITE)
                    .with_texture(
                        texture.id(),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    ),
            );
        }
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
    if card.live {
        let corner =
            picture.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = deck_badge(ui, corner, metrics, &tr.t("song-live-tag"));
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
        assert!((picture_w / picture_h - 16.0 / 9.0).abs() < 0.02);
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
        use super::super::window_metrics::window_metrics;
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
                let metrics = window_metrics(Vec2::new(w, h));
                let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let laid = regions(
                    window,
                    Visibility {
                        panel: true,
                        live_monitor: true,
                        strip: true,
                        graph: false,
                        fundos: true,
                        preview: false,
                    },
                    metrics,
                    Centre {
                        open: OpenItem::Deck,
                        busy: Busy::None,
                        page: false,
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
}
