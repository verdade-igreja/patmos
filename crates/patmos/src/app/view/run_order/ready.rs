//! The line at the foot of the run order that says whether everything will work on air, and the
//! list it opens. The line is always there, locked or not, so nothing moves when a problem shows
//! up.

use eframe::egui::{self, Align2, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    self, Button, Elevation, Icon, Metrics, Size, TextRole, ThemeExt, TooltipExt, Variant, Width,
    place, size, space,
};

use crate::i18n::Tr;

pub(super) const LINE_H: f32 = 32.0;
const LIST_W: f32 = 520.0;
const ROW_H: f32 = 52.0;
const FIX_W: f32 = 168.0;
const AGAIN_W: f32 = 140.0;
/// More than this and the list scrolls.
const MOST: usize = 6;

/// What repairs a problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fix {
    /// "Escolher o arquivo…", in place of this file of the library.
    ChooseFile(i64),
    /// "Abrir o item".
    OpenItem(i64),
    /// "Abrir Telas".
    Screens,
    /// "Abrir Som".
    Sound,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Problem<'a> {
    /// The run-order row that gets the mark.
    pub row: Option<i64>,
    pub name: &'a str,
    pub reason: &'a str,
    pub fix: Fix,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tone {
    /// The run order has no item.
    #[default]
    Nothing,
    Checking,
    Good,
    Problems,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ready<'a> {
    pub tone: Tone,
    pub problems: &'a [Problem<'a>],
}

impl<'a> Ready<'a> {
    /// Why this row has a mark.
    pub(super) fn reason(&self, row: i64) -> Option<&'a str> {
        self.problems
            .iter()
            .find(|problem| problem.row == Some(row))
            .map(|problem| problem.reason)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Fix(Fix),
    /// "Conferir de novo".
    Again,
}

fn list_id() -> Id {
    Id::unique("run-ready-list")
}

/// Opens or closes the list. The design screen uses it.
#[cfg(feature = "design")]
pub(crate) fn set_open(ctx: &egui::Context, open: bool) {
    if open {
        egui::Popup::open_id(ctx, list_id());
    } else {
        egui::Popup::close_id(ctx, list_id());
    }
}

pub(super) fn show(
    ui: &mut egui::Ui,
    line: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    ready: &Ready<'_>,
) -> Option<Intent> {
    if line.width() <= 0.0 || line.height() <= 0.0 {
        return None;
    }
    let theme = ui.theme();
    let text = match ready.tone {
        Tone::Nothing => String::new(),
        Tone::Checking => tr.t("ready-checking"),
        Tone::Good => tr.t("ready-good"),
        Tone::Problems => tr.t_count("ready-problems", ready.problems.len()),
    };
    let bad = ready.tone == Tone::Problems;
    let can = enabled && ready.tone != Tone::Nothing;
    let response = ui.interact(
        line,
        list_id().with("line"),
        if can { Sense::click() } else { Sense::hover() },
    );
    if can {
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
    }
    let open = can && egui::Popup::is_id_open(ui.ctx(), list_id());
    let response = if can {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    let painter = ui.painter();
    painter.hline(
        line.x_range(),
        line.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let face = line.shrink2(Vec2::new(
        metrics.space(space::SM),
        metrics.space(space::XXS),
    ));
    let corners = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    if open {
        painter.rect_filled(face, corners, theme.accent.bg);
    } else if can && response.hovered() {
        painter.rect_filled(face, corners, theme.surface.hover);
    }
    if response.has_focus() {
        painter.rect_stroke(
            face,
            corners,
            Stroke::new(1.0, theme.accent.base),
            StrokeKind::Inside,
        );
    }
    let icon = patmos_kit::icon_size(metrics);
    let left = line.left() + metrics.space(space::LG);
    let right = line.right() - metrics.space(space::LG);
    let slot = |left: f32| {
        Rect::from_min_size(Pos2::new(left, line.top()), Vec2::new(icon, line.height()))
    };
    let (mark, colour, ink) = match ready.tone {
        Tone::Problems => (Some(Icon::Warning), theme.black_text, theme.text.primary),
        Tone::Good => (Some(Icon::CheckCircle), theme.status.good, theme.text.soft),
        Tone::Nothing | Tone::Checking => (None, theme.text.muted, theme.text.muted),
    };
    if let Some(mark) = mark {
        patmos_kit::paint_icon(ui, slot(left), mark, metrics, colour);
    }
    if can {
        patmos_kit::paint_icon(
            ui,
            slot(right - icon),
            Icon::CaretUp,
            metrics,
            theme.text.soft,
        );
    }
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(left + icon + metrics.space(space::SM), line.top()),
            Pos2::new(right - icon - metrics.space(space::SM), line.bottom()),
        ),
        &text,
        if bad {
            metrics.strong(TextRole::Small)
        } else {
            metrics.font(TextRole::Small)
        },
        ink,
        Align2::LEFT_CENTER,
    );
    if can && response.clicked() {
        egui::Popup::toggle_id(ui.ctx(), list_id());
    }
    if !can {
        if egui::Popup::is_id_open(ui.ctx(), list_id()) {
            egui::Popup::close_id(ui.ctx(), list_id());
        }
        return None;
    }
    list(ui, line, metrics, tr, ready)
}

fn list(ui: &egui::Ui, line: Rect, metrics: Metrics, tr: &Tr, ready: &Ready<'_>) -> Option<Intent> {
    let rows = ready.problems.len().clamp(1, MOST) as f32;
    let row_h = metrics.px(ROW_H);
    let head_h = metrics.px(size::ROW);
    let size = Vec2::new(metrics.px(LIST_W), head_h + row_h * rows);
    let pad = metrics.space(space::LG);
    let shown = egui::Popup::new(list_id(), ui.ctx().clone(), line, ui.layer_id())
        .gap(metrics.space(space::XXS))
        .align(egui::RectAlign::TOP_START)
        .open_memory(None)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(Elevation::Raised.frame(metrics, &ui.theme()))
        .show(|ui| {
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            let inner = area.shrink2(Vec2::new(pad, 0.0));
            let head = Rect::from_min_size(inner.min, Vec2::new(inner.width(), head_h));
            let mut out = heading(ui, head, metrics, tr);
            let body = Rect::from_min_max(head.left_bottom(), inner.right_bottom());
            if ready.problems.is_empty() {
                let text = tr.t(if ready.tone == Tone::Good {
                    "ready-all-fine"
                } else {
                    "ready-checking"
                });
                patmos_kit::paint_text(
                    ui,
                    body,
                    &text,
                    metrics.font(TextRole::Body),
                    ui.theme().text.muted,
                    Align2::LEFT_CENTER,
                );
                return out;
            }
            let mut child = place(ui, body, "ready-rows");
            child.set_clip_rect(body);
            patmos_kit::scroll_y(&mut child, "ready-scroll", |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (index, problem) in ready.problems.iter().enumerate() {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(body.width(), row_h), Sense::hover());
                    if row(ui, rect, metrics, tr, index, problem) {
                        out = Some(Intent::Fix(problem.fix));
                    }
                }
            });
            out
        });
    let intent = shown.and_then(|shown| shown.inner);
    if matches!(intent, Some(Intent::Fix(_))) {
        egui::Popup::close_id(ui.ctx(), list_id());
    }
    intent
}

fn heading(ui: &mut egui::Ui, head: Rect, metrics: Metrics, tr: &Tr) -> Option<Intent> {
    patmos_kit::paint_text(
        ui,
        head,
        &tr.t("ready-title"),
        metrics.strong(TextRole::Body),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let again = Rect::from_min_size(
        Pos2::new(
            head.right() - metrics.px(AGAIN_W),
            head.center().y - metrics.px(size::CONTROL_SM) * 0.5,
        ),
        Vec2::new(metrics.px(AGAIN_W), metrics.px(size::CONTROL_SM)),
    );
    let mut child = place(ui, again, "ready-again");
    Button::new(&tr.t("ready-again"))
        .size(Size::Sm)
        .variant(Variant::Ghost)
        .width(Width::Fixed(AGAIN_W))
        .show(&mut child, metrics, "ready-again")
        .intent
        .map(|_| Intent::Again)
}

/// One problem and its button. `true`: the button was pressed.
fn row(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    problem: &Problem<'_>,
) -> bool {
    let theme = ui.theme();
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let icon = patmos_kit::icon_size(metrics);
    let mark = Rect::from_min_size(rect.min, Vec2::new(icon, rect.height()));
    patmos_kit::paint_icon(ui, mark, Icon::Warning, metrics, theme.black_text);
    let button = Rect::from_min_size(
        Pos2::new(
            rect.right() - metrics.px(FIX_W),
            rect.center().y - metrics.px(size::CONTROL_SM) * 0.5,
        ),
        Vec2::new(metrics.px(FIX_W), metrics.px(size::CONTROL_SM)),
    );
    let label = tr.t(match problem.fix {
        Fix::ChooseFile(_) => "ready-fix-file",
        Fix::OpenItem(_) => "ready-fix-item",
        Fix::Screens => "ready-fix-screens",
        Fix::Sound => "ready-fix-sound",
    });
    let mut child = place(ui, button, ("ready-fix", index));
    let pressed = Button::new(&label)
        .size(Size::Sm)
        .variant(Variant::Secondary)
        .width(Width::Fixed(FIX_W))
        .show(&mut child, metrics, ("ready-fix", index))
        .intent
        .is_some();
    let left = mark.right() + metrics.space(space::MD);
    let right = button.left() - metrics.space(space::MD);
    let half = metrics.px(size::ROW) * 0.5;
    for (top, text, font, ink) in [
        (
            rect.center().y - half,
            problem.name,
            metrics.strong(TextRole::Body),
            theme.text.primary,
        ),
        (
            rect.center().y,
            problem.reason,
            metrics.font(TextRole::Small),
            theme.text.muted,
        ),
    ] {
        let at = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, top + half));
        let shown = patmos_kit::ellipsize(ui, text, font.clone(), at.width());
        patmos_kit::paint_text(ui, at, &shown, font, ink, Align2::LEFT_CENTER);
        if shown != text {
            let _ = ui
                .interact(at, list_id().with((index, top.to_bits())), Sense::hover())
                .tooltip(text);
        }
    }
    pressed
}
