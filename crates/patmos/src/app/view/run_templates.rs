//! "Modelos de roteiro": the templates on the left, the chosen one on the right with its name,
//! times, sections and checklist. It saves by itself, so the foot has only what was saved and
//! "Pronto". Rows are dragged to reorder and removed from a quiet "×".
//!
//! Everything takes plain, owned data and returns intents.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, Vec2};
use patmos_kit::{
    Button, Icon, IconButton, Menu, Metrics, Size, TextInput, TextIntent, TextRole, ThemeExt,
    Variant, Width, place, radius, size, space,
};

use super::page::Parts;
use super::run_setup::{TemplateEntry, template_label};
use super::song_page::{Drop, drop_of};
use crate::i18n::Tr;

const LIST_W: f32 = 176.0;
const LIST_ROW_H: f32 = 32.0;
const LINE_H: f32 = 24.0;
const GRIP_W: f32 = 18.0;
const GRIP_GAP: f32 = 4.0;
const GRIP_DOT: f32 = 1.2;
const TIME_W: f32 = 56.0;
const ADD_TIME_W: f32 = 96.0;
const DONE_W: f32 = 132.0;
const MENU_W: f32 = 200.0;

/// The chosen template as the right side shows it.
#[derive(Clone, Debug, Default)]
pub(crate) struct ShownTemplate {
    pub id: i64,
    pub name: String,
    pub sections: Vec<String>,
    pub times: Vec<String>,
    pub checks: Vec<String>,
    /// One flag per time: it is not `HH:MM`.
    pub bad_times: Vec<bool>,
    /// The box that takes the keyboard this frame: a line just added.
    pub focus: Option<Line>,
}

pub(crate) struct TemplatesIn {
    pub templates: Vec<TemplateEntry>,
    pub shown: Option<ShownTemplate>,
    /// The foot's line: what was saved, or why it was not.
    pub status: String,
    pub problem: bool,
    /// "Desfazer" beside "Voltar" has something to give back.
    pub can_undo: bool,
}

/// One of the two lists of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum List {
    Sections,
    Checks,
}

/// A line a box edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Line {
    Name,
    Time(usize),
    Item(List, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Choose(i64),
    New,
    Text(Line, String),
    Move {
        list: List,
        from: usize,
        to: usize,
    },
    /// A "×": a time or a line.
    Remove(Line),
    Add(List),
    AddTime,
    Duplicate,
    Delete,
    Done,
    /// "Desfazer" beside "Voltar", as Ctrl/Cmd+Z.
    Undo,
}

/// A control the view drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Template(usize),
    New,
    Dots,
    Name,
    Box(Line),
    Remove(Line),
    Grip(List, usize),
    Add(List),
    AddTime,
    Status,
    Done,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Draws the page into the frame's body and foot.
pub(super) fn show(
    ui: &mut egui::Ui,
    parts: Parts,
    m: Metrics,
    tr: &Tr,
    state: &TemplatesIn,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    foot(ui, parts.foot, m, tr, state, &mut out);
    let body = parts
        .body
        .shrink2(Vec2::new(m.space(space::LG), m.space(space::SM)));
    if body.width() <= 0.0 || body.height() <= 0.0 {
        return out;
    }
    let left = Rect::from_min_size(body.min, Vec2::new(m.px(LIST_W), body.height()));
    let right = Rect::from_min_max(
        Pos2::new(left.right() + m.space(space::LG), body.top()),
        body.max,
    );
    list(ui, left, m, tr, state, &mut out);
    if right.width() <= 0.0 {
        return out;
    }
    match &state.shown {
        Some(shown) => template(ui, right, m, tr, shown, &mut out),
        None => patmos_kit::paint_text(
            ui,
            Rect::from_min_size(right.min, Vec2::new(right.width(), m.px(size::CONTROL))),
            &tr.t("setup-no-templates"),
            m.font(TextRole::Body),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        ),
    }
    out
}

fn foot(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &TemplatesIn, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let pad = m.space(space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let control = m.px(size::CONTROL);
    let done = Rect::from_min_size(
        Pos2::new(
            inner.right() - m.px(DONE_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(DONE_W), control),
    );
    let status = Rect::from_min_max(inner.min, Pos2::new(done.left() - pad, inner.bottom()));
    let font = m.font(TextRole::Small);
    let line = patmos_kit::ellipsize(ui, &state.status, font.clone(), status.width());
    let theme = ui.theme();
    let ink = if state.problem {
        theme.tones.danger.fill
    } else {
        theme.text.muted
    };
    patmos_kit::paint_text(ui, status, &line, font, ink, Align2::LEFT_CENTER);
    out.controls.push((Control::Status, status));
    let mut at = place(ui, done, "templates-done");
    if Button::new(&tr.t("song-page-done"))
        .variant(Variant::Default)
        .key("Esc")
        .width(Width::Fixed(DONE_W))
        .show(&mut at, m, "templates-done")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Done);
    }
    out.controls.push((Control::Done, done));
}

/// The templates, one row each, and "+ Novo modelo" under them.
fn list(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &TemplatesIn, out: &mut Out) {
    let h = m.px(size::CONTROL);
    let new = Rect::from_min_size(
        Pos2::new(rect.left(), rect.bottom() - h),
        Vec2::new(rect.width(), h),
    );
    let rows = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.right(), new.top() - m.space(space::SM)),
    );
    let chosen = state.shown.as_ref().map(|shown| shown.id);
    let mut child = place(ui, rows, "templates-list");
    patmos_kit::scroll_y(&mut child, "templates-list-scroll", |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, m.space(space::XXS));
        for (index, entry) in state.templates.iter().enumerate() {
            let (row, response) =
                ui.allocate_exact_size(Vec2::new(rows.width(), m.px(LIST_ROW_H)), Sense::click());
            patmos_kit::name_button(&response, template_label(entry));
            let theme = ui.theme();
            let on = chosen == Some(entry.id);
            let (fill, border) = if on {
                (theme.accent.bg, theme.accent.base)
            } else if response.hovered() {
                (theme.surface.hover, theme.border.control)
            } else {
                (theme.surface.control, theme.border.subtle)
            };
            ui.painter().rect(
                row,
                m.radius(radius::MD),
                fill,
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            let font = m.font(TextRole::Small);
            let text = row.shrink2(Vec2::new(m.space(space::SM), 0.0));
            let label =
                patmos_kit::ellipsize(ui, &template_label(entry), font.clone(), text.width());
            patmos_kit::paint_text(
                ui,
                text,
                &label,
                font,
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
            out.controls.push((Control::Template(index), row));
            if response.clicked() && !on {
                out.intents.push(Intent::Choose(entry.id));
            }
        }
    });
    let mut at = place(ui, new, "templates-new");
    if Button::new(&tr.t("setup-new-template"))
        .variant(Variant::Secondary)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, "templates-new")
        .intent
        .is_some()
    {
        out.intents.push(Intent::New);
    }
    out.controls.push((Control::New, new));
}

/// A text box in `rect`. Returns the new text when it changed.
#[allow(clippy::too_many_arguments)]
fn text_box(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    line: Line,
    text: &str,
    hint: &str,
    invalid: bool,
    shown: &ShownTemplate,
    out: &mut Out,
) {
    let mut value = text.to_owned();
    let mut at = place(ui, rect, ("template-box", shown.id, line));
    let response = patmos_kit::edit_in(
        &mut at,
        m,
        rect,
        TextInput {
            text: &mut value,
            hint,
            enabled: true,
            on: false,
            width: rect.width() / m.scale,
            password: false,
            number: false,
            focus: shown.focus == Some(line),
            select_all: false,
            invalid,
        },
    );
    if response.intent == Some(TextIntent::Changed) {
        out.intents.push(Intent::Text(line, value));
    }
}

/// The quiet "×" of a time or a line.
fn remove(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, line: Line, out: &mut Out) {
    let mut at = place(ui, rect, ("template-remove", line));
    if IconButton::new(Icon::Close, &tr.t("setup-remove"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut at, m, ("template-remove", line))
        .intent
        .is_some()
    {
        out.intents.push(Intent::Remove(line));
    }
    out.controls.push((Control::Remove(line), rect));
}

fn caption(ui: &mut egui::Ui, rect: Rect, m: Metrics, text: &str) {
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        m.strong(TextRole::Small),
        ui.theme().text.muted,
        Align2::LEFT_CENTER,
    );
}

fn template(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    shown: &ShownTemplate,
    out: &mut Out,
) {
    let h = m.px(size::CONTROL);
    let gap = m.space(space::SM);
    // The name and its "⋯".
    let dots = Rect::from_min_size(Pos2::new(rect.right() - h, rect.top()), Vec2::splat(h));
    let name = Rect::from_min_max(rect.min, Pos2::new(dots.left() - gap, rect.top() + h));
    let hint = tr.t("setup-name");
    text_box(
        ui,
        name,
        m,
        Line::Name,
        &shown.name,
        &hint,
        false,
        shown,
        out,
    );
    out.controls.push((Control::Name, name));
    menu(ui, dots, m, tr, shown, out);

    // The times, wrapping.
    let line_h = m.px(LINE_H);
    let label_w = m.px(patmos_kit::size::CONTROL * 2.0);
    let mut top = name.bottom() + gap;
    caption(
        ui,
        Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(label_w, line_h)),
        m,
        &tr.t("setup-times"),
    );
    let first = rect.left() + label_w + gap;
    let cell = m.px(TIME_W) + line_h;
    let mut x = first;
    for (index, time) in shown.times.iter().enumerate() {
        if x + cell > rect.right() {
            x = first;
            top += line_h + m.space(space::XXS);
        }
        let box_rect = Rect::from_min_size(Pos2::new(x, top), Vec2::new(m.px(TIME_W), line_h));
        let bad = shown.bad_times.get(index).copied().unwrap_or(false);
        let line = Line::Time(index);
        text_box(ui, box_rect, m, line, time, "HH:MM", bad, shown, out);
        out.controls.push((Control::Box(line), box_rect));
        let x_rect = Rect::from_min_size(box_rect.right_top(), Vec2::splat(line_h));
        remove(ui, x_rect, m, tr, line, out);
        x += cell + gap;
    }
    if x + m.px(ADD_TIME_W) > rect.right() {
        x = first;
        top += line_h + m.space(space::XXS);
    }
    let add = Rect::from_min_size(Pos2::new(x, top), Vec2::new(m.px(ADD_TIME_W), line_h));
    let mut at = place(ui, add, "template-add-time");
    if Button::new(&tr.t("setup-add-time"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .width(Width::Fixed(ADD_TIME_W))
        .show(&mut at, m, "template-add-time")
        .intent
        .is_some()
    {
        out.intents.push(Intent::AddTime);
    }
    out.controls.push((Control::AddTime, add));

    // Sections and checklist side by side.
    let top = top + line_h + gap;
    let column = (rect.width() - m.space(space::LG)) / 2.0;
    for (index, (list, title, lines)) in [
        (List::Sections, "setup-sections", &shown.sections),
        (List::Checks, "setup-checklist", &shown.checks),
    ]
    .into_iter()
    .enumerate()
    {
        let x = rect.left() + index as f32 * (column + m.space(space::LG));
        let head = Rect::from_min_size(Pos2::new(x, top), Vec2::new(column, m.px(LINE_H)));
        caption(ui, head, m, &tr.t(title));
        let body = Rect::from_min_max(
            head.left_bottom(),
            Pos2::new(x + column, rect.bottom().max(head.bottom())),
        );
        lines_of(ui, body, m, tr, list, lines, shown, out);
    }
}

/// The "⋯" of the shown template: "Duplicar" and "Excluir".
fn menu(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, shown: &ShownTemplate, out: &mut Out) {
    let mut at = place(ui, rect, "template-more");
    let more = IconButton::new(Icon::Dots, &tr.t("orders-more"))
        .variant(Variant::Ghost)
        .show(&mut at, m, "template-more");
    let id = egui::Id::unique(("template-menu", shown.id));
    if more.intent.is_some() {
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    out.controls.push((Control::Dots, rect));
    let anchor = ui.interact(rect, ui.scope_id().with("template-anchor"), Sense::hover());
    let popup = egui::Popup::from_response(&anchor)
        .id(id)
        .align(egui::RectAlign::BOTTOM_END)
        .open_memory(None);
    let mut picked = None;
    Menu::new(MENU_W).show(popup, m, &anchor.theme(), |menu| {
        if menu
            .item(&tr.t("templates-duplicate"))
            .show()
            .intent
            .is_some()
        {
            picked = Some(Intent::Duplicate);
            menu.close();
        }
        let delete = menu
            .item(&tr.t("orders-delete"))
            .separator(true)
            .danger(true)
            .show();
        if delete.intent.is_some() {
            picked = Some(Intent::Delete);
            menu.close();
        }
    });
    out.intents.extend(picked);
}

/// One list: a row per line (grip, box, "×") and "+" under them. It scrolls when it is long.
#[allow(clippy::too_many_arguments)]
fn lines_of(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    list: List,
    lines: &[String],
    shown: &ShownTemplate,
    out: &mut Out,
) {
    let h = m.px(LINE_H);
    let pitch = h + m.space(space::XXS);
    let pointer = ui.input(|input| input.pointer.latest_pos());
    let mut child = place(ui, rect, ("template-lines", list));
    patmos_kit::scroll_y(&mut child, ("template-lines-scroll", list), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let (area, _) = ui.allocate_exact_size(
            Vec2::new(rect.width(), pitch * lines.len() as f32 + h),
            Sense::hover(),
        );
        let mut dragging = None;
        for (index, text) in lines.iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(area.left(), area.top() + pitch * index as f32),
                Vec2::new(area.width(), h),
            );
            let grip = Rect::from_min_size(row.min, Vec2::new(m.px(GRIP_W), h));
            let response = ui.interact(
                grip,
                ui.scope_id().with(("template-grip", index)),
                Sense::drag(),
            );
            for dot_row in 0..3 {
                for col in 0..2 {
                    ui.painter().circle_filled(
                        grip.center()
                            + Vec2::new(
                                (col as f32 - 0.5) * m.px(GRIP_GAP),
                                (dot_row as f32 - 1.0) * m.px(GRIP_GAP),
                            ),
                        m.px(GRIP_DOT),
                        ui.theme().text.muted,
                    );
                }
            }
            out.controls.push((Control::Grip(list, index), grip));
            if response.dragged() {
                dragging = Some(index);
            }
            if response.drag_stopped()
                && let Some(pos) = pointer
                && let Drop::Move { from, to } =
                    drop_of(pos, area, area.top(), pitch, lines.len(), index, pitch)
            {
                out.intents.push(Intent::Move { list, from, to });
            }
            let x_rect = Rect::from_min_size(Pos2::new(row.right() - h, row.top()), Vec2::splat(h));
            let box_rect = Rect::from_min_max(
                Pos2::new(grip.right(), row.top()),
                Pos2::new(x_rect.left(), row.bottom()),
            );
            let line = Line::Item(list, index);
            let title = tr.t(match list {
                List::Sections => "setup-sections",
                List::Checks => "setup-checklist",
            });
            let caption = format!("{title} {}", index + 1);
            patmos_kit::captioned(ui, &caption, |ui| {
                text_box(ui, box_rect, m, line, text, "", false, shown, out)
            });
            out.controls.push((Control::Box(line), box_rect));
            remove(ui, x_rect, m, tr, line, out);
        }
        // Where the dragged row would land.
        if let (Some(from), Some(pos)) = (dragging, pointer)
            && let Drop::Move { to, .. } =
                drop_of(pos, area, area.top(), pitch, lines.len(), from, pitch)
        {
            let slot = if to > from { to + 1 } else { to };
            let y = area.top() + pitch * slot as f32 - m.space(space::XXS) / 2.0;
            ui.painter()
                .hline(area.x_range(), y, Stroke::new(2.0, ui.theme().accent.base));
        }
        let add = Rect::from_min_size(
            Pos2::new(area.left(), area.top() + pitch * lines.len() as f32),
            Vec2::new(area.width(), h),
        );
        let label = tr.t(match list {
            List::Sections => "setup-add-section",
            List::Checks => "setup-add-check",
        });
        let mut at = place(ui, add, ("template-add", list));
        if Button::new(&label)
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .width(Width::Fixed(add.width() / m.scale))
            .show(&mut at, m, ("template-add", list))
            .intent
            .is_some()
        {
            out.intents.push(Intent::Add(list));
        }
        out.controls.push((Control::Add(list), add));
    });
}

#[cfg(test)]
mod tests;
