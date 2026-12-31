//! Making and opening run orders: the "Roteiros" page of the "Roteiro" menu ([`orders`]). The
//! run orders are on the left, upcoming then past, the open one marked; a click opens one, its
//! "⋯" menu renames, copies or deletes it. On the right, "Novo roteiro": what it starts from (a
//! template, "Em branco", or a copy), its day, its time and its name; "Criar roteiro" (or Enter)
//! in the foot makes it. "Modelos de roteiro" is [`super::run_templates`].
//!
//! Everything takes plain, owned data and returns intents. A question ("this ends what is live")
//! is asked in a dialog over the page.

use eframe::egui::Rect;

use super::emet::Line as EmetLine;
use super::run_templates;

mod orders;
pub(super) use orders::show as orders_page;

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
    /// The services of Emet; `None` when it is not connected.
    pub emet: Option<EmetRow>,
}

/// "Do Emet": the coming services as start cards, and what is being done with one.
#[derive(Clone)]
pub(crate) struct EmetRow {
    /// Soonest first.
    pub cards: Vec<EmetCard>,
    /// The card "Criar roteiro" or "Atualizar" is about. The day, time and name are its own.
    pub chosen: Option<usize>,
    /// Why the list is not fresh. The cards are dimmed.
    pub offline: Option<String>,
    /// The list was asked for and none is kept from before.
    pub loading: bool,
    /// A download runs.
    pub busy: bool,
    /// What runs or what it brought, for the foot.
    pub line: EmetLine,
    /// What "Atualizar" will change, waiting for "Atualizar agora".
    pub plan: Option<Vec<String>>,
    /// The songs of the report whose lyrics changed on both sides.
    pub compare: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct EmetCard {
    pub name: String,
    /// "dom 20 dez · 19:00".
    pub when: String,
    /// A run order was made from it.
    pub brought: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EmetIntent {
    Pick(usize),
    /// "Criar roteiro" of a service.
    Create,
    /// "Atualizar": asks what will change.
    Update,
    /// "Atualizar agora".
    Apply,
    Cancel,
    /// "Trazer todas as letras".
    Lyrics,
    /// "Tentar de novo".
    Retry,
    Compare(usize),
}

/// The page of the open "Roteiro" topic.
pub(crate) enum Page {
    Orders(Box<OrdersIn>),
    Templates(run_templates::TemplatesIn),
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
    /// What "Modelos de roteiro" asked for.
    Template(run_templates::Intent),
    Create,
    Open(i64),
    ConfirmYes,
    ConfirmNo,
    /// "Renomear" (`name`) or "Mudar dia e horário" of a run order: the form shows it.
    EditRun {
        id: i64,
        name: bool,
    },
    SaveRun,
    CancelRun,
    /// "Excluir": at once, with "Desfazer".
    DeleteRun(i64),
    Emet(EmetIntent),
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
    Create,
    Yes,
    No,
    /// A service of "Do Emet".
    Service(usize),
    /// "Trazer todas as letras", or "Tentar de novo" when offline.
    EmetLink,
    /// "Comparar letras".
    Compare,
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

#[cfg(test)]
mod tests;
