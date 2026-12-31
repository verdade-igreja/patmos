//! Making and opening run orders, and the run-order templates ("modelos de roteiro").
//!
//! Two pages of the "Roteiro" menu and the template editor in the sheet:
//!
//! - "Roteiros" ([`orders`]): the run orders on the left, upcoming then past, the open one
//!   marked; a click opens one, its right-click menu copies it. On the right, "Novo roteiro":
//!   what it starts from (a template, "Em branco", or the copied run order), its day, its time
//!   and its name; "Criar roteiro" (or Enter) in the foot makes it.
//! - "Modelos de roteiro": the templates; one opens the editor.
//! - The editor ([`Editor`]): name, sections, times and checklist. It works on a draft the
//!   application keeps; nothing is stored until the green "Salvar modelo".
//!
//! Everything takes plain, owned data and returns intents. A question ("this ends what is live")
//! is asked in a dialog over the page.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, TextRole};

mod orders;
pub(super) use orders::show as orders_page;

const SETUP_TIME_W: f32 = 96.0;
const SETUP_ADD_W: f32 = 120.0;

/// What a new run order starts from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Start {
    #[default]
    Blank,
    Template(i64),
    /// A copy of this run order.
    Copy(i64),
}

/// A run-order template in a list.
#[derive(Clone)]
pub(crate) struct TemplateEntry {
    pub id: i64,
    pub name: String,
    /// `HH:MM`, earliest first.
    pub times: Vec<String>,
    pub sections: Vec<String>,
}

/// A run order in the list.
#[derive(Clone)]
pub(crate) struct RunEntry {
    pub id: i64,
    pub name: String,
    /// Its day and time as written for the operator: "hoje · 09:00", "qua 18 dez".
    pub when: String,
    /// It is the run order open now.
    pub current: bool,
    /// "Excluir" is on: not the open run order while something is live.
    pub can_delete: bool,
}

/// What the operator is asked before something that ends what is live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    Create,
    Open,
}

/// The "Roteiros" page.
#[derive(Clone)]
pub(crate) struct OrdersIn {
    /// Today and later, soonest first.
    pub upcoming: Vec<RunEntry>,
    /// Before today, newest first.
    pub past: Vec<RunEntry>,
    pub templates: Vec<TemplateEntry>,
    pub start: Start,
    /// What "Copiar o último" copies: the latest run order of the day's weekday.
    pub last: Option<RunEntry>,
    /// The copied run order, when it is not [`Self::last`]: its name and day.
    pub copy_of: Option<(String, String)>,
    /// The form changes this run order's name, day and time instead of making one.
    pub editing: Option<i64>,
    /// The name field takes the keyboard this frame.
    pub focus_name: bool,
    /// The new run order's day as written: "dom 29 dez".
    pub day: String,
    /// The times offered before "Outro".
    pub times: Vec<String>,
    /// The chosen one of `times`; `None` is "Outro".
    pub time: Option<usize>,
    /// What "Outro" holds: `HH:MM`, or empty for no time.
    pub other: String,
    /// `other` is not `HH:MM`.
    pub other_bad: bool,
    pub name: String,
    /// "Criar roteiro" has what it needs.
    pub ready: bool,
    pub confirm: Option<Confirm>,
}

pub(crate) struct TemplatesIn {
    pub templates: Vec<TemplateEntry>,
}

/// The page of the open "Roteiro" topic.
pub(crate) enum Page {
    Orders(Box<OrdersIn>),
    Templates(TemplatesIn),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Start(Start),
    /// The day stepper: days to add.
    Day(i32),
    /// One of the offered times.
    Time(String),
    /// "Outro", holding this text.
    Other(String),
    Name(String),
    /// "Editar modelos…".
    EditTemplates,
    /// "+ Novo modelo".
    NewTemplate,
    Create,
    Open(i64),
    ConfirmYes,
    ConfirmNo,
    Edit(i64),
    /// "Renomear" (`name`) or "Mudar dia e horário" of a run order: the form shows it.
    EditRun {
        id: i64,
        name: bool,
    },
    SaveRun,
    CancelRun,
    /// "Excluir": at once, with "Desfazer".
    DeleteRun(i64),
}

/// What the template editor shows: the draft.
pub(crate) struct Editor {
    pub name: String,
    pub sections: Vec<String>,
    pub times: Vec<String>,
    pub checks: Vec<String>,
    /// One flag per time: it is not `HH:MM`.
    pub bad_times: Vec<bool>,
    /// "Salvar modelo" is on: a name, and every time is `HH:MM`.
    pub can_save: bool,
    /// What the last save said, when it failed.
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EditorIntent {
    Name(String),
    Section(usize, String),
    MoveSection(usize, Direction),
    RemoveSection(usize),
    AddSection,
    Time(usize, String),
    RemoveTime(usize),
    AddTime,
    Check(usize, String),
    RemoveCheck(usize),
    AddCheck,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Direction {
    Up,
    Down,
}

/// A control the view drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    /// A run order of the list: the upcoming ones, then the past ones.
    Run(usize),
    /// The "⋯" of that run order.
    Menu(usize),
    /// "Cancelar" of the form that changes a run order.
    Cancel,
    /// A start card: the templates, "Em branco", then the copy.
    Card(usize),
    EditTemplates,
    DayBack,
    DayOn,
    Time(usize),
    Other,
    Name,
    NewTemplate,
    Create,
    Yes,
    No,
    Edit(usize),
    Save,
    AddSection,
    AddTime,
    AddCheck,
    RemoveSection(usize),
    RemoveTime(usize),
    RemoveCheck(usize),
    MoveSection(usize, Direction),
}

pub(crate) struct Out<I> {
    pub intents: Vec<I>,
    pub controls: Vec<(Control, Rect)>,
}

impl<I> Out<I> {
    fn new() -> Self {
        Self {
            intents: Vec::new(),
            controls: Vec::new(),
        }
    }
}

/// The label of a template in a list: its name and its times.
pub(crate) fn template_label(entry: &TemplateEntry) -> String {
    if entry.times.is_empty() {
        entry.name.clone()
    } else {
        format!("{} · {}", entry.name, entry.times.join(" · "))
    }
}

/// Draws "Modelos de roteiro" in `rect`, the body of the topic page.
pub(super) fn templates_body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &TemplatesIn,
) -> Out<Intent> {
    let mut out = Out::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut view = View {
        ui,
        metrics,
        tr,
        out: &mut out,
    };
    view.templates_page(rect, state);
    out
}

/// Draws the template editor in `rect`, the body of the sheet.
pub(super) fn editor_body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    editor: &Editor,
) -> Out<EditorIntent> {
    let mut out = Out::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut view = View {
        ui,
        metrics,
        tr,
        out: &mut out,
    };
    view.editor(rect, editor);
    out
}

struct View<'a, I> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    out: &'a mut Out<I>,
}

impl<I> View<'_, I> {
    fn gap(&self) -> f32 {
        self.metrics.px(patmos_kit::space::SM)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(patmos_kit::size::CONTROL)
    }

    /// A caption in a flow.
    fn caption(ui: &mut egui::Ui, metrics: Metrics, text: &str) {
        patmos_kit::section_header(ui, metrics, ("setup-caption", text), text);
    }

    /// A line of plain text in a flow.
    fn note(ui: &mut egui::Ui, metrics: Metrics, width: f32, text: &str, color: egui::Color32) {
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(width, metrics.px(patmos_kit::size::CONTROL)),
            egui::Sense::hover(),
        );
        patmos_kit::paint_text(
            ui,
            rect,
            text,
            metrics.font(TextRole::Body),
            color,
            Align2::LEFT_CENTER,
        );
    }

    /// A button of the standard height and `width` (at scale 1) in a flow.
    fn button(
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl std::hash::Hash + std::fmt::Debug,
        label: &str,
        tone: Purpose,
        enabled: bool,
        width: f32,
    ) -> (bool, Rect) {
        let response = patmos_kit::Button::new(label)
            .purpose(tone)
            .width(patmos_kit::Width::Fixed(width))
            .enabled(enabled)
            .show(ui, metrics, id);
        (response.intent.is_some(), response.rect)
    }

    /// A grid of pick-one buttons in a flow. Returns the index pressed and the rectangle of
    /// every button.
    fn grid(
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: &'static str,
        labels: &[String],
        selected: Option<usize>,
        columns: usize,
        width_px: f32,
    ) -> (Option<usize>, Vec<Rect>) {
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let response = patmos_kit::choice_list(
            ui,
            metrics,
            id,
            patmos_kit::ChoiceGrid {
                labels: &refs,
                selected,
                columns,
                enabled: true,
                item_enabled: &[],
                width: width_px / metrics.scale,
            },
        );
        let columns = columns.max(1);
        let gap = metrics.px(patmos_kit::space::XS);
        let h = metrics.px(patmos_kit::size::CONTROL);
        let cell_w = (response.rect.width() - gap * (columns - 1) as f32) / columns as f32;
        let rects = (0..labels.len())
            .map(|index| {
                Rect::from_min_size(
                    Pos2::new(
                        response.rect.left() + (index % columns) as f32 * (cell_w + gap),
                        response.rect.top() + (index / columns) as f32 * (h + gap),
                    ),
                    Vec2::new(cell_w, h),
                )
            })
            .collect();
        let chosen = response
            .intent
            .map(|patmos_kit::ChoiceIntent::Choose(index)| index);
        (chosen, rects)
    }

    /// The body and the pinned footer button of a page: returns the body rectangle.
    fn split(&self, area: Rect) -> (Rect, Rect) {
        let footer = Rect::from_min_size(
            Pos2::new(area.left(), area.bottom() - self.button_h()),
            Vec2::new(area.width(), self.button_h()),
        );
        let body = Rect::from_min_max(
            area.min,
            Pos2::new(area.right(), (footer.top() - self.gap()).max(area.top())),
        );
        (body, footer)
    }
}

impl View<'_, Intent> {
    fn templates_page(&mut self, area: Rect, state: &TemplatesIn) {
        let metrics = self.metrics;
        let gap = self.gap();
        let (body, footer) = self.split(area);
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = patmos_kit::place(self.ui, body, "setup-templates-body");
        patmos_kit::scroll_y(&mut child, "setup-templates-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if state.templates.is_empty() {
                Self::note(
                    ui,
                    metrics,
                    body.width(),
                    &self.tr.t("setup-no-templates"),
                    ui.theme().text.muted,
                );
                return;
            }
            let labels: Vec<String> = state.templates.iter().map(template_label).collect();
            let (chosen, rects) = Self::grid(
                ui,
                metrics,
                "setup-edit-list",
                &labels,
                None,
                1,
                body.width(),
            );
            for (index, rect) in rects.into_iter().enumerate() {
                controls.push((Control::Edit(index), rect));
            }
            if let Some(index) = chosen {
                intents.push(Intent::Edit(state.templates[index].id));
            }
        });
        let _ = gap;
        self.out.intents.extend(intents);
        self.out.controls.extend(controls);
        let label = self.tr.t("setup-new-template");
        let mut footer_ui = patmos_kit::place(self.ui, footer, "setup-new-template-footer");
        let (pressed, rect) = Self::button(
            &mut footer_ui,
            metrics,
            "setup-new-template",
            &label,
            Purpose::Add,
            true,
            footer.width() / metrics.scale,
        );
        self.out.controls.push((Control::NewTemplate, rect));
        if pressed {
            self.out.intents.push(Intent::NewTemplate);
        }
    }
}

#[derive(Clone, Copy)]
enum SmallButton {
    Up,
    Down,
    Remove,
}

impl View<'_, EditorIntent> {
    fn editor(&mut self, area: Rect, editor: &Editor) {
        let metrics = self.metrics;
        let gap = self.gap();
        let (mut body, footer) = self.split(area);
        // The failure of the last save sits just above the footer button.
        let error_h = self.button_h();
        if editor.error.is_some() {
            let error = Rect::from_min_size(
                Pos2::new(body.left(), body.bottom() - error_h),
                Vec2::new(body.width(), error_h),
            );
            body.max.y = (error.top() - gap).max(body.top());
            if let Some(text) = &editor.error {
                patmos_kit::paint_text(
                    self.ui,
                    error,
                    text,
                    metrics.font(TextRole::Body),
                    self.ui.theme().tones.danger.fill,
                    Align2::LEFT_CENTER,
                );
            }
        }
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = patmos_kit::place(self.ui, body, "setup-editor-body");
        let width = body.width();
        patmos_kit::scroll_y(&mut child, "setup-editor-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.fields(ui, width, editor, &mut intents, &mut controls);
        });
        self.out.intents.extend(intents);
        self.out.controls.extend(controls);
        let label = self.tr.t("setup-save-template");
        let mut footer_ui = patmos_kit::place(self.ui, footer, "setup-save-footer");
        let (pressed, rect) = Self::button(
            &mut footer_ui,
            metrics,
            "setup-save-template",
            &label,
            Purpose::Save,
            editor.can_save,
            footer.width() / metrics.scale,
        );
        self.out.controls.push((Control::Save, rect));
        if pressed {
            self.out.intents.push(EditorIntent::Save);
        }
    }

    /// A text field in a flow, `width` wide (at scale 1). Returns the new text when it changed.
    fn field(
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl std::hash::Hash + std::fmt::Debug,
        text: &str,
        width: f32,
        invalid: bool,
    ) -> Option<String> {
        let mut value = text.to_owned();
        let response = patmos_kit::text_input(
            ui,
            metrics,
            id,
            patmos_kit::TextInput {
                text: &mut value,
                hint: "",
                enabled: true,
                on: false,
                width,
                password: false,
                number: false,
                focus: false,
                select_all: false,
                invalid,
            },
        );
        (response.intent == Some(patmos_kit::TextIntent::Changed)).then_some(value)
    }

    fn fields(
        &self,
        ui: &mut egui::Ui,
        width_px: f32,
        editor: &Editor,
        intents: &mut Vec<EditorIntent>,
        controls: &mut Vec<(Control, Rect)>,
    ) {
        let metrics = self.metrics;
        let gap = self.gap();
        let width = width_px / metrics.scale;
        let icon = patmos_kit::size::CONTROL;
        let step = icon + patmos_kit::space::SM;
        // Leaves room for the scroll bar.
        let list_w = width - patmos_kit::space::SM * 2.0;
        let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                add(ui);
            });
            ui.add_space(gap);
        };
        let small = |ui: &mut egui::Ui,
                     id: (&'static str, usize),
                     which: SmallButton,
                     enabled: bool|
         -> (bool, Rect) {
            let (icon, tip, tone) = match which {
                SmallButton::Up => (patmos_kit::Icon::ArrowUp, "setup-move-up", Purpose::Plain),
                SmallButton::Down => (
                    patmos_kit::Icon::ArrowDown,
                    "setup-move-down",
                    Purpose::Plain,
                ),
                SmallButton::Remove => (patmos_kit::Icon::Trash, "setup-remove", Purpose::Delete),
            };
            let response = patmos_kit::IconButton::new(icon, &self.tr.t(tip))
                .purpose(tone)
                .enabled(enabled)
                .show(ui, metrics, id);
            (response.intent.is_some(), response.rect)
        };

        Self::caption(ui, metrics, &self.tr.t("setup-name"));
        if let Some(name) = Self::field(
            ui,
            metrics,
            "setup-editor-name",
            &editor.name,
            list_w,
            false,
        ) {
            intents.push(EditorIntent::Name(name));
        }
        ui.add_space(gap);

        Self::caption(ui, metrics, &self.tr.t("setup-sections"));
        let last = editor.sections.len().saturating_sub(1);
        for (index, section) in editor.sections.iter().enumerate() {
            row(ui, &mut |ui| {
                if let Some(text) = Self::field(
                    ui,
                    metrics,
                    ("setup-section", index),
                    section,
                    list_w - 3.0 * step,
                    false,
                ) {
                    intents.push(EditorIntent::Section(index, text));
                }
                for (id, label, control, intent, enabled) in [
                    (
                        "setup-section-up",
                        SmallButton::Up,
                        Control::MoveSection(index, Direction::Up),
                        EditorIntent::MoveSection(index, Direction::Up),
                        index > 0,
                    ),
                    (
                        "setup-section-down",
                        SmallButton::Down,
                        Control::MoveSection(index, Direction::Down),
                        EditorIntent::MoveSection(index, Direction::Down),
                        index < last,
                    ),
                    (
                        "setup-section-remove",
                        SmallButton::Remove,
                        Control::RemoveSection(index),
                        EditorIntent::RemoveSection(index),
                        true,
                    ),
                ] {
                    let (pressed, rect) = small(ui, (id, index), label, enabled);
                    controls.push((control, rect));
                    if pressed {
                        intents.push(intent);
                    }
                }
            });
        }
        let (pressed, rect) = Self::button(
            ui,
            metrics,
            "setup-section-add",
            &self.tr.t("setup-add-section"),
            Purpose::Plain,
            true,
            SETUP_ADD_W,
        );
        controls.push((Control::AddSection, rect));
        if pressed {
            intents.push(EditorIntent::AddSection);
        }
        ui.add_space(gap);

        Self::caption(ui, metrics, &self.tr.t("setup-times"));
        for (index, time) in editor.times.iter().enumerate() {
            let bad = editor.bad_times.get(index).copied().unwrap_or(false);
            row(ui, &mut |ui| {
                if let Some(text) =
                    Self::field(ui, metrics, ("setup-time", index), time, SETUP_TIME_W, bad)
                {
                    intents.push(EditorIntent::Time(index, text));
                }
                let (pressed, rect) =
                    small(ui, ("setup-time-remove", index), SmallButton::Remove, true);
                controls.push((Control::RemoveTime(index), rect));
                if pressed {
                    intents.push(EditorIntent::RemoveTime(index));
                }
                if bad {
                    let (hint, _) = ui.allocate_exact_size(
                        Vec2::new(
                            metrics.px(SETUP_TIME_W),
                            metrics.px(patmos_kit::size::CONTROL),
                        ),
                        egui::Sense::hover(),
                    );
                    patmos_kit::paint_text(
                        ui,
                        hint,
                        &self.tr.t("setup-time-bad"),
                        metrics.font(TextRole::Small),
                        ui.theme().tones.danger.fill,
                        Align2::LEFT_CENTER,
                    );
                }
            });
        }
        let (pressed, rect) = Self::button(
            ui,
            metrics,
            "setup-time-add",
            &self.tr.t("setup-add-time"),
            Purpose::Plain,
            true,
            SETUP_ADD_W,
        );
        controls.push((Control::AddTime, rect));
        if pressed {
            intents.push(EditorIntent::AddTime);
        }
        ui.add_space(gap);

        Self::caption(ui, metrics, &self.tr.t("setup-checklist"));
        for (index, check) in editor.checks.iter().enumerate() {
            row(ui, &mut |ui| {
                if let Some(text) = Self::field(
                    ui,
                    metrics,
                    ("setup-check", index),
                    check,
                    list_w - step,
                    false,
                ) {
                    intents.push(EditorIntent::Check(index, text));
                }
                let (pressed, rect) =
                    small(ui, ("setup-check-remove", index), SmallButton::Remove, true);
                controls.push((Control::RemoveCheck(index), rect));
                if pressed {
                    intents.push(EditorIntent::RemoveCheck(index));
                }
            });
        }
        let (pressed, rect) = Self::button(
            ui,
            metrics,
            "setup-check-add",
            &self.tr.t("setup-add-check"),
            Purpose::Plain,
            true,
            SETUP_ADD_W,
        );
        controls.push((Control::AddCheck, rect));
        if pressed {
            intents.push(EditorIntent::AddCheck);
        }
    }
}

#[cfg(test)]
mod tests;
