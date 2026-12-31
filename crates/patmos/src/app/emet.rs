//! Configurações → Emet. Patmos reads the coming services, lyrics and media. Nothing is sent
//! back.
//!
//! Connecting asks Emet which church the key reaches (`GET /api/patmos/whoami`); only a key
//! Emet accepts is stored. A worker thread downloads and also writes into the library, locking
//! it for one song or one file at a time, so the window and the projector keep drawing during
//! a long download. The frame only takes the result and refreshes what it shows.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Datelike, TimeZone, Timelike};
use eframe::egui;
use patmos_library::{Library, LibraryError, SongId};

use crate::emet::{
    Client, Downloaded, Error, MediaReport, MediaStore, Service, SyncReport, TokenStore, Whoami,
    ids_to_append, sync_lyrics,
};
use crate::i18n::Tr;

use super::view::{self, Topic};
use super::{PatmosApp, library_notice, lock_library};

const KEY_BASE: &str = "emet_base_url";
/// Where versions before the token store kept the token. Read once, to move it, then blanked.
const KEY_TOKEN: &str = "emet_token";
const KEY_CHURCH: &str = "emet_church_id";
const KEY_CHURCH_NAME: &str = "emet_church_name";
/// When "Usar este culto" or "Só as letras" last finished, RFC 3339.
const KEY_LAST: &str = "emet_last_run";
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
    chosen: Option<usize>,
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
            services: Vec::new(),
            chosen: None,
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
        matches!(self.status, Status::Connecting | Status::Working(_))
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

/// The run order's date and time for a service, in `zone`. `None` when Emet's start is not a
/// date.
fn run_day_in<Tz: TimeZone>(starts_at: &str, zone: &Tz) -> Option<(String, String)> {
    let at = DateTime::parse_from_rfc3339(starts_at.trim())
        .ok()?
        .with_timezone(zone);
    Some((crate::session::iso_date(at.date_naive()), clock(&at)))
}

/// The run order of `service`: the one with its name and date, or a new one. Two services of one
/// day can share a name, so a different time is another run order.
fn run_of_service(
    library: &mut patmos_library::Library,
    service: &Service,
) -> Result<patmos_library::EventId, LibraryError> {
    let (date, time) = run_day_in(&service.starts_at, &chrono::Local).unwrap_or_else(|| {
        let today = chrono::Local::now().date_naive();
        (crate::session::iso_date(today), String::new())
    });
    let name = service.name.trim();
    let found = library.events()?.into_iter().find(|event| {
        event.date == date
            && event.name.trim().to_lowercase() == name.to_lowercase()
            && (event.time.is_empty() || time.is_empty() || event.time == time)
    });
    if let Some(event) = found {
        return Ok(event.id);
    }
    let made = library.create_event(&date, name)?;
    library.set_event_time(made, &time)?;
    Ok(made)
}

/// The index of the first service that has not started by `now`.
fn next_index(services: &[Service], now: DateTime<chrono::Utc>) -> Option<usize> {
    services.iter().position(|service| {
        DateTime::parse_from_rfc3339(service.starts_at.trim()).is_ok_and(|at| at >= now)
    })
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
        let en = self.tr.lang() == "en";
        let next = next_index(&emet.services, chrono::Utc::now());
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
        let services = emet
            .services
            .iter()
            .enumerate()
            .map(|(index, service)| view::EmetService {
                name: service.name.clone(),
                when: when_label_in(&service.starts_at, &chrono::Local, en),
                next: next == Some(index),
            })
            .collect();
        view::EmetIn {
            connection,
            services,
            chosen: emet.chosen,
            status: self.emet_line(),
            compare: self
                .emet_to_compare()
                .into_iter()
                .map(|(_, name)| name)
                .collect(),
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
        let open = self.floating.topic() == Some(Topic::Emet);
        if open && !self.emet.was_open {
            self.emet.want_list = true;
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
                    self.keep_services(services, None);
                }
                Msg::Services(Err(error)) => self.emet.status = Status::Failed(error),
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
            Intent::EmetCompare(index) => {
                if let Some((song, _)) = self.emet_to_compare().get(*index).cloned() {
                    self.open_compare(song);
                }
            }
            Intent::EmetConnect => {
                if !self.emet.base_url.trim().is_empty() && !self.emet.key.trim().is_empty() {
                    self.emet.start(ctx, &self.library, Job::Connect);
                }
            }
            Intent::EmetDisconnect => self.disconnect(),
            Intent::EmetPick(index) => {
                if !self.emet.busy() && *index < self.emet.services.len() {
                    self.emet.chosen = Some(*index);
                }
            }
            Intent::EmetLyricsOnly => {
                if self.emet.connected() {
                    self.emet.start(ctx, &self.library, Job::LyricsOnly);
                }
            }
            Intent::EmetUse => {
                if let Some(id) = self.chosen_service() {
                    self.emet.start(ctx, &self.library, Job::Use(id));
                }
            }
            _ => return false,
        }
        true
    }

    fn chosen_service(&self) -> Option<String> {
        let index = self.emet.chosen?;
        self.emet
            .services
            .get(index)
            .map(|service| service.id.clone())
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
        self.emet.services.clear();
        self.emet.chosen = None;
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
        self.keep_services(services, Some(id));
        let Some((report, media)) = found else {
            self.emet.status = Status::Gone;
            return;
        };
        self.songs_changed(ctx, Some(&report.replaced));
        let items = match service {
            Some(service) => self.fill_run_of(ctx, &service, &unique_ids(&report.ids)),
            None => 0,
        };
        self.ran_now();
        self.emet.status = Status::Used(Used {
            items,
            lyrics: report.added + report.updated + report.unchanged,
            media: media.added + media.unchanged,
            failed: report.failed + media.failed,
            kept: report.kept,
        });
    }

    /// Puts what is missing of `songs` into the service's run order, and opens it when nothing is
    /// on air. Returns how many of `songs` that run order has. The open run order is left as it
    /// is, unless it is the service's.
    fn fill_run_of(&mut self, ctx: &egui::Context, service: &Service, songs: &[SongId]) -> usize {
        let run = {
            let mut library = lock_library(&self.library);
            run_of_service(&mut library, service)
                .and_then(|run| library.run_order(run).map(|items| (run, items)))
        };
        let (run, items) = match run {
            Ok(run) => run,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                return 0;
            }
        };
        let present: Vec<SongId> = items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        let missing = ids_to_append(&present, songs);
        let open = run == self.event.id;
        if open && !missing.is_empty() {
            self.remember_run();
        }
        let mut added = 0;
        let mut refused = None;
        // With only fixed sections there, the songs get a section of the run order's own.
        if !missing.is_empty() && super::run_fixed::only_fixed(&items) {
            let name = super::run_column::default_section_title(&self.tr, &items);
            if let Err(err) = lock_library(&self.library).add_section(run, &name, None) {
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
        songs.len() - missing.len() + added
    }

    /// Takes Emet's list. The chosen service stays chosen while it is in the list; with none
    /// chosen, the next service is.
    fn keep_services(&mut self, services: Vec<Service>, prefer: Option<&str>) {
        let previous = prefer.map(str::to_owned).or_else(|| self.chosen_service());
        self.emet.services = services;
        self.emet.chosen = previous
            .and_then(|id| {
                self.emet
                    .services
                    .iter()
                    .position(|service| service.id == id)
            })
            .or_else(|| {
                next_index(&self.emet.services, chrono::Utc::now()).or((!self
                    .emet
                    .services
                    .is_empty())
                .then_some(0))
            });
        if prefer.is_none() {
            self.emet.status = Status::Idle;
        }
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
        night.starts_at = "2026-12-20T15:00:00Z".to_owned();
        app.finish_use(&ctx, "domingo", applied(&app, vec![night]));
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
    fn the_next_service_is_the_first_that_has_not_started() {
        let mut past = service(Vec::new());
        past.starts_at = "2026-12-13T13:00:00Z".to_owned();
        let coming = service(Vec::new());
        let now = DateTime::parse_from_rfc3339("2026-12-18T12:00:00Z")
            .expect("now")
            .to_utc();
        assert_eq!(next_index(&[past, coming], now), Some(1));
        assert_eq!(next_index(&[], now), None);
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
    fn the_next_service_is_chosen_when_the_list_arrives_and_a_choice_is_kept() {
        let mut app = app();
        let mut past = service(Vec::new());
        past.id = "passado".to_owned();
        past.starts_at = "2020-01-05T13:00:00Z".to_owned();
        let mut coming = service(Vec::new());
        coming.starts_at = "2099-01-04T13:00:00Z".to_owned();
        let mut later = service(Vec::new());
        later.id = "depois".to_owned();
        later.starts_at = "2099-01-11T13:00:00Z".to_owned();
        app.keep_services(vec![past.clone(), coming.clone(), later.clone()], None);
        assert_eq!(app.emet.chosen, Some(1));
        let page = app.emet_page();
        assert!(page.services[1].next && !page.services[0].next);

        app.emet.chosen = Some(2);
        app.keep_services(vec![later, past, coming], None);
        assert_eq!(app.emet.chosen, Some(0), "the chosen service stays chosen");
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
}
