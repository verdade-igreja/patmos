//! Imports, done on a thread of their own.
//!
//! Reading, hashing and copying files takes as long as the files are big. On the window thread
//! that would hold the output, so the window sends the paths here and goes on. The library is
//! locked only for each file's short steps. When a job is done the window adds the new rows,
//! where the operator asked for them when the import started.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use eframe::egui;
use patmos_library::{
    DeckEntry, EventId, ImportMode, ImportReport, ItemId, Library, LibraryError, MediaId,
    PlaylistId,
};

use crate::session::{ImportWords, Selection};

use super::library_panel::Pick;
use super::sidebar::media::file_label;
use super::{library_notice, lock_library};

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

enum Done {
    Media {
        stored: Vec<Stored>,
        /// The first file that failed, and why.
        failed: Option<(String, LibraryError)>,
        ask: Ask,
    },
    Songs(Result<ImportReport, LibraryError>),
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
    jobs: Option<Sender<Job>>,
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
        let spawned = std::thread::Builder::new()
            .name("patmos-imports".to_owned())
            .spawn({
                let stop = Arc::clone(&stop);
                move || worker(&library, &job_rx, &done_tx, &stop)
            });
        let thread = spawned
            .inspect_err(|err| log::error!("import thread: {err}"))
            .ok();
        Self {
            jobs: Some(jobs),
            done,
            stop,
            thread,
            running: 0,
        }
    }

    /// `false`: the thread is gone and nothing will be imported.
    fn send(&mut self, job: Job) -> bool {
        let sent = self
            .jobs
            .as_ref()
            .is_some_and(|jobs| jobs.send(job).is_ok());
        if sent {
            self.running += 1;
        }
        sent
    }

    fn poll(&mut self) -> Option<Done> {
        match self.done.try_recv() {
            Ok(done) => {
                self.running = self.running.saturating_sub(1);
                Some(done)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.running = 0;
                None
            }
        }
    }

    fn is_running(&self) -> bool {
        self.running > 0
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

fn worker(library: &Mutex<Library>, jobs: &Receiver<Job>, done: &Sender<Done>, stop: &AtomicBool) {
    while let Ok(job) = jobs.recv() {
        if stop.load(Ordering::Acquire) {
            return;
        }
        let result = match job {
            Job::Media { batches, ask } => {
                let mut failed = None;
                let mut stored = Vec::new();
                for batch in batches {
                    let mut ids = Vec::new();
                    for path in &batch.paths {
                        if stop.load(Ordering::Acquire) {
                            return;
                        }
                        match Library::import_media_shared(library, path) {
                            Ok(id) => ids.push(id),
                            Err(err) => {
                                failed.get_or_insert((file_label(path), err));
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
                    ask,
                }
            }
            Job::Replace { id, path } => Done::Replaced {
                id,
                result: Library::replace_media_shared(library, id, &path),
            },
            Job::Songs { paths, verse } => Done::Songs(Library::import_song_files_shared(
                library,
                &paths,
                ImportMode::SkipExisting,
                &verse,
            )),
        };
        if done.send(result).is_err() {
            return;
        }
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
            if note.is_some() {
                self.notice = note;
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
        self.notice = Some(self.tr.t(if self.imports.send(job) {
            "import-running"
        } else {
            "import-stopped"
        }));
    }

    /// Takes the imports that finished, and keeps this window turning while one runs.
    pub(in crate::app) fn pump_imports(&mut self, ctx: &egui::Context) {
        while let Some(done) = self.imports.poll() {
            match done {
                Done::Media {
                    stored,
                    failed,
                    ask,
                } => self.finish_media_import(stored, failed, ask, ctx),
                Done::Songs(result) => self.finish_song_import(result),
                Done::Replaced { id, result } => self.finish_replace_media(id, result, ctx),
            }
        }
        if self.imports.is_running() {
            ctx.request_repaint_after(Duration::from_millis(32));
        }
    }

    fn finish_media_import(
        &mut self,
        stored: Vec<Stored>,
        failed: Option<(String, LibraryError)>,
        ask: Ask,
        ctx: &egui::Context,
    ) {
        // What follows may replace this with a reason of its own.
        self.notice = match failed {
            Some((file, error)) => {
                let why = library_notice(&self.tr, &error);
                Some(
                    self.tr
                        .t_args("notice-media-import", &[("file", file), ("why", why)]),
                )
            }
            None => ask.note,
        };
        if let Err(err) = self.refresh_media() {
            self.notice = Some(library_notice(&self.tr, &err));
            return;
        }
        let mut picks = Vec::new();
        for Stored { ids, deck } in stored {
            match deck {
                Some(_) if ids.is_empty() => {}
                Some(name) => picks.push(Pick::Deck(DeckEntry {
                    id: patmos_library::DeckId(0),
                    name,
                    images: ids,
                })),
                None => picks.extend(ids.into_iter().map(Pick::Media)),
            }
        }
        if picks.is_empty() || matches!(ask.after, After::Stay) {
            return;
        }
        if let After::AddToPlaylist { playlist } = ask.after {
            for pick in &picks {
                let Pick::Media(media) = pick else { continue };
                let added = lock_library(&self.library).add_to_playlist(playlist, *media);
                if let Err(err) = added {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            self.refresh_library_lists();
            self.refresh_background_lists();
            return;
        }
        if ask.event != self.event.id {
            // The operator opened another run order: the rows do not belong in it.
            self.notice = Some(self.tr.t("import-other-event"));
            return;
        }
        match ask.after {
            After::Stay | After::AddToPlaylist { .. } => {}
            After::AddToRunOrder { target } => {
                let chosen = std::mem::replace(&mut self.library_target, target);
                self.add_picks(picks);
                self.library_target = chosen;
            }
            After::NewDeck { target } => {
                let open = self.recording.is_none() && self.selection == ask.selection;
                self.remember_run();
                let mut added = false;
                for pick in picks {
                    if let Pick::Deck(deck) = pick
                        && self.add_picked_deck_now(&deck, target, open)
                    {
                        added = true;
                    }
                }
                if !added {
                    self.forget_run();
                }
            }
            After::AppendToDeck { item } => {
                let ids = picks
                    .into_iter()
                    .filter_map(|pick| match pick {
                        Pick::Media(id) => Some(id),
                        Pick::Song(..) | Pick::Deck(_) | Pick::Announcement(_) => None,
                    })
                    .collect();
                self.append_to_deck(item, ids, ctx);
            }
        }
    }

    fn finish_song_import(&mut self, result: Result<ImportReport, LibraryError>) {
        match result {
            Ok(report) => {
                let words = ImportWords::new(&self.tr, &report);
                self.notice = Some(words.summary.clone());
                self.import_report = Some(words);
                self.import_open = true;
                if let Err(err) = self.reload_summaries() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => {
                self.notice = Some({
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
        assert_eq!(app.notice, Some(app.tr.t("import-running")));
        drop(held);
        app.finish_imports();
        assert_eq!(app.items.len(), rows + 1);
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.notice, None);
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
