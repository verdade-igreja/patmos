//! Containers: [`sheet`], [`Card`], [`section_header`], [`tip`] and the placement helpers
//! [`place`] and [`Cut`].
//!
//! Every rectangle here comes from the rectangle the caller gives and from [`Metrics`], never
//! from a title, a body or a state (the Still rule). The close button of a sheet sits in the
//! same place in every sheet: the right end of the title row.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};

use super::draw;
use super::tokens::{self, PAD, RADIUS_LG, TITLE_H, TextRole, radius, size, space};
use super::{Metrics, close_button};

/// What a sheet is made of.
#[derive(Clone, Copy, Debug)]
pub struct SheetSpec<'a> {
    pub title: &'a str,
    /// Label of the red close button.
    pub close_label: &'a str,
    pub fill: egui::Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetIntent {
    Close,
}

/// Where a sheet put its parts, and what it asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetResponse {
    pub rect: Rect,
    /// The room under the title row, inside the padding.
    pub body: Rect,
    pub close: Rect,
    pub intent: Option<SheetIntent>,
}

/// Rectangles of a sheet drawn at `rect`: `(title row, close button, body)`.
pub(crate) fn sheet_parts(rect: Rect, metrics: Metrics) -> (Rect, Rect, Rect) {
    let pad = metrics.px(PAD);
    let title_row = Rect::from_min_size(rect.min, Vec2::new(rect.width(), metrics.px(TITLE_H)));
    let height = metrics.px(super::Size::Md.height());
    let width = metrics.px(tokens::CLOSE_W);
    let close = Rect::from_min_size(
        Pos2::new(
            rect.right() - pad - width,
            title_row.center().y - height * 0.5,
        ),
        Vec2::new(width, height),
    );
    let body = Rect::from_min_max(
        Pos2::new(rect.left() + pad, title_row.bottom() + pad),
        Pos2::new(rect.right() - pad, rect.bottom() - pad),
    );
    (title_row, close, body)
}

/// A bordered panel at `rect` with a title row, a close button and a body. `body` paints into
/// the child `Ui` it gets, inside the rectangle it gets; it runs before the close button is
/// drawn, so the button stays on top.
pub fn sheet<R>(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    id: impl Hash + Debug,
    spec: SheetSpec<'_>,
    body: impl FnOnce(&mut egui::Ui, Rect) -> R,
) -> (SheetResponse, R) {
    draw::in_id(ui, id, |ui| {
        // The sheet takes its own clicks, so a click inside never reaches what is behind it.
        let _ = ui.allocate_rect(rect, Sense::click_and_drag());
        let mut child = place(ui, rect, "body");
        child.spacing_mut().item_spacing = Vec2::ZERO;
        child.painter().rect(
            rect,
            egui::CornerRadius::same(metrics.radius(RADIUS_LG)),
            spec.fill,
            egui::Stroke::new(1.0, tokens::BORDER),
            egui::StrokeKind::Inside,
        );
        let (title_row, close, area) = sheet_parts(rect, metrics);
        let pad = metrics.px(PAD);
        draw::paint_text(
            &child,
            Rect::from_min_max(
                Pos2::new(rect.left() + pad, title_row.top()),
                Pos2::new(
                    (close.left() - pad).max(rect.left() + pad),
                    title_row.bottom(),
                ),
            ),
            spec.title,
            metrics.strong(TextRole::Title),
            tokens::TEXT,
            Align2::LEFT_CENTER,
        );
        child.painter().hline(
            rect.x_range(),
            title_row.bottom(),
            egui::Stroke::new(1.0, tokens::BORDER),
        );
        let inner = body(&mut child, area);
        let mut close_ui = place(&mut child, close, "close");
        let pressed = close_button(&mut close_ui, metrics, "close-button", spec.close_label);
        (
            SheetResponse {
                rect,
                body: area,
                close,
                intent: pressed.intent.map(|_| SheetIntent::Close),
            },
            inner,
        )
    })
}

/// A quiet box that groups controls: card fill, hairline border, medium radius.
#[derive(Clone, Copy, Debug, Default)]
pub struct Card {
    fill: Option<egui::Color32>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code, reason = "first callers arrive with the screen migrations")]
    pub fn fill(mut self, fill: egui::Color32) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Room inside a card at `rect`.
    pub fn inner(rect: Rect, metrics: Metrics) -> Rect {
        rect.shrink(metrics.space(space::LG))
    }

    /// Paints the card at `rect` and runs `body` in the room inside it. Returns `rect`.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        metrics: Metrics,
        rect: Rect,
        id: impl Hash + Debug,
        body: impl FnOnce(&mut egui::Ui, Rect) -> R,
    ) -> (Rect, R) {
        draw::in_id(ui, id, |ui| {
            draw::paint_control(
                ui,
                rect,
                metrics.radius(radius::MD),
                self.fill.unwrap_or(tokens::CARD),
                tokens::BORDER,
            );
            let mut child = place(ui, Self::inner(rect, metrics), "card");
            let inner = body(&mut child, Self::inner(rect, metrics));
            (rect, inner)
        })
    }
}

/// A caption over a group of controls: small semibold text in a row [`size::CAPTION_H`] high,
/// as wide as the `Ui`. Returns the row.
pub fn section_header(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    text: &str,
) -> Rect {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(draw::width_of(ui), metrics.px(size::CAPTION_H));
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        draw::paint_text(
            ui,
            rect,
            text,
            metrics.strong(TextRole::Small),
            tokens::MUTED,
            Align2::LEFT_CENTER,
        );
        rect
    })
}

/// The one tooltip: shows `text` after [`tokens::TOOLTIP_DELAY`] (set once by `apply_style`).
/// An empty text adds nothing.
#[allow(dead_code, reason = "first callers arrive with the screen migrations")]
pub fn tip(response: egui::Response, text: &str) -> egui::Response {
    if text.is_empty() {
        response
    } else {
        response.on_hover_text(text)
    }
}

/// A child `Ui` laid out top down inside `rect` and clipped to it: the one replacement for the
/// `at` helper each view used to carry.
pub fn place(ui: &mut egui::Ui, rect: Rect, salt: impl Hash + Debug) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child
}

/// Splits a rectangle from its edges. Each cut returns the piece and keeps the rest, so a view
/// reads as a list of cuts instead of hand-made `Rect::from_min_max` sums.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code, reason = "first callers arrive with the screen migrations")]
pub struct Cut {
    rest: Rect,
}

#[allow(dead_code, reason = "first callers arrive with the screen migrations")]
impl Cut {
    pub fn new(rect: Rect) -> Self {
        Self { rest: rect }
    }

    /// What is left.
    pub fn rest(self) -> Rect {
        self.rest
    }

    pub fn top(&mut self, height: f32) -> Rect {
        let height = height.clamp(0.0, self.rest.height());
        let piece = Rect::from_min_size(self.rest.min, Vec2::new(self.rest.width(), height));
        self.rest.min.y += height;
        piece
    }

    pub fn bottom(&mut self, height: f32) -> Rect {
        let height = height.clamp(0.0, self.rest.height());
        let piece = Rect::from_min_max(
            Pos2::new(self.rest.left(), self.rest.bottom() - height),
            self.rest.max,
        );
        self.rest.max.y -= height;
        piece
    }

    pub fn left(&mut self, width: f32) -> Rect {
        let width = width.clamp(0.0, self.rest.width());
        let piece = Rect::from_min_size(self.rest.min, Vec2::new(width, self.rest.height()));
        self.rest.min.x += width;
        piece
    }

    pub fn right(&mut self, width: f32) -> Rect {
        let width = width.clamp(0.0, self.rest.width());
        let piece = Rect::from_min_max(
            Pos2::new(self.rest.right() - width, self.rest.top()),
            self.rest.max,
        );
        self.rest.max.x -= width;
        piece
    }
}

/// A vertical scroll area that fills `ui`. For content long by nature (a list, lyrics); a sheet
/// whose content should fit does not scroll. In tests it records how far its content overflows,
/// see [`scroll_overflow`].
pub fn scroll_y<R>(
    ui: &mut egui::Ui,
    salt: impl std::hash::Hash + Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let out = egui::ScrollArea::vertical()
        .id_salt(salt)
        .auto_shrink([false, false])
        .show(ui, add);
    #[cfg(test)]
    {
        let over = out.content_size.y - out.inner_rect.height();
        ui.ctx().data_mut(|d| {
            let list = d.get_temp_mut_or_default::<Vec<f32>>(probe_id());
            list.push(over);
        });
    }
    out.inner
}

/// The largest overflow of the scroll areas drawn since the last [`scroll_probe_reset`], in points.
/// Zero or less means nothing scrolled.
#[cfg(test)]
pub(crate) fn scroll_overflow(ctx: &egui::Context) -> f32 {
    ctx.data(|d| {
        d.get_temp::<Vec<f32>>(probe_id())
            .unwrap_or_default()
            .into_iter()
            .fold(f32::MIN, f32::max)
    })
}

#[cfg(test)]
pub(crate) fn scroll_probe_reset(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<Vec<f32>>(probe_id()));
}

#[cfg(test)]
fn probe_id() -> egui::Id {
    egui::Id::NULL.with("scroll-probe")
}
