//! Part 03 draft: the centre drawn from a fixture, for the design screens `centre-a` and
//! `centre-b`. It paints one still frame and pushes no intents.
//!
//! What changes from today's centre (`centre/`, `viewer.rs`):
//! - One header for every kind: the kind tile, the title, the Rápido/Normal switch and "⋯".
//!   "⋯" opens the item's menu, where every item setting lives (encaixe, end action, text
//!   model, seconds per image, rename).
//! - No big preview and no graph: the slides take the whole centre, in a grid.
//! - "Publicar" is the one button that puts something on air. In Rápido a click does it and the
//!   button rests dimmed (variant A) or is not drawn (variant B).
//! - What is on air carries an amber "AO VIVO" badge and a 2 px amber outline. The selection is
//!   a 1 px blue outline.
//! - Variant A: "Publicar" sits in the header, in a slot that is always there.
//! - Variant B: "Publicar" sits on the selected card, in Normal only.

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};
use patmos_kit::{
    Button, Icon, IconButton, Metrics, Segmented, Size, TextRole, ThemeExt, Variant, Width, radius,
    size, space,
};

use super::run_order::{Kind, kind_icon};

pub(crate) const HEADER_H: f32 = 46.0;
pub(crate) const TILE: f32 = 22.0;
pub(crate) const MODE_W: f32 = 168.0;
pub(crate) const PUBLISH_W: f32 = 112.0;
/// The narrowest slide card; the grid takes as many columns as fit.
pub(crate) const SLIDE_MIN_W: f32 = 280.0;
pub(crate) const SLIDE_LINES: usize = 4;
pub(crate) const LINE_H: f32 = 19.0;
pub(crate) const HEADING_H: f32 = 18.0;
pub(crate) const DECK_MIN_W: f32 = 200.0;
pub(crate) const BADGE_H: f32 = 18.0;
pub(crate) const LIVE_STROKE: f32 = 2.0;
pub(crate) const VIDEO_THUMB_W: f32 = 320.0;
pub(crate) const IMAGE_H: f32 = 360.0;
pub(crate) const MENU_W: f32 = 264.0;
pub(crate) const MENU_ITEM_H: f32 = 28.0;
pub(crate) const NUMBER_W: f32 = 22.0;
pub(crate) const DASH: f32 = 4.0;
pub(crate) const PLAY_MARK: f32 = 28.0;
pub(crate) const TRACK_H: f32 = 6.0;
pub(crate) const KNOB_R: f32 = 6.0;
pub(crate) const VOLUME_LABEL_W: f32 = 64.0;
pub(crate) const VOLUME_W: f32 = 160.0;
pub(crate) const VOLUME_H: f32 = 4.0;
pub(crate) const VOLUME_KNOB_R: f32 = 5.0;
/// An announcement card is never wider than this, so its lines stay readable.
pub(crate) const NOTICE_MAX_W: f32 = 720.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Variant2 {
    /// "Publicar" in the header.
    Header,
    /// "Publicar" on the selected card.
    OnCard,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Slide<'a> {
    pub heading: &'a str,
    pub text: &'a str,
    pub live: bool,
    pub selected: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Body<'a> {
    Nothing,
    Song(&'a [Slide<'a>]),
    Deck {
        count: usize,
        live: Option<usize>,
        selected: Option<usize>,
    },
    Video {
        live: bool,
        paused: bool,
        /// Played share of the video, 0 to 1.
        played: f32,
        time: &'a str,
        end: &'a str,
        volume: f32,
    },
    Image {
        live: bool,
        selected: bool,
        /// Width over height.
        aspect: f32,
    },
    Announcement {
        text: &'a str,
        live: bool,
        selected: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Entry<'a> {
    /// A label, its current value (shown right, muted) and whether it opens a submenu.
    Item(&'a str, Option<&'a str>, bool),
    /// A label with a check mark.
    Check(&'a str, bool),
    Separator,
    Danger(&'a str),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Labels<'a> {
    pub publish: &'a str,
    pub live: &'a str,
    pub quick: &'a str,
    pub normal: &'a str,
    pub more: &'a str,
    pub nothing: &'a str,
    pub nothing_hint: &'a str,
    pub add_images: &'a str,
    pub volume: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Draft<'a> {
    pub variant: Variant2,
    pub kind: Option<Kind>,
    pub title: &'a str,
    /// Rápido: a click puts it on air.
    pub quick: bool,
    pub body: Body<'a>,
    pub menu: Option<&'a [Entry<'a>]>,
    pub labels: Labels<'a>,
}

pub(crate) fn show(ui: &mut egui::Ui, centre: Rect, metrics: Metrics, draft: &Draft<'_>) {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(centre, CornerRadius::ZERO, theme.surface.bg);
    let header_rect =
        Rect::from_min_size(centre.min, Vec2::new(centre.width(), metrics.px(HEADER_H)));
    let body = Rect::from_min_max(Pos2::new(centre.left(), header_rect.bottom()), centre.max)
        .shrink(metrics.space(space::LG));
    let dots = header(ui, header_rect, metrics, draft);
    let publish_on_card = draft.variant == Variant2::OnCard && !draft.quick;
    match draft.body {
        Body::Nothing => nothing(ui, body, metrics, draft),
        Body::Song(slides) => song(ui, body, metrics, draft, slides, publish_on_card),
        Body::Deck {
            count,
            live,
            selected,
        } => deck(
            ui,
            body,
            metrics,
            draft,
            count,
            live,
            selected,
            publish_on_card,
        ),
        Body::Video {
            live,
            paused,
            played,
            time,
            end,
            volume,
        } => video(
            ui,
            body,
            metrics,
            draft,
            VideoIn {
                live,
                paused,
                played,
                time,
                end,
                volume,
            },
            publish_on_card,
        ),
        Body::Image {
            live,
            selected,
            aspect,
        } => image(
            ui,
            body,
            metrics,
            draft,
            live,
            selected,
            aspect,
            publish_on_card,
        ),
        Body::Announcement {
            text,
            live,
            selected,
        } => announcement(
            ui,
            body,
            metrics,
            draft,
            text,
            live,
            selected,
            publish_on_card,
        ),
    }
    if let Some(entries) = draft.menu {
        menu(ui, dots, metrics, entries);
    }
}

/// Kind tile, title, then from the right: "⋯", "Publicar" (variant A), Rápido/Normal.
fn header(ui: &mut egui::Ui, bar: Rect, metrics: Metrics, draft: &Draft<'_>) -> Rect {
    let theme = ui.theme();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(bar.left(), bar.bottom() - 1.0),
            Vec2::new(bar.width(), 1.0),
        ),
        CornerRadius::ZERO,
        theme.border.subtle,
    );
    let pad = metrics.space(space::LG);
    let side = metrics.px(size::CONTROL);
    let gap = metrics.space(space::SM);
    let dots = Rect::from_min_size(
        Pos2::new(bar.right() - pad - side, bar.center().y - side * 0.5),
        Vec2::splat(side),
    );
    place(ui, dots, "dots", |child| {
        let _ = IconButton::new(Icon::Dots, draft.labels.more)
            .variant(Variant::Ghost)
            .on(draft.menu.is_some())
            .enabled(draft.kind.is_some())
            .show(child, metrics, "dots");
    });
    let mut right = dots.left() - gap;
    if draft.variant == Variant2::Header {
        let publish = Rect::from_min_size(
            Pos2::new(right - metrics.px(PUBLISH_W), dots.top()),
            Vec2::new(metrics.px(PUBLISH_W), side),
        );
        place(ui, publish, "publish", |child| {
            let _ = Button::new(draft.labels.publish)
                .width(Width::Fixed(PUBLISH_W))
                .enabled(draft.kind.is_some() && !draft.quick)
                .show(child, metrics, "publish");
        });
        right = publish.left() - gap;
    }
    let mode = Rect::from_min_size(
        Pos2::new(right - metrics.px(MODE_W), dots.top()),
        Vec2::new(metrics.px(MODE_W), side),
    );
    place(ui, mode, "mode", |child| {
        let labels = [draft.labels.quick, draft.labels.normal];
        let _ = patmos_kit::segmented(
            child,
            metrics,
            "mode",
            Segmented {
                labels: &labels,
                selected: usize::from(!draft.quick),
                enabled: true,
                width: MODE_W,
            },
        );
    });
    let tile = Rect::from_min_size(
        Pos2::new(bar.left() + pad, bar.center().y - metrics.px(TILE) * 0.5),
        Vec2::splat(metrics.px(TILE)),
    );
    let title_left = tile.right() + metrics.space(space::MD);
    let title = Rect::from_min_max(
        Pos2::new(title_left, bar.top()),
        Pos2::new(mode.left() - metrics.space(space::LG), bar.bottom()),
    );
    match draft.kind {
        Some(kind) => {
            ui.painter().rect_filled(
                tile,
                CornerRadius::same(metrics.radius(radius::SM)),
                theme.surface.control,
            );
            kind_icon(ui.painter(), tile, kind, theme.text.soft, metrics);
            patmos_kit::paint_text(
                ui,
                title,
                draft.title,
                metrics.strong(TextRole::Title),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
        }
        None => {
            ui.painter().rect_stroke(
                tile,
                CornerRadius::same(metrics.radius(radius::SM)),
                Stroke::new(1.0, theme.border.subtle),
                StrokeKind::Inside,
            );
            patmos_kit::paint_text(
                ui,
                title,
                draft.labels.nothing,
                metrics.strong(TextRole::Title),
                theme.text.muted,
                Align2::LEFT_CENTER,
            );
        }
    }
    dots
}

fn place(ui: &mut egui::Ui, rect: Rect, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("centre-draft", id, rect.min.x as i32, rect.min.y as i32))
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    add(&mut child);
}

/// A card's outline: amber 2 px when live, blue 1 px when only selected, a hairline at rest.
fn card(ui: &egui::Ui, rect: Rect, metrics: Metrics, live: bool, selected: bool) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(radius::MD));
    let (stroke, color) = if live {
        (LIVE_STROKE, theme.emphasis)
    } else if selected {
        (1.0, theme.accent.base)
    } else {
        (1.0, theme.border.subtle)
    };
    ui.painter().rect(
        rect,
        corner,
        theme.surface.card,
        Stroke::new(stroke, color),
        StrokeKind::Inside,
    );
}

/// The "AO VIVO" badge, its top-right corner at `corner`.
fn badge(ui: &egui::Ui, corner: Pos2, metrics: Metrics, label: &str) -> Rect {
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

/// Variant B's "Publicar" on a selected card, bottom right inside it.
fn card_publish(ui: &mut egui::Ui, card: Rect, metrics: Metrics, label: &str) {
    let w = metrics.px(PUBLISH_W);
    let h = metrics.px(size::CONTROL_SM);
    let pad = metrics.space(space::SM);
    let rect = Rect::from_min_size(
        Pos2::new(card.right() - pad - w, card.bottom() - pad - h),
        Vec2::new(w, h),
    );
    place(ui, rect, "card-publish", |child| {
        let _ = Button::new(label)
            .size(Size::Sm)
            .width(Width::Fixed(PUBLISH_W))
            .show(child, metrics, "card-publish");
    });
}

/// Columns that fit `width` with cards at least `min` wide.
fn columns(width: f32, min: f32, gap: f32) -> usize {
    (((width + gap) / (min + gap)).floor() as usize).max(1)
}

fn nothing(ui: &egui::Ui, body: Rect, metrics: Metrics, draft: &Draft<'_>) {
    let theme = ui.theme();
    patmos_kit::paint_text(
        ui,
        body,
        draft.labels.nothing_hint,
        metrics.font(TextRole::Body),
        theme.text.muted,
        Align2::CENTER_CENTER,
    );
}

fn song(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    slides: &[Slide<'_>],
    publish_on_card: bool,
) {
    let theme = ui.theme();
    let gap = metrics.space(space::MD);
    let cols = columns(body.width(), metrics.px(SLIDE_MIN_W), gap);
    let card_w = (body.width() - gap * (cols - 1) as f32) / cols as f32;
    let pad = metrics.space(space::MD);
    let card_h = pad * 2.0
        + metrics.px(HEADING_H)
        + metrics.space(space::XS)
        + metrics.px(LINE_H) * SLIDE_LINES as f32;
    for (index, slide) in slides.iter().enumerate() {
        let (row, col) = (index / cols, index % cols);
        let rect = Rect::from_min_size(
            Pos2::new(
                body.left() + col as f32 * (card_w + gap),
                body.top() + row as f32 * (card_h + gap),
            ),
            Vec2::new(card_w, card_h),
        );
        if rect.top() >= body.bottom() {
            break;
        }
        card(ui, rect, metrics, slide.live, slide.selected);
        let inner = rect.shrink(pad);
        let heading =
            Rect::from_min_size(inner.min, Vec2::new(inner.width(), metrics.px(HEADING_H)));
        patmos_kit::paint_text(
            ui,
            heading,
            slide.heading,
            metrics.strong(TextRole::Caption),
            theme.text.step,
            Align2::LEFT_CENTER,
        );
        if slide.live {
            let _ = badge(ui, heading.right_top(), metrics, draft.labels.live);
        }
        let mut y = heading.bottom() + metrics.space(space::XS);
        for line in slide.text.lines().take(SLIDE_LINES) {
            patmos_kit::paint_text(
                ui,
                Rect::from_min_size(
                    Pos2::new(inner.left(), y),
                    Vec2::new(inner.width(), metrics.px(LINE_H)),
                ),
                line,
                metrics.font(TextRole::Body),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
            y += metrics.px(LINE_H);
        }
        if publish_on_card && slide.selected && !slide.live {
            card_publish(ui, rect, metrics, draft.labels.publish);
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "a draft painter, thrown away at the freeze"
)]
fn deck(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    count: usize,
    live: Option<usize>,
    selected: Option<usize>,
    publish_on_card: bool,
) {
    let theme = ui.theme();
    let gap = metrics.space(space::MD);
    let cols = columns(body.width(), metrics.px(DECK_MIN_W), gap);
    let card_w = (body.width() - gap * (cols - 1) as f32) / cols as f32;
    let pad = metrics.space(space::XS);
    let card_h = (card_w - pad * 2.0) * 9.0 / 16.0 + pad * 2.0;
    for index in 0..=count {
        let (row, col) = (index / cols, index % cols);
        let rect = Rect::from_min_size(
            Pos2::new(
                body.left() + col as f32 * (card_w + gap),
                body.top() + row as f32 * (card_h + gap),
            ),
            Vec2::new(card_w, card_h),
        );
        if rect.top() >= body.bottom() {
            break;
        }
        if index == count {
            add_tile(ui, rect, metrics, draft.labels.add_images);
            continue;
        }
        let is_live = live == Some(index);
        let is_selected = selected == Some(index);
        card(ui, rect, metrics, is_live, is_selected);
        let picture = rect.shrink(pad + if is_live { LIVE_STROKE } else { 0.0 });
        ui.painter().rect_filled(
            picture,
            CornerRadius::same(metrics.radius(radius::SM)),
            theme.surface.control,
        );
        let number = Rect::from_min_size(
            picture.min + Vec2::splat(metrics.space(space::XS)),
            Vec2::new(metrics.px(NUMBER_W), metrics.px(BADGE_H)),
        );
        ui.painter().rect_filled(
            number,
            CornerRadius::same(metrics.radius(radius::SM)),
            theme.surface.scrim,
        );
        patmos_kit::paint_text(
            ui,
            number,
            &(index + 1).to_string(),
            metrics.strong(TextRole::Caption),
            theme.text.primary,
            Align2::CENTER_CENTER,
        );
        if is_live {
            let corner = picture.right_top()
                + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
            let _ = badge(ui, corner, metrics, draft.labels.live);
        }
        if publish_on_card && is_selected && !is_live {
            card_publish(ui, rect, metrics, draft.labels.publish);
        }
    }
}

/// The dashed tile that adds images at the end of a deck.
fn add_tile(ui: &egui::Ui, rect: Rect, metrics: Metrics, label: &str) {
    let theme = ui.theme();
    let stroke = Stroke::new(1.0, theme.border.control);
    let r = rect.shrink(0.5);
    let corners = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    let dash = metrics.px(DASH);
    let mut shapes = Vec::new();
    for pair in corners.windows(2) {
        shapes.extend(Shape::dashed_line(&[pair[0], pair[1]], stroke, dash, dash));
    }
    ui.painter().extend(shapes);
    let edge = patmos_kit::icon_size(metrics);
    let icon = Rect::from_center_size(
        rect.center() - Vec2::new(0.0, metrics.space(space::MD)),
        Vec2::splat(edge),
    );
    patmos_kit::paint_icon(ui, icon, Icon::Plus, metrics, theme.text.soft);
    patmos_kit::paint_text(
        ui,
        Rect::from_min_size(
            Pos2::new(rect.left(), icon.bottom() + metrics.space(space::XS)),
            Vec2::new(rect.width(), metrics.px(LINE_H)),
        ),
        label,
        metrics.font(TextRole::Small),
        theme.text.soft,
        Align2::CENTER_CENTER,
    );
}

#[derive(Clone, Copy)]
struct VideoIn<'a> {
    live: bool,
    paused: bool,
    played: f32,
    time: &'a str,
    end: &'a str,
    volume: f32,
}

/// The video card: the picture on the left, the transport on the right, the end action as a
/// read-only caption.
fn video(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    video: VideoIn<'_>,
    publish_on_card: bool,
) {
    let theme = ui.theme();
    let pad = metrics.space(space::MD);
    let thumb_w = metrics.px(VIDEO_THUMB_W).min(body.width() * 0.45);
    let thumb_h = thumb_w * 9.0 / 16.0;
    let rect = Rect::from_min_size(body.min, Vec2::new(body.width(), thumb_h + pad * 2.0));
    card(ui, rect, metrics, video.live, !video.live);
    let thumb = Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::new(thumb_w, thumb_h));
    ui.painter().rect_filled(
        thumb,
        CornerRadius::same(metrics.radius(radius::SM)),
        theme.surface.control,
    );
    patmos_kit::play_mark(
        ui.painter(),
        thumb.center(),
        metrics.px(PLAY_MARK),
        theme.text.soft,
    );
    if video.live {
        let corner =
            thumb.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = badge(ui, corner, metrics, draft.labels.live);
    }
    let side = metrics.px(size::CONTROL);
    let left = thumb.right() + metrics.space(space::LG);
    let right = rect.right() - pad;
    let line = |y: f32, h: f32| Rect::from_min_max(Pos2::new(left, y), Pos2::new(right, y + h));
    // Row 1: play or pause, restart, time.
    let row1 = line(thumb.top(), side);
    let play = Rect::from_min_size(row1.min, Vec2::splat(side));
    place(ui, play, "play", |child| {
        let (icon, tip) = if video.paused {
            (Icon::Play, "play")
        } else {
            (Icon::Pause, "pause")
        };
        let _ = IconButton::new(icon, tip)
            .variant(Variant::Secondary)
            .show(child, metrics, "play");
    });
    let restart = play.translate(Vec2::new(side + metrics.space(space::XS), 0.0));
    place(ui, restart, "restart", |child| {
        let _ = IconButton::new(Icon::ArrowClockwise, "restart")
            .variant(Variant::Ghost)
            .show(child, metrics, "restart");
    });
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(restart.right() + metrics.space(space::MD), row1.top()),
            row1.max,
        ),
        video.time,
        FontId::monospace(metrics.px(TextRole::Body.size())),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    // Row 2: the seek track.
    let track_y = row1.bottom() + metrics.space(space::LG);
    let track = line(track_y, metrics.px(TRACK_H));
    let corner = CornerRadius::same(metrics.radius(radius::FULL));
    ui.painter()
        .rect_filled(track, corner, theme.surface.control);
    let played = Rect::from_min_size(
        track.min,
        Vec2::new(track.width() * video.played.clamp(0.0, 1.0), track.height()),
    );
    ui.painter().rect_filled(
        played,
        corner,
        if video.live {
            theme.emphasis
        } else {
            theme.accent.base
        },
    );
    ui.painter().circle_filled(
        Pos2::new(played.right(), track.center().y),
        metrics.px(KNOB_R),
        theme.text.primary,
    );
    // Row 3: volume.
    let row3 = line(track.bottom() + metrics.space(space::LG), side);
    let label_w = metrics.px(VOLUME_LABEL_W);
    patmos_kit::paint_text(
        ui,
        Rect::from_min_size(row3.min, Vec2::new(label_w, side)),
        draft.labels.volume,
        metrics.font(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let vol = Rect::from_min_size(
        Pos2::new(
            row3.left() + label_w,
            row3.center().y - metrics.px(VOLUME_H) * 0.5,
        ),
        Vec2::new(
            metrics.px(VOLUME_W).min(row3.width() - label_w),
            metrics.px(VOLUME_H),
        ),
    );
    ui.painter().rect_filled(vol, corner, theme.surface.control);
    let level = Rect::from_min_size(vol.min, Vec2::new(vol.width() * video.volume, vol.height()));
    ui.painter().rect_filled(level, corner, theme.text.soft);
    ui.painter().circle_filled(
        Pos2::new(level.right(), vol.center().y),
        metrics.px(VOLUME_KNOB_R),
        theme.text.primary,
    );
    // Row 4: what happens at the end, read only; set in the item menu.
    let row4 = line(row3.bottom() + metrics.space(space::SM), metrics.px(LINE_H));
    patmos_kit::paint_text(
        ui,
        row4,
        video.end,
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    if publish_on_card && !video.live {
        card_publish(ui, rect, metrics, draft.labels.publish);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "a draft painter, thrown away at the freeze"
)]
fn image(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    live: bool,
    selected: bool,
    aspect: f32,
    publish_on_card: bool,
) {
    let theme = ui.theme();
    let pad = metrics.space(space::MD);
    let publish_room = if publish_on_card {
        metrics.px(size::CONTROL_SM) + metrics.space(space::SM)
    } else {
        0.0
    };
    let pic_h = metrics
        .px(IMAGE_H)
        .min(body.height() - pad * 2.0 - publish_room);
    let pic_w = pic_h * aspect;
    let card_w = (pic_w + pad * 2.0).max(metrics.px(PUBLISH_W) + pad * 2.0);
    let rect = Rect::from_min_size(
        body.min,
        Vec2::new(card_w, pic_h + pad * 2.0 + publish_room),
    );
    card(ui, rect, metrics, live, selected);
    let picture = Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::new(pic_w, pic_h));
    ui.painter().rect_filled(
        picture,
        CornerRadius::same(metrics.radius(radius::SM)),
        theme.surface.control,
    );
    if live {
        let corner =
            picture.right_top() + Vec2::new(-metrics.space(space::XS), metrics.space(space::XS));
        let _ = badge(ui, corner, metrics, draft.labels.live);
    }
    if publish_on_card && selected && !live {
        card_publish(ui, rect, metrics, draft.labels.publish);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "a draft painter, thrown away at the freeze"
)]
fn announcement(
    ui: &mut egui::Ui,
    body: Rect,
    metrics: Metrics,
    draft: &Draft<'_>,
    text: &str,
    live: bool,
    selected: bool,
    publish_on_card: bool,
) {
    let theme = ui.theme();
    let pad = metrics.space(space::LG);
    let width = body.width().min(metrics.px(NOTICE_MAX_W));
    let wrap = width - pad * 2.0;
    let galley = ui.painter().layout(
        text.to_owned(),
        metrics.font(TextRole::Title),
        theme.text.primary,
        wrap,
    );
    let badge_room = metrics.px(BADGE_H) + metrics.space(space::SM);
    let publish_room = if publish_on_card {
        metrics.px(size::CONTROL_SM) + metrics.space(space::SM)
    } else {
        0.0
    };
    let rect = Rect::from_min_size(
        body.min,
        Vec2::new(
            width,
            galley.size().y + pad * 2.0 + badge_room + publish_room,
        ),
    );
    card(ui, rect, metrics, live, selected);
    if live {
        let corner = rect.right_top() + Vec2::new(-pad, pad);
        let _ = badge(ui, corner, metrics, draft.labels.live);
    }
    ui.painter().galley(
        rect.min + Vec2::new(pad, pad + badge_room),
        galley,
        theme.text.primary,
    );
    if publish_on_card && selected && !live {
        card_publish(ui, rect, metrics, draft.labels.publish);
    }
}

/// The item menu, open under the header's "⋯".
fn menu(ui: &egui::Ui, dots: Rect, metrics: Metrics, entries: &[Entry<'_>]) {
    let theme = ui.theme();
    let item_h = metrics.px(MENU_ITEM_H);
    let pad = metrics.space(space::XS);
    let sep_h = metrics.space(space::XS) * 2.0 + 1.0;
    let height = pad * 2.0
        + entries
            .iter()
            .map(|entry| match entry {
                Entry::Separator => sep_h,
                _ => item_h,
            })
            .sum::<f32>();
    let panel = Rect::from_min_size(
        Pos2::new(
            dots.right() - metrics.px(MENU_W),
            dots.bottom() + metrics.space(space::XXS),
        ),
        Vec2::new(metrics.px(MENU_W), height),
    );
    ui.painter().rect(
        panel,
        CornerRadius::same(metrics.radius(radius::MD)),
        theme.surface.card,
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Inside,
    );
    let mark_w = metrics.px(size::ICON) + metrics.space(space::SM);
    let left = panel.left() + metrics.space(space::MD);
    let right = panel.right() - metrics.space(space::MD);
    let mut y = panel.top() + pad;
    for entry in entries {
        let row = Rect::from_min_max(Pos2::new(left, y), Pos2::new(right, y + item_h));
        let text = Rect::from_min_max(Pos2::new(left + mark_w, row.top()), row.max);
        match *entry {
            Entry::Item(label, value, sub) => {
                patmos_kit::paint_text(
                    ui,
                    text,
                    label,
                    metrics.font(TextRole::Body),
                    theme.text.primary,
                    Align2::LEFT_CENTER,
                );
                let mut value_right = row.right();
                if sub {
                    let edge = metrics.px(size::ICON_SM);
                    let caret = Rect::from_min_size(
                        Pos2::new(row.right() - edge, row.center().y - edge * 0.5),
                        Vec2::splat(edge),
                    );
                    patmos_kit::paint_icon(ui, caret, Icon::CaretRight, metrics, theme.text.soft);
                    value_right = caret.left() - metrics.space(space::SM);
                }
                if let Some(value) = value {
                    patmos_kit::paint_text(
                        ui,
                        Rect::from_min_max(
                            Pos2::new(row.center().x, row.top()),
                            Pos2::new(value_right, row.bottom()),
                        ),
                        value,
                        metrics.font(TextRole::Small),
                        theme.text.muted,
                        Align2::RIGHT_CENTER,
                    );
                }
                y += item_h;
            }
            Entry::Check(label, on) => {
                if on {
                    let edge = metrics.px(size::ICON);
                    let mark = Rect::from_min_size(
                        Pos2::new(left, row.center().y - edge * 0.5),
                        Vec2::splat(edge),
                    );
                    patmos_kit::paint_icon(ui, mark, Icon::Check, metrics, theme.text.primary);
                }
                patmos_kit::paint_text(
                    ui,
                    text,
                    label,
                    metrics.font(TextRole::Body),
                    theme.text.primary,
                    Align2::LEFT_CENTER,
                );
                y += item_h;
            }
            Entry::Separator => {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(panel.left() + pad, y + metrics.space(space::XS)),
                        Vec2::new(panel.width() - pad * 2.0, 1.0),
                    ),
                    CornerRadius::ZERO,
                    theme.border.subtle,
                );
                y += sep_h;
            }
            Entry::Danger(label) => {
                patmos_kit::paint_text(
                    ui,
                    text,
                    label,
                    metrics.font(TextRole::Body),
                    theme.tones.danger.fill,
                    Align2::LEFT_CENTER,
                );
                y += item_h;
            }
        }
    }
}
