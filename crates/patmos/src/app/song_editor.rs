//! The song editor sheet of the new interface: a new song, a new version of a song,
//! or the text of one version. What its view is given, what its intents do, what is valid, what
//! a save writes and what survives a restart. The drawing is `view/song_editor.rs`.
//!
//! Nothing is written until the green "Salvar". The draft (what was typed, what it started as,
//! and which song or version it is for) is kept under `ui_draft_song`, so a restart finds the
//! sheet as it was. After a save the library opens on that song with the version chosen.

use eframe::egui;
use patmos_core::{SlideRule, Song, Step};
use patmos_library::{LibraryError, ORIGINAL_VERSION, SongId, VersionId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::modals::song_problem_text;
use super::song_detail::EditorRequest;
use super::view;
use super::{PatmosApp, library_notice, lock_library};
use crate::operator;

/// What the editor is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Target {
    NewSong,
    /// `song` is `None` until the operator picks one. `from` is the version the text was copied
    /// from, if there is one.
    NewVersion {
        song: Option<i64>,
        from: Option<i64>,
    },
    Edit {
        version: i64,
    },
}

/// What the boxes hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Fields {
    title: String,
    artist: String,
    /// The version name.
    version: String,
    /// The lyrics as pasted: blank lines between sections, `[Name]` and `//` as the core reads.
    text: String,
    /// Lines per slide; `0` is a whole paragraph.
    lines: usize,
    /// The operator chose a rule, even if it is the default one.
    rule_touched: bool,
}

impl Default for Fields {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            version: String::new(),
            text: String::new(),
            lines: lines_of(SlideRule::default()),
            rule_touched: false,
        }
    }
}

fn lines_of(rule: SlideRule) -> usize {
    match rule {
        SlideRule::Paragraph => 0,
        SlideRule::Lines(lines) => lines.max(1),
    }
}

fn rule_of(lines: usize) -> SlideRule {
    if lines == 0 {
        SlideRule::Paragraph
    } else {
        SlideRule::Lines(lines)
    }
}

/// What is kept across a restart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    target: Target,
    initial_target: Target,
    fields: Fields,
    initial: Fields,
}

/// The sheet: the draft, what it started as, and what it is compared with.
pub(in crate::app) struct SongEditor {
    target: Target,
    initial_target: Target,
    fields: Fields,
    initial: Fields,
    /// The text the draft started from (a version being edited or copied). While the lyrics are
    /// untouched the save keeps its sections and arrangement as they are.
    base: Option<Song>,
    /// Title and artist of the song, when they cannot be typed.
    header: (String, String),
    /// The version being edited is the song's first, which owns its title and artist.
    first: bool,
    /// Names the song's other versions already have.
    taken: Vec<String>,
    confirm_discard: bool,
    focus_first: bool,
}

impl SongEditor {
    fn blank(target: Target) -> Self {
        Self {
            target,
            initial_target: target,
            fields: Fields::default(),
            initial: Fields::default(),
            base: None,
            header: (String::new(), String::new()),
            first: false,
            taken: Vec::new(),
            confirm_discard: false,
            focus_first: true,
        }
    }

    fn mode(&self) -> view::EditorMode {
        match self.target {
            Target::NewSong => view::EditorMode::NewSong,
            Target::NewVersion { .. } => view::EditorMode::NewVersion,
            Target::Edit { .. } => view::EditorMode::Edit,
        }
    }

    /// The song's title and artist can be typed: a new song, or the first version of a song.
    fn header_editable(&self) -> bool {
        match self.target {
            Target::NewSong => true,
            Target::NewVersion { .. } => false,
            Target::Edit { .. } => self.first,
        }
    }

    /// Something was typed or chosen that closing would throw away.
    fn is_dirty(&self) -> bool {
        self.fields != self.initial || self.target != self.initial_target
    }

    fn to_value(&self) -> Value {
        let saved = Saved {
            target: self.target,
            initial_target: self.initial_target,
            fields: self.fields.clone(),
            initial: self.initial.clone(),
        };
        // Strings, numbers and booleans: serialising cannot fail.
        serde_json::to_value(saved).unwrap_or(Value::Null)
    }

    /// The song a save would write.
    fn song(&self) -> Song {
        let (title, artist) = if self.header_editable() {
            (
                self.fields.title.trim().to_owned(),
                self.fields.artist.trim().to_owned(),
            )
        } else {
            self.header.clone()
        };
        let untouched = self.base.is_some() && self.fields.text == self.initial.text;
        let mut song = match (&self.base, untouched) {
            (Some(base), true) => base.clone(),
            (base, _) => {
                // A text that cannot be read has no song; `problem` says why and nothing saves.
                let mut song = patmos_core::from_text(&title, &self.fields.text)
                    .unwrap_or_else(|_| Song::from_pasted(&title, ""));
                if let Some(base) = base {
                    song.extra = base.extra.clone();
                }
                song
            }
        };
        song.title = title;
        song.artist = artist;
        // The key stays in the data; the sheet does not edit it.
        song.key = self
            .base
            .as_ref()
            .map(|base| base.key.clone())
            .unwrap_or_default();
        song.slide_rule = rule_of(self.fields.lines);
        song
    }

    /// Why Save is off, worded.
    fn problem(&self, tr: &crate::i18n::Tr, song: &Song) -> Option<String> {
        if matches!(self.target, Target::NewVersion { song: None, .. }) {
            return Some(tr.t("song-editor-need-song"));
        }
        if let Err(error) = patmos_core::from_text("", &self.fields.text) {
            return Some(text_problem_text(tr, &error));
        }
        if let Err(error) = song.validate() {
            return Some(song_problem_text(tr, &error));
        }
        if matches!(self.target, Target::NewSong) {
            return None;
        }
        let name = self.fields.version.trim();
        if name.is_empty() {
            return Some(tr.t("song-editor-version-empty"));
        }
        if self.taken.iter().any(|taken| taken == name) {
            return Some(tr.t("song-editor-version-taken"));
        }
        None
    }
}

fn text_problem_text(tr: &crate::i18n::Tr, error: &patmos_core::TextError) -> String {
    use patmos_core::TextErrorKind;
    let line = ("line", error.line.to_string());
    match &error.kind {
        TextErrorKind::UnknownLabel(label) => {
            tr.t_args("song-text-unknown-label", &[("label", label.clone()), line])
        }
        TextErrorKind::TextBeforeSection => tr.t_args("song-text-before-section", &[line]),
        TextErrorKind::BadSectionHeader => tr.t_args("song-text-bad-header", &[line]),
    }
}

/// The text the sheet shows for a stored version: plain pasted lyrics when they lose nothing,
/// otherwise the lossless form (`patmos_core::to_text`).
fn pasted_text(song: &Song) -> String {
    patmos_core::to_text(song)
}

/// Everything the sheet shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct EditorData {
    title: String,
    mode: view::EditorMode,
    name: String,
    artist: String,
    version: String,
    hint: String,
    text: String,
    lines: usize,
    header_editable: bool,
    songs: Option<Vec<view::EditorSong>>,
    picked: Option<usize>,
    slides: Vec<view::EditorSlide>,
    song: Song,
    problem: Option<String>,
    confirm: bool,
    focus_first: bool,
}

impl EditorData {
    pub(in crate::app) fn state(&self) -> view::EditorState<'_> {
        view::EditorState {
            title: &self.title,
            mode: self.mode,
            name: &self.name,
            artist: &self.artist,
            version: &self.version,
            version_hint: &self.hint,
            text: &self.text,
            lines: self.lines,
            header_editable: self.header_editable,
            songs: self.songs.as_deref(),
            picked: self.picked,
            slides: &self.slides,
            graph: (!self.song.sections.is_empty())
                .then_some((&self.song, self.song.arrangement.as_slice())),
            problem: self.problem.as_deref(),
            can_save: self.problem.is_none(),
            confirm_discard: self.confirm,
            focus_first: self.focus_first,
        }
    }
}

impl PatmosApp {
    /// The summaries in the order the song list of a new version shows them.
    fn editor_songs(&self) -> Vec<(SongId, String, String)> {
        let mut songs: Vec<(SongId, String, String)> = self
            .summaries
            .iter()
            .map(|summary| (summary.id, summary.title.clone(), summary.artist.clone()))
            .collect();
        songs.sort_by_key(|(_, title, _)| title.to_lowercase());
        songs
    }

    /// Opens what was asked: a version on the song page (a new version is a copy of the one it
    /// came from), a new song on "Nova música", "Nova versão" from the menu on the editor sheet.
    pub(in crate::app) fn ask_editor(&mut self, request: EditorRequest) {
        match request {
            EditorRequest::Edit(version) => self.open_song_page(version),
            EditorRequest::NewVersion { from } => match self.copy_version_freely(from) {
                Ok(version) => self.open_song_page(version),
                Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
            },
            EditorRequest::NewSong => self.open_new_song(),
            EditorRequest::NewVersionPick => {
                self.library_panel.editor = Some(request);
                self.open_page(view::Page::SongEditor);
            }
        }
    }

    /// Makes the sheet's state when the sheet is open, and drops it when it is not. A sheet
    /// restored at start-up gets its draft back here.
    pub(in crate::app) fn sync_song_editor(&mut self) {
        if self.page != Some(view::Page::SongEditor) {
            self.song_editor = None;
            self.library_panel.editor = None;
            return;
        }
        if let Some(request) = self.library_panel.editor.take() {
            self.song_editor = self.editor_for(request);
            if self.song_editor.is_none() {
                self.close_page();
            }
            return;
        }
        if self.song_editor.is_some() {
            return;
        }
        let saved = self.ui.state.draft_song.clone();
        self.song_editor = match saved {
            None => Some(SongEditor::blank(Target::NewSong)),
            Some(value) => {
                let restored = self.restore_editor(&value);
                if restored.is_none() {
                    self.notice.problem(self.tr.t("recovery-draft-lost"));
                }
                restored.or_else(|| Some(SongEditor::blank(Target::NewSong)))
            }
        };
    }

    /// The draft to keep across a restart, written by `persist_ui`.
    pub(in crate::app) fn song_draft_value(&self) -> Option<Value> {
        self.song_editor.as_ref().map(SongEditor::to_value)
    }

    fn editor_for(&self, request: EditorRequest) -> Option<SongEditor> {
        match request {
            EditorRequest::NewSong => Some(SongEditor::blank(Target::NewSong)),
            EditorRequest::NewVersionPick => Some(SongEditor::blank(Target::NewVersion {
                song: None,
                from: None,
            })),
            EditorRequest::NewVersion { from } => {
                let song = lock_library(&self.library).song_of_version(from).ok()?;
                self.build_editor(Target::NewVersion {
                    song: Some(song.0),
                    from: Some(from.0),
                })
            }
            EditorRequest::Edit(version) => self.build_editor(Target::Edit { version: version.0 }),
        }
    }

    /// An editor for `target`, loaded from the library. `None` when the song or version is gone.
    fn build_editor(&self, target: Target) -> Option<SongEditor> {
        let library = lock_library(&self.library);
        let mut editor = SongEditor::blank(target);
        editor.focus_first = matches!(target, Target::NewSong);
        let (song_id, own, copy) = match target {
            Target::NewSong => return Some(editor),
            Target::NewVersion { song: None, .. } => return Some(editor),
            Target::NewVersion {
                song: Some(song),
                from,
            } => (SongId(song), None, from.map(VersionId)),
            Target::Edit { version } => {
                let version = VersionId(version);
                (
                    library.song_of_version(version).ok()?,
                    Some(version),
                    Some(version),
                )
            }
        };
        let versions = library.versions(song_id).ok()?;
        editor.first = versions.first().map(|version| version.id) == own;
        editor.taken = versions
            .iter()
            .filter(|version| Some(version.id) != own)
            .map(|version| version.name.clone())
            .collect();
        let summary = self.summaries.iter().find(|summary| summary.id == song_id);
        let base = copy.and_then(|version| library.get_version_song(version).ok());
        if own.is_some() && base.is_none() {
            return None;
        }
        editor.header = match (&base, summary) {
            (Some(base), _) => (base.title.clone(), base.artist.clone()),
            (None, Some(summary)) => (summary.title.clone(), summary.artist.clone()),
            (None, None) => return None,
        };
        editor.fields.title = editor.header.0.clone();
        editor.fields.artist = editor.header.1.clone();
        if let Some(base) = &base {
            editor.fields.text = pasted_text(base);
            editor.fields.lines = lines_of(base.slide_rule);
        }
        if let Some(own) = own {
            editor.fields.version = versions
                .iter()
                .find(|version| version.id == own)
                .map(|version| version.name.clone())
                .unwrap_or_default();
        }
        editor.initial = editor.fields.clone();
        editor.base = base;
        Some(editor)
    }

    fn restore_editor(&self, value: &Value) -> Option<SongEditor> {
        let saved: Saved = match serde_json::from_value(value.clone()) {
            Ok(saved) => saved,
            Err(err) => {
                log::warn!("song editor draft: {err}");
                return None;
            }
        };
        let mut editor = self.build_editor(saved.target)?;
        editor.initial_target = saved.initial_target;
        editor.fields = saved.fields;
        editor.initial = saved.initial;
        editor.focus_first = false;
        Some(editor)
    }

    /// What the sheet shows, when it is open.
    pub(in crate::app) fn song_editor_data(&self) -> Option<EditorData> {
        if self.page != Some(view::Page::SongEditor) {
            return None;
        }
        let editor = self.song_editor.as_ref()?;
        let song = editor.song();
        let problem = editor.problem(&self.tr, &song);
        let slides = self.editor_slides(&song);
        let (title_id, hint_id) = match editor.target {
            Target::NewSong => ("song-editor-new", "song-editor-version-first"),
            Target::NewVersion { .. } => ("song-editor-version", "song-editor-version-new"),
            Target::Edit { .. } => ("song-editor-edit", "song-editor-version-new"),
        };
        let pick = matches!(editor.target, Target::NewVersion { from: None, .. });
        let songs = pick.then(|| {
            self.editor_songs()
                .into_iter()
                .map(|(_, title, artist)| view::EditorSong { title, artist })
                .collect()
        });
        let picked = match editor.target {
            Target::NewVersion {
                song: Some(song), ..
            } if pick => self
                .editor_songs()
                .iter()
                .position(|(id, _, _)| id.0 == song),
            _ => None,
        };
        let (name, artist) = if editor.header_editable() {
            (editor.fields.title.clone(), editor.fields.artist.clone())
        } else {
            editor.header.clone()
        };
        Some(EditorData {
            title: self.tr.t(title_id),
            mode: editor.mode(),
            name,
            artist,
            version: editor.fields.version.clone(),
            hint: self.tr.t(hint_id),
            text: editor.fields.text.clone(),
            lines: editor.fields.lines,
            header_editable: editor.header_editable(),
            songs,
            picked,
            slides,
            song,
            problem,
            confirm: editor.confirm_discard,
            focus_first: editor.focus_first,
        })
    }

    /// The slides `song` makes, in the order the arrangement walks them.
    fn editor_slides(&self, song: &Song) -> Vec<view::EditorSlide> {
        let mut slides = Vec::new();
        for step in &song.arrangement {
            match *step {
                Step::Instrumental => slides.push(view::EditorSlide {
                    heading: self.tr.t("instrumental"),
                    text: String::new(),
                    note: false,
                }),
                Step::Section(index) => {
                    let Some(section) = song.sections.get(index) else {
                        continue;
                    };
                    if let Some(note) = section.note_text() {
                        let heading = if section.name.is_empty() {
                            self.tr.t("song-slide-note-heading")
                        } else {
                            section.name.clone()
                        };
                        slides.push(view::EditorSlide {
                            heading,
                            text: note,
                            note: true,
                        });
                        continue;
                    }
                    let heading = operator::section_name(&self.tr, index, section);
                    for slide in section.slides_by(song.slide_rule) {
                        slides.push(view::EditorSlide {
                            heading: heading.clone(),
                            text: slide.text,
                            note: false,
                        });
                    }
                }
            }
        }
        slides
    }

    /// Something asked the top panel to close (the red button, the dimmed area or Esc). While
    /// the sheet has its question open, that answers "keep editing"; a draft with something in it
    /// asks before it is lost. Returns whether the request was taken.
    pub(in crate::app) fn song_editor_guard_close(&mut self) -> bool {
        if self.page != Some(view::Page::SongEditor) {
            return false;
        }
        let Some(editor) = self.song_editor.as_mut() else {
            return false;
        };
        if editor.confirm_discard {
            editor.confirm_discard = false;
            return true;
        }
        if editor.is_dirty() {
            editor.confirm_discard = true;
            return true;
        }
        false
    }

    /// Applies what the sheet asked for.
    pub(in crate::app) fn apply_song_editor_intents(
        &mut self,
        intents: Vec<view::EditorIntent>,
        ctx: &egui::Context,
    ) {
        use view::EditorIntent as Intent;
        for intent in intents {
            match intent {
                Intent::PickSong(index) => self.pick_editor_song(index),
                Intent::Save => self.save_song_editor(ctx),
                Intent::DiscardYes => {
                    self.song_editor = None;
                    self.close_page();
                }
                other => {
                    let Some(editor) = self.song_editor.as_mut() else {
                        return;
                    };
                    match other {
                        Intent::Name(text) if editor.header_editable() => {
                            editor.fields.title = text;
                        }
                        Intent::Artist(text) if editor.header_editable() => {
                            editor.fields.artist = text;
                        }
                        Intent::Version(text) => editor.fields.version = text,
                        Intent::Text(text) => editor.fields.text = text,
                        Intent::Lines(lines) => {
                            editor.fields.lines = lines;
                            editor.fields.rule_touched = true;
                        }
                        Intent::DiscardNo => editor.confirm_discard = false,
                        Intent::FocusTaken => editor.focus_first = false,
                        _ => {}
                    }
                }
            }
        }
    }

    /// A song of the list of a new version. An empty text starts as a copy of the song's first
    /// version, the way "+ Versão" does.
    fn pick_editor_song(&mut self, index: usize) {
        let Some((song, title, artist)) = self.editor_songs().into_iter().nth(index) else {
            return;
        };
        let (versions, first) = {
            let library = lock_library(&self.library);
            let versions = library.versions(song).unwrap_or_default();
            let first = versions
                .first()
                .and_then(|version| library.get_version_song(version.id).ok());
            (versions, first)
        };
        let Some(editor) = self.song_editor.as_mut() else {
            return;
        };
        let Target::NewVersion { from: None, .. } = editor.target else {
            return;
        };
        editor.target = Target::NewVersion {
            song: Some(song.0),
            from: None,
        };
        editor.header = (title.clone(), artist.clone());
        editor.fields.title = title;
        editor.fields.artist = artist;
        editor.taken = versions
            .iter()
            .map(|version| version.name.clone())
            .collect();
        if editor.fields.text.is_empty()
            && let Some(first) = first
        {
            editor.fields.text = pasted_text(&first);
            editor.fields.lines = lines_of(first.slide_rule);
            editor.initial.text = editor.fields.text.clone();
            editor.initial.lines = editor.fields.lines;
            editor.base = Some(first);
        }
    }

    /// The green button: writes the library, rebuilds the song if it is live and opens the
    /// library on the song with the version chosen.
    fn save_song_editor(&mut self, ctx: &egui::Context) {
        let Some(editor) = self.song_editor.take() else {
            return;
        };
        let song = editor.song();
        if editor.problem(&self.tr, &song).is_some() {
            self.song_editor = Some(editor);
            return;
        }
        match self.write_editor(&editor, &song) {
            Ok((song_id, version)) => {
                self.close_page();
                self.reload_after_library_write(ctx, song_id);
                self.open_songs_on(song_id, version);
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                self.song_editor = Some(editor);
            }
        }
    }

    fn write_editor(
        &self,
        editor: &SongEditor,
        song: &Song,
    ) -> Result<(SongId, VersionId), LibraryError> {
        let rule = rule_of(editor.fields.lines);
        let chosen = editor.fields.rule_touched;
        let name = editor.fields.version.trim();
        let mut library = lock_library(&self.library);
        let (song_id, version) = match editor.target {
            Target::NewSong => {
                let id = library.add_song(song)?;
                let first = library
                    .versions(id)?
                    .first()
                    .map(|version| version.id)
                    .ok_or(LibraryError::NotFound)?;
                if !name.is_empty() && name != ORIGINAL_VERSION {
                    library.rename_version(first, name)?;
                }
                (id, first)
            }
            Target::NewVersion {
                song: Some(song_id),
                ..
            } => {
                let id = SongId(song_id);
                (id, library.create_version(id, name, song)?)
            }
            Target::NewVersion { song: None, .. } => return Err(LibraryError::NotFound),
            Target::Edit { version } => {
                let version = VersionId(version);
                let id = library.song_of_version(version)?;
                // The text changed, so the song is not the one the church has anymore.
                let changed = editor.fields.text != editor.initial.text;
                let unsynced = changed || self.unsynced_of(id);
                library.update_version(version, song, unsynced)?;
                if name != editor.initial.version {
                    library.rename_version(version, name)?;
                }
                (id, version)
            }
        };
        if chosen {
            library.set_version_rule(version, Some(rule))?;
        }
        Ok((song_id, version))
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::view::{EditorIntent as Intent, Topic};
    use super::*;

    fn app() -> (PatmosApp, egui::Context) {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        (app, egui::Context::default())
    }

    fn add(app: &mut PatmosApp, title: &str, text: &str) -> SongId {
        let id = lock_library(&app.library)
            .add_song(&Song::from_pasted(title, text))
            .expect("song");
        app.reload_summaries().expect("summaries");
        id
    }

    fn open(app: &mut PatmosApp, request: EditorRequest) {
        app.library_panel.editor = Some(request);
        app.floating.open_topic(Topic::Songs);
        app.open_page(view::Page::SongEditor);
        app.sync_song_editor();
    }

    fn send(app: &mut PatmosApp, ctx: &egui::Context, intents: Vec<Intent>) {
        app.apply_song_editor_intents(intents, ctx);
    }

    fn data(app: &PatmosApp) -> EditorData {
        app.song_editor_data().expect("the sheet is open")
    }

    fn type_song(app: &mut PatmosApp, ctx: &egui::Context, title: &str, text: &str) {
        send(
            app,
            ctx,
            vec![
                Intent::Name(title.to_owned()),
                Intent::Text(text.to_owned()),
            ],
        );
    }

    fn versions(app: &PatmosApp, song: SongId) -> Vec<patmos_library::SongVersion> {
        lock_library(&app.library).versions(song).expect("versions")
    }

    #[test]
    fn a_new_song_saves_with_the_rule_and_the_library_opens_on_it() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        assert!(data(&app).problem.is_some(), "no title yet");
        type_song(
            &mut app,
            &ctx,
            "Grande é o Senhor",
            "um\ndois\ntres\nquatro",
        );
        send(&mut app, &ctx, vec![Intent::Lines(3)]);
        assert!(data(&app).problem.is_none());
        assert_eq!(data(&app).slides.len(), 2, "3 lines, then 1");
        send(&mut app, &ctx, vec![Intent::Save]);
        assert_eq!(app.page, None);
        assert!(app.song_editor.is_none());
        let song = app
            .summaries
            .iter()
            .find(|summary| summary.title == "Grande é o Senhor")
            .expect("saved")
            .id;
        let version = versions(&app, song)[0].clone();
        assert_eq!(version.rule, SlideRule::Lines(3));
        assert!(version.own_rule);
        let stored = lock_library(&app.library).get_song(song).expect("song");
        assert_eq!(stored.key, "");
        assert_eq!(stored.sections.len(), 1);
        // The library opens on the song with the version chosen.
        assert_eq!(app.floating.topic(), Some(Topic::Songs));
        assert_eq!(app.library_panel.detail, Some(song));
        assert_eq!(app.marked_version(song), Some(version.id));
    }

    #[test]
    fn a_paragraph_rule_and_a_first_version_name_are_kept() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        type_song(&mut app, &ctx, "Paz", "a\nb\nc\n\nd");
        send(
            &mut app,
            &ctx,
            vec![Intent::Lines(0), Intent::Version("Cantada".into())],
        );
        assert_eq!(data(&app).slides.len(), 2, "a paragraph is one slide");
        send(&mut app, &ctx, vec![Intent::Save]);
        let song = app.summaries[0].id;
        let version = versions(&app, song)[0].clone();
        assert_eq!(version.name, "Cantada");
        assert_eq!(version.rule, SlideRule::Paragraph);
    }

    #[test]
    fn choosing_the_default_rule_by_hand_still_counts_as_chosen() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        type_song(&mut app, &ctx, "Paz", "a");
        let default = lines_of(SlideRule::default());
        send(&mut app, &ctx, vec![Intent::Lines(default), Intent::Save]);
        let song = app.summaries[0].id;
        assert!(versions(&app, song)[0].own_rule);
        open(&mut app, EditorRequest::NewSong);
        type_song(&mut app, &ctx, "Outra", "a");
        send(&mut app, &ctx, vec![Intent::Save]);
        let other = app
            .summaries
            .iter()
            .find(|s| s.title == "Outra")
            .unwrap()
            .id;
        assert!(
            !versions(&app, other)[0].own_rule,
            "untouched follows the model"
        );
    }

    #[test]
    fn the_validation_messages_are_the_ones_of_the_old_editor() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        let tr = |id: &str| app.tr.t(id);
        let (empty, bad_title) = (tr("song-error-empty-title"), tr("song-error-bad-title"));
        let bad_artist = tr("song-error-bad-artist");
        assert_eq!(data(&app).problem, Some(empty));
        send(&mut app, &ctx, vec![Intent::Name(" Paz".into())]);
        // A leading space is trimmed, so the title is fine.
        assert_eq!(data(&app).problem, None);
        send(&mut app, &ctx, vec![Intent::Name("Paz\nx".into())]);
        assert_eq!(data(&app).problem, Some(bad_title));
        send(
            &mut app,
            &ctx,
            vec![Intent::Name("Paz".into()), Intent::Artist("A\nB".into())],
        );
        assert_eq!(data(&app).problem, Some(bad_artist));
        send(&mut app, &ctx, vec![Intent::Artist(String::new())]);
        assert_eq!(data(&app).problem, None);
        let before = app.summaries.len();
        send(
            &mut app,
            &ctx,
            vec![Intent::Name(String::new()), Intent::Save],
        );
        assert_eq!(app.summaries.len(), before, "an invalid song is not saved");
        assert!(app.song_editor.is_some());
    }

    #[test]
    fn saving_from_the_editor_keeps_the_stored_key() {
        let (mut app, ctx) = app();
        let mut song = Song::from_pasted("Grande", "um\ndois");
        song.key = "G".to_owned();
        let id = lock_library(&app.library).add_song(&song).expect("song");
        app.reload_summaries().expect("summaries");
        let version = versions(&app, id)[0].id;
        open(&mut app, EditorRequest::Edit(version));
        send(
            &mut app,
            &ctx,
            vec![Intent::Text("novo um\nnovo dois".into()), Intent::Save],
        );
        let stored = lock_library(&app.library)
            .get_version_song(version)
            .expect("saved");
        assert_eq!(stored.key, "G");
        assert_eq!(stored.sections[0].lines, ["novo um", "novo dois"]);
        open(&mut app, EditorRequest::NewVersion { from: version });
        send(
            &mut app,
            &ctx,
            vec![Intent::Version("Acústica".into()), Intent::Save],
        );
        let copy = versions(&app, id)[1].id;
        let copied = lock_library(&app.library)
            .get_version_song(copy)
            .expect("copy");
        assert_eq!(copied.key, "G");
    }

    #[test]
    fn a_new_version_is_a_copy_with_a_unique_name() {
        let (mut app, ctx) = app();
        let song = add(&mut app, "Grande", "um\ndois\n\nrefrão");
        let original = versions(&app, song)[0].id;
        open(&mut app, EditorRequest::NewVersion { from: original });
        let shown = data(&app);
        assert_eq!(shown.name, "Grande");
        assert!(!shown.header_editable);
        assert!(shown.text.contains("um\ndois"));
        assert!(shown.problem.is_some(), "the version needs a name");
        send(&mut app, &ctx, vec![Intent::Version("Original".into())]);
        assert_eq!(
            data(&app).problem,
            Some(app.tr.t("song-editor-version-taken"))
        );
        send(
            &mut app,
            &ctx,
            vec![
                Intent::Version(" Acústica ".into()),
                Intent::Text("só\numa".into()),
            ],
        );
        assert!(data(&app).problem.is_none());
        send(&mut app, &ctx, vec![Intent::Save]);
        let all = versions(&app, song);
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].name, "Acústica");
        let text = lock_library(&app.library)
            .get_version_song(all[1].id)
            .expect("text");
        assert_eq!(text.title, "Grande");
        assert_eq!(text.sections[0].lines, ["só", "uma"]);
        assert_eq!(
            app.marked_version(song),
            Some(all[1].id),
            "the new one is chosen"
        );
        assert_eq!(app.library_panel.detail, Some(song));
    }

    #[test]
    fn a_copy_with_no_change_keeps_the_arrangement_of_the_version() {
        let (mut app, ctx) = app();
        let song = add(&mut app, "Grande", "um\n\ndois\n\num");
        let original = versions(&app, song)[0].id;
        let mut base = lock_library(&app.library)
            .get_version_song(original)
            .unwrap();
        base.arrangement.push(Step::Instrumental);
        lock_library(&app.library)
            .update_version(original, &base, false)
            .unwrap();
        open(&mut app, EditorRequest::NewVersion { from: original });
        send(
            &mut app,
            &ctx,
            vec![Intent::Version("Cópia".into()), Intent::Save],
        );
        let copy = versions(&app, song)[1].id;
        let stored = lock_library(&app.library).get_version_song(copy).unwrap();
        assert_eq!(stored.arrangement, base.arrangement);
        assert_eq!(stored.sections, base.sections);
    }

    #[test]
    fn a_new_version_from_the_menu_asks_which_song() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Beta", "b");
        let alpha = add(&mut app, "Alfa", "a1\na2");
        open(&mut app, EditorRequest::NewVersionPick);
        let shown = data(&app);
        let titles: Vec<&str> = shown
            .songs
            .as_ref()
            .expect("a list")
            .iter()
            .map(|song| song.title.as_str())
            .collect();
        assert_eq!(titles, ["Alfa", "Beta"]);
        assert_eq!(shown.problem, Some(app.tr.t("song-editor-need-song")));
        send(&mut app, &ctx, vec![Intent::PickSong(0)]);
        let shown = data(&app);
        assert_eq!(shown.picked, Some(0));
        assert_eq!(shown.name, "Alfa");
        assert!(
            shown.text.contains("a1\na2"),
            "starts as a copy of the first version"
        );
        send(
            &mut app,
            &ctx,
            vec![Intent::Version("Curta".into()), Intent::Save],
        );
        assert_eq!(versions(&app, alpha).len(), 2);
        assert_eq!(versions(&app, a).len(), 1);
    }

    #[test]
    fn editing_a_version_writes_it_in_place_and_rebuilds_a_live_song() {
        let (mut app, ctx) = app();
        let song = add(&mut app, "Grande", "um\ndois");
        let version = versions(&app, song)[0].id;
        lock_library(&app.library)
            .create_version(song, "Outra", &Song::from_pasted("x", "outra"))
            .unwrap();
        // The song is live from the run order.
        let item = lock_library(&app.library)
            .add_item_version(app.event.id, song, Some(version))
            .expect("item");
        app.reload_lists().expect("lists");
        app.select_item(item);
        app.go_live(item, 0, &ctx);
        assert_eq!(app.live, Some(item));
        open(&mut app, EditorRequest::Edit(version));
        let shown = data(&app);
        assert!(shown.header_editable, "the first version owns the title");
        assert_eq!(shown.version, "Original");
        send(
            &mut app,
            &ctx,
            vec![
                Intent::Name("Grande Deus".into()),
                Intent::Text("novo um\nnovo dois\nnovo três".into()),
                Intent::Version("Principal".into()),
            ],
        );
        send(&mut app, &ctx, vec![Intent::Save]);
        let stored = lock_library(&app.library)
            .get_version_song(version)
            .unwrap();
        assert_eq!(stored.title, "Grande Deus");
        assert_eq!(stored.sections[0].lines.len(), 3);
        assert_eq!(versions(&app, song)[0].name, "Principal");
        assert_eq!(versions(&app, song).len(), 2, "no new version");
        assert!(app.summaries.iter().any(|s| s.id == song && s.unsynced));
        // The live song follows the save (K31).
        assert_eq!(
            app.live_song.as_ref().map(|song| song.title.as_str()),
            Some("Grande Deus")
        );
    }

    #[test]
    fn editing_a_later_version_cannot_change_the_title() {
        let (mut app, ctx) = app();
        let song = add(&mut app, "Grande", "um");
        let second = lock_library(&app.library)
            .create_version(song, "Outra", &Song::from_pasted("x", "outra"))
            .unwrap();
        open(&mut app, EditorRequest::Edit(second));
        let shown = data(&app);
        assert!(!shown.header_editable);
        assert_eq!(shown.name, "Grande");
        send(&mut app, &ctx, vec![Intent::Name("Mudou".into())]);
        assert_eq!(data(&app).name, "Grande");
    }

    #[test]
    fn closing_a_draft_with_something_in_it_asks_first() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        assert!(
            !app.song_editor_guard_close(),
            "nothing typed closes at once"
        );
        type_song(&mut app, &ctx, "Paz", "");
        assert!(app.song_editor_guard_close(), "the first press asks");
        assert!(data(&app).confirm);
        assert!(
            app.song_editor_guard_close(),
            "a second press answers keep editing"
        );
        assert!(!data(&app).confirm);
        assert!(app.song_editor_guard_close());
        send(&mut app, &ctx, vec![Intent::DiscardYes]);
        assert_eq!(app.page, None);
        assert!(app.song_editor.is_none());
        assert!(app.summaries.is_empty(), "nothing was kept");
    }

    #[test]
    fn a_copy_nobody_changed_closes_without_asking() {
        let (mut app, ctx) = app();
        let song = add(&mut app, "Grande", "um");
        let version = versions(&app, song)[0].id;
        open(&mut app, EditorRequest::NewVersion { from: version });
        assert!(!app.song_editor_guard_close());
        send(&mut app, &ctx, vec![Intent::Version("Cópia".into())]);
        assert!(app.song_editor_guard_close());
    }

    #[test]
    fn the_draft_comes_back_after_a_restart() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let song;
        {
            let library = Library::open(&path).expect("library");
            let (mut app, _) = app_on(library);
            let ctx = egui::Context::default();
            song = add(&mut app, "Grande", "um\ndois");
            let version = versions(&app, song)[0].id;
            open(&mut app, EditorRequest::NewVersion { from: version });
            send(
                &mut app,
                &ctx,
                vec![
                    Intent::Version("Acústica".into()),
                    Intent::Text("outra letra".into()),
                    Intent::Lines(4),
                ],
            );
            app.persist_ui();
            app.flush_writes();
        }
        let library = Library::open(&path).expect("reopen");
        let (mut app, _) = app_on(library);
        assert_eq!(app.page, Some(view::Page::SongEditor));
        app.sync_song_editor();
        let shown = data(&app);
        assert_eq!(shown.version, "Acústica");
        assert_eq!(shown.text, "outra letra");
        assert_eq!(shown.lines, 4);
        assert_eq!(shown.name, "Grande");
        assert!(app.song_editor.as_ref().expect("editor").is_dirty());
        assert!(app.notice.is_none());
        // Nothing was written in the meantime.
        assert_eq!(versions(&app, song).len(), 1);
    }

    #[test]
    fn a_draft_for_a_song_that_is_gone_is_dropped_with_a_notice() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        {
            let library = Library::open(&path).expect("library");
            let (mut app, _) = app_on(library);
            let ctx = egui::Context::default();
            let song = add(&mut app, "Grande", "um");
            let version = versions(&app, song)[0].id;
            open(&mut app, EditorRequest::Edit(version));
            send(&mut app, &ctx, vec![Intent::Text("mudou".into())]);
            app.persist_ui();
            app.flush_writes();
            lock_library(&app.library)
                .delete_song(song)
                .expect("delete");
        }
        let library = Library::open(&path).expect("reopen");
        let (mut app, _) = app_on(library);
        app.sync_song_editor();
        assert_eq!(app.notice, Some(app.tr.t("recovery-draft-lost")));
        assert_eq!(data(&app).mode, view::EditorMode::NewSong);
    }

    #[test]
    fn a_one_version_song_is_edited_from_its_library_row() {
        let (mut app, _) = app();
        let song = add(&mut app, "Grande", "um\ndois");
        let version = versions(&app, song)[0].id;
        app.floating.open_topic(Topic::Songs);
        let panel = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Edit(song.0)],
            panel.as_ref(),
            &eframe::egui::Context::default(),
        );
        assert_eq!(app.page, Some(view::Page::Song));
        let (_, shown, _) = app.song_page_version().expect("the song page");
        assert_eq!(shown, version);
        assert_eq!(versions(&app, song).len(), 1);
    }

    #[test]
    fn nova_musica_opens_its_page_and_nova_versao_the_sheet() {
        let (mut app, _) = app();
        app.floating.open_topic(Topic::Songs);
        let panel = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::NewSong],
            panel.as_ref(),
            &eframe::egui::Context::default(),
        );
        assert_eq!(app.page, Some(view::Page::NewSong));
        app.sync_song_editor();
        assert!(app.song_editor.is_none());
        app.close_page();
        app.ask_editor(EditorRequest::NewVersionPick);
        app.sync_song_editor();
        assert_eq!(data(&app).mode, view::EditorMode::NewVersion);
        assert!(data(&app).songs.is_some());
    }

    #[test]
    fn the_pasted_text_of_a_song_makes_the_same_song_again() {
        let text =
            "[Verso]\num\ndois\n\n[Refrão]\n**coro**\n\nVerso 2\nlinha\n\n// todos\n\n[Refrão]";
        let song = Song::from_pasted("T", text);
        let again = Song::from_pasted("T", &pasted_text(&song));
        assert_eq!(again.sections, song.sections);
        assert_eq!(again.arrangement, song.arrangement);
    }

    /// A version with a custom label and name, an instrumental step, a note sung twice and a
    /// section the arrangement never uses.
    fn rich_song() -> Song {
        let section = |label: &str, name: &str, lines: &[&str]| patmos_core::Section {
            label: label.to_owned(),
            name: name.to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        };
        let mut song = Song::from_pasted("Grande", "");
        song.sections = vec![
            section("V1", "Verso 1", &["um", "dois"]),
            section("C", "Refrão", &["coro"]),
            section("N", "", &["// baixo"]),
            section("P", "Ponte", &["sobra"]),
        ];
        song.arrangement = vec![
            Step::Section(0),
            Step::Section(1),
            Step::Section(2),
            Step::Instrumental,
            Step::Section(1),
            Step::Section(2),
        ];
        song
    }

    #[test]
    fn changing_one_word_keeps_labels_instrumentals_notes_and_unused_sections() {
        let (mut app, ctx) = app();
        let song = rich_song();
        let id = lock_library(&app.library).add_song(&song).unwrap();
        app.reload_summaries().expect("summaries");
        let version = versions(&app, id)[0].id;
        // An item that uses the labels of the version.
        let item = lock_library(&app.library)
            .add_item_version(app.event.id, id, Some(version))
            .unwrap();
        let steps = [Step::Section(1), Step::Instrumental, Step::Section(0)];
        lock_library(&app.library)
            .set_item_arrangement(item, Some(&steps))
            .unwrap();
        open(&mut app, EditorRequest::Edit(version));
        let text = data(&app).text.clone();
        assert!(text.starts_with("Arranjo: V1 C N _ C N\n"), "{text}");
        send(
            &mut app,
            &ctx,
            vec![Intent::Text(text.replace("um", "uma"))],
        );
        let shown = data(&app);
        assert_eq!(shown.problem, None);
        assert_eq!(shown.slides.len(), 6, "the preview reads the same text");
        send(&mut app, &ctx, vec![Intent::Save]);
        let stored = lock_library(&app.library)
            .get_version_song(version)
            .unwrap();
        let mut expected = song.clone();
        expected.sections[0].lines[0] = "uma".to_owned();
        assert_eq!(stored.sections, expected.sections);
        assert_eq!(stored.arrangement, expected.arrangement);
        // Reload, edit again with no change: still the same text.
        open(&mut app, EditorRequest::Edit(version));
        assert_eq!(data(&app).text, text.replace("um", "uma"));
        app.reload_lists().expect("lists");
        let kept = app
            .items
            .iter()
            .filter_map(|run| run.as_song())
            .find(|run| run.id == item)
            .and_then(|run| run.arrangement.clone());
        assert_eq!(kept, Some(steps.to_vec()));
    }

    #[test]
    fn a_wrong_arrangement_line_uses_the_validation_line_in_both_languages() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        type_song(&mut app, &ctx, "T", "Arranjo: A B\n\n## A Refrão\nx");
        let pt = data(&app).problem.expect("a problem");
        assert!(pt.contains("\"B\"") && pt.contains("linha 1"), "{pt}");
        app.tr = crate::i18n::Tr::new("en");
        let en = data(&app).problem.expect("a problem");
        assert!(en.contains("\"B\"") && en.contains("line 1"), "{en}");
        let before = app.summaries.len();
        send(&mut app, &ctx, vec![Intent::Save]);
        assert_eq!(app.summaries.len(), before);
    }

    #[test]
    fn the_slides_follow_the_rule_and_notes_are_not_projected() {
        let (mut app, ctx) = app();
        open(&mut app, EditorRequest::NewSong);
        type_song(&mut app, &ctx, "T", "a\nb\nc\n\n// só nota\n\nz");
        send(&mut app, &ctx, vec![Intent::Lines(2)]);
        let shown = data(&app);
        let slides: Vec<(&str, bool)> = shown
            .slides
            .iter()
            .map(|slide| (slide.text.as_str(), slide.note))
            .collect();
        assert_eq!(
            slides,
            [
                ("a\nb", false),
                ("c", false),
                ("só nota", true),
                ("z", false)
            ]
        );
        assert!(shown.state().graph.is_some());
    }
}
