//! Part 04 draft: the right column (Programa, Próximo) and the Fundos strip, drawn from a
//! fixture for the design screen `monitors`. It paints one still frame and pushes no intents.
//! The pictures are painted by the caller, through `paint`.
//!
//! What changes from today (`monitors.rs`, `shell.rs`, `backgrounds.rs`), per the session
//! (`docs/design/04-monitors/session.md`):
//! - Programa has no pill. Its 2 px amber outline is on only while something is on the output and
//!   the projector is open; otherwise the outline is neutral. A closed projector dims the picture
//!   and says "Projeção desligada · F7".
//! - What is cleared (Preto, Sem texto, Sem fundo) is a badge in the heading row, on the
//!   `warm_fill` / `black_text` pair. Frozen is a notice in the row under the picture, on the same
//!   pair.
//! - The row under Programa names the background ("Fundo: …") on the left and Auto's state on the
//!   right; while Auto runs, a thin bar sits at the top of that row. The row is always reserved.
//! - Próximo is two thirds of Programa's width, and says why when it is empty.
//! - The strip keeps its place under the centre. Its header loses the encaixe buttons (they are in
//!   the tile's menu). A tile goes on air by the centre's rule. The tile whose background is on the
//!   output has the amber outline; while the output is black or the background hidden it is
//!   neutral and says so. A video tile shows its frame with a small "▶" mark.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Icon, IconButton, Metrics, Segmented, Size, TextRole, ThemeExt, Variant, Width, size,
    space,
};

use super::centre_design::{Entry, MENU_W, menu_at, menu_height};

/// The heading row over each picture, at scale 1.
pub(crate) const HEADING_H: f32 = 22.0;
/// The row under Programa: the background and Auto, or the frozen notice.
pub(crate) const INFO_H: f32 = 22.0;
/// Auto's time bar, at the top of the info row.
pub(crate) const AUTO_BAR_H: f32 = 3.0;
/// Próximo's width against Programa's.
pub(crate) const NEXT_RATIO: f32 = 2.0 / 3.0;
/// The live outline.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// A badge or notice pill's height.
pub(crate) const PILL_H: f32 = 18.0;

/// What the row under Programa says about Auto.
#[derive(Clone, Copy)]
pub(crate) enum Auto<'a> {
    Off,
    /// The part of the time still left, and its label ("Auto · 6 s").
    Running(f32, &'a str),
    /// Auto waits for the operator ("Auto aguardando · aperte →").
    Waiting(&'a str),
}

pub(crate) struct Column<'a> {
    pub program: &'a str,
    pub next: &'a str,
    /// Something is on the output and the projector is open.
    pub live: bool,
    /// What is cleared, when something is.
    pub badge: Option<&'a str>,
    /// Over Programa's picture: nothing on air, the projector closed, black.
    pub caption: Option<&'a str>,
    /// The projector is closed: the picture is dimmed.
    pub dim: bool,
    /// "Fundo: …", when a background is chosen.
    pub background: Option<&'a str>,
    pub auto: Auto<'a>,
    /// Takes the info row while the output is frozen.
    pub frozen: Option<&'a str>,
    /// Over Próximo's picture when nothing follows.
    pub next_caption: Option<&'a str>,
}

/// Which picture `paint` is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Picture {
    Program,
    Next,
}

/// The right column.
pub(crate) fn column(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    col: &Column<'_>,
    paint: &dyn Fn(&egui::Ui, Rect, Picture),
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.bg);
    let pad = metrics.space(space::MD);
    let left = rect.left() + pad;
    let width = rect.width() - pad * 2.0;
    let mut y = rect.top() + pad;

    let heading = Rect::from_min_size(Pos2::new(left, y), Vec2::new(width, metrics.px(HEADING_H)));
    patmos_kit::paint_text(
        ui,
        heading,
        col.program,
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    if let Some(badge) = col.badge {
        let w = text_w(ui, badge, metrics) + metrics.space(space::SM) * 2.0;
        let pill = Rect::from_min_size(
            Pos2::new(
                heading.right() - w,
                heading.center().y - metrics.px(PILL_H) * 0.5,
            ),
            Vec2::new(w, metrics.px(PILL_H)),
        );
        paint_pill(ui, pill, metrics, badge, theme.warm_fill, theme.black_text);
    }
    y = heading.bottom() + metrics.space(space::SM);

    let picture = Rect::from_min_size(
        Pos2::new(left, y),
        Vec2::new(width, (width * 9.0 / 16.0).round()),
    );
    paint(ui, picture, Picture::Program);
    if col.dim {
        ui.painter()
            .rect_filled(picture, 0, theme.surface.bg.gamma_multiply(0.9));
    }
    if let Some(caption) = col.caption {
        paint_caption(ui, picture, metrics, caption);
    }
    if col.live {
        ui.painter().rect_stroke(
            picture.expand(1.0),
            0,
            Stroke::new(LIVE_STROKE, theme.emphasis),
            StrokeKind::Outside,
        );
    } else {
        ui.painter().rect_stroke(
            picture,
            0,
            Stroke::new(1.0, theme.border.control),
            StrokeKind::Outside,
        );
    }
    y = picture.bottom() + metrics.space(space::SM);

    let info = Rect::from_min_size(Pos2::new(left, y), Vec2::new(width, metrics.px(INFO_H)));
    info_row(ui, info, metrics, col);
    y = info.bottom() + metrics.space(space::LG);

    let heading = Rect::from_min_size(Pos2::new(left, y), Vec2::new(width, metrics.px(HEADING_H)));
    patmos_kit::paint_text(
        ui,
        heading,
        col.next,
        metrics.strong(TextRole::Body),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    y = heading.bottom() + metrics.space(space::SM);
    let next_w = (width * NEXT_RATIO).round();
    let next = Rect::from_min_size(
        Pos2::new(left, y),
        Vec2::new(next_w, (next_w * 9.0 / 16.0).round()),
    );
    if next.bottom() > rect.bottom() {
        return;
    }
    paint(ui, next, Picture::Next);
    if let Some(caption) = col.next_caption {
        paint_caption(ui, next, metrics, caption);
    }
    ui.painter().rect_stroke(
        next,
        0,
        Stroke::new(1.0, theme.border.subtle),
        StrokeKind::Outside,
    );
}

/// The background and Auto, or the frozen notice. Always reserved, so nothing moves.
fn info_row(ui: &egui::Ui, row: Rect, metrics: Metrics, col: &Column<'_>) {
    let theme = ui.theme();
    if let Some(frozen) = col.frozen {
        paint_pill(ui, row, metrics, frozen, theme.warm_fill, theme.black_text);
        return;
    }
    let bar_h = metrics.px(AUTO_BAR_H);
    let text = Rect::from_min_max(Pos2::new(row.left(), row.top() + bar_h), row.max);
    if let Auto::Running(left, _) = col.auto {
        let track = Rect::from_min_size(row.min, Vec2::new(row.width(), bar_h));
        ui.painter().rect_filled(track, 0, theme.surface.control);
        let fill = Rect::from_min_size(
            row.min,
            Vec2::new(row.width() * left.clamp(0.0, 1.0), bar_h),
        );
        ui.painter().rect_filled(fill, 0, theme.accent.base);
    }
    let (auto, strong) = match col.auto {
        Auto::Off => ("", false),
        Auto::Running(_, label) => (label, false),
        Auto::Waiting(label) => (label, true),
    };
    let auto_w = if auto.is_empty() {
        0.0
    } else {
        text_w(ui, auto, metrics) + metrics.space(space::SM)
    };
    if let Some(background) = col.background {
        let room = (text.width() - auto_w - metrics.space(space::SM)).max(0.0);
        let fitted = patmos_kit::ellipsize(ui, background, metrics.font(TextRole::Small), room);
        patmos_kit::paint_text(
            ui,
            text,
            &fitted,
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    }
    if !auto.is_empty() {
        patmos_kit::paint_text(
            ui,
            text,
            auto,
            if strong {
                metrics.strong(TextRole::Small)
            } else {
                metrics.font(TextRole::Small)
            },
            if strong {
                theme.text.primary
            } else {
                theme.text.soft
            },
            Align2::RIGHT_CENTER,
        );
    }
}

/// One background tile.
#[derive(Clone, Copy)]
pub(crate) struct Tile<'a> {
    pub name: &'a str,
    pub video: bool,
    /// Its background is the one chosen for the output.
    pub on_air: bool,
    /// Chosen, but the output is black or the background hidden.
    pub hidden: bool,
    /// Selected with the switch off: the next click or Enter puts it on air.
    pub selected: bool,
}

pub(crate) struct Strip<'a> {
    pub heading: &'a str,
    pub playlist: &'a str,
    pub images: &'a str,
    pub videos: &'a str,
    pub on_videos: bool,
    pub tiles: &'a [Tile<'a>],
    /// " · escondido": after the name of a chosen tile that is not seen.
    pub hidden: &'a str,
    /// The tile whose context menu is open, and its entries.
    pub menu: Option<(usize, &'a [Entry<'a>])>,
}

/// The Fundos strip under the centre.
pub(crate) fn strip(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    strip: &Strip<'_>,
    paint: &dyn Fn(&egui::Painter, Rect, usize),
) {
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
    let pad = metrics.space(space::MD);
    let gap = metrics.space(space::SM);
    let inner = rect.shrink(pad);
    let head = Rect::from_min_size(
        inner.min,
        Vec2::new(inner.width(), metrics.px(size::CONTROL)),
    );
    let wide = rect.width() / metrics.scale >= 1000.0;
    let (label_w, playlist_w, kind_w) = if wide {
        (120.0, 160.0, 200.0)
    } else {
        (104.0, 96.0, 136.0)
    };
    let mut row = at(ui, head, "draft-fundos-head");
    let _ = IconButton::new(Icon::CaretDown, strip.heading)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut row, metrics, "draft-fundos-fold");
    row.add_space(gap);
    patmos_kit::paint_text(
        &row,
        Rect::from_min_size(
            row.cursor().min,
            Vec2::new(metrics.px(label_w), head.height()),
        ),
        strip.heading,
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    row.add_space(metrics.px(label_w));
    let _ = Button::new(strip.playlist)
        .size(Size::Sm)
        .width(Width::Fixed(playlist_w))
        .icon(Icon::CaretDown)
        .show(&mut row, metrics, "draft-fundos-playlist");
    row.add_space(gap);
    let labels = [strip.images, strip.videos];
    let _ = patmos_kit::segmented(
        &mut row,
        metrics,
        "draft-fundos-kind",
        Segmented {
            labels: &labels,
            selected: usize::from(strip.on_videos),
            enabled: true,
            width: kind_w,
        },
    );

    let top = head.bottom() + gap;
    let tiles = Rect::from_min_max(Pos2::new(inner.left(), top), inner.max);
    let caption = metrics.px(size::CAPTION_H);
    let picture_h = tiles.height() - caption;
    if picture_h <= 1.0 {
        return;
    }
    let tile_w = picture_h * 16.0 / 9.0;
    let clip = ui.painter().with_clip_rect(tiles);
    let mut menu_anchor = None;
    for (index, tile) in strip.tiles.iter().enumerate() {
        let x = tiles.left() + index as f32 * (tile_w + gap);
        if x >= tiles.right() {
            break;
        }
        let picture = Rect::from_min_size(Pos2::new(x, tiles.top()), Vec2::new(tile_w, picture_h));
        paint(&clip, picture, index);
        if tile.video {
            let chip = Rect::from_min_size(
                picture.min + Vec2::splat(metrics.space(space::XS)),
                Vec2::new(metrics.px(PILL_H) * 1.2, metrics.px(PILL_H)),
            );
            clip.rect_filled(
                chip,
                metrics.radius(patmos_kit::radius::SM),
                theme.surface.scrim,
            );
            clip.text(
                chip.center(),
                Align2::CENTER_CENTER,
                "▶",
                metrics.font(TextRole::Small),
                theme.text.primary,
            );
        }
        let seen = tile.on_air && !tile.hidden;
        let (stroke, colour) = if seen {
            (LIVE_STROKE, theme.emphasis)
        } else if tile.selected {
            (1.0, theme.accent.base)
        } else if tile.on_air {
            (1.0, theme.border.control)
        } else {
            (1.0, theme.border.subtle)
        };
        clip.rect_stroke(
            picture,
            metrics.radius(patmos_kit::radius::SM),
            Stroke::new(stroke, colour),
            StrokeKind::Inside,
        );
        let name_rect = Rect::from_min_size(
            Pos2::new(picture.left(), picture.bottom()),
            Vec2::new(tile_w, caption),
        );
        let name = if tile.on_air && tile.hidden {
            format!("{}{}", tile.name, strip.hidden)
        } else {
            tile.name.to_owned()
        };
        let fitted = patmos_kit::ellipsize(ui, &name, metrics.font(TextRole::Small), tile_w);
        clip.text(
            name_rect.left_center(),
            Align2::LEFT_CENTER,
            fitted,
            metrics.font(TextRole::Small),
            if seen {
                theme.emphasis
            } else {
                theme.text.soft
            },
        );
        if strip.menu.is_some_and(|(at, _)| at == index) {
            menu_anchor = Some(picture);
        }
    }
    if let (Some(picture), Some((_, entries))) = (menu_anchor, strip.menu) {
        // The strip is at the foot of the window, so the menu opens upward from the tile.
        let height = menu_height(metrics, entries);
        let min = Pos2::new(
            picture.center().x.min(rect.right() - metrics.px(MENU_W)),
            picture.center().y - height,
        );
        menu_at(ui, min, metrics, entries);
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

fn text_w(ui: &egui::Ui, text: &str, metrics: Metrics) -> f32 {
    ui.painter()
        .layout_no_wrap(
            text.to_owned(),
            metrics.strong(TextRole::Small),
            ui.theme().text.primary,
        )
        .size()
        .x
}

fn paint_pill(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    text: &str,
    fill: egui::Color32,
    ink: egui::Color32,
) {
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
        fill,
    );
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        metrics.strong(TextRole::Small),
        ink,
        Align2::CENTER_CENTER,
    );
}

/// A caption in the middle of a picture, on the scrim.
fn paint_caption(ui: &egui::Ui, picture: Rect, metrics: Metrics, text: &str) {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Body);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, theme.text.primary);
    let pad = metrics.space(space::SM);
    let back = Rect::from_center_size(picture.center(), galley.size() + Vec2::new(pad * 2.0, pad));
    ui.painter().rect_filled(
        back,
        CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
        theme.surface.scrim,
    );
    ui.painter().galley(
        back.center() - galley.size() / 2.0,
        galley,
        theme.text.primary,
    );
}
