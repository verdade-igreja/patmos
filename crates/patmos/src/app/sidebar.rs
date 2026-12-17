//! Selecting and moving run-order items, importing songs, template assignment and the run item labels.

mod media;

use std::path::PathBuf;

use eframe::egui;
use patmos_library::{ImportMode, ItemId, LibraryError, RunItem, SongId, TemplateId};

use crate::session::{Selection, import_and_report, removing_ends_live};

use super::library_notice;

impl super::PatmosApp {
    pub(in crate::app) fn select_song(&mut self, id: SongId) {
        self.selection = Some(Selection::Song(id));
        self.load_song(id, None, None);
    }
    pub(in crate::app) fn select_item(&mut self, id: ItemId) {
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
        let report = import_and_report(
            &mut super::lock_library(&self.library),
            &dir,
            ImportMode::SkipExisting,
            &self.tr,
        );
        match report {
            Ok(report) => {
                self.notice = report.lines().next().map(str::to_owned);
                self.import_text = Some(report);
                self.import_open = true;
                if let Err(err) = self.reload_summaries() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => {
                self.notice = Some(
                    self.tr
                        .t_args("import-unreadable", &[("error", err.to_string())]),
                );
            }
        }
    }
    pub(in crate::app) fn move_item(&mut self, id: ItemId, to: usize) {
        let moved = super::lock_library(&self.library).move_item(id, to);
        match moved {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }
    pub(in crate::app) fn remove_item(&mut self, id: ItemId, ctx: &egui::Context) {
        let ends = removing_ends_live(self.live, id);
        let removed = super::lock_library(&self.library).remove_item(id);
        match removed {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.items.retain(|item| item.id() != id);
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.settle_selection();
                if ends {
                    self.end_live(ctx);
                }
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }
    pub(in crate::app) fn assign_item_template(
        &mut self,
        item: ItemId,
        template: Option<TemplateId>,
    ) {
        let result = super::lock_library(&self.library).set_item_template(item, template);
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
