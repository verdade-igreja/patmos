//! "Desfazer" of the announcement editor: each saved change of a name, a text, a place, a motion
//! or a time, newest last. A new announcement and a removed one are not kept.

use eframe::egui;

use super::PatmosApp;
use super::announce::Look;

const CAP: usize = 100;

/// One announcement as it was.
#[derive(Clone, PartialEq)]
pub(in crate::app) struct Kept {
    id: i64,
    name: String,
    text: String,
    look: Look,
}

impl PatmosApp {
    /// The chosen announcement as it is saved, to keep before a change.
    pub(in crate::app) fn announcement_now(&self) -> Option<Kept> {
        let id = self.announce.selected_id()?;
        let item = self.announce.items().iter().find(|item| item.id == id)?;
        Some(Kept {
            id,
            name: item.name.clone(),
            text: item.text.clone(),
            look: self.announce.look_of(id),
        })
    }

    /// Keeps `before` when the chosen announcement changed since.
    pub(in crate::app) fn keep_announcement(&mut self, before: Option<Kept>) {
        let Some(before) = before else {
            return;
        };
        let now = self.announcement_now();
        if now.is_none_or(|now| now.id != before.id || now == before) {
            return;
        }
        self.announce_undo.push(before);
        if self.announce_undo.len() > CAP {
            self.announce_undo.remove(0);
        }
    }

    /// Puts the last change back and shows that announcement.
    pub(in crate::app) fn undo_announcement(&mut self, ctx: &egui::Context) {
        // What is still only typed is saved first, so it is what goes back.
        self.save_announcement_quietly();
        while let Some(kept) = self.announce_undo.pop() {
            if !self.announce.items().iter().any(|item| item.id == kept.id) {
                continue;
            }
            if self.choose_announcement(kept.id) {
                self.put_announcement_back(&kept.name, &kept.text, kept.look);
                ctx.request_repaint();
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::announce::AnnouncePos;
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::view::AnnounceIntent as Intent;
    use super::*;

    #[test]
    fn desfazer_gives_back_the_text_and_the_place_one_at_a_time() {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        let ctx = egui::Context::default();
        app.apply_announce_intents(vec![Intent::New], &ctx);
        let name = app.announce.name().to_owned();
        app.apply_announce_intents(
            vec![Intent::Text("Carro aceso".to_owned()), Intent::Save],
            &ctx,
        );
        let written = app.announcement_now().expect("chosen");
        let other = [AnnouncePos::Top, AnnouncePos::Bottom]
            .into_iter()
            .find(|pos| *pos != written.look.pos)
            .expect("two places");
        app.apply_announce_intents(vec![Intent::Pos(other)], &ctx);

        app.undo_announcement(&ctx);
        assert_eq!(app.announce.editor_look().pos, written.look.pos);
        assert_eq!(app.announce.text(), "Carro aceso");
        app.undo_announcement(&ctx);
        assert_eq!(app.announce.text(), "");
        assert_eq!(app.announce.name(), name);
        assert!(app.announce_undo.is_empty());
    }

    #[test]
    fn desfazer_passes_over_a_removed_announcement() {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        let ctx = egui::Context::default();
        app.apply_announce_intents(vec![Intent::New], &ctx);
        app.apply_announce_intents(vec![Intent::Text("Um".to_owned()), Intent::Save], &ctx);
        app.apply_announce_intents(vec![Intent::Delete], &ctx);
        app.undo_announcement(&ctx);
        assert!(app.announce.items().is_empty());
        assert!(app.announce_undo.is_empty());
    }
}
