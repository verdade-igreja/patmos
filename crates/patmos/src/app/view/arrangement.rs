//! The arrangement editor sheet: the song's steps as chips, the buttons that move,
//! remove and add them, and the table of section labels and names. "Salvar" is green and only
//! on when the song would be valid; "Restaurar" shows for a run-order item.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. The draft and what a save
//! writes are the application's.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use super::EDITOR_PICK_ROWS;
use crate::i18n::Tr;
use patmos_kit::{self, Button, Metrics, TextInput, Width};

const ARR_SIDE_SHARE: f32 = 0.45;
const ARR_NAME_SHARE: f32 = 0.4;
const ARR_CHIP_W: f32 = 52.0;
const ARR_LABEL_W: f32 = 88.0;
const ARR_NAME_W: f32 = 168.0;
const ARR_SIDE_W: f32 = 420.0;

/// One row of the section table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionRow {
    pub label: String,
    pub name: String,
    /// What the name box says while empty: the section's default name.
    pub name_hint: String,
    /// The first lyric line, without its markup.
    pub first_line: String,
    /// What the "+ seção" list says for this section.
    pub menu: String,
}

pub(crate) struct State<'a> {
    /// One label per step.
    pub chips: &'a [String],
    pub selected: Option<usize>,
    pub can_earlier: bool,
    pub can_later: bool,
    pub can_remove: bool,
    pub sections: &'a [SectionRow],
    /// The "+ seção" list is open.
    pub adding: bool,
    pub problem: Option<&'a str>,
    pub can_save: bool,
    /// The draft belongs to a run-order item, which can go back to the song's arrangement.
    pub is_item: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Select(usize),
    Earlier,
    Later,
    Remove,
    /// "+ seção": opens or closes the list of sections.
    ToggleAdd,
    InsertSection(usize),
    AddInstrumental,
    Label(usize, String),
    Name(usize, String),
    Save,
    Restore,
}

/// A control the sheet drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Chip(usize),
    Earlier,
    Later,
    Remove,
    AddSection,
    AddInstrumental,
    Section(usize),
    Label(usize),
    Name(usize),
    Save,
    Restore,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Draws the sheet in `rect`, the body of the wide floating sheet.
pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut sheet = Sheet {
        ui,
        metrics,
        tr,
        state,
        out: &mut out,
    };
    sheet.run(rect);
    out
}

struct Sheet<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
}

impl Sheet<'_> {
    fn label(&mut self, rect: Rect, text: &str) {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("arrangement-label-caption", text));
        patmos_kit::section_header(&mut child, metrics, "header", text);
    }

    fn button(&mut self, control: Control, rect: Rect, button: Button<'_>) -> bool {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("arrangement-button", control));
        let response = button.width(Width::Fill).show(&mut child, metrics, control);
        self.out.controls.push((control, rect));
        response.intent.is_some()
    }

    fn run(&mut self, area: Rect) {
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let gap = self.metrics.px(patmos_kit::space::SM);
        let footer = Rect::from_min_size(
            Pos2::new(area.left(), area.bottom() - h),
            Vec2::new(area.width(), h),
        );
        let columns = Rect::from_min_max(
            area.min,
            Pos2::new(area.right(), (footer.top() - gap).max(area.top())),
        );
        let column_gap = self.metrics.px(patmos_kit::space::LG);
        let side_w = self
            .metrics
            .px(ARR_SIDE_W)
            .min(columns.width() * ARR_SIDE_SHARE);
        let left = Rect::from_min_size(columns.min, Vec2::new(side_w, columns.height()));
        let right = Rect::from_min_max(
            Pos2::new(
                (left.right() + column_gap).min(columns.right()),
                columns.top(),
            ),
            columns.max,
        );
        self.steps(left);
        self.table(right);
        self.footer(footer);
    }

    // The steps -----------------------------------------------------------------------------

    fn steps(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let gap = metrics.px(patmos_kit::space::XS);
        let caption = Rect::from_min_size(
            rect.min,
            Vec2::new(rect.width(), metrics.px(patmos_kit::size::CAPTION_H)),
        );
        self.label(caption, &self.tr.t("arrangement"));
        let mut y = caption.bottom() + self.metrics.px(patmos_kit::space::SM);

        // Move, remove and add, always in view.
        let third = (rect.width() - gap * 2.0) / 3.0;
        let at = |column: usize, y: f32| {
            Rect::from_min_size(
                Pos2::new(rect.left() + column as f32 * (third + gap), y),
                Vec2::new(third, h),
            )
        };
        let label = self.tr.t("chip-move-earlier");
        if self.button(
            Control::Earlier,
            at(0, y),
            Button::new(&label).enabled(state.can_earlier),
        ) {
            self.out.intents.push(Intent::Earlier);
        }
        let label = self.tr.t("chip-move-later");
        if self.button(
            Control::Later,
            at(1, y),
            Button::new(&label).enabled(state.can_later),
        ) {
            self.out.intents.push(Intent::Later);
        }
        let label = self.tr.t("chip-remove");
        if self.button(
            Control::Remove,
            at(2, y),
            Button::new(&label)
                .purpose(Purpose::Delete)
                .enabled(state.can_remove),
        ) {
            self.out.intents.push(Intent::Remove);
        }
        y += h + gap;
        let half = (rect.width() - gap) / 2.0;
        let add_section = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(half, h));
        let add_instrumental =
            Rect::from_min_size(Pos2::new(add_section.right() + gap, y), Vec2::new(half, h));
        let label = self.tr.t("chip-add-section");
        if self.button(
            Control::AddSection,
            add_section,
            Button::new(&label)
                .on(state.adding)
                .enabled(!state.sections.is_empty()),
        ) {
            self.out.intents.push(Intent::ToggleAdd);
        }
        let label = self.tr.t("chip-add-instrumental");
        if self.button(
            Control::AddInstrumental,
            add_instrumental,
            Button::new(&label),
        ) {
            self.out.intents.push(Intent::AddInstrumental);
        }
        y += h + self.metrics.px(patmos_kit::space::SM);

        // The sections the "+ seção" button offers: a few rows, scrolling.
        if state.adding && !state.sections.is_empty() {
            let rows = state.sections.len().min(EDITOR_PICK_ROWS) as f32;
            let list_h = rows * h + (rows - 1.0) * gap;
            let list = Rect::from_min_size(
                Pos2::new(rect.left(), y.min(rect.bottom())),
                Vec2::new(rect.width(), list_h.min((rect.bottom() - y).max(0.0))),
            );
            self.section_list(list);
            y = list.bottom() + self.metrics.px(patmos_kit::space::SM);
        }

        // The chips, wrapped, in what is left.
        let area = Rect::from_min_max(Pos2::new(rect.left(), y.min(rect.bottom())), rect.max);
        self.chips(area);
    }

    fn chips(&mut self, area: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let gap = metrics.px(patmos_kit::space::XS);
        if state.chips.is_empty() {
            let line = Rect::from_min_size(area.min, Vec2::new(area.width(), h));
            patmos_kit::paint_text(
                self.ui,
                line,
                &self.tr.t("arrangement-no-steps"),
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                self.ui.theme().text.muted,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let chip_w = metrics.px(ARR_CHIP_W);
        let per_row = (((area.width() + gap) / (chip_w + gap)).floor() as usize).max(1);
        let mut child = patmos_kit::place(self.ui, area, "arrangement-chips");
        let mut pressed = None;
        let mut placed: Vec<(Control, Rect)> = Vec::new();
        patmos_kit::scroll_y(&mut child, "arrangement-chips-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let rows = state.chips.len().div_ceil(per_row) as f32;
            let (grid, _) = ui.allocate_exact_size(
                Vec2::new(area.width(), rows * h + (rows - 1.0) * gap),
                egui::Sense::hover(),
            );
            for (index, label) in state.chips.iter().enumerate() {
                let cell = Rect::from_min_size(
                    Pos2::new(
                        grid.left() + (index % per_row) as f32 * (chip_w + gap),
                        grid.top() + (index / per_row) as f32 * (h + gap),
                    ),
                    Vec2::new(chip_w, h),
                );
                if !ui.is_rect_visible(cell) {
                    continue;
                }
                let mut chip = patmos_kit::place(ui, cell, ("arrangement-chip", index));
                let response = Button::new(label)
                    .on(state.selected == Some(index))
                    .width(Width::Fill)
                    .show(&mut chip, metrics, ("arrangement-chip-button", index));
                if response.intent.is_some() {
                    pressed = Some(index);
                }
                if area.contains_rect(cell) {
                    placed.push((Control::Chip(index), cell));
                }
            }
        });
        self.out.controls.extend(placed);
        if let Some(index) = pressed {
            self.out.intents.push(Intent::Select(index));
        }
    }

    fn section_list(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let labels: Vec<&str> = state.sections.iter().map(|row| row.menu.as_str()).collect();
        let mut child = patmos_kit::place(self.ui, rect, "arrangement-add-list");
        let mut choice = None;
        let mut grid_rect = rect;
        patmos_kit::scroll_y(&mut child, "arrangement-add-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let response = patmos_kit::choice_grid(
                ui,
                metrics,
                "arrangement-add-grid",
                patmos_kit::ChoiceGrid {
                    labels: &labels,
                    selected: None,
                    columns: 1,
                    enabled: true,
                    item_enabled: &[],
                    width: (rect.width() - self.metrics.px(patmos_kit::space::SM) * 2.0)
                        / metrics.scale,
                },
            );
            grid_rect = response.rect;
            if let Some(patmos_kit::ChoiceIntent::Choose(index)) = response.intent {
                choice = Some(index);
            }
        });
        let step = metrics.px(patmos_kit::size::CONTROL) + metrics.px(patmos_kit::space::XS);
        for index in 0..labels.len() {
            let cell = Rect::from_min_size(
                Pos2::new(grid_rect.left(), grid_rect.top() + index as f32 * step),
                Vec2::new(grid_rect.width(), metrics.px(patmos_kit::size::CONTROL)),
            );
            if cell.intersects(rect) {
                self.out
                    .controls
                    .push((Control::Section(index), cell.intersect(rect)));
            }
        }
        if let Some(index) = choice {
            self.out.intents.push(Intent::InsertSection(index));
        }
    }

    // The section table ---------------------------------------------------------------------

    fn table(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        if state.sections.is_empty() {
            return;
        }
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let gap = self.metrics.px(patmos_kit::space::SM);
        let label_w = metrics.px(ARR_LABEL_W);
        let name_w = metrics.px(ARR_NAME_W).min(rect.width() * ARR_NAME_SHARE);
        let head = Rect::from_min_size(
            rect.min,
            Vec2::new(rect.width(), metrics.px(patmos_kit::size::CAPTION_H)),
        );
        let column = |x: f32, w: f32| {
            Rect::from_min_size(Pos2::new(x, head.top()), Vec2::new(w, head.height()))
        };
        let name_x = rect.left() + label_w + gap;
        let first_x = name_x + name_w + gap;
        self.label(column(rect.left(), label_w), &self.tr.t("section-label"));
        self.label(column(name_x, name_w), &self.tr.t("section-name"));
        self.label(
            column(first_x, (rect.right() - first_x).max(0.0)),
            &self.tr.t("section-first-line"),
        );
        let list = Rect::from_min_max(Pos2::new(rect.left(), head.bottom() + gap), rect.max);
        let mut child = patmos_kit::place(self.ui, list, "arrangement-table");
        let mut typed: Vec<Intent> = Vec::new();
        let mut placed: Vec<(Control, Rect)> = Vec::new();
        patmos_kit::scroll_y(&mut child, "arrangement-table-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, gap);
            for (index, row) in state.sections.iter().enumerate() {
                let (cell, _) =
                    ui.allocate_exact_size(Vec2::new(rect.width(), h), egui::Sense::hover());
                let label = Rect::from_min_size(cell.min, Vec2::new(label_w, h));
                let name = Rect::from_min_size(
                    Pos2::new(cell.left() + label_w + gap, cell.top()),
                    Vec2::new(name_w, h),
                );
                let first = Rect::from_min_max(
                    Pos2::new(name.right() + gap, cell.top()),
                    cell.right_bottom(),
                );
                let mut text = row.label.clone();
                if self.edit(ui, label, &mut text, "", ("arrangement-label", index)) {
                    typed.push(Intent::Label(index, text));
                }
                let mut text = row.name.clone();
                if self.edit(
                    ui,
                    name,
                    &mut text,
                    &row.name_hint,
                    ("arrangement-name", index),
                ) {
                    typed.push(Intent::Name(index, text));
                }
                patmos_kit::paint_text(
                    ui,
                    first,
                    &row.first_line,
                    patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                    ui.theme().text.soft,
                    Align2::LEFT_CENTER,
                );
                placed.push((Control::Label(index), label));
                placed.push((Control::Name(index), name));
            }
        });
        self.out.controls.extend(placed);
        self.out.intents.extend(typed);
    }

    /// A one-line box in `rect`. Returns whether the text was typed in.
    fn edit(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        text: &mut String,
        hint: &str,
        id: impl std::hash::Hash + std::fmt::Debug,
    ) -> bool {
        let mut child = patmos_kit::place(ui, rect, id);
        let response = patmos_kit::edit_in(
            &mut child,
            self.metrics,
            rect,
            TextInput {
                text,
                hint,
                enabled: true,
                on: false,
                width: rect.width() / self.metrics.scale,
                password: false,
                number: false,
                focus: false,
                select_all: false,
                invalid: false,
            },
        );
        response.intent == Some(patmos_kit::TextIntent::Changed)
    }

    // The footer ----------------------------------------------------------------------------

    fn footer(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let gap = self.metrics.px(patmos_kit::space::SM);
        let button_w = metrics.px(patmos_kit::BUTTON_W);
        let save = Rect::from_min_size(
            Pos2::new(rect.right() - button_w, rect.top()),
            Vec2::new(button_w, rect.height()),
        );
        let mut left = save.left();
        if state.is_item {
            let restore = Rect::from_min_size(
                Pos2::new(save.left() - gap - button_w, rect.top()),
                Vec2::new(button_w, rect.height()),
            );
            left = restore.left();
            let label = self.tr.t("restore-arrangement");
            if self.button(Control::Restore, restore, Button::new(&label)) {
                self.out.intents.push(Intent::Restore);
            }
        }
        if let Some(problem) = state.problem {
            let text = Rect::from_min_max(
                rect.min,
                Pos2::new((left - gap).max(rect.left()), rect.bottom()),
            );
            patmos_kit::paint_text(
                self.ui,
                text,
                problem,
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                self.ui.theme().black_text,
                Align2::LEFT_CENTER,
            );
        }
        let label = self.tr.t("save");
        if self.button(
            Control::Save,
            save,
            Button::new(&label)
                .purpose(Purpose::Save)
                .enabled(state.can_save),
        ) {
            self.out.intents.push(Intent::Save);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        size: Vec2,
        scale: f32,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(80.0, 80.0), size);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, Metrics::new(scale), tr, state));
            },
        )
        .drop_without_applying_deltas();
        (out.expect("a frame"), rect)
    }

    struct Data {
        chips: Vec<String>,
        sections: Vec<SectionRow>,
    }

    fn data(count: usize) -> Data {
        Data {
            chips: (0..count).map(|n| (n % 3 + 1).to_string()).collect(),
            sections: (1..=3)
                .map(|n| SectionRow {
                    label: n.to_string(),
                    name: String::new(),
                    name_hint: format!("Seção {n}"),
                    first_line: "Graça que me alcançou".to_owned(),
                    menu: format!("{n}  Seção {n}"),
                })
                .collect(),
        }
    }

    fn state(data: &Data, adding: bool, is_item: bool, can_save: bool) -> State<'_> {
        State {
            chips: &data.chips,
            selected: Some(1),
            can_earlier: true,
            can_later: true,
            can_remove: true,
            sections: &data.sections,
            adding,
            problem: (!can_save).then_some("O rótulo \"1\" está repetido."),
            can_save,
            is_item,
        }
    }

    fn pointer(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, state, size, 1.0, Vec::new());
        let (first, _) = render(&ctx, &tr, state, size, 1.0, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            pointer(pos, true),
            pointer(pos, false),
        ];
        render(&ctx, &tr, state, size, 1.0, events).0.intents
    }

    #[test]
    fn every_control_of_the_old_editor_is_drawn_inside_the_sheet() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for (size, scale) in [
                (Vec2::new(1104.0, 580.0), 1.0),
                (Vec2::new(828.0, 435.0), 0.75),
            ] {
                for (adding, is_item) in [(false, true), (true, false)] {
                    let data = data(14);
                    let state = state(&data, adding, is_item, true);
                    let ctx = fresh();
                    let _ = render(&ctx, &tr, &state, size, scale, Vec::new());
                    let (out, rect) = render(&ctx, &tr, &state, size, scale, Vec::new());
                    let drawn = |control| out.controls.iter().any(|(found, _)| *found == control);
                    for control in [
                        Control::Chip(0),
                        Control::Earlier,
                        Control::Later,
                        Control::Remove,
                        Control::AddSection,
                        Control::AddInstrumental,
                        Control::Label(0),
                        Control::Name(2),
                        Control::Save,
                    ] {
                        assert!(drawn(control), "{language} {control:?}");
                    }
                    assert_eq!(drawn(Control::Restore), is_item);
                    assert_eq!(drawn(Control::Section(0)), adding);
                    let flat: Vec<&(Control, Rect)> = out.controls.iter().collect();
                    for (control, placed) in &flat {
                        assert!(
                            rect.expand(0.5).contains_rect(*placed),
                            "{language} {size:?} {control:?} {placed:?}"
                        );
                    }
                    // The buttons never sit on each other (the add list and the chips can share
                    // the column only if the chips fit above it).
                    let solid: Vec<&&(Control, Rect)> = flat
                        .iter()
                        .filter(|(control, _)| {
                            !matches!(control, Control::Section(_) | Control::Chip(_))
                        })
                        .collect();
                    for (index, (a, ra)) in solid.iter().map(|pair| (&pair.0, pair.1)).enumerate() {
                        for (b, rb) in solid.iter().skip(index + 1).map(|pair| (&pair.0, pair.1)) {
                            assert!(
                                !ra.shrink(0.5).intersects(rb.shrink(0.5)),
                                "{language} {size:?} {a:?} overlaps {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn each_button_asks_for_its_intent() {
        let data = data(3);
        let state = state(&data, true, true, true);
        assert_eq!(click(&state, Control::Chip(2)), vec![Intent::Select(2)]);
        assert_eq!(click(&state, Control::Earlier), vec![Intent::Earlier]);
        assert_eq!(click(&state, Control::Later), vec![Intent::Later]);
        assert_eq!(click(&state, Control::Remove), vec![Intent::Remove]);
        assert_eq!(click(&state, Control::AddSection), vec![Intent::ToggleAdd]);
        assert_eq!(
            click(&state, Control::AddInstrumental),
            vec![Intent::AddInstrumental]
        );
        assert_eq!(click(&state, Control::Restore), vec![Intent::Restore]);
        assert_eq!(click(&state, Control::Save), vec![Intent::Save]);
        assert_eq!(
            click(&state, Control::Section(0)),
            vec![Intent::InsertSection(0)]
        );
    }

    #[test]
    fn save_is_off_while_the_song_is_invalid_and_disabled_buttons_stay_quiet() {
        let data = data(3);
        let off = state(&data, false, false, false);
        assert!(click(&off, Control::Save).is_empty());
        let mut ends = state(&data, false, false, true);
        ends.can_earlier = false;
        assert!(click(&ends, Control::Earlier).is_empty());
        let empty = Data {
            chips: Vec::new(),
            sections: Vec::new(),
        };
        let mut none = state(&empty, false, false, true);
        none.selected = None;
        none.can_earlier = false;
        none.can_later = false;
        none.can_remove = false;
        assert!(click(&none, Control::AddSection).is_empty());
        assert_eq!(
            click(&none, Control::AddInstrumental),
            vec![Intent::AddInstrumental]
        );
    }

    #[test]
    fn typing_in_the_table_comes_back_with_the_row() {
        let data = data(3);
        let state = state(&data, false, false, true);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let (first, _) = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let name = first
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Name(1))
            .expect("name")
            .1
            .center();
        let _ = render(
            &ctx,
            &tr,
            &state,
            size,
            1.0,
            vec![
                egui::Event::PointerMoved(name),
                pointer(name, true),
                pointer(name, false),
            ],
        );
        let (typed, _) = render(
            &ctx,
            &tr,
            &state,
            size,
            1.0,
            vec![egui::Event::Text("V".to_owned())],
        );
        assert_eq!(typed.intents, vec![Intent::Name(1, "V".to_owned())]);
    }

    #[test]
    fn the_arrangement_sheet_does_not_scroll_at_1280_by_680_or_at_the_smallest_scale_in_both_languages()
     {
        use super::super::shell::{Slot, body_of};
        for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let (rect, metrics) = body_of(size, Slot::SheetWide);
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                for (adding, is_item) in [(false, true), (true, false), (true, true)] {
                    let data = data(3);
                    let state = state(&data, adding, is_item, true);
                    let ctx = fresh();
                    let mut over = f32::MIN;
                    let mut out = None;
                    for _ in 0..2 {
                        patmos_kit::scroll_probe_reset(&ctx);
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                ..Default::default()
                            },
                            |ui| out = Some(body(ui, rect, metrics, &tr, &state)),
                        )
                        .drop_without_applying_deltas();
                        over = patmos_kit::scroll_overflow(&ctx);
                    }
                    assert!(
                        over <= 0.5,
                        "{language} {size:?} adding={adding}: overflows by {over}"
                    );
                    for (control, placed) in &out.expect("a frame").controls {
                        assert!(
                            rect.expand(0.5).contains_rect(*placed),
                            "{language} {size:?} {control:?} {placed:?} leaves {rect:?}"
                        );
                    }
                }
            }
        }
    }
}
