//! The song page: one version of one song, edited where it is read (part 05, ticket 03). What
//! its view is given, what its intents do, what is saved and what Ctrl+Z gives back. The drawing
//! is `view/song_page.rs`.
//!
//! There is no Save button. A change of the arrangement, the split or the version is written at
//! once; typing is written when it pauses ([`WRITE_AFTER`]), and whatever is left is written when
//! the page closes or another version opens. A version that would not be valid (no title, say)
//! is not written, and the foot says why. Ctrl+Z steps back one change at a time and writes the
//! result; the steps go when another version opens.

use eframe::egui;
use patmos_core::{SlideRule, Song, Step};
use patmos_library::{ItemId, SongId, SongVersion, TemplateId, VersionId};

use super::modals::song_problem_text;
use super::view;
use super::{PatmosApp, library_notice, lock_library, with_shared};
use crate::operator;

/// Typing is written once it has paused this long (seconds).
const WRITE_AFTER: f64 = 0.8;
/// Typing in one box within this long of the last keystroke is one step for Ctrl+Z (seconds).
const UNDO_JOIN: f64 = 1.5;
/// At most this many steps back.
const UNDO_DEPTH: usize = 100;

/// A step's name: the section's, or "Instrumental".
pub(in crate::app) fn step_name(tr: &crate::i18n::Tr, song: &Song, step: Step) -> String {
    match step {
        Step::Instrumental => tr.t("instrumental"),
        Step::Section(index) => song
            .sections
            .get(index)
            .map(|section| operator::section_name(tr, index, section))
            .unwrap_or_default(),
    }
}

/// The slides the arrangement makes, captioned "n · name". A note makes none.
pub(in crate::app) fn slides_of(tr: &crate::i18n::Tr, song: &Song) -> Vec<view::SongPageSlide> {
    let mut slides = Vec::new();
    for (row, step) in song.arrangement.iter().enumerate() {
        let name = step_name(tr, song, *step);
        match *step {
            Step::Instrumental => slides.push(view::SongPageSlide {
                caption: format!("{} · {name}", slides.len() + 1),
                text: String::new(),
                row,
            }),
            Step::Section(index) => {
                // A note is for the team; nothing of it is projected.
                if let Some(section) = song.sections.get(index)
                    && section.note_text().is_none()
                {
                    for slide in section.slides_by(song.slide_rule) {
                        slides.push(view::SongPageSlide {
                            caption: format!("{} · {name}", slides.len() + 1),
                            text: slide.text,
                            row,
                        });
                    }
                }
            }
        }
    }
    slides
}

pub(in crate::app) fn lines_of(rule: SlideRule) -> usize {
    match rule {
        SlideRule::Paragraph => 0,
        SlideRule::Lines(lines) => lines.max(1),
    }
}

pub(in crate::app) fn rule_of(lines: usize) -> SlideRule {
    if lines == 0 {
        SlideRule::Paragraph
    } else {
        SlideRule::Lines(lines)
    }
}

/// What one Ctrl+Z gives back.
#[derive(Clone, Debug, PartialEq)]
struct Snap {
    title: String,
    artist: String,
    text: String,
    lines: usize,
    base: Song,
    item: Option<PageItem>,
}

/// Which box was typed in last, so a run of keystrokes is one step back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typing {
    Title,
    Artist,
    Text,
}

/// The open page.
pub(in crate::app) struct SongPage {
    song: SongId,
    /// The song's own look, which its slides are drawn with.
    model: Option<TemplateId>,
    version: VersionId,
    versions: Vec<SongVersion>,
    /// The version shown is the song's first, which owns the title and the author.
    first: bool,
    title: String,
    artist: String,
    /// Title and author as last written, to know when the first version must be written too.
    written_names: (String, String),
    text: String,
    lines: usize,
    /// The version as stored, or as the last arrangement change left it. The lyrics are read
    /// back onto it ([`patmos_core::with_lyrics`]), so its labels and arrangement survive typing.
    base: Song,
    /// The split was chosen on this page: the version keeps a rule of its own.
    rule_touched: bool,
    /// The lyrics changed, so the song is not the church's copy anymore.
    text_touched: bool,
    undo: Vec<Snap>,
    typing: Option<(Typing, f64)>,
    /// When the first change not yet written was made.
    dirty_since: Option<f64>,
    chosen: Option<usize>,
    problem: Option<String>,
    /// Something was written since the page opened.
    saved: bool,
    /// The run-order item "Editar arranjo" came from.
    item: Option<PageItem>,
}

/// A run-order item whose arrangement the page can edit.
#[derive(Clone, Debug, PartialEq)]
struct PageItem {
    id: ItemId,
    /// "Só neste roteiro"; else "Na música".
    here: bool,
    /// The item's own steps; `None` follows the version's.
    steps: Option<Vec<Step>>,
}

impl SongPage {
    fn default_name(tr: &crate::i18n::Tr) -> impl Fn(usize) -> String + '_ {
        |index| tr.t_args("section-default-name", &[("n", (index + 1).to_string())])
    }

    /// The version as the page has it now.
    fn model(&self, tr: &crate::i18n::Tr) -> Song {
        let mut song = patmos_core::with_lyrics(&self.base, &self.text, Self::default_name(tr));
        song.title = self.title.trim().to_owned();
        song.artist = self.artist.trim().to_owned();
        song.slide_rule = rule_of(self.lines);
        song
    }

    fn snap(&self) -> Snap {
        Snap {
            title: self.title.clone(),
            artist: self.artist.clone(),
            text: self.text.clone(),
            lines: self.lines,
            base: self.base.clone(),
            item: self.item.clone(),
        }
    }

    /// Keeps the state before a change. Keystrokes in one box close together are one step.
    fn remember(&mut self, typing: Option<Typing>, now: f64) {
        let joined = match (typing, self.typing) {
            (Some(kind), Some((last, at))) => kind == last && now - at <= UNDO_JOIN,
            _ => false,
        };
        self.typing = typing.map(|kind| (kind, now));
        if joined {
            return;
        }
        self.undo.push(self.snap());
        if self.undo.len() > UNDO_DEPTH {
            self.undo.remove(0);
        }
    }

    fn touch(&mut self, now: f64) {
        self.dirty_since.get_or_insert(now);
    }

    /// The steps the arrangement list shows: the item's own, or the version's.
    fn steps<'a>(&'a self, song: &'a Song) -> &'a [Step] {
        match &self.item {
            Some(item) if item.here => item.steps.as_deref().unwrap_or(&song.arrangement),
            _ => &song.arrangement,
        }
    }

    /// An arrangement change: the steps of the version as it is now, changed by `change`, become
    /// what the lyrics are read onto. "Só neste roteiro" changes the item's own steps and leaves
    /// the song alone; `true` says so.
    fn arrange(&mut self, tr: &crate::i18n::Tr, change: impl FnOnce(&mut Vec<Step>)) -> bool {
        if self.item.as_ref().is_some_and(|item| item.here) {
            let song = self.model(tr);
            let mut steps = self.steps(&song).to_vec();
            change(&mut steps);
            if let Some(item) = self.item.as_mut() {
                item.steps = crate::arrangement::item_arrangement(&song.arrangement, &steps)
                    .map(<[_]>::to_vec);
            }
            return true;
        }
        let mut model = patmos_core::with_lyrics(&self.base, &self.text, Self::default_name(tr));
        change(&mut model.arrangement);
        self.base = model;
        false
    }
}

/// Everything the page shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct SongPageData {
    can_compare: bool,
    can_undo: bool,
    title: String,
    artist: String,
    versions: Vec<String>,
    version: usize,
    text: String,
    lines: usize,
    rows: Vec<view::SongPageRow>,
    scope: Option<view::SongPageScope>,
    chosen: Option<usize>,
    sections: Vec<String>,
    slides: Vec<view::SongPageSlide>,
    look: view::SlideLook,
    status: String,
    problem: bool,
    on_air: bool,
}

impl SongPageData {
    pub(in crate::app) fn state(&self) -> view::SongPageState<'_> {
        view::SongPageState {
            can_compare: self.can_compare,
            can_undo: self.can_undo,
            title: &self.title,
            artist: &self.artist,
            versions: &self.versions,
            version: self.version,
            text: &self.text,
            lines: self.lines,
            rows: &self.rows,
            scope: self.scope,
            chosen: self.chosen,
            sections: &self.sections,
            slides: &self.slides,
            look: &self.look,
            status: &self.status,
            problem: self.problem,
            on_air: self.on_air,
        }
    }
}

/// The first line of a section a row shows, without markup and stanza breaks.
fn first_line(song: &Song, index: usize) -> String {
    song.sections
        .get(index)
        .and_then(|section| {
            section
                .lines
                .iter()
                .find(|line| line.as_str() != "--" && !line.trim().is_empty())
        })
        .map(|line| patmos_core::plain(line))
        .unwrap_or_default()
}

impl PatmosApp {
    /// Opens the page on `version`. A version that cannot be read leaves a notice.
    pub(in crate::app) fn open_song_page(&mut self, version: VersionId) {
        match self.build_song_page(version) {
            Ok(page) => {
                self.song_page = Some(page);
                self.open_page(view::Page::Song);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    fn build_song_page(
        &self,
        version: VersionId,
    ) -> Result<SongPage, patmos_library::LibraryError> {
        let library = lock_library(&self.library);
        let song = library.song_of_version(version)?;
        let versions = library.versions(song)?;
        let base = library.get_version_song(version)?;
        let model = library.song_template(song)?;
        drop(library);
        let text = patmos_core::lyrics_text(&base, SongPage::default_name(&self.tr));
        Ok(SongPage {
            song,
            model,
            version,
            first: versions.first().map(|first| first.id) == Some(version),
            versions,
            title: base.title.clone(),
            artist: base.artist.clone(),
            written_names: (base.title.clone(), base.artist.clone()),
            text,
            lines: lines_of(base.slide_rule),
            base,
            rule_touched: false,
            text_touched: false,
            undo: Vec::new(),
            typing: None,
            dirty_since: None,
            chosen: None,
            problem: None,
            saved: false,
            item: None,
        })
    }

    /// Writes what is waiting when the typing has paused, and drops the page once it is closed
    /// (writing what is left first). Called once a frame, before the page is drawn.
    pub(in crate::app) fn sync_song_page(&mut self, ctx: &egui::Context) {
        let Some(page) = self.song_page.as_ref() else {
            return;
        };
        let open = self.page == Some(view::Page::Song);
        if !open {
            if page.dirty_since.is_some() {
                self.save_song_page(ctx);
            }
            self.song_page = None;
            return;
        }
        if let Some(since) = page.dirty_since {
            let now = ctx.input(|input| input.time);
            let left = since + WRITE_AFTER - now;
            if left <= 0.0 {
                self.save_song_page(ctx);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
    }

    /// Writes the version as the page has it. An invalid one stays unwritten with the reason in
    /// the foot.
    pub(in crate::app) fn save_song_page(&mut self, ctx: &egui::Context) {
        let Some(page) = self.song_page.as_mut() else {
            return;
        };
        page.dirty_since = None;
        let song = page.model(&self.tr);
        if let Err(error) = song.validate() {
            page.problem = Some(song_problem_text(&self.tr, &error));
            return;
        }
        let song_id = page.song;
        let version = page.version;
        let names = (song.title.clone(), song.artist.clone());
        let names_changed = !page.first && names != page.written_names;
        let rule = page.rule_touched.then(|| rule_of(page.lines));
        let unsynced = page.text_touched
            || self
                .summaries
                .iter()
                .any(|summary| summary.id == song_id && summary.unsynced);
        let written = (|| {
            let mut library = lock_library(&self.library);
            library.update_version(version, &song, unsynced)?;
            if names_changed {
                // Another version keeps the song's title and author: they live on the first.
                let mut first = library.get_song(song_id)?;
                first.title = names.0.clone();
                first.artist = names.1.clone();
                library.update_song_at(song_id, None, &first, unsynced)?;
            }
            if let Some(rule) = rule {
                library.set_version_rule(version, Some(rule))?;
            }
            Ok::<(), patmos_library::LibraryError>(())
        })();
        let Some(page) = self.song_page.as_mut() else {
            return;
        };
        match written {
            Ok(()) => {
                page.problem = None;
                page.saved = true;
                page.written_names = names;
                self.reload_after_library_write(ctx, song_id);
            }
            Err(err) => page.problem = Some(library_notice(&self.tr, &err)),
        }
    }

    /// Ctrl+Z on the page: the last change comes back and is written.
    pub(in crate::app) fn undo_song_page(&mut self, ctx: &egui::Context) -> bool {
        let Some(page) = self.song_page.as_mut() else {
            return false;
        };
        let Some(snap) = page.undo.pop() else {
            return false;
        };
        page.title = snap.title;
        page.artist = snap.artist;
        if page.text != snap.text {
            page.text_touched = true;
        }
        page.text = snap.text;
        if page.lines != snap.lines {
            page.rule_touched = true;
        }
        page.lines = snap.lines;
        page.base = snap.base;
        let item_steps = page.item.as_ref().map(|item| item.steps.clone());
        page.item = snap.item;
        let item_changed = item_steps != page.item.as_ref().map(|item| item.steps.clone());
        page.typing = None;
        page.chosen = None;
        self.save_song_page(ctx);
        if item_changed {
            self.save_page_item(ctx);
        }
        true
    }

    pub(in crate::app) fn song_page_data(&self) -> Option<SongPageData> {
        if self.page != Some(view::Page::Song) {
            return None;
        }
        let page = self.song_page.as_ref()?;
        let tr = &self.tr;
        let song = page.model(tr);
        let steps = page.steps(&song).to_vec();
        let rows = steps
            .iter()
            .map(|step| view::SongPageRow {
                name: step_name(tr, &song, *step),
                first: match *step {
                    Step::Instrumental => String::new(),
                    Step::Section(index) => first_line(&song, index),
                },
            })
            .collect();
        let slides = slides_of(
            tr,
            &Song {
                arrangement: steps.clone(),
                ..song.clone()
            },
        );
        let mut sections: Vec<String> = song
            .sections
            .iter()
            .enumerate()
            .map(|(index, section)| operator::section_name(tr, index, section))
            .collect();
        sections.push(tr.t("instrumental"));
        let (status, problem) = match &page.problem {
            Some(why) => (
                tr.t_args("song-page-unsaved", &[("why", why.clone())]),
                true,
            ),
            None if page.saved => (tr.t("song-page-saved"), false),
            None => (String::new(), false),
        };
        Some(SongPageData {
            can_undo: !page.undo.is_empty(),
            can_compare: page
                .versions
                .iter()
                .skip(1)
                .any(|version| crate::emet::emet_version_name(&version.name)),
            title: page.title.clone(),
            artist: page.artist.clone(),
            versions: page
                .versions
                .iter()
                .map(|version| version.name.clone())
                .collect(),
            version: page
                .versions
                .iter()
                .position(|version| version.id == page.version)
                .unwrap_or(0),
            text: page.text.clone(),
            lines: page.lines,
            rows,
            scope: page.item.as_ref().map(|item| view::SongPageScope {
                here: item.here,
                own: item.steps.is_some(),
            }),
            chosen: page.chosen.filter(|&chosen| chosen < steps.len()),
            sections,
            slides,
            look: self.slide_look(page.model),
            status,
            problem,
            on_air: self.page_on_air(page),
        })
    }

    /// How the slides of a song with the default model `model` will look on the output.
    pub(in crate::app) fn slide_look(&self, model: Option<TemplateId>) -> view::SlideLook {
        self.look_with(self.templates.resolve_selection(None, model))
    }

    pub(in crate::app) fn look_with(
        &self,
        resolved: crate::templates::ResolvedTemplate,
    ) -> view::SlideLook {
        view::SlideLook {
            template: resolved.template,
            frame: with_shared(&self.shared, |shared| shared.output_size).unwrap_or([1920, 1080]),
        }
    }

    /// The output is showing the version on the page.
    fn page_on_air(&self, page: &SongPage) -> bool {
        let text = with_shared(&self.shared, |shared| {
            shared
                .live
                .as_ref()
                .is_some_and(|live| live.song().is_some())
        });
        let first = page.versions.first().map(|version| version.id);
        text && self
            .live
            .and_then(|id| self.song_item(id))
            .is_some_and(|item| {
                item.song == page.song && item.version.or(first) == Some(page.version)
            })
    }

    /// Applies what the page asked for.
    pub(in crate::app) fn apply_song_page_intents(
        &mut self,
        intents: Vec<view::SongPageIntent>,
        ctx: &egui::Context,
    ) {
        use view::SongPageIntent as Intent;
        let now = ctx.input(|input| input.time);
        for intent in intents {
            match intent {
                Intent::Done => self.close_page(),
                Intent::Version(index) => {
                    let version = self
                        .song_page
                        .as_ref()
                        .and_then(|page| page.versions.get(index))
                        .map(|version| version.id);
                    if let Some(version) = version {
                        self.switch_song_page(version, ctx);
                    }
                }
                Intent::AddVersion => self.copy_song_page_version(ctx),
                Intent::RenameVersion => self.begin_version_rename(),
                Intent::Compare => {
                    if let Some((song, _, _)) = self.song_page_version() {
                        self.save_song_page(ctx);
                        self.open_compare(song);
                    }
                }
                Intent::DeleteVersion => {
                    if let Some(page) = &self.song_page
                        && page.versions.len() > 1
                    {
                        let (song, version) = (page.song, page.version);
                        self.ask_delete_version(song, version);
                    }
                }
                Intent::Undo => {
                    self.undo_song_page(ctx);
                }
                other => self.edit_song_page(other, now, ctx),
            }
        }
    }

    fn edit_song_page(&mut self, intent: view::SongPageIntent, now: f64, ctx: &egui::Context) {
        use view::SongPageIntent as Intent;
        let tr = &self.tr;
        let Some(page) = self.song_page.as_mut() else {
            return;
        };
        let mut at_once = false;
        // The arrangement change was the run-order item's, not the song's.
        let mut of_item = false;
        match intent {
            Intent::Title(text) => {
                page.remember(Some(Typing::Title), now);
                page.title = text;
            }
            Intent::Artist(text) => {
                page.remember(Some(Typing::Artist), now);
                page.artist = text;
            }
            Intent::Text(text) => {
                page.remember(Some(Typing::Text), now);
                page.text = text;
                page.text_touched = true;
            }
            Intent::Lines(lines) => {
                page.remember(None, now);
                page.lines = lines;
                page.rule_touched = true;
                at_once = true;
            }
            Intent::Choose(row) => {
                page.chosen = (page.chosen != Some(row)).then_some(row);
                return;
            }
            Intent::Move { from, to } => {
                page.remember(None, now);
                of_item = page.arrange(tr, |steps| {
                    if from < steps.len() && to < steps.len() {
                        let step = steps.remove(from);
                        steps.insert(to, step);
                    }
                });
                page.chosen = page.chosen.map(|chosen| moved_index(chosen, from, to));
                at_once = true;
            }
            Intent::Remove(row) => {
                page.remember(None, now);
                of_item = page.arrange(tr, |steps| {
                    if row < steps.len() {
                        steps.remove(row);
                    }
                });
                page.chosen = None;
                at_once = true;
            }
            Intent::AddSection(index) => {
                page.remember(None, now);
                // Past the sections is the instrumental.
                let step = if index < page.model(tr).sections.len() {
                    Step::Section(index)
                } else {
                    Step::Instrumental
                };
                // After the chosen row, or at the end.
                let after = page.chosen;
                let mut added = 0;
                of_item = page.arrange(tr, |steps| {
                    added = after.map_or(steps.len(), |row| (row + 1).min(steps.len()));
                    steps.insert(added, step);
                });
                page.chosen = Some(added);
                at_once = true;
            }
            Intent::Scope(here) => {
                if let Some(item) = page.item.as_mut() {
                    item.here = here;
                    page.chosen = None;
                }
                return;
            }
            Intent::Restore => {
                page.remember(None, now);
                if let Some(item) = page.item.as_mut() {
                    item.steps = None;
                    page.chosen = None;
                }
                of_item = true;
                at_once = true;
            }
            Intent::Done
            | Intent::Undo
            | Intent::Version(_)
            | Intent::AddVersion
            | Intent::RenameVersion
            | Intent::Compare
            | Intent::DeleteVersion => return,
        }
        if of_item {
            // The words may still be waiting: the item's steps point at their sections.
            self.save_song_page(ctx);
            self.save_page_item(ctx);
        } else if at_once {
            self.save_song_page(ctx);
        } else {
            page.touch(now);
        }
    }

    /// Writes the item's own steps, as one step of the run order's undo.
    fn save_page_item(&mut self, ctx: &egui::Context) {
        let Some((song, item)) = self
            .song_page
            .as_ref()
            .and_then(|page| Some((page.song, page.item.clone()?)))
        else {
            return;
        };
        self.remember_run();
        let written =
            lock_library(&self.library).set_item_arrangement(item.id, item.steps.as_deref());
        match written {
            Ok(()) => {
                if let Some(page) = self.song_page.as_mut() {
                    page.saved = page.problem.is_none();
                }
                self.reload_after_library_write(ctx, song);
            }
            Err(err) => {
                self.forget_run();
                let why = library_notice(&self.tr, &err);
                if let Some(page) = self.song_page.as_mut() {
                    page.problem = Some(why);
                }
            }
        }
    }

    /// "Editar arranjo" of a run-order item: the song page on the item's version, on "Só neste
    /// roteiro".
    pub(in crate::app) fn open_song_page_of_item(&mut self, id: ItemId) {
        let Some((song, version, steps)) = self.items.iter().find_map(|row| {
            row.as_song()
                .filter(|item| item.id == id)
                .map(|item| (item.song, item.version, item.arrangement.clone()))
        }) else {
            self.notice.problem(self.tr.t("notice-song"));
            return;
        };
        let version = match version {
            Some(version) => Some(version),
            None => lock_library(&self.library)
                .versions(song)
                .ok()
                .and_then(|versions| versions.first().map(|first| first.id)),
        };
        let Some(version) = version else {
            self.notice.problem(self.tr.t("notice-song"));
            return;
        };
        self.open_song_page(version);
        if let Some(page) = self.song_page.as_mut() {
            page.item = Some(PageItem {
                id,
                here: true,
                steps,
            });
        }
    }

    /// Opens another version of the song, writing this one first.
    fn switch_song_page(&mut self, version: VersionId, ctx: &egui::Context) {
        if self
            .song_page
            .as_ref()
            .is_some_and(|page| page.dirty_since.is_some())
        {
            self.save_song_page(ctx);
        }
        match self.build_song_page(version) {
            Ok(page) => self.song_page = Some(page),
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// "+": a copy of the version shown, with a free name, opened on the page.
    fn copy_song_page_version(&mut self, ctx: &egui::Context) {
        let Some(page) = self.song_page.as_ref() else {
            return;
        };
        let (song, from) = (page.song, page.version);
        if page.dirty_since.is_some() {
            self.save_song_page(ctx);
        }
        match self.copy_version_freely(from) {
            Ok(version) => {
                self.reload_after_library_write(ctx, song);
                self.switch_song_page(version, ctx);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// A copy of `from` named "Cópia n" with the first `n` the song has free. The lists are read
    /// again; a new version plays nowhere yet, so nothing live changes.
    pub(in crate::app) fn copy_version_freely(
        &mut self,
        from: VersionId,
    ) -> Result<VersionId, patmos_library::LibraryError> {
        let mut library = lock_library(&self.library);
        let song = library.song_of_version(from)?;
        let taken: Vec<String> = library
            .versions(song)?
            .iter()
            .map(|version| version.name.to_lowercase())
            .collect();
        let name = (2..)
            .map(|n: usize| {
                self.tr
                    .t_args("song-page-copy-name", &[("n", n.to_string())])
            })
            .find(|name| !taken.contains(&name.to_lowercase()))
            .expect("a free name");
        let version = library.copy_version(from, &name)?;
        drop(library);
        self.library_panel.cache = None;
        self.reload_lists()?;
        Ok(version)
    }

    /// The version list changed (renamed, deleted): the page reads it again. A version that is
    /// gone moves the page to the song's first one.
    pub(in crate::app) fn refresh_song_page_versions(&mut self) {
        let Some(page) = self.song_page.as_mut() else {
            return;
        };
        let versions = lock_library(&self.library)
            .versions(page.song)
            .unwrap_or_default();
        if versions.iter().any(|version| version.id == page.version) {
            page.first = versions.first().map(|first| first.id) == Some(page.version);
            page.versions = versions;
            return;
        }
        match versions.first().map(|first| first.id) {
            Some(first) => match self.build_song_page(first) {
                Ok(page) => self.song_page = Some(page),
                Err(_) => {
                    self.song_page = None;
                    self.close_page();
                }
            },
            None => {
                self.song_page = None;
                self.close_page();
            }
        }
    }

    /// The version shown and the song it belongs to, for the rename prompt and the delete.
    pub(in crate::app) fn song_page_version(&self) -> Option<(SongId, VersionId, String)> {
        let page = self.song_page.as_ref()?;
        let name = page
            .versions
            .iter()
            .find(|version| version.id == page.version)
            .map(|version| version.name.clone())
            .unwrap_or_default();
        Some((page.song, page.version, name))
    }
}

/// Where the row at `index` is after the row at `from` moved to `to`.
fn moved_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        index - 1
    } else if to <= index && index < from {
        index + 1
    } else {
        index
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::view::SongPageIntent as Intent;
    use super::*;

    fn app() -> (PatmosApp, egui::Context) {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        (app, egui::Context::default())
    }

    /// A song of three sections sung in order, invented for the test.
    fn add(app: &mut PatmosApp) -> (SongId, VersionId) {
        let id = lock_library(&app.library)
            .add_song(&Song::from_pasted(
                "Casa aberta",
                "O vento abre a porta\ne a casa fica em paz\n\nCanta, casa, canta\no dia já chegou\n\nA luz desce a escada\ne para em cada porta",
            ))
            .expect("song");
        app.reload_summaries().expect("summaries");
        let first = lock_library(&app.library).versions(id).expect("versions")[0].id;
        (id, first)
    }

    fn stored(app: &PatmosApp, version: VersionId) -> Song {
        lock_library(&app.library)
            .get_version_song(version)
            .expect("version")
    }

    fn send(app: &mut PatmosApp, ctx: &egui::Context, intents: Vec<Intent>) {
        app.apply_song_page_intents(intents, ctx);
    }

    fn item_steps(app: &PatmosApp, id: ItemId) -> Option<Vec<Step>> {
        app.items
            .iter()
            .find_map(|row| row.as_song().filter(|item| item.id == id))
            .expect("item")
            .arrangement
            .clone()
    }

    #[test]
    fn an_arrangement_for_one_run_order_leaves_the_song_and_the_others_alone() {
        let (mut app, ctx) = app();
        let (song, version) = add(&mut app);
        let (item, other) = {
            let mut library = lock_library(&app.library);
            let item = library.add_item(app.event.id, song).expect("item");
            let other = library.add_item(app.event.id, song).expect("other");
            (item, other)
        };
        app.reload_lists().expect("lists");
        let before = stored(&app, version).arrangement;
        app.select_item(item);
        app.open_arrangement();
        assert_eq!(app.page, Some(view::Page::Song));
        send(&mut app, &ctx, vec![Intent::Remove(1)]);
        assert_eq!(stored(&app, version).arrangement, before, "the song stays");
        assert_eq!(
            item_steps(&app, item).map(|s| s.len()),
            Some(before.len() - 1)
        );
        assert_eq!(item_steps(&app, other), None);
        assert!(app.undo_song_page(&ctx));
        assert_eq!(item_steps(&app, item), None, "Ctrl+Z gives it back");
        send(&mut app, &ctx, vec![Intent::Remove(1), Intent::Restore]);
        assert_eq!(item_steps(&app, item), None);
        send(
            &mut app,
            &ctx,
            vec![Intent::Scope(false), Intent::Remove(1)],
        );
        assert_eq!(stored(&app, version).arrangement.len(), before.len() - 1);
    }

    #[test]
    fn a_drag_reorders_the_steps_and_is_written_at_once() {
        let (mut app, ctx) = app();
        let (_, version) = add(&mut app);
        app.open_song_page(version);
        let before = stored(&app, version).arrangement;
        send(&mut app, &ctx, vec![Intent::Move { from: 0, to: 2 }]);
        let after = stored(&app, version).arrangement;
        assert_eq!(after, vec![before[1], before[2], before[0]]);
        let data = app.song_page_data().expect("open");
        assert_eq!(data.status, app.tr.t("song-page-saved"));
    }

    #[test]
    fn ctrl_z_restores_the_last_change() {
        let (mut app, ctx) = app();
        let (_, version) = add(&mut app);
        app.open_song_page(version);
        let before = stored(&app, version).arrangement;
        send(&mut app, &ctx, vec![Intent::Remove(1)]);
        assert_eq!(stored(&app, version).arrangement.len(), before.len() - 1);
        assert!(app.undo_song_page(&ctx));
        assert_eq!(stored(&app, version).arrangement, before);
        assert!(!app.undo_song_page(&ctx), "nothing more to give back");
    }

    #[test]
    fn typing_is_written_when_the_page_closes_and_an_invalid_title_is_not() {
        let (mut app, ctx) = app();
        let (_, version) = add(&mut app);
        app.open_song_page(version);
        let text = app.song_page.as_ref().expect("open").text.clone();
        let text = text.replace("O vento abre a porta", "O vento fecha a porta");
        send(&mut app, &ctx, vec![Intent::Text(text)]);
        assert_eq!(
            stored(&app, version).sections[0].lines[0],
            "O vento abre a porta",
            "not yet: the typing has not paused"
        );
        app.close_page();
        app.sync_song_page(&ctx);
        assert!(app.song_page.is_none());
        assert_eq!(
            stored(&app, version).sections[0].lines[0],
            "O vento fecha a porta"
        );

        app.open_song_page(version);
        send(&mut app, &ctx, vec![Intent::Title("  ".into())]);
        app.save_song_page(&ctx);
        assert!(app.song_page_data().expect("open").problem);
        assert_eq!(stored(&app, version).title, "Casa aberta");
    }

    #[test]
    fn esc_leaves_the_page_without_a_prompt() {
        let (mut app, ctx) = app();
        let (_, version) = add(&mut app);
        app.open_song_page(version);
        send(
            &mut app,
            &ctx,
            vec![Intent::Artist("Banda do Pátio".into())],
        );
        app.leave_page();
        assert_eq!(app.page, None);
        assert!(!app.modal_open());
        app.sync_song_page(&ctx);
        assert_eq!(stored(&app, version).artist, "Banda do Pátio");
    }

    #[test]
    fn plus_copies_the_version_and_a_later_version_writes_the_title_on_the_first() {
        let (mut app, ctx) = app();
        let (song, version) = add(&mut app);
        app.open_song_page(version);
        send(&mut app, &ctx, vec![Intent::AddVersion]);
        let versions = lock_library(&app.library).versions(song).expect("versions");
        assert_eq!(versions.len(), 2);
        let (_, shown, name) = app.song_page_version().expect("open");
        assert_eq!(shown, versions[1].id);
        assert_eq!(
            name,
            app.tr.t_args("song-page-copy-name", &[("n", "2".into())])
        );
        send(&mut app, &ctx, vec![Intent::Title("Casa de pão".into())]);
        app.save_song_page(&ctx);
        assert_eq!(stored(&app, version).title, "Casa de pão");
    }

    #[test]
    fn the_split_and_an_added_instrumental_are_written() {
        let (mut app, ctx) = app();
        let (_, version) = add(&mut app);
        app.open_song_page(version);
        send(&mut app, &ctx, vec![Intent::Choose(0), Intent::Lines(2)]);
        assert_eq!(stored(&app, version).slide_rule, SlideRule::Lines(2));
        let instrumental = app.song_page_data().expect("open").sections.len() - 1;
        send(&mut app, &ctx, vec![Intent::AddSection(instrumental)]);
        assert_eq!(stored(&app, version).arrangement[1], Step::Instrumental);
    }

    #[test]
    fn a_row_keeps_its_choice_when_another_moves() {
        assert_eq!(moved_index(0, 0, 2), 2);
        assert_eq!(moved_index(1, 0, 2), 0);
        assert_eq!(moved_index(2, 3, 0), 3);
        assert_eq!(moved_index(4, 0, 2), 4);
    }
}
