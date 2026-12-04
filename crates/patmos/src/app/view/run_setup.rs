//! Making and opening run orders, and the run-order templates ("modelos de roteiro").
//!
//! Three pages of the "Roteiro" menu's topic panel and the template editor in the sheet:
//!
//! - "Novo roteiro": three mode buttons ("Em branco", "Modelo", "Copiar"). "Modelo" shows the
//!   templates as a two-column grid, a small yellow "Criar novo modelo" and then the chosen
//!   template's times as a grid (a single time is already chosen). "Copiar" lists the last
//!   run orders. The green "Criar roteiro" is pinned at the bottom and stays off until the mode
//!   has what it needs.
//! - "Usar roteiro anterior": the run orders by date, each with "Abrir" and "Copiar".
//! - "Modelos de roteiro": the templates; one opens the editor.
//! - The editor ([`Editor`]): name, sections, times and checklist. It works on a draft the
//!   application keeps; nothing is stored until the green "Salvar modelo".
//!
//! Everything takes plain, owned data and returns intents. A question ("this ends what is live")
//! replaces the body of its page until answered.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use crate::i18n::Tr;
use crate::kit::{self, ButtonRole, Metrics, RoleButton, RoleIntent};

/// How a new run order starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Blank,
    Template,
    Copy,
}

const MODES: [(Mode, &str); 3] = [
    (Mode::Blank, "setup-mode-blank"),
    (Mode::Template, "setup-mode-template"),
    (Mode::Copy, "setup-mode-copy"),
];

/// A run-order template in a list.
pub(crate) struct TemplateEntry {
    pub id: i64,
    pub name: String,
    /// `HH:MM`, earliest first.
    pub times: Vec<String>,
}

/// A run order in a list.
pub(crate) struct RunEntry {
    pub id: i64,
    pub name: String,
    /// The date as written for the operator.
    pub when: String,
    /// It is the run order open now.
    pub current: bool,
}

/// What the operator is asked before something that ends what is live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    Create,
    Open,
    Copy,
}

pub(crate) struct NewIn {
    pub mode: Mode,
    pub templates: Vec<TemplateEntry>,
    pub template: Option<i64>,
    pub time: Option<String>,
    /// The last run orders, newest first.
    pub recent: Vec<RunEntry>,
    pub source: Option<i64>,
    /// "Criar roteiro" has what it needs.
    pub ready: bool,
    pub confirm: Option<Confirm>,
}

pub(crate) struct PreviousIn {
    pub runs: Vec<RunEntry>,
    pub confirm: Option<Confirm>,
}

pub(crate) struct TemplatesIn {
    pub templates: Vec<TemplateEntry>,
}

/// The page of the open "Roteiro" topic.
pub(crate) enum Page {
    New(NewIn),
    Previous(PreviousIn),
    Templates(TemplatesIn),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Mode(Mode),
    Template(i64),
    Time(String),
    Source(i64),
    /// The yellow "Criar novo modelo" or "+ Novo modelo".
    NewTemplate,
    Create,
    Open(i64),
    Copy(i64),
    ConfirmYes,
    ConfirmNo,
    Edit(i64),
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
    Mode(usize),
    Template(usize),
    Time(usize),
    Source(usize),
    NewTemplate,
    Create,
    Open(usize),
    Copy(usize),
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

/// Draws a page in `rect`, the body of the topic panel.
pub(super) fn page_body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &Page,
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
    match page {
        Page::New(state) => view.new_page(rect, state),
        Page::Previous(state) => view.previous_page(rect, state),
        Page::Templates(state) => view.templates_page(rect, state),
    }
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
        self.metrics.px(kit::GAP)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(kit::COMMAND_H)
    }

    fn at(&mut self, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Ui {
        self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        )
    }

    /// A caption in a flow.
    fn caption(ui: &mut egui::Ui, metrics: Metrics, width: f32, text: &str) {
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(width, metrics.px(kit::SETUP_LABEL_H)),
            egui::Sense::hover(),
        );
        kit::paint_text(
            ui,
            rect,
            text,
            kit::semibold(metrics.px(kit::FONT_SMALL)),
            kit::MUTED,
            Align2::LEFT_CENTER,
        );
    }

    /// A line of plain text in a flow.
    fn note(ui: &mut egui::Ui, metrics: Metrics, width: f32, text: &str, color: egui::Color32) {
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(width, metrics.px(kit::COMMAND_H)),
            egui::Sense::hover(),
        );
        kit::paint_text(
            ui,
            rect,
            text,
            kit::regular(metrics.px(kit::FONT_BODY)),
            color,
            Align2::LEFT_CENTER,
        );
    }

    /// A role button of the standard height and `width` (at scale 1) in a flow.
    fn role(
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl std::hash::Hash + std::fmt::Debug,
        label: &str,
        role: ButtonRole,
        enabled: bool,
        width: f32,
    ) -> (bool, Rect) {
        let response = kit::role_button(
            ui,
            metrics,
            id,
            RoleButton {
                label,
                role,
                enabled,
                width,
            },
        );
        (response.intent == Some(RoleIntent::Press), response.rect)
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
        let response = kit::choice_grid(
            ui,
            metrics,
            id,
            kit::ChoiceGrid {
                labels: &refs,
                selected,
                columns,
                enabled: true,
                width: width_px / metrics.scale,
            },
        );
        let columns = columns.max(1);
        let gap = metrics.px(kit::CHOICE_GAP);
        let h = metrics.px(kit::COMMAND_H);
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
            .map(|kit::ChoiceIntent::Choose(index)| index);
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
    fn confirm(&mut self, area: Rect, which: Confirm) {
        let metrics = self.metrics;
        let (title, body) = match which {
            Confirm::Create => ("setup-confirm-create", "setup-confirm-create-body"),
            Confirm::Open => ("setup-confirm-open", "setup-confirm-open-body"),
            Confirm::Copy => ("setup-confirm-copy", "setup-confirm-copy-body"),
        };
        let (title, body) = (self.tr.t(title), self.tr.t(body));
        let (yes, no) = (
            self.tr.t("setup-confirm-yes"),
            self.tr.t("setup-confirm-no"),
        );
        let mut child = self.at(area, "setup-confirm");
        let response = kit::confirm_dialog(
            &mut child,
            metrics,
            "setup-confirm-dialog",
            kit::ConfirmDialog {
                title: &title,
                body: &body,
                confirm_label: &yes,
                cancel_label: &no,
                enabled: true,
                confirm_on: true,
            },
        );
        self.out.controls.push((Control::Yes, response.confirm));
        self.out.controls.push((Control::No, response.cancel));
        match response.intent {
            Some(kit::ConfirmIntent::Confirm) => self.out.intents.push(Intent::ConfirmYes),
            Some(kit::ConfirmIntent::Cancel) => self.out.intents.push(Intent::ConfirmNo),
            None => {}
        }
    }

    fn new_page(&mut self, area: Rect, state: &NewIn) {
        if let Some(which) = state.confirm {
            self.confirm(area, which);
            return;
        }
        let metrics = self.metrics;
        let (body, footer) = self.split(area);
        let width = body.width();
        let gap = self.gap();
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = self.at(body, "setup-new-body");
        child.set_clip_rect(body);
        egui::ScrollArea::vertical()
            .id_salt("setup-new-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let labels: Vec<String> = MODES.iter().map(|(_, id)| self.tr.t(id)).collect();
                let selected = MODES.iter().position(|(mode, _)| *mode == state.mode);
                let (chosen, rects) = Self::grid(
                    ui,
                    metrics,
                    "setup-modes",
                    &labels,
                    selected,
                    kit::SETUP_MODE_COLUMNS,
                    width,
                );
                for (index, rect) in rects.into_iter().enumerate() {
                    controls.push((Control::Mode(index), rect));
                }
                if let Some(index) = chosen {
                    intents.push(Intent::Mode(MODES[index].0));
                }
                ui.add_space(gap);
                match state.mode {
                    Mode::Blank => {}
                    Mode::Template => {
                        self.template_mode(ui, width, state, &mut intents, &mut controls)
                    }
                    Mode::Copy => self.copy_mode(ui, width, state, &mut intents, &mut controls),
                }
            });
        self.out.intents.extend(intents);
        self.out.controls.extend(controls);
        let label = self.tr.t("setup-create");
        let mut footer_ui = self.at(footer, "setup-create-footer");
        let (pressed, rect) = Self::role(
            &mut footer_ui,
            metrics,
            "setup-create",
            &label,
            ButtonRole::Save,
            state.ready,
            footer.width() / metrics.scale,
        );
        self.out.controls.push((Control::Create, rect));
        if pressed {
            self.out.intents.push(Intent::Create);
        }
    }

    fn template_mode(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        state: &NewIn,
        intents: &mut Vec<Intent>,
        controls: &mut Vec<(Control, Rect)>,
    ) {
        let metrics = self.metrics;
        let gap = self.gap();
        let labels: Vec<String> = state.templates.iter().map(|t| t.name.clone()).collect();
        let selected = state
            .templates
            .iter()
            .position(|t| Some(t.id) == state.template);
        if labels.is_empty() {
            Self::note(
                ui,
                metrics,
                width,
                &self.tr.t("setup-no-templates"),
                kit::MUTED,
            );
        } else {
            let (chosen, rects) = Self::grid(
                ui,
                metrics,
                "setup-templates",
                &labels,
                selected,
                kit::SETUP_GRID_COLUMNS,
                width,
            );
            for (index, rect) in rects.into_iter().enumerate() {
                controls.push((Control::Template(index), rect));
            }
            if let Some(index) = chosen {
                intents.push(Intent::Template(state.templates[index].id));
            }
        }
        ui.add_space(gap);
        let label = self.tr.t("setup-create-template");
        let (pressed, rect) = Self::role(
            ui,
            metrics,
            "setup-create-template",
            &label,
            ButtonRole::Add,
            true,
            kit::SETUP_NEW_W,
        );
        controls.push((Control::NewTemplate, rect));
        if pressed {
            intents.push(Intent::NewTemplate);
        }
        let Some(template) = selected.map(|index| &state.templates[index]) else {
            return;
        };
        ui.add_space(gap);
        Self::caption(ui, metrics, width, &self.tr.t("setup-when"));
        if template.times.is_empty() {
            Self::note(ui, metrics, width, &self.tr.t("setup-no-times"), kit::MUTED);
            return;
        }
        let at = state
            .time
            .as_ref()
            .and_then(|time| template.times.iter().position(|held| held == time));
        let (chosen, rects) = Self::grid(
            ui,
            metrics,
            "setup-times",
            &template.times,
            at,
            kit::SETUP_GRID_COLUMNS,
            width,
        );
        for (index, rect) in rects.into_iter().enumerate() {
            controls.push((Control::Time(index), rect));
        }
        if let Some(index) = chosen {
            intents.push(Intent::Time(template.times[index].clone()));
        }
    }

    fn copy_mode(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        state: &NewIn,
        intents: &mut Vec<Intent>,
        controls: &mut Vec<(Control, Rect)>,
    ) {
        let metrics = self.metrics;
        Self::caption(ui, metrics, width, &self.tr.t("setup-recent"));
        if state.recent.is_empty() {
            Self::note(ui, metrics, width, &self.tr.t("setup-no-runs"), kit::MUTED);
            return;
        }
        let labels: Vec<String> = state.recent.iter().map(run_label).collect();
        let selected = state
            .recent
            .iter()
            .position(|run| Some(run.id) == state.source);
        let (chosen, rects) = Self::grid(ui, metrics, "setup-recent", &labels, selected, 1, width);
        for (index, rect) in rects.into_iter().enumerate() {
            controls.push((Control::Source(index), rect));
        }
        if let Some(index) = chosen {
            intents.push(Intent::Source(state.recent[index].id));
        }
    }

    fn previous_page(&mut self, area: Rect, state: &PreviousIn) {
        if let Some(which) = state.confirm {
            self.confirm(area, which);
            return;
        }
        let metrics = self.metrics;
        let gap = self.gap();
        let h = self.button_h();
        let action_w = metrics.px(kit::SETUP_ACTION_W);
        if state.runs.is_empty() {
            let (rect, _) = {
                let mut child = self.at(area, "setup-previous-empty");
                child.allocate_exact_size(Vec2::new(area.width(), h), egui::Sense::hover())
            };
            kit::paint_text(
                self.ui,
                rect,
                &self.tr.t("setup-no-runs"),
                kit::regular(metrics.px(kit::FONT_BODY)),
                kit::MUTED,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let open = self.tr.t("setup-open");
        let copy = self.tr.t("setup-copy");
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = self.at(area, "setup-previous-body");
        child.set_clip_rect(area);
        egui::ScrollArea::vertical()
            .id_salt("setup-previous-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (index, run) in state.runs.iter().enumerate() {
                    let (row, _) =
                        ui.allocate_exact_size(Vec2::new(area.width(), h), egui::Sense::hover());
                    ui.add_space(gap);
                    let copy_rect = Rect::from_min_size(
                        Pos2::new(row.right() - action_w, row.top()),
                        Vec2::new(action_w, h),
                    );
                    let open_rect = Rect::from_min_size(
                        Pos2::new(copy_rect.left() - gap - action_w, row.top()),
                        Vec2::new(action_w, h),
                    );
                    let text = Rect::from_min_max(
                        row.min,
                        Pos2::new((open_rect.left() - gap).max(row.left()), row.bottom()),
                    );
                    let color = if run.current {
                        kit::ACCENT_LIGHT
                    } else {
                        kit::TEXT
                    };
                    kit::paint_text(
                        ui,
                        text,
                        &run_label(run),
                        kit::regular(metrics.px(kit::FONT_BODY)),
                        color,
                        Align2::LEFT_CENTER,
                    );
                    for (rect, label, control, intent) in [
                        (open_rect, &open, Control::Open(index), Intent::Open(run.id)),
                        (copy_rect, &copy, Control::Copy(index), Intent::Copy(run.id)),
                    ] {
                        let mut button_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .id_salt(("setup-action", index, control))
                                .max_rect(rect)
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                        );
                        let (pressed, drawn) = Self::role(
                            &mut button_ui,
                            metrics,
                            ("setup-action-button", index, control),
                            label,
                            ButtonRole::Choice { on: false },
                            true,
                            kit::SETUP_ACTION_W,
                        );
                        controls.push((control, drawn));
                        if pressed {
                            intents.push(intent);
                        }
                    }
                }
            });
        self.out.intents.extend(intents);
        self.out.controls.extend(controls);
    }

    fn templates_page(&mut self, area: Rect, state: &TemplatesIn) {
        let metrics = self.metrics;
        let gap = self.gap();
        let (body, footer) = self.split(area);
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = self.at(body, "setup-templates-body");
        child.set_clip_rect(body);
        egui::ScrollArea::vertical()
            .id_salt("setup-templates-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if state.templates.is_empty() {
                    Self::note(
                        ui,
                        metrics,
                        body.width(),
                        &self.tr.t("setup-no-templates"),
                        kit::MUTED,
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
        let mut footer_ui = self.at(footer, "setup-new-template-footer");
        let (pressed, rect) = Self::role(
            &mut footer_ui,
            metrics,
            "setup-new-template",
            &label,
            ButtonRole::Add,
            true,
            footer.width() / metrics.scale,
        );
        self.out.controls.push((Control::NewTemplate, rect));
        if pressed {
            self.out.intents.push(Intent::NewTemplate);
        }
    }
}

/// "Culto de domingo · 28/11/2026".
fn run_label(run: &RunEntry) -> String {
    if run.when.is_empty() {
        run.name.clone()
    } else {
        format!("{} · {}", run.name, run.when)
    }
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
                kit::paint_text(
                    self.ui,
                    error,
                    text,
                    kit::regular(metrics.px(kit::FONT_BODY)),
                    kit::CLOSE_FILL_HOVER,
                    Align2::LEFT_CENTER,
                );
            }
        }
        let mut intents = Vec::new();
        let mut controls = Vec::new();
        let mut child = self.at(body, "setup-editor-body");
        child.set_clip_rect(body);
        let width = body.width();
        egui::ScrollArea::vertical()
            .id_salt("setup-editor-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.fields(ui, width, editor, &mut intents, &mut controls);
            });
        self.out.intents.extend(intents);
        self.out.controls.extend(controls);
        let label = self.tr.t("setup-save-template");
        let mut footer_ui = self.at(footer, "setup-save-footer");
        let (pressed, rect) = Self::role(
            &mut footer_ui,
            metrics,
            "setup-save-template",
            &label,
            ButtonRole::Save,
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
        on: bool,
    ) -> Option<String> {
        let mut value = text.to_owned();
        let response = kit::text_field(
            ui,
            metrics,
            id,
            kit::TextField {
                text: &mut value,
                hint: "",
                enabled: true,
                on,
                width,
                password: false,
            },
        );
        (response.intent == Some(kit::TextIntent::Changed)).then_some(value)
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
        let icon = kit::SETUP_ICON_W;
        let step = icon + kit::GAP;
        // Leaves room for the scroll bar.
        let list_w = width - kit::GAP * 2.0;
        let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                add(ui);
            });
            ui.add_space(gap);
        };
        let small = |ui: &mut egui::Ui,
                     id: (&'static str, usize),
                     label: &str,
                     enabled: bool|
         -> (bool, Rect) {
            Self::role(
                ui,
                metrics,
                id,
                label,
                ButtonRole::Choice { on: false },
                enabled,
                icon,
            )
        };

        Self::caption(ui, metrics, width_px, &self.tr.t("setup-name"));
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

        Self::caption(ui, metrics, width_px, &self.tr.t("setup-sections"));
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
                        "↑",
                        Control::MoveSection(index, Direction::Up),
                        EditorIntent::MoveSection(index, Direction::Up),
                        index > 0,
                    ),
                    (
                        "setup-section-down",
                        "↓",
                        Control::MoveSection(index, Direction::Down),
                        EditorIntent::MoveSection(index, Direction::Down),
                        index < last,
                    ),
                    (
                        "setup-section-remove",
                        "×",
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
        let (pressed, rect) = Self::role(
            ui,
            metrics,
            "setup-section-add",
            &self.tr.t("setup-add-section"),
            ButtonRole::Choice { on: false },
            true,
            kit::SETUP_ADD_W,
        );
        controls.push((Control::AddSection, rect));
        if pressed {
            intents.push(EditorIntent::AddSection);
        }
        ui.add_space(gap);

        Self::caption(ui, metrics, width_px, &self.tr.t("setup-times"));
        for (index, time) in editor.times.iter().enumerate() {
            let bad = editor.bad_times.get(index).copied().unwrap_or(false);
            row(ui, &mut |ui| {
                if let Some(text) = Self::field(
                    ui,
                    metrics,
                    ("setup-time", index),
                    time,
                    kit::SETUP_TIME_W,
                    bad,
                ) {
                    intents.push(EditorIntent::Time(index, text));
                }
                let (pressed, rect) = small(ui, ("setup-time-remove", index), "×", true);
                controls.push((Control::RemoveTime(index), rect));
                if pressed {
                    intents.push(EditorIntent::RemoveTime(index));
                }
                if bad {
                    let (hint, _) = ui.allocate_exact_size(
                        Vec2::new(metrics.px(kit::SETUP_TIME_W), metrics.px(kit::FIELD_H)),
                        egui::Sense::hover(),
                    );
                    kit::paint_text(
                        ui,
                        hint,
                        &self.tr.t("setup-time-bad"),
                        kit::regular(metrics.px(kit::FONT_SMALL)),
                        kit::CLOSE_FILL_HOVER,
                        Align2::LEFT_CENTER,
                    );
                }
            });
        }
        let (pressed, rect) = Self::role(
            ui,
            metrics,
            "setup-time-add",
            &self.tr.t("setup-add-time"),
            ButtonRole::Choice { on: false },
            true,
            kit::SETUP_ADD_W,
        );
        controls.push((Control::AddTime, rect));
        if pressed {
            intents.push(EditorIntent::AddTime);
        }
        ui.add_space(gap);

        Self::caption(ui, metrics, width_px, &self.tr.t("setup-checklist"));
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
                let (pressed, rect) = small(ui, ("setup-check-remove", index), "×", true);
                controls.push((Control::RemoveCheck(index), rect));
                if pressed {
                    intents.push(EditorIntent::RemoveCheck(index));
                }
            });
        }
        let (pressed, rect) = Self::role(
            ui,
            metrics,
            "setup-check-add",
            &self.tr.t("setup-add-check"),
            ButtonRole::Choice { on: false },
            true,
            kit::SETUP_ADD_W,
        );
        controls.push((Control::AddCheck, rect));
        if pressed {
            intents.push(EditorIntent::AddCheck);
        }
    }
}

#[cfg(test)]
mod tests;
