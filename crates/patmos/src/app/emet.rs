//! Configurações → Emet. Patmos reads nearby services and lyrics. Nothing is sent back.
//!
//! A worker thread downloads and also writes into the library, locking it for one song or
//! one file at a time, so the window and the projector keep drawing during a long download.
//! The frame only takes the result and refreshes what it shows.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, TimeZone};
use eframe::egui;
use patmos_library::{Library, LibraryError, SongId};

use crate::emet::{
    Client, Downloaded, Error, MediaReport, MediaStore, Service, SyncReport, TokenStore,
    ids_to_append, sync_lyrics,
};

use super::view::{self, Topic};
use super::{PatmosApp, library_notice, lock_library};

const KEY_BASE: &str = "emet_base_url";
/// Where versions before the token store kept the token. Read once, to move it, then blanked.
const KEY_TOKEN: &str = "emet_token";
const KEY_CHURCH: &str = "emet_church_id";
const DAYS: u32 = 14;

enum Status {
    Idle,
    Working,
    Lyrics(SyncReport),
    Plan {
        report: SyncReport,
        appended: usize,
        already: usize,
    },
    Media(MediaReport),
    /// The chosen service has no screen file.
    MediaNone,
    Failed(Error),
    /// The service that was chosen is not in the list Emet just sent.
    Gone,
    Empty,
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
    Lyrics,
    Services,
    Apply(String),
    Media(String),
}

/// What the chosen service's songs did. `None` when the service is gone from the list.
struct Applied {
    services: Vec<Service>,
    report: Option<SyncReport>,
}

enum Msg {
    Lyrics(Result<SyncReport, Failure>),
    Services(Result<Vec<Service>, Error>),
    Apply {
        id: String,
        result: Result<Applied, Failure>,
    },
    /// `None` when the service has no screen file.
    Media(Result<Option<MediaReport>, Failure>),
}

pub(in crate::app) struct Emet {
    base_url: String,
    token: String,
    church_id: String,
    /// The token lives here, never in the library database.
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
            token: load_token(library, &store),
            church_id: stored(library, KEY_CHURCH),
            store,
            services: Vec::new(),
            chosen: None,
            status: Status::Idle,
            inbox: None,
            was_open: false,
            want_list: false,
        }
    }

    fn busy(&self) -> bool {
        matches!(self.status, Status::Working)
    }

    fn start(
        &mut self,
        ctx: &egui::Context,
        library: &Arc<Mutex<Library>>,
        job: Job,
        complain: bool,
    ) {
        if self.busy() {
            return;
        }
        let client = match Client::new(&self.base_url, &self.token, &self.church_id) {
            Ok(client) => client,
            Err(error) => {
                if complain {
                    self.status = Status::Failed(error);
                }
                return;
            }
        };
        self.status = Status::Working;
        let (sender, inbox) = mpsc::channel();
        self.inbox = Some(inbox);
        let ctx = ctx.clone();
        let library = Arc::clone(library);
        std::thread::spawn(move || {
            let message = match job {
                Job::Lyrics => Msg::Lyrics(lyrics_job(&client, &library)),
                Job::Services => Msg::Services(client.services(DAYS)),
                Job::Apply(id) => {
                    let result = apply_job(&client, &library, &id);
                    Msg::Apply { id, result }
                }
                Job::Media(id) => Msg::Media(media_job(&client, &library, &id)),
            };
            let _ = sender.send(message);
            ctx.request_repaint();
        });
    }
}

fn lyrics_job(client: &Client, library: &Mutex<Library>) -> Result<SyncReport, Failure> {
    let lyrics = client.lyrics()?;
    Ok(sync_lyrics(library, &lyrics)?)
}

fn apply_job(client: &Client, library: &Mutex<Library>, id: &str) -> Result<Applied, Failure> {
    let services = client.services(DAYS)?;
    let report = match services.iter().find(|service| service.id == id) {
        Some(service) => Some(sync_lyrics(library, &service.songs)?),
        None => None,
    };
    Ok(Applied { services, report })
}

/// Downloads and stores one file at a time. A refused token stops the batch, because every
/// file after it would be refused too; any other failed file is counted and skipped.
fn media_job(
    client: &Client,
    library: &Mutex<Library>,
    event_id: &str,
) -> Result<Option<MediaReport>, Failure> {
    let rows = client.media(event_id)?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut store = MediaStore::new(library)?;
    for row in &rows {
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
    Ok(Some(store.report))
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

/// A service's start in this computer's time zone. Emet sends UTC.
fn when_label(starts_at: &str) -> String {
    when_label_in(starts_at, &chrono::Local)
}

fn when_label_in<Tz: TimeZone>(starts_at: &str, zone: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let text = starts_at.trim();
    match DateTime::parse_from_rfc3339(text) {
        Ok(at) => at.with_timezone(zone).format("%Y-%m-%d %H:%M").to_string(),
        Err(_) => text.to_owned(),
    }
}

impl PatmosApp {
    pub(super) fn emet_page(&self) -> view::EmetIn {
        let services = self
            .emet
            .services
            .iter()
            .map(|service| format!("{} · {}", service.name, when_label(&service.starts_at)))
            .collect();
        view::EmetIn {
            base_url: self.emet.base_url.clone(),
            token: self.emet.token.clone(),
            church_id: self.emet.church_id.clone(),
            services,
            chosen: self.emet.chosen,
            busy: self.emet.busy(),
            status: self.emet_status(),
        }
    }

    fn emet_status(&self) -> String {
        let tr = &self.tr;
        match &self.emet.status {
            Status::Idle => String::new(),
            Status::Working => tr.t("emet-working"),
            Status::Empty => tr.t("emet-empty"),
            Status::Gone => tr.t("emet-gone"),
            Status::Failed(error) => tr.t(match error {
                Error::Missing => "emet-missing",
                Error::Unauthorized => "emet-unauthorized",
                Error::Network => "emet-network",
                Error::Malformed => "emet-malformed",
                Error::TooLarge => "emet-too-large",
                Error::Insecure => "emet-insecure",
            }),
            Status::Lyrics(report) => counts(tr, "emet-lyrics-done", report, None),
            Status::Plan {
                report,
                appended,
                already,
            } => counts(tr, "emet-plan-done", report, Some((*appended, *already))),
            Status::Media(report) => tr.t_numbers(
                "emet-media-done",
                &[
                    ("added", report.added),
                    ("unchanged", report.unchanged),
                    ("failed", report.failed),
                ],
            ),
            Status::MediaNone => tr.t("emet-media-none"),
        }
    }

    /// Asks for the nearby services when the page opens or the connection is saved,
    /// and takes in what the worker sent.
    pub(super) fn pump_emet(&mut self, ctx: &egui::Context) {
        let open = self.floating.topic() == Some(Topic::Emet);
        if open && !self.emet.was_open {
            self.emet.want_list = true;
        }
        self.emet.was_open = open;
        if open && self.emet.want_list && !self.emet.busy() {
            self.emet.want_list = false;
            self.emet.start(ctx, &self.library, Job::Services, false);
        }
        let messages: Vec<Msg> = {
            let Some(inbox) = &self.emet.inbox else {
                return;
            };
            inbox.try_iter().collect()
        };
        for message in messages {
            self.emet.status = Status::Idle;
            match message {
                Msg::Lyrics(result) => self.finish_lyrics(ctx, result),
                Msg::Services(Ok(services)) => self.keep_services(services, None),
                Msg::Services(Err(error)) => self.emet.status = Status::Failed(error),
                Msg::Apply { id, result } => self.finish_apply(ctx, &id, result),
                Msg::Media(result) => self.finish_media(result),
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
            Intent::EmetToken(text) => self.emet.token = text.clone(),
            Intent::EmetChurch(text) => self.emet.church_id = text.clone(),
            Intent::EmetCommit => {
                self.save_connection();
                self.emet.want_list = true;
            }
            Intent::EmetPick(index) => self.emet.chosen = Some(*index),
            Intent::EmetDownload => self.emet.start(ctx, &self.library, Job::Lyrics, true),
            Intent::EmetApply => {
                if let Some(id) = self.chosen_service() {
                    self.emet.start(ctx, &self.library, Job::Apply(id), true);
                }
            }
            Intent::EmetMedia => {
                if let Some(id) = self.chosen_service() {
                    self.emet.start(ctx, &self.library, Job::Media(id), true);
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

    fn save_connection(&mut self) {
        if let Err(err) = self.emet.store.write(&self.emet.token) {
            self.notice = Some(library_notice(&self.tr, &LibraryError::Io(err)));
            return;
        }
        let base = self.emet.base_url.clone();
        let church = self.emet.church_id.clone();
        let mut library = lock_library(&self.library);
        for (key, value) in [(KEY_BASE, base.as_str()), (KEY_CHURCH, church.as_str())] {
            if let Err(err) = library.set_setting(key, value) {
                drop(library);
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        }
    }

    /// Shows what a stopped job left: Emet's refusal on the page, a library error as a notice.
    fn fail(&mut self, failure: Failure) {
        match failure {
            Failure::Emet(error) => self.emet.status = Status::Failed(error),
            Failure::Library(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    fn finish_lyrics(&mut self, ctx: &egui::Context, result: Result<SyncReport, Failure>) {
        // Even a stopped batch may have stored some songs.
        self.songs_changed(
            ctx,
            result.as_ref().map(|report| report.ids.as_slice()).ok(),
        );
        match result {
            Ok(report) => self.emet.status = Status::Lyrics(report),
            Err(failure) => self.fail(failure),
        }
    }

    fn finish_apply(&mut self, ctx: &egui::Context, id: &str, result: Result<Applied, Failure>) {
        let Applied { services, report } = match result {
            Ok(applied) => applied,
            Err(failure) => {
                self.songs_changed(ctx, None);
                self.fail(failure);
                return;
            }
        };
        self.keep_services(services, Some(id));
        let Some(report) = report else {
            self.emet.status = Status::Gone;
            return;
        };
        self.songs_changed(ctx, Some(&report.ids));
        let present: Vec<SongId> = self
            .items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        let incoming = unique_ids(&report.ids);
        let missing = ids_to_append(&present, &incoming);
        let already = incoming.len() - missing.len();
        let mut appended = 0;
        for id in missing {
            if self.append_song(id) {
                appended += 1;
            }
        }
        self.emet.status = Status::Plan {
            report,
            appended,
            already,
        };
    }

    fn keep_services(&mut self, services: Vec<Service>, prefer: Option<&str>) {
        let previous = prefer.map(str::to_owned).or_else(|| self.chosen_service());
        self.emet.services = services;
        self.emet.chosen = previous.and_then(|id| {
            self.emet
                .services
                .iter()
                .position(|service| service.id == id)
        });
        if prefer.is_none() {
            self.emet.status = if self.emet.services.is_empty() {
                Status::Empty
            } else {
                Status::Idle
            };
        }
    }

    /// The worker wrote songs. Reloads the list, and the song on screen when it was touched.
    /// `None` when it is not known which songs, so the one on screen reloads anyway.
    fn songs_changed(&mut self, ctx: &egui::Context, ids: Option<&[SongId]>) {
        if let Err(err) = self.reload_summaries() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.refresh_touched(ctx, ids);
    }

    /// The worker wrote screen files. Does not change the roteiro.
    fn finish_media(&mut self, result: Result<Option<MediaReport>, Failure>) {
        // A stopped batch may have stored some files before it stopped.
        if let Err(err) = self.refresh_media() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        match result {
            Ok(Some(report)) => self.emet.status = Status::Media(report),
            Ok(None) => self.emet.status = Status::MediaNone,
            Err(failure) => self.fail(failure),
        }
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
                Some(crate::session::Selection::Song(id)) => self.select_song(id),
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
        let song = self.items.iter().find_map(|item| {
            item.as_song()
                .filter(|row| row.id == live)
                .map(|row| row.song)
        });
        let Some(song) = song else {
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

fn counts(
    tr: &crate::i18n::Tr,
    id: &str,
    report: &SyncReport,
    plan: Option<(usize, usize)>,
) -> String {
    let mut args = vec![
        ("added", report.added),
        ("updated", report.updated),
        ("unchanged", report.unchanged),
        ("failed", report.failed),
    ];
    if let Some((appended, already)) = plan {
        args.push(("appended", appended));
        args.push(("already", already));
    }
    tr.t_numbers(id, &args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emet::Lyric;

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

    /// What the worker's apply job does once Emet has answered.
    fn applied(app: &PatmosApp, services: Vec<Service>) -> Result<Applied, Failure> {
        let report = match services.iter().find(|service| service.id == "domingo") {
            Some(service) => Some(sync_lyrics(&app.library, &service.songs)?),
            None => None,
        };
        Ok(Applied { services, report })
    }

    fn app() -> PatmosApp {
        super::super::tests::app_on(Library::open_in_memory().expect("library")).0
    }

    #[test]
    fn downloading_lyrics_does_not_touch_the_roteiro_and_a_service_appends_the_missing_ones() {
        let mut app = app();
        let lyrics = sync_lyrics(
            &app.library,
            &[lyric("Primeira", "um"), lyric("Segunda", "dois")],
        )
        .map_err(Failure::from);
        let ctx = egui::Context::default();
        app.finish_lyrics(&ctx, lyrics);
        assert!(song_titles(&app).is_empty());
        assert_eq!(app.summaries.len(), 2);

        let first = applied(
            &app,
            vec![service(vec![
                lyric("Primeira", "um"),
                lyric("Segunda", "dois"),
                lyric("Terceira", "três"),
            ])],
        );
        app.finish_apply(&ctx, "domingo", first);
        assert_eq!(song_titles(&app), vec!["Primeira", "Segunda", "Terceira"]);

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
        app.finish_apply(&ctx, "domingo", second);
        assert_eq!(
            song_titles(&app),
            vec!["Primeira", "Segunda", "Terceira", "Quarta"]
        );
        let first = app.items[0].as_song().expect("song").song;
        let text = lock_library(&app.library).get_song(first).expect("song");
        assert_eq!(text.sections[0].lines, vec!["um novo".to_owned()]);
    }

    #[test]
    fn a_service_that_left_the_list_is_gone_and_adds_nothing() {
        let mut app = app();
        let mut other = service(vec![lyric("Primeira", "um")]);
        other.id = "sabado".to_owned();
        let result = applied(&app, vec![other]);
        let ctx = egui::Context::default();
        app.finish_apply(&ctx, "domingo", result);
        assert!(matches!(app.emet.status, Status::Gone));
        assert!(song_titles(&app).is_empty());
    }

    #[test]
    fn downloading_media_stores_the_file_and_leaves_the_roteiro() {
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
        app.finish_media(Ok(Some(store.report)));
        assert!(song_titles(&app).is_empty());
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.media[0].name, "Dízimos.png");
        assert!(app.emet_status().contains('1'));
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
                    file_name: "final.png".to_owned(),
                    bytes: crate::emet::SAMPLE_PNG.to_vec(),
                },
            )
            .expect("stored");
        app.finish_media(Err(Failure::Emet(Error::Unauthorized)));
        assert_eq!(app.media.len(), 1);
        assert!(matches!(
            app.emet.status,
            Status::Failed(Error::Unauthorized)
        ));
    }

    #[test]
    fn a_service_time_is_shown_in_the_local_zone() {
        let brasilia = chrono::FixedOffset::west_opt(3 * 3600).expect("zone");
        assert_eq!(
            when_label_in("2026-12-20T13:00:00Z", &brasilia),
            "2026-12-20 10:00"
        );
        assert_eq!(
            when_label_in("2026-12-20T01:30:00Z", &brasilia),
            "2026-12-19 22:30"
        );
        assert_eq!(when_label_in(" amanhã ", &brasilia), "amanhã");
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
        app.finish_apply(&ctx, "domingo", repeated);
        assert_eq!(song_titles(&app), vec!["Primeira"]);
        let (appended, already, added, updated, unchanged, failed) = match &app.emet.status {
            Status::Plan {
                report,
                appended,
                already,
            } => (
                *appended,
                *already,
                report.added,
                report.updated,
                report.unchanged,
                report.failed,
            ),
            _ => panic!("{}", app.emet_status()),
        };
        assert_eq!(
            (
                appended,
                already,
                added,
                updated,
                unchanged,
                failed,
                app.emet_status()
            ),
            (
                1,
                0,
                1,
                0,
                1,
                0,
                "1 no roteiro, 0 já estavam nele. Letras: 1 nova, 0 atualizadas, 0 não deram."
                    .to_owned()
            )
        );

        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .expect("lock");
        let blocked = applied(&app, vec![service(vec![lyric("Segunda", "dois")])]);
        app.finish_apply(&ctx, "domingo", blocked);
        assert_eq!(song_titles(&app), vec!["Primeira"]);
        assert_eq!(
            app.emet_status(),
            "0 no roteiro, 0 já estavam nele. Letras: 1 nova, 0 atualizadas, 0 não deram."
        );
        assert!(app.notice.is_some());
    }

    #[test]
    fn a_replaced_lyric_rebuilds_the_live_song_and_drops_an_open_slide_edit() {
        let mut app = app();
        let ctx = egui::Context::default();
        let first = applied(&app, vec![service(vec![lyric("Primeira", "um")])]);
        app.finish_apply(&ctx, "domingo", first);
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
        app.finish_apply(&ctx, "domingo", applied(&app, vec![service(vec![newer])]));

        assert!(app.slide_edit.is_none());
        let live = app.live_song.as_ref().expect("live song");
        assert_eq!(live.sections[0].lines, vec!["um novo".to_owned()]);
        let shown = app.shown.as_ref().expect("editor");
        assert_eq!(shown.song.sections[0].lines, vec!["um novo".to_owned()]);
    }

    #[test]
    fn the_token_is_kept_in_memory_until_the_connection_is_saved() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.emet_intent(&ctx, &view::SettingsIntent::EmetToken("segredo".to_owned()));
        assert_eq!(app.emet.token, "segredo");
        assert!(
            lock_library(&app.library)
                .setting(KEY_TOKEN)
                .expect("setting")
                .unwrap_or_default()
                .is_empty()
        );
        app.emet_intent(&ctx, &view::SettingsIntent::EmetCommit);
        assert_eq!(app.emet.store.read().expect("store"), "segredo");
        assert!(
            lock_library(&app.library)
                .setting(KEY_TOKEN)
                .expect("setting")
                .unwrap_or_default()
                .is_empty()
        );
        let mut reopened = Emet::load(&mut lock_library(&app.library));
        assert_eq!(reopened.token, "segredo");

        app.emet_intent(&ctx, &view::SettingsIntent::EmetToken(String::new()));
        app.emet_intent(&ctx, &view::SettingsIntent::EmetCommit);
        assert_eq!(app.emet.store.read().expect("store"), "");
        reopened = Emet::load(&mut lock_library(&app.library));
        assert_eq!(reopened.token, "");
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
    fn one_song_uses_the_singular_and_two_use_the_plural() {
        let tr = crate::i18n::Tr::new("pt-BR");
        let one = SyncReport {
            added: 1,
            updated: 1,
            unchanged: 1,
            failed: 1,
            ids: Vec::new(),
        };
        assert_eq!(
            counts(&tr, "emet-lyrics-done", &one, None),
            "1 nova, 1 atualizada, 1 já estava em dia, 1 não deu."
        );
        let two = SyncReport { added: 2, ..one };
        assert!(counts(&tr, "emet-lyrics-done", &two, None).starts_with("2 novas"));
    }
}
