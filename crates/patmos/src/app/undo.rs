//! Undo of the open run order. The stack is memory only: it is not saved, and it is
//! dropped when another run order opens.

use std::time::{Duration, Instant};

use patmos_core::Song;
use patmos_core::announce::OnAir;
use patmos_library::{EventId, ItemId};

use super::live::Live;
use super::{PatmosApp, library_notice, lock_library, show_live, with_shared};

/// What the notice bar's "Desfazer" does. Later tickets add their own kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum UndoOffer {
    /// Restore the open run order to the snapshot on top of the stack.
    Run,
    /// Put back the item, slide, clear flags and announcements Encerrar took off.
    Reset,
    /// Reopen the fundo editor with the discarded draft.
    Fundo,
    /// Put a library deck back as it was.
    Deck,
    /// Keep the edited deck only in this run order.
    CopyDeck,
}

/// The live show as it was before Encerrar.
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

impl PatmosApp {
    /// Records the open run order before a change. A failed capture is logged and skipped.
    pub(in crate::app) fn remember_run(&mut self) {
        self.undo_reset_next = false;
        match lock_library(&self.library).capture_run(self.event.id) {
            Ok(before) => self.run_undo.push(RunStep {
                event: self.event.id,
                before,
            }),
            Err(err) => log::warn!("undo capture: {err}"),
        }
    }

    /// Drops the last capture when the change did not happen.
    pub(in crate::app) fn forget_run(&mut self) {
        self.run_undo.pop();
    }

    /// The notice bar's action, when it has one.
    pub(in crate::app) fn notice_action_label(&self) -> Option<String> {
        self.notice.as_ref()?;
        if self.undo_offer.is_some() && self.notice == self.undo_notice {
            return Some(if self.undo_offer == Some(UndoOffer::CopyDeck) {
                self.tr.t("deck-only-here")
            } else {
                self.tr.t("undo")
            });
        }
        self.export_folder_notice
            .then(|| self.tr.t("show-in-folder"))
    }

    /// Click on the notice bar's action.
    pub(in crate::app) fn apply_notice_action(&mut self, ctx: &eframe::egui::Context) {
        match self.undo_offer {
            Some(UndoOffer::Run) => self.undo_run(ctx),
            Some(UndoOffer::Reset) => self.undo_reset(ctx),
            Some(UndoOffer::Fundo) => self.undo_fundo(ctx),
            Some(UndoOffer::Deck) => self.undo_deck(ctx),
            Some(UndoOffer::CopyDeck) => self.copy_deck_here(ctx),
            None => self.reveal_exported_video(),
        }
    }

    /// Ctrl/Cmd+Z: the discarded fundo draft, then a deck, then Encerrar, otherwise the run order.
    pub(in crate::app) fn undo_latest(&mut self, ctx: &eframe::egui::Context) {
        if self.undo_offer == Some(UndoOffer::Fundo) {
            self.undo_fundo(ctx);
        } else if matches!(self.undo_offer, Some(UndoOffer::Deck | UndoOffer::CopyDeck)) {
            self.undo_deck(ctx);
        } else if self.undo_reset_next {
            self.undo_reset(ctx);
        } else {
            self.undo_run(ctx);
        }
    }

    /// After a deck image left or a deck was deleted: the notice offers "Desfazer".
    pub(in crate::app) fn offer_deck_undo(
        &mut self,
        kept: patmos_library::DeckCapture,
        notice: String,
    ) {
        self.deck_undo = Some(kept);
        self.deck_copy = None;
        self.notice = Some(notice);
        self.undo_offer = Some(UndoOffer::Deck);
        self.undo_notice = self.notice.clone();
        self.export_folder_notice = false;
    }

    /// Another run order uses this deck: the notice offers "Só neste roteiro".
    pub(in crate::app) fn offer_deck_copy(
        &mut self,
        item: ItemId,
        kept: patmos_library::DeckCapture,
    ) {
        self.deck_copy = Some((item, kept.clone()));
        self.deck_undo = Some(kept);
        self.notice = Some(self.tr.t("deck-shared"));
        self.undo_offer = Some(UndoOffer::CopyDeck);
        self.undo_notice = self.notice.clone();
        self.export_folder_notice = false;
    }

    /// Puts the captured deck back, including a deleted deck and its run-order items.
    pub(in crate::app) fn undo_deck(&mut self, ctx: &eframe::egui::Context) {
        let Some(kept) = self.deck_undo.take() else {
            return;
        };
        self.deck_copy = None;
        let restored = lock_library(&self.library).restore_deck(&kept);
        match restored {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                self.undo_offer = None;
                self.undo_notice = None;
                self.notice = None;
            }
            Err(err) => {
                self.deck_undo = Some(kept);
                self.notice = Some(library_notice(&self.tr, &err));
                self.undo_offer = None;
                self.undo_notice = None;
            }
        }
    }

    /// This run order keeps the edit. The other run orders get the deck as it was.
    pub(in crate::app) fn copy_deck_here(&mut self, ctx: &eframe::egui::Context) {
        let Some((item, kept)) = self.deck_copy.take() else {
            return;
        };
        self.deck_undo = None;
        let copied =
            lock_library(&self.library).copy_deck_for_item(item, kept.name(), kept.images());
        match copied {
            Ok(_) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                self.undo_offer = None;
                self.undo_notice = None;
                self.notice = None;
            }
            Err(err) => {
                self.deck_copy = Some((item, kept));
                self.notice = Some(library_notice(&self.tr, &err));
                self.undo_offer = None;
                self.undo_notice = None;
            }
        }
    }

    /// After Esc or "Fechar" dropped fundo changes: the notice offers "Desfazer".
    pub(in crate::app) fn offer_fundo_undo(&mut self, kept: crate::backdrop::EditorCapture) {
        self.fundo_undo = Some(kept);
        self.notice = Some(self.tr.t("fundo-discarded"));
        self.undo_offer = Some(UndoOffer::Fundo);
        self.undo_notice = self.notice.clone();
        self.export_folder_notice = false;
    }

    /// Opens the fundo editor again with the draft as it was.
    pub(in crate::app) fn undo_fundo(&mut self, _ctx: &eframe::egui::Context) {
        let Some(kept) = self.fundo_undo.take() else {
            return;
        };
        self.backdrop.restore_editor(kept);
        self.open_fundo_sheet();
        self.undo_offer = None;
        self.undo_notice = None;
        self.notice = None;
    }

    /// Snapshot of the live show, taken before Encerrar.
    pub(in crate::app) fn remember_reset(&mut self) {
        let (live, announcements) = with_shared(&self.shared, |shared| {
            (shared.live.clone(), shared.on_air.entries().to_vec())
        });
        self.reset_undo = Some(ResetCapture {
            item: self.live,
            live,
            live_song: self.live_song.clone(),
            live_lines: self.live_lines,
            announcements,
        });
        self.undo_reset_next = true;
    }

    /// After Encerrar: the notice offers "Desfazer".
    pub(in crate::app) fn offer_reset_undo(&mut self) {
        self.notice = Some(self.tr.t("reset-done"));
        self.undo_offer = Some(UndoOffer::Reset);
        self.undo_notice = self.notice.clone();
        self.export_folder_notice = false;
    }

    /// Puts the same item, slide, clear flags and announcements back on air.
    pub(in crate::app) fn undo_reset(&mut self, ctx: &eframe::egui::Context) {
        let Some(capture) = self.reset_undo.take() else {
            return;
        };
        self.undo_reset_next = false;
        self.undo_offer = None;
        self.undo_notice = None;
        self.notice = None;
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
                    self.select_item(item);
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
        let now = Instant::now();
        with_shared(&self.shared, |shared| {
            shared.on_air.stop_all();
            for entry in capture.announcements {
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

    /// Ctrl/Cmd+Z and the notice bar. A locked run order refuses with its usual notice.
    /// Undo never puts anything on air.
    pub(in crate::app) fn undo_run(&mut self, _ctx: &eframe::egui::Context) {
        let Some(step) = self.run_undo.last() else {
            return;
        };
        if step.event != self.event.id {
            self.run_undo.clear();
            self.undo_offer = None;
            self.undo_notice = None;
            return;
        }
        if self.run_locked {
            self.notice = Some(self.tr.t("run-locked-notice"));
            self.undo_offer = None;
            self.undo_notice = None;
            return;
        }
        let step = self.run_undo.pop().expect("checked");
        let restored = lock_library(&self.library).restore_run(self.event.id, &step.before);
        match restored {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.reload_run_meta();
                if let Err(err) = self.refresh_media() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.settle_selection();
                self.undo_offer = None;
                self.undo_notice = None;
                self.notice = None;
            }
            Err(err) => {
                self.run_undo.push(step);
                self.notice = Some(library_notice(&self.tr, &err));
                self.undo_offer = None;
                self.undo_notice = None;
            }
        }
    }

    /// After a removal: the name left the run order, and "Desfazer" is offered.
    pub(in crate::app) fn offer_run_undo(&mut self, name: &str) {
        self.notice = Some(self.tr.t_args("run-removed", &[("name", name.to_owned())]));
        self.undo_offer = Some(UndoOffer::Run);
        self.undo_notice = self.notice.clone();
        self.export_folder_notice = false;
    }

    /// Another run order is open: its stack is empty.
    pub(in crate::app) fn clear_run_undo(&mut self) {
        self.run_undo.clear();
        self.reset_undo = None;
        self.deck_undo = None;
        self.deck_copy = None;
        self.undo_reset_next = false;
        if matches!(
            self.undo_offer,
            Some(UndoOffer::Run | UndoOffer::Reset | UndoOffer::Deck | UndoOffer::CopyDeck)
        ) {
            self.undo_offer = None;
            self.undo_notice = None;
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
        app.apply_run_intents(vec![RunIntent::NewSection], &mut actions, &ctx);
        let section = app
            .items
            .iter()
            .find_map(|item| match item {
                RunItem::Section(section) => Some(section.id),
                _ => None,
            })
            .expect("section");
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
    fn undo_of_a_section_setting_restores_the_stored_run_order() {
        let (mut app, _, _) = song_app();
        let ctx = ctx();
        let mut actions = Vec::new();
        app.apply_run_intents(vec![RunIntent::NewSection], &mut actions, &ctx);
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
        app.apply_run_intents(vec![RunIntent::NewSection], &mut actions, &ctx);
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
}
