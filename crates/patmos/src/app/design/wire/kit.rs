//! Drawing primitives for the wireframes: painted only, at scale 1, in theme colours.
//!
//! A wireframe says where things go and what they say, not how they react, so nothing here
//! senses input. Real screens use `patmos-kit` widgets; these shapes only stand in for them.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2};
use patmos_kit::{Metrics, TextRole, Theme, ThemeExt, radius, space};

pub(super) fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
}

/// The look a control stands for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// Ghost: text only, no outline at rest.
    Ghost,
    /// Plain: `surface.control` with an outline.
    Plain,
    /// The one primary action of a region: blue fill.
    Primary,
    /// A lit choice (selected segment, toggle on): blue outline and text.
    Chosen,
    /// On the output: amber.
    Live,
}

/// The state of a card.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Rest,
    Selected,
    Live,
}

pub(super) struct Wf<'a> {
    pub ui: &'a egui::Ui,
    pub t: Theme,
    pub m: Metrics,
    /// Numbered notes drawn last, so they sit over everything.
    notes: Vec<(Pos2, u8)>,
}

impl<'a> Wf<'a> {
    pub fn new(ui: &'a egui::Ui) -> Self {
        Self {
            ui,
            t: ui.theme(),
            m: Metrics::new(1.0),
            notes: Vec::new(),
        }
    }

    fn p(&self) -> &egui::Painter {
        self.ui.painter()
    }

    pub fn font(&self, role: TextRole) -> FontId {
        self.m.font(role)
    }

    pub fn strong(&self, role: TextRole) -> FontId {
        self.m.strong(role)
    }

    // ---- surfaces

    pub fn fill(&self, rect: Rect, color: Color32) {
        self.p().rect_filled(rect, 0, color);
    }

    pub fn panel(&self, rect: Rect) {
        self.fill(rect, self.t.surface.panel);
    }

    /// A card: `surface.card`, 1 px outline in the colour of its mark.
    pub fn card(&self, rect: Rect, mark: Mark) {
        let (stroke, width) = match mark {
            Mark::Rest => (self.t.border.subtle, 1.0),
            Mark::Selected => (self.t.accent.base, 1.0),
            Mark::Live => (self.t.emphasis, 2.0),
        };
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::MD), self.t.surface.card);
        self.p().rect_stroke(
            rect,
            CornerRadius::same(radius::MD),
            Stroke::new(width, stroke),
            egui::StrokeKind::Inside,
        );
    }

    pub fn outline(&self, rect: Rect, color: Color32, width: f32, round: u8) {
        self.p().rect_stroke(
            rect,
            CornerRadius::same(round),
            Stroke::new(width, color),
            egui::StrokeKind::Inside,
        );
    }

    pub fn hline(&self, x0: f32, x1: f32, y: f32) {
        self.p().line_segment(
            [Pos2::new(x0, y + 0.5), Pos2::new(x1, y + 0.5)],
            Stroke::new(1.0, self.t.border.subtle),
        );
    }

    pub fn vline(&self, x: f32, y0: f32, y1: f32) {
        self.p().line_segment(
            [Pos2::new(x + 0.5, y0), Pos2::new(x + 0.5, y1)],
            Stroke::new(1.0, self.t.border.subtle),
        );
    }

    /// A dashed outline with a centred label: where something is added or dropped.
    pub fn dashed(&self, rect: Rect, label: &str) {
        let c = self.t.border.control;
        let pts = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.left_top(),
        ];
        self.p().extend(egui::Shape::dashed_line(
            &pts,
            Stroke::new(1.0, c),
            5.0,
            4.0,
        ));
        self.text_in(
            rect,
            label,
            self.strong(TextRole::Small),
            self.t.text.soft,
            Align2::CENTER_CENTER,
        );
    }

    /// A picture placeholder: a soft fill with a cross, and an optional name under it.
    pub fn picture(&self, rect: Rect, tone: u8) {
        let fill = if tone.is_multiple_of(2) {
            self.t.surface.control
        } else {
            self.t.surface.hover
        };
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::SM), fill);
        let s = Stroke::new(1.0, self.t.border.subtle);
        let inner = rect.shrink(1.0);
        self.p()
            .line_segment([inner.left_top(), inner.right_bottom()], s);
        self.p()
            .line_segment([inner.right_top(), inner.left_bottom()], s);
    }

    /// A 16:9 picture with a slide's text over it, as the output would look.
    pub fn slide(&self, rect: Rect, lines: &[&str], role: TextRole) {
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::SM), self.t.surface.keycap);
        let font = self.strong(role);
        let lh = font.size * 1.3;
        let top = rect.center().y - lh * lines.len() as f32 / 2.0;
        for (i, line) in lines.iter().enumerate() {
            self.p().text(
                Pos2::new(rect.center().x, top + lh * (i as f32 + 0.5)),
                Align2::CENTER_CENTER,
                *line,
                font.clone(),
                self.t.text.primary,
            );
        }
    }

    // ---- text

    pub fn text(&self, pos: Pos2, s: &str, font: FontId, color: Color32) -> Rect {
        self.p().text(pos, Align2::LEFT_TOP, s, font, color)
    }

    pub fn text_in(&self, rect: Rect, s: &str, font: FontId, color: Color32, align: Align2) {
        self.p()
            .with_clip_rect(rect)
            .text(align.pos_in_rect(&rect), align, s, font, color);
    }

    /// A region title in strong Title.
    pub fn title(&self, pos: Pos2, s: &str) -> Rect {
        self.text(pos, s, self.strong(TextRole::Title), self.t.text.primary)
    }

    /// A small caps-like caption over a group.
    pub fn caption(&self, pos: Pos2, s: &str) -> Rect {
        self.text(
            pos,
            &s.to_uppercase(),
            self.strong(TextRole::Caption),
            self.t.text.soft,
        )
    }

    pub fn soft(&self, pos: Pos2, s: &str) -> Rect {
        self.text(pos, s, self.font(TextRole::Body), self.t.text.soft)
    }

    pub fn muted(&self, pos: Pos2, s: &str) -> Rect {
        self.text(pos, s, self.font(TextRole::Small), self.t.text.muted)
    }

    // ---- controls

    /// A button: `CONTROL` (32) tall unless the rect says otherwise.
    pub fn button(&self, rect: Rect, label: &str, look: Look) {
        let round = CornerRadius::same(radius::SM);
        let (fill, stroke, text) = match look {
            Look::Ghost => (Color32::TRANSPARENT, None, self.t.text.primary),
            Look::Plain => (
                self.t.surface.control,
                Some(self.t.border.control),
                self.t.text.primary,
            ),
            Look::Primary => (self.t.accent.base, None, self.t.accent.on),
            Look::Chosen => (
                self.t.accent.wash,
                Some(self.t.accent.base),
                self.t.text.primary,
            ),
            Look::Live => (self.t.emphasis, None, self.t.surface.bg),
        };
        self.p().rect_filled(rect, round, fill);
        if let Some(stroke) = stroke {
            self.p().rect_stroke(
                rect,
                round,
                Stroke::new(1.0, stroke),
                egui::StrokeKind::Inside,
            );
        }
        let font = if look == Look::Primary || look == Look::Live {
            self.strong(TextRole::Body)
        } else {
            self.font(TextRole::Body)
        };
        self.text_in(
            rect.shrink2(Vec2::new(space::MD, 0.0)),
            label,
            font,
            text,
            Align2::CENTER_CENTER,
        );
    }

    /// A square icon button with a glyph standing for the icon.
    pub fn icon(&self, rect: Rect, glyph: &str, lit: bool) {
        if lit {
            self.p()
                .rect_filled(rect, CornerRadius::same(radius::SM), self.t.surface.hover);
        }
        self.text_in(
            rect,
            glyph,
            self.strong(TextRole::Title),
            if lit {
                self.t.text.primary
            } else {
                self.t.text.soft
            },
            Align2::CENTER_CENTER,
        );
    }

    /// A key cap and its label, as the top bar's command keys.
    pub fn key(&self, rect: Rect, cap: &str, label: &str, strong: bool) {
        self.p().rect_filled(
            rect,
            CornerRadius::same(radius::SM),
            if strong {
                self.t.surface.hover
            } else {
                self.t.surface.control
            },
        );
        let cap_rect = r(rect.left() + 6.0, rect.center().y - 9.0, 22.0, 18.0);
        self.p().rect_filled(
            cap_rect,
            CornerRadius::same(radius::SM),
            self.t.surface.keycap,
        );
        self.text_in(
            cap_rect,
            cap,
            self.strong(TextRole::Key),
            self.t.text.primary,
            Align2::CENTER_CENTER,
        );
        self.text_in(
            Rect::from_min_max(
                Pos2::new(cap_rect.right() + 6.0, rect.top()),
                Pos2::new(rect.right() - 4.0, rect.bottom()),
            ),
            label,
            self.font(TextRole::Small),
            self.t.text.primary,
            Align2::LEFT_CENTER,
        );
    }

    /// A text field: caption over it (when given), the value or a placeholder in it.
    pub fn field(&self, rect: Rect, caption: Option<&str>, value: &str, placeholder: bool) {
        let boxed = if let Some(caption) = caption {
            self.text(
                rect.left_top(),
                caption,
                self.font(TextRole::Small),
                self.t.text.soft,
            );
            Rect::from_min_max(Pos2::new(rect.left(), rect.top() + 18.0), rect.max)
        } else {
            rect
        };
        self.p()
            .rect_filled(boxed, CornerRadius::same(radius::SM), self.t.surface.bg);
        self.outline(boxed, self.t.border.control, 1.0, radius::SM);
        self.text_in(
            boxed.shrink2(Vec2::new(space::MD, 0.0)),
            value,
            self.font(TextRole::Body),
            if placeholder {
                self.t.text.muted
            } else {
                self.t.text.primary
            },
            Align2::LEFT_CENTER,
        );
    }

    /// A multi-line text box with its text.
    pub fn textbox(&self, rect: Rect, lines: &[&str]) {
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::SM), self.t.surface.bg);
        self.outline(rect, self.t.border.control, 1.0, radius::SM);
        let font = self.font(TextRole::Body);
        let clip = self.p().with_clip_rect(rect.shrink(4.0));
        for (i, line) in lines.iter().enumerate() {
            let color = if line.starts_with("##") || line.starts_with('[') {
                self.t.text.step
            } else {
                self.t.text.primary
            };
            clip.text(
                Pos2::new(rect.left() + 12.0, rect.top() + 10.0 + i as f32 * 20.0),
                Align2::LEFT_TOP,
                *line,
                font.clone(),
                color,
            );
        }
    }

    /// A segmented control: equal parts, one chosen.
    pub fn segmented(&self, rect: Rect, labels: &[&str], chosen: usize) {
        let round = CornerRadius::same(radius::SM);
        self.p().rect_filled(rect, round, self.t.surface.control);
        self.outline(rect, self.t.border.control, 1.0, radius::SM);
        let w = rect.width() / labels.len() as f32;
        for (i, label) in labels.iter().enumerate() {
            let part = r(rect.left() + w * i as f32, rect.top(), w, rect.height());
            if i == chosen {
                let lit = part.shrink(2.0);
                self.p().rect_filled(lit, round, self.t.accent.wash);
                self.outline(lit, self.t.accent.base, 1.0, radius::SM);
            }
            self.text_in(
                part.shrink2(Vec2::new(4.0, 0.0)),
                label,
                if i == chosen {
                    self.strong(TextRole::Body)
                } else {
                    self.font(TextRole::Body)
                },
                self.t.text.primary,
                Align2::CENTER_CENTER,
            );
        }
    }

    /// A switch with its label on the right.
    pub fn switch(&self, pos: Pos2, label: &str, on: bool) {
        let track = r(pos.x, pos.y + 5.0, 30.0, 18.0);
        self.p().rect_filled(
            track,
            CornerRadius::same(radius::FULL),
            if on {
                self.t.accent.base
            } else {
                self.t.surface.control
            },
        );
        self.outline(track, self.t.border.control, 1.0, radius::FULL);
        let knob_x = if on {
            track.right() - 9.0
        } else {
            track.left() + 9.0
        };
        self.p().circle_filled(
            Pos2::new(knob_x, track.center().y),
            6.5,
            self.t.text.primary,
        );
        self.text(
            Pos2::new(track.right() + 10.0, pos.y + 6.0),
            label,
            self.font(TextRole::Body),
            self.t.text.primary,
        );
    }

    /// A pill badge. `live` is amber, otherwise a soft neutral one.
    pub fn badge(&self, pos: Pos2, s: &str, live: bool) -> Rect {
        let font = self.strong(TextRole::Small);
        let galley = self.p().layout_no_wrap(s.to_owned(), font, Color32::WHITE);
        let rect = r(pos.x, pos.y, galley.size().x + 12.0, 18.0);
        let (fill, text) = if live {
            (self.t.emphasis, self.t.surface.bg)
        } else {
            (self.t.surface.control, self.t.text.soft)
        };
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::FULL), fill);
        self.p().galley(
            Pos2::new(rect.left() + 6.0, rect.center().y - galley.size().y / 2.0),
            galley,
            text,
        );
        rect
    }

    /// A status dot with a word: the mark that is not colour.
    pub fn status(&self, pos: Pos2, s: &str, color: Color32) {
        self.p()
            .circle_filled(Pos2::new(pos.x + 4.0, pos.y + 8.0), 4.0, color);
        self.text(
            Pos2::new(pos.x + 14.0, pos.y),
            s,
            self.font(TextRole::Body),
            self.t.text.soft,
        );
    }

    /// The kind tile of a row: a square with a glyph.
    pub fn tile(&self, rect: Rect, glyph: &str) {
        self.p()
            .rect_filled(rect, CornerRadius::same(radius::SM), self.t.surface.control);
        self.text_in(
            rect,
            glyph,
            self.font(TextRole::Small),
            self.t.text.soft,
            Align2::CENTER_CENTER,
        );
    }

    /// A list row: optional tile, title, muted detail on the right.
    pub fn row(&self, rect: Rect, glyph: Option<&str>, title: &str, detail: &str, mark: Mark) {
        match mark {
            Mark::Rest => {}
            Mark::Selected => {
                self.p()
                    .rect_filled(rect, CornerRadius::same(radius::SM), self.t.accent.wash);
                self.outline(rect, self.t.accent.base, 1.0, radius::SM);
            }
            Mark::Live => {
                self.outline(rect, self.t.emphasis, 2.0, radius::SM);
            }
        }
        let mut x = rect.left() + 10.0;
        if let Some(glyph) = glyph {
            self.tile(r(x, rect.center().y - 11.0, 22.0, 22.0), glyph);
            x += 32.0;
        }
        let detail_w = if detail.is_empty() { 0.0 } else { 120.0 };
        self.text_in(
            Rect::from_min_max(
                Pos2::new(x, rect.top()),
                Pos2::new(rect.right() - detail_w - 10.0, rect.bottom()),
            ),
            title,
            self.font(TextRole::Body),
            self.t.text.primary,
            Align2::LEFT_CENTER,
        );
        if !detail.is_empty() {
            self.text_in(
                Rect::from_min_max(
                    Pos2::new(rect.right() - detail_w - 10.0, rect.top()),
                    Pos2::new(rect.right() - 10.0, rect.bottom()),
                ),
                detail,
                self.font(TextRole::Small),
                self.t.text.muted,
                Align2::RIGHT_CENTER,
            );
        }
    }

    /// A numbered note marker, drawn last over everything; notes.md explains each number.
    pub fn note(&mut self, pos: Pos2, n: u8) {
        self.notes.push((pos, n));
    }

    pub fn finish(self) {
        let fill = self.t.tones.danger.fill;
        for (pos, n) in &self.notes {
            self.p().circle_filled(*pos, 11.0, fill);
            self.p()
                .circle_stroke(*pos, 11.0, Stroke::new(2.0, self.t.tones.danger.text));
            self.p().text(
                *pos,
                Align2::CENTER_CENTER,
                n.to_string(),
                self.strong(TextRole::Small),
                self.t.tones.danger.text,
            );
        }
    }
}
