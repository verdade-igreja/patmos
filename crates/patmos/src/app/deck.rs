//! Creating a deck, and the edits that call [`Library::update_deck`].
//!
//! Picking files happens before the library lock. Decoding for the output stays on the background
//! pump; this module only imports and writes the run-order row.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;
use patmos_core::Encaixe;
use patmos_library::{DeckItem, ItemId, RunItem};

use crate::deck::{
    ImagePick, deck_name_from_file, deck_name_from_folder, gather_folder, gather_paths,
};

use super::imports::{After, Batch};
use super::live::Live;
use super::shared::{retarget, with_shared};
use super::view::window_metrics;
use super::{PatmosApp, library_notice, lock_library};

fn is_video_file(path: &std::path::Path) -> bool {
    if crate::deck::is_image_file(path) {
        return false;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            crate::media::MEDIA_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(ext))
        })
}

/// Rename, or a custom auto-mode interval, open in a small dialog.
#[derive(Clone, Debug)]
pub(in crate::app) enum DeckPrompt {
    Rename {
        item: ItemId,
        name: String,
    },
    RenameLibrary {
        deck: patmos_library::DeckId,
        name: String,
    },
    Interval {
        item: ItemId,
        seconds: String,
    },
}

/// The fit every image shares. `None` when they differ, or there is none.
pub(in crate::app) fn shared_fit(fits: &[Encaixe]) -> Option<Encaixe> {
    let first = *fits.first()?;
    fits.iter().all(|fit| *fit == first).then_some(first)
}

impl PatmosApp {
    pub(in crate::app) fn deck_by_id(&self, id: ItemId) -> Option<&DeckItem> {
        self.rows().find_map(|item| match item {
            RunItem::Deck(deck) if deck.id == id => Some(deck),
            _ => None,
        })
    }

    pub(in crate::app) fn selected_deck(&self) -> Option<DeckItem> {
        let id = self.selection_item()?;
        self.deck_by_id(id).cloned()
    }

    /// The selected run-order item as a deck: a deck itself, or a single image as a deck of one.
    pub(in crate::app) fn selected_deck_or_image(&self) -> Option<DeckItem> {
        self.deck_or_image(self.selection_item()?)
    }

    /// The run-order item `id` as a deck: a deck itself, or a single image as a deck of one.
    pub(in crate::app) fn deck_or_image(&self, id: ItemId) -> Option<DeckItem> {
        self.rows().find_map(|item| match item {
            RunItem::Deck(deck) if deck.id == id => Some(deck.clone()),
            RunItem::Image(image) if image.id == id => Some(DeckItem {
                id: image.id,
                deck: patmos_library::DeckId(0),
                name: String::new(),
                images: vec![image.media],
                fits: vec![self.encaixe_of_media(image.media).0],
                interval_ms: None,
                looping: false,
            }),
            _ => None,
        })
    }

    /// `None` when nothing live is a deck. The inner `Option` is the deck's interval.
    pub(in crate::app) fn live_deck_interval(&self) -> Option<Option<u32>> {
        let id = self.live?;
        self.deck_by_id(id).map(|deck| deck.interval_ms)
    }

    /// The same picker as a new deck. The choice is appended to `item`.
    pub(in crate::app) fn add_deck_images(&mut self, item: ItemId) {
        let title = self.tr.t("deck-pick-files");
        let filter_name = self.tr.t("deck-file-filter");
        self.open_file_dialog(super::file_dialog::DialogRequest::AppendDeckImages {
            item,
            title,
            filter_name,
        });
    }

    pub(in crate::app) fn new_deck_from_files(&mut self) {
        let title = self.tr.t("deck-pick-files");
        let filter_name = self.tr.t("deck-file-filter");
        let target = self.library_target;
        self.open_file_dialog(super::file_dialog::DialogRequest::DeckFiles {
            title,
            filter_name,
            target,
        });
    }

    pub(in crate::app) fn apply_deck_files(
        &mut self,
        paths: Option<Vec<PathBuf>>,
        target: Option<ItemId>,
    ) {
        let Some(paths) = paths else {
            return;
        };
        let pick = gather_paths(&paths);
        let name = pick
            .images
            .first()
            .map(|path| deck_name_from_file(path))
            .unwrap_or_default();
        self.install_picked_deck(name, pick, target);
    }

    pub(in crate::app) fn new_deck_from_folder(&mut self) {
        let title = self.tr.t("deck-pick-folder");
        let target = self.library_target;
        self.open_file_dialog(super::file_dialog::DialogRequest::DeckFolder { title, target });
    }

    pub(in crate::app) fn apply_deck_folder(
        &mut self,
        folder: Option<PathBuf>,
        target: Option<ItemId>,
    ) {
        let Some(folder) = folder else {
            return;
        };
        let pick = match gather_folder(&folder) {
            Ok(pick) => pick,
            Err(err) => {
                self.notice.problem({
                    log::warn!("import folder: {err}");
                    self.tr.t("import-unreadable")
                });
                return;
            }
        };
        self.install_picked_deck(deck_name_from_folder(&folder), pick, target);
    }

    fn install_picked_deck(&mut self, name: String, pick: ImagePick, target: Option<ItemId>) {
        if let Some(note) = self.empty_pick_note(&pick) {
            self.notice.problem(note);
            return;
        }
        let note = (pick.skipped > 0).then(|| self.tr.t_count("deck-skipped", pick.skipped));
        self.import_files(
            vec![Batch::deck(name, pick.images)],
            note,
            After::NewDeck { target },
        );
    }

    /// The images of a picked deck are in the library: the deck joins the run order under
    /// `target`, and opens when `open`.
    pub(in crate::app) fn add_picked_deck(
        &mut self,
        deck: &patmos_library::DeckEntry,
        target: Option<ItemId>,
        open: bool,
    ) {
        self.remember_run();
        if !self.add_picked_deck_now(deck, target, open) {
            self.forget_run();
        }
    }

    /// Adds the deck without a new undo step. The caller recorded the run order once.
    /// `false` when the run order refused it.
    pub(in crate::app) fn add_picked_deck_now(
        &mut self,
        deck: &patmos_library::DeckEntry,
        target: Option<ItemId>,
        open: bool,
    ) -> bool {
        let before: HashSet<ItemId> = self.items.iter().map(RunItem::id).collect();
        let added = if deck.id.0 != 0 {
            lock_library(&self.library).add_library_deck(self.event.id, deck.id)
        } else {
            lock_library(&self.library).add_deck_item(self.event.id, &deck.name, &deck.images)
        };
        match added {
            Ok(item) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                    return true;
                }
                if open {
                    self.select_item(item);
                }
                self.place_added_items(before, target);
                true
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                false
            }
        }
    }

    pub(in crate::app) fn go_live_deck(&mut self, deck: DeckItem, row: usize, ctx: &egui::Context) {
        self.drop_crash_offer();
        if self.live == Some(deck.id) {
            super::keys::apply_command(
                &self.shared,
                patmos_core::Command::GoTo(row),
                ctx,
                self.output_id,
            );
            self.persist();
            return;
        }
        let Some(mut playback) = super::live::DeckPlayback::at(
            deck.id,
            deck.images.clone(),
            0,
            false,
            deck.looping,
            deck.interval_ms,
        ) else {
            return;
        };
        playback = playback.fitted(deck.fits.clone());
        self.drop_reset_undo();
        self.stop_auto_because_another_item();
        if row > 0 {
            playback.apply(patmos_core::Command::GoTo(row));
        }
        self.settle_slide_edit(ctx);
        self.select_item(deck.id);
        self.commit_leave_video();
        self.live = Some(deck.id);
        self.live_song = None;
        super::show_live(&self.shared, Live::Deck(playback), ctx, self.output_id);
        if deck.interval_ms.is_none() {
            with_shared(&self.shared, |shared| {
                if shared.auto.is_running() {
                    shared.auto.toggle(Instant::now());
                }
            });
        }
        self.persist();
    }

    pub(in crate::app) fn rename_deck(&mut self, item: ItemId) {
        let Some(deck) = self.deck_by_id(item) else {
            return;
        };
        self.deck_prompt = Some(DeckPrompt::Rename {
            item,
            name: deck.name.clone(),
        });
    }

    pub(in crate::app) fn prompt_deck_interval(&mut self, item: ItemId) {
        let Some(deck) = self.deck_by_id(item) else {
            return;
        };
        let seconds = deck
            .interval_ms
            .map(|ms| {
                if ms.is_multiple_of(1000) {
                    (ms / 1000).to_string()
                } else {
                    format!("{:.1}", f64::from(ms) / 1000.0)
                }
            })
            .unwrap_or_else(|| "8".to_owned());
        self.deck_prompt = Some(DeckPrompt::Interval { item, seconds });
    }

    pub(in crate::app) fn set_deck_interval(
        &mut self,
        item: ItemId,
        interval_ms: Option<u32>,
        ctx: &egui::Context,
    ) {
        let Some(mut deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        deck.interval_ms = interval_ms;
        self.store_deck(&deck, ctx);
    }

    pub(in crate::app) fn toggle_deck_loop(&mut self, item: ItemId, ctx: &egui::Context) {
        let Some(mut deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        deck.looping = !deck.looping;
        self.store_deck(&deck, ctx);
    }

    pub(in crate::app) fn remove_deck_image(
        &mut self,
        item: ItemId,
        index: usize,
        ctx: &egui::Context,
    ) {
        let Some(mut deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        if deck.images.len() <= 1 || index >= deck.images.len() {
            return;
        }
        deck.images.remove(index);
        if index < deck.fits.len() {
            deck.fits.remove(index);
        }
        if self.store_deck(&deck, ctx) {
            self.note_deck_edit(deck.id, true);
        }
    }

    pub(in crate::app) fn reorder_deck(
        &mut self,
        item: ItemId,
        from: usize,
        to: usize,
        ctx: &egui::Context,
    ) {
        let Some(mut deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        if from == to || from >= deck.images.len() || to >= deck.images.len() {
            return;
        }
        let image = deck.images.remove(from);
        deck.images.insert(to, image);
        if from < deck.fits.len() && to < deck.fits.len() {
            let fit = deck.fits.remove(from);
            deck.fits.insert(to, fit);
        }
        self.store_deck(&deck, ctx);
    }

    /// Images dropped on the open deck are appended. A video is refused and not imported.
    pub(in crate::app) fn append_dropped_to_deck(
        &mut self,
        item: ItemId,
        paths: &[std::path::PathBuf],
    ) {
        if self.deck_by_id(item).is_none() {
            return;
        }
        let mut images = Vec::new();
        let mut video = false;
        for path in paths {
            if path.is_dir() {
                match gather_folder(path) {
                    Ok(gathered) => images.extend(gathered.images),
                    Err(err) => {
                        self.notice.problem({
                            log::warn!("import folder: {err}");
                            self.tr.t("import-unreadable")
                        });
                    }
                }
            } else if crate::deck::is_deck_file(path) {
                images.push(path.clone());
            } else if is_video_file(path) {
                video = true;
            } else {
                let file = super::sidebar::media::file_label(path);
                self.notice
                    .problem(super::imports::unsupported(&self.tr, &file));
            }
        }
        let note = video.then(|| self.tr.t("drop-deck-video"));
        if images.is_empty() {
            if let Some(note) = note {
                self.notice.info(note);
            }
            return;
        }
        self.import_files(
            vec![Batch::files(images)],
            note,
            After::AppendToDeck { item },
        );
    }

    /// Imported images join the end of `item`. A deck deleted meanwhile leaves them in the library.
    /// They take the fit that all the deck's images share, or each its file's when they differ.
    pub(in crate::app) fn append_to_deck(
        &mut self,
        item: ItemId,
        ids: Vec<patmos_library::MediaId>,
        ctx: &egui::Context,
    ) {
        let Some(mut deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        let shared = shared_fit(&deck.fits);
        deck.fits.resize(deck.images.len(), Encaixe::Fit);
        deck.fits.extend(
            ids.iter()
                .map(|id| shared.unwrap_or_else(|| self.encaixe_of_media(*id).0)),
        );
        deck.images.extend(ids);
        self.store_deck(&deck, ctx);
    }

    /// How the images of a deck meet the screen: those at `slides`, or every one when it is
    /// `None`. The files keep their own. One step for "Desfazer".
    pub(in crate::app) fn fit_deck(
        &mut self,
        item: ItemId,
        slides: Option<&[usize]>,
        mode: Encaixe,
        ctx: &egui::Context,
    ) {
        let Some(deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        let same = deck
            .fits
            .iter()
            .enumerate()
            .filter(|(index, _)| slides.is_none_or(|slides| slides.contains(index)))
            .all(|(_, fit)| *fit == mode);
        if same {
            return;
        }
        if item.is_outside_file() {
            let mut deck = deck;
            for (index, fit) in deck.fits.iter_mut().enumerate() {
                if slides.is_none_or(|slides| slides.contains(&index)) {
                    *fit = mode;
                }
            }
            self.keep_outside_deck(&deck, ctx);
            return;
        }
        let before = lock_library(&self.library).capture_deck(deck.deck);
        let saved = before.and_then(|before| {
            lock_library(&self.library).set_deck_fit(deck.deck, slides, mode)?;
            Ok(before)
        });
        match saved {
            Ok(before) => {
                self.remember_deck(before);
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.sync_live_deck(ctx);
                self.note_deck_edit(item, false);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// A deck outside the run order keeps its time and loop while it is open. Its images and
    /// name are the run order's or the library's to change.
    fn keep_outside_deck(&mut self, deck: &DeckItem, ctx: &egui::Context) -> bool {
        let Some(RunItem::Deck(row)) = self.outside_row_mut(deck.id) else {
            return false;
        };
        if row.name != deck.name || row.images != deck.images {
            self.notice.problem(self.tr.t("outside-edit"));
            return false;
        }
        *row = deck.clone();
        with_shared(&self.shared, |shared| shared.remote_dirty = true);
        self.sync_live_deck(ctx);
        true
    }

    fn store_deck(&mut self, deck: &DeckItem, ctx: &egui::Context) -> bool {
        if deck.id.is_outside_file() {
            return self.keep_outside_deck(deck, ctx);
        }
        let before = if deck.deck.0 != 0 {
            lock_library(&self.library).capture_deck(deck.deck).ok()
        } else {
            None
        };
        let deck_edit = before.as_ref().is_some_and(|before| {
            before.name() != deck.name || before.images() != deck.images.as_slice()
        });
        if deck_edit {
            if let Some(before) = before {
                self.remember_deck(before);
            }
        } else {
            self.remember_run();
        }
        let saved = lock_library(&self.library).update_deck(
            deck.id,
            &deck.name,
            &deck.images,
            &deck.fits,
            deck.interval_ms,
            deck.looping,
        );
        match saved {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                with_shared(&self.shared, |shared| shared.remote_dirty = true);
                self.sync_live_deck(ctx);
                true
            }
            Err(err) => {
                if deck_edit {
                    self.forget_deck();
                } else {
                    self.forget_run();
                }
                self.notice.problem(library_notice(&self.tr, &err));
                false
            }
        }
    }

    /// After a deck edit: a shared deck offers a copy; a removed image offers undo.
    fn note_deck_edit(&mut self, item: ItemId, image_removed: bool) {
        let Some(deck) = self.deck_by_id(item).cloned() else {
            return;
        };
        let Some(kept) = self.deck_before() else {
            return;
        };
        let users = lock_library(&self.library)
            .deck_run_orders(deck.deck)
            .unwrap_or(1);
        // A deck in a fixed section is one item in every run order: nothing to keep apart.
        if users > 1 && super::run_fixed::fixed_of(&self.items, item).is_none() {
            self.offer_deck_copy(item, kept);
        } else if image_removed {
            self.offer_deck_undo(kept, self.tr.t("deck-image-removed"));
        }
    }

    /// Slides "Editar": the deck opens in this run order.
    pub(in crate::app) fn edit_library_deck(&mut self, index: usize) {
        let Some(deck) = self.library_panel.decks.get(index).cloned() else {
            return;
        };
        if let Some(item) = self.items.iter().find_map(|row| match row {
            RunItem::Deck(row) if row.deck == deck.id => Some(row.id),
            _ => None,
        }) {
            self.select_item(item);
            return;
        }
        self.add_picked_deck(&deck, self.library_target, true);
    }

    /// Slides "Renomear".
    pub(in crate::app) fn rename_library_deck(&mut self, index: usize) {
        let Some(deck) = self.library_panel.decks.get(index) else {
            return;
        };
        self.deck_prompt = Some(DeckPrompt::RenameLibrary {
            deck: deck.id,
            name: deck.name.clone(),
        });
    }

    /// Slides "Duplicar": a new library deck, not yet in the run order.
    pub(in crate::app) fn duplicate_library_deck(&mut self, index: usize) {
        let Some(id) = self.library_panel.decks.get(index).map(|deck| deck.id) else {
            return;
        };
        let copied = lock_library(&self.library).duplicate_deck(id);
        match copied {
            Ok(_) => self.refresh_library_lists(),
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Slides "Excluir": the deck leaves the library and every run order. "Desfazer" puts it back.
    /// A deck that is on air asks first, with the same question as removing a live item.
    pub(in crate::app) fn delete_library_deck(&mut self, index: usize, ctx: &egui::Context) {
        let Some(deck) = self.library_panel.decks.get(index).cloned() else {
            return;
        };
        let live_here = self.live.is_some_and(|live| {
            self.items.iter().any(|row| match row {
                RunItem::Deck(row) => row.id == live && row.deck == deck.id,
                _ => false,
            })
        });
        if live_here {
            self.run_pending = Some(super::run_column::RunPending::DeleteLiveDeck(deck.id));
            return;
        }
        self.finish_delete_library_deck(deck.id, ctx);
    }

    /// Deletes the library deck after the question, or at once when it is not on air.
    pub(in crate::app) fn finish_delete_library_deck(
        &mut self,
        id: patmos_library::DeckId,
        ctx: &egui::Context,
    ) {
        let Some(deck) = self
            .library_panel
            .decks
            .iter()
            .find(|deck| deck.id == id)
            .cloned()
        else {
            return;
        };
        let kept = match lock_library(&self.library).capture_deck(deck.id) {
            Ok(kept) => kept,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                return;
            }
        };
        let deleted = lock_library(&self.library).delete_deck(deck.id);
        match deleted {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                let notice = self
                    .tr
                    .t_args("deck-deleted", &[("name", deck.name.clone())]);
                self.offer_deck_undo(kept, notice);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// The live deck follows the library. A deck that no longer exists leaves the output.
    ///
    /// A live song or video whose row was removed with its media leaves too.
    pub(in crate::app) fn sync_live_deck(&mut self, ctx: &egui::Context) {
        self.prune_outside_rows();
        let Some(live_id) = self.live else {
            return;
        };
        let deck_live = with_shared(&self.shared, |shared| {
            matches!(shared.live, Some(Live::Deck(_)))
        });
        let still = self.row_of(live_id).is_some();
        if !still {
            self.end_live(ctx);
            return;
        }
        if !deck_live {
            return;
        }
        // A single image plays as a deck of one.
        let Some(deck) = self.deck_or_image(live_id) else {
            self.end_live(ctx);
            return;
        };
        let output_id = self.output_id;
        let changed = with_shared(&self.shared, |shared| {
            let Some(Live::Deck(playback)) = shared.live.as_mut() else {
                return false;
            };
            let before = playback.output();
            let adopted = playback.adopt(deck.images, deck.fits, deck.looping, deck.interval_ms);
            let after = playback.output();
            let changed = before != after;
            if changed {
                retarget(shared, after);
            }
            if adopted {
                shared.state_dirty = true;
                shared.remote_dirty = true;
            }
            changed
        });
        if changed {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
        if self.live_deck_interval().flatten().is_none() {
            with_shared(&self.shared, |shared| {
                if shared.auto.is_running() {
                    shared.auto.toggle(Instant::now());
                }
            });
        }
    }

    pub(in crate::app) fn deck_prompt_modal(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.deck_prompt.clone() else {
            return;
        };
        match prompt {
            DeckPrompt::Rename { item, mut name } => {
                let title = self.tr.t("deck-rename-title");
                let label = self.tr.t("deck-rename");
                let save = self.tr.t("save");
                let cancel = self.tr.t("cancel");
                let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
                let answer = patmos_kit::prompt(
                    ctx,
                    metrics,
                    "deck-rename",
                    &mut name,
                    patmos_kit::Prompt {
                        title: &title,
                        label: &label,
                        hint: "",
                        confirm_label: &save,
                        cancel_label: &cancel,
                        error: None,
                    },
                );
                if let Some(DeckPrompt::Rename { name: stored, .. }) = self.deck_prompt.as_mut() {
                    *stored = name.clone();
                }
                match answer.intent {
                    Some(patmos_kit::ConfirmIntent::Confirm) => {
                        if let Some(mut deck) = self.deck_by_id(item).cloned() {
                            deck.name = name.trim().to_owned();
                            if self.store_deck(&deck, ctx) {
                                self.note_deck_edit(item, false);
                            }
                        }
                        self.deck_prompt = None;
                    }
                    Some(patmos_kit::ConfirmIntent::Cancel) => self.deck_prompt = None,
                    None => {}
                }
            }
            DeckPrompt::RenameLibrary { deck, mut name } => {
                let title = self.tr.t("deck-rename-title");
                let label = self.tr.t("deck-rename");
                let save = self.tr.t("save");
                let cancel = self.tr.t("cancel");
                let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
                let answer = patmos_kit::prompt(
                    ctx,
                    metrics,
                    "deck-rename",
                    &mut name,
                    patmos_kit::Prompt {
                        title: &title,
                        label: &label,
                        hint: "",
                        confirm_label: &save,
                        cancel_label: &cancel,
                        error: None,
                    },
                );
                if let Some(DeckPrompt::RenameLibrary { name: stored, .. }) =
                    self.deck_prompt.as_mut()
                {
                    *stored = name.clone();
                }
                match answer.intent {
                    Some(patmos_kit::ConfirmIntent::Confirm) => {
                        let trimmed = name.trim().to_owned();
                        let before = lock_library(&self.library).capture_deck(deck).ok();
                        let renamed = lock_library(&self.library).rename_deck(deck, &trimmed);
                        match renamed {
                            Ok(()) => {
                                if let Some(before) = before {
                                    self.remember_deck(before);
                                }
                                if let Err(err) = self.reload_items() {
                                    self.notice.problem(library_notice(&self.tr, &err));
                                }
                                self.refresh_library_lists();
                            }
                            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
                        }
                        self.deck_prompt = None;
                    }
                    Some(patmos_kit::ConfirmIntent::Cancel) => self.deck_prompt = None,
                    None => {}
                }
            }
            DeckPrompt::Interval { item, mut seconds } => {
                let title = self.tr.t("deck-interval-title");
                let label = self.tr.t("deck-interval-hint");
                let invalid = self.tr.t("deck-interval-invalid");
                let save = self.tr.t("save");
                let cancel = self.tr.t("cancel");
                let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
                let show_error = parse_seconds(&seconds).is_none() && !seconds.trim().is_empty();
                let answer = patmos_kit::prompt(
                    ctx,
                    metrics,
                    "deck-interval",
                    &mut seconds,
                    patmos_kit::Prompt {
                        title: &title,
                        label: &label,
                        hint: "",
                        confirm_label: &save,
                        cancel_label: &cancel,
                        error: if show_error { Some(&invalid) } else { None },
                    },
                );
                if let Some(DeckPrompt::Interval {
                    seconds: stored, ..
                }) = self.deck_prompt.as_mut()
                {
                    *stored = seconds.clone();
                }
                match answer.intent {
                    Some(patmos_kit::ConfirmIntent::Confirm) => match parse_seconds(&seconds) {
                        Some(ms) => {
                            self.set_deck_interval(item, Some(ms), ctx);
                            self.deck_prompt = None;
                        }
                        None => self.notice.problem(invalid),
                    },
                    Some(patmos_kit::ConfirmIntent::Cancel) => self.deck_prompt = None,
                    None => {}
                }
            }
        }
    }
}

/// Seconds typed in the "outro…" dialog, clamped to the same 300 ms–120 s window as song timing.
fn parse_seconds(text: &str) -> Option<u32> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() {
        return None;
    }
    let seconds: f64 = text.parse().ok()?;
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    let ms = (seconds * 1000.0).round();
    if !(300.0..=120_000.0).contains(&ms) {
        return None;
    }
    u32::try_from(ms as u64).ok()
}
