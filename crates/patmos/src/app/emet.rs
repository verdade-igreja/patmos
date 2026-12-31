//! Emet: the connection in Configurações → Emet, and the coming services in Roteiros. Patmos
//! reads services, lyrics and media. Nothing is sent back.
//!
//! Connecting asks Emet which church the key reaches (`GET /api/patmos/whoami`); only a key
//! Emet accepts is stored. A worker thread downloads and also writes into the library, locking
//! it for one song or one file at a time, so the window and the projector keep drawing during
//! a long download. The frame only takes the result and refreshes what it shows.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Timelike};
use eframe::egui;
use patmos_library::{EmetRun, EventId, Library, LibraryError, RunItem, SongId};

use crate::emet::{
    Client, Downloaded, Effect, Error, MediaReport, MediaStore, Service, SyncReport, TokenStore,
    Whoami, effect_of, ids_to_append, sync_lyrics,
};
use crate::i18n::Tr;

use super::view::{self, EventTab, Topic};
use super::{PatmosApp, library_notice, lock_library};

const KEY_BASE: &str = "emet_base_url";
/// Where versions before the token store kept the token. Read once, to move it, then blanked.
const KEY_TOKEN: &str = "emet_token";
const KEY_CHURCH: &str = "emet_church_id";
const KEY_CHURCH_NAME: &str = "emet_church_name";
/// When "Usar este culto" or "Só as letras" last finished, RFC 3339.
const KEY_LAST: &str = "emet_last_run";
/// The last list of services, shown again while Emet cannot be reached.
const KEY_SERVICES: &str = "emet_services";
const DAYS: u32 = 14;

/// Where "Usar este culto" is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Lyrics,
    /// Downloading file `n` of `total`.
    Media(usize, usize),
    Plan,
}

impl Step {
    /// How far the whole job is, 0 to 1.
    fn done(self) -> f32 {
        match self {
            Self::Lyrics => 0.1,
            Self::Media(n, total) => 0.3 + 0.6 * (n.saturating_sub(1)) as f32 / total.max(1) as f32,
            Self::Plan => 0.95,
        }
    }
}

enum Status {
    Idle,
    Connecting,
    /// "Atualizar" is asking what changed.
    Planning,
    Working(Step),
    /// "Só as letras" finished.
    Lyrics(SyncReport),
    /// "Usar este culto" finished.
    Used(Used),
    Failed(Error),
    /// The service that was chosen is not in the list Emet just sent.
    Gone,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Used {
    /// The service's songs now in the run order (appended and already there).
    items: usize,
    lyrics: usize,
    media: usize,
    failed: usize,
    kept: Vec<String>,
}

/// Why a job stopped: Emet's answer, or the library while storing it.
enum Failure {
    Emet(Error),
    Library(LibraryError),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Emet(error)
    }
}

impl From<LibraryError> for Failure {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

enum Job {
    /// Who the typed key belongs to.
    Connect,
    /// The coming services; and the church's name, when an older Patmos did not keep it.
    Services {
        name: bool,
    },
    LyricsOnly,
    Use(String),
    /// What "Atualizar" of a service would bring.
    Look(String),
}

/// What "Usar este culto" brought. `found` is `None` when the service left the list.
struct Applied {
    services: Vec<Service>,
    found: Option<(SyncReport, MediaReport)>,
}

enum Msg {
    Connected(Result<Whoami, Error>),
    Services(Result<(Vec<Service>, Option<String>), Error>),
    Lyrics(Result<SyncReport, Failure>),
    Step(Step),
    /// The services as they are now, and how many media files the looked-at one has.
    Look {
        id: String,
        result: Result<(Vec<Service>, usize), Error>,
    },
    Use {
        id: String,
        result: Result<Applied, Failure>,
    },
}

pub(in crate::app) struct Emet {
    base_url: String,
    /// The key as typed on the connect page. Stored only once Emet accepts it.
    key: String,
    /// The accepted key. It lives in `store`, never in the library database.
    token: String,
    church_id: String,
    church_name: String,
    last_run: String,
    store: TokenStore,
    services: Vec<Service>,
    /// The service chosen in Roteiros.
    chosen: Option<String>,
    /// What "Atualizar" will change, waiting for "Atualizar agora".
    plan: Option<Vec<String>>,
    /// Why the list of services is not fresh.
    list_error: Option<Error>,
    status: Status,
    inbox: Option<Receiver<Msg>>,
    /// The page was open last frame, so opening it can ask for the list once.
    was_open: bool,
    want_list: bool,
}

impl Emet {
    pub(in crate::app) fn load(library: &mut Library) -> Self {
        let store = TokenStore::beside(library.dir());
        Self {
            base_url: stored(library, KEY_BASE),
            key: String::new(),
            token: load_token(library, &store),
            church_id: stored(library, KEY_CHURCH),
            church_name: stored(library, KEY_CHURCH_NAME),
            last_run: stored(library, KEY_LAST),
            store,
            services: kept_list(&stored(library, KEY_SERVICES)),
            chosen: None,
            plan: None,
            list_error: None,
            status: Status::Idle,
            inbox: None,
            was_open: false,
            want_list: false,
        }
    }

    /// A key Emet accepted and the church it reaches. An install from before whoami has a
    /// church id and no name; it is connected too, and the name is asked for with the list.
    fn connected(&self) -> bool {
        !self.token.is_empty() && !self.church_id.is_empty()
    }

    fn busy(&self) -> bool {
        matches!(
            self.status,
            Status::Connecting | Status::Planning | Status::Working(_)
        )
    }

    fn start(&mut self, ctx: &egui::Context, library: &Arc<Mutex<Library>>, job: Job) {
        if self.busy() {
            return;
        }
        let client = match &job {
            Job::Connect => Client::new(&self.base_url, &self.key, ""),
            _ => Client::new(&self.base_url, &self.token, &self.church_id),
        };
        let client = match client {
            Ok(client) => client,
            Err(error) => {
                self.status = Status::Failed(error);
                return;
            }
        };
        self.status = match &job {
            Job::Connect => Status::Connecting,
            Job::Services { .. } => Status::Idle,
            Job::LyricsOnly => Status::Working(Step::Lyrics),
            Job::Use(_) => Status::Working(Step::Lyrics),
            Job::Look(_) => Status::Planning,
        };
        let (sender, inbox) = mpsc::channel();
        self.inbox = Some(inbox);
        let ctx = ctx.clone();
        let library = Arc::clone(library);
        std::thread::spawn(move || {
            let message = match job {
                Job::Connect => Msg::Connected(client.whoami()),
                Job::Services { name } => Msg::Services(services_job(&client, name)),
                Job::LyricsOnly => Msg::Lyrics(lyrics_job(&client, &library)),
                Job::Use(id) => {
                    let step = |step: Step| {
                        let _ = sender.send(Msg::Step(step));
                        ctx.request_repaint();
                    };
                    let result = use_job(&client, &library, &id, &step);
                    Msg::Use { id, result }
                }
                Job::Look(id) => {
                    let result = look_job(&client, &id);
                    Msg::Look { id, result }
                }
            };
            let _ = sender.send(message);
            ctx.request_repaint();
        });
    }
}

fn services_job(client: &Client, name: bool) -> Result<(Vec<Service>, Option<String>), Error> {
    let name = if name {
        Some(client.whoami()?.church_name)
    } else {
        None
    };
    Ok((client.services(DAYS)?, name))
}

fn look_job(client: &Client, id: &str) -> Result<(Vec<Service>, usize), Error> {
    let services = client.services(DAYS)?;
    let media = if services.iter().any(|service| service.id == id) {
        client.media(id)?.len()
    } else {
        0
    };
    Ok((services, media))
}

fn lyrics_job(client: &Client, library: &Mutex<Library>) -> Result<SyncReport, Failure> {
    let lyrics = client.lyrics()?;
    Ok(sync_lyrics(library, &lyrics)?)
}

/// The chosen service's lyrics, then its screen files. The run order is the frame's step,
/// because the run order lives on the frame's side.
fn use_job(
    client: &Client,
    library: &Mutex<Library>,
    id: &str,
    step: &dyn Fn(Step),
) -> Result<Applied, Failure> {
    let services = client.services(DAYS)?;
    let Some(service) = services.iter().find(|service| service.id == id) else {
        return Ok(Applied {
            services,
            found: None,
        });
    };
    let report = sync_lyrics(library, &service.songs)?;
    let media = media_job(client, library, id, step)?;
    step(Step::Plan);
    Ok(Applied {
        found: Some((report, media)),
        services,
    })
}

/// Downloads and stores one file at a time. A refused key stops the batch, because every
/// file after it would be refused too; any other failed file is counted and skipped.
fn media_job(
    client: &Client,
    library: &Mutex<Library>,
    event_id: &str,
    step: &dyn Fn(Step),
) -> Result<MediaReport, Failure> {
    let rows = client.media(event_id)?;
    let mut store = MediaStore::new(library)?;
    for (index, row) in rows.iter().enumerate() {
        step(Step::Media(index + 1, rows.len()));
        match client.media_file(event_id, &row.variant_id) {
            Ok(bytes) => store.store(
                library,
                &Downloaded {
                    name: row.name.clone(),
                    file_name: row.file_name.clone(),
                    bytes,
                },
            )?,
            Err(Error::Unauthorized) => return Err(Failure::Emet(Error::Unauthorized)),
            Err(_) => store.fail(),
        }
    }
    Ok(store.report)
}

/// The saved token. One an older Patmos left in the library moves into the store first, and
/// is blanked there only once the store holds it, so a failed move loses nothing.
fn load_token(library: &mut Library, store: &TokenStore) -> String {
    let old = stored(library, KEY_TOKEN);
    if old.is_empty() {
        return store.read().unwrap_or_else(|err| {
            log::warn!("emet token: {err}");
            String::new()
        });
    }
    match store.write(&old) {
        Ok(()) => {
            if let Err(err) = library.set_setting(KEY_TOKEN, "") {
                log::warn!("{KEY_TOKEN}: {err}");
            }
        }
        Err(err) => log::warn!("emet token: kept in the library: {err}"),
    }
    old
}

fn stored(library: &Library, key: &str) -> String {
    match library.setting(key) {
        Ok(value) => value.unwrap_or_default(),
        Err(err) => {
            log::warn!("{key}: {err}");
            String::new()
        }
    }
}

const WEEKDAYS_PT: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
const WEEKDAYS_EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS_PT: [&str; 12] = [
    "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
];
const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// "dom 20 dez" or "Sun 20 Dec".
fn day_label<Tz: TimeZone>(at: &DateTime<Tz>, en: bool) -> String {
    let weekday = at.weekday().num_days_from_monday() as usize;
    let month = at.month0() as usize;
    let (weekdays, months) = if en {
        (WEEKDAYS_EN, MONTHS_EN)
    } else {
        (WEEKDAYS_PT, MONTHS_PT)
    };
    format!("{} {} {}", weekdays[weekday], at.day(), months[month])
}

fn clock<Tz: TimeZone>(at: &DateTime<Tz>) -> String {
    format!("{:02}:{:02}", at.hour(), at.minute())
}

/// A service's start in `zone`: "dom 20 dez · 19:00". Emet sends UTC.
fn when_label_in<Tz: TimeZone>(starts_at: &str, zone: &Tz, en: bool) -> String {
    let text = starts_at.trim();
    match DateTime::parse_from_rfc3339(text) {
        Ok(at) => {
            let at = at.with_timezone(zone);
            format!("{} · {}", day_label(&at, en), clock(&at))
        }
        Err(_) => text.to_owned(),
    }
}

/// The name, date and time of a service's run order.
fn day_of(service: &Service) -> (NaiveDate, String) {
    DateTime::parse_from_rfc3339(service.starts_at.trim())
        .ok()
        .map(|at| at.with_timezone(&chrono::Local))
        .map_or_else(
            || (chrono::Local::now().date_naive(), String::new()),
            |at| (at.date_naive(), clock(&at)),
        )
}

/// The run order of `service` and the songs it has brought there: the one made from it, else
/// the one with its name and date, else a new one. Two services of one day can share a name, so
/// a different time is another run order.
fn run_of_service(
    library: &mut Library,
    service: &Service,
) -> Result<(EventId, Vec<SongId>), LibraryError> {
    let links = library.emet_runs()?;
    if let Some(link) = links.iter().find(|link| link.service == service.id) {
        return Ok((link.event, link.songs.clone()));
    }
    let (date, time) = day_of(service);
    let date = crate::session::iso_date(date);
    let name = service.name.trim();
    let found = library.events()?.into_iter().find(|event| {
        event.date == date
            && event.name.trim().to_lowercase() == name.to_lowercase()
            && (event.time.is_empty() || time.is_empty() || event.time == time)
            && links.iter().all(|link| link.event != event.id)
    });
    if let Some(event) = found {
        return Ok((event.id, Vec::new()));
    }
    let made = library.create_event(&date, name)?;
    library.set_event_time(made, &time)?;
    Ok((made, Vec::new()))
}

/// Where a run order that holds only fixed sections gets its songs: before the ones that close
/// the newest run order with sections of its own. `None` is the end.
fn before_closing(
    library: &Library,
    run: EventId,
    items: &[RunItem],
) -> Result<Option<usize>, LibraryError> {
    let mut events = library.events()?;
    events.sort_by_key(|event| std::cmp::Reverse(event.id.0));
    for event in events.into_iter().filter(|event| event.id != run) {
        let there = library.run_order(event.id)?;
        let own = |item: &RunItem| matches!(item, RunItem::Section(section) if !section.fixed);
        let Some(last) = there.iter().rposition(own) else {
            continue;
        };
        let closing: Vec<_> = there[last..]
            .iter()
            .filter(|item| matches!(item, RunItem::Section(section) if section.fixed))
            .map(RunItem::id)
            .collect();
        return Ok(items.iter().position(|item| closing.contains(&item.id())));
    }
    Ok(None)
}

/// Today's services and the later ones, soonest first, with their place in `services`.
fn coming<Tz: TimeZone>(services: &[Service], today: NaiveDate, zone: &Tz) -> Vec<usize> {
    let mut rows: Vec<(Option<DateTime<Tz>>, usize)> = services
        .iter()
        .enumerate()
        .map(|(index, service)| {
            let at = DateTime::parse_from_rfc3339(service.starts_at.trim())
                .ok()
                .map(|at| at.with_timezone(zone));
            (at, index)
        })
        .filter(|(at, _)| at.as_ref().is_none_or(|at| at.date_naive() >= today))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    rows.into_iter().map(|(_, index)| index).collect()
}

/// The list as kept in the library: id, name and start of each.
fn kept_list(text: &str) -> Vec<Service> {
    let rows: Vec<[String; 3]> = serde_json::from_str(text).unwrap_or_default();
    rows.into_iter()
        .map(|[id, name, starts_at]| Service {
            id,
            name,
            starts_at,
            songs: Vec::new(),
        })
        .collect()
}

fn list_to_keep(services: &[Service]) -> String {
    let rows: Vec<[&str; 3]> = services
        .iter()
        .map(|service| {
            [
                service.id.as_str(),
                service.name.as_str(),
                service.starts_at.as_str(),
            ]
        })
        .collect();
    serde_json::to_string(&rows).unwrap_or_default()
}

/// "Última vez: hoje às 14:02." or "Última vez: dom 20 dez às 14:02.", in `zone`.
fn last_label_in<Tz: TimeZone>(tr: &Tr, last: &str, now: &DateTime<Tz>) -> Option<String> {
    let at = DateTime::parse_from_rfc3339(last.trim())
        .ok()?
        .with_timezone(&now.timezone());
    let time = clock(&at);
    Some(if at.date_naive() == now.date_naive() {
        tr.t_args("emet-last-today", &[("time", time)])
    } else {
        tr.t_args(
            "emet-last-day",
            &[("day", day_label(&at, tr.lang() == "en")), ("time", time)],
        )
    })
}

/// "emet.example.org" from "https://emet.example.org/".
fn host_of(base: &str) -> String {
    let base = base.trim();
    let rest = base
        .split_once("://")
        .map_or(base, |(_, rest)| rest)
        .trim_end_matches('/');
    rest.to_owned()
}

fn failure_key(error: &Error) -> &'static str {
    match error {
        Error::Missing | Error::Unauthorized => "emet-refused",
        Error::Network => "emet-network",
        Error::Malformed => "emet-malformed",
        Error::TooLarge => "emet-too-large",
        Error::Insecure => "emet-insecure",
    }
}

impl PatmosApp {
    pub(super) fn emet_page(&self) -> view::EmetIn {
        let emet = &self.emet;
        let connection = if emet.connected() {
            view::EmetConnection::Yes {
                church: if emet.church_name.is_empty() {
                    host_of(&emet.base_url)
                } else {
                    emet.church_name.clone()
                },
                host: host_of(&emet.base_url),
            }
        } else {
            view::EmetConnection::Not {
                address: emet.base_url.clone(),
                key: emet.key.clone(),
                busy: emet.busy(),
            }
        };
        view::EmetIn {
            connection,
            status: match (&self.emet.status, &self.emet.list_error) {
                (Status::Idle, Some(error)) => {
                    view::EmetLine::Failed(self.tr.t(failure_key(error)))
                }
                _ => self.emet_line(),
            },
        }
    }

    /// "Do Emet" of the Roteiros page; `None` when Emet is not connected.
    pub(super) fn emet_row(&mut self) -> Option<view::EmetRow> {
        if !self.emet.connected() {
            return None;
        }
        let brought = match lock_library(&self.library).emet_runs() {
            Ok(links) => links,
            Err(err) => {
                log::warn!("emet runs: {err}");
                Vec::new()
            }
        };
        let en = self.tr.lang() == "en";
        let shown = self.shown_services();
        let emet = &self.emet;
        let cards = shown
            .iter()
            .map(|index| {
                let service = &emet.services[*index];
                view::EmetCard {
                    name: service.name.clone(),
                    when: when_label_in(&service.starts_at, &chrono::Local, en),
                    brought: brought.iter().any(|link| link.service == service.id),
                }
            })
            .collect();
        let chosen = shown
            .iter()
            .position(|index| Some(&emet.services[*index].id) == emet.chosen.as_ref());
        let offline = emet.list_error.as_ref().map(|error| {
            self.tr.t(match error {
                Error::Network => "emet-offline",
                other => failure_key(other),
            })
        });
        Some(view::EmetRow {
            cards,
            chosen,
            offline,
            loading: emet.want_list || (emet.inbox.is_some() && emet.services.is_empty()),
            busy: emet.busy(),
            line: match self.emet_line() {
                view::EmetLine::Quiet(_) => view::EmetLine::None,
                line => line,
            },
            plan: emet.plan.clone(),
            compare: self
                .emet_to_compare()
                .into_iter()
                .map(|(_, name)| name)
                .collect(),
        })
    }

    fn shown_services(&self) -> Vec<usize> {
        let today = chrono::Local::now().date_naive();
        coming(&self.emet.services, today, &chrono::Local)
    }

    fn chosen_service(&self) -> Option<&Service> {
        let id = self.emet.chosen.as_ref()?;
        self.emet.services.iter().find(|service| &service.id == id)
    }

    /// The day, time and name the chosen service gives its run order.
    pub(super) fn emet_fields(&self) -> Option<(NaiveDate, String, String)> {
        let service = self.chosen_service()?;
        let (day, time) = day_of(service);
        Some((day, time, service.name.trim().to_owned()))
    }

    /// Something else was chosen, or the page closed.
    pub(super) fn emet_let_go(&mut self) {
        self.emet.chosen = None;
        self.emet.plan = None;
    }

    pub(super) fn emet_setup_intent(&mut self, intent: view::EmetIntent, ctx: &egui::Context) {
        use view::EmetIntent as Intent;
        if !self.emet.connected() {
            return;
        }
        match intent {
            Intent::Pick(at) => {
                if !self.emet.busy()
                    && let Some(index) = self.shown_services().get(at)
                {
                    self.emet.chosen = Some(self.emet.services[*index].id.clone());
                    self.emet.plan = None;
                    if !matches!(self.emet.status, Status::Idle) {
                        self.emet.status = Status::Idle;
                    }
                }
            }
            Intent::Create | Intent::Apply => {
                if let Some(id) = self.emet.chosen.clone() {
                    self.emet.plan = None;
                    self.emet.start(ctx, &self.library, Job::Use(id));
                }
            }
            Intent::Update => {
                if let Some(id) = self.emet.chosen.clone() {
                    self.emet.start(ctx, &self.library, Job::Look(id));
                }
            }
            Intent::Cancel => self.emet.plan = None,
            Intent::Lyrics => {
                self.emet.plan = None;
                self.emet.start(ctx, &self.library, Job::LyricsOnly);
            }
            Intent::Retry => self.emet.want_list = true,
            Intent::Compare(index) => {
                if let Some((song, _)) = self.emet_to_compare().get(index).cloned() {
                    self.open_compare(song);
                }
            }
        }
    }

    /// What bringing `service` again would change, a sentence each. `None` when its run order
    /// is gone: then it is made anew, and there is nothing to ask.
    fn changes_of(
        &self,
        service: &Service,
        media: usize,
    ) -> Result<Option<Vec<String>>, LibraryError> {
        let library = lock_library(&self.library);
        let Some(link) = library
            .emet_runs()?
            .into_iter()
            .find(|link| link.service == service.id)
        else {
            return Ok(None);
        };
        let present: Vec<SongId> = library
            .run_order(link.event)?
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        let live = self
            .live
            .and_then(|item| self.song_item(item))
            .map(|row| row.song);
        let (mut add, mut lyrics, mut kept) = (Vec::new(), Vec::new(), Vec::new());
        let (mut now, mut on_wall) = (Vec::new(), None);
        for lyric in &service.songs {
            let title = lyric.title.trim().to_owned();
            let id = match effect_of(&library, lyric)? {
                None => continue,
                Some(Effect::New) => {
                    add.push(title);
                    continue;
                }
                Some(Effect::Same(id)) => id,
                Some(Effect::Changed(id)) => {
                    if live == Some(id) {
                        on_wall = Some(title.clone());
                    }
                    lyrics.push(title.clone());
                    id
                }
                Some(Effect::Both(id)) => {
                    kept.push(title.clone());
                    id
                }
            };
            if !present.contains(&id) && !link.songs.contains(&id) && !now.contains(&id) {
                add.push(title);
            }
            now.push(id);
        }
        add.dedup();
        let left: Vec<String> = link
            .songs
            .iter()
            .filter(|id| !now.contains(id))
            .filter_map(|id| self.summaries.iter().find(|song| song.id == *id))
            .map(|song| song.title.clone())
            .collect();
        let tr = &self.tr;
        let mut lines: Vec<String> = [
            ("emet-plan-add", &add),
            ("emet-plan-lyrics", &lyrics),
            ("emet-plan-kept", &kept),
            ("emet-plan-left", &left),
        ]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(key, names)| tr.t_args(key, &[("names", names.join(", "))]))
        .collect();
        if add.is_empty() && lyrics.is_empty() && kept.is_empty() && left.is_empty() {
            lines.push(tr.t("emet-plan-none"));
        }
        if !add.is_empty() && library.event_locked(link.event)? {
            lines.push(tr.t("emet-plan-locked"));
        }
        if let Some(name) = on_wall {
            lines.push(tr.t_args("emet-plan-live", &[("name", name)]));
        }
        lines.push(tr.t_count("emet-plan-media", media));
        Ok(Some(lines))
    }

    fn finish_look(&mut self, id: &str, result: Result<(Vec<Service>, usize), Error>) {
        let (services, media) = match result {
            Ok(found) => found,
            Err(error) => {
                self.emet.status = Status::Failed(error);
                return;
            }
        };
        let service = services.iter().find(|service| service.id == id).cloned();
        self.keep_services(services);
        self.emet.status = Status::Idle;
        let Some(service) = service else {
            self.emet.status = Status::Gone;
            return;
        };
        // Another card was chosen meanwhile, or the page closed.
        if self.emet.chosen.as_deref() != Some(id) {
            return;
        }
        match self.changes_of(&service, media) {
            Ok(plan) => self.emet.plan = plan,
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// The songs of the last report that still have Emet's text beside the Patmos one.
    fn emet_to_compare(&self) -> Vec<(SongId, String)> {
        let kept = match &self.emet.status {
            Status::Lyrics(report) => &report.kept,
            Status::Used(used) => &used.kept,
            _ => return Vec::new(),
        };
        let library = lock_library(&self.library);
        kept.iter()
            .filter_map(|title| {
                let song = self.summaries.iter().find(|song| &song.title == title)?;
                super::compare::emet_version_of(&library, song.id)?;
                Some((song.id, title.clone()))
            })
            .collect()
    }

    fn emet_line(&self) -> view::EmetLine {
        use view::EmetLine as Line;
        let tr = &self.tr;
        match &self.emet.status {
            Status::Idle => last_label_in(tr, &self.emet.last_run, &chrono::Local::now())
                .map_or(Line::None, Line::Quiet),
            Status::Connecting => Line::Working(tr.t("emet-connecting"), 0.3),
            Status::Planning => Line::Working(tr.t("emet-planning"), 0.3),
            Status::Working(step) => {
                let text = match *step {
                    Step::Lyrics => tr.t("emet-step-lyrics"),
                    Step::Media(n, total) => {
                        tr.t_numbers("emet-step-media", &[("n", n), ("total", total)])
                    }
                    Step::Plan => tr.t("emet-step-plan"),
                };
                Line::Working(text, step.done())
            }
            Status::Lyrics(report) => Line::Done(counts(tr, report)),
            Status::Used(used) => Line::Done(used_text(tr, used)),
            Status::Failed(error) => Line::Failed(tr.t(failure_key(error))),
            Status::Gone => Line::Failed(tr.t("emet-gone")),
        }
    }

    /// Asks for the coming services when the page opens connected, and takes in what the
    /// worker sent.
    pub(super) fn pump_emet(&mut self, ctx: &egui::Context) {
        let open = matches!(
            self.floating.topic(),
            Some(Topic::Emet | Topic::Event(EventTab::New | EventTab::Open))
        );
        if open && !self.emet.was_open {
            self.emet.want_list = true;
            // A report seen before the page was closed is not news.
            if !self.emet.busy() {
                self.emet.status = Status::Idle;
            }
        }
        self.emet.was_open = open;
        if open && self.emet.want_list && !self.emet.busy() && self.emet.connected() {
            self.emet.want_list = false;
            let name = self.emet.church_name.is_empty();
            self.emet.start(ctx, &self.library, Job::Services { name });
        }
        let messages: Vec<Msg> = {
            let Some(inbox) = &self.emet.inbox else {
                return;
            };
            inbox.try_iter().collect()
        };
        for message in messages {
            match message {
                Msg::Step(step) => self.emet.status = Status::Working(step),
                Msg::Connected(result) => self.finish_connect(result),
                Msg::Services(Ok((services, name))) => {
                    if let Some(name) = name {
                        self.emet.church_name = name;
                        self.save_settings(&[(KEY_CHURCH_NAME, self.emet.church_name.clone())]);
                    }
                    self.keep_services(services);
                }
                Msg::Services(Err(error)) => self.emet.list_error = Some(error),
                Msg::Look { id, result } => self.finish_look(&id, result),
                Msg::Lyrics(result) => self.finish_lyrics(ctx, result),
                Msg::Use { id, result } => self.finish_use(ctx, &id, result),
            }
        }
    }

    pub(super) fn emet_intent(
        &mut self,
        ctx: &egui::Context,
        intent: &view::SettingsIntent,
    ) -> bool {
        use view::SettingsIntent as Intent;
        match intent {
            Intent::EmetBase(text) => self.emet.base_url = text.clone(),
            Intent::EmetKey(text) => self.emet.key = text.clone(),
            Intent::EmetConnect => {
                if !self.emet.base_url.trim().is_empty() && !self.emet.key.trim().is_empty() {
                    self.emet.start(ctx, &self.library, Job::Connect);
                }
            }
            Intent::EmetDisconnect => self.disconnect(),
            _ => return false,
        }
        true
    }

    /// Writes `pairs` to the library; a failure becomes the notice.
    fn save_settings(&mut self, pairs: &[(&str, String)]) -> bool {
        let mut library = lock_library(&self.library);
        for (key, value) in pairs {
            if let Err(err) = library.set_setting(key, value) {
                drop(library);
                self.notice.problem(library_notice(&self.tr, &err));
                return false;
            }
        }
        true
    }

    /// Emet said which church the key reaches. Only now is the key stored.
    fn finish_connect(&mut self, result: Result<Whoami, Error>) {
        let who = match result {
            Ok(who) => who,
            Err(error) => {
                self.emet.status = Status::Failed(error);
                return;
            }
        };
        self.emet.status = Status::Idle;
        if let Err(err) = self.emet.store.write(&self.emet.key) {
            self.notice
                .problem(library_notice(&self.tr, &LibraryError::Io(err)));
            return;
        }
        let base = self.emet.base_url.trim().trim_end_matches('/').to_owned();
        if !self.save_settings(&[
            (KEY_BASE, base.clone()),
            (KEY_CHURCH, who.church_id.clone()),
            (KEY_CHURCH_NAME, who.church_name.clone()),
        ]) {
            return;
        }
        self.emet.base_url = base;
        self.emet.token = std::mem::take(&mut self.emet.key);
        self.emet.church_id = who.church_id;
        self.emet.church_name = who.church_name;
        // The list kept from another key is not this church's.
        self.keep_services(Vec::new());
        self.emet.want_list = true;
    }

    /// Forgets the key and the church; the address stays for the next key.
    fn disconnect(&mut self) {
        if self.emet.busy() {
            return;
        }
        if let Err(err) = self.emet.store.write("") {
            self.notice
                .problem(library_notice(&self.tr, &LibraryError::Io(err)));
            return;
        }
        self.emet.token.clear();
        self.emet.key.clear();
        self.emet.church_id.clear();
        self.emet.church_name.clear();
        self.keep_services(Vec::new());
        self.emet_let_go();
        self.emet.status = Status::Idle;
        let _ = self.save_settings(&[
            (KEY_CHURCH, String::new()),
            (KEY_CHURCH_NAME, String::new()),
        ]);
    }

    /// A job finished well: the quiet line will say when.
    fn ran_now(&mut self) {
        self.emet.last_run = chrono::Local::now().to_rfc3339();
        let _ = self.save_settings(&[(KEY_LAST, self.emet.last_run.clone())]);
    }

    /// Shows what a stopped job left: Emet's refusal on the page, a library error as a notice.
    fn fail(&mut self, failure: Failure) {
        match failure {
            Failure::Emet(error) => self.emet.status = Status::Failed(error),
            Failure::Library(err) => {
                self.emet.status = Status::Idle;
                self.notice.problem(library_notice(&self.tr, &err));
            }
        }
    }

    fn finish_lyrics(&mut self, ctx: &egui::Context, result: Result<SyncReport, Failure>) {
        // Even a stopped batch may have stored some songs.
        self.songs_changed(
            ctx,
            result
                .as_ref()
                .map(|report| report.replaced.as_slice())
                .ok(),
        );
        match result {
            Ok(report) => {
                self.ran_now();
                self.emet.status = Status::Lyrics(report);
            }
            Err(failure) => self.fail(failure),
        }
    }

    /// Lyrics and media are stored; the service's songs go into the run order of that service.
    fn finish_use(&mut self, ctx: &egui::Context, id: &str, result: Result<Applied, Failure>) {
        // A stopped batch may have stored songs and files before it stopped.
        if let Err(err) = self.refresh_media() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        let Applied { services, found } = match result {
            Ok(applied) => applied,
            Err(failure) => {
                self.songs_changed(ctx, None);
                self.fail(failure);
                return;
            }
        };
        let service = services.iter().find(|service| service.id == id).cloned();
        self.keep_services(services);
        self.forget_setup_reads();
        let Some((report, media)) = found else {
            self.emet.status = Status::Gone;
            return;
        };
        self.songs_changed(ctx, Some(&report.replaced));
        let (items, opened) = match service {
            Some(service) => self.fill_run_of(ctx, &service, &unique_ids(&report.ids)),
            None => (0, false),
        };
        self.ran_now();
        let used = Used {
            items,
            lyrics: report.added + report.updated + report.unchanged,
            media: media.added + media.unchanged,
            failed: report.failed + media.failed,
            kept: report.kept,
        };
        // As "Criar roteiro" does, the page closes on the run order, unless there is something
        // to read or do about what came.
        let on_page = matches!(
            self.floating.topic(),
            Some(Topic::Event(EventTab::New | EventTab::Open))
        );
        if on_page
            && opened
            && used.failed == 0
            && used.kept.is_empty()
            && !self.notice.is_problem()
        {
            self.floating.close_topic();
            self.notice.info(used_text(&self.tr, &used));
        }
        self.emet.status = Status::Used(used);
    }

    /// Puts what is missing of `songs` into the service's run order, and opens it when nothing is
    /// on air. A song the service brought before and the operator took out stays out. Returns how
    /// many of `songs` that run order has, and whether it is the open one now. The open run order
    /// is left as it is, unless it is the service's.
    fn fill_run_of(
        &mut self,
        ctx: &egui::Context,
        service: &Service,
        songs: &[SongId],
    ) -> (usize, bool) {
        let run = {
            let mut library = lock_library(&self.library);
            run_of_service(&mut library, service)
                .and_then(|(run, before)| library.run_order(run).map(|items| (run, before, items)))
        };
        let (run, before, items) = match run {
            Ok(run) => run,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                return (0, false);
            }
        };
        let present: Vec<SongId> = items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        let had: Vec<SongId> = present.iter().chain(&before).copied().collect();
        let missing = ids_to_append(&had, songs);
        let open = run == self.event.id;
        if open && !missing.is_empty() {
            self.remember_run();
        }
        let mut added = 0;
        let mut refused = None;
        // With only fixed sections there, the songs get a section of the run order's own.
        if !missing.is_empty() && super::run_fixed::only_fixed(&items) {
            let name = super::run_column::default_section_title(&self.tr, &items);
            let mut library = lock_library(&self.library);
            let at = before_closing(&library, run, &items);
            if let Err(err) = at.and_then(|at| library.add_section(run, &name, at)) {
                refused = Some(library_notice(&self.tr, &err));
            }
        }
        for song in &missing {
            match lock_library(&self.library).add_item(run, *song) {
                Ok(_) => added += 1,
                Err(err) => refused = Some(library_notice(&self.tr, &err)),
            }
        }
        if open && !missing.is_empty() && added == 0 {
            self.forget_run();
        }
        let linked = {
            let mut library = lock_library(&self.library);
            library.run_order(run).and_then(|items| {
                let now: Vec<SongId> = items
                    .iter()
                    .filter_map(|item| item.as_song().map(|song| song.song))
                    .collect();
                let held = songs.iter().filter(|song| now.contains(song)).count();
                library.link_emet_run(&EmetRun {
                    service: service.id.clone(),
                    event: run,
                    songs: songs
                        .iter()
                        .copied()
                        .filter(|song| now.contains(song) || before.contains(song))
                        .collect(),
                })?;
                Ok(held)
            })
        };
        let held = linked.unwrap_or_else(|err| {
            refused = Some(library_notice(&self.tr, &err));
            0
        });
        if let Err(err) = self.reload_events().and_then(|()| self.reload_items()) {
            refused = Some(library_notice(&self.tr, &err));
        }
        if !open {
            // Recording a timing keeps its song open, and the wall must not go dark for this.
            if self.wall_on_air() || self.recording.is_some() {
                self.offer_open_run(run, service.name.trim());
            } else {
                self.switch_event(run, ctx);
            }
        }
        if let Some(refused) = refused {
            self.notice.problem(refused);
        }
        (held, run == self.event.id)
    }

    /// Takes Emet's list, and keeps it for when Emet cannot be reached.
    fn keep_services(&mut self, services: Vec<Service>) {
        self.emet.list_error = None;
        self.emet.services = services;
        let text = list_to_keep(&self.emet.services);
        let _ = self.save_settings(&[(KEY_SERVICES, text)]);
    }

    /// The worker wrote songs. Reloads the list, and the song on screen when it was touched.
    /// `None` when it is not known which songs, so the one on screen reloads anyway.
    fn songs_changed(&mut self, ctx: &egui::Context, ids: Option<&[SongId]>) {
        if let Err(err) = self.reload_summaries() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        self.refresh_touched(ctx, ids);
    }

    fn refresh_touched(&mut self, ctx: &egui::Context, ids: Option<&[SongId]>) {
        let current = match self.selection {
            Some(crate::session::Selection::Song(id)) => Some(id),
            Some(crate::session::Selection::Item(item)) => self
                .items
                .iter()
                .find(|row| row.id() == item)
                .and_then(|row| row.as_song().map(|song| song.song)),
            None => None,
        };
        // Reloading drops an open slide edit. Saving that draft would write the
        // pre-sync song back over the lyric that just landed.
        if current.is_some_and(|current| ids.is_none_or(|ids| ids.contains(&current))) {
            match self.selection {
                Some(crate::session::Selection::Song(id)) => {
                    self.load_song(id, self.plain_version_of(id), None);
                }
                Some(crate::session::Selection::Item(id)) => self.select_item(id),
                None => {}
            }
        }
        self.rebuild_if_live_was_touched(ctx, ids);
    }

    /// The projector and the phone read `live_song`. A replaced lyric has to rebuild it.
    fn rebuild_if_live_was_touched(&mut self, ctx: &egui::Context, ids: Option<&[SongId]>) {
        let Some(live) = self.live else {
            return;
        };
        let Some(song) = self.song_item(live).map(|row| row.song) else {
            return;
        };
        if ids.is_some_and(|ids| !ids.contains(&song)) {
            return;
        }
        self.rebuild_live(ctx);
    }
}

fn unique_ids(ids: &[SongId]) -> Vec<SongId> {
    let mut seen = std::collections::HashSet::new();
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

fn counts(tr: &Tr, report: &SyncReport) -> String {
    let mut text = tr.t_numbers(
        "emet-lyrics-done",
        &[
            ("added", report.added),
            ("updated", report.updated),
            ("unchanged", report.unchanged),
            ("failed", report.failed),
        ],
    );
    if let Some(kept) = kept_line(tr, &report.kept) {
        text.push(' ');
        text.push_str(&kept);
    }
    text
}

fn kept_line(tr: &Tr, names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    Some(format!(
        "{}: {}.",
        tr.t_count("emet-kept-both", names.len()),
        names.join(", ")
    ))
}

fn used_text(tr: &Tr, used: &Used) -> String {
    let args = [
        ("items", used.items),
        ("lyrics", used.lyrics),
        ("media", used.media),
        ("failed", used.failed),
    ];
    let mut text = if used.failed == 0 {
        tr.t_numbers("emet-use-done", &args)
    } else {
        tr.t_numbers("emet-use-done-failed", &args)
    };
    if let Some(kept) = kept_line(tr, &used.kept) {
        text.push(' ');
        text.push_str(&kept);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emet::{Lyric, MediaReport};

    fn lyric(title: &str, text: &str) -> Lyric {
        Lyric {
            title: title.to_owned(),
            artist: "Adhemar".to_owned(),
            lyrics: text.to_owned(),
            link: String::new(),
            updated_at: "2026-12-01T12:00:00Z".to_owned(),
        }
    }

    fn service(songs: Vec<Lyric>) -> Service {
        Service {
            id: "domingo".to_owned(),
            name: "Domingo".to_owned(),
            starts_at: "2026-12-20T13:00:00Z".to_owned(),
            songs,
        }
    }

    fn song_titles(app: &PatmosApp) -> Vec<String> {
        app.items
            .iter()
            .filter_map(|item| item.as_song())
            .map(|song| {
                lock_library(&app.library)
                    .get_song(song.song)
                    .expect("song")
                    .title
            })
            .collect()
    }

    const NO_MEDIA: MediaReport = MediaReport {
        added: 0,
        unchanged: 0,
        failed: 0,
    };

    /// What the worker's job does once Emet has answered, without the media.
    fn applied(app: &PatmosApp, services: Vec<Service>) -> Result<Applied, Failure> {
        let found = match services.iter().find(|service| service.id == "domingo") {
            Some(service) => Some((sync_lyrics(&app.library, &service.songs)?, NO_MEDIA)),
            None => None,
        };
        Ok(Applied { services, found })
    }

    fn app() -> PatmosApp {
        super::super::tests::app_on(Library::open_in_memory().expect("library")).0
    }

    fn done(app: &PatmosApp) -> String {
        match app.emet_line() {
            view::EmetLine::Done(text) | view::EmetLine::Failed(text) => text,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn lyrics_only_leaves_the_roteiro_and_a_service_appends_the_missing_songs() {
        let mut app = app();
        let lyrics = sync_lyrics(
            &app.library,
            &[lyric("Primeira", "um"), lyric("Segunda", "dois")],
        )
        .map_err(Failure::from);
        let ctx = egui::Context::default();
        app.finish_lyrics(&ctx, lyrics);
        assert!(song_titles(&app).is_empty());
        let before = app.event.id;
        assert_eq!(app.summaries.len(), 2);
        assert!(!app.emet.last_run.is_empty());

        let first = applied(
            &app,
            vec![service(vec![
                lyric("Primeira", "um"),
                lyric("Segunda", "dois"),
                lyric("Terceira", "três"),
            ])],
        );
        app.finish_use(&ctx, "domingo", first);
        assert_eq!(song_titles(&app), vec!["Primeira", "Segunda", "Terceira"]);
        assert_eq!(app.event.name, "Domingo", "nothing on air: it opens");
        assert_eq!(app.event.date, "2026-12-20");
        assert!(run_songs(&app, before).is_empty(), "the other is untouched");

        let newer = Lyric {
            updated_at: "2026-12-10T12:00:00Z".to_owned(),
            lyrics: "um novo".to_owned(),
            ..lyric("Primeira", "um")
        };
        let second = applied(
            &app,
            vec![service(vec![
                newer,
                lyric("Quarta", "quatro"),
                lyric("Segunda", "dois"),
            ])],
        );
        app.finish_use(&ctx, "domingo", second);
        assert_eq!(
            song_titles(&app),
            vec!["Primeira", "Segunda", "Terceira", "Quarta"]
        );
        let first = app.items[0].as_song().expect("song").song;
        let text = lock_library(&app.library).get_song(first).expect("song");
        assert_eq!(text.sections[0].lines, vec!["um novo".to_owned()]);
        assert_eq!(
            done(&app),
            "Pronto: 3 músicas no roteiro do culto, 3 letras e 0 arquivos de mídia na Biblioteca."
        );
    }

    fn run_songs(app: &PatmosApp, run: patmos_library::EventId) -> Vec<SongId> {
        let items = lock_library(&app.library).run_order(run).expect("run");
        items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect()
    }

    fn runs_named(app: &PatmosApp, name: &str) -> Vec<patmos_library::Event> {
        let events = lock_library(&app.library).events().expect("events");
        events
            .into_iter()
            .filter(|event| event.name == name)
            .collect()
    }

    #[test]
    fn using_a_service_twice_adds_nothing_and_makes_no_second_run_order() {
        let mut app = app();
        let ctx = egui::Context::default();
        let songs = || {
            vec![service(vec![
                lyric("Primeira", "um"),
                lyric("Segunda", "dois"),
            ])]
        };
        app.finish_use(&ctx, "domingo", applied(&app, songs()));
        let items = app.items.clone();
        // The run order changed while the second one downloaded.
        let other = lock_library(&app.library)
            .create_event("2026-12-27", "Outro")
            .expect("event");
        app.switch_event(other, &ctx);
        app.finish_use(&ctx, "domingo", applied(&app, songs()));
        assert_eq!(app.items, items, "the service's run order is open again");
        assert_eq!(runs_named(&app, "Domingo").len(), 1);
        assert!(run_songs(&app, other).is_empty());
    }

    #[test]
    fn with_something_on_air_the_service_waits_and_the_notice_opens_it() {
        let mut app = app();
        let ctx = egui::Context::default();
        let today = app.event.id;
        let song = lock_library(&app.library)
            .add_song(&crate::operator::sample_song())
            .expect("song");
        app.reload_summaries().expect("songs");
        assert!(app.append_song(song));
        let live = app.items[0].id();
        app.go_live(live, 0, &ctx);
        let next = applied(&app, vec![service(vec![lyric("Primeira", "um")])]);
        app.finish_use(&ctx, "domingo", next);
        assert_eq!((app.event.id, app.live), (today, Some(live)));
        assert_eq!(run_songs(&app, today), [song], "not touched");
        let run = runs_named(&app, "Domingo")[0].id;
        assert_eq!(run_songs(&app, run).len(), 1);
        assert_eq!(app.notice.as_deref(), Some("Roteiro pronto: Domingo"));
        assert_eq!(app.notice_action_label().as_deref(), Some("Abrir"));

        app.apply_notice_action(&ctx);
        assert_eq!(app.live, Some(live), "the wall waits for the answer");
        assert_eq!(app.event.id, today);
        assert!(app.run_setup.pending().is_some(), "it asks first");

        app.end_live(&ctx);
        app.ask_to_open_run(run, &ctx);
        assert_eq!(app.event.id, run);
    }

    #[test]
    fn two_services_of_one_day_with_one_name_have_their_own_run_orders() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.finish_use(
            &ctx,
            "domingo",
            applied(&app, vec![service(vec![lyric("Primeira", "um")])]),
        );
        let mut night = service(vec![lyric("Segunda", "dois")]);
        night.id = "noite".to_owned();
        night.starts_at = "2026-12-20T15:00:00Z".to_owned();
        let found = sync_lyrics(&app.library, &night.songs)
            .map(|report| Applied {
                services: vec![night.clone()],
                found: Some((report, NO_MEDIA)),
            })
            .map_err(Failure::from);
        app.finish_use(&ctx, "noite", found);
        assert_eq!(runs_named(&app, "Domingo").len(), 2);
        assert_eq!(song_titles(&app), ["Segunda"]);
    }

    #[test]
    fn a_service_that_left_the_list_is_gone_and_adds_nothing() {
        let mut app = app();
        let mut other = service(vec![lyric("Primeira", "um")]);
        other.id = "sabado".to_owned();
        let result = applied(&app, vec![other]);
        let ctx = egui::Context::default();
        app.finish_use(&ctx, "domingo", result);
        assert!(matches!(app.emet.status, Status::Gone));
        assert!(song_titles(&app).is_empty());
        assert_eq!(
            done(&app),
            "Esse culto não está mais no Emet. Escolha outro."
        );
    }

    #[test]
    fn a_refusal_midway_says_so_and_still_shows_the_files_stored_before_it() {
        let mut app = app();
        let mut store = MediaStore::new(&app.library).expect("store");
        store
            .store(
                &app.library,
                &Downloaded {
                    name: "Dízimos".to_owned(),
                    file_name: "final.PNG".to_owned(),
                    bytes: crate::emet::SAMPLE_PNG.to_vec(),
                },
            )
            .expect("stored");
        let ctx = egui::Context::default();
        app.finish_use(&ctx, "domingo", Err(Failure::Emet(Error::Unauthorized)));
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.media[0].name, "Dízimos.png");
        assert!(song_titles(&app).is_empty());
        assert!(matches!(
            app.emet.status,
            Status::Failed(Error::Unauthorized)
        ));
    }

    #[test]
    fn a_service_time_is_a_short_local_day_and_hour() {
        let brasilia = chrono::FixedOffset::west_opt(3 * 3600).expect("zone");
        assert_eq!(
            when_label_in("2026-12-20T22:00:00Z", &brasilia, false),
            "dom 20 dez · 19:00"
        );
        assert_eq!(
            when_label_in("2026-12-20T01:30:00Z", &brasilia, true),
            "Sat 19 Dec · 22:30"
        );
        assert_eq!(when_label_in(" amanhã ", &brasilia, false), "amanhã");
    }

    #[test]
    fn the_last_run_says_today_or_the_day() {
        let tr = Tr::new("pt-BR");
        let zone = chrono::FixedOffset::west_opt(3 * 3600).expect("zone");
        let now = zone
            .with_ymd_and_hms(2026, 12, 20, 18, 0, 0)
            .single()
            .expect("now");
        assert_eq!(
            last_label_in(&tr, "2026-12-20T17:02:00Z", &now).as_deref(),
            Some("Última vez: hoje às 14:02.")
        );
        assert_eq!(
            last_label_in(&tr, "2026-12-18T17:02:00Z", &now).as_deref(),
            Some("Última vez: sex 18 dez às 14:02.")
        );
        assert_eq!(last_label_in(&tr, "", &now), None);
    }

    #[test]
    fn the_coming_services_are_today_and_later_soonest_first() {
        let zone = chrono::FixedOffset::west_opt(3 * 3600).expect("zone");
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");
        let at = |starts: &str| Service {
            starts_at: starts.to_owned(),
            ..service(Vec::new())
        };
        let list = [
            at("2026-12-27T13:00:00Z"),
            at("2026-12-19T13:00:00Z"),
            at("2026-12-20T13:00:00Z"),
        ];
        assert_eq!(coming(&list, today, &zone), [2, 0]);
        assert!(coming(&[], today, &zone).is_empty());
    }

    #[test]
    fn one_of_a_repeated_song_is_added_and_a_locked_roteiro_adds_none() {
        let mut app = app();
        let ctx = egui::Context::default();
        let repeated = applied(
            &app,
            vec![service(vec![
                lyric("Primeira", "um"),
                lyric("Primeira", "um"),
            ])],
        );
        app.finish_use(&ctx, "domingo", repeated);
        assert_eq!(song_titles(&app), vec!["Primeira"]);
        assert_eq!(
            done(&app),
            "Pronto: 1 música no roteiro do culto, 2 letras e 0 arquivos de mídia na Biblioteca."
        );

        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .expect("lock");
        let blocked = applied(&app, vec![service(vec![lyric("Segunda", "dois")])]);
        app.finish_use(&ctx, "domingo", blocked);
        assert_eq!(song_titles(&app), vec!["Primeira"]);
        assert_eq!(
            done(&app),
            "Pronto: 0 músicas no roteiro do culto, 1 letra e 0 arquivos de mídia na Biblioteca."
        );
        assert!(app.notice.is_some());
    }

    #[test]
    fn a_replaced_lyric_rebuilds_the_live_song_and_drops_an_open_slide_edit() {
        let mut app = app();
        let ctx = egui::Context::default();
        let first = applied(&app, vec![service(vec![lyric("Primeira", "um")])]);
        app.finish_use(&ctx, "domingo", first);
        let item = app.items[0].id();
        app.go_live(item, 0, &ctx);
        app.slide_edit = Some(super::super::SlideEdit {
            row: 0,
            section: 0,
            slide: 0,
            text: "rascunho".to_owned(),
            focus: false,
        });

        let newer = Lyric {
            updated_at: "2026-12-10T12:00:00Z".to_owned(),
            lyrics: "um novo".to_owned(),
            ..lyric("Primeira", "um")
        };
        app.finish_use(&ctx, "domingo", applied(&app, vec![service(vec![newer])]));

        assert!(app.slide_edit.is_none());
        let live = app.live_song.as_ref().expect("live song");
        assert_eq!(live.sections[0].lines, vec!["um novo".to_owned()]);
        let shown = app.shown.as_ref().expect("editor");
        assert_eq!(shown.song.sections[0].lines, vec!["um novo".to_owned()]);
    }

    #[test]
    fn a_live_song_is_not_rebuilt_unless_its_own_text_changed() {
        let mut app = app();
        let ctx = egui::Context::default();
        let first = applied(&app, vec![service(vec![lyric("Primeira", "um")])]);
        app.finish_use(&ctx, "domingo", first);
        let item = app.items[0].id();
        app.go_live(item, 0, &ctx);
        app.slide_edit = Some(super::super::SlideEdit {
            row: 0,
            section: 0,
            slide: 0,
            text: "rascunho".to_owned(),
            focus: false,
        });
        let live_before = app.live_song.clone();

        let same = Lyric {
            updated_at: "2026-12-10T12:00:00Z".to_owned(),
            ..lyric("Primeira", "um")
        };
        app.finish_use(&ctx, "domingo", applied(&app, vec![service(vec![same])]));
        assert_eq!(app.live_song, live_before);
        assert!(
            app.slide_edit.is_some(),
            "an unchanged lyric keeps the draft"
        );

        let id = app.items[0].as_song().expect("song").song;
        let mut local = lock_library(&app.library).get_song(id).expect("song");
        local.sections[0].lines = vec!["aqui".to_owned()];
        lock_library(&app.library)
            .update_song(id, &local, true)
            .expect("local");
        app.rebuild_live(&ctx);
        app.slide_edit = Some(super::super::SlideEdit {
            row: 0,
            section: 0,
            slide: 0,
            text: "rascunho".to_owned(),
            focus: false,
        });
        let live_local = app.live_song.clone();
        let both = Lyric {
            updated_at: "2026-12-20T12:00:00Z".to_owned(),
            lyrics: "nova".to_owned(),
            ..lyric("Primeira", "um")
        };
        app.finish_use(&ctx, "domingo", applied(&app, vec![service(vec![both])]));
        assert_eq!(
            app.live_song.as_ref().expect("live").sections[0].lines,
            live_local.expect("live").sections[0].lines
        );
        assert!(
            app.slide_edit.is_some(),
            "keeping the Patmos text does not rebuild the wall"
        );
        assert!(
            done(&app).contains("1 letra mudou nos dois lados: Primeira."),
            "{}",
            done(&app)
        );
    }

    #[test]
    fn a_key_is_stored_only_once_emet_accepts_it_and_disconnect_forgets_it() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.emet_intent(
            &ctx,
            &view::SettingsIntent::EmetBase("https://emet.example.org/".to_owned()),
        );
        app.emet_intent(&ctx, &view::SettingsIntent::EmetKey("segredo".to_owned()));
        app.finish_connect(Err(Error::Unauthorized));
        assert_eq!(app.emet.store.read().expect("store"), "");
        assert!(!app.emet.connected());
        assert_eq!(
            done(&app),
            "O Emet não aceitou esta chave. Peça uma nova a quem cuida do Emet."
        );

        app.finish_connect(Ok(Whoami {
            church_id: "igreja-1".to_owned(),
            church_name: "Igreja Central".to_owned(),
        }));
        assert!(app.emet.connected());
        assert!(app.emet.key.is_empty());
        assert_eq!(app.emet.store.read().expect("store"), "segredo");
        assert!(
            stored(&lock_library(&app.library), KEY_TOKEN).is_empty(),
            "the key never goes in the library"
        );
        let reopened = Emet::load(&mut lock_library(&app.library));
        assert_eq!(
            (
                reopened.token.as_str(),
                reopened.church_name.as_str(),
                reopened.base_url.as_str()
            ),
            ("segredo", "Igreja Central", "https://emet.example.org")
        );
        match app.emet_page().connection {
            view::EmetConnection::Yes { church, host } => {
                assert_eq!(
                    (church.as_str(), host.as_str()),
                    ("Igreja Central", "emet.example.org")
                );
            }
            view::EmetConnection::Not { .. } => panic!("not connected"),
        }

        app.emet_intent(&ctx, &view::SettingsIntent::EmetDisconnect);
        assert!(!app.emet.connected());
        assert_eq!(app.emet.store.read().expect("store"), "");
        let reopened = Emet::load(&mut lock_library(&app.library));
        assert!(!reopened.connected());
        assert_eq!(reopened.base_url, "https://emet.example.org");
    }

    #[test]
    fn an_install_from_before_whoami_opens_connected_and_asks_for_the_name() {
        let mut library = Library::open_in_memory().expect("library");
        library
            .set_setting(KEY_BASE, "https://emet.example.org")
            .expect("base");
        library.set_setting(KEY_CHURCH, "igreja-1").expect("church");
        library.set_setting(KEY_TOKEN, "antigo").expect("old token");
        let emet = Emet::load(&mut library);
        assert!(emet.connected());
        assert!(emet.church_name.is_empty(), "the list job asks Emet for it");
        emet.store.write("").expect("clean up");
    }

    #[test]
    fn a_token_an_older_patmos_left_in_the_library_moves_to_the_store() {
        let mut library = Library::open_in_memory().expect("library");
        library.set_setting(KEY_TOKEN, "antigo").expect("old token");

        let emet = Emet::load(&mut library);
        assert_eq!(emet.token, "antigo");
        assert_eq!(emet.store.read().expect("store"), "antigo");
        assert_eq!(
            library.setting(KEY_TOKEN).expect("setting").as_deref(),
            Some("")
        );

        let again = Emet::load(&mut library);
        assert_eq!(again.token, "antigo");
        emet.store.write("").expect("clean up");
    }

    #[test]
    fn one_uses_the_singular_and_two_use_the_plural() {
        let tr = Tr::new("pt-BR");
        let one = SyncReport {
            added: 1,
            updated: 1,
            unchanged: 1,
            failed: 1,
            ids: Vec::new(),
            replaced: Vec::new(),
            kept: Vec::new(),
        };
        assert_eq!(
            counts(&tr, &one),
            "1 nova, 1 atualizada, 1 já estava em dia, 1 não deu."
        );
        let kept = SyncReport {
            kept: vec!["Grande é o Senhor".to_owned(), "Bondade".to_owned()],
            ..one
        };
        assert!(
            counts(&tr, &kept).contains("2 letras mudaram nos dois lados"),
            "{}",
            counts(&tr, &kept)
        );
        assert!(counts(&tr, &kept).contains("Grande é o Senhor"));
        assert!(counts(&tr, &kept).contains("Bondade"));
        let used = Used {
            items: 1,
            lyrics: 1,
            media: 1,
            failed: 2,
            kept: Vec::new(),
        };
        assert_eq!(
            used_text(&tr, &used),
            "Pronto: 1 música no roteiro do culto, 1 letra e 1 arquivo de mídia na Biblioteca. 2 não vieram."
        );
        let en = Tr::new("en");
        assert_eq!(
            used_text(&en, &Used { failed: 0, ..used }),
            "Done: 1 song on the service's run order, 1 lyric and 1 media file in the library."
        );
    }

    #[test]
    fn the_bar_moves_forward_through_the_steps() {
        assert!(Step::Lyrics.done() < Step::Media(1, 3).done());
        assert!(Step::Media(1, 3).done() < Step::Media(3, 3).done());
        assert!(Step::Media(3, 3).done() < Step::Plan.done());
    }

    /// A fake Emet on this machine: the services it is told to send, no media. `refuse` answers
    /// 500 to everything.
    struct Fake {
        address: String,
        services: Arc<Mutex<String>>,
        refuse: Arc<std::sync::atomic::AtomicBool>,
        server: Arc<tiny_http::Server>,
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.server.unblock();
        }
    }

    impl Fake {
        fn new() -> Self {
            let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("port"));
            let address = format!("http://{}", server.server_addr());
            let services = Arc::new(Mutex::new("[]".to_owned()));
            let refuse = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let (on, rows, no) = (server.clone(), services.clone(), refuse.clone());
            std::thread::spawn(move || {
                for request in on.incoming_requests() {
                    let status = if no.load(std::sync::atomic::Ordering::SeqCst) {
                        500
                    } else {
                        200
                    };
                    let body = if request.url().starts_with("/api/patmos/services?") {
                        rows.lock().expect("rows").clone()
                    } else {
                        "[]".to_owned()
                    };
                    let response = tiny_http::Response::from_string(body).with_status_code(status);
                    let _ = request.respond(response);
                }
            });
            Self {
                address,
                services,
                refuse,
                server,
            }
        }

        /// One service, "Domingo", far ahead, with these songs.
        fn send(&self, songs: &[(&str, &str, u32)]) {
            let songs: Vec<String> = songs
                .iter()
                .map(|(title, text, day)| {
                    format!(
                        r#"{{"title":"{title}","lyrics":"{text}","updated_at":"2026-12-{day:02}T12:00:00Z"}}"#
                    )
                })
                .collect();
            *self.services.lock().expect("rows") = format!(
                r#"[{{"id":"svc-1","name":"Domingo","starts_at":"2099-01-04T13:00:00Z","songs":[{}]}}]"#,
                songs.join(",")
            );
        }
    }

    /// Frames of the worker until nothing runs.
    fn settle(app: &mut PatmosApp, ctx: &egui::Context) {
        for _ in 0..500 {
            app.pump_emet(ctx);
            if !app.emet.busy() && !app.emet.want_list {
                // A list asked for sets no status; wait for its message.
                std::thread::sleep(std::time::Duration::from_millis(100));
                app.pump_emet(ctx);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the worker did not finish");
    }

    fn connected_to(app: &mut PatmosApp, fake: &Fake) {
        app.emet.base_url = fake.address.clone();
        app.emet.key = "segredo".to_owned();
        app.finish_connect(Ok(Whoami {
            church_id: "igreja-1".to_owned(),
            church_name: "Igreja Central".to_owned(),
        }));
    }

    fn open_roteiros(app: &mut PatmosApp, ctx: &egui::Context) {
        app.floating.open_topic(Topic::Event(EventTab::New));
        settle(app, ctx);
    }

    fn press(app: &mut PatmosApp, ctx: &egui::Context, intent: view::EmetIntent) {
        app.emet_setup_intent(intent, ctx);
        settle(app, ctx);
    }

    #[test]
    fn roteiros_makes_a_run_order_from_a_service_and_updates_it_keeping_what_changed_here() {
        let fake = Fake::new();
        let mut app = app();
        let ctx = egui::Context::default();
        assert!(app.emet_row().is_none(), "not connected: no row");

        fake.send(&[("Primeira", "um", 1), ("Segunda", "dois", 1)]);
        connected_to(&mut app, &fake);
        open_roteiros(&mut app, &ctx);
        let row = app.emet_row().expect("row");
        assert_eq!(row.cards.len(), 1);
        assert!(!row.cards[0].brought && row.offline.is_none() && row.chosen.is_none());

        press(&mut app, &ctx, view::EmetIntent::Pick(0));
        let shown = app.emet_fields().expect("the service's own day and name");
        assert_eq!(shown.2, "Domingo");
        press(&mut app, &ctx, view::EmetIntent::Create);
        assert_eq!(app.event.name, "Domingo");
        assert_eq!(song_titles(&app), ["Primeira", "Segunda"]);
        assert!(app.floating.topic().is_none(), "the page closes on it");
        assert!(app.notice.is_some());

        // The operator takes "Primeira" out, adds a song and puts it first.
        let first = app.items[0].id();
        lock_library(&app.library)
            .remove_item(first)
            .expect("remove");
        let own = lock_library(&app.library)
            .add_song(&crate::operator::sample_song())
            .expect("song");
        let added = lock_library(&app.library)
            .add_item(app.event.id, own)
            .expect("item");
        lock_library(&app.library)
            .move_item(added, 0)
            .expect("move");
        app.reload_items().expect("items");
        app.reload_summaries().expect("songs");
        let before = song_titles(&app);

        // Another run order is made, then the card is chosen again.
        app.notice.clear();
        fake.send(&[("Segunda", "dois novo", 10), ("Terceira", "três", 10)]);
        open_roteiros(&mut app, &ctx);
        let row = app.emet_row().expect("row");
        assert!(row.cards[0].brought);
        press(&mut app, &ctx, view::EmetIntent::Pick(0));
        press(&mut app, &ctx, view::EmetIntent::Update);
        assert_eq!(song_titles(&app), before, "nothing changes before the yes");
        let plan = app.emet_row().expect("row").plan.expect("what will change");
        assert_eq!(
            plan,
            [
                "Entram no roteiro: Terceira",
                "A letra muda: Segunda",
                "Saíram do culto no Emet (continuam no roteiro): Primeira",
                "O culto não tem arquivos de mídia.",
            ]
        );
        press(&mut app, &ctx, view::EmetIntent::Apply);
        let mut after = before.clone();
        after.push("Terceira".to_owned());
        assert_eq!(song_titles(&app), after, "order and items are kept");
        assert_eq!(runs_named(&app, "Domingo").len(), 1);

        // What the operator took out stays out, and a removal is told only once.
        fake.send(&[("Segunda", "dois novo", 10), ("Terceira", "três", 10)]);
        open_roteiros(&mut app, &ctx);
        press(&mut app, &ctx, view::EmetIntent::Pick(0));
        press(&mut app, &ctx, view::EmetIntent::Update);
        let plan = app.emet_row().expect("row").plan.expect("plan");
        assert_eq!(plan[0], "Nenhuma música nova nem letra mudada.");
        assert_eq!(plan.len(), 2);
    }

    #[test]
    fn offline_shows_the_last_list_with_the_reason_even_after_a_restart() {
        let fake = Fake::new();
        let mut app = app();
        let ctx = egui::Context::default();
        fake.send(&[("Primeira", "um", 1)]);
        connected_to(&mut app, &fake);
        open_roteiros(&mut app, &ctx);
        app.floating.close_topic();
        settle(&mut app, &ctx);

        fake.refuse.store(true, std::sync::atomic::Ordering::SeqCst);
        app.emet = Emet::load(&mut lock_library(&app.library));
        assert_eq!(
            app.emet.services.len(),
            1,
            "the list is kept in the library"
        );
        open_roteiros(&mut app, &ctx);
        let row = app.emet_row().expect("row");
        assert_eq!(row.cards.len(), 1);
        assert_eq!(
            row.offline.as_deref(),
            Some("Sem conexão com o Emet. Esta é a última lista.")
        );

        fake.refuse
            .store(false, std::sync::atomic::Ordering::SeqCst);
        press(&mut app, &ctx, view::EmetIntent::Retry);
        assert!(app.emet_row().expect("row").offline.is_none());
        app.emet.store.write("").expect("clean up");
    }

    #[test]
    fn a_service_lands_before_a_closing_fixed_section_and_an_update_leaves_it_alone() {
        let mut app = app();
        let ctx = egui::Context::default();
        let other = {
            let mut library = lock_library(&app.library);
            let today = chrono::Local::now().date_naive();
            let other = library
                .create_event(&crate::session::iso_date(today), "Outro")
                .expect("event");
            library.add_section(other, "Louvor", None).expect("first");
            let section = library
                .add_section(other, "Encerramento", None)
                .expect("section");
            let song = library
                .add_song(&crate::operator::sample_song())
                .expect("song");
            library.add_item(other, song).expect("item");
            library
                .fix_section(other, section, &crate::session::iso_date(today))
                .expect("fixed");
            other
        };
        app.reload_summaries().expect("songs");
        let fixed_title = crate::operator::sample_song().title;
        let service_of = |songs| {
            let mut service = service(songs);
            service.starts_at = "2099-01-04T13:00:00Z".to_owned();
            vec![service]
        };
        let first = applied(&app, service_of(vec![lyric("Primeira", "um")]));
        app.finish_use(&ctx, "domingo", first);
        assert_eq!(song_titles(&app), ["Primeira", fixed_title.as_str()]);
        let second = applied(
            &app,
            service_of(vec![lyric("Primeira", "um"), lyric("Segunda", "dois")]),
        );
        app.finish_use(&ctx, "domingo", second);
        assert_eq!(
            song_titles(&app),
            ["Primeira", "Segunda", fixed_title.as_str()]
        );
        assert_eq!(
            run_songs(&app, other).len(),
            1,
            "the fixed one is as it was"
        );
        assert!(app.items.iter().any(
            |item| matches!(item, patmos_library::RunItem::Section(s) if s.name == "Encerramento")
        ));
    }
}
