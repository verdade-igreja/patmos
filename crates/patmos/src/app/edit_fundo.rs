//! "Editar" on a fundo animado, from the library: the page that takes the sheet's place there.
//! It draws the editor's own data and sends its intents; what changes is kept as it goes.

use eframe::egui;

use super::{PatmosApp, view};

impl PatmosApp {
    pub(in crate::app) fn open_edit_fundo(&mut self, ctx: &egui::Context, id: u64) {
        let from = self.floating.topic();
        self.open_page(view::Page::EditFundo);
        if self.page != Some(view::Page::EditFundo) {
            return;
        }
        self.drop_fundo_undo();
        self.apply_settings(ctx, vec![view::SettingsIntent::BackdropEdit(Some(id))]);
        self.edit_fundo = Some(from);
    }

    /// Keeps the changes once the hand is off the slider and the name, and closes the editor
    /// once its page is gone; and the page when the look is gone.
    pub(in crate::app) fn sync_edit_fundo(&mut self, ctx: &egui::Context) {
        if self.edit_fundo.is_none() {
            return;
        }
        if self.page == Some(view::Page::EditFundo) && self.backdrop.editing() {
            let busy = ctx.input(|input| input.pointer.any_down())
                || ctx.text_edit_focused()
                || self.backdrop.picker().is_some();
            if !busy {
                self.keep_fundo();
            }
            return;
        }
        if self.page == Some(view::Page::EditFundo) {
            self.close_page();
        }
        self.keep_fundo();
        self.edit_fundo = None;
        // The sheet may have taken the editor over: then it is the sheet's to close.
        if self.floating.sheet() != Some(view::Sheet::Fundo) {
            self.backdrop.close_editor();
        }
    }

    /// "Biblioteca" and Esc: back to where "Editar" was pressed.
    pub(in crate::app) fn leave_edit_fundo(&mut self) {
        let from = self.edit_fundo.flatten();
        self.close_page();
        if let Some(topic) = from {
            self.floating.open_topic(topic);
        }
    }

    /// Makes from what is on the page, so a change still in the hand is kept first. A
    /// variation takes the page over, and is kept as a new look at its first change.
    pub(in crate::app) fn make_from_fundo_page(&mut self, make: view::Make) {
        self.keep_fundo();
        let Some(id) = self.backdrop.selected() else {
            return;
        };
        match make {
            view::Make::Image => self.make_image_from_look(id),
            view::Make::Video => self.make_video_from_look(id),
            view::Make::Variation => {
                if self.backdrop.vary_look(id) {
                    self.notice.info(self.tr.t("fundo-variation-hint"));
                }
            }
        }
    }

    fn keep_fundo(&mut self) {
        let name = self.backdrop_shown_name();
        let name = if name.trim().is_empty() {
            self.tr.t("fundo-new-name")
        } else {
            name
        };
        if self.backdrop.keep(&name) {
            self.store_backdrop();
        }
    }

    pub(in crate::app) fn edit_fundo_data(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<view::PluginsIn> {
        (self.page == Some(view::Page::EditFundo) && self.backdrop.editing())
            .then(|| self.plugins_page(ctx))
    }
}

#[cfg(test)]
mod tests {
    use super::super::view;

    #[test]
    fn a_variation_is_a_new_look_and_leaves_the_first() {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _dir) = super::super::tests::app_on(library);
        let ctx = eframe::egui::Context::default();
        app.backdrop.new_background();
        app.backdrop.save_as_new("Noite");
        let first = app.backdrop.selected().expect("saved look");
        app.open_edit_fundo(&ctx, first);
        let before = app.backdrop.look_recipe(first);
        app.make_from_fundo_page(view::Make::Variation);
        app.sync_edit_fundo(&ctx);
        assert_eq!(app.backdrop.selected(), None, "nothing to keep yet");
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropSpeed(9.0)]);
        app.sync_edit_fundo(&ctx);
        let second = app.backdrop.selected().expect("variation");
        assert_ne!(first, second);
        assert_eq!(app.page, Some(view::Page::EditFundo));
        assert_eq!(app.backdrop.look_recipe(first), before);
    }

    #[test]
    fn editar_opens_the_page_and_a_change_is_kept() {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _dir) = super::super::tests::app_on(library);
        let ctx = eframe::egui::Context::default();
        app.backdrop.new_background();
        app.backdrop.save_as_new("Noite");
        let id = app.backdrop.selected().expect("saved look");
        app.open_library_on(view::RunLibrary::All);
        let library = app.floating.topic();
        app.open_edit_fundo(&ctx, id);
        assert_eq!(app.page, Some(view::Page::EditFundo));
        assert!(app.backdrop.editing());
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropSpeed(9.0)]);
        app.sync_edit_fundo(&ctx);
        assert!(!app.backdrop.changed());
        assert!(
            app.backdrop.can_undo(),
            "keeping does not forget the way back"
        );
        app.backdrop.set_loop_seconds(11.0);
        app.leave_edit_fundo();
        app.sync_edit_fundo(&ctx);
        assert!(!app.backdrop.editing());
        assert_eq!(app.floating.topic(), library);
        let kept = app.backdrop.look_recipe(id).expect("look");
        assert!((kept.loop_seconds - 11.0).abs() < 1e-4);
    }
}
