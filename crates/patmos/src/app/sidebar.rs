//! Selecting and moving run-order items, importing songs, template assignment and the run item labels.

pub(in crate::app) mod media;

use std::path::PathBuf;

use eframe::egui;
use patmos_library::{ItemId, LibraryError, RunItem, SongId, TemplateId};

use crate::session::Selection;

use super::library_notice;

impl super::PatmosApp {
    pub(in crate::app) fn select_song(&mut self, id: SongId) {
        self.library_panel.plain_version = None;
        self.selection = Some(Selection::Song(id));
        self.load_song(id, None, None);
    }
    pub(in crate::app) fn select_item(&mut self, id: ItemId) {
        self.library_panel.plain_version = None;
        self.selection = Some(Selection::Item(id));
        let Some(item) = self.items.iter().find(|item| item.id() == id).cloned() else {
            self.shown = None;
            self.preview = None;
            self.slide_edit = None;
            self.notice = Some(self.tr.t("notice-song"));
            return;
        };
        let Some(song) = item.as_song() else {
            // A video or deck row selects, and does not open slides.
            self.shown = None;
            self.preview = None;
            self.slide_edit = None;
            return;
        };
        self.load_song(song.song, song.version, song.arrangement.clone());
    }
    /// `false` when the run order refused the song. The notice says why.
    pub(in crate::app) fn append_song(&mut self, song: SongId) -> bool {
        self.remember_run();
        let items = self.items.clone();
        self.open_section(None, &items);
        let added = self.append_song_now(song);
        if !added {
            self.forget_run();
        }
        added
    }

    /// Adds the song without a new undo step. The caller recorded the run order once.
    pub(in crate::app) fn append_song_now(&mut self, song: SongId) -> bool {
        let added = super::lock_library(&self.library).add_item(self.event.id, song);
        match added {
            Ok(_) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                true
            }
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                false
            }
        }
    }
    pub(in crate::app) fn import_picked_folder(&mut self) {
        let title = self.tr.t("import-folder");
        self.open_file_dialog(super::file_dialog::DialogRequest::ImportFolder { title });
    }

    pub(in crate::app) fn apply_import_folder(&mut self, dir: Option<PathBuf>) {
        let Some(dir) = dir else {
            return;
        };
        self.import_songs(vec![dir]);
    }
    pub(in crate::app) fn move_item(&mut self, id: ItemId, to: usize) {
        self.remember_run();
        let moved = super::lock_library(&self.library).move_item(id, to);
        match moved {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => {
                self.forget_run();
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
    pub(in crate::app) fn remove_item(&mut self, id: ItemId, ctx: &egui::Context) {
        let name = self.run_item_name(id);
        // An item of a fixed section leaves every run order: the section is one and the same.
        let left = if super::run_fixed::fixed_of(&self.items, id).is_some_and(|head| head != id) {
            self.tr.t_args("run-removed-everywhere", &[("name", name)])
        } else {
            self.run_left(name)
        };
        self.remove_items(&[id], left, ctx);
    }
    /// What the notice says after `name` left the run order.
    pub(in crate::app) fn run_left(&self, name: String) -> String {
        self.tr.t_args("run-removed", &[("name", name)])
    }
    /// Removes rows of the run order in one step. `left` is the notice that offers "Desfazer".
    pub(in crate::app) fn remove_items(
        &mut self,
        ids: &[ItemId],
        left: String,
        ctx: &egui::Context,
    ) {
        self.remember_run();
        let removed = super::lock_library(&self.library).remove_items(ids);
        match removed {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.items.retain(|item| !ids.contains(&item.id()));
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.left_the_run_order(ctx);
                self.offer_run_undo(left);
            }
            Err(err) => {
                self.forget_run();
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
    /// After rows left the open run order: what they had on air ends, and what offered or
    /// showed them lets go.
    pub(in crate::app) fn left_the_run_order(&mut self, ctx: &egui::Context) {
        let gone = |id: ItemId| !self.items.iter().any(|item| item.id() == id);
        // A song outside the run order stays on air whatever the run order becomes.
        let ends = self
            .live
            .is_some_and(|live| live.outside_song().is_none() && gone(live));
        if (self.crash.as_ref())
            .is_some_and(|offer| offer.item.outside_song().is_none() && gone(offer.item))
        {
            self.drop_crash_offer();
        }
        self.settle_selection();
        if ends {
            self.end_live(ctx);
        }
    }
    pub(in crate::app) fn assign_item_template(
        &mut self,
        item: ItemId,
        template: Option<TemplateId>,
    ) {
        self.remember_run();
        let result = super::lock_library(&self.library).set_item_template(item, template);
        if result.is_err() {
            self.forget_run();
        }
        self.store_template_assignment(result);
    }
    /// The song's default text model. `None` follows the run order's.
    pub(in crate::app) fn assign_song_template(
        &mut self,
        song: SongId,
        template: Option<TemplateId>,
    ) {
        let result = super::lock_library(&self.library).set_song_template(song, template);
        self.store_template_assignment(result);
    }
    fn store_template_assignment(&mut self, result: Result<(), LibraryError>) {
        match result {
            Ok(()) => {
                if let Err(err) = self.reload_templates() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }
}

/// A mark drawn in front of a video or deck title. Song rows have none.
#[derive(Clone, Copy)]
pub(in crate::app) enum RunMark {
    Video,
    Deck,
}

pub(in crate::app) fn run_item_label(
    app: &super::PatmosApp,
    item: &RunItem,
) -> (String, Option<RunMark>) {
    match item {
        RunItem::Song(song) => {
            let title = app
                .summaries
                .iter()
                .find(|summary| summary.id == song.song)
                .map(|summary| summary.title.clone())
                .unwrap_or_else(|| app.tr.t("notice-song"));
            (title, None)
        }
        RunItem::Video(video) => {
            let title = app
                .media
                .iter()
                .find(|media| media.id == video.media)
                .map(|media| media.name.clone())
                .unwrap_or_else(|| app.tr.t("run-item-video"));
            (title, Some(RunMark::Video))
        }
        RunItem::Deck(deck) => {
            let title = if deck.name.is_empty() {
                app.tr.t("run-item-deck")
            } else {
                deck.name.clone()
            };
            (title, Some(RunMark::Deck))
        }
        // Images and the other kinds are plain rows.
        RunItem::Image(image) => {
            let title = app
                .media
                .iter()
                .find(|media| media.id == image.media)
                .map(|media| media.name.clone())
                .unwrap_or_else(|| app.tr.t("run-item-image"));
            (title, Some(RunMark::Deck))
        }
        RunItem::Section(section) => (section.name.clone(), None),
        // The sheet's library, so a renamed announcement is renamed in the run order too.
        RunItem::Announcement(item) => (
            app.announce
                .name_of(item.announcement)
                .map_or_else(|| app.tr.t("run-item-announcement"), str::to_owned),
            None,
        ),
    }
}
