//! Configurações → Emet. Patmos reads nearby services and lyrics. Nothing is sent back.

use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use patmos_library::SongId;

use crate::emet::{
    Client, Downloaded, Error, Lyric, MediaFile, MediaReport, Service, ids_to_append, store_files,
    sync_lyrics,
};

use super::view::{self, Topic};
use super::{PatmosApp, library_notice, lock_library};

const KEY_BASE: &str = "emet_base_url";
const KEY_TOKEN: &str = "emet_token";
const KEY_CHURCH: &str = "emet_church_id";
const DAYS: u32 = 14;

enum Phase {
    Idle,
    Working,
}

enum Status {
    Idle,
    Working,
    Lyrics(crate::emet::SyncReport),
    Plan {
        report: crate::emet::SyncReport,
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

struct Fetched {
    files: Vec<Downloaded>,
    failed: usize,
}

enum Job {
    Lyrics,
    Services,
    Apply(String),
    Media(String),
}

enum Msg {
    Lyrics(Result<Vec<Lyric>, Error>),
    Services(Result<Vec<Service>, Error>),
    Apply {
        id: String,
        result: Result<Vec<Service>, Error>,
    },
    Media(Result<Fetched, Error>),
}

pub(in crate::app) struct Emet {
    base_url: String,
    token: String,
    church_id: String,
    services: Vec<Service>,
    chosen: Option<usize>,
    phase: Phase,
    status: Status,
    inbox: Option<Receiver<Msg>>,
    /// The page was open last frame, so opening it can ask for the list once.
    was_open: bool,
    want_list: bool,
}

impl Emet {
    pub(in crate::app) fn load(library: &patmos_library::Library) -> Self {
        Self {
            base_url: stored(library, KEY_BASE),
            token: stored(library, KEY_TOKEN),
            church_id: stored(library, KEY_CHURCH),
            services: Vec::new(),
            chosen: None,
            phase: Phase::Idle,
            status: Status::Idle,
            inbox: None,
            was_open: false,
            want_list: false,
        }
    }

    fn busy(&self) -> bool {
        matches!(self.phase, Phase::Working)
    }

    fn start(&mut self, ctx: &egui::Context, job: Job, complain: bool) {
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
        self.phase = Phase::Working;
        self.status = Status::Working;
        let (sender, inbox) = mpsc::channel();
        self.inbox = Some(inbox);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let message = match job {
                Job::Lyrics => Msg::Lyrics(client.lyrics()),
                Job::Services => Msg::Services(client.services(DAYS)),
                Job::Apply(id) => Msg::Apply {
                    id,
                    result: client.services(DAYS),
                },
                Job::Media(id) => Msg::Media(
                    client
                        .media(&id)
                        .map(|rows| fetch_files(&client, &id, &rows)),
                ),
            };
            let _ = sender.send(message);
            ctx.request_repaint();
        });
    }
}

fn fetch_files(client: &Client, event_id: &str, rows: &[MediaFile]) -> Fetched {
    let mut files = Vec::new();
    let mut failed = 0;
    for row in rows {
        match client.media_file(event_id, &row.variant_id) {
            Ok(bytes) => files.push(Downloaded {
                name: row.name.clone(),
                file_name: row.file_name.clone(),
                bytes,
            }),
            Err(_) => failed += 1,
        }
    }
    Fetched { files, failed }
}

fn stored(library: &patmos_library::Library, key: &str) -> String {
    match library.setting(key) {
        Ok(value) => value.unwrap_or_default(),
        Err(err) => {
            log::warn!("{key}: {err}");
            String::new()
        }
    }
}

fn when_label(starts_at: &str) -> String {
    let text = starts_at.trim();
    if text.len() >= 16 && text.as_bytes().get(10) == Some(&b'T') {
        format!("{} {}", &text[..10], &text[11..16])
    } else {
        text.to_owned()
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
            }),
            Status::Lyrics(report) => counts(tr, "emet-lyrics-done", report, None),
            Status::Plan {
                report,
                appended,
                already,
            } => counts(tr, "emet-plan-done", report, Some((*appended, *already))),
            Status::Media(report) => tr.t_args(
                "emet-media-done",
                &[
                    ("added", report.added.to_string()),
                    ("unchanged", report.unchanged.to_string()),
                    ("failed", report.failed.to_string()),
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
            self.emet.start(ctx, Job::Services, false);
        }
        let messages: Vec<Msg> = {
            let Some(inbox) = &self.emet.inbox else {
                return;
            };
            inbox.try_iter().collect()
        };
        for message in messages {
            self.emet.phase = Phase::Idle;
            match message {
                Msg::Lyrics(Ok(lyrics)) => self.finish_lyrics(&lyrics),
                Msg::Lyrics(Err(error)) => self.emet.status = Status::Failed(error),
                Msg::Services(Ok(services)) => self.keep_services(services, None),
                Msg::Services(Err(error)) => self.emet.status = Status::Failed(error),
                Msg::Apply { id, result } => match result {
                    Ok(services) => self.finish_apply(id, services),
                    Err(error) => self.emet.status = Status::Failed(error),
                },
                Msg::Media(Ok(fetched)) => self.finish_media(fetched),
                Msg::Media(Err(error)) => self.emet.status = Status::Failed(error),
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
            Intent::EmetDownload => self.emet.start(ctx, Job::Lyrics, true),
            Intent::EmetApply => {
                let Some(index) = self.emet.chosen else {
                    return true;
                };
                let Some(service) = self.emet.services.get(index) else {
                    return true;
                };
                let id = service.id.clone();
                self.emet.start(ctx, Job::Apply(id), true);
            }
            Intent::EmetMedia => {
                let Some(index) = self.emet.chosen else {
                    return true;
                };
                let Some(service) = self.emet.services.get(index) else {
                    return true;
                };
                let id = service.id.clone();
                self.emet.start(ctx, Job::Media(id), true);
            }
            _ => return false,
        }
        if matches!(
            intent,
            Intent::EmetBase(_) | Intent::EmetToken(_) | Intent::EmetChurch(_)
        ) {
            self.save_connection();
        }
        true
    }

    fn save_connection(&mut self) {
        let base = self.emet.base_url.clone();
        let token = self.emet.token.clone();
        let church = self.emet.church_id.clone();
        let mut library = lock_library(&self.library);
        for (key, value) in [
            (KEY_BASE, base.as_str()),
            (KEY_TOKEN, token.as_str()),
            (KEY_CHURCH, church.as_str()),
        ] {
            if let Err(err) = library.set_setting(key, value) {
                drop(library);
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        }
    }

    fn finish_lyrics(&mut self, lyrics: &[Lyric]) {
        match self.store_lyrics(lyrics) {
            Ok(report) => self.emet.status = Status::Lyrics(report),
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    fn finish_apply(&mut self, id: String, services: Vec<Service>) {
        let songs = services
            .iter()
            .find(|service| service.id == id)
            .map(|service| service.songs.clone());
        self.keep_services(services, Some(&id));
        let Some(songs) = songs else {
            self.emet.status = Status::Gone;
            return;
        };
        let report = match self.store_lyrics(&songs) {
            Ok(report) => report,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        };
        let present: Vec<SongId> = self
            .items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        let missing = ids_to_append(&present, &report.ids);
        let appended = missing.len();
        let already = report.ids.len().saturating_sub(appended);
        for id in missing {
            self.append_song(id);
        }
        self.emet.status = Status::Plan {
            report,
            appended,
            already,
        };
    }

    fn keep_services(&mut self, services: Vec<Service>, prefer: Option<&str>) {
        let previous = prefer.map(str::to_owned).or_else(|| {
            self.emet.chosen.and_then(|index| {
                self.emet
                    .services
                    .get(index)
                    .map(|service| service.id.clone())
            })
        });
        self.emet.services = services;
        self.emet.chosen = previous.and_then(|id| {
            self.emet
                .services
                .iter()
                .position(|service| service.id == id)
        });
        if !matches!(self.emet.status, Status::Plan { .. } | Status::Gone) {
            self.emet.status = if self.emet.services.is_empty() {
                Status::Empty
            } else {
                Status::Idle
            };
        }
    }

    /// Writes lyrics into the library and reloads a song that is on screen.
    /// Does not change the roteiro.
    fn store_lyrics(
        &mut self,
        lyrics: &[Lyric],
    ) -> Result<crate::emet::SyncReport, patmos_library::LibraryError> {
        let report = {
            let mut library = lock_library(&self.library);
            sync_lyrics(&mut library, lyrics)?
        };
        if let Err(err) = self.reload_summaries() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.refresh_touched(&report.ids);
        Ok(report)
    }

    /// Writes the screen files into the media folder. Does not change the roteiro.
    fn finish_media(&mut self, fetched: Fetched) {
        if fetched.files.is_empty() && fetched.failed == 0 {
            self.emet.status = Status::MediaNone;
            return;
        }
        let stored = {
            let mut library = lock_library(&self.library);
            store_files(&mut library, &fetched.files)
        };
        let mut report = match stored {
            Ok(report) => report,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        };
        report.failed += fetched.failed;
        if let Err(err) = self.refresh_media() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.emet.status = Status::Media(report);
    }

    fn refresh_touched(&mut self, ids: &[SongId]) {
        let current = match self.selection {
            Some(crate::session::Selection::Song(id)) => Some(id),
            Some(crate::session::Selection::Item(item)) => self
                .items
                .iter()
                .find(|row| row.id() == item)
                .and_then(|row| row.as_song().map(|song| song.song)),
            None => None,
        };
        let Some(current) = current else {
            return;
        };
        if !ids.contains(&current) {
            return;
        }
        match self.selection {
            Some(crate::session::Selection::Song(id)) => self.select_song(id),
            Some(crate::session::Selection::Item(id)) => self.select_item(id),
            None => {}
        }
    }
}

fn counts(
    tr: &crate::i18n::Tr,
    id: &str,
    report: &crate::emet::SyncReport,
    plan: Option<(usize, usize)>,
) -> String {
    let mut args = vec![
        ("added", report.added.to_string()),
        ("updated", report.updated.to_string()),
        ("unchanged", report.unchanged.to_string()),
        ("failed", report.failed.to_string()),
    ];
    if let Some((appended, already)) = plan {
        args.push(("appended", appended.to_string()));
        args.push(("already", already.to_string()));
    }
    tr.t_args(id, &args)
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

    #[test]
    fn downloading_lyrics_does_not_touch_the_roteiro_and_a_service_appends_the_missing_ones() {
        let (mut app, _) = super::super::tests::app_on(
            patmos_library::Library::open_in_memory().expect("library"),
        );
        app.finish_lyrics(&[lyric("Primeira", "um"), lyric("Segunda", "dois")]);
        assert!(song_titles(&app).is_empty());

        app.finish_apply(
            "domingo".to_owned(),
            vec![Service {
                id: "domingo".to_owned(),
                name: "Domingo".to_owned(),
                starts_at: "2026-12-20T13:00:00Z".to_owned(),
                songs: vec![
                    lyric("Primeira", "um"),
                    lyric("Segunda", "dois"),
                    lyric("Terceira", "três"),
                ],
            }],
        );
        assert_eq!(song_titles(&app), vec!["Primeira", "Segunda", "Terceira"]);

        let newer = Lyric {
            updated_at: "2026-12-10T12:00:00Z".to_owned(),
            lyrics: "um novo".to_owned(),
            ..lyric("Primeira", "um")
        };
        app.finish_apply(
            "domingo".to_owned(),
            vec![Service {
                id: "domingo".to_owned(),
                name: "Domingo".to_owned(),
                starts_at: "2026-12-20T13:00:00Z".to_owned(),
                songs: vec![newer, lyric("Quarta", "quatro"), lyric("Segunda", "dois")],
            }],
        );
        assert_eq!(
            song_titles(&app),
            vec!["Primeira", "Segunda", "Terceira", "Quarta"]
        );
        let first = app.items[0].as_song().expect("song").song;
        let text = lock_library(&app.library).get_song(first).expect("song");
        assert_eq!(text.sections[0].lines, vec!["um novo".to_owned()]);
    }

    #[test]
    fn downloading_media_stores_the_file_and_leaves_the_roteiro() {
        let (mut app, _) = super::super::tests::app_on(
            patmos_library::Library::open_in_memory().expect("library"),
        );
        app.finish_lyrics(&[lyric("Primeira", "um")]);
        app.finish_media(Fetched {
            files: vec![Downloaded {
                name: "Dízimos".to_owned(),
                file_name: "final.PNG".to_owned(),
                bytes: crate::emet::SAMPLE_PNG.to_vec(),
            }],
            failed: 0,
        });
        assert!(song_titles(&app).is_empty());
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.media[0].name, "Dízimos.png");
        assert!(app.emet_status().contains('1'));
    }
}
