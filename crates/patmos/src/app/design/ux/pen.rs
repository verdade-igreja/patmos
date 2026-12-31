//! What the drafts of `15-ux` draw with: the kit's widgets at a rectangle, and the window around
//! them.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Icon, IconButton, Metrics, Switch, TextRole, Theme, ThemeExt, Variant, Width, radius,
    size, space,
};

use super::super::super::view::{
    Busy, Centre, FrameIn, OpenItem, SizeChoice, Visibility, frame, window_metrics,
};
use super::super::Frame;
use super::super::main_screen::with_fixture;
use crate::i18n::Tr;

/// The target, the smallest design size, and a small window.
pub(super) const FRAMES: &[Frame] = &[
    Frame {
        w: 1920.0,
        h: 1080.0,
        tag: "1080",
    },
    Frame {
        w: 1280.0,
        h: 680.0,
        tag: "680",
    },
    Frame {
        w: 960.0,
        h: 510.0,
        tag: "510",
    },
];

/// The two sizes the design is made for. A page reflows at the small one like these.
pub(super) const DESIGN: &[Frame] = &[
    Frame {
        w: 1920.0,
        h: 1080.0,
        tag: "1080",
    },
    Frame {
        w: 1280.0,
        h: 680.0,
        tag: "680",
    },
];

/// The top bar's height, as in `view/shell.rs`.
pub(super) const TOP_H: f32 = 36.0;
/// The bottom bar with room for the large keys. It is 32 today.
pub(super) const BOTTOM_H: f32 = 44.0;
/// A panel's or the centre's header.
pub(super) const HEAD_H: f32 = 46.0;

pub(super) fn say<'a>(lang: &str, pt: &'a str, en: &'a str) -> &'a str {
    if lang == "en" { en } else { pt }
}

/// The parts of the window a draft fills.
#[derive(Clone, Copy)]
pub(super) struct Parts {
    pub window: Rect,
    pub left: Rect,
    pub centre: Rect,
    pub right: Rect,
    pub bottom: Rect,
}

/// Today's window with a song on air, under the draft.
pub(super) fn window(ui: &mut egui::Ui, lang: &str, live: bool) -> (Parts, Metrics) {
    window_with(ui, lang, live, |_| {})
}

pub(super) fn window_with(
    ui: &mut egui::Ui,
    lang: &str,
    live: bool,
    change: impl FnOnce(&mut FrameIn<'_>),
) -> (Parts, Metrics) {
    let rect = ui.max_rect();
    let m = window_metrics(rect.size(), SizeChoice::Auto);
    let tr = Tr::new(lang);
    with_fixture(&tr, live, |mut input| {
        change(&mut input);
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: if live {
                OpenItem::Song
            } else {
                OpenItem::Nothing
            },
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
    let wide = (rect.width() / m.scale - 1280.0) / 8.0;
    let top = rect.top() + m.px(TOP_H);
    let low = rect.bottom() - m.px(BOTTOM_H);
    let left_w = m.px((252.0 + wide).clamp(252.0, 320.0));
    let right_w = m.px((304.0 + wide).clamp(304.0, 384.0));
    let span = |from: f32, to: f32| Rect::from_min_max(Pos2::new(from, top), Pos2::new(to, low));
    let parts = Parts {
        window: rect,
        left: span(rect.left(), rect.left() + left_w),
        centre: span(rect.left() + left_w, rect.right() - right_w),
        right: span(rect.right() - right_w, rect.right()),
        bottom: Rect::from_min_max(Pos2::new(rect.left(), low), rect.max),
    };
    (parts, m)
}

/// A row cut into pieces from the left.
pub(super) struct Row {
    pub rest: Rect,
    gap: f32,
}

impl Row {
    pub fn new(rest: Rect, gap: f32) -> Self {
        Self { rest, gap }
    }
    pub fn take(&mut self, width: f32) -> Rect {
        let piece = Rect::from_min_size(self.rest.min, Vec2::new(width, self.rest.height()));
        self.rest.min.x += width + self.gap;
        piece
    }
    pub fn take_right(&mut self, width: f32) -> Rect {
        let piece = Rect::from_min_max(
            Pos2::new(self.rest.right() - width, self.rest.top()),
            self.rest.max,
        );
        self.rest.max.x -= width + self.gap;
        piece
    }
}

/// `height` high, in the middle of `rect`.
pub(super) fn middle(rect: Rect, height: f32) -> Rect {
    Rect::from_center_size(rect.center(), Vec2::new(rect.width(), height))
}

pub(super) struct Pen<'u> {
    pub ui: &'u mut egui::Ui,
    pub m: Metrics,
}

impl Pen<'_> {
    pub fn theme(&self) -> Theme {
        self.ui.theme()
    }

    pub fn fill(&self, rect: Rect, color: Color32) {
        self.ui
            .painter()
            .rect_filled(rect, CornerRadius::ZERO, color);
    }

    pub fn boxed(&self, rect: Rect, corner: u8, fill: Color32, line: f32, border: Color32) {
        self.ui.painter().rect(
            rect,
            self.m.radius(corner),
            fill,
            Stroke::new(line, border),
            StrokeKind::Inside,
        );
    }

    pub fn hline(&self, rect: Rect, y: f32) {
        let line = Stroke::new(1.0, self.theme().border.subtle);
        self.ui.painter().hline(rect.x_range(), y, line);
    }

    pub fn vline(&self, rect: Rect, x: f32) {
        let line = Stroke::new(1.0, self.theme().border.subtle);
        self.ui.painter().vline(x, rect.y_range(), line);
    }

    /// Text in `role`, cut with "…" at the rectangle's width.
    pub fn text(&self, rect: Rect, text: &str, role: TextRole, color: Color32) {
        self.set(rect, text, self.m.font(role), color, Align2::LEFT_CENTER);
    }

    pub fn strong(&self, rect: Rect, text: &str, role: TextRole, color: Color32) {
        self.set(rect, text, self.m.strong(role), color, Align2::LEFT_CENTER);
    }

    pub fn centred(&self, rect: Rect, text: &str, role: TextRole, color: Color32) {
        self.set(rect, text, self.m.font(role), color, Align2::CENTER_CENTER);
    }

    pub fn right(&self, rect: Rect, text: &str, role: TextRole, color: Color32) {
        self.set(rect, text, self.m.font(role), color, Align2::RIGHT_CENTER);
    }

    fn set(&self, rect: Rect, text: &str, font: egui::FontId, color: Color32, align: Align2) {
        let line = patmos_kit::ellipsize(self.ui, text, font.clone(), rect.width());
        patmos_kit::paint_text(self.ui, rect, &line, font, color, align);
    }

    pub fn width(&self, text: &str, role: TextRole) -> f32 {
        self.ui
            .painter()
            .layout_no_wrap(text.to_owned(), self.m.strong(role), Color32::WHITE)
            .size()
            .x
    }

    pub fn button(&mut self, rect: Rect, label: &str, variant: Variant, icon: Option<Icon>) {
        self.keyed(rect, label, variant, icon, None, true);
    }

    pub fn keyed(
        &mut self,
        rect: Rect,
        label: &str,
        variant: Variant,
        icon: Option<Icon>,
        key: Option<&str>,
        enabled: bool,
    ) {
        let salt = (label.to_owned(), rect.min.x as i32, rect.min.y as i32);
        let mut at = patmos_kit::place(self.ui, rect, salt);
        let mut button = Button::new(label)
            .variant(variant)
            .width(Width::Fill)
            .enabled(enabled);
        if rect.height() < self.m.px(size::CONTROL) - 1.0 {
            button = button.size(patmos_kit::Size::Sm);
        }
        if let Some(icon) = icon {
            button = button.icon(icon);
        }
        if let Some(key) = key {
            button = if key == "F3" {
                button.key_first(key)
            } else {
                button.key(key)
            };
        }
        let _ = button.show(&mut at, self.m, "button");
    }

    pub fn icon_button(&mut self, rect: Rect, icon: Icon, on: bool) {
        let salt = ("icon", rect.min.x as i32, rect.min.y as i32);
        let mut at = patmos_kit::place(self.ui, rect, salt);
        let _ = IconButton::new(icon, &format!("{icon:?}"))
            .variant(Variant::Ghost)
            .on(on)
            .show(&mut at, self.m, "icon");
    }

    pub fn icon(&self, rect: Rect, icon: Icon, color: Color32) {
        patmos_kit::paint_icon(self.ui, rect, icon, self.m, color);
    }

    pub fn switch(&mut self, rect: Rect, label: &str, on: bool, enabled: bool) {
        let mut at = patmos_kit::place(self.ui, rect, ("switch", label.to_owned()));
        let spec = Switch {
            label,
            on,
            enabled,
            width: rect.width() / self.m.scale,
        };
        let _ = patmos_kit::switch(&mut at, self.m, "switch", spec);
    }

    /// A box that looks like a text field holding `text`, or `hint` when it is empty.
    pub fn field(&self, rect: Rect, text: &str, hint: &str, focus: bool) {
        let theme = self.theme();
        let (line, border) = if focus {
            (size::FOCUS_RING, theme.border.focus)
        } else {
            (1.0, theme.border.control)
        };
        self.boxed(rect, radius::MD, theme.surface.control, line, border);
        let inner = rect.shrink2(Vec2::new(self.m.space(space::MD), 0.0));
        if text.is_empty() {
            self.text(inner, hint, TextRole::Body, theme.text.muted);
        } else {
            self.text(inner, text, TextRole::Body, theme.text.primary);
        }
        if focus {
            let x = inner.left()
                + if text.is_empty() {
                    0.0
                } else {
                    self.ui
                        .painter()
                        .layout_no_wrap(
                            text.to_owned(),
                            self.m.font(TextRole::Body),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                        + 1.0
                };
            let caret = Rect::from_center_size(
                Pos2::new(x, rect.center().y),
                Vec2::new(1.0, rect.height() * 0.5),
            );
            self.fill(caret, theme.text.primary);
        }
    }

    /// A key cap from `left`, and where it ends.
    pub fn cap(&self, left: Pos2, key: &str, ink: Color32) -> Rect {
        let theme = self.theme();
        let height = self.m.px(size::CAPTION_H);
        let width = (self.width(key, TextRole::Key) + self.m.space(space::MD)).max(height);
        let rect = Rect::from_min_size(
            Pos2::new(left.x, left.y - height * 0.5),
            Vec2::new(width, height),
        );
        self.boxed(
            rect,
            radius::SM,
            theme.surface.keycap,
            1.0,
            theme.border.control,
        );
        self.centred(rect, key, TextRole::Key, ink);
        rect
    }

    /// A small outlined word, its right edge at `right`.
    pub fn tag(&self, right: Pos2, text: &str, ink: Color32, border: Color32) -> Rect {
        let theme = self.theme();
        let width = self.width(text, TextRole::Caption) + self.m.space(space::MD) * 2.0;
        let rect = Rect::from_min_size(
            Pos2::new(right.x - width, right.y),
            Vec2::new(width, self.m.px(size::CAPTION_H)),
        );
        self.boxed(rect, radius::SM, theme.surface.control, 1.0, border);
        self.set(
            rect,
            text,
            self.m.strong(TextRole::Caption),
            ink,
            Align2::CENTER_CENTER,
        );
        rect
    }

    /// An open menu with its top left corner at `min`. `None` is a line between entries.
    pub fn menu(&self, min: Pos2, width: f32, entries: &[Option<(&str, Color32)>]) -> Rect {
        let m = self.m;
        let row = m.px(MENU_ROW_H);
        let gap = m.space(space::MD);
        let height: f32 = entries
            .iter()
            .map(|it| if it.is_some() { row } else { gap })
            .sum();
        let pad = m.space(space::XS);
        let at = Rect::from_min_size(min, Vec2::new(m.px(width), height + pad * 2.0));
        self.sheet(at, patmos_kit::Elevation::Raised);
        let mut y = at.top() + pad;
        for entry in entries {
            let line = Rect::from_min_size(
                Pos2::new(at.left() + m.space(space::LG), y),
                Vec2::new(at.width() - m.space(space::LG) * 2.0, row),
            );
            if let Some((text, ink)) = entry {
                self.text(line, text, TextRole::Body, *ink);
                y += row;
            } else {
                self.hline(at, y + gap * 0.5);
                y += gap;
            }
        }
        at
    }

    /// A panel floating over the window, with its shadow.
    pub fn sheet(&self, rect: Rect, elevation: patmos_kit::Elevation) {
        let theme = self.theme();
        let frame = elevation.frame(self.m, &theme);
        self.ui.painter().add(
            frame
                .shadow
                .as_shape(rect, CornerRadius::same(self.m.radius(radius::LG))),
        );
        self.boxed(
            rect,
            radius::LG,
            theme.surface.panel,
            1.0,
            theme.border.control,
        );
    }
}

/// A page's header, with "Voltar". Returns what is under it.
pub(super) fn page_head(pen: &mut Pen<'_>, rect: Rect, title: &str, lang: &str) -> Rect {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(rect, theme.surface.bg);
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(HEAD_H)));
    pen.hline(rect, head.bottom());
    let inner = head.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), m.space(space::LG));
    let at = row.take(m.px(BACK_W));
    let (icon, key) = (Some(Icon::CaretLeft), Some("Esc"));
    let back = say(lang, "Voltar", "Back");
    pen.keyed(at, back, Variant::Secondary, icon, key, true);
    pen.strong(row.rest, title, TextRole::Title, theme.text.primary);
    Rect::from_min_max(Pos2::new(rect.left(), head.bottom()), rect.max)
}

const MENU_ROW_H: f32 = 28.0;
const BACK_W: f32 = 136.0;

/// The bottom bar of the draft: today's keys, "Esconder tudo" and Anterior and Próximo larger.
pub(super) fn bottom_bar(pen: &mut Pen<'_>, parts: &Parts, lang: &str, bar: Bar) {
    let theme = pen.theme();
    let m = pen.m;
    pen.fill(parts.bottom, theme.surface.bg);
    pen.hline(parts.bottom, parts.bottom.top());
    let big = m.px(size::CONTROL);
    let checklist = Rect::from_min_max(
        parts.bottom.min,
        Pos2::new(bar.left_edge, parts.bottom.bottom()),
    )
    .shrink2(Vec2::new(m.space(space::LG), 0.0));
    if checklist.width() > m.px(CHECKLIST_MIN_W) {
        let mut row = Row::new(checklist, m.space(space::SM));
        let mark = row.take(m.px(size::ICON));
        pen.icon(mark, Icon::Check, theme.text.soft);
        pen.text(row.rest, "Checklist", TextRole::Small, theme.text.soft);
    }
    let keys = Rect::from_min_max(
        Pos2::new(bar.left_edge + m.space(space::LG), parts.bottom.top()),
        parts.bottom.max - Vec2::new(m.space(space::LG), 0.0),
    );
    let mut row = Row::new(middle(keys, big), m.space(space::MD));
    let next = say(lang, "Próximo", "Next");
    let previous = say(lang, "Anterior", "Previous");
    let (next_key, previous_key) = if bar.page {
        ("Alt ↓", "Alt ↑")
    } else {
        ("→", "←")
    };
    let at = row.take_right(m.px(NEXT_W));
    pen.keyed(at, next, Variant::Secondary, None, Some(next_key), bar.next);
    let at = row.take_right(m.px(PREVIOUS_W));
    pen.keyed(
        at,
        previous,
        Variant::Secondary,
        None,
        Some(previous_key),
        bar.previous,
    );
    let words = [
        ("F8", say(lang, "Limpar tudo", "Clear all")),
        ("F2", say(lang, "Esconder texto", "Hide text")),
        ("F3", say(lang, "Esconder tudo", "Hide all")),
        ("F4", say(lang, "Tirar fundo", "Clear background")),
        ("F5", say(lang, "Congelar", "Freeze")),
        ("F6", say(lang, "Tirar anúncios", "Clear notices")),
    ];
    let mut row = Row::new(row.rest, m.space(space::SM));
    for (key, word) in words {
        if key == "F3" {
            let at = row.take(m.px(BLACK_W));
            pen.keyed(at, word, Variant::Secondary, None, Some(key), true);
            continue;
        }
        let cap = if key.is_empty() {
            0.0
        } else {
            m.px(size::CONTROL_SM)
        };
        let word_w = pen.width(word, TextRole::Small);
        let at = row.take(cap + word_w + m.space(space::MD));
        if !key.is_empty() {
            let _ = pen.cap(at.left_center(), key, theme.text.soft);
        }
        let text = Rect::from_min_max(Pos2::new(at.left() + cap, at.top()), at.max);
        pen.text(text, word, TextRole::Small, theme.text.soft);
    }
}

/// Under this there is no word beside the checklist's mark.
const CHECKLIST_MIN_W: f32 = 100.0;
const NEXT_W: f32 = 152.0;
const PREVIOUS_W: f32 = 132.0;
const BLACK_W: f32 = 148.0;

pub(super) struct Bar {
    /// Where the run order's column ends.
    pub left_edge: f32,
    pub page: bool,
    pub previous: bool,
    pub next: bool,
}

impl Bar {
    pub fn at(left_edge: f32) -> Self {
        Self {
            left_edge,
            page: false,
            previous: true,
            next: true,
        }
    }
}
