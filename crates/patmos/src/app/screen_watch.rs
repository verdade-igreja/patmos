//! Follow the screen list while Patmos is open: open on the saved projector, wait when it is
//! gone, and never put the output on the operator's own screen by itself.

use crate::monitors::{self, Screen};

use super::settings::{saved_output_monitor, saved_output_screen};
use super::{PatmosApp, lock_library, projection_shown, with_shared};

impl PatmosApp {
    /// The church can see the output: F7 has it shown, and the projector screen is there
    /// (or the operator asked for a window).
    pub(in crate::app) fn church_sees_output(&self) -> bool {
        projection_shown(self.projection_toggles)
            && (self.windowed || self.projector_index().is_some())
    }

    /// The saved projector is not in the current list, and the output is not a window.
    pub(in crate::app) fn projector_gone(&self) -> bool {
        !self.windowed && self.saw_screens && self.projector_index().is_none()
    }

    fn projector_index(&self) -> Option<usize> {
        let wanted = with_shared(&self.shared, |shared| shared.monitor);
        monitors::output_screen(wanted, self.saved_screen.as_ref(), &self.screens)
    }

    /// Reads the list the event loop last stored. Cheap: a clone of a few screens.
    pub(in crate::app) fn poll_screens(&mut self, ctx: &eframe::egui::Context) {
        ctx.request_repaint_after(monitors::LIST_EVERY);
        let listed = monitors::screens();
        if listed != self.screens {
            self.apply_screens(listed);
        }
    }

    /// Takes a new screen list. Tests feed this; the window polls [`monitors::screens`].
    pub(in crate::app) fn apply_screens(&mut self, screens: Vec<Screen>) {
        let before = std::mem::replace(&mut self.screens, screens);
        self.saw_screens = true;
        if self.windowed {
            return;
        }
        if let Some(index) = self.projector_index() {
            with_shared(&self.shared, |shared| shared.monitor = index);
            if self.saved_screen.is_none() {
                self.saved_screen = self.screens.get(index).cloned();
            }
            if self.church_offer.take().is_some()
                && self.notice.as_deref() == Some(self.tr.t("notice-new-screen").as_str())
            {
                self.notice = None;
            }
        }
        // A first-time screen: offer it. The saved projector, when it is the one that
        // appeared, is already the output.
        if !before.is_empty()
            && let Some(screen) = monitors::appeared(&before, &self.screens)
                .into_iter()
                .find(|screen| self.saved_screen.as_ref() != Some(*screen))
        {
            self.church_offer = Some(screen.clone());
            self.notice = Some(self.tr.t("notice-new-screen"));
        }
    }

    /// "Usar como tela da igreja": the offered screen becomes the output.
    pub(in crate::app) fn use_offered_screen(&mut self) {
        let Some(screen) = self.church_offer.take() else {
            return;
        };
        let Some(index) = self.screens.iter().position(|listed| listed == &screen) else {
            return;
        };
        self.saved_screen = Some(screen.clone());
        with_shared(&self.shared, |shared| shared.monitor = index);
        let mut library = lock_library(&self.library);
        let stored = library
            .set_setting("output_monitor", &index.to_string())
            .and_then(|()| library.set_setting("output_monitor_screen", &screen.to_setting()));
        drop(library);
        if let Err(err) = stored {
            self.notice = Some(super::library_notice(&self.tr, &err));
        } else if self.notice.as_deref() == Some(self.tr.t("notice-new-screen").as_str()) {
            self.notice = None;
        }
    }

    pub(in crate::app) fn load_saved_screen(&mut self) {
        let library = lock_library(&self.library);
        self.saved_screen = saved_output_screen(&library);
        if let Some(index) = saved_output_monitor(&library) {
            with_shared(&self.shared, |shared| shared.monitor = index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::app_on;
    use crate::i18n::Tr;
    use patmos_library::Library;

    fn screen(device: &str, name: &str, width: u32, height: u32) -> Screen {
        Screen {
            device: device.to_owned(),
            name: name.to_owned(),
            width,
            height,
        }
    }

    fn laptop() -> Screen {
        screen("DISPLAY1", "Built-in", 1366, 768)
    }

    fn projector() -> Screen {
        screen("DISPLAY2", "Epson PJ", 1920, 1080)
    }

    fn church_app() -> PatmosApp {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        app.windowed = false;
        app.load_saved_screen();
        with_shared(&app.shared, |shared| shared.monitor = 1);
        app
    }

    #[test]
    fn a_projector_plugged_in_late_opens_and_keeps_what_is_live() {
        let mut app = church_app();
        app = app.with_output_mode(crate::app::OutputMode::WindowedNoMonitor);
        app.apply_screens(vec![laptop()]);
        assert!(app.projector_gone());
        assert!(!app.church_sees_output());
        let live_before = with_shared(&app.shared, |shared| shared.live.is_some());
        app.apply_screens(vec![laptop(), projector()]);
        assert!(!app.projector_gone());
        assert!(app.church_sees_output());
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 1);
        assert_eq!(
            with_shared(&app.shared, |shared| shared.live.is_some()),
            live_before
        );
    }

    #[test]
    fn a_projector_that_drops_does_not_move_to_the_operator_screen_and_resumes() {
        let mut app = church_app();
        app.apply_screens(vec![laptop(), projector()]);
        assert!(app.church_sees_output());
        app.apply_screens(vec![laptop()]);
        assert!(app.projector_gone());
        assert!(!app.church_sees_output());
        assert_eq!(
            with_shared(&app.shared, |shared| shared.monitor),
            1,
            "the output stays aimed at the missing projector"
        );
        let row = app.output_row();
        assert_eq!(row.status, crate::app::view::Status::Broken);
        app.apply_screens(vec![laptop(), projector()]);
        assert!(app.church_sees_output());
        assert!(!app.projector_gone());
    }

    #[test]
    fn a_reordered_list_still_finds_the_saved_projector() {
        let mut app = church_app();
        app.saved_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 1);
        app.apply_screens(vec![projector(), laptop()]);
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 0);
        assert!(app.church_sees_output());
    }

    #[test]
    fn a_first_time_screen_is_offered_and_not_used_until_asked() {
        let mut app = church_app();
        app.saved_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        let extra = screen("DISPLAY3", "Side TV", 1280, 720);
        app.apply_screens(vec![laptop(), projector(), extra.clone()]);
        assert_eq!(app.church_offer.as_ref(), Some(&extra));
        assert_eq!(
            app.notice.as_deref(),
            Some(Tr::new("pt-BR").t("notice-new-screen").as_str())
        );
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 1);
        app.use_offered_screen();
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 2);
        assert!(app.church_offer.is_none());
    }

    #[test]
    fn one_screen_at_start_does_not_open_the_output_on_the_operator() {
        let mut app = church_app();
        app = app.with_output_mode(crate::app::OutputMode::WindowedNoMonitor);
        app.apply_screens(vec![laptop()]);
        assert!(!app.church_sees_output());
        assert_eq!(
            app.notice.as_deref(),
            Some(Tr::new("pt-BR").t("notice-one-screen").as_str())
        );
        assert_eq!(
            Tr::new("pt-BR").t("notice-one-screen"),
            "Nenhum projetor encontrado. Ligue o cabo: o Patmos percebe sozinho."
        );
        assert_eq!(
            Tr::new("en").t("notice-one-screen"),
            "No projector found. Plug in the cable: Patmos notices on its own."
        );
    }
}
