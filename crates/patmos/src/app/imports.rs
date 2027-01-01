//! Imports, done on a thread of their own.
//!
//! Reading, hashing and copying files takes as long as the files are big. On the window thread
//! that would hold the output, so the window sends the paths here and goes on. The library is
//! locked only for each file's short steps. When a job is done the window adds the new rows,
//! where the operator asked for them when the import started.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use eframe::egui;
use patmos_library::{
    DeckEntry, Encaixe, EventId, ImportMode, ImportReport, ItemId, Library, LibraryError, MediaId,
    MediaKind, PlaylistId,
};

use crate::session::{ImportWords, Selection};

use super::library_panel::Pick;
use super::sidebar::media::file_label;
use super::{library_notice, lock_library};
use crate::pdf::{self, PdfError};

/// Files that go to the same place.
pub(in crate::app) struct Batch {
    paths: Vec<PathBuf>,
    /// The files are the images of one deck of this name.
    deck: Option<String>,
}

impl Batch {
    pub(in crate::app) fn files(paths: Vec<PathBuf>) -> Self {
        Self { paths, deck: None }
    }

    pub(in crate::app) fn deck(name: String, paths: Vec<PathBuf>) -> Self {
        Self {
            paths,
            deck: Some(name),
        }
    }
}

/// What the window does with the files once they are in the library.
pub(in crate::app) enum After {
    /// They only join the library.
    Stay,
    /// They join a playlist of Fundos.
    AddToPlaylist { playlist: PlaylistId },
    /// Each file, or each deck, becomes a row under `target`.
    AddToRunOrder { target: Option<ItemId> },
    /// A deck picked in a dialog: a row under `target`, then opened.
    NewDeck { target: Option<ItemId> },
    /// More images for a deck of the run order.
    AppendToDeck { item: ItemId },
    /// More images for a deck of the library, from its "Editar" page.
    AppendToLibraryDeck { deck: patmos_library::DeckId },
    /// Made here from something in the library: chosen on the wall, with "Desfazer".
    Made(u64),
}

/// What was asked, kept beside the job until it is done.
struct Ask {
    after: After,
    /// The rows were meant for this run order.
    event: EventId,
    /// What was open. A new deck opens only when the operator did not move on meanwhile.
    selection: Option<Selection>,
    /// Said at the end when nothing failed.
    note: Option<String>,
}

enum Job {
    Media {
        batches: Vec<Batch>,
        ask: Ask,
    },
    /// This file takes the place of `id`.
    Replace {
        id: MediaId,
        path: PathBuf,
    },
    Songs {
        paths: Vec<PathBuf>,
        /// The name of a stanza with none ("Verso").
        verse: String,
    },
}

struct Stored {
    ids: Vec<MediaId>,
    deck: Option<String>,
}

/// Why a file did not come in.
enum Failure {
    Library(LibraryError),
    Pdf(PdfError),
    /// A PowerPoint or the like.
    Presentation,
}

/// The file being imported now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct Step {
    /// From 1. 0 while the files are not counted yet.
    pub at: usize,
    pub total: usize,
    pub name: String,
}

/// Where a job stopped when the operator cancelled it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stopped {
    done: usize,
    total: usize,
}

enum Done {
    Step(Step),
    Media {
        stored: Vec<Stored>,
        /// The first file that failed, and why.
        failed: Option<(String, Failure)>,
        stopped: Option<Stopped>,
        ask: Ask,
    },
    Songs {
        result: Result<ImportReport, LibraryError>,
        stopped: Option<Stopped>,
    },
    Replaced {
        id: MediaId,
        result: Result<MediaId, LibraryError>,
    },
}

/// The import thread. Jobs run one after another, in the order they were sent.
///
/// Dropping this lets the file in progress finish, so none is left half copied, and skips the
/// rest.
pub(in crate::app) struct Imports {
    jobs: Option<Sender<(u64, Job)>>,
    /// Jobs sent so far. A job's number is its place in this count.
    sent: u64,
    /// Jobs up to this number were cancelled.
    cancelled: Arc<AtomicU64>,
    progress: Option<Step>,
    done: Receiver<Done>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    running: usize,
}

impl Imports {
    pub(in crate::app) fn start(library: Arc<Mutex<Library>>) -> Self {
        let (jobs, job_rx) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::new(AtomicU64::new(0));
        let spawned = std::thread::Builder::new()
            .name("patmos-imports".to_owned())
            .spawn({
                let stop = Arc::clone(&stop);
                let cancelled = Arc::clone(&cancelled);
                move || worker(&library, &job_rx, &done_tx, &stop, &cancelled)
            });
        let thread = spawned
            .inspect_err(|err| log::error!("import thread: {err}"))
            .ok();
        Self {
            jobs: Some(jobs),
            sent: 0,
            cancelled,
            progress: None,
            done,
            stop,
            thread,
            running: 0,
        }
    }

    /// `false`: the thread is gone and nothing will be imported.
    fn send(&mut self, job: Job) -> bool {
        let number = self.sent + 1;
        let sent = self
            .jobs
            .as_ref()
            .is_some_and(|jobs| jobs.send((number, job)).is_ok());
        if sent {
            self.sent = number;
            self.running += 1;
            self.progress.get_or_insert(Step {
                at: 0,
                total: 0,
                name: String::new(),
            });
        }
        sent
    }

    fn poll(&mut self) -> Option<Done> {
        match self.done.try_recv() {
            Ok(Done::Step(step)) => {
                self.progress = Some(step.clone());
                Some(Done::Step(step))
            }
            Ok(done) => {
                self.running = self.running.saturating_sub(1);
                if self.running == 0 {
                    self.progress = None;
                }
                Some(done)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.running = 0;
                self.progress = None;
                None
            }
        }
    }

    pub(in crate::app) fn is_running(&self) -> bool {
        self.running > 0
    }

    /// What the progress bar shows. `None` when nothing is being imported.
    pub(in crate::app) fn progress(&self) -> Option<&Step> {
        self.progress.as_ref()
    }

    /// Stops the running job and the ones waiting. The file in progress is finished, so none is
    /// left half copied, and what is already in stays.
    pub(in crate::app) fn cancel(&self) {
        self.cancelled.store(self.sent, Ordering::Release);
    }
}

impl Drop for Imports {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn worker(
    library: &Mutex<Library>,
    jobs: &Receiver<(u64, Job)>,
    done: &Sender<Done>,
    stop: &AtomicBool,
    cancelled: &AtomicU64,
) {
    while let Ok((number, job)) = jobs.recv() {
        if stop.load(Ordering::Acquire) {
            return;
        }
        let off = || cancelled.load(Ordering::Acquire) >= number;
        // Before file `at` of `total`. `false`: leave it and the rest.
        let step = |at: usize, total: usize, path: &Path| {
            if stop.load(Ordering::Acquire) || off() {
                return false;
            }
            let name = file_label(path);
            done.send(Done::Step(Step { at, total, name })).is_ok()
        };
        let result = match job {
            Job::Media { batches, ask } => {
                let total = batches.iter().map(|batch| batch.paths.len()).sum();
                let mut at = 0;
                let mut stopped = None;
                let mut failed = None;
                let mut stored = Vec::new();
                for batch in batches {
                    let mut ids = Vec::new();
                    for path in &batch.paths {
                        if stopped.is_some() || !step(at + 1, total, path) {
                            stopped.get_or_insert(Stopped { done: at, total });
                            break;
                        }
                        at += 1;
                        if pdf::is_presentation(path) {
                            failed.get_or_insert((file_label(path), Failure::Presentation));
                        } else if pdf::is_pdf(path) {
                            let pages = import_pdf(library, path, &step);
                            if let Some(failure) = pages.failed {
                                failed.get_or_insert((file_label(path), failure));
                            }
                            if let Some((done, total)) = pages.stopped {
                                stopped = Some(Stopped { done, total });
                            }
                            // Picked as a deck, its pages join that deck; else it is its own.
                            if batch.deck.is_some() {
                                ids.extend(pages.ids);
                            } else if !pages.ids.is_empty() {
                                stored.push(Stored {
                                    ids: pages.ids,
                                    deck: path
                                        .file_stem()
                                        .map(|stem| stem.to_string_lossy().into_owned()),
                                });
                            }
                        } else {
                            match Library::import_media_shared(library, path) {
                                Ok(id) => ids.push(id),
                                Err(err) => {
                                    failed.get_or_insert((file_label(path), Failure::Library(err)));
                                }
                            }
                        }
                    }
                    stored.push(Stored {
                        ids,
                        deck: batch.deck,
                    });
                }
                Done::Media {
                    stored,
                    failed,
                    stopped,
                    ask,
                }
            }
            Job::Replace { id, path } => {
                step(1, 1, &path);
                Done::Replaced {
                    id,
                    result: Library::replace_media_shared(library, id, &path),
                }
            }
            Job::Songs { paths, verse } => {
                let mut stopped = None;
                let result = Library::import_song_files_watched(
                    library,
                    &paths,
                    ImportMode::SkipExisting,
                    &verse,
                    |at, total, path| {
                        let go = step(at, total, path);
                        if !go {
                            stopped = Some(Stopped {
                                done: at - 1,
                                total,
                            });
                        }
                        go
                    },
                );
                Done::Songs { result, stopped }
            }
        };
        if stop.load(Ordering::Acquire) || done.send(result).is_err() {
            return;
        }
    }
}

/// "Patmos não abre .psd. Exporte como JPG ou PNG."
pub(in crate::app) fn unsupported(tr: &crate::i18n::Tr, file: &str) -> String {
    let ext = Path::new(file)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase);
    match ext {
        Some(ext) => tr.t_args("notice-media-unsupported", &[("ext", format!(".{ext}"))]),
        None => tr.t("error-unsupported-media"),
    }
}

/// What came of one PDF.
#[derive(Default)]
struct Pages {
    ids: Vec<MediaId>,
    failed: Option<Failure>,
    /// Pages done and in all, when the operator cancelled.
    stopped: Option<(usize, usize)>,
}

/// Draws each page of the PDF at `path` and stores it as an image. `step` reports the page and
/// says whether to go on.
fn import_pdf(
    library: &Mutex<Library>,
    path: &Path,
    step: &impl Fn(usize, usize, &Path) -> bool,
) -> Pages {
    let mut pages = Pages::default();
    let dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(err) => {
            pages.failed = Some(Failure::Library(LibraryError::Io(err)));
            return pages;
        }
    };
    let mut stopped = None;
    let mut ids = Vec::new();
    let mut failed = None;
    let drawn = pdf::draw(
        path,
        dir.path(),
        |at, total| {
            let go = step(at, total, path);
            if !go {
                stopped = Some((at - 1, total));
            }
            go
        },
        |page| match Library::import_media_shared(library, &page).and_then(|id| {
            // A page is shown whole: filling the screen would cut its text.
            super::lock_library(library).set_encaixe(id, Encaixe::Fit.as_str())?;
            Ok(id)
        }) {
            Ok(id) => ids.push(id),
            Err(err) => failed = Some(Failure::Library(err)),
        },
    );
    if let Err(err) = drawn {
        // The pages before the bad one stay, as with a cancel.
        failed = Some(Failure::Pdf(err));
    }
    Pages {
        ids,
        failed,
        stopped,
    }
}

impl super::PatmosApp {
    /// Imports the files beside the window, then does `after` with them. `note` is what the
    /// operator is told at the end when no file failed. With no file it is told now.
    pub(in crate::app) fn import_files(
        &mut self,
        batches: Vec<Batch>,
        note: Option<String>,
        after: After,
    ) {
        if batches.iter().all(|batch| batch.paths.is_empty()) {
            if let Some(note) = note {
                self.notice.info(note);
            }
            return;
        }
        let ask = Ask {
            after,
            event: self.event.id,
            selection: self.selection,
            note,
        };
        self.start_import(Job::Media { batches, ask });
    }

    /// Imports the songs in these files and folders. The report opens when it is done.
    pub(in crate::app) fn import_songs(&mut self, paths: Vec<PathBuf>) {
        let verse = self.tr.t("new-song-verse");
        self.start_import(Job::Songs { paths, verse });
    }

    /// This file takes the place of one that is gone or does not open.
    pub(in crate::app) fn replace_media(&mut self, id: MediaId, path: PathBuf) {
        self.start_import(Job::Replace { id, path });
    }

    fn start_import(&mut self, job: Job) {
        if !self.imports.send(job) {
            self.notice.problem(self.tr.t("import-stopped"));
        }
    }

    pub(in crate::app) fn cancel_import(&mut self) {
        self.imports.cancel();
    }

    /// The progress bar's words and how full it is.
    pub(in crate::app) fn import_progress(&self) -> Option<(String, f32)> {
        let step = self.imports.progress()?;
        if step.total == 0 {
            return Some((self.tr.t("import-running"), 0.0));
        }
        let text = self.tr.t_args(
            "import-progress",
            &[
                ("at", step.at.to_string()),
                ("total", step.total.to_string()),
                ("name", step.name.clone()),
            ],
        );
        // The file named is not in yet.
        let fraction = step.at.saturating_sub(1) as f32 / step.total as f32;
        Some((text, fraction))
    }

    fn stopped_notice(&self, stopped: Stopped) -> String {
        self.tr.t_args(
            "import-cancelled",
            &[
                ("done", stopped.done.to_string()),
                ("total", stopped.total.to_string()),
            ],
        )
    }

    /// Takes the imports that finished, and keeps this window turning while one runs.
    pub(in crate::app) fn pump_imports(&mut self, ctx: &egui::Context) {
        // A file before the one now named is in: its tile can be shown. Once a turn, however
        // many files finished since the last one.
        let mut arrived = false;
        while let Some(done) = self.imports.poll() {
            match done {
                Done::Step(step) => arrived |= step.at > 1,
                Done::Media {
                    stored,
                    failed,
                    stopped,
                    ask,
                } => {
                    arrived = false;
                    self.finish_media_import(stored, failed, ask, ctx);
                    if let Some(stopped) = stopped {
                        self.notice.problem(self.stopped_notice(stopped));
                    }
                }
                Done::Songs { result, stopped } => {
                    arrived = false;
                    self.finish_song_import(result);
                    if let Some(stopped) = stopped {
                        self.notice.problem(self.stopped_notice(stopped));
                    }
                }
                Done::Replaced { id, result } => self.finish_replace_media(id, result, ctx),
            }
        }
        if arrived && let Err(err) = self.refresh_media() {
            log::warn!("media during an import: {err}");
        }
        if self.imports.is_running() {
            ctx.request_repaint_after(Duration::from_millis(32));
        }
    }

    fn finish_media_import(
        &mut self,
        stored: Vec<Stored>,
        failed: Option<(String, Failure)>,
        ask: Ask,
        ctx: &egui::Context,
    ) {
        // What follows may add a reason of its own.
        let failure = match failed {
            Some((_, Failure::Presentation)) => Some(self.tr.t("notice-presentation")),
            Some((_, Failure::Pdf(PdfError::Password))) => Some(self.tr.t("notice-pdf-password")),
            Some((file, Failure::Pdf(PdfError::Broken))) => {
                Some(self.tr.t_args("notice-pdf-broken", &[("file", file)]))
            }
            Some((_, Failure::Pdf(PdfError::Disk))) => Some(self.tr.t("error-file")),
            Some((file, Failure::Library(LibraryError::UnsupportedMedia))) => {
                Some(unsupported(&self.tr, &file))
            }
            Some((file, Failure::Library(error))) => {
                let why = library_notice(&self.tr, &error);
                Some(
                    self.tr
                        .t_args("notice-media-import", &[("file", file), ("why", why)]),
                )
            }
            None => ask.note,
        };
        if let Some(failure) = failure {
            self.notice.problem(failure);
        }
        if let Err(err) = self.refresh_media() {
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        let mut picks = Vec::new();
        let mut left_out = false;
        let flat = matches!(
            ask.after,
            After::AppendToDeck { .. }
                | After::AppendToLibraryDeck { .. }
                | After::AddToPlaylist { .. }
        );
        for Stored { mut ids, deck } in stored {
            // A moving GIF picked with pictures came in as a video: a deck holds pictures only.
            if deck.is_some()
                || matches!(
                    ask.after,
                    After::AppendToDeck { .. } | After::AppendToLibraryDeck { .. }
                )
            {
                let picked = ids.len();
                ids.retain(|id| {
                    self.media
                        .iter()
                        .any(|media| media.id == *id && media.kind == MediaKind::Image)
                });
                left_out |= ids.len() < picked;
            }
            match deck.filter(|_| !flat) {
                Some(_) if ids.is_empty() => {}
                Some(name) => picks.push(Pick::Deck(DeckEntry {
                    id: patmos_library::DeckId(0),
                    name,
                    images: ids,
                })),
                None => picks.extend(ids.into_iter().map(Pick::Media)),
            }
        }
        if left_out {
            self.notice.info(self.tr.t("drop-deck-video"));
        }
        if let After::Made(look) = ask.after {
            self.finish_made(picks, look);
            return;
        }
        if matches!(ask.after, After::Stay) {
            self.keep_decks(&picks);
        }
        if picks.is_empty() || matches!(ask.after, After::Stay) {
            return;
        }
        if let After::AddToPlaylist { playlist } = ask.after {
            for pick in &picks {
                let Pick::Media(media) = pick else { continue };
                let added = lock_library(&self.library).add_to_playlist(playlist, *media);
                if let Err(err) = added {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            self.refresh_library_lists();
            self.refresh_background_lists();
            return;
        }
        if ask.event != self.event.id {
            // The operator opened another run order: the rows do not belong in it.
            self.notice.problem(self.tr.t("import-other-event"));
            return;
        }
        match ask.after {
            After::Stay | After::AddToPlaylist { .. } | After::Made(_) => {}
            After::AddToRunOrder { target } => {
                let chosen = std::mem::replace(&mut self.library_target, target);
                self.add_picks(picks.clone());
                self.library_target = chosen;
                self.show_brought(picks);
            }
            After::NewDeck { target } => {
                let open = self.recording.is_none() && self.selection == ask.selection;
                self.remember_run();
                let mut added = false;
                for pick in &picks {
                    if let Pick::Deck(deck) = pick
                        && self.add_picked_deck_now(deck, target, open)
                    {
                        added = true;
                    }
                }
                if added {
                    self.show_brought(picks);
                } else {
                    self.forget_run();
                }
            }
            After::AppendToDeck { item } => {
                let ids = picks
                    .into_iter()
                    .filter_map(|pick| match pick {
                        Pick::Media(id) => Some(id),
                        Pick::Song(..) | Pick::Deck(_) | Pick::Announcement(_) | Pick::Look(_) => {
                            None
                        }
                    })
                    .collect();
                self.append_to_deck(item, ids, ctx);
            }
            After::AppendToLibraryDeck { deck } => {
                let ids = picks
                    .into_iter()
                    .filter_map(|pick| match pick {
                        Pick::Media(id) => Some(id),
                        Pick::Song(..) | Pick::Deck(_) | Pick::Announcement(_) | Pick::Look(_) => {
                            None
                        }
                    })
                    .collect();
                self.append_to_library_deck(deck, ids, ctx);
            }
        }
    }

    /// Decks that go into no run order stay in the library's Slides.
    fn keep_decks(&mut self, picks: &[Pick]) {
        let mut made = false;
        for pick in picks {
            let Pick::Deck(deck) = pick else { continue };
            match lock_library(&self.library).create_deck(&deck.name, &deck.images) {
                Ok(_) => made = true,
                Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
            }
        }
        if made {
            self.refresh_library_lists();
        }
    }

    fn finish_song_import(&mut self, result: Result<ImportReport, LibraryError>) {
        match result {
            Ok(report) => {
                let words = ImportWords::new(&self.tr, &report);
                self.notice.info(words.summary.clone());
                self.import_report = Some(words);
                self.import_open = true;
                if let Err(err) = self.reload_summaries() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            Err(err) => {
                self.notice.problem({
                    log::warn!("import folder: {err}");
                    self.tr.t("import-unreadable")
                });
            }
        }
    }

    /// Runs turns until every import is done.
    #[cfg(test)]
    pub(in crate::app) fn finish_imports(&mut self) {
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        self.pump_imports(&ctx);
        while self.imports.is_running() {
            assert!(start.elapsed().as_secs() < 10, "the import ends");
            std::thread::sleep(Duration::from_millis(2));
            self.pump_imports(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::RunItem;

    use super::super::lock_library;
    use super::super::tests::two_songs;
    use super::*;

    fn png(dir: &std::path::Path, name: &str, shade: u8) -> PathBuf {
        let path = dir.join(name);
        image::RgbImage::from_pixel(2, 2, image::Rgb([shade, 2, 3]))
            .save(&path)
            .unwrap();
        path
    }

    #[test]
    fn the_window_goes_on_while_files_are_imported() {
        let (mut app, _, _) = two_songs();
        let rows = app.items.len();
        let dir = tempfile::tempdir().unwrap();
        let path = png(dir.path(), "um.png", 1);
        // The import cannot end while this is held, so what follows happens during it.
        let library = Arc::clone(&app.library);
        let held = lock_library(&library);
        app.import_files(
            vec![Batch::files(vec![path])],
            None,
            After::AddToRunOrder { target: None },
        );
        let ctx = egui::Context::default();
        app.pump_imports(&ctx);
        assert_eq!(app.items.len(), rows, "the rows wait for the import");
        // The first file may or may not be named yet; none is in.
        assert!(app.import_progress().is_some_and(|(_, full)| full == 0.0));
        drop(held);
        app.finish_imports();
        assert_eq!(app.items.len(), rows + 1);
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.notice, None);
        assert_eq!(app.import_progress(), None);
    }

    /// Cancelled while the first file is being stored: that one is finished, the rest stay
    /// where they were, and nothing half copied is left.
    #[test]
    fn cancel_keeps_what_is_in_and_says_how_many() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        let paths: Vec<_> = (0..3)
            .map(|at| png(dir.path(), &format!("{at}.png"), at))
            .collect();
        let library = Arc::clone(&app.library);
        let held = lock_library(&library);
        app.import_files(vec![Batch::files(paths.clone())], None, After::Stay);
        app.notice.info("Outro aviso");
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        while app.imports.progress().is_none_or(|step| step.at == 0) {
            assert!(start.elapsed().as_secs() < 10, "the first file starts");
            std::thread::sleep(Duration::from_millis(2));
            app.pump_imports(&ctx);
        }
        let (text, fraction) = app.import_progress().unwrap();
        assert!(
            text.contains("1") && text.contains("3") && text.contains("0.png"),
            "{text}"
        );
        assert_eq!(fraction, 0.0);
        assert_eq!(app.notice.as_deref(), Some("Outro aviso"), "its own place");
        app.cancel_import();
        drop(held);
        app.finish_imports();
        assert_eq!(app.media.len(), 1);
        assert!(paths[1].is_file() && paths[2].is_file());
        let stored = std::fs::read_dir(lock_library(&app.library).media_dir())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_file())
            .count();
        assert_eq!(stored, 1, "no partial file");
        assert_eq!(
            app.notice,
            Some(app.tr.t_args(
                "import-cancelled",
                &[("done", "1".to_owned()), ("total", "3".to_owned())]
            ))
        );
        assert_eq!(app.import_progress(), None);
    }

    #[test]
    fn a_failed_file_is_named_and_the_others_are_added() {
        let (mut app, _, _) = two_songs();
        let rows = app.items.len();
        let dir = tempfile::tempdir().unwrap();
        let good = png(dir.path(), "bom.png", 1);
        let gone = dir.path().join("sumiu.png");
        app.import_files(
            vec![Batch::files(vec![gone, good])],
            None,
            After::AddToRunOrder { target: None },
        );
        app.finish_imports();
        assert_eq!(app.items.len(), rows + 1);
        assert!(app.notice.as_deref().unwrap().contains("sumiu.png"));
    }

    #[test]
    fn a_pdf_becomes_a_deck_wherever_it_is_dropped() {
        let (mut app, _, _) = two_songs();
        let rows = app.items.len();
        let dir = tempfile::tempdir().unwrap();
        let sermon = dir.path().join("sermao.pdf");
        std::fs::write(&sermon, crate::pdf::sample(&[(640, 480), (1280, 720)])).unwrap();
        app.drop_on_run_order(std::slice::from_ref(&sermon), None);
        app.finish_imports();
        assert_eq!(app.items.len(), rows + 1);
        assert!(matches!(
            &app.items[rows],
            RunItem::Deck(deck) if deck.images.len() == 2 && deck.name == "sermao"
        ));
        assert_eq!(app.notice, None);
        assert!(sermon.is_file(), "the PDF stays where it was");

        // Dropped on the library it is a deck in Slides, in no run order.
        let other = dir.path().join("avisos.pdf");
        std::fs::write(&other, crate::pdf::sample(&[(300, 300)])).unwrap();
        app.take_files(vec![other]);
        app.finish_imports();
        assert_eq!(app.items.len(), rows + 1);
        let decks = lock_library(&app.library).decks().unwrap();
        assert!(decks.iter().any(|deck| deck.name == "avisos"), "{decks:?}");
    }

    #[test]
    fn a_powerpoint_and_a_locked_pdf_say_what_to_do() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes, key) in [
            ("sermao.pptx", b"x".to_vec(), "notice-presentation"),
            (
                "senha.pdf",
                crate::pdf::sample_locked(),
                "notice-pdf-password",
            ),
        ] {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            app.take_files(vec![path]);
            app.finish_imports();
            assert_eq!(app.notice.take(), Some(app.tr.t(key)), "{name}");
        }
        assert!(app.media.is_empty());
    }

    #[test]
    fn a_type_patmos_does_not_open_is_named_with_what_to_do() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        let art = dir.path().join("arte.PSD");
        std::fs::write(&art, b"x").unwrap();
        app.drop_on_run_order(std::slice::from_ref(&art), None);
        app.finish_imports();
        assert_eq!(app.notice, Some(unsupported(&app.tr, "arte.psd")));
        assert!(app.notice.as_deref().unwrap().contains(".psd"));
        app.notice.clear();
        app.take_files(vec![art]);
        app.finish_imports();
        assert_eq!(app.notice, Some(unsupported(&app.tr, "arte.psd")));
    }

    #[test]
    fn a_picked_deck_joins_the_run_order_and_opens_unless_the_operator_moved_on() {
        let (mut app, first, second) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        app.select_item(first);
        app.apply_deck_files(Some(vec![png(dir.path(), "a.png", 1)]), None);
        app.finish_imports();
        let deck = app.selected_deck().expect("the new deck is open");
        assert_eq!(deck.images.len(), 1);

        app.apply_deck_files(Some(vec![png(dir.path(), "b.png", 2)]), None);
        app.select_item(second);
        app.finish_imports();
        assert_eq!(app.selection, Some(Selection::Item(second)));
        let decks = app
            .items
            .iter()
            .filter(|item| matches!(item, RunItem::Deck(_)))
            .count();
        assert_eq!(decks, 2);
    }

    #[test]
    fn rows_do_not_land_in_another_run_order() {
        let (mut app, _, _) = two_songs();
        let rows = app.items.len();
        let dir = tempfile::tempdir().unwrap();
        app.import_files(
            vec![Batch::files(vec![png(dir.path(), "um.png", 1)])],
            None,
            After::AddToRunOrder { target: None },
        );
        let other = lock_library(&app.library)
            .create_event("2026-12-24", "Natal")
            .unwrap();
        app.event.id = other;
        app.finish_imports();
        assert_eq!(app.media.len(), 1, "the file is in the library");
        assert_eq!(app.items.len(), rows);
        assert_eq!(app.notice, Some(app.tr.t("import-other-event")));
    }

    #[test]
    fn a_folder_of_songs_opens_its_report_when_it_is_done() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ruim.txt"), "").unwrap();
        app.apply_import_folder(Some(dir.path().to_path_buf()));
        assert!(!app.import_open);
        app.finish_imports();
        assert!(app.import_open);
        let report = app.import_report.as_ref().unwrap().to_string();
        assert!(report.contains("ruim.txt"), "{report}");
    }

    #[test]
    fn lyrics_and_folders_dropped_on_musicas_are_songs_and_the_rest_is_media() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("letras");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("Rio Manso.txt"), "Corre o rio\nSem parar\n").unwrap();
        let text = dir.path().join("Graça Nova.txt");
        std::fs::write(&text, b"Gra\xE7a nova\n\nToda manh\xE3\n").unwrap();
        let picture = png(dir.path(), "um.png", 1);
        let before = app.summaries.len();
        app.floating.open_topic(crate::app::view::Topic::Songs);
        app.take_files(vec![folder, text, picture]);
        app.finish_imports();
        assert_eq!(app.summaries.len(), before + 2);
        assert_eq!(app.media.len(), 1);
        assert!(app.import_open);
    }

    #[test]
    fn a_file_with_a_problem_opens_in_nova_musica() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        let text = "title: Rio\nsem dois pontos\n---\nCorre o rio\n";
        std::fs::write(dir.path().join("ruim.txt"), text).unwrap();
        app.apply_import_folder(Some(dir.path().to_path_buf()));
        app.finish_imports();
        app.open_import_problem(0);
        assert!(!app.import_open);
        assert_eq!(app.page, Some(crate::app::view::Page::NewSong));
        assert_eq!(app.new_song.as_ref().unwrap().text, text);
    }

    #[test]
    fn quitting_skips_the_files_that_were_not_started() {
        let (mut app, _, _) = two_songs();
        let dir = tempfile::tempdir().unwrap();
        let paths: Vec<_> = (0..3)
            .map(|at| png(dir.path(), &format!("{at}.png"), at))
            .collect();
        let library = Arc::clone(&app.library);
        let held = lock_library(&library);
        app.import_files(vec![Batch::files(paths.clone())], None, After::Stay);
        app.imports.stop.store(true, Ordering::Release);
        drop(held);
        let imports = std::mem::replace(&mut app.imports, Imports::start(Arc::clone(&library)));
        drop(imports);
        assert!(
            paths[1].is_file() && paths[2].is_file(),
            "left where they were"
        );
    }
}
