//! Import, event, delete, arrangement and new-song modals.

use eframe::egui;
use patmos_library::{EventId, ItemId, LibraryError, SongId};

use crate::arrangement::{
    ArrangementEdit, item_arrangement, song_problem, song_with_renamed_sections,
};
use crate::i18n::Tr;
use crate::operator::{self};
use crate::session::{Selection, deleting_ends_live, export_file_name};

use super::sidebar::clicked_hand;
use super::{ArrangementDraft, DraftTarget, library_notice};
impl super::PatmosApp {
    pub(in crate::app) fn import_modal(&mut self, ctx: &egui::Context) {
        if !self.import_open {
            return;
        }
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("import-report")).show(ctx, |ui| {
            ui.set_min_width(420.0);
            ui.label(
                egui::RichText::new(self.tr.t("import-report-title"))
                    .font(operator::bold(16.0))
                    .color(operator::TEXT),
            );
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    if let Some(text) = &self.import_text {
                        ui.label(
                            egui::RichText::new(text)
                                .size(13.0)
                                .color(operator::TEXT_SOFT),
                        );
                    }
                });
            ui.add_space(12.0);
            if ui.button(self.tr.t("import-close")).clicked() {
                close = true;
            }
        });
        if close || response.should_close() {
            self.import_open = false;
        }
    }
    pub(in crate::app) fn delete_modal(&mut self, ctx: &egui::Context) {
        let Some(id) = self.pending_delete else {
            return;
        };
        let title = self
            .summaries
            .iter()
            .find(|summary| summary.id == id)
            .map(|summary| summary.title.clone())
            .unwrap_or_default();
        let heading = self.tr.t("delete-song-title");
        let body = self.tr.t_args("delete-song-body", &[("title", title)]);
        let confirm = self.tr.t("delete-confirm");
        let cancel = self.tr.t("cancel");
        let mut do_delete = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("delete-song")).show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.label(
                egui::RichText::new(heading)
                    .font(operator::bold(16.0))
                    .color(operator::TEXT),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(body)
                    .size(13.0)
                    .color(operator::TEXT_SOFT),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if clicked_hand(ui.button(confirm)) {
                    do_delete = true;
                }
                if clicked_hand(ui.button(cancel)) {
                    close = true;
                }
            });
        });
        if do_delete {
            self.confirm_delete(id, ctx);
        } else if close || response.should_close() {
            self.pending_delete = None;
        }
    }
    pub(in crate::app) fn delete_media_modal(&mut self, ctx: &egui::Context) {
        let Some(id) = self.pending_delete_media else {
            return;
        };
        let name = self
            .media
            .iter()
            .find(|media| media.id == id)
            .map(|media| media.name.clone())
            .unwrap_or_default();
        let uses = super::lock_library(&self.library)
            .media_run_order_uses(id)
            .ok();
        let heading = self.tr.t("media-delete-title");
        let body = self.tr.t_args("media-delete-body", &[("name", name)]);
        let uses_line = uses.map(|count| self.tr.t_count("media-delete-uses", count));
        let confirm = self.tr.t("delete-confirm");
        let cancel = self.tr.t("cancel");
        let mut do_delete = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("delete-media")).show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.label(
                egui::RichText::new(heading)
                    .font(operator::bold(16.0))
                    .color(operator::TEXT),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(body)
                    .size(13.0)
                    .color(operator::TEXT_SOFT),
            );
            if let Some(uses_line) = uses_line {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(uses_line)
                        .size(13.0)
                        .color(operator::TEXT_SOFT),
                );
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if clicked_hand(ui.button(confirm)) {
                    do_delete = true;
                }
                if clicked_hand(ui.button(cancel)) {
                    close = true;
                }
            });
        });
        if do_delete {
            self.confirm_delete_media(id, ctx);
        } else if close || response.should_close() {
            self.pending_delete_media = None;
        }
    }
    /// Another event clears the selection and the background override, and fades the output
    /// to black. The event already on screen is left as it is.
    pub(in crate::app) fn switch_event(&mut self, id: EventId, ctx: &egui::Context) {
        if self.event.id == id {
            return;
        }
        let event = match super::lock_library(&self.library).event(id) {
            Ok(event) => event,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        };
        let items = match super::lock_library(&self.library).run_order(event.id) {
            Ok(items) => items,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                return;
            }
        };
        self.event = event;
        self.items = items;
        self.run_pending = None;
        self.reload_run_meta();
        self.selection = None;
        self.shown = None;
        self.preview = None;
        self.background_override = None;
        if let Err(err) = self.refresh_media() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        if let Err(err) = self.reload_templates() {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.end_live(ctx);
    }
    fn confirm_delete(&mut self, id: SongId, ctx: &egui::Context) {
        let ends = deleting_ends_live(&self.items, self.live, id);
        let deleted = super::lock_library(&self.library).delete_song(id);
        match deleted {
            Ok(()) => {
                self.pending_delete = None;
                if let Err(err) = self.reload_lists() {
                    self.items.retain(|item| match item.as_song() {
                        Some(row) => row.song != id,
                        None => true,
                    });
                    self.summaries.retain(|summary| summary.id != id);
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.settle_selection();
                if ends {
                    self.end_live(ctx);
                }
            }
            Err(err) => {
                self.pending_delete = None;
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
    pub(in crate::app) fn export_song(&mut self, id: SongId) {
        let title = self
            .summaries
            .iter()
            .find(|summary| summary.id == id)
            .map(|summary| summary.title.clone())
            .unwrap_or_default();
        let name = export_file_name(&title);
        let Some(path) = rfd::FileDialog::new()
            .set_title(self.tr.t("export-song"))
            .set_file_name(name)
            .add_filter(self.tr.t("song-file-filter"), &["txt"])
            .save_file()
        else {
            return;
        };
        match super::lock_library(&self.library).export_song(id, &path) {
            Ok(()) => {
                self.notice = Some(
                    self.tr
                        .t_args("notice-exported", &[("file", path.display().to_string())]),
                );
            }
            Err(err) => {
                self.notice = Some(
                    self.tr
                        .t_args("notice-export-failed", &[("error", err.to_string())]),
                );
            }
        }
    }
    pub(in crate::app) fn open_arrangement(&mut self) {
        let (Some(selection), Some(shown)) = (self.selection, self.shown.clone()) else {
            return;
        };
        let target = match selection {
            Selection::Song(id) => DraftTarget::Song(id),
            Selection::Item(item) => {
                let Some(song) = self.items.iter().find_map(|row| {
                    row.as_song()
                        .filter(|song| song.id == item)
                        .map(|song| song.song)
                }) else {
                    self.notice = Some(self.tr.t("notice-song"));
                    return;
                };
                DraftTarget::Item { item, song }
            }
        };
        let edit = ArrangementEdit::from_song(&shown.song, &shown.arrangement);
        self.arrangement = Some(ArrangementDraft {
            target,
            base: shown.song,
            edit,
            adding: false,
        });
        self.floating.open_sheet(super::view::Sheet::Arrangement);
    }
    pub(in crate::app) fn save_arrangement(&mut self, ctx: &egui::Context) {
        let Some(draft) = self.arrangement.take() else {
            return;
        };
        let song = draft.edit.to_song(
            &draft.base.title,
            &draft.base.artist,
            &draft.base.key,
            &draft.base.extra,
        );
        if song.validate().is_err() {
            self.arrangement = Some(draft);
            return;
        }
        let saved = match draft.target {
            DraftTarget::Song(id) => {
                let unsynced = self.unsynced_of(id);
                super::lock_library(&self.library)
                    .update_song(id, &song, unsynced)
                    .map(|()| id)
            }
            DraftTarget::Item { item, song } => self.save_item_arrangement(&draft, item, song),
        };
        match saved {
            Ok(id) => self.reload_after_library_write(ctx, id),
            Err(err) => {
                self.arrangement = Some(draft);
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
    /// Writes a renamed song first, then the item's own steps.
    ///
    /// `update_song` rewrites stored arrangements when labels change. Setting the item
    /// afterwards leaves this item on the steps the operator just edited, or on `NULL`
    /// when those steps are still the song's arrangement.
    fn save_item_arrangement(
        &mut self,
        draft: &ArrangementDraft,
        item: ItemId,
        song: SongId,
    ) -> Result<SongId, LibraryError> {
        if let Some(renamed) = song_with_renamed_sections(&draft.base, &draft.edit) {
            let version = self.selected_version();
            super::lock_library(&self.library).update_song_at(
                song,
                version,
                &renamed,
                self.unsynced_of(song),
            )?;
        }
        let stored = item_arrangement(&draft.base.arrangement, &draft.edit.steps);
        super::lock_library(&self.library).set_item_arrangement(item, stored)?;
        Ok(song)
    }
    /// "Restaurar" drops the item's own arrangement. Unsaved label edits are discarded
    /// with the dialog, the same as Cancel.
    pub(in crate::app) fn restore_arrangement(&mut self, ctx: &egui::Context) {
        let Some(draft) = self.arrangement.take() else {
            return;
        };
        let DraftTarget::Item { item, song } = draft.target else {
            self.arrangement = Some(draft);
            return;
        };
        let restored = super::lock_library(&self.library).set_item_arrangement(item, None);
        match restored {
            Ok(()) => self.reload_after_library_write(ctx, song),
            Err(err) => {
                self.arrangement = Some(draft);
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
}
pub(in crate::app) fn song_problem_text(tr: &Tr, error: &patmos_core::SongError) -> String {
    let problem = song_problem(error);
    tr.t_args(problem.id, &problem.args)
}
