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

use std::time::{Duration, Instant};

use chrono::{Datelike, Days, Local, NaiveDate, NaiveDateTime};
use patmos_library::{Event, EventId, LibraryError, RunItem, RunTemplate, RunTemplateId};

use super::view::{
    EventTab, SetupConfirm, SetupEditor, SetupEditorIntent, SetupEntry, SetupIntent, SetupOrders,
    SetupPage, SetupRun, SetupStart, SetupTemplates, Sheet, Topic,
};
use super::{PatmosApp, library_notice, lock_library};
use crate::session;

/// How long the Roteiro page's reads stay. A run another client made shows within this.
const SETUP_READS_FOR: Duration = Duration::from_secs(1);

/// What [`PatmosApp::setup_reads`] read last, and when.
pub(in crate::app) struct SetupReads {
    at: Instant,
    templates: Vec<RunTemplate>,
    events: Vec<Event>,
}

/// A question waiting for the operator's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Pending {
    Create,
    Open(EventId),
}

/// The time the operator chose for the new run order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) enum TimeChoice {
    /// Nothing chosen: the start's own time.
    #[default]
    Default,
    /// One of the offered times.
    Offered(String),
    /// "Outro", holding this text.
    Other(String),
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
    /// Saving makes the template the start of the new run order.
    pub select: bool,
    /// What the last save said.
    pub error: Option<String>,
}

/// What the operator chose in "Novo roteiro", and the sheet's draft. What is not chosen
/// follows the start: its day, its time and its name.
#[derive(Default)]
pub(in crate::app) struct RunSetup {
    start: SetupStart,
    day: Option<NaiveDate>,
    time: TimeChoice,
    name: Option<String>,
    pending: Option<Pending>,
    /// The run order whose name, day and time the form is changing.
    edit: Option<EditRun>,
    pub(in crate::app) draft: Option<Draft>,
}

/// A run order being renamed or moved.
#[derive(Clone, Debug)]
struct EditRun {
    id: EventId,
    day: NaiveDate,
    time: TimeChoice,
    name: String,
    /// "Renomear" chose it: the name field takes the keyboard once.
    focus_name: bool,
}

impl EditRun {
    /// The form as the page draws it.
    fn shown(&self, templates: &[RunTemplate]) -> NewRun {
        let times = all_times(templates);
        let (chosen, other) = match &self.time {
            TimeChoice::Offered(time) => match times.iter().position(|held| held == time) {
                Some(index) => (Some(index), String::new()),
                None => (None, time.clone()),
            },
            TimeChoice::Other(text) => (None, text.clone()),
            TimeChoice::Default => (None, String::new()),
        };
        NewRun {
            start: SetupStart::Blank,
            day: self.day,
            times,
            chosen,
            other,
            name: self.name.clone(),
        }
    }
}

/// What "Copiar o último" copies: the newest run order held on `day`'s weekday, at or before
/// it, else the newest of that weekday.
fn last_of_weekday(events: &[Event], day: NaiveDate) -> Option<&Event> {
    let same: Vec<&Event> = history(events)
        .into_iter()
        .filter(|event| {
            NaiveDate::parse_from_str(&event.date, "%Y-%m-%d")
                .is_ok_and(|date| date.weekday() == day.weekday())
        })
        .collect();
    let until = session::iso_date(day);
    same.iter()
        .find(|event| event.date <= until)
        .or_else(|| same.first())
        .copied()
}

/// "Novo roteiro" worked out: what the form shows and what "Criar roteiro" makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct NewRun {
    pub start: SetupStart,
    pub day: NaiveDate,
    /// The offered times, before "Outro".
    pub times: Vec<String>,
    /// The chosen one of `times`; `None` is "Outro".
    pub chosen: Option<usize>,
    /// What "Outro" holds.
    pub other: String,
    pub name: String,
}

impl NewRun {
    /// The time the run order gets: the chosen one, or what "Outro" holds (empty for none).
    pub(in crate::app) fn time(&self) -> &str {
        match self.chosen.and_then(|index| self.times.get(index)) {
            Some(time) => time,
            None => self.other.trim(),
        }
    }

    /// "Outro" holds something that is not `HH:MM`.
    pub(in crate::app) fn other_bad(&self) -> bool {
        self.chosen.is_none() && !self.other.trim().is_empty() && !valid_time(self.other.trim())
    }

    /// "Criar roteiro" has what it needs: a name and a time that is `HH:MM` or none.
    pub(in crate::app) fn ready(&self) -> bool {
        !self.name.trim().is_empty() && !self.other_bad()
    }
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

/// The upcoming run orders (today and later, soonest first) and the past ones (newest first).
/// Free ones are not listed.
pub(in crate::app) fn split_runs(events: &[Event], today: NaiveDate) -> (Vec<&Event>, Vec<&Event>) {
    let today = session::iso_date(today);
    let (mut upcoming, past): (Vec<&Event>, Vec<&Event>) = history(events)
        .into_iter()
        .partition(|event| event.date >= today);
    upcoming.sort_by(|a, b| (&a.date, &a.time, a.id.0).cmp(&(&b.date, &b.time, b.id.0)));
    (upcoming, past)
}

/// Every time the templates hold, once each, earliest first.
fn all_times(templates: &[RunTemplate]) -> Vec<String> {
    let mut times: Vec<String> = templates
        .iter()
        .flat_map(|template| template.times.iter().cloned())
        .collect();
    times.sort();
    times.dedup();
    times
}

impl RunSetup {
    #[cfg(test)]
    pub(in crate::app) fn pending(&self) -> Option<Pending> {
        self.pending
    }

    #[cfg(test)]
    pub(in crate::app) fn start(&self) -> SetupStart {
        self.start
    }

    /// A new start: its time and day follow it again. A name the operator typed stays.
    fn choose_start(&mut self, start: SetupStart) {
        self.start = start;
        self.time = TimeChoice::Default;
        // A copy keeps the day: it decided which run order "Copiar o último" offers.
        if !matches!(start, SetupStart::Copy(_)) {
            self.day = None;
        }
    }

    /// Back to nothing chosen, after a run order is made.
    fn reset(&mut self) {
        let draft = self.draft.take();
        *self = Self {
            draft,
            ..Self::default()
        };
    }

    /// Works out the form. A start whose template or run order is gone is "Em branco".
    pub(in crate::app) fn resolve(
        &self,
        tr: &crate::i18n::Tr,
        templates: &[RunTemplate],
        events: &[Event],
        now: NaiveDateTime,
    ) -> NewRun {
        let today = now.date();
        let template = |id: i64| templates.iter().find(|template| template.id.0 == id);
        let source = |id: i64| events.iter().find(|event| event.id.0 == id);
        let start = match self.start {
            SetupStart::Template(id) if template(id).is_none() => SetupStart::Blank,
            SetupStart::Copy(id) if source(id).is_none() => SetupStart::Blank,
            other => other,
        };
        let times = match start {
            SetupStart::Template(id) => template(id).map(|t| t.times.clone()).unwrap_or_default(),
            _ => all_times(templates),
        };
        let own_time = match start {
            SetupStart::Template(_) => times.first().cloned().unwrap_or_default(),
            SetupStart::Copy(id) => source(id).map(|e| e.time.clone()).unwrap_or_default(),
            SetupStart::Blank => String::new(),
        };
        let (chosen, other) = match &self.time {
            TimeChoice::Offered(time) => match times.iter().position(|held| held == time) {
                Some(index) => (Some(index), String::new()),
                None => (None, time.clone()),
            },
            TimeChoice::Other(text) => (None, text.clone()),
            TimeChoice::Default => match times.iter().position(|held| *held == own_time) {
                Some(index) if !own_time.is_empty() => (Some(index), String::new()),
                _ => (None, own_time),
            },
        };
        let time = match chosen {
            Some(index) => times[index].clone(),
            None => other.trim().to_owned(),
        };
        let day = self.day.unwrap_or_else(|| match start {
            // A template's run order is on the time's next day: today if it is still to come.
            SetupStart::Template(_) if valid_time(&time) => {
                patmos_library::next_occurrence(&time, now).unwrap_or(today)
            }
            _ => today,
        });
        let name = self.name.clone().unwrap_or_else(|| match start {
            SetupStart::Template(id) => template(id).map(|t| t.name.clone()).unwrap_or_default(),
            SetupStart::Copy(id) => source(id)
                .filter(|event| !is_free(event))
                .map(|event| event.name.clone())
                .unwrap_or_else(|| session::default_event_name(tr, day)),
            SetupStart::Blank => session::default_event_name(tr, day),
        });
        NewRun {
            start,
            day,
            times,
            chosen,
            other,
            name,
        }
    }

    /// Sets what the page's intents choose. The ones that make or open something are the
    /// application's.
    pub(in crate::app) fn choose(&mut self, intent: &SetupIntent, shown: &NewRun) {
        if let Some(edit) = self.edit.as_mut() {
            match intent {
                SetupIntent::Day(step) => edit.day = stepped(edit.day, *step),
                SetupIntent::Time(time) => edit.time = TimeChoice::Offered(time.clone()),
                SetupIntent::Other(text) => edit.time = TimeChoice::Other(text.clone()),
                SetupIntent::Name(name) => edit.name = name.clone(),
                SetupIntent::Start(_) => self.edit = None,
                _ => {}
            }
            if !matches!(intent, SetupIntent::Start(_)) {
                return;
            }
        }
        match intent {
            SetupIntent::Start(start) => self.choose_start(*start),
            SetupIntent::Day(step) => self.day = Some(stepped(shown.day, *step)),
            SetupIntent::Time(time) => self.time = TimeChoice::Offered(time.clone()),
            SetupIntent::Other(text) => self.time = TimeChoice::Other(text.clone()),
            SetupIntent::Name(name) => self.name = Some(name.clone()),
            _ => {}
        }
    }
}

/// `day` moved by `step` days.
fn stepped(day: NaiveDate, step: i32) -> NaiveDate {
    let days = Days::new(u64::from(step.unsigned_abs()));
    let moved = if step >= 0 {
        day.checked_add_days(days)
    } else {
        day.checked_sub_days(days)
    };
    moved.unwrap_or(day)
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
    /// The run templates and every run, as the Roteiro page shows them. The page asks every
    /// frame, so they are read again only when a second has passed or an action of the page
    /// may have changed them ([`Self::forget_setup_reads`]). A failed read is not kept.
    fn setup_reads(&mut self) -> (Vec<RunTemplate>, Vec<Event>) {
        if let Some(reads) = &self.setup_reads
            && reads.at.elapsed() < SETUP_READS_FOR
        {
            return (reads.templates.clone(), reads.events.clone());
        }
        let read = {
            let library = lock_library(&self.library);
            library
                .run_templates()
                .and_then(|templates| Ok((templates, library.events()?)))
        };
        match read {
            Ok((templates, events)) => {
                self.setup_reads = Some(SetupReads {
                    at: Instant::now(),
                    templates: templates.clone(),
                    events: events.clone(),
                });
                (templates, events)
            }
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                self.setup_reads = None;
                (Vec::new(), Vec::new())
            }
        }
    }

    fn run_templates_now(&mut self) -> Vec<RunTemplate> {
        self.setup_reads().0
    }

    pub(in crate::app) fn all_events(&mut self) -> Vec<Event> {
        self.setup_reads().1
    }

    /// The next read goes to the library: a run or a template may have changed.
    pub(in crate::app) fn forget_setup_reads(&mut self) {
        self.setup_reads = None;
    }

    fn setup_run(&self, event: &Event, today: NaiveDate) -> SetupRun {
        let day = NaiveDate::parse_from_str(&event.date, "%Y-%m-%d")
            .map(|date| session::run_day_label(&self.tr, date, today))
            .unwrap_or_else(|_| event.date.clone());
        SetupRun {
            id: event.id.0,
            name: event.name.clone(),
            when: if event.time.is_empty() {
                day
            } else {
                format!("{day} · {}", event.time)
            },
            current: event.id == self.event.id,
            can_delete: event.id != self.event.id || !self.output_on_air(),
        }
    }

    fn setup_entry(template: &RunTemplate) -> SetupEntry {
        SetupEntry {
            id: template.id.0,
            name: template.name.clone(),
            times: template.times.clone(),
            sections: template.sections.clone(),
        }
    }

    /// "Novo roteiro" worked out now.
    fn new_run(&mut self) -> NewRun {
        let templates = self.run_templates_now();
        let events = self.all_events();
        let now = Local::now().naive_local();
        self.run_setup.resolve(&self.tr, &templates, &events, now)
    }

    /// What the open "Roteiro" page shows, when one is open.
    pub(in crate::app) fn setup_page(&mut self) -> Option<SetupPage> {
        let Some(Topic::Event(tab)) = self.floating.topic() else {
            return None;
        };
        let templates = self.run_templates_now();
        if tab == EventTab::Types {
            return Some(SetupPage::Templates(SetupTemplates {
                templates: templates.iter().map(Self::setup_entry).collect(),
            }));
        }
        let events = self.all_events();
        let now = Local::now().naive_local();
        let today = now.date();
        let edit = self.run_setup.edit.as_ref();
        let new = match edit {
            Some(edit) => edit.shown(&templates),
            None => self.run_setup.resolve(&self.tr, &templates, &events, now),
        };
        let editing = edit.map(|edit| edit.id.0);
        let focus_name = edit.is_some_and(|edit| edit.focus_name);
        let (upcoming, past) = split_runs(&events, today);
        let last = last_of_weekday(&events, self.run_setup.day.unwrap_or(today));
        let copy_of = match new.start {
            SetupStart::Copy(id) if last.is_some_and(|last| last.id.0 == id) => None,
            SetupStart::Copy(id) => events.iter().find(|event| event.id.0 == id).map(|event| {
                let shown = self.setup_run(event, today);
                (shown.name, shown.when)
            }),
            _ => None,
        };
        let last = last.map(|event| self.setup_run(event, today));
        if let Some(edit) = self.run_setup.edit.as_mut() {
            edit.focus_name = false;
        }
        Some(SetupPage::Orders(Box::new(SetupOrders {
            upcoming: upcoming.iter().map(|e| self.setup_run(e, today)).collect(),
            past: past.iter().map(|e| self.setup_run(e, today)).collect(),
            templates: templates.iter().map(Self::setup_entry).collect(),
            start: new.start,
            last,
            copy_of,
            editing,
            focus_name,
            day: session::run_day_long(&self.tr, new.day, today),
            ready: new.ready(),
            other_bad: new.other_bad(),
            times: new.times,
            time: new.chosen,
            other: new.other,
            name: new.name,
            confirm: match self.run_setup.pending {
                Some(Pending::Create) => Some(SetupConfirm::Create),
                Some(Pending::Open(_)) => Some(SetupConfirm::Open),
                None => None,
            },
        })))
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
        let asking = matches!(
            self.floating.topic(),
            Some(Topic::Event(EventTab::New | EventTab::Open))
        );
        if !asking {
            self.run_setup.pending = None;
            self.run_setup.edit = None;
        }
    }

    /// Applies what the page asked for.
    pub(in crate::app) fn apply_setup_intents(
        &mut self,
        intents: Vec<SetupIntent>,
        ctx: &eframe::egui::Context,
    ) {
        if !intents.is_empty() {
            self.forget_setup_reads();
        }
        for intent in intents {
            match intent {
                SetupIntent::Start(_)
                | SetupIntent::Day(_)
                | SetupIntent::Time(_)
                | SetupIntent::Other(_)
                | SetupIntent::Name(_) => {
                    let shown = self.new_run();
                    self.run_setup.choose(&intent, &shown);
                }
                SetupIntent::EditTemplates => {
                    self.floating.open_topic(Topic::Event(EventTab::Types));
                }
                SetupIntent::NewTemplate => {
                    let select = matches!(
                        self.floating.topic(),
                        Some(Topic::Event(EventTab::New | EventTab::Open))
                    );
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
                    if self.output_on_air() {
                        self.run_setup.pending = Some(Pending::Create);
                    } else {
                        self.create_from_setup(ctx);
                    }
                }
                SetupIntent::Open(id) => {
                    if self.output_on_air() {
                        self.run_setup.pending = Some(Pending::Open(EventId(id)));
                    } else {
                        self.open_run_order(EventId(id), ctx);
                    }
                }
                SetupIntent::ConfirmYes => match self.run_setup.pending.take() {
                    Some(Pending::Create) => self.create_from_setup(ctx),
                    Some(Pending::Open(id)) => self.open_run_order(id, ctx),
                    None => {}
                },
                SetupIntent::ConfirmNo => self.run_setup.pending = None,
                SetupIntent::EditRun { id, name } => self.edit_run(EventId(id), name),
                SetupIntent::SaveRun => self.save_run(),
                SetupIntent::CancelRun => self.run_setup.edit = None,
                SetupIntent::DeleteRun(id) => self.delete_run(EventId(id), ctx),
            }
        }
    }

    fn edit_run(&mut self, id: EventId, focus_name: bool) {
        let found = lock_library(&self.library).event(id);
        match found {
            Ok(event) => {
                self.run_setup.edit = Some(EditRun {
                    id,
                    day: NaiveDate::parse_from_str(&event.date, "%Y-%m-%d")
                        .unwrap_or_else(|_| Local::now().date_naive()),
                    time: TimeChoice::Offered(event.time),
                    name: event.name,
                    focus_name,
                });
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// "Salvar" of the form that changes a run order.
    fn save_run(&mut self) {
        let templates = self.run_templates_now();
        let Some(edit) = self.run_setup.edit.as_ref() else {
            return;
        };
        let shown = edit.shown(&templates);
        if !shown.ready() {
            return;
        }
        let id = edit.id;
        let saved = {
            let mut library = lock_library(&self.library);
            library
                .rename_event(id, &shown.name)
                .and_then(|()| library.set_event_date(id, &session::iso_date(shown.day)))
                .and_then(|()| library.set_event_time(id, shown.time()))
        };
        match saved {
            Ok(()) => self.run_setup.edit = None,
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
        self.reread_event();
    }

    /// The double click on the run order's title.
    pub(in crate::app) fn rename_open_run(&mut self, name: &str) {
        let renamed = lock_library(&self.library).rename_event(self.event.id, name);
        if let Err(err) = renamed {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.reread_event();
    }

    /// The open run order's name, day or time changed in the library.
    fn reread_event(&mut self) {
        let read = lock_library(&self.library).event(self.event.id);
        match read.and_then(|event| {
            self.event = event;
            self.reload_events()
        }) {
            Ok(()) => {}
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// "Excluir": at once, with "Desfazer". The open one goes only with nothing on air, and
    /// the free run order takes its place.
    fn delete_run(&mut self, id: EventId, ctx: &eframe::egui::Context) {
        let was_open = id == self.event.id;
        if was_open {
            if self.output_on_air() {
                return;
            }
            self.go_free(ctx);
            if id == self.event.id {
                return;
            }
        }
        let deleted = {
            let mut library = lock_library(&self.library);
            library
                .event(id)
                .and_then(|event| library.delete_event(id).map(|()| event))
        };
        match deleted {
            Ok(event) => {
                if self
                    .run_setup
                    .edit
                    .as_ref()
                    .is_some_and(|edit| edit.id == id)
                {
                    self.run_setup.edit = None;
                }
                if let Err(err) = self.reload_events() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.offer_deleted_run(id, was_open, &event.name);
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// Brings a deleted run order back, and opens it again when it was the open one and
    /// nothing is on air.
    pub(in crate::app) fn restore_deleted_run(
        &mut self,
        id: EventId,
        was_open: bool,
        ctx: &eframe::egui::Context,
    ) {
        let restored = lock_library(&self.library).undelete_event(id);
        if let Err(err) = restored.and_then(|()| self.reload_events()) {
            self.notice = Some(library_notice(&self.tr, &err));
            return;
        }
        if was_open && !self.output_on_air() {
            self.switch_event(id, ctx);
        }
    }

    /// Applies what the template sheet asked for.
    pub(in crate::app) fn apply_editor_intents(&mut self, intents: Vec<SetupEditorIntent>) {
        if !intents.is_empty() {
            self.forget_setup_reads();
        }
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
                    self.run_setup.choose_start(SetupStart::Template(id.0));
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

    /// The new run order of "Novo roteiro": its start, day, time and name.
    fn create_from_setup(&mut self, ctx: &eframe::egui::Context) {
        let new = self.new_run();
        if !new.ready() {
            return;
        }
        let made = create_run(&mut lock_library(&self.library), &new);
        if made.is_ok() {
            self.run_setup.reset();
        }
        self.finish_new(made, ctx);
    }

    /// Opens a run order from outside this page. With something on air the page opens first and
    /// asks, as its own "Abrir" does.
    pub(in crate::app) fn ask_to_open_run(&mut self, id: EventId, ctx: &eframe::egui::Context) {
        if self.output_on_air() {
            self.floating.open_topic(Topic::Event(EventTab::Open));
            self.run_setup.pending = Some(Pending::Open(id));
        } else {
            self.open_run_order(id, ctx);
        }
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

/// Makes the run order `new` describes: from its template, as a copy, or blank.
pub(in crate::app) fn create_run(
    library: &mut patmos_library::Library,
    new: &NewRun,
) -> Result<EventId, LibraryError> {
    let date = session::iso_date(new.day);
    let (time, name) = (new.time(), new.name.trim());
    match new.start {
        SetupStart::Template(id) => {
            library.create_event_on_run_template(RunTemplateId(id), &date, time, name)
        }
        SetupStart::Copy(source) => {
            let made = library.copy_event(EventId(source), &date, name)?;
            library.set_event_time(made, time)?;
            Ok(made)
        }
        SetupStart::Blank => {
            let made = library.create_event(&date, name)?;
            library.set_event_time(made, time)?;
            Ok(made)
        }
    }
}

#[cfg(test)]
mod tests;
