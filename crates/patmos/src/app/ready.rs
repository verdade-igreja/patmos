//! "Tudo pronto?": looks for what would fail on air before it is on air.
//!
//! The files, the songs and the sound output are checked on a worker, a moment after the run
//! order changes (docs/speed.md §1). The church's screen and "Mudo" are known here and read every
//! frame. Nothing runs while a video is on air: opening another file could make it stutter.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui;
use patmos_library::{EventId, ItemId, Library, MediaId, MediaKind, RunItem, SongId, VersionId};
use patmos_video::VideoError;

use super::view::{self, ReadyFix, ReadyIntent};
use super::{PatmosApp, library_notice, lock_library};

/// Changes that come together are one check.
const SETTLE: Duration = Duration::from_millis(600);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Reason {
    Missing {
        file: String,
        kind: MediaKind,
    },
    Damaged {
        file: String,
        kind: MediaKind,
    },
    /// `bad` of the `total` images of a deck.
    Pictures {
        bad: usize,
        total: usize,
    },
    NoSlides,
    NoProjector,
    /// The chosen sound output is not on this computer.
    SoundGone,
    Muted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Problem {
    /// `None`: the run order's background, the screen, the sound.
    item: Option<ItemId>,
    reason: Reason,
    /// The one file to choose again.
    media: Option<MediaId>,
}

struct FileJob {
    id: MediaId,
    kind: MediaKind,
    name: String,
    path: PathBuf,
}

/// The files of one row, or of the run order's background.
struct RowJob {
    item: Option<ItemId>,
    files: Vec<FileJob>,
    deck: bool,
}

struct SongJob {
    item: ItemId,
    song: SongId,
    version: Option<VersionId>,
    /// The item's own order. `None`: the song's.
    arrangement: Option<Vec<patmos_core::Step>>,
}

struct Job {
    rows: Vec<RowJob>,
    songs: Vec<SongJob>,
    /// The sound output to look for. `None`: the default one, or no video needs it.
    device: Option<String>,
    ctx: egui::Context,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileState {
    Fine,
    Missing,
    Damaged,
}

/// What the check depends on, besides the items' own rows ([`Ready::mark`]).
#[derive(PartialEq)]
struct Seen {
    event: EventId,
    media: u64,
    device: Option<String>,
}

pub(in crate::app) struct Ready {
    worker: Option<(Sender<Job>, Receiver<Vec<Problem>>)>,
    running: bool,
    seen: Option<Seen>,
    /// Something changed at this moment and was not checked yet.
    changed: Option<Instant>,
    /// What the last check found. `None`: there was none for this run order.
    found: Option<Vec<Problem>>,
}

impl Ready {
    pub(in crate::app) fn new() -> Self {
        Self {
            worker: None,
            running: false,
            seen: None,
            changed: None,
            found: None,
        }
    }

    /// The run order or a song in it changed.
    pub(in crate::app) fn mark(&mut self) {
        self.changed = Some(Instant::now());
    }

    fn send(&mut self, library: &Arc<Mutex<Library>>, job: Job) {
        if self.worker.is_none() {
            let (jobs, job_rx) = mpsc::channel();
            let (found_tx, found) = mpsc::channel();
            let library = library.clone();
            let spawned = std::thread::Builder::new()
                .name("patmos-ready".to_owned())
                .spawn(move || worker(&library, &job_rx, &found_tx));
            if let Err(err) = spawned {
                log::warn!("ready check: {err}");
                return;
            }
            self.worker = Some((jobs, found));
        }
        if let Some((jobs, _)) = &self.worker {
            self.running = jobs.send(job).is_ok();
        }
    }

    fn poll(&mut self) {
        let Some((_, found)) = &self.worker else {
            return;
        };
        match found.try_recv() {
            Ok(problems) => {
                self.running = false;
                self.found = Some(problems);
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.running = false;
                self.worker = None;
            }
        }
    }
}

fn worker(library: &Mutex<Library>, jobs: &Receiver<Job>, found: &Sender<Vec<Problem>>) {
    // A file that was opened once is not opened again until it changes.
    let mut known: HashMap<PathBuf, (u64, Option<SystemTime>, FileState)> = HashMap::new();
    while let Ok(job) = jobs.recv() {
        let mut problems = Vec::new();
        for row in &job.rows {
            problems.extend(check_files(row, &mut known));
        }
        for asked in &job.songs {
            let song = lock_library(library).get_song_at(asked.song, asked.version);
            let empty = song.is_ok_and(|song| {
                let steps = asked.arrangement.as_ref().unwrap_or(&song.arrangement);
                patmos_core::rows(&song, steps, patmos_core::DEFAULT_MAX_LINES).is_empty()
            });
            if empty {
                problems.push(Problem {
                    item: Some(asked.item),
                    reason: Reason::NoSlides,
                    media: None,
                });
            }
        }
        if let Some(wanted) = &job.device {
            let devices = patmos_video::audio_devices();
            // An empty list says nothing about the device: mpv could not be asked.
            if !devices.is_empty() && !devices.iter().any(|device| device.name == *wanted) {
                problems.push(Problem {
                    item: None,
                    reason: Reason::SoundGone,
                    media: None,
                });
            }
        }
        if found.send(problems).is_err() {
            return;
        }
        job.ctx.request_repaint();
    }
}

fn check_files(
    row: &RowJob,
    known: &mut HashMap<PathBuf, (u64, Option<SystemTime>, FileState)>,
) -> Option<Problem> {
    let bad: Vec<(&FileJob, FileState)> = row
        .files
        .iter()
        .map(|file| (file, file_state(file, known)))
        .filter(|(_, state)| *state != FileState::Fine)
        .collect();
    let (file, state) = bad.first()?;
    if row.deck && row.files.len() > 1 {
        return Some(Problem {
            item: row.item,
            reason: Reason::Pictures {
                bad: bad.len(),
                total: row.files.len(),
            },
            media: (bad.len() == 1).then_some(file.id),
        });
    }
    let (name, kind) = (file.name.clone(), file.kind);
    Some(Problem {
        item: row.item,
        reason: if *state == FileState::Missing {
            Reason::Missing { file: name, kind }
        } else {
            Reason::Damaged { file: name, kind }
        },
        media: Some(file.id),
    })
}

fn file_state(
    file: &FileJob,
    known: &mut HashMap<PathBuf, (u64, Option<SystemTime>, FileState)>,
) -> FileState {
    let Ok(meta) = std::fs::metadata(&file.path) else {
        return FileState::Missing;
    };
    if !meta.is_file() {
        return FileState::Missing;
    }
    let stamp = (meta.len(), meta.modified().ok());
    if let Some((len, modified, state)) = known.get(&file.path)
        && (*len, *modified) == stamp
    {
        return *state;
    }
    let opens = match file.kind {
        MediaKind::Image => crate::media::opens(&file.path),
        // A slow disk is not a damaged file, and neither is an mpv that cannot start.
        MediaKind::Video => !matches!(patmos_video::probe(&file.path), Err(VideoError::Open(_))),
    };
    let state = if opens {
        FileState::Fine
    } else {
        FileState::Damaged
    };
    known.insert(file.path.clone(), (stamp.0, stamp.1, state));
    state
}

/// What the view borrows for one frame.
pub(in crate::app) struct ReadyData {
    empty: bool,
    checked: bool,
    /// (the row, its name, the reason, what repairs it)
    problems: Vec<(Option<i64>, String, String, ReadyFix)>,
}

impl ReadyData {
    pub(in crate::app) fn problems(&self) -> Vec<view::ReadyProblem<'_>> {
        self.problems
            .iter()
            .map(|(row, name, reason, fix)| view::ReadyProblem {
                row: *row,
                name,
                reason,
                fix: *fix,
            })
            .collect()
    }

    pub(in crate::app) fn state<'a>(
        &self,
        problems: &'a [view::ReadyProblem<'a>],
    ) -> view::Ready<'a> {
        view::Ready {
            tone: if self.empty {
                view::ReadyTone::Nothing
            } else if !problems.is_empty() {
                view::ReadyTone::Problems
            } else if self.checked {
                view::ReadyTone::Good
            } else {
                view::ReadyTone::Checking
            },
            problems,
        }
    }
}

impl PatmosApp {
    /// Starts a check when something changed and settled, and takes what the last one found.
    pub(in crate::app) fn pump_ready(&mut self, ctx: &egui::Context) {
        self.ready.poll();
        let seen = Seen {
            event: self.event.id,
            media: self.media_serial,
            device: self.sound.device().map(str::to_owned),
        };
        if self.ready.seen.as_ref() != Some(&seen) {
            if self.ready.seen.as_ref().map(|seen| seen.event) != Some(seen.event) {
                self.ready.found = None;
            }
            self.ready.seen = Some(seen);
            self.ready.mark();
        }
        let Some(changed) = self.ready.changed else {
            return;
        };
        if self.ready.running
            || self
                .live
                .is_some_and(|live| self.video_item(live).is_some())
        {
            // The end of either draws a new frame.
            return;
        }
        let waited = changed.elapsed();
        if waited < SETTLE {
            ctx.request_repaint_after(SETTLE - waited);
            return;
        }
        self.ready.changed = None;
        let job = self.ready_job(ctx);
        self.ready.send(&self.library, job);
    }

    fn ready_job(&self, ctx: &egui::Context) -> Job {
        let file = |id: MediaId| {
            self.media
                .iter()
                .find(|media| media.id == id)
                .map(|media| FileJob {
                    id,
                    kind: media.kind,
                    name: media.name.clone(),
                    path: media.path.clone(),
                })
        };
        let mut rows = Vec::new();
        let mut songs = Vec::new();
        for item in &self.items {
            let (ids, deck) = match item {
                RunItem::Video(video) => (vec![video.media], false),
                RunItem::Image(image) => (vec![image.media], false),
                RunItem::Deck(deck) => (deck.images.clone(), true),
                RunItem::Song(song) => {
                    songs.push(SongJob {
                        item: song.id,
                        song: song.song,
                        version: song.version,
                        arrangement: song.arrangement.clone(),
                    });
                    let own = self.item_backgrounds.get(&song.id).copied();
                    (own.into_iter().collect(), false)
                }
                RunItem::Section(_) | RunItem::Announcement(_) => continue,
            };
            rows.push(RowJob {
                item: Some(item.id()),
                files: ids.into_iter().filter_map(file).collect(),
                deck,
            });
        }
        rows.push(RowJob {
            item: None,
            files: self.event_background.and_then(file).into_iter().collect(),
            deck: false,
        });
        Job {
            rows,
            songs,
            device: self
                .needs_sound()
                .then(|| self.sound.device().map(str::to_owned))
                .flatten(),
            ctx: ctx.clone(),
        }
    }

    /// Only a video makes a sound.
    fn needs_sound(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, RunItem::Video(_)))
    }

    /// The problems there are now, in the order of the run order, those of the room first.
    fn ready_problems(&self) -> Vec<Problem> {
        let room = |reason| Problem {
            item: None,
            reason,
            media: None,
        };
        let mut problems = Vec::new();
        if self.projector_gone() {
            problems.push(room(Reason::NoProjector));
        }
        if self.needs_sound() && (self.sound.is_muted() || self.sound.volume_percent() == 0) {
            problems.push(room(Reason::Muted));
        }
        let mut found: Vec<Problem> = self.ready.found.clone().unwrap_or_default();
        let place =
            |item: Option<ItemId>| item.map(|id| self.items.iter().position(|row| row.id() == id));
        // A row removed since the check has no problem any more.
        found.retain(|problem| place(problem.item) != Some(None));
        found.sort_by_key(|problem| place(problem.item));
        problems.extend(found);
        problems
    }

    pub(in crate::app) fn ready_data(&self) -> ReadyData {
        let empty = !self
            .items
            .iter()
            .any(|item| !matches!(item, RunItem::Section(_)));
        if empty {
            return ReadyData {
                empty,
                checked: false,
                problems: Vec::new(),
            };
        }
        let problems = self
            .ready_problems()
            .into_iter()
            .map(|problem| {
                let name = match (problem.item, &problem.reason) {
                    (Some(item), _) => self.run_item_name(item),
                    (None, Reason::NoProjector) => self.tr.t("ready-screen"),
                    (None, Reason::SoundGone | Reason::Muted) => self.tr.t("ready-sound"),
                    (None, _) => self.tr.t("ready-background"),
                };
                (
                    problem.item.map(|item| item.0),
                    name,
                    self.ready_reason(&problem.reason),
                    fix_of(&problem),
                )
            })
            .collect();
        ReadyData {
            empty,
            checked: self.ready.found.is_some(),
            problems,
        }
    }

    fn ready_reason(&self, reason: &Reason) -> String {
        let of = |kind: MediaKind, image: &str, video: &str| match kind {
            MediaKind::Image => image.to_owned(),
            MediaKind::Video => video.to_owned(),
        };
        match reason {
            Reason::Missing { file, kind } => self.tr.t_args(
                &of(*kind, "ready-image-missing", "ready-video-missing"),
                &[("file", file.clone())],
            ),
            Reason::Damaged { file, kind } => self.tr.t_args(
                &of(*kind, "ready-image-damaged", "ready-video-damaged"),
                &[("file", file.clone())],
            ),
            Reason::Pictures { bad, total } => self.tr.t_args(
                "ready-pictures",
                &[("bad", bad.to_string()), ("total", total.to_string())],
            ),
            Reason::NoSlides => self.tr.t("ready-no-slides"),
            Reason::NoProjector => self.tr.t("ready-no-projector"),
            Reason::SoundGone => self.tr.t("ready-sound-gone"),
            Reason::Muted => self.tr.t("ready-muted"),
        }
    }

    pub(in crate::app) fn apply_ready_intent(&mut self, intent: ReadyIntent) {
        match intent {
            ReadyIntent::Again => {
                self.ready.found = None;
                self.ready.changed = Instant::now().checked_sub(SETTLE);
            }
            ReadyIntent::Fix(ReadyFix::ChooseFile(id)) => {
                self.open_file_dialog(super::file_dialog::DialogRequest::ReplaceMedia {
                    id: MediaId(id),
                    title: self.tr.t("ready-choose-title"),
                    filter_name: self.tr.t("media-file-filter"),
                });
            }
            ReadyIntent::Fix(ReadyFix::OpenItem(id)) => {
                self.take_middle_column();
                self.select_item(ItemId(id));
            }
            ReadyIntent::Fix(ReadyFix::Screens) => {
                self.floating.open_topic(view::Topic::Output);
            }
            ReadyIntent::Fix(ReadyFix::Sound) => self.floating.open_topic(view::Topic::Sound),
        }
    }

    /// The file chosen in place of `old` is in the library as `new`.
    pub(in crate::app) fn finish_replace_media(
        &mut self,
        old: MediaId,
        result: Result<MediaId, patmos_library::LibraryError>,
        ctx: &egui::Context,
    ) {
        let new = match result {
            Ok(new) => new,
            Err(patmos_library::LibraryError::UnsupportedMedia) => {
                self.notice.problem(self.tr.t("ready-wrong-kind"));
                return;
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                return;
            }
        };
        self.notice.retract(&self.tr.t("ready-wrong-kind"));
        // The steps before this one name a file that is gone.
        self.clear_run_undo();
        for id in [old, new] {
            self.videos.drop_media(id);
            self.thumb_textures.remove(&id);
            self.thumb_colours.remove(&id);
            self.thumb_failed.remove(&id);
            self.background_failed.remove(&id);
        }
        if self.background_override == Some(old) {
            self.background_override = Some(new);
        }
        if let Err(err) = self.reload_items().and_then(|()| self.refresh_media()) {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        self.refresh_library_lists();
        self.sync_live_deck(ctx);
        self.live_videos.forget_failure();
        self.ready.changed = Instant::now().checked_sub(SETTLE);
    }

    /// "Testar som": two notes on the chosen output, at the volume of the service.
    pub(in crate::app) fn test_sound(&mut self, ctx: &egui::Context) {
        if self.sound_test.is_some() || !self.can_test_sound() {
            return;
        }
        let (done, wait) = mpsc::channel();
        let (audio, volume) = (self.sound.audio_output(), self.sound.audible_volume());
        let ctx = ctx.clone();
        let file =
            std::env::temp_dir().join(format!("patmos-sound-test-{}.wav", std::process::id()));
        let spawned = std::thread::Builder::new()
            .name("patmos-sound-test".to_owned())
            .spawn(move || {
                let _ = done.send(patmos_video::play_tone(&file, &audio, volume));
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => self.sound_test = Some(wait),
            Err(err) => log::warn!("sound test: {err}"),
        }
    }

    /// Not over a video that is on air, and not when nothing would be heard.
    pub(in crate::app) fn can_test_sound(&self) -> bool {
        !self
            .live
            .is_some_and(|live| self.video_item(live).is_some())
            && self.sound.audible_volume() > 0.0
    }

    pub(in crate::app) fn poll_sound_test(&mut self) {
        let Some(wait) = &self.sound_test else {
            return;
        };
        match wait.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Ok(Err(err)) => {
                log::warn!("sound test: {err}");
                self.notice.problem(self.tr.t("sound-test-failed"));
            }
            Ok(Ok(())) | Err(mpsc::TryRecvError::Disconnected) => {}
        }
        self.sound_test = None;
    }
}

fn fix_of(problem: &Problem) -> ReadyFix {
    match (&problem.reason, problem.media, problem.item) {
        (Reason::NoProjector, ..) => ReadyFix::Screens,
        (Reason::SoundGone | Reason::Muted, ..) => ReadyFix::Sound,
        (_, Some(media), _) => ReadyFix::ChooseFile(media.0),
        (_, None, Some(item)) => ReadyFix::OpenItem(item.0),
        (_, None, None) => ReadyFix::Screens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::app_on;
    use crate::monitors::Screen;
    use std::path::Path;

    struct Fixture {
        dir: tempfile::TempDir,
        app: PatmosApp,
        ctx: egui::Context,
    }

    fn picture(path: &Path, shade: u8) {
        image::RgbImage::from_pixel(64, 36, image::Rgb([shade, 0, 0]))
            .save(path)
            .expect("picture");
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("dir");
            let library = Library::open(&dir.path().join("library.db")).expect("library");
            let (app, _) = app_on(library);
            Self {
                dir,
                app,
                ctx: egui::Context::default(),
            }
        }

        fn image(&self, name: &str, shade: u8) -> MediaId {
            let source = self.dir.path().join(name);
            picture(&source, shade);
            lock_library(&self.app.library)
                .import_media(&source)
                .expect("image")
        }

        fn video(&self) -> MediaId {
            let clip =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../patmos-video/tests/data/tiny.mp4");
            let source = self.dir.path().join("recado.mp4");
            std::fs::copy(clip, &source).expect("copy");
            lock_library(&self.app.library)
                .import_media(&source)
                .expect("video")
        }

        fn stored(&self, id: MediaId) -> PathBuf {
            lock_library(&self.app.library)
                .get_media(id)
                .expect("media")
                .path
        }

        fn reload(&mut self) {
            self.app.reload_items().expect("items");
            self.app.refresh_media().expect("media");
        }

        fn check(&mut self) -> Vec<Problem> {
            self.app.pump_ready(&self.ctx);
            self.app.apply_ready_intent(ReadyIntent::Again);
            let start = Instant::now();
            while self.app.ready.found.is_none() {
                assert!(start.elapsed().as_secs() < 30, "the check ends");
                self.app.pump_ready(&self.ctx);
                std::thread::sleep(Duration::from_millis(5));
            }
            self.app.ready_problems()
        }
    }

    #[test]
    fn a_whole_run_order_is_ready() {
        let mut f = Fixture::new();
        let (image, video) = (f.image("cruz.png", 10), f.video());
        let event = f.app.event.id;
        {
            let mut library = lock_library(&f.app.library);
            library.add_image_item(event, image).expect("item");
            library.add_video_item(event, video).expect("item");
            library
                .add_deck_item(event, "Fotos", &[image])
                .expect("item");
            let song = library
                .add_song(&patmos_core::Song::from_pasted("Uma luz", "Uma linha"))
                .expect("song");
            library.add_item(event, song).expect("item");
        }
        f.reload();
        assert_eq!(f.check(), []);
        let data = f.app.ready_data();
        assert_eq!(data.state(&data.problems()).tone, view::ReadyTone::Good);
    }

    #[test]
    fn a_lost_file_a_damaged_video_an_empty_song_and_a_deck_are_found() {
        let mut f = Fixture::new();
        let (lost, whole, video) = (f.image("cruz.png", 10), f.image("ceu.png", 20), f.video());
        let event = f.app.event.id;
        let (a, b, c, d) = {
            let mut library = lock_library(&f.app.library);
            let song = library
                .add_song(&patmos_core::Song::from_pasted("Uma luz", "Uma linha"))
                .expect("song");
            let a = library.add_image_item(event, lost).expect("item");
            let b = library.add_video_item(event, video).expect("item");
            let c = library.add_item(event, song).expect("item");
            library
                .set_item_arrangement(c, Some(&[]))
                .expect("no steps");
            let d = library
                .add_deck_item(event, "Fotos", &[whole, lost])
                .expect("item");
            (a, b, c, d)
        };
        std::fs::remove_file(f.stored(lost)).expect("gone");
        std::fs::write(f.stored(video), b"not a video").expect("damaged");
        f.reload();
        let found = f.check();
        let reasons: Vec<(Option<ItemId>, &Reason, Option<MediaId>)> = found
            .iter()
            .map(|problem| (problem.item, &problem.reason, problem.media))
            .collect();
        assert_eq!(
            reasons,
            [
                (
                    Some(a),
                    &Reason::Missing {
                        file: "cruz.png".into(),
                        kind: MediaKind::Image
                    },
                    Some(lost)
                ),
                (
                    Some(b),
                    &Reason::Damaged {
                        file: "recado.mp4".into(),
                        kind: MediaKind::Video
                    },
                    Some(video)
                ),
                (Some(c), &Reason::NoSlides, None),
                (Some(d), &Reason::Pictures { bad: 1, total: 2 }, Some(lost)),
            ]
        );
    }

    #[test]
    fn one_chosen_file_repairs_every_item_that_used_it() {
        let mut f = Fixture::new();
        let lost = f.image("cruz.png", 10);
        let event = f.app.event.id;
        for _ in 0..2 {
            lock_library(&f.app.library)
                .add_image_item(event, lost)
                .expect("item");
        }
        std::fs::remove_file(f.stored(lost)).expect("gone");
        f.reload();
        assert_eq!(f.check().len(), 2);
        let chosen = f.dir.path().join("nova.png");
        picture(&chosen, 90);
        let new = Library::replace_media_shared(&f.app.library, lost, &chosen);
        f.app.finish_replace_media(lost, new, &f.ctx);
        assert_eq!(f.app.notice, None);
        assert_eq!(f.check(), []);
    }

    #[test]
    fn no_projector_and_a_missing_or_muted_sound_are_found() {
        let mut f = Fixture::new();
        let video = f.video();
        lock_library(&f.app.library)
            .add_video_item(f.app.event.id, video)
            .expect("item");
        f.reload();
        f.app.windowed = false;
        f.app.apply_screens(vec![Screen {
            device: "DISPLAY1".into(),
            name: "Built-in".into(),
            width: 1366,
            height: 768,
        }]);
        f.app.apply_settings(
            &f.ctx,
            vec![
                view::SettingsIntent::SoundDevice(Some("no/such-output".into())),
                view::SettingsIntent::SoundMute(true),
            ],
        );
        let found: Vec<Reason> = f.check().into_iter().map(|found| found.reason).collect();
        assert_eq!(
            found,
            [Reason::NoProjector, Reason::Muted, Reason::SoundGone]
        );
        assert!(!f.app.can_test_sound(), "nothing would be heard");
    }

    #[test]
    fn songs_alone_ask_nothing_of_the_sound() {
        let mut f = Fixture::new();
        let image = f.image("cruz.png", 10);
        lock_library(&f.app.library)
            .add_image_item(f.app.event.id, image)
            .expect("item");
        f.reload();
        f.app
            .apply_settings(&f.ctx, vec![view::SettingsIntent::SoundMute(true)]);
        assert_eq!(f.check(), []);
    }
}
