//! Import, event, delete, arrangement and new-song modals.

use std::path::PathBuf;

use eframe::egui;
use patmos_library::{EventId, ItemId, LibraryError, SongId};

use super::view::{SizeChoice, window_metrics};
use crate::arrangement::{
    ArrangementEdit, item_arrangement, song_problem, song_with_renamed_sections,
};
use crate::i18n::Tr;
use crate::session::{Selection, deleting_ends_live, export_file_name};
use patmos_kit::{self, Confirm, ConfirmIntent, Report, ReportRow};

use super::{ArrangementDraft, DraftTarget, library_notice};
/// The "delete this?" question over the whole window: Esc and "Cancelar" keep it, the red
/// button deletes. `None` while it waits for an answer.
pub(in crate::app) fn ask_delete(
    ctx: &egui::Context,
    tr: &Tr,
    id: &str,
    title: &str,
    body: &str,
    choice: SizeChoice,
) -> Option<ConfirmIntent> {
    let metrics = window_metrics(ctx.content_rect().size(), choice);
    let yes = tr.t("delete-confirm");
    let no = tr.t("cancel");
    patmos_kit::confirm(
        ctx,
        metrics,
        id,
        Confirm {
            title,
            body,
            confirm_label: &yes,
            cancel_label: &no,
            danger: true,
        },
    )
    .intent
}

impl super::PatmosApp {
    pub(in crate::app) fn import_modal(&mut self, ctx: &egui::Context) {
        if !self.import_open {
            return;
        }
        let title = self.tr.t("import-report-title");
        let close = self.tr.t("import-close");
        let action = self.tr.t("import-open-new");
        let Some(words) = &self.import_report else {
            self.import_open = false;
            return;
        };
        let rows: Vec<ReportRow<'_>> = words
            .problems
            .iter()
            .map(|problem| ReportRow {
                text: &problem.words,
                action: problem.text.is_some().then_some(action.as_str()),
            })
            .collect();
        let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
        let (answer, opened) = patmos_kit::report(
            ctx,
            metrics,
            "import-report",
            Report {
                title: &title,
                body: &words.summary,
                rows: &rows,
                close_label: &close,
            },
        );
        if let Some(index) = opened {
            self.open_import_problem(index);
        } else if answer.intent.is_some() {
            self.import_open = false;
        }
    }

    /// "Abrir em Nova música": the page opens with the text of that file.
    pub(in crate::app) fn open_import_problem(&mut self, index: usize) {
        self.import_open = false;
        let text = self
            .import_report
            .as_ref()
            .and_then(|words| words.problems.get(index))
            .and_then(|problem| problem.text.clone());
        if let Some(text) = text {
            self.open_new_song_with(text);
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
        let mut body = self.tr.t_args("delete-song-body", &[("title", title)]);
        if crate::session::deleting_ends_live(&self.items, self.live, id) {
            body.push_str("\n\n");
            body.push_str(&self.tr.t("delete-song-on-air"));
        }
        match ask_delete(
            ctx,
            &self.tr,
            "delete-song",
            &heading,
            &body,
            self.ui.state.size,
        ) {
            Some(ConfirmIntent::Confirm) => self.confirm_delete(id, ctx),
            Some(ConfirmIntent::Cancel) => self.pending_delete = None,
            None => {}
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
        let mut body = self.tr.t_args("media-delete-body", &[("name", name)]);
        if let Some(count) = uses {
            body.push_str("\n\n");
            body.push_str(&self.tr.t_count("media-delete-uses", count));
        }
        match ask_delete(
            ctx,
            &self.tr,
            "delete-media",
            &heading,
            &body,
            self.ui.state.size,
        ) {
            Some(ConfirmIntent::Confirm) => self.confirm_delete_media(id, ctx),
            Some(ConfirmIntent::Cancel) => self.pending_delete_media = None,
            None => {}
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
        if !self.settle_slide_edit(ctx) {
            return;
        }
        self.drop_crash_offer();
        self.event = event;
        self.items = items;
        self.timing_cache.clear();
        self.run_pending = None;
        self.clear_run_undo();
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
        self.remember_run();
        let deleted = super::lock_library(&self.library).delete_song(id);
        if deleted.is_err() {
            self.forget_run();
        }
        match deleted {
            Ok(()) => {
                self.pending_delete = None;
                if let Err(err) = self.reload_lists() {
                    self.items.retain(|item| match item.as_song() {
                        Some(row) => row.song != id,
                        None => true,
                    });
                    let mut kept = std::mem::take(&mut self.summaries);
                    kept.retain(|summary| summary.id != id);
                    self.set_summaries(kept);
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
    /// A song, a background, or an announcement is on the church screen.
    pub(in crate::app) fn wall_on_air(&self) -> bool {
        self.output_on_air() || super::with_shared(&self.shared, |shared| !shared.on_air.is_empty())
    }
    /// Holds a close while something is on air. The button and the system both arrive here.
    pub(in crate::app) fn handle_close_request(&mut self, ui: &egui::Ui) {
        if !ui.input(|input| input.viewport().close_requested()) {
            return;
        }
        if self.close_allowed || !self.wall_on_air() {
            return;
        }
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.close_asked = true;
    }
    #[cfg(test)]
    pub(in crate::app) fn close_asked(&self) -> bool {
        self.close_asked
    }
    pub(in crate::app) fn allow_update_close(&mut self) {
        self.close_allowed = true;
    }
    /// `true` closes Patmos. `false` keeps it open.
    pub(in crate::app) fn answer_close(&mut self, close: bool, ctx: &egui::Context) {
        self.close_asked = false;
        if close {
            self.close_allowed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    pub(in crate::app) fn close_modal(&mut self, ctx: &egui::Context) {
        if !self.close_asked {
            return;
        }
        let title = self.tr.t("close-live-title");
        let body = self.tr.t("close-live-body");
        let yes = self.tr.t("close-live-yes");
        let no = self.tr.t("close-live-no");
        let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
        match patmos_kit::confirm(
            ctx,
            metrics,
            "close-live",
            Confirm {
                title: &title,
                body: &body,
                confirm_label: &yes,
                cancel_label: &no,
                danger: true,
            },
        )
        .intent
        {
            Some(ConfirmIntent::Confirm) => self.answer_close(true, ctx),
            Some(ConfirmIntent::Cancel) => self.answer_close(false, ctx),
            None => {}
        }
    }
    pub(in crate::app) fn export_song(&mut self, id: SongId) {
        let title = self
            .summaries
            .iter()
            .find(|summary| summary.id == id)
            .map(|summary| summary.title.clone())
            .unwrap_or_default();
        let file_name = export_file_name(&title);
        let dialog_title = self.tr.t("export-song");
        let filter_name = self.tr.t("song-file-filter");
        self.open_file_dialog(super::file_dialog::DialogRequest::ExportSong {
            id,
            title: dialog_title,
            file_name,
            filter_name,
        });
    }

    pub(in crate::app) fn apply_export_song(&mut self, id: SongId, path: Option<PathBuf>) {
        let Some(path) = path else {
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
        self.open_page(super::view::Page::Arrangement);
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
        self.remember_run();
        let saved = super::lock_library(&self.library).set_item_arrangement(item, stored);
        if let Err(err) = saved {
            self.forget_run();
            return Err(err);
        }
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
        self.remember_run();
        let restored = super::lock_library(&self.library).set_item_arrangement(item, None);
        if restored.is_err() {
            self.forget_run();
        }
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
