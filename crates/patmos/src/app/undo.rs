//! Undo of the open run order. The stack is memory only: it is not saved, and it is
//! dropped when another run order opens.

use std::time::{Duration, Instant};

use patmos_core::Song;
use patmos_core::announce::OnAir;
use patmos_library::{EventId, ItemId, SongBackground, SongId};

use super::live::Live;
use super::{Choosing, PatmosApp, library_notice, lock_library, show_live, with_shared};

/// What the notice bar's "Desfazer" does. Later tickets add their own kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum UndoOffer {
    /// Restore the open run order to the snapshot on top of the stack.
    Run,
    /// Bring back the deleted run order on top of the stack.
    DeletedRun,
    /// Put back the item, slide, clear flags and announcements Limpar tudo took off.
    Reset,
    /// Reopen the fundo editor with the discarded draft.
    Fundo,
    /// Put back the fundo that was there before the search used another.
    OldFundo,
    /// Put a library deck back as it was.
    Deck,
    /// Put back a media collection that was deleted.
    Collection,
    /// Put back a fundo animado that was deleted.
    Look,
    /// Take away a file just made from something in the library.
    Made,
    /// Keep the edited deck only in this run order.
    CopyDeck,
    /// Open the run order a service of Emet filled.
    OpenRun(patmos_library::EventId),
    /// Bring back a timing recording that was left.
    Recording,
}

/// The live show as it was before Limpar tudo.
#[derive(Clone)]
pub(in crate::app) struct ResetCapture {
    item: Option<ItemId>,
    live: Option<Live>,
    live_song: Option<Song>,
    live_lines: usize,
    announcements: Vec<OnAir>,
}

/// One step: the run order as it was before the change.
#[derive(Clone, Debug)]
pub(in crate::app) struct RunStep {
    event: EventId,
    before: patmos_library::RunCapture,
}

impl RunStep {
    /// The run order as it was before the change.
    pub(in crate::app) fn before(&self) -> &patmos_library::RunCapture {
        &self.before
    }
}

/// One undo step. Ctrl+Z always takes the top.
#[derive(Clone)]
pub(in crate::app) enum UndoStep {
    Run(RunStep),
    /// A run order deleted, and whether it was the open one.
    DeletedRun(EventId, bool),
    Deck(patmos_library::DeckCapture),
    Reset(ResetCapture),
    Fundo(crate::backdrop::EditorCapture),
    Collection(patmos_library::PlaylistCapture),
    Look(Box<LookCapture>),
    Made(patmos_library::MediaId),
    MadeDeck(patmos_library::DeckId),
    MadeAnnouncement(i64),
    /// A picture or a video before "Editar" changed it: its name, its encaixe, or the
    /// collection it was put in or taken from.
    Renamed(patmos_library::MediaId, String),
    Fitted(patmos_library::MediaId, patmos_core::Encaixe),
    Listed(patmos_library::MediaId, patmos_library::PlaylistId),
}

/// A deleted fundo animado, and what wore it.
#[derive(Clone)]
pub(in crate::app) struct LookCapture {
    at: usize,
    entry: patmos_backdrop::Entry,
    items: Vec<ItemId>,
    songs: Vec<SongId>,
}

/// What was behind the text, and on air, before the search used a fundo.
#[derive(Clone)]
pub(in crate::app) struct FundoBefore {
    event: EventId,
    run: Option<patmos_library::MediaId>,
    /// The open song, and its own file or look.
    own: Option<(ItemId, Option<patmos_library::MediaId>, Option<u64>)>,
    /// The library song whose background was being chosen, and what it had.
    song: Option<(SongId, Option<SongBackground>)>,
    look: Option<u64>,
    look_on: bool,
    show: ResetCapture,
}

const UNDO_CAP: usize = 100;

impl PatmosApp {
    /// Records the open run order before a change. A failed capture is logged and skipped.
    pub(in crate::app) fn remember_run(&mut self) {
        let captured = lock_library(&self.library).capture_run(self.event.id);
        match captured {
            Ok(before) => self.push_undo(UndoStep::Run(RunStep {
                event: self.event.id,
                before,
            })),
            Err(err) => log::warn!("undo capture: {err}"),
        }
    }

    /// Records a library deck before a change of its name or images.
    pub(in crate::app) fn remember_deck(&mut self, kept: patmos_library::DeckCapture) {
        self.push_undo(UndoStep::Deck(kept));
    }

    /// The deck on top of the stack, when the last change was a deck edit.
    pub(in crate::app) fn deck_before(&self) -> Option<patmos_library::DeckCapture> {
        match self.undo.last() {
            Some(UndoStep::Deck(kept)) => Some(kept.clone()),
            _ => None,
        }
    }

    pub(in crate::app) fn push_undo(&mut self, step: UndoStep) {
        self.run_new_section = None;
        self.fixed_check = matches!(step, UndoStep::Run(_));
        self.undo.push(step);
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.drop_notice_action();
    }

    /// The notice action belongs to the step it announced. A later step hides it.
    fn drop_notice_action(&mut self) {
        self.undo_offer = None;
        self.undo_notice = None;
    }

    /// The notice that offered an action has nothing left to offer.
    fn retract_offer(&mut self) {
        if let Some(text) = self.undo_notice.take() {
            self.notice.retract(&text);
        }
        self.undo_offer = None;
    }

    /// Says `text` with a button for `offer`. It takes the place of an earlier offer.
    fn offer(&mut self, text: String, offer: UndoOffer) {
        self.retract_offer();
        self.notice.info(text.clone());
        self.undo_offer = Some(offer);
        self.undo_notice = Some(text);
        self.export_folder_notice = false;
    }

    /// Puts a run-order capture taken before a change onto the stack.
    pub(in crate::app) fn push_run_before(&mut self, before: patmos_library::RunCapture) {
        self.push_undo(UndoStep::Run(RunStep {
            event: self.event.id,
            before,
        }));
    }

    /// Drops the last capture when the change did not happen.
    pub(in crate::app) fn forget_run(&mut self) {
        if matches!(self.undo.last(), Some(UndoStep::Run(_))) {
            self.undo.pop();
        }
    }

    /// Drops the last deck capture when the change did not happen.
    pub(in crate::app) fn forget_deck(&mut self) {
        if matches!(self.undo.last(), Some(UndoStep::Deck(_))) {
            self.undo.pop();
        }
    }

    /// Something new is on air: Limpar tudo can no longer put the old show back.
    pub(in crate::app) fn drop_reset_undo(&mut self) {
        let had = self
            .undo
            .iter()
            .any(|step| matches!(step, UndoStep::Reset(_)));
        self.undo.retain(|step| !matches!(step, UndoStep::Reset(_)));
        if had && self.undo_offer == Some(UndoOffer::Reset) {
            self.drop_notice_action();
        }
    }

    /// The fundo editor is open again: the discarded draft is gone.
    pub(in crate::app) fn drop_fundo_undo(&mut self) {
        let had = self
            .undo
            .iter()
            .any(|step| matches!(step, UndoStep::Fundo(_)));
        self.undo.retain(|step| !matches!(step, UndoStep::Fundo(_)));
        if had && self.undo_offer == Some(UndoOffer::Fundo) {
            self.drop_notice_action();
        }
    }

    /// The notice bar's action, when it has one.
    pub(in crate::app) fn notice_action_label(&self) -> Option<String> {
        self.notice.as_deref()?;
        if let Some(back_on_air) = self.crash_notice_action() {
            return Some(back_on_air);
        }
        if self.church_offer_shown() {
            return Some(self.tr.t("notice-use-church-screen"));
        }
        if self.undo_offer.is_some() && self.notice == self.undo_notice {
            return Some(self.tr.t(match self.undo_offer {
                Some(UndoOffer::CopyDeck) => "deck-only-here",
                Some(UndoOffer::OpenRun(_)) => "setup-open",
                _ => "undo",
            }));
        }
        (self.export_folder_notice
            && self.notice.as_deref() == Some(self.tr.t("plugins-export-done").as_str()))
        .then(|| self.tr.t("show-in-folder"))
    }

    /// Click on the notice bar's action.
    pub(in crate::app) fn apply_notice_action(&mut self, ctx: &eframe::egui::Context) {
        if self.crash_notice_action().is_some() {
            self.back_on_air(ctx);
            return;
        }
        if self.church_offer_shown() {
            self.use_offered_screen();
            return;
        }
        // An offer whose notice was replaced has no button to click.
        match self.undo_offer.filter(|_| self.notice == self.undo_notice) {
            Some(UndoOffer::Run) => self.undo_run(ctx),
            Some(UndoOffer::DeletedRun) => self.undo_deleted_run(ctx),
            Some(UndoOffer::Reset) => self.undo_reset(ctx),
            Some(UndoOffer::Fundo) => self.undo_fundo(ctx),
            Some(UndoOffer::OldFundo) => self.undo_used_fundo(ctx),
            Some(UndoOffer::Deck) => self.undo_deck(ctx),
            Some(UndoOffer::Recording) => self.undo_discarded_recording(),
            Some(UndoOffer::Collection) => self.undo_collection(),
            Some(UndoOffer::Look) => self.undo_deleted_look(ctx),
            Some(UndoOffer::Made) => self.undo_made(ctx),
            Some(UndoOffer::CopyDeck) => self.copy_deck_here(ctx),
            Some(UndoOffer::OpenRun(event)) => {
                self.retract_offer();
                self.ask_to_open_run(event, ctx);
            }
            None => self.reveal_exported_video(),
        }
    }

    /// Ctrl/Cmd+Z: the step on top of the stack.
    pub(in crate::app) fn undo_latest(&mut self, ctx: &eframe::egui::Context) {
        // Only while its notice is up: later, Ctrl/Cmd+Z must not change the projection.
        if self.undo_offer == Some(UndoOffer::OldFundo) && self.notice == self.undo_notice {
            self.undo_used_fundo(ctx);
            return;
        }
        self.drop_empty_steps();
        match self.undo.last() {
            Some(UndoStep::Fundo(_)) => self.undo_fundo(ctx),
            Some(UndoStep::Deck(_)) => self.undo_deck(ctx),
            Some(UndoStep::Reset(_)) => self.undo_reset(ctx),
            Some(UndoStep::Run(_)) => self.undo_run(ctx),
            Some(UndoStep::DeletedRun(..)) => self.undo_deleted_run(ctx),
            Some(UndoStep::Collection(_)) => self.undo_collection(),
            Some(UndoStep::Look(_)) => self.undo_deleted_look(ctx),
            Some(UndoStep::Renamed(..) | UndoStep::Fitted(..) | UndoStep::Listed(..)) => {
                self.undo_file_edit(ctx);
            }
            Some(UndoStep::Made(_) | UndoStep::MadeDeck(_) | UndoStep::MadeAnnouncement(_)) => {
                self.undo_made(ctx)
            }
            None => {}
        }
    }

    /// Run-order steps on top that match what is stored would undo nothing, such as deleting a
    /// song that was in no run order. Ctrl+Z goes past them.
    fn drop_empty_steps(&mut self) {
        let Ok(now) = lock_library(&self.library).capture_run(self.event.id) else {
            return;
        };
        while matches!(self.undo.last(), Some(UndoStep::Run(step)) if step.before == now) {
            self.undo.pop();
        }
    }

    /// After a media collection was deleted: the notice says the files stay and offers
    /// "Desfazer".
    pub(in crate::app) fn offer_collection_undo(&mut self, kept: patmos_library::PlaylistCapture) {
        let notice = self.tr.t_args(
            "lib-collection-deleted",
            &[("name", kept.playlist.name.clone())],
        );
        self.push_undo(UndoStep::Collection(kept));
        self.offer(notice, UndoOffer::Collection);
    }

    /// What "Desfazer" needs to bring `id` back, taken before it is deleted.
    pub(in crate::app) fn capture_look(&self, id: u64) -> Option<LookCapture> {
        let (at, entry) = self.backdrop.kept_at(id)?;
        let items = self.item_looks.iter().filter(|(_, look)| **look == id);
        let songs = self
            .song_backgrounds
            .iter()
            .filter(|(_, own)| **own == patmos_library::SongBackground::Look(id));
        Some(LookCapture {
            at,
            entry,
            items: items.map(|(item, _)| *item).collect(),
            songs: songs.map(|(song, _)| *song).collect(),
        })
    }

    pub(in crate::app) fn offer_look_undo(&mut self, kept: LookCapture) {
        let name = super::settings::display_name(&self.tr, &kept.entry.name);
        let notice = self.tr.t_args("lib-look-deleted", &[("name", name)]);
        self.push_undo(UndoStep::Look(Box::new(kept)));
        self.offer(notice, UndoOffer::Look);
    }

    fn undo_deleted_look(&mut self, ctx: &eframe::egui::Context) {
        let Some(UndoStep::Look(kept)) = self.undo.last().cloned() else {
            return;
        };
        self.undo.pop();
        self.retract_offer();
        let id = kept.entry.id;
        if !self.backdrop.restore_look(kept.at, kept.entry) {
            return;
        }
        self.store_backdrop();
        for item in kept.items {
            self.item_looks.insert(item, id);
        }
        for song in kept.songs {
            let look = patmos_library::SongBackground::Look(id);
            self.set_library_song_background(song, Some(look), ctx);
        }
        self.wear_item_looks();
        self.sync_background(ctx);
    }

    pub(in crate::app) fn offer_made_undo(&mut self, made: patmos_library::MediaId) {
        let made_file = self.media.iter().find(|media| media.id == made);
        let key = match made_file.map(|media| media.kind) {
            Some(patmos_library::MediaKind::Video) => "lib-video-made",
            _ => "lib-image-made",
        };
        let name = made_file
            .map(|media| media.name.clone())
            .unwrap_or_default();
        let notice = self.tr.t_args(key, &[("name", name)]);
        self.push_undo(UndoStep::Made(made));
        self.offer(notice, UndoOffer::Made);
    }

    pub(in crate::app) fn offer_made_deck_undo(
        &mut self,
        made: patmos_library::DeckId,
        name: String,
    ) {
        let notice = self.tr.t_args("lib-slides-made", &[("name", name)]);
        self.push_undo(UndoStep::MadeDeck(made));
        self.offer(notice, UndoOffer::Made);
    }

    pub(in crate::app) fn offer_made_announcement_undo(&mut self, made: i64, name: String) {
        let notice = self.tr.t_args("lib-announcement-made", &[("name", name)]);
        self.push_undo(UndoStep::MadeAnnouncement(made));
        self.offer(notice, UndoOffer::Made);
    }

    fn undo_file_edit(&mut self, ctx: &eframe::egui::Context) {
        match self.undo.pop() {
            Some(UndoStep::Renamed(file, name)) => {
                self.name_file(file, &name);
            }
            Some(UndoStep::Fitted(file, mode)) => self.store_encaixe(&[file], mode, ctx),
            Some(UndoStep::Listed(file, list)) => {
                let at = self.collection_at(list);
                if let Some(at) = at {
                    let _ = self.toggle_in_playlist(file, at);
                }
            }
            _ => {}
        }
    }

    fn undo_made(&mut self, ctx: &eframe::egui::Context) {
        match self.undo.last().cloned() {
            Some(UndoStep::Made(made)) => {
                self.undo.pop();
                self.retract_offer();
                self.confirm_delete_media(made, ctx);
            }
            Some(UndoStep::MadeDeck(made)) => {
                self.undo.pop();
                self.retract_offer();
                let deleted = lock_library(&self.library).delete_deck(made);
                if let Err(err) = deleted {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.library_panel.picked.clear();
            }
            Some(UndoStep::MadeAnnouncement(made)) => {
                self.undo.pop();
                self.retract_offer();
                let deleted = lock_library(&self.library).delete_announcement(made);
                if let Err(err) = deleted {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.library_panel.picked.clear();
                self.reload_announcements();
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            _ => return,
        }
        self.refresh_library_lists();
    }

    fn undo_collection(&mut self) {
        let Some(UndoStep::Collection(kept)) = self.undo.last().cloned() else {
            return;
        };
        self.undo.pop();
        let restored = lock_library(&self.library).restore_playlist(&kept);
        match restored {
            Ok(()) => {
                self.retract_offer();
                self.refresh_library_lists();
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// After a deck image left or a deck was deleted: the notice offers "Desfazer".
    pub(in crate::app) fn offer_deck_undo(
        &mut self,
        kept: patmos_library::DeckCapture,
        notice: String,
    ) {
        if !matches!(self.undo.last(), Some(UndoStep::Deck(_))) {
            self.remember_deck(kept);
        }
        self.deck_copy = None;
        self.offer(notice, UndoOffer::Deck);
    }

    /// Another run order uses this deck: the notice offers "Só neste roteiro".
    pub(in crate::app) fn offer_deck_copy(
        &mut self,
        item: ItemId,
        kept: patmos_library::DeckCapture,
    ) {
        if !matches!(self.undo.last(), Some(UndoStep::Deck(_))) {
            self.remember_deck(kept.clone());
        }
        self.deck_copy = Some((item, kept));
        let text = self.tr.t("deck-shared");
        self.offer(text, UndoOffer::CopyDeck);
    }

    /// Puts the captured deck back, including a deleted deck and its run-order items.
    pub(in crate::app) fn undo_deck(&mut self, ctx: &eframe::egui::Context) {
        let Some(UndoStep::Deck(kept)) = self.undo.last().cloned() else {
            return;
        };
        self.undo.pop();
        self.deck_copy = None;
        let restored = lock_library(&self.library).restore_deck(&kept);
        match restored {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                self.reload_edit_deck();
                self.retract_offer();
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                self.drop_notice_action();
            }
        }
    }

    /// This run order keeps the edit. The other run orders get the deck as it was.
    pub(in crate::app) fn copy_deck_here(&mut self, ctx: &eframe::egui::Context) {
        let Some((item, kept)) = self.deck_copy.take() else {
            return;
        };
        self.remember_run();
        let copied = lock_library(&self.library).copy_deck_for_item(item, &kept);
        match copied {
            Ok(_) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                self.retract_offer();
            }
            Err(err) => {
                self.forget_run();
                self.deck_copy = Some((item, kept));
                self.notice.problem(library_notice(&self.tr, &err));
                self.drop_notice_action();
            }
        }
    }

    /// After Esc or "Fechar" dropped fundo changes: the notice offers "Desfazer".
    pub(in crate::app) fn offer_fundo_undo(&mut self, kept: crate::backdrop::EditorCapture) {
        self.push_undo(UndoStep::Fundo(kept));
        let text = self.tr.t("fundo-discarded");
        self.offer(text, UndoOffer::Fundo);
    }

    /// Opens the fundo editor again with the draft as it was.
    pub(in crate::app) fn undo_fundo(&mut self, _ctx: &eframe::egui::Context) {
        let Some(UndoStep::Fundo(kept)) = self.undo.last().cloned() else {
            return;
        };
        self.undo.pop();
        self.backdrop.restore_editor(kept);
        self.open_fundo_sheet();
        self.retract_offer();
    }

    /// Snapshot of the live show, taken before Limpar tudo.
    pub(in crate::app) fn remember_reset(&mut self) {
        let show = self.capture_show();
        self.push_undo(UndoStep::Reset(show));
    }

    fn capture_show(&self) -> ResetCapture {
        let (live, announcements) = with_shared(&self.shared, |shared| {
            (shared.live.clone(), shared.on_air.entries().to_vec())
        });
        ResetCapture {
            item: self.live,
            live,
            live_song: self.live_song.clone(),
            live_lines: self.live_lines,
            announcements,
        }
    }

    /// What is behind the text now, before the search uses another fundo.
    pub(in crate::app) fn fundo_before(&self) -> FundoBefore {
        FundoBefore {
            event: self.event.id,
            run: self.background_override,
            song: match self.bg_choosing {
                Some(Choosing::Song(song)) => {
                    Some((song, self.song_backgrounds.get(&song).copied()))
                }
                _ => None,
            },
            own: match self.bg_choosing {
                Some(Choosing::Item(item)) => Some(item),
                Some(Choosing::Song(_)) => None,
                None => self.open_run_song().map(|(item, _)| item),
            }
            .map(|item| {
                let file = self.item_backgrounds.get(&item).copied();
                (item, file, self.item_looks.get(&item).copied())
            }),
            look: self.backdrop.live_id(),
            look_on: self.backdrop.on,
            show: self.capture_show(),
        }
    }

    /// After the search used the fundo `name`: the notice says so and offers the old one.
    pub(in crate::app) fn offer_fundo_back(&mut self, before: FundoBefore, name: String) {
        self.used_fundo = Some(before);
        let text = self.tr.t_args("fundo-used", &[("name", name)]);
        self.offer(text, UndoOffer::OldFundo);
    }

    /// The fundo, and what it took off the projection, as they were. What was put on air since
    /// stays: only the fundo behind it changes.
    fn undo_used_fundo(&mut self, ctx: &eframe::egui::Context) {
        self.retract_offer();
        let Some(before) = self.used_fundo.take() else {
            return;
        };
        if before.event != self.event.id {
            return;
        }
        match before.own {
            Some((item, _, Some(look))) => self.set_song_look(item, look, ctx),
            Some((item, file, None)) => self.set_song_background(item, file, ctx),
            None => {}
        }
        if let Some((song, had)) = before.song {
            self.set_library_song_background(song, had, ctx);
        }
        if let Some(look) = before.look.filter(|_| before.look_on) {
            self.backdrop.click_tile(look);
        }
        self.backdrop.set_on(before.look_on);
        self.store_backdrop();
        self.set_background_override(before.run, ctx);
        let alone = |live: &Option<Live>| matches!(live, Some(Live::Background { .. }));
        let now = with_shared(&self.shared, |shared| shared.live.clone());
        if alone(&now) && !alone(&before.show.live) {
            if before.show.live.is_some() {
                self.put_show_back(before.show, ctx);
            } else {
                self.end_live(ctx);
            }
            return;
        }
        // It was hidden behind "Esconder tudo" or "Tirar fundo", which using a fundo lifts.
        let (Some(was), Some(is)) = (before.show.live, now) else {
            return;
        };
        if self.live != before.show.item {
            return;
        }
        for (was, is, command) in [
            (
                was.clear().black,
                is.clear().black,
                patmos_core::Command::ToggleBlack,
            ),
            (
                was.clear().background,
                is.clear().background,
                patmos_core::Command::ToggleClearBackground,
            ),
        ] {
            if was && !is {
                super::keys::apply_command(&self.shared, command, ctx, self.output_id);
            }
        }
    }

    /// After Limpar tudo: the notice offers "Desfazer".
    pub(in crate::app) fn offer_reset_undo(&mut self) {
        let text = self.tr.t("reset-done");
        self.offer(text, UndoOffer::Reset);
    }

    /// After leaving a recording with marks: the notice offers "Desfazer".
    pub(in crate::app) fn offer_recording_undo(&mut self) {
        let text = self.tr.t("record-discarded");
        self.offer(text, UndoOffer::Recording);
    }

    /// Puts the same item, slide, clear flags and announcements back on air.
    pub(in crate::app) fn undo_reset(&mut self, ctx: &eframe::egui::Context) {
        let Some(UndoStep::Reset(capture)) = self.undo.last().cloned() else {
            return;
        };
        self.undo.pop();
        self.retract_offer();
        let announcements = capture.announcements.clone();
        self.put_show_back(capture, ctx);
        let now = Instant::now();
        with_shared(&self.shared, |shared| {
            shared.on_air.stop_all();
            for entry in announcements {
                let duration = entry
                    .ends_at
                    .map(|end| end.saturating_duration_since(now))
                    .filter(|left| *left > Duration::ZERO);
                if entry.ends_at.is_some() && duration.is_none() {
                    continue;
                }
                shared.on_air.publish(
                    entry.announcement,
                    &entry.name,
                    &entry.text,
                    entry.pos,
                    entry.motion,
                    duration,
                    now,
                );
            }
        });
        ctx.request_repaint();
        ctx.request_repaint_of(self.output_id);
    }

    /// Puts the captured item back on air, without its announcements.
    fn put_show_back(&mut self, capture: ResetCapture, ctx: &eframe::egui::Context) {
        match capture.live {
            Some(Live::Video { item, black, .. }) => {
                if let Some(video) = self.video_item(item).cloned() {
                    self.go_live_video(video, ctx);
                    if black {
                        super::keys::apply_command(
                            &self.shared,
                            patmos_core::Command::ToggleBlack,
                            ctx,
                            self.output_id,
                        );
                    }
                }
            }
            Some(live) => {
                if let Some(item) = capture.item {
                    match item.outside_song() {
                        Some(song) => self.select_outside(song),
                        None => self.select_item(item),
                    }
                    self.live = Some(item);
                } else {
                    self.live = None;
                }
                self.live_song = capture.live_song;
                self.live_lines = capture.live_lines;
                show_live(&self.shared, live, ctx, self.output_id);
                self.persist();
            }
            None => {}
        }
    }

    fn undo_deleted_run(&mut self, ctx: &eframe::egui::Context) {
        let Some(&UndoStep::DeletedRun(event, was_open)) = self.undo.last() else {
            return;
        };
        self.undo.pop();
        self.retract_offer();
        self.restore_deleted_run(event, was_open, ctx);
    }

    /// After "Excluir" of a run order.
    pub(in crate::app) fn offer_deleted_run(&mut self, event: EventId, was_open: bool, name: &str) {
        self.push_undo(UndoStep::DeletedRun(event, was_open));
        let name = name.to_owned();
        let text = self.tr.t_args("orders-deleted", &[("name", name)]);
        self.offer(text, UndoOffer::DeletedRun);
    }

    /// Ctrl/Cmd+Z and the notice bar. A locked run order refuses with its usual notice.
    /// Undo never puts anything on air.
    pub(in crate::app) fn undo_run(&mut self, ctx: &eframe::egui::Context) {
        let Some(UndoStep::Run(step)) = self.undo.last() else {
            return;
        };
        if step.event != self.event.id {
            self.clear_run_undo();
            return;
        }
        if self.run_locked {
            self.notice.info(self.tr.t("run-locked-notice"));
            self.drop_notice_action();
            return;
        }
        // A song outside the run order stays on air whatever the run order becomes.
        if let Some(live) = self.live.filter(|live| live.outside_song().is_none()) {
            let kept = step
                .before
                .keeps(&lock_library(&self.library), live)
                .unwrap_or(false);
            if !kept {
                self.notice.info(self.tr.t("undo-on-air"));
                return;
            }
        }
        let Some(UndoStep::Run(step)) = self.undo.pop() else {
            return;
        };
        let restored = lock_library(&self.library).restore_run(self.event.id, &step.before);
        match restored {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.reload_run_meta();
                if let Err(err) = self.refresh_media() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.settle_selection();
                // The song on air may have its earlier background back.
                self.sync_background(ctx);
                self.retract_offer();
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                self.drop_notice_action();
            }
        }
    }

    /// After a removal: `left` says what left the run order, and "Desfazer" is offered.
    pub(in crate::app) fn offer_run_undo(&mut self, left: String) {
        self.offer(left, UndoOffer::Run);
    }

    /// Emet filled a run order that is not the open one, with something on air.
    pub(in crate::app) fn offer_open_run(&mut self, event: patmos_library::EventId, name: &str) {
        let name = name.to_owned();
        let text = self.tr.t_args("emet-run-ready", &[("name", name)]);
        self.offer(text, UndoOffer::OpenRun(event));
    }

    /// Another run order is open: every step goes, except a discarded fundo draft.
    pub(in crate::app) fn clear_run_undo(&mut self) {
        self.undo
            .retain(|step| matches!(step, UndoStep::Fundo(_) | UndoStep::DeletedRun(..)));
        self.deck_copy = None;
        if matches!(
            self.undo_offer,
            Some(UndoOffer::Run | UndoOffer::Reset | UndoOffer::Deck | UndoOffer::CopyDeck)
        ) {
            self.drop_notice_action();
        }
    }

    /// The name shown for a run-order row, for the removal notice.
    pub(in crate::app) fn run_item_name(&self, id: ItemId) -> String {
        self.items
            .iter()
            .find(|item| item.id() == id)
            .map(|item| super::sidebar::run_item_label(self, item).0)
            .unwrap_or_else(|| self.tr.t("notice-song"))
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::{Template, Timing};
    use patmos_library::{ItemId, RunItem};

    use super::super::{lock_library, view::RunIntent};

    fn song_app() -> (super::super::PatmosApp, ItemId, ItemId) {
        let mut library = patmos_library::Library::open_in_memory().expect("library");
        let song_a = crate::operator::sample_song();
        let mut song_b = song_a.clone();
        song_b.title = "Outra canção".to_owned();
        let a = library.add_song(&song_a).expect("song a");
        let b = library.add_song(&song_b).expect("song b");
        let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).expect("date");
        let mut session =
            crate::session::load_session(library, today, "Domingo, 29/11").expect("session");
        let item_a = session
            .library
            .add_item(session.event.id, a)
            .expect("item a");
        let item_b = session
            .library
            .add_item(session.event.id, b)
            .expect("item b");
        session.items = session.library.run_order(session.event.id).expect("order");
        session.summaries = session.library.summaries().expect("summaries");
        let app = super::super::PatmosApp::new(
            super::super::Background {
                flag: None,
                error: None,
                flag_given: false,
            },
            0,
            true,
            [1280.0, 720.0],
            crate::i18n::Tr::new("pt-BR"),
            session,
            false,
        );
        (app, item_a, item_b)
    }

    fn stored(app: &super::super::PatmosApp) -> patmos_library::RunCapture {
        lock_library(&app.library)
            .capture_run(app.event.id)
            .expect("capture")
    }

    fn ctx() -> eframe::egui::Context {
        eframe::egui::Context::default()
    }

    #[test]
    fn undo_of_a_removal_restores_place_version_model_background_and_timings() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        let song = match &app.items[0] {
            RunItem::Song(song) => song.song,
            other => panic!("{other:?}"),
        };
        let version = {
            let mut library = lock_library(&app.library);
            library
                .create_version(song, "Ensaio", &crate::operator::sample_song())
                .expect("version");
            let second = library.versions(song).expect("versions")[1].id;
            library
                .set_item_version(item_a, Some(second))
                .expect("version");
            let mut look = Template::standard();
            look.name = "Culto".to_owned();
            let template = library.add_template(&look).expect("template");
            library
                .set_item_template(item_a, Some(template))
                .expect("model");
            let dir = tempfile::tempdir().expect("dir");
            let path = dir.path().join("fundo.png");
            image::RgbImage::from_pixel(4, 4, image::Rgb([10, 20, 30]))
                .save(&path)
                .expect("png");
            let media = library.import_media(&path).expect("media");
            library
                .set_item_background(item_a, Some(media))
                .expect("background");
            let mut timing = Timing::default();
            timing.slides.insert((0, 0), 2_000);
            library
                .set_timing(song, Some(item_a), &timing)
                .expect("timing");
            second
        };
        app.reload_items().expect("items");
        let before = stored(&app);
        app.remove_item(item_a, &ctx);
        assert_ne!(stored(&app), before, "the item left");
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|text| text.contains("saiu do roteiro")),
            "{:?}",
            app.notice
        );
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.undo_run(&ctx);
        assert_eq!(stored(&app), before);
        let restored = app
            .items
            .iter()
            .find_map(|item| item.as_song().filter(|row| row.song == song))
            .expect("song back");
        assert_eq!(restored.version, Some(version));
        assert_eq!(app.live, None, "undo never puts anything on air");
    }

    #[test]
    fn a_step_that_changed_nothing_does_not_use_up_a_ctrl_z() {
        let (mut app, item_a, _) = song_app();
        let before = stored(&app);
        app.move_item(item_a, 1);
        assert_ne!(stored(&app), before);
        app.remember_run();
        app.undo_latest(&ctx());
        assert_eq!(stored(&app), before, "the move is what Ctrl+Z undoes");
    }

    #[test]
    fn undo_of_a_move_restores_the_stored_run_order() {
        let (mut app, item_a, _) = song_app();
        let before = stored(&app);
        app.move_item(item_a, 1);
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx());
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn undo_of_an_add_restores_the_stored_run_order() {
        let (mut app, _, _) = song_app();
        let song = match &app.items[0] {
            RunItem::Song(song) => song.song,
            other => panic!("{other:?}"),
        };
        let before = stored(&app);
        assert!(app.append_song(song));
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx());
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn undo_of_a_rename_restores_the_stored_run_order() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        app.apply_run_intents(
            vec![RunIntent::NewSection { after: None }],
            &mut actions,
            &ctx,
        );
        let section = app
            .items
            .iter()
            .find_map(|item| match item {
                RunItem::Section(section) => Some(section.id),
                _ => None,
            })
            .expect("section");
        // Another change since: the name is no longer part of making the section.
        app.apply_run_intents(
            vec![RunIntent::CheckAdd("Ligar o projetor".into())],
            &mut actions,
            &ctx,
        );
        let before = stored(&app);
        app.apply_run_intents(
            vec![RunIntent::RenameSection {
                id: section.0,
                name: "Louvor".into(),
            }],
            &mut actions,
            &ctx,
        );
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn undo_of_an_item_setting_restores_the_stored_run_order() {
        let (mut app, item_a, _) = song_app();
        let template = {
            let mut library = lock_library(&app.library);
            let mut look = Template::standard();
            look.name = "Culto".to_owned();
            library.add_template(&look).expect("template")
        };
        let before = stored(&app);
        app.assign_item_template(item_a, Some(template));
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx());
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn a_new_section_goes_after_its_neighbour_and_is_one_step_with_its_name() {
        let (mut app, item_a, item_b) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        let first = lock_library(&app.library)
            .add_section(app.event.id, "Louvor", Some(0))
            .expect("section");
        let last = lock_library(&app.library)
            .add_section(app.event.id, "Palavra", Some(2))
            .expect("section");
        app.reload_items().expect("items");
        let before = stored(&app);
        let ids =
            |app: &super::super::PatmosApp| app.items.iter().map(RunItem::id).collect::<Vec<_>>();
        assert_eq!(ids(&app), [first, item_a, last, item_b]);
        app.apply_run_intents(
            vec![RunIntent::NewSection {
                after: Some(first.0),
            }],
            &mut actions,
            &ctx,
        );
        let new = app.run_name_edit.expect("its name is ready to type");
        assert_eq!(ids(&app), [first, item_a, new, last, item_b]);
        assert_eq!(app.library_target, Some(new), "the next items go there");
        app.apply_run_intents(
            vec![RunIntent::RenameSection {
                id: new.0,
                name: "Oração".into(),
            }],
            &mut actions,
            &ctx,
        );
        app.undo_run(&ctx);
        assert_eq!(stored(&app), before, "one step");

        // Esc in the name of a new section: nothing was added, and nothing is left to undo.
        let steps = app.undo.len();
        app.apply_run_intents(
            vec![RunIntent::NewSection { after: None }],
            &mut actions,
            &ctx,
        );
        let new = app.run_name_edit.expect("its name is ready to type");
        assert_eq!(ids(&app).last(), Some(&new), "at the end");
        app.apply_run_intents(vec![RunIntent::CancelSection(new.0)], &mut actions, &ctx);
        assert_eq!(stored(&app), before);
        assert_eq!(app.undo.len(), steps);
        // Later, Esc in a name takes nothing away.
        app.apply_run_intents(vec![RunIntent::CancelSection(last.0)], &mut actions, &ctx);
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn undo_of_a_section_setting_restores_the_stored_run_order() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        app.apply_run_intents(
            vec![RunIntent::NewSection { after: None }],
            &mut actions,
            &ctx,
        );
        let section = app
            .items
            .iter()
            .find_map(|item| match item {
                RunItem::Section(section) => Some(section.id),
                _ => None,
            })
            .expect("section");
        let before = stored(&app);
        app.patch_section_auto(
            section,
            super::super::section_autoplay::Patch::Looping(true),
        );
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), before);
    }

    #[test]
    fn undo_of_a_checklist_line_restores_the_stored_run_order() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        let before = stored(&app);
        app.apply_run_intents(
            vec![RunIntent::CheckAdd("Ligar o projetor".into())],
            &mut actions,
            &ctx,
        );
        assert_ne!(stored(&app), before);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), before);
        app.apply_run_intents(
            vec![RunIntent::CheckAdd("Ligar o projetor".into())],
            &mut actions,
            &ctx,
        );
        let added = stored(&app);
        app.apply_run_intents(vec![RunIntent::CheckToggle(0)], &mut actions, &ctx);
        assert_ne!(stored(&app), added);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), added);
        app.apply_run_intents(vec![RunIntent::CheckRemove(0)], &mut actions, &ctx);
        assert_ne!(stored(&app), added);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), added);
    }

    #[test]
    fn removing_a_section_does_not_ask() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        app.apply_run_intents(
            vec![RunIntent::NewSection { after: None }],
            &mut actions,
            &ctx,
        );
        let section = app
            .items
            .iter()
            .find_map(|item| match item {
                RunItem::Section(section) => Some(section.id),
                _ => None,
            })
            .expect("section");
        app.apply_run_intents(vec![RunIntent::Remove(section.0)], &mut actions, &ctx);
        assert!(app.run_pending.is_none(), "the undo replaces the question");
        assert!(actions.iter().any(
            |action| matches!(action, super::super::Action::RemoveItem(id) if *id == section)
        ));
    }

    /// The app of [`song_app`] with "Louvor" above its two songs.
    fn section_app() -> (super::super::PatmosApp, ItemId, ItemId, ItemId) {
        let (mut app, item_a, item_b) = song_app();
        let mut actions = Vec::new();
        let new = RunIntent::NewSection { after: None };
        app.apply_run_intents(vec![new], &mut actions, &ctx());
        let section = |item: &RunItem| matches!(item, RunItem::Section(_)).then(|| item.id());
        let header = app.items.iter().find_map(section).expect("section");
        app.move_item(header, 0);
        app.undo.clear();
        (app, header, item_a, item_b)
    }

    fn ids(app: &super::super::PatmosApp) -> Vec<ItemId> {
        app.items.iter().map(RunItem::id).collect()
    }

    fn run(app: &mut super::super::PatmosApp, intent: RunIntent) {
        app.apply_run_intents(vec![intent], &mut Vec::new(), &ctx());
    }

    #[test]
    fn a_section_with_items_asks_and_goes_alone_or_with_them_in_one_undo_step() {
        let (mut app, header, item_a, item_b) = section_app();
        let all = vec![header, item_a, item_b];
        assert_eq!(ids(&app), all);
        run(&mut app, RunIntent::Remove(header.0));
        assert_eq!(ids(&app), all, "it asks first");
        run(&mut app, RunIntent::ConfirmNo);
        assert_eq!((ids(&app), app.run_pending), (all.clone(), None));

        run(&mut app, RunIntent::Remove(header.0));
        run(&mut app, RunIntent::ConfirmYes);
        assert_eq!(ids(&app), [item_a, item_b], "only the section");
        app.undo_run(&ctx());
        assert_eq!(ids(&app), all);

        run(&mut app, RunIntent::Remove(header.0));
        run(&mut app, RunIntent::ConfirmItemsToo);
        assert!(app.items.is_empty(), "the section and its items");
        assert_eq!(app.undo.len(), 1);
        app.undo_run(&ctx());
        assert_eq!(ids(&app), all, "one undo, in their places");
    }

    #[test]
    fn a_sections_items_end_at_the_next_header_and_one_on_air_leaves_the_wall() {
        let (mut app, header, item_a, item_b) = section_app();
        run(&mut app, RunIntent::NewSection { after: None });
        let last = app.items.last().expect("section").id();
        app.move_item(last, 2);
        assert_eq!(ids(&app), [header, item_a, last, item_b]);
        app.go_live(item_b, 0, &ctx());
        run(&mut app, RunIntent::Remove(header.0));
        run(&mut app, RunIntent::ConfirmItemsToo);
        assert_eq!(ids(&app), [last, item_b]);
        assert_eq!(
            app.live,
            Some(item_b),
            "another section's item stays on air"
        );

        run(&mut app, RunIntent::Remove(last.0));
        run(&mut app, RunIntent::ConfirmItemsToo);
        assert!(app.items.is_empty());
        assert_eq!(app.live, None);
        app.undo_run(&ctx());
        assert_eq!((ids(&app), app.live), (vec![last, item_b], None));
    }

    fn choose(app: &mut super::super::PatmosApp, ids: &[ItemId]) {
        let pick = patmos_core::Pick {
            ids: ids.iter().map(|id| id.0).collect(),
            anchor: ids.first().map(|id| id.0),
        };
        run(app, RunIntent::Choose(pick));
    }

    #[test]
    fn several_rows_move_and_go_in_one_undo_step_each() {
        let (mut app, header, item_a, item_b) = section_app();
        let all = vec![header, item_a, item_b];
        let open = app.selection;
        choose(&mut app, &[item_a, item_b]);
        assert_eq!((app.selection, app.live), (open, None), "it opens nothing");

        run(
            &mut app,
            RunIntent::Order(vec![item_a.0, item_b.0, header.0]),
        );
        assert_eq!(ids(&app), [item_a, item_b, header]);
        assert_eq!(app.undo.len(), 1);
        app.undo_run(&ctx());
        assert_eq!(ids(&app), all);

        run(&mut app, RunIntent::RemoveMany(vec![item_a.0, item_b.0]));
        assert_eq!(ids(&app), [header]);
        assert!(app.run_pick.ids.is_empty());
        assert_eq!(app.undo.len(), 1);
        app.undo_run(&ctx());
        assert_eq!(ids(&app), all, "one undo, in their places");
    }

    #[test]
    fn removing_several_rows_asks_when_one_is_on_air() {
        let (mut app, header, item_a, item_b) = section_app();
        app.go_live(item_b, 0, &ctx());
        run(&mut app, RunIntent::RemoveMany(vec![item_a.0, item_b.0]));
        assert_eq!(ids(&app).len(), 3, "it asks first");
        run(&mut app, RunIntent::ConfirmNo);
        assert_eq!((app.live, app.run_pending), (Some(item_b), None));
        run(&mut app, RunIntent::RemoveMany(vec![item_a.0, item_b.0]));
        run(&mut app, RunIntent::ConfirmYes);
        assert_eq!((ids(&app), app.live), (vec![header], None));
    }

    #[test]
    fn a_chosen_row_that_leaves_is_not_chosen_any_more() {
        let (mut app, _, item_a, item_b) = section_app();
        choose(&mut app, &[item_a, item_b]);
        assert_eq!(
            app.run_data()
                .state(&[], &[], None, Default::default())
                .pick
                .ids,
            [item_a.0, item_b.0]
        );
        app.remove_items(&[item_b], String::new(), &ctx());
        assert_eq!(
            app.run_data()
                .state(&[], &[], None, Default::default())
                .pick
                .ids,
            [item_a.0]
        );
    }

    #[test]
    fn a_stale_order_changes_nothing() {
        let (mut app, header, item_a, item_b) = section_app();
        run(&mut app, RunIntent::Order(vec![item_b.0, item_a.0]));
        assert_eq!(ids(&app), [header, item_a, item_b]);
        assert!(app.undo.is_empty() && app.notice.is_some());
    }

    #[test]
    fn a_locked_run_order_refuses_to_remove_a_section() {
        let (mut app, header, _, _) = section_app();
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .expect("lock");
        app.run_locked = true;
        run(&mut app, RunIntent::Remove(header.0));
        assert_eq!(app.run_pending, None, "nothing to ask");
        assert_eq!(app.items.len(), 3);
        assert!(app.notice.is_some());
    }

    #[test]
    fn removing_the_item_on_air_still_asks() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        app.go_live(item_a, 0, &ctx);
        let mut actions = Vec::new();
        app.apply_run_intents(vec![RunIntent::Remove(item_a.0)], &mut actions, &ctx);
        assert!(matches!(
            app.run_pending,
            Some(super::super::run_column::RunPending::RemoveLive(id)) if id == item_a
        ));
        assert!(actions.is_empty());
        assert_eq!(app.live, Some(item_a));
    }

    #[test]
    fn undo_after_opening_another_run_order_does_nothing_to_either() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        let first = app.event.id;
        let before_first = stored(&app);
        app.remove_item(item_a, &ctx);
        let after_remove = stored(&app);
        let other = lock_library(&app.library)
            .create_event("2026-12-06", "Outro")
            .expect("event");
        app.switch_event(other, &ctx);
        let other_before = stored(&app);
        app.undo_run(&ctx);
        assert_eq!(stored(&app), other_before, "the open run order stays");
        let first_now = lock_library(&app.library)
            .capture_run(first)
            .expect("first");
        assert_eq!(first_now, after_remove, "the other run order stays");
        assert_ne!(before_first, after_remove);
    }

    #[test]
    fn a_locked_run_order_refuses_the_undo_with_its_usual_notice() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        app.remove_item(item_a, &ctx);
        let after = stored(&app);
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .expect("lock");
        app.run_locked = true;
        app.undo_run(&ctx);
        assert_eq!(stored(&app), after);
        assert_eq!(
            app.notice.as_deref(),
            Some("O roteiro está travado. Destrave para mudar os itens.")
        );
    }

    #[test]
    fn undo_does_not_put_the_removed_live_item_back_on_air() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        app.go_live(item_a, 0, &ctx);
        app.remove_item(item_a, &ctx);
        assert_eq!(app.live, None);
        app.undo_run(&ctx);
        assert_eq!(app.live, None);
        assert!(
            app.items.iter().any(|item| item.id() == item_a)
                || app
                    .items
                    .iter()
                    .any(|item| matches!(item, RunItem::Song(_))),
            "the item is back in the run order"
        );
    }

    fn deck_in(
        app: &mut super::super::PatmosApp,
    ) -> (ItemId, patmos_library::MediaId, patmos_library::MediaId) {
        let dir = tempfile::tempdir().expect("dir");
        let first = dir.path().join("a.png");
        let second = dir.path().join("b.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&first)
            .expect("png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([4, 5, 6]))
            .save(&second)
            .expect("png");
        let (a, b, item) = {
            let mut library = lock_library(&app.library);
            let a = library.import_media(&first).expect("a");
            let b = library.import_media(&second).expect("b");
            let item = library
                .add_deck_item(app.event.id, "Avisos", &[a, b])
                .expect("deck");
            (a, b, item)
        };
        app.refresh_media().expect("media");
        app.reload_items().expect("items");
        (item, a, b)
    }

    #[test]
    fn a_later_move_takes_the_removal_notice_action_away() {
        let (mut app, item_a, item_b) = song_app();
        let ctx = ctx();
        let song = match &app.items[0] {
            RunItem::Song(song) => song.song,
            other => panic!("{other:?}"),
        };
        assert!(app.append_song(song));
        app.remove_item(item_a, &ctx);
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        let removed = stored(&app);
        app.move_item(item_b, 1);
        assert_ne!(stored(&app), removed, "the move changed something");
        assert_eq!(
            app.notice_action_label(),
            None,
            "the removal action belongs to the removal step"
        );
        let after_move = stored(&app);
        app.apply_notice_action(&ctx);
        assert_eq!(
            stored(&app),
            after_move,
            "the stale action does not undo the move"
        );
        app.undo_latest(&ctx);
        assert_eq!(
            stored(&app),
            removed,
            "Ctrl+Z undoes the move, and the removal is still the step below"
        );
        app.undo_latest(&ctx);
        assert!(app.items.iter().any(|item| item.id() == item_a));
    }

    #[test]
    fn ctrl_z_after_a_deck_edit_and_a_move_undoes_the_move() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        let (deck, a, _) = deck_in(&mut app);
        app.remove_deck_image(deck, 1, &ctx);
        assert_eq!(app.deck_by_id(deck).unwrap().images, vec![a]);
        let before_move = stored(&app);
        app.move_item(item_a, 1);
        assert_ne!(stored(&app), before_move);
        app.undo_latest(&ctx);
        assert_eq!(stored(&app), before_move, "the move is the latest step");
        assert_eq!(
            app.deck_by_id(deck).unwrap().images,
            vec![a],
            "the deck edit stays until the next undo"
        );
    }

    #[test]
    fn ctrl_z_after_a_discarded_fundo_and_a_move_undoes_the_move() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        app.backdrop.new_background();
        app.backdrop.save_as_new("Noite");
        let id = app.backdrop.selected().expect("saved look");
        app.backdrop.open_editor(Some(id));
        app.open_fundo_sheet();
        app.backdrop
            .set_editor_tab(crate::backdrop::EditorTab::Cores);
        app.backdrop.pick(crate::backdrop::Slot::Light, 3);
        app.floating.close_sheet();
        app.sync_fundo_sheet();
        assert_eq!(app.notice.as_deref(), Some("Alterações descartadas"));
        let before_move = stored(&app);
        app.move_item(item_a, 1);
        assert_eq!(app.notice_action_label(), None);
        app.undo_latest(&ctx);
        assert_eq!(stored(&app), before_move);
        assert!(!app.backdrop.editing(), "the fundo draft stays discarded");
    }

    #[test]
    fn ctrl_z_after_limpar_tudo_and_another_song_on_air_leaves_the_wall() {
        let (mut app, item_a, item_b) = song_app();
        let ctx = ctx();
        app.go_live(item_a, 0, &ctx);
        app.reset_presentation(&ctx);
        assert_eq!(app.live, None);
        app.go_live(item_b, 0, &ctx);
        assert_eq!(app.live, Some(item_b));
        assert_eq!(app.notice_action_label(), None);
        app.undo_latest(&ctx);
        assert_eq!(app.live, Some(item_b), "the song now on air stays");
    }

    #[test]
    fn one_deck_image_edit_is_one_undo() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let (deck, a, b) = deck_in(&mut app);
        app.remove_deck_image(deck, 1, &ctx);
        assert_eq!(app.deck_by_id(deck).unwrap().images, vec![a]);
        app.undo_latest(&ctx);
        assert_eq!(app.deck_by_id(deck).unwrap().images, vec![a, b]);
        let after = stored(&app);
        app.undo_latest(&ctx);
        assert_eq!(stored(&app), after, "a second undo does nothing");
        assert_eq!(app.deck_by_id(deck).unwrap().images, vec![a, b]);
    }

    #[test]
    fn undo_of_an_add_whose_item_is_on_air_is_refused_and_kept() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let song = match &app.items[0] {
            RunItem::Song(song) => song.song,
            other => panic!("{other:?}"),
        };
        assert!(app.append_song(song));
        let added = app.items.last().expect("added").id();
        app.go_live(added, 0, &ctx);
        let before = stored(&app);
        app.undo_latest(&ctx);
        assert_eq!(stored(&app), before);
        assert_eq!(app.live, Some(added));
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|text| text.contains("no ar")),
            "{:?}",
            app.notice
        );
        app.end_live(&ctx);
        app.undo_latest(&ctx);
        assert_ne!(stored(&app), before, "the kept step still undoes the add");
        assert!(!app.items.iter().any(|item| item.id() == added));
    }

    #[test]
    fn undo_after_a_song_was_deleted_does_not_stick() {
        let (mut app, item_a, _) = song_app();
        let ctx = ctx();
        let song = match app.items.iter().find(|item| item.id() == item_a) {
            Some(RunItem::Song(song)) => song.song,
            other => panic!("{other:?}"),
        };
        let before_move = stored(&app);
        app.move_item(item_a, 1);
        lock_library(&app.library)
            .delete_song(song)
            .expect("delete");
        app.reload_items().expect("items");
        app.undo_latest(&ctx);
        app.undo_latest(&ctx);
        let _ = before_move;
        assert!(
            app.items.iter().all(|item| item.id() != item_a),
            "the deleted song stays out"
        );
    }

    #[test]
    fn opening_the_fundo_editor_again_drops_the_discarded_draft() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        app.backdrop.new_background();
        app.backdrop.save_as_new("Noite");
        let id = app.backdrop.selected().expect("saved look");
        app.backdrop.open_editor(Some(id));
        app.open_fundo_sheet();
        app.backdrop
            .set_editor_tab(crate::backdrop::EditorTab::Cores);
        app.backdrop.pick(crate::backdrop::Slot::Light, 3);
        app.floating.close_sheet();
        app.sync_fundo_sheet();
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.backdrop.open_editor(Some(id));
        app.open_fundo_sheet();
        app.undo_latest(&ctx);
        assert_eq!(app.floating.sheet(), Some(super::super::view::Sheet::Fundo));
        assert_ne!(
            app.backdrop.typed_name(),
            Some("Aurora"),
            "the discarded draft is gone"
        );
    }
}
