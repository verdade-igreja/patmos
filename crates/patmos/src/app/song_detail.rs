//! The song detail window of the new interface: the versions of the song opened
//! from the library, the lyrics of the one looked at, and which version is marked to add.
//! The drawing is `view/song_detail.rs`.
//!
//! One version of a song is marked at a time (R4): choosing another replaces the mark, choosing
//! the marked one again clears it. Opening a song with nothing marked marks its first version.
//! The marked version is `Pick::Song(song, Some(version))`; "Adicionar" adds the song on it
//! (`Library::add_item_version`, so the run-order row records the version).

use eframe::egui;
use patmos_library::{SongId, SongVersion, VersionId};

use super::library_panel::Pick;
use super::view::{self, Topic};
use super::{PatmosApp, library_notice, lock_library};
use patmos_kit::ConfirmIntent;

/// What [`PatmosApp::ask_editor`] is asked to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum EditorRequest {
    /// "Criar nova música".
    NewSong,
    /// A new version, starting as a copy of this one.
    NewVersion { from: VersionId },
    /// The text of this version.
    Edit(VersionId),
}

impl PatmosApp {
    /// Opens what was asked: a version on the song page (a new version is a copy of the one it
    /// came from), or a new song on "Nova música".
    pub(in crate::app) fn ask_editor(&mut self, request: EditorRequest) {
        match request {
            EditorRequest::Edit(version) => self.open_song_page(version),
            EditorRequest::NewVersion { from } => match self.copy_version_freely(from) {
                Ok(version) => self.open_song_page(version),
                Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
            },
            EditorRequest::NewSong => self.open_new_song(),
        }
    }
}

/// What the detail window reads from the library: the song's versions and the lyrics of the one
/// looked at. Cleared whenever either may have changed.
pub(in crate::app) struct Cache {
    song: SongId,
    versions: Vec<SongVersion>,
    looking: VersionId,
    /// The song's own look, which the slides are drawn with.
    model: Option<patmos_library::TemplateId>,
    /// The slides of the version looked at, as the song page draws them.
    slides: Vec<view::SongPageSlide>,
    /// The arrangement's steps, "Verso 1 · Refrão · …".
    arrangement: String,
}

/// A version waiting for the confirmation of "Apagar".
pub(in crate::app) struct PendingDelete {
    song: SongId,
    version: VersionId,
    name: String,
    title: String,
    /// Run-order items, in any run order, that play this version.
    uses: usize,
}

/// The detail window, copied out of the application so the view can borrow it.
pub(in crate::app) struct DetailData {
    title: String,
    /// "Artista · 12 slides".
    line: String,
    names: Vec<String>,
    looking: usize,
    arrangement: String,
    slides: Vec<view::SongPageSlide>,
    look: view::SlideLook,
    found: Option<usize>,
    rename: Option<String>,
}

impl DetailData {
    pub(in crate::app) fn state(&self) -> view::DetailState<'_> {
        view::DetailState {
            title: &self.title,
            line: &self.line,
            versions: &self.names,
            looking: self.looking,
            arrangement: &self.arrangement,
            slides: &self.slides,
            look: &self.look,
            found: self.found,
            rename: self.rename.as_deref(),
        }
    }
}

/// The first slide that has `line`.
fn slide_of_line(slides: &[view::SongPageSlide], line: &str) -> Option<usize> {
    let line = patmos_library::normalise(line);
    slides
        .iter()
        .position(|slide| patmos_library::normalise(&slide.text).contains(&line))
}

impl PatmosApp {
    /// The first version of `song`, which a pick with no version means.
    pub(in crate::app) fn first_version(&self, song: SongId) -> Option<VersionId> {
        lock_library(&self.library)
            .versions(song)
            .ok()?
            .first()
            .map(|version| version.id)
    }

    /// The version marked for `song`, with the first version standing for "none chosen".
    pub(in crate::app) fn marked_version(&self, song: SongId) -> Option<VersionId> {
        self.library_panel
            .picked
            .iter()
            .find_map(|pick| match pick {
                Pick::Song(id, version) if *id == song => {
                    Some(version.or_else(|| self.first_version(song)))
                }
                _ => None,
            })?
    }

    /// The name of the version marked for `song`, for the tag on its row.
    pub(in crate::app) fn marked_version_name(&self, song: SongId) -> Option<String> {
        let version = self.marked_version(song)?;
        let versions = lock_library(&self.library).versions(song).ok()?;
        versions
            .into_iter()
            .find(|candidate| candidate.id == version)
            .map(|candidate| candidate.name)
    }

    /// A click on a song row: the song is the one chosen (one at a time), on the version
    /// already marked for it, else its first, and it shows beside the list.
    pub(in crate::app) fn click_song(&mut self, song: SongId) {
        let version = self
            .marked_version(song)
            .or_else(|| self.first_version(song));
        let picked = &mut self.library_panel.picked;
        picked.clear();
        picked.push(Pick::Song(song, version));
        self.show_song(Some(song));
    }

    /// The song shown beside the list, on the version marked for it.
    pub(in crate::app) fn show_song(&mut self, song: Option<SongId>) {
        if self.library_panel.detail != song {
            self.library_panel.rename = None;
            self.library_panel.cache = None;
            self.library_panel.looking = None;
        }
        if let Some(marked) = song.and_then(|song| self.marked_version(song)) {
            self.library_panel.looking = Some(marked);
        }
        self.library_panel.detail = song;
    }

    /// A version pill: looks at the version and marks the song with it.
    fn choose_version(&mut self, song: SongId, version: VersionId) {
        let picked = &mut self.library_panel.picked;
        picked.clear();
        picked.push(Pick::Song(song, Some(version)));
        self.library_panel.looking = Some(version);
        self.library_panel.rename = None;
    }

    /// The song shown beside the list in Músicas, or `None` when none was clicked.
    pub(in crate::app) fn detail_data(&mut self) -> Option<DetailData> {
        let song = self.library_panel.detail;
        let open = matches!(self.floating.topic(), Some(Topic::Songs | Topic::Library));
        let Some(song) = song.filter(|_| open) else {
            self.library_panel.cache = None;
            return None;
        };
        let wanted = self.library_panel.looking;
        let valid = self.library_panel.cache.as_ref().is_some_and(|cache| {
            cache.song == song && wanted.is_none_or(|wanted| wanted == cache.looking)
        });
        if !valid {
            let cache = self.read_detail(song, wanted);
            self.library_panel.looking = cache.as_ref().map(|cache| cache.looking);
            self.library_panel.cache = cache;
        }
        let cache = self.library_panel.cache.as_ref()?;
        let summary = self.summaries.iter().find(|summary| summary.id == song);
        let artist = summary
            .map(|summary| summary.artist.clone())
            .unwrap_or_default();
        let count = self.tr.t_count("preview-slides", cache.slides.len());
        let line = if artist.is_empty() {
            count
        } else {
            format!("{artist} · {count}")
        };
        Some(DetailData {
            title: summary
                .map(|summary| summary.title.clone())
                .unwrap_or_default(),
            line,
            names: cache
                .versions
                .iter()
                .map(|version| version.name.clone())
                .collect(),
            looking: cache
                .versions
                .iter()
                .position(|version| version.id == cache.looking)
                .unwrap_or(0),
            arrangement: cache.arrangement.clone(),
            slides: cache.slides.clone(),
            look: self.slide_look(cache.model),
            found: self.library_panel.line.as_ref().and_then(|(of, line)| {
                (*of == cache.song).then(|| slide_of_line(&cache.slides, line))?
            }),
            rename: self.library_panel.rename.clone(),
        })
    }

    /// Reads the versions of `song` and the lyrics of the one to look at: `wanted` if the song
    /// still has it, else the marked one, else the first.
    fn read_detail(&self, song: SongId, wanted: Option<VersionId>) -> Option<Cache> {
        let library = lock_library(&self.library);
        let versions = match library.versions(song) {
            Ok(versions) => versions,
            Err(err) => {
                log::warn!("versions {}: {err}", song.0);
                return None;
            }
        };
        drop(library);
        let has = |id: VersionId| versions.iter().any(|version| version.id == id);
        let looking = wanted
            .filter(|id| has(*id))
            .or_else(|| self.marked_version(song).filter(|id| has(*id)))
            .or_else(|| versions.first().map(|version| version.id))?;
        let text = lock_library(&self.library).get_version_song(looking);
        let (slides, arrangement) = match text {
            Ok(text) => {
                let steps: Vec<String> = text
                    .arrangement
                    .iter()
                    .map(|step| super::song_page::step_name(&self.tr, &text, *step))
                    .collect();
                (
                    super::song_page::slides_of(&self.tr, &text),
                    steps.join(" · "),
                )
            }
            Err(err) => {
                log::warn!("version {}: {err}", looking.0);
                (Vec::new(), String::new())
            }
        };
        let model = lock_library(&self.library)
            .song_template(song)
            .ok()
            .flatten();
        Some(Cache {
            song,
            model,
            versions,
            looking,
            slides,
            arrangement,
        })
    }

    /// Applies what the detail window asked for.
    pub(in crate::app) fn apply_detail_intents(&mut self, intents: Vec<view::DetailIntent>) {
        use view::DetailIntent as Intent;
        for intent in intents {
            let (Some(song), Some(cache)) =
                (self.library_panel.detail, self.library_panel.cache.as_ref())
            else {
                return;
            };
            let looking = cache.looking;
            match intent {
                Intent::Choose(index) => {
                    if let Some(version) = cache.versions.get(index).map(|version| version.id) {
                        self.choose_version(song, version);
                    }
                }
                Intent::AddVersion => self.ask_editor(EditorRequest::NewVersion { from: looking }),
                Intent::Edit => self.ask_editor(EditorRequest::Edit(looking)),
                Intent::StartRename => {
                    let name = cache
                        .versions
                        .iter()
                        .find(|version| version.id == looking)
                        .map(|version| version.name.clone());
                    self.library_panel.rename = name;
                }
                Intent::RenameText(text) => self.library_panel.rename = Some(text),
                Intent::RenameSave => self.rename_version(looking),
                Intent::RenameCancel => self.library_panel.rename = None,
                Intent::Delete => self.ask_delete_version(song, looking),
                Intent::Export => self.export_song(song),
                Intent::DeleteSong => self.pending_delete = Some(song),
            }
        }
    }

    fn rename_version(&mut self, version: VersionId) {
        let Some(name) = self.library_panel.rename.clone() else {
            return;
        };
        let renamed = lock_library(&self.library).rename_version(version, &name);
        match renamed {
            Ok(()) => {
                self.library_panel.rename = None;
                self.library_panel.cache = None;
            }
            // An empty or taken name stays in the box, with the reason as the notice.
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// "Apagar": asks first, with how many run-order items use the version.
    pub(in crate::app) fn ask_delete_version(&mut self, song: SongId, version: VersionId) {
        let library = lock_library(&self.library);
        let uses = match library.version_run_order_uses(version) {
            Ok(uses) => uses,
            Err(err) => {
                drop(library);
                self.notice.problem(library_notice(&self.tr, &err));
                return;
            }
        };
        let name = library
            .versions(song)
            .unwrap_or_default()
            .into_iter()
            .find(|candidate| candidate.id == version)
            .map(|candidate| candidate.name)
            .unwrap_or_default();
        drop(library);
        let title = self
            .summaries
            .iter()
            .find(|summary| summary.id == song)
            .map(|summary| summary.title.clone())
            .unwrap_or_default();
        self.library_panel.delete_version = Some(PendingDelete {
            song,
            version,
            name,
            title,
            uses,
        });
    }

    pub(in crate::app) fn delete_version_modal(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.library_panel.delete_version else {
            return;
        };
        let heading = self.tr.t("version-delete-title");
        let body = self.tr.t_args(
            "version-delete-body",
            &[
                ("name", pending.name.clone()),
                ("title", pending.title.clone()),
            ],
        );
        let uses_line = self.tr.t_count("version-delete-uses", pending.uses);
        let body = format!("{body}\n\n{uses_line}");
        match super::modals::ask_delete(
            ctx,
            &self.tr,
            "delete-version",
            &heading,
            &body,
            self.ui.state.size,
        ) {
            Some(ConfirmIntent::Confirm) => self.confirm_delete_version(ctx),
            Some(ConfirmIntent::Cancel) => self.library_panel.delete_version = None,
            None => {}
        }
    }

    /// Deletes the version. Its run-order items move to the song's first remaining version
    /// (the library does that), so the mark follows to it and the live song is rebuilt.
    fn confirm_delete_version(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.library_panel.delete_version.take() else {
            return;
        };
        let song = pending.song;
        let was_marked = self.marked_version(song) == Some(pending.version);
        self.remember_run();
        let deleted = lock_library(&self.library).delete_version(pending.version);
        if let Err(err) = deleted {
            self.forget_run();
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        self.library_panel.cache = None;
        self.library_panel.looking = None;
        self.library_panel.rename = None;
        if self.plain_version_of(song) == Some(pending.version) {
            self.library_panel.plain_version = None;
        }
        if let Some(outside) = &mut self.outside
            && outside.item.version == Some(pending.version)
        {
            outside.item.version = None;
        }
        if was_marked {
            let first = self.first_version(song);
            self.library_panel
                .picked
                .retain(|pick| !matches!(pick, Pick::Song(id, _) if *id == song));
            self.library_panel.picked.push(Pick::Song(song, first));
        }
        self.refresh_song_page_versions();
        self.reload_after_library_write(ctx, song);
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::Song;
    use patmos_library::{Library, RunItem};

    use super::super::tests::app_on;
    use super::*;

    fn app() -> PatmosApp {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        app
    }

    /// A song with `extra` more versions, named "V2", "V3"…; returns the song and every version.
    fn song_with(app: &PatmosApp, extra: usize) -> (SongId, Vec<VersionId>) {
        let text = Song::from_pasted("Grande é o Senhor", "Linha um\nLinha dois");
        let mut library = lock_library(&app.library);
        let song = library.add_song(&text).expect("song");
        for n in 0..extra {
            let other = Song::from_pasted("x", &format!("Outra letra {n}"));
            library
                .create_version(song, &format!("V{}", n + 2), &other)
                .expect("version");
        }
        let versions = library
            .versions(song)
            .expect("versions")
            .iter()
            .map(|version| version.id)
            .collect();
        (song, versions)
    }

    fn open(app: &mut PatmosApp, song: SongId) {
        app.floating.open_topic(Topic::Songs);
        app.reload_summaries().expect("summaries");
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Click(song.0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
    }

    fn detail(app: &mut PatmosApp) -> DetailData {
        app.detail_data().expect("the detail window is open")
    }

    fn send(app: &mut PatmosApp, intents: Vec<view::DetailIntent>) {
        let _ = app.detail_data();
        app.apply_detail_intents(intents);
    }

    fn row_tags(app: &mut PatmosApp, song: SongId) -> Vec<String> {
        app.tags_of_row(song.0)
    }

    #[test]
    fn opening_a_song_with_nothing_marked_marks_its_first_version() {
        let mut app = app();
        let (song, versions) = song_with(&app, 2);
        open(&mut app, song);
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(song, Some(versions[0]))]
        );
        let data = detail(&mut app);
        assert_eq!(data.title, "Grande é o Senhor");
        assert_eq!(data.names, ["Original", "V2", "V3"]);
        assert_eq!(data.looking, 0);
        assert!(
            data.slides
                .iter()
                .any(|slide| slide.text.contains("Linha um")),
            "{:?}",
            data.slides
        );
        assert!(data.line.contains("slide"), "{}", data.line);
        assert!(!data.arrangement.is_empty());
        // The row shows the marked version as a tag.
        assert!(row_tags(&mut app, song).contains(&"Original".to_owned()));
    }

    #[test]
    fn another_version_replaces_the_mark_and_the_chosen_one_again_keeps_it() {
        let mut app = app();
        let (song, versions) = song_with(&app, 2);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(2)]);
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(song, Some(versions[2]))],
            "replaced, not added"
        );
        let data = detail(&mut app);
        assert_eq!(data.looking, 2);
        assert!(
            data.slides
                .iter()
                .any(|slide| slide.text.contains("Outra letra 1")),
            "{:?}",
            data.slides
        );
        assert!(row_tags(&mut app, song).contains(&"V3".to_owned()));
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked(),
            1
        );

        send(&mut app, vec![view::DetailIntent::Choose(2)]);
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(song, Some(versions[2]))],
            "a page always has the song shown chosen"
        );
        assert_eq!(detail(&mut app).looking, 2);
    }

    #[test]
    fn a_song_with_one_version_has_it_chosen_already() {
        let mut app = app();
        let (song, _) = song_with(&app, 0);
        open(&mut app, song);
        let data = detail(&mut app);
        assert_eq!(data.names, ["Original"]);
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked(),
            1
        );
    }

    #[test]
    fn the_added_row_records_the_marked_version() {
        let mut app = app();
        let (song, versions) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Add],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].version, Some(versions[1]));
        // The first version opened and added as it is chosen: the row names it too.
        open(&mut app, song);
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Add],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn the_preview_goes_with_the_page() {
        let mut app = app();
        let (song, _) = song_with(&app, 1);
        open(&mut app, song);
        assert!(app.detail_data().is_some());
        app.floating.close_topic();
        assert!(app.detail_data().is_none(), "closing the page drops it");
    }

    #[test]
    fn clicking_another_song_chooses_it_alone() {
        let mut app = app();
        let (first, _) = song_with(&app, 0);
        let (second, versions) = song_with(&app, 0);
        open(&mut app, first);
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Click(second.0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(second, Some(versions[0]))]
        );
        assert_eq!(app.library_panel.detail, Some(second));
    }

    #[test]
    fn rename_writes_the_name_and_a_taken_name_stays_in_the_box() {
        let mut app = app();
        let (song, _) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        send(&mut app, vec![view::DetailIntent::StartRename]);
        assert_eq!(detail(&mut app).rename.as_deref(), Some("V2"));
        send(
            &mut app,
            vec![
                view::DetailIntent::RenameText("Original".to_owned()),
                view::DetailIntent::RenameSave,
            ],
        );
        assert_eq!(detail(&mut app).rename.as_deref(), Some("Original"));
        assert!(app.notice.is_some(), "the reason is shown");
        send(
            &mut app,
            vec![
                view::DetailIntent::RenameText("  Curto ".to_owned()),
                view::DetailIntent::RenameSave,
            ],
        );
        let data = detail(&mut app);
        assert_eq!(data.rename, None);
        assert_eq!(data.names, ["Original", "Curto"]);
        send(&mut app, vec![view::DetailIntent::StartRename]);
        send(&mut app, vec![view::DetailIntent::RenameCancel]);
        assert_eq!(detail(&mut app).rename, None);
    }

    #[test]
    fn apagar_asks_with_the_usage_count_and_moves_the_items_to_the_first_version() {
        let mut app = app();
        let (song, versions) = song_with(&app, 1);
        {
            let mut library = lock_library(&app.library);
            library
                .add_item_version(app.event.id, song, Some(versions[1]))
                .expect("item");
            library
                .add_item_version(app.event.id, song, Some(versions[1]))
                .expect("item");
        }
        app.reload_items().expect("items");
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        send(&mut app, vec![view::DetailIntent::Delete]);
        let pending = app.library_panel.delete_version.as_ref().expect("asked");
        assert_eq!(pending.uses, 2);
        assert_eq!(pending.name, "V2");
        assert_eq!(
            lock_library(&app.library).versions(song).unwrap().len(),
            2,
            "nothing is deleted before the confirmation"
        );

        app.confirm_delete_version(&eframe::egui::Context::default());
        assert!(app.library_panel.delete_version.is_none());
        assert_eq!(lock_library(&app.library).versions(song).unwrap().len(), 1);
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert!(rows.iter().all(|row| row.version == Some(versions[0])));
        let data = detail(&mut app);
        assert_eq!(data.names, ["Original"]);
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(song, Some(versions[0]))],
            "the mark follows to the first version"
        );
    }

    #[test]
    fn a_cancelled_delete_keeps_the_version() {
        let mut app = app();
        let (song, _) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Delete]);
        assert!(app.modal_open());
        app.library_panel.delete_version = None;
        assert_eq!(lock_library(&app.library).versions(song).unwrap().len(), 2);
    }

    #[test]
    fn add_version_and_edit_open_the_song_page_on_the_version_on_screen() {
        let mut app = app();
        let (song, versions) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        send(&mut app, vec![view::DetailIntent::AddVersion]);
        assert_eq!(app.page, Some(view::Page::Song));
        let all = lock_library(&app.library).versions(song).unwrap();
        assert_eq!(all.len(), 3, "a copy of the version on screen");
        let (_, shown, _) = app.song_page_version().expect("the song page");
        assert_eq!(shown, all[2].id);
        assert_eq!(
            app.floating.topic(),
            None,
            "the library closes so the page in the centre is reachable"
        );
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        send(&mut app, vec![view::DetailIntent::Edit]);
        let (_, shown, _) = app.song_page_version().expect("the song page");
        assert_eq!(shown, versions[1]);
    }

    fn output_text(app: &PatmosApp) -> Option<String> {
        super::super::with_shared(
            &app.shared,
            |shared| match super::super::shared::current_output(shared) {
                patmos_core::OutputState::Show { text, .. } => text,
                _ => None,
            },
        )
    }

    fn show_now(app: &mut PatmosApp) {
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Plain],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        // The next frame of the closed library drops `looking`.
        let _ = app.library_data(&eframe::egui::Context::default());
    }

    #[test]
    fn show_now_and_a_click_keep_the_second_version() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let (song, versions) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        show_now(&mut app);
        app.activate_row(0, false, &ctx);
        let text = output_text(&app).expect("on air");
        assert!(
            text.contains("Outra letra 0"),
            "the second version is on air: {text}"
        );
        let row = app
            .items
            .iter()
            .find_map(RunItem::as_song)
            .expect("run-order row");
        assert_eq!(row.song, song);
        assert_eq!(row.version, Some(versions[1]), "the row keeps the version");
    }

    #[test]
    fn an_edit_after_show_now_is_written_on_the_version_shown() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let (song, versions) = song_with(&app, 1);
        let first = lock_library(&app.library)
            .get_song_at(song, Some(versions[0]))
            .expect("first");
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        show_now(&mut app);
        app.begin_slide_edit(0, &ctx);
        app.slide_edit.as_mut().expect("editing").text = "Letra corrigida".to_owned();
        assert!(app.settle_slide_edit(&ctx));
        let library = lock_library(&app.library);
        assert_eq!(
            library.get_song_at(song, Some(versions[0])).expect("first"),
            first,
            "the first version keeps its text"
        );
        assert!(
            library
                .get_song_at(song, Some(versions[1]))
                .expect("second")
                .sections[0]
                .lines
                .contains(&"Letra corrigida".to_owned())
        );
        drop(library);
        let shown = app.shown.as_ref().expect("still open");
        assert_eq!(shown.rows[0].text, "Letra corrigida", "and still shown");
    }

    #[test]
    fn show_now_of_a_song_with_one_version_still_goes_live() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let (song, _) = song_with(&app, 0);
        open(&mut app, song);
        show_now(&mut app);
        app.activate_row(0, false, &ctx);
        let text = output_text(&app).expect("on air");
        assert!(text.contains("Linha um"), "{text}");
        let row = app
            .items
            .iter()
            .find_map(RunItem::as_song)
            .expect("run-order row");
        assert_eq!(row.song, song);
    }
}
