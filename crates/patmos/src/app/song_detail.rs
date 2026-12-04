//! The song detail window of the new interface: the versions of the song opened
//! from the library, the lyrics of the one looked at, and which version is marked to add.
//! The drawing is `view/song_detail.rs`.
//!
//! One version of a song is marked at a time (R4): choosing another replaces the mark, choosing
//! the marked one again clears it. Opening a song with nothing marked marks its first version.
//! The marked version is `Pick::Song(song, Some(version))`; "Adicionar" adds the song on it
//! (`Library::add_item_version`, so the run-order row records the version).

use eframe::egui;
use patmos_core::Song;
use patmos_library::{SongId, SongVersion, VersionId};

use super::library_panel::Pick;
use super::view::{self, Topic};
use super::{PatmosApp, library_notice, lock_library};
use crate::operator;

/// What the song editor sheet is asked for. The request waits in the panel state until the sheet
/// (`song_editor.rs`) takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum EditorRequest {
    /// "Criar nova música".
    NewSong,
    /// "Criar nova versão" from the menu: the editor asks which song.
    NewVersionPick,
    /// A new version, starting as a copy of this one.
    NewVersion { from: VersionId },
    /// The text of this version.
    Edit(VersionId),
}

/// What the detail window reads from the library: the song's versions and the lyrics of the one
/// looked at. Cleared whenever either may have changed.
pub(in crate::app) struct Cache {
    song: SongId,
    versions: Vec<SongVersion>,
    looking: VersionId,
    lyrics: String,
}

/// A version waiting for the confirmation of "Apagar".
pub(in crate::app) struct PendingDelete {
    version: VersionId,
    name: String,
    title: String,
    /// Run-order items, in any run order, that play this version.
    uses: usize,
}

/// The detail window, copied out of the application so the view can borrow it.
pub(in crate::app) struct DetailData {
    title: String,
    artist: String,
    names: Vec<String>,
    chosen: Option<usize>,
    looking: usize,
    lyrics: String,
    rename: Option<String>,
}

impl DetailData {
    pub(in crate::app) fn state(&self) -> view::DetailState<'_> {
        view::DetailState {
            title: &self.title,
            artist: &self.artist,
            versions: &self.names,
            chosen: self.chosen,
            looking: self.looking,
            lyrics: &self.lyrics,
            rename: self.rename.as_deref(),
        }
    }
}

/// The lyrics as plain lines: each section under its name, a blank line between sections.
/// Markup markers are dropped, `--` slide breaks are left out and `//` notes stay as written.
fn lyrics_text(tr: &crate::i18n::Tr, song: &Song) -> String {
    let mut blocks = Vec::new();
    for (index, section) in song.sections.iter().enumerate() {
        let name = if section.name.is_empty() {
            tr.t_args("section-default-name", &[("n", (index + 1).to_string())])
        } else {
            section.name.clone()
        };
        let mut block = vec![name];
        block.extend(
            section
                .lines
                .iter()
                .filter(|line| line.as_str() != "--")
                .map(|line| patmos_core::plain(line)),
        );
        blocks.push(block.join("\n"));
    }
    blocks.join("\n\n")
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

    /// A click on a song row: marks its first version when nothing is marked and opens the
    /// detail window; a second click while that window is open unmarks the song.
    pub(in crate::app) fn click_song(&mut self, song: SongId) {
        let first = self.first_version(song);
        let open = self.floating.detail() && self.library_panel.detail == Some(song);
        let picked = &mut self.library_panel.picked;
        let at = picked
            .iter()
            .position(|pick| matches!(pick, Pick::Song(id, _) if *id == song));
        match at {
            Some(at) if open => {
                picked.remove(at);
            }
            Some(_) => {}
            None => picked.push(Pick::Song(song, first)),
        }
        if self.library_panel.detail != Some(song) {
            self.library_panel.rename = None;
            self.library_panel.cache = None;
            self.library_panel.looking = None;
        }
        if let Some(marked) = self.marked_version(song) {
            self.library_panel.looking = Some(marked);
        }
        self.library_panel.detail = Some(song);
        self.floating.open_detail();
    }

    /// A version button: looks at the version and marks the song with it. Another version
    /// replaces the mark; the marked one again clears it.
    fn choose_version(&mut self, song: SongId, version: VersionId) {
        let same = self.marked_version(song) == Some(version);
        let picked = &mut self.library_panel.picked;
        picked.retain(|pick| !matches!(pick, Pick::Song(id, _) if *id == song));
        if !same {
            picked.push(Pick::Song(song, Some(version)));
        }
        self.library_panel.looking = Some(version);
        self.library_panel.rename = None;
    }

    /// What the detail window shows, or `None` when it is closed.
    pub(in crate::app) fn detail_data(&mut self) -> Option<DetailData> {
        let song = self.library_panel.detail;
        let open = self.floating.detail() && self.floating.topic() == Some(Topic::Songs);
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
        let marked = self.marked_version(song);
        Some(DetailData {
            title: summary
                .map(|summary| summary.title.clone())
                .unwrap_or_default(),
            artist: summary
                .map(|summary| summary.artist.clone())
                .unwrap_or_default(),
            names: cache
                .versions
                .iter()
                .map(|version| version.name.clone())
                .collect(),
            chosen: cache
                .versions
                .iter()
                .position(|version| Some(version.id) == marked),
            looking: cache
                .versions
                .iter()
                .position(|version| version.id == cache.looking)
                .unwrap_or(0),
            lyrics: cache.lyrics.clone(),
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
        let lyrics = match text {
            Ok(text) => lyrics_text(&self.tr, &text),
            Err(err) => {
                log::warn!("version {}: {err}", looking.0);
                String::new()
            }
        };
        Some(Cache {
            song,
            versions,
            looking,
            lyrics,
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
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// "Apagar": asks first, with how many run-order items use the version.
    fn ask_delete_version(&mut self, song: SongId, version: VersionId) {
        let library = lock_library(&self.library);
        let uses = match library.version_run_order_uses(version) {
            Ok(uses) => uses,
            Err(err) => {
                drop(library);
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        };
        drop(library);
        let name = self
            .library_panel
            .cache
            .as_ref()
            .and_then(|cache| {
                cache
                    .versions
                    .iter()
                    .find(|candidate| candidate.id == version)
            })
            .map(|candidate| candidate.name.clone())
            .unwrap_or_default();
        let title = self
            .summaries
            .iter()
            .find(|summary| summary.id == song)
            .map(|summary| summary.title.clone())
            .unwrap_or_default();
        self.library_panel.delete_version = Some(PendingDelete {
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
        let confirm = self.tr.t("delete-confirm");
        let cancel = self.tr.t("cancel");
        let mut do_delete = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("delete-version")).show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.label(
                egui::RichText::new(heading)
                    .font(operator::bold(16.0))
                    .color(operator::TEXT),
            );
            ui.add_space(8.0);
            for line in [body, uses_line] {
                ui.label(
                    egui::RichText::new(line)
                        .size(13.0)
                        .color(operator::TEXT_SOFT),
                );
                ui.add_space(8.0);
            }
            ui.horizontal(|ui| {
                if super::sidebar::clicked_hand(ui.button(confirm)) {
                    do_delete = true;
                }
                if super::sidebar::clicked_hand(ui.button(cancel)) {
                    close = true;
                }
            });
        });
        if do_delete {
            self.confirm_delete_version(ctx);
        } else if close || response.should_close() {
            self.library_panel.delete_version = None;
        }
    }

    /// Deletes the version. Its run-order items move to the song's first remaining version
    /// (the library does that), so the mark follows to it and the live song is rebuilt.
    fn confirm_delete_version(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.library_panel.delete_version.take() else {
            return;
        };
        let Some(song) = self.library_panel.detail else {
            return;
        };
        let was_marked = self.marked_version(song) == Some(pending.version);
        let deleted = lock_library(&self.library).delete_version(pending.version);
        if let Err(err) = deleted {
            self.notice = Some(library_notice(&self.tr, &err));
            return;
        }
        self.library_panel.cache = None;
        self.library_panel.looking = None;
        self.library_panel.rename = None;
        if was_marked {
            let first = self.first_version(song);
            self.library_panel
                .picked
                .retain(|pick| !matches!(pick, Pick::Song(id, _) if *id == song));
            self.library_panel.picked.push(Pick::Song(song, first));
        }
        self.reload_after_library_write(ctx, song);
    }
}

#[cfg(test)]
mod tests {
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
        let data = app.library_data();
        app.apply_library_intents(vec![view::LibraryIntent::Click(song.0)], data.as_ref());
    }

    fn detail(app: &mut PatmosApp) -> DetailData {
        app.detail_data().expect("the detail window is open")
    }

    fn send(app: &mut PatmosApp, intents: Vec<view::DetailIntent>) {
        let _ = app.detail_data();
        app.apply_detail_intents(intents);
    }

    fn row_tags(app: &mut PatmosApp, song: SongId) -> Vec<String> {
        app.library_data().expect("library panel").tags_of(song.0)
    }

    #[test]
    fn opening_a_song_with_nothing_marked_marks_its_first_version() {
        let mut app = app();
        let (song, versions) = song_with(&app, 2);
        open(&mut app, song);
        assert!(app.floating.detail());
        assert_eq!(
            app.library_panel.picked,
            [Pick::Song(song, Some(versions[0]))]
        );
        let data = detail(&mut app);
        assert_eq!(data.title, "Grande é o Senhor");
        assert_eq!(data.names, ["Original", "V2", "V3"]);
        assert_eq!(data.chosen, Some(0));
        assert_eq!(data.looking, 0);
        assert!(
            data.lyrics.contains("Linha um\nLinha dois"),
            "{}",
            data.lyrics
        );
        // The row shows the marked version as a tag.
        assert!(row_tags(&mut app, song).contains(&"Original".to_owned()));
    }

    #[test]
    fn another_version_replaces_the_mark_and_the_chosen_one_again_unmarks() {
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
        assert_eq!(data.chosen, Some(2));
        assert_eq!(data.looking, 2);
        assert!(data.lyrics.contains("Outra letra 1"), "{}", data.lyrics);
        assert!(row_tags(&mut app, song).contains(&"V3".to_owned()));
        assert_eq!(app.library_data().unwrap().marked(), 1);

        send(&mut app, vec![view::DetailIntent::Choose(2)]);
        assert!(
            app.library_panel.picked.is_empty(),
            "the chosen one unmarks"
        );
        let data = detail(&mut app);
        assert_eq!(data.chosen, None);
        assert_eq!(data.looking, 2, "the window keeps looking at it");
        assert_eq!(app.library_data().unwrap().marked(), 0);
    }

    #[test]
    fn a_song_with_one_version_has_it_chosen_already() {
        let mut app = app();
        let (song, _) = song_with(&app, 0);
        open(&mut app, song);
        let data = detail(&mut app);
        assert_eq!(data.names, ["Original"]);
        assert_eq!(data.chosen, Some(0));
        assert_eq!(app.library_data().unwrap().marked(), 1);
    }

    #[test]
    fn the_added_row_records_the_marked_version() {
        let mut app = app();
        let (song, versions) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        let data = app.library_data();
        app.apply_library_intents(vec![view::LibraryIntent::Add], data.as_ref());
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].version, Some(versions[1]));
        // The first version opened and added as it is chosen: the row names it too.
        open(&mut app, song);
        let data = app.library_data();
        app.apply_library_intents(vec![view::LibraryIntent::Add], data.as_ref());
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn the_detail_window_closes_with_the_panel_and_with_its_own_button() {
        let mut app = app();
        let (song, _) = song_with(&app, 1);
        open(&mut app, song);
        assert!(app.detail_data().is_some());
        app.floating
            .apply(view::FloatingIntent::Close(view::Layer::Detail));
        assert!(!app.floating.detail());
        assert!(app.floating.topic().is_some(), "the panel stays");
        assert!(app.detail_data().is_none());

        open(&mut app, song);
        assert!(app.floating.detail());
        app.floating
            .apply(view::FloatingIntent::Close(view::Layer::Topic));
        assert!(!app.floating.detail(), "closing the panel closes it");
        assert!(app.detail_data().is_none());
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

        app.confirm_delete_version(&egui::Context::default());
        assert!(app.library_panel.delete_version.is_none());
        assert_eq!(lock_library(&app.library).versions(song).unwrap().len(), 1);
        let rows: Vec<_> = app.items.iter().filter_map(RunItem::as_song).collect();
        assert!(rows.iter().all(|row| row.version == Some(versions[0])));
        let data = detail(&mut app);
        assert_eq!(data.names, ["Original"]);
        assert_eq!(
            data.chosen,
            Some(0),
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
    fn add_version_and_edit_ask_the_song_editor_for_the_version_on_screen() {
        let mut app = app();
        let (song, versions) = song_with(&app, 1);
        open(&mut app, song);
        send(&mut app, vec![view::DetailIntent::Choose(1)]);
        send(&mut app, vec![view::DetailIntent::AddVersion]);
        assert_eq!(
            app.library_panel.editor,
            Some(EditorRequest::NewVersion { from: versions[1] })
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Song));
        assert!(
            app.floating.detail(),
            "the detail window stays under the sheet"
        );
        send(&mut app, vec![view::DetailIntent::Edit]);
        assert_eq!(
            app.library_panel.editor,
            Some(EditorRequest::Edit(versions[1]))
        );
    }

    #[test]
    fn the_lyrics_read_plain_with_section_names_and_without_breaks() {
        let tr = crate::i18n::Tr::new("pt-BR");
        let song = Song::from_pasted("T", "**Santo** é\n\nSegundo bloco");
        let text = lyrics_text(&tr, &song);
        assert!(text.contains("Santo é"), "{text}");
        assert!(!text.contains("**"));
        assert!(!text.contains("--"));
        assert_eq!(text.matches("\n\n").count(), song.sections.len() - 1);
    }
}
