//! Making and opening run orders and editing run-order templates, for the new interface.
//!
//! The views (`view::run_setup`) take plain data and return intents. What reads the library or
//! changes the application happens here.
//!
//! **The free run order.** The core has no run order that is "none": the open one is always an
//! event. The free run order is an event with an empty name. "Em branco" and every other way
//! of making a run order give it a name (the day's, the template's or the copied one's), so a
//! made run order is never free. Free ones are not history: the lists of past run orders skip
//! them. The red close of the run-order toolbar goes back to the newest free one, made for
//! today when there is none.

use chrono::{Local, NaiveDateTime};
use patmos_library::{Event, EventId, LibraryError, RunItem, RunTemplate, RunTemplateId};

use super::view::{
    EventTab, SetupConfirm, SetupEditor, SetupEditorIntent, SetupEntry, SetupIntent, SetupMode,
    SetupNew, SetupPage, SetupPrevious, SetupRun, SetupTemplates, Sheet, Topic,
};
use super::{PatmosApp, library_notice, lock_library};
use crate::session;

/// How many run orders "Copiar" offers.
const RECENT: usize = 10;

/// A question waiting for the operator's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Pending {
    Create,
    Open(EventId),
    Copy(EventId),
}

/// Why a draft cannot be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum DraftError {
    Name,
    Time,
}

/// What a draft stores: sections, checks and times already trimmed and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct Parts {
    pub name: String,
    pub sections: Vec<String>,
    pub times: Vec<String>,
    pub checks: Vec<String>,
}

/// The template being edited in the sheet. Nothing of it is stored until it is saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct Draft {
    /// `None` for a new template.
    pub id: Option<RunTemplateId>,
    pub name: String,
    pub sections: Vec<String>,
    pub times: Vec<String>,
    pub checks: Vec<String>,
    /// Saving links this run order to the template ("Salvar como modelo").
    pub link: Option<EventId>,
    /// Saving chooses the template in the "Novo roteiro" grid.
    pub select: bool,
    /// What the last save said.
    pub error: Option<String>,
}

/// What the operator chose in "Novo roteiro", and the sheet's draft.
#[derive(Default)]
pub(in crate::app) struct RunSetup {
    mode: SetupMode,
    template: Option<RunTemplateId>,
    time: Option<String>,
    source: Option<EventId>,
    pending: Option<Pending>,
    pub(in crate::app) draft: Option<Draft>,
}

/// `HH:MM`, two digits each, a real time of day.
pub(in crate::app) fn valid_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 5
        && bytes[2] == b':'
        && [0, 1, 3, 4].iter().all(|at| bytes[*at].is_ascii_digit())
        && text[..2].parse::<u32>().is_ok_and(|hour| hour < 24)
        && text[3..].parse::<u32>().is_ok_and(|minute| minute < 60)
}

impl Draft {
    /// Name and times checked; empty sections and checklist lines are dropped.
    pub(in crate::app) fn parts(&self) -> Result<Parts, DraftError> {
        let name = self.name.trim().to_owned();
        if name.is_empty() {
            return Err(DraftError::Name);
        }
        let kept = |lines: &[String]| -> Vec<String> {
            lines
                .iter()
                .map(|line| line.trim().to_owned())
                .filter(|line| !line.is_empty())
                .collect()
        };
        let times: Vec<String> = self
            .times
            .iter()
            .map(|time| time.trim().to_owned())
            .collect();
        if times.iter().any(|time| !valid_time(time)) {
            return Err(DraftError::Time);
        }
        Ok(Parts {
            name,
            sections: kept(&self.sections),
            times,
            checks: kept(&self.checks),
        })
    }

    fn from_template(template: &RunTemplate) -> Self {
        Self {
            id: Some(template.id),
            name: template.name.clone(),
            sections: template.sections.clone(),
            times: template.times.clone(),
            checks: template.checks.clone(),
            ..Self::default()
        }
    }
}

/// Whether a run order is the free one: it has no name.
pub(in crate::app) fn is_free(event: &Event) -> bool {
    event.name.trim().is_empty()
}

/// The free run order to go back to: the newest one with no name.
pub(in crate::app) fn free_run_order(events: &[Event]) -> Option<EventId> {
    events
        .iter()
        .filter(|event| is_free(event))
        .max_by(|a, b| (&a.date, a.id.0).cmp(&(&b.date, b.id.0)))
        .map(|event| event.id)
}

/// The run orders that are history: not free, newest first.
pub(in crate::app) fn history(events: &[Event]) -> Vec<&Event> {
    let mut past: Vec<&Event> = events.iter().filter(|event| !is_free(event)).collect();
    past.sort_by(|a, b| (&b.date, b.id.0).cmp(&(&a.date, a.id.0)));
    past
}

/// A single time has nothing to ask: it is already chosen.
fn only_time(template: &RunTemplate) -> Option<String> {
    match template.times.as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

impl RunSetup {
    /// "Criar roteiro" has what its mode needs.
    pub(in crate::app) fn ready(&self) -> bool {
        match self.mode {
            SetupMode::Blank => true,
            SetupMode::Template => self.template.is_some() && self.time.is_some(),
            SetupMode::Copy => self.source.is_some(),
        }
    }

    #[cfg(test)]
    pub(in crate::app) fn pending(&self) -> Option<Pending> {
        self.pending
    }

    #[cfg(test)]
    pub(in crate::app) fn template(&self) -> Option<RunTemplateId> {
        self.template
    }

    #[cfg(test)]
    pub(in crate::app) fn time(&self) -> Option<&str> {
        self.time.as_deref()
    }

    fn choose_template(&mut self, template: Option<&RunTemplate>) {
        self.template = template.map(|template| template.id);
        self.time = template.and_then(only_time);
    }

    /// Sets what the page's intents choose. The ones that make or open something are the
    /// application's.
    pub(in crate::app) fn choose(&mut self, intent: &SetupIntent, templates: &[RunTemplate]) {
        match intent {
            SetupIntent::Mode(mode) => self.mode = *mode,
            SetupIntent::Template(id) => {
                let found = templates.iter().find(|template| template.id.0 == *id);
                self.choose_template(found);
            }
            SetupIntent::Time(time) => self.time = Some(time.clone()),
            SetupIntent::Source(id) => self.source = Some(EventId(*id)),
            _ => {}
        }
    }
}

/// Applies an editor intent to the draft.
pub(in crate::app) fn edit_draft(draft: &mut Draft, intent: SetupEditorIntent) {
    use super::view::SetupDirection;
    draft.error = None;
    let swap = |lines: &mut Vec<String>, index: usize, direction: SetupDirection| {
        let other = match direction {
            SetupDirection::Up => index.checked_sub(1),
            SetupDirection::Down => Some(index + 1).filter(|next| *next < lines.len()),
        };
        if let Some(other) = other.filter(|_| index < lines.len()) {
            lines.swap(index, other);
        }
    };
    let set = |lines: &mut Vec<String>, index: usize, text: String| {
        if let Some(line) = lines.get_mut(index) {
            *line = text;
        }
    };
    let remove = |lines: &mut Vec<String>, index: usize| {
        if index < lines.len() {
            lines.remove(index);
        }
    };
    match intent {
        SetupEditorIntent::Name(name) => draft.name = name,
        SetupEditorIntent::Section(index, text) => set(&mut draft.sections, index, text),
        SetupEditorIntent::MoveSection(index, direction) => {
            swap(&mut draft.sections, index, direction);
        }
        SetupEditorIntent::RemoveSection(index) => remove(&mut draft.sections, index),
        SetupEditorIntent::AddSection => draft.sections.push(String::new()),
        SetupEditorIntent::Time(index, text) => set(&mut draft.times, index, text),
        SetupEditorIntent::RemoveTime(index) => remove(&mut draft.times, index),
        SetupEditorIntent::AddTime => draft.times.push("09:00".to_owned()),
        SetupEditorIntent::Check(index, text) => set(&mut draft.checks, index, text),
        SetupEditorIntent::RemoveCheck(index) => remove(&mut draft.checks, index),
        SetupEditorIntent::AddCheck => draft.checks.push(String::new()),
        SetupEditorIntent::Save => {}
    }
}

impl PatmosApp {
    /// The templates, in name order, or none when the library cannot be read.
    fn run_templates_now(&mut self) -> Vec<RunTemplate> {
        match lock_library(&self.library).run_templates() {
            Ok(templates) => templates,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                Vec::new()
            }
        }
    }

    fn all_events(&mut self) -> Vec<Event> {
        match lock_library(&self.library).events() {
            Ok(events) => events,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                Vec::new()
            }
        }
    }

    fn setup_run(&self, event: &Event) -> SetupRun {
        SetupRun {
            id: event.id.0,
            // The name says the date once when it already carries it.
            name: session::event_menu_label(&self.tr, &event.name, &event.date),
            when: String::new(),
            current: event.id == self.event.id,
        }
    }

    fn setup_entry(template: &RunTemplate) -> SetupEntry {
        SetupEntry {
            id: template.id.0,
            name: template.name.clone(),
            times: template.times.clone(),
        }
    }

    /// What the open "Roteiro" page shows, when one is open.
    pub(in crate::app) fn setup_page(&mut self) -> Option<SetupPage> {
        let Some(Topic::Event(tab)) = self.floating.topic() else {
            return None;
        };
        match tab {
            EventTab::New => {
                let templates = self.run_templates_now();
                let events = self.all_events();
                let setup = &self.run_setup;
                Some(SetupPage::New(SetupNew {
                    mode: setup.mode,
                    template: setup.template.map(|id| id.0),
                    time: setup.time.clone(),
                    recent: history(&events)
                        .into_iter()
                        .take(RECENT)
                        .map(|event| self.setup_run(event))
                        .collect(),
                    source: setup.source.map(|id| id.0),
                    ready: setup.ready(),
                    confirm: matches!(setup.pending, Some(Pending::Create))
                        .then_some(SetupConfirm::Create),
                    templates: templates.iter().map(Self::setup_entry).collect(),
                }))
            }
            EventTab::Open => {
                let events = self.all_events();
                Some(SetupPage::Previous(SetupPrevious {
                    runs: history(&events)
                        .into_iter()
                        .map(|event| self.setup_run(event))
                        .collect(),
                    confirm: match self.run_setup.pending {
                        Some(Pending::Open(_)) => Some(SetupConfirm::Open),
                        Some(Pending::Copy(_)) => Some(SetupConfirm::Copy),
                        _ => None,
                    },
                }))
            }
            EventTab::Types => {
                let templates = self.run_templates_now();
                Some(SetupPage::Templates(SetupTemplates {
                    templates: templates.iter().map(Self::setup_entry).collect(),
                }))
            }
        }
    }

    /// What the template sheet shows, when it is open on a draft.
    pub(in crate::app) fn setup_editor(&self) -> Option<SetupEditor> {
        if self.floating.sheet() != Some(Sheet::RunTemplate) {
            return None;
        }
        let draft = self.run_setup.draft.as_ref()?;
        let bad_times: Vec<bool> = draft
            .times
            .iter()
            .map(|time| !valid_time(time.trim()))
            .collect();
        Some(SetupEditor {
            name: draft.name.clone(),
            sections: draft.sections.clone(),
            times: draft.times.clone(),
            checks: draft.checks.clone(),
            can_save: !draft.name.trim().is_empty() && !bad_times.iter().any(|bad| *bad),
            bad_times,
            error: draft.error.clone(),
        })
    }

    /// Closing a panel throws away what belongs to it: an abandoned sheet keeps nothing, and a
    /// sheet restored without its draft has nothing to show.
    pub(in crate::app) fn sync_run_setup(&mut self) {
        let sheet_open = self.floating.sheet() == Some(Sheet::RunTemplate);
        if !sheet_open {
            self.run_setup.draft = None;
        } else if self.run_setup.draft.is_none() {
            self.floating.close_sheet();
        }
        let asking = match self.floating.topic() {
            Some(Topic::Event(EventTab::New)) => {
                matches!(self.run_setup.pending, Some(Pending::Create))
            }
            Some(Topic::Event(EventTab::Open)) => matches!(
                self.run_setup.pending,
                Some(Pending::Open(_) | Pending::Copy(_))
            ),
            _ => false,
        };
        if !asking {
            self.run_setup.pending = None;
        }
    }

    /// Applies what the page asked for.
    pub(in crate::app) fn apply_setup_intents(
        &mut self,
        intents: Vec<SetupIntent>,
        ctx: &eframe::egui::Context,
    ) {
        for intent in intents {
            match intent {
                SetupIntent::Mode(_)
                | SetupIntent::Template(_)
                | SetupIntent::Time(_)
                | SetupIntent::Source(_) => {
                    let templates = if matches!(intent, SetupIntent::Template(_)) {
                        self.run_templates_now()
                    } else {
                        Vec::new()
                    };
                    self.run_setup.choose(&intent, &templates);
                }
                SetupIntent::NewTemplate => {
                    let select = matches!(self.floating.topic(), Some(Topic::Event(EventTab::New)));
                    self.open_template_draft(Draft {
                        name: self.tr.t("setup-new-template-name"),
                        select,
                        ..Draft::default()
                    });
                }
                SetupIntent::Edit(id) => {
                    let found = lock_library(&self.library).run_template(RunTemplateId(id));
                    match found {
                        Ok(template) => self.open_template_draft(Draft::from_template(&template)),
                        Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
                    }
                }
                SetupIntent::Create => {
                    if self.live.is_some() {
                        self.run_setup.pending = Some(Pending::Create);
                    } else {
                        self.create_from_setup(ctx);
                    }
                }
                SetupIntent::Open(id) => {
                    if self.live.is_some() {
                        self.run_setup.pending = Some(Pending::Open(EventId(id)));
                    } else {
                        self.open_run_order(EventId(id), ctx);
                    }
                }
                SetupIntent::Copy(id) => {
                    if self.live.is_some() {
                        self.run_setup.pending = Some(Pending::Copy(EventId(id)));
                    } else {
                        self.copy_run_order(EventId(id), ctx);
                    }
                }
                SetupIntent::ConfirmYes => match self.run_setup.pending.take() {
                    Some(Pending::Create) => self.create_from_setup(ctx),
                    Some(Pending::Open(id)) => self.open_run_order(id, ctx),
                    Some(Pending::Copy(id)) => self.copy_run_order(id, ctx),
                    None => {}
                },
                SetupIntent::ConfirmNo => self.run_setup.pending = None,
            }
        }
    }

    /// Applies what the template sheet asked for.
    pub(in crate::app) fn apply_editor_intents(&mut self, intents: Vec<SetupEditorIntent>) {
        for intent in intents {
            if intent == SetupEditorIntent::Save {
                self.save_draft();
            } else if let Some(draft) = self.run_setup.draft.as_mut() {
                edit_draft(draft, intent);
            }
        }
    }

    fn open_template_draft(&mut self, draft: Draft) {
        self.run_setup.draft = Some(draft);
        self.floating.open_sheet(Sheet::RunTemplate);
    }

    /// "Salvar como modelo": the sheet opens with the sections and the checklist of the open run
    /// order. Saving links the run order to the new template.
    pub(in crate::app) fn open_template_from_run(&mut self) {
        let sections = self
            .items
            .iter()
            .filter_map(|item| match item {
                RunItem::Section(section) if !section.special => Some(section.name.clone()),
                _ => None,
            })
            .collect();
        let checks = match lock_library(&self.library).event_checks(self.event.id) {
            Ok(checks) => checks.into_iter().map(|check| check.label).collect(),
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                Vec::new()
            }
        };
        let name = if is_free(&self.event) {
            self.tr.t("setup-new-template-name")
        } else {
            self.event.name.clone()
        };
        self.open_template_draft(Draft {
            name,
            sections,
            checks,
            link: Some(self.event.id),
            ..Draft::default()
        });
    }

    fn save_draft(&mut self) {
        let Some(mut draft) = self.run_setup.draft.take() else {
            return;
        };
        let parts = match draft.parts() {
            Ok(parts) => parts,
            Err(why) => {
                draft.error = Some(self.tr.t(match why {
                    DraftError::Name => "setup-error-name",
                    DraftError::Time => "setup-error-time",
                }));
                self.run_setup.draft = Some(draft);
                return;
            }
        };
        let saved = {
            let mut library = lock_library(&self.library);
            let stored = match draft.id {
                Some(id) => library
                    .update_run_template(
                        id,
                        &parts.name,
                        &parts.sections,
                        &parts.times,
                        &parts.checks,
                    )
                    .map(|()| id),
                None => library.add_run_template(
                    &parts.name,
                    &parts.sections,
                    &parts.times,
                    &parts.checks,
                ),
            };
            stored.and_then(|id| match draft.link {
                Some(event) => library
                    .set_event_run_template(event, Some(id.0))
                    .map(|()| id),
                None => Ok(id),
            })
        };
        match saved {
            Ok(id) => {
                if draft.select {
                    let found = lock_library(&self.library).run_template(id).ok();
                    self.run_setup.choose_template(found.as_ref());
                    self.run_setup.mode = SetupMode::Template;
                }
                self.floating.close_sheet();
                self.reload_run_meta();
            }
            Err(err) => {
                draft.error = Some(match err {
                    LibraryError::Duplicate(_) => self.tr.t("setup-error-duplicate"),
                    LibraryError::EmptyName => self.tr.t("setup-error-name"),
                    LibraryError::BadTime(_) => self.tr.t("setup-error-time"),
                    other => library_notice(&self.tr, &other),
                });
                self.run_setup.draft = Some(draft);
            }
        }
    }

    /// The new run order of the page's mode.
    fn create_from_setup(&mut self, ctx: &eframe::egui::Context) {
        let now = Local::now().naive_local();
        match self.run_setup.mode {
            SetupMode::Blank => {
                let date = session::iso_date(now.date());
                let name = session::default_event_name(&self.tr, now.date());
                let made = lock_library(&self.library).create_event(&date, &name);
                self.finish_new(made, ctx);
            }
            SetupMode::Template => {
                let (Some(template), Some(time)) =
                    (self.run_setup.template, self.run_setup.time.clone())
                else {
                    return;
                };
                let made = self.create_from_template(template, &time, now);
                self.finish_new(made, ctx);
            }
            SetupMode::Copy => {
                if let Some(source) = self.run_setup.source {
                    self.copy_run_order(source, ctx);
                }
            }
        }
    }

    fn create_from_template(
        &mut self,
        template: RunTemplateId,
        time: &str,
        now: NaiveDateTime,
    ) -> Result<EventId, LibraryError> {
        lock_library(&self.library).create_event_from_run_template(template, time, now)
    }

    /// A new run order from a past one: today's date, the same name.
    fn copy_run_order(&mut self, source: EventId, ctx: &eframe::egui::Context) {
        let today = Local::now().date_naive();
        let made = {
            let mut library = lock_library(&self.library);
            library.event(source).and_then(|event| {
                let name = if is_free(&event) {
                    session::default_event_name(&self.tr, today)
                } else {
                    event.name
                };
                library.copy_event(source, &session::iso_date(today), &name)
            })
        };
        self.finish_new(made, ctx);
    }

    /// Opens a run order as it is.
    fn open_run_order(&mut self, id: EventId, ctx: &eframe::egui::Context) {
        self.switch_event(id, ctx);
        self.floating.close_topic();
    }

    fn finish_new(&mut self, made: Result<EventId, LibraryError>, ctx: &eframe::egui::Context) {
        match made {
            Ok(id) => {
                if let Err(err) = self.reload_events() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.switch_event(id, ctx);
                self.floating.close_topic();
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// Back to the free run order.
    pub(in crate::app) fn go_free(&mut self, ctx: &eframe::egui::Context) {
        let events = self.all_events();
        let target = match free_run_order(&events) {
            Some(id) => Ok(id),
            None => {
                let today = session::iso_date(Local::now().date_naive());
                lock_library(&self.library).create_event(&today, "")
            }
        };
        match target {
            Ok(id) => {
                if let Err(err) = self.reload_events() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.switch_event(id, ctx);
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }
}

#[cfg(test)]
mod tests;
