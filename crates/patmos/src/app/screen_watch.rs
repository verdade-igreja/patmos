//! Follow the screen list while Patmos is open: open on the saved projector, wait when it is
//! gone, and never put the output on the operator's own screen by itself.

use crate::monitors::{self, Screen};

use super::settings::{saved_output_screen, saved_program_only};
use super::{PatmosApp, lock_library, projection_shown, with_shared};

impl PatmosApp {
    /// Telas has "Só no Programa" chosen: the output goes to no screen, and Programa shows how
    /// it would project. `--windowed` has its own window, so it wins.
    pub(in crate::app) fn program_only(&self) -> bool {
        !self.windowed && self.program_only_chosen
    }

    /// The output is on: F7 has it shown, and the projector screen is there (or the operator
    /// asked for a window, or chose to see it only in Programa).
    pub(in crate::app) fn church_sees_output(&self) -> bool {
        projection_shown(self.projection_toggles)
            && (self.windowed || self.program_only() || self.projector_index().is_some())
    }

    /// The saved projector is not in the current list, and the output is not a window.
    pub(in crate::app) fn projector_gone(&self) -> bool {
        !self.windowed
            && !self.program_only()
            && self.saw_screens
            && self.projector_index().is_none()
    }

    fn projector_index(&self) -> Option<usize> {
        let wanted = with_shared(&self.shared, |shared| shared.monitor);
        let index = if self.monitor_from_flag {
            (self.screens.len() > 1 && wanted < self.screens.len()).then_some(wanted)
        } else if self.awaiting_church_screen && self.saved_screen.is_none() {
            // A screen that appeared after launch is offered; the output stays closed.
            None
        } else {
            monitors::output_screen(wanted, self.saved_screen.as_ref(), &self.screens)
        }?;
        if self.on_operator_screen(index) && !self.chose_operator_screen(index) {
            // Nothing was chosen yet: the church gets the screen the operator is not on.
            return self
                .saved_screen
                .is_none()
                .then(|| (0..self.screens.len()).find(|other| !self.on_operator_screen(*other)))
                .flatten();
        }
        Some(index)
    }

    /// "Projetor (1920 × 1080)": the church's screen, or the one that was just plugged in and
    /// offered. `None` when there is neither.
    pub(in crate::app) fn church_screen_name(&self) -> Option<String> {
        if self.program_only() {
            return None;
        }
        let screen = match self.projector_index() {
            Some(index) => self.screens.get(index),
            None => self.church_offer.as_ref(),
        };
        match screen {
            Some(screen) => {
                let name = if screen.name.is_empty() {
                    self.tr.t("start-screen-unnamed")
                } else {
                    screen.name.clone()
                };
                Some(format!("{name} ({} × {})", screen.width, screen.height))
            }
            None => self.windowed.then(|| self.tr.t("start-screen-unnamed")),
        }
    }

    fn on_operator_screen(&self, index: usize) -> bool {
        let Some(operator) = &self.operator_screen else {
            return false;
        };
        self.screens
            .get(index)
            .is_some_and(|screen| monitors::same_screen(screen, operator))
    }

    /// Telas, or `--output-monitor`, named this screen.
    fn chose_operator_screen(&self, index: usize) -> bool {
        if self.monitor_from_flag {
            return true;
        }
        let (Some(saved), Some(operator), Some(screen)) = (
            &self.saved_screen,
            &self.operator_screen,
            self.screens.get(index),
        ) else {
            return false;
        };
        monitors::is_saved_screen(saved, screen) && monitors::is_saved_screen(saved, operator)
    }

    /// The operator window's current monitor, matched to the listed screens.
    pub(in crate::app) fn note_operator_screen(&mut self, frame: &eframe::Frame) {
        let Some(window) = frame.winit_window() else {
            return;
        };
        let Some(monitor) = window.current_monitor() else {
            return;
        };
        let device = monitor.name().unwrap_or_default();
        let size = monitor.size();
        let screen = self
            .screens
            .iter()
            .find(|screen| !device.is_empty() && screen.device == device)
            .cloned()
            .or_else(|| {
                Some(crate::monitors::Screen {
                    name: device.clone(),
                    device,
                    width: size.width,
                    height: size.height,
                })
            });
        self.remember_operator_screen(screen);
    }

    fn remember_operator_screen(&mut self, screen: Option<Screen>) {
        if self.operator_screen == screen {
            return;
        }
        self.operator_screen = screen;
        if self.saw_screens && !self.windowed {
            let screens = self.screens.clone();
            self.apply_screens(screens);
        }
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
        let first = !self.saw_screens;
        let before = std::mem::replace(&mut self.screens, screens);
        self.saw_screens = true;
        if first && self.saved_screen.is_none() && self.screens.len() < 2 {
            self.awaiting_church_screen = true;
        }
        if self.windowed {
            return;
        }
        if let Some(index) = self.projector_index() {
            with_shared(&self.shared, |shared| shared.monitor = index);
            // Two screens already there at launch keep today's default: the second screen.
            if first
                && self.saved_screen.is_none()
                && !self.monitor_from_flag
                && self.screens.len() > 1
            {
                self.saved_screen = self.screens.get(index).cloned();
            }
            self.drop_church_offer();
        }
        // An offered screen that was unplugged again cannot be used.
        if self
            .church_offer
            .as_ref()
            .is_some_and(|offer| !self.screens.contains(offer))
        {
            self.drop_church_offer();
        }
        // A first-time screen: offer it. Never offer the screen the output is already on.
        if !first
            && let Some(screen) = monitors::appeared(&before, &self.screens)
                .into_iter()
                .find(|screen| !self.output_is_on(screen))
        {
            self.church_offer = Some(screen.clone());
            self.notice.problem(self.tr.t("notice-new-screen"));
        }
    }

    /// "Usar como tela da igreja" belongs to its own notice: another notice does not carry it.
    pub(in crate::app) fn church_offer_shown(&self) -> bool {
        self.church_offer.is_some()
            && self.notice.as_deref() == Some(self.tr.t("notice-new-screen").as_str())
    }

    fn drop_church_offer(&mut self) {
        self.notice.retract(&self.tr.t("notice-new-screen"));
        self.church_offer = None;
    }

    fn output_is_on(&self, screen: &Screen) -> bool {
        if self
            .saved_screen
            .as_ref()
            .is_some_and(|saved| monitors::same_screen(saved, screen))
        {
            return true;
        }
        self.projector_index()
            .and_then(|index| self.screens.get(index))
            .is_some_and(|current| monitors::same_screen(current, screen))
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
        self.awaiting_church_screen = false;
        self.set_program_only(false);
        with_shared(&self.shared, |shared| shared.monitor = index);
        let mut library = lock_library(&self.library);
        let stored = library
            .set_setting("output_monitor", &index.to_string())
            .and_then(|()| library.set_setting("output_monitor_screen", &screen.to_setting()));
        drop(library);
        if let Err(err) = stored {
            self.notice.problem(super::library_notice(&self.tr, &err));
        } else {
            self.notice.retract(&self.tr.t("notice-new-screen"));
        }
    }

    pub(in crate::app) fn load_saved_screen(&mut self) {
        let library = lock_library(&self.library);
        self.saved_screen = saved_output_screen(&library);
        self.program_only_chosen = saved_program_only(&library);
        drop(library);
        if self.program_only() {
            self.size_like_saved_screen();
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
        app.saved_screen = Some(projector());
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
    fn a_first_time_screen_that_appears_is_offered_and_the_output_stays_closed() {
        let mut app = church_app();
        app = app.with_output_mode(crate::app::OutputMode::WindowedNoMonitor);
        app.apply_screens(vec![laptop()]);
        app.apply_screens(vec![projector(), laptop()]);
        assert!(!app.church_sees_output());
        assert_eq!(app.church_offer.as_ref(), Some(&projector()));
        assert_eq!(
            app.notice.as_deref(),
            Some(Tr::new("pt-BR").t("notice-new-screen").as_str())
        );
        assert_eq!(
            app.notice_action_label(),
            Some(Tr::new("pt-BR").t("notice-use-church-screen"))
        );
        app.apply_notice_action(&eframe::egui::Context::default());
        assert!(app.church_sees_output());
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 0);
    }

    #[test]
    fn the_offer_belongs_to_its_notice_and_ends_when_the_screen_is_unplugged() {
        let mut app = church_app();
        app = app.with_output_mode(crate::app::OutputMode::WindowedNoMonitor);
        app.apply_screens(vec![laptop()]);
        app.apply_screens(vec![laptop(), projector()]);
        assert!(app.church_offer_shown());
        app.notice.problem("Outro aviso");
        assert!(!app.church_offer_shown(), "another notice has no button");
        app.notice.problem(Tr::new("pt-BR").t("notice-new-screen"));
        app.apply_screens(vec![laptop()]);
        assert!(app.church_offer.is_none());
        assert_eq!(
            app.notice.as_deref(),
            Some("Outro aviso"),
            "the offer alone left"
        );
    }

    #[test]
    fn two_screens_at_launch_keep_the_second_as_the_output() {
        let mut app = church_app();
        app.apply_screens(vec![laptop(), projector()]);
        assert!(app.church_sees_output());
        assert!(app.church_offer.is_none());
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 1);
    }

    #[test]
    fn a_resolution_change_does_not_offer_the_screen_the_output_is_on() {
        let mut app = church_app();
        app.saved_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        let resized = screen("DISPLAY2", "Epson PJ", 1280, 720);
        app.apply_screens(vec![laptop(), resized]);
        assert!(app.church_offer.is_none());
        assert_ne!(
            app.notice.as_deref(),
            Some(Tr::new("pt-BR").t("notice-new-screen").as_str())
        );
        assert!(app.church_sees_output());
    }

    #[test]
    fn the_output_does_not_open_on_the_operator_window_screen() {
        let mut app = church_app();
        app.operator_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        assert!(app.church_sees_output(), "the other screen is the church's");
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 0);
        app.saved_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        assert!(
            app.church_sees_output(),
            "Telas chose the operator's own screen"
        );
    }

    #[test]
    fn twin_names_do_not_move_the_output_onto_the_operator_laptop() {
        let mut app = church_app();
        let laptop = screen("DISPLAY1", "Generic PnP Monitor", 1366, 768);
        let projector = screen("DISPLAY2", "Generic PnP Monitor", 1920, 1080);
        app.saved_screen = Some(projector.clone());
        app.operator_screen = Some(laptop.clone());
        app.apply_screens(vec![laptop.clone(), projector]);
        assert!(app.church_sees_output());
        app.apply_screens(vec![laptop]);
        assert!(!app.church_sees_output());
        assert!(app.projector_gone());
    }

    #[test]
    fn the_output_monitor_flag_wins_over_the_saved_screen() {
        let library = Library::open_in_memory().expect("library");
        let mut library = library;
        library
            .set_setting("output_monitor", "1")
            .expect("saved index");
        library
            .set_setting("output_monitor_screen", &projector().to_setting())
            .expect("saved screen");
        let (mut app, _) = app_on(library);
        app.windowed = false;
        app = app.with_output_monitor_flag();
        app.load_saved_screen();
        assert_eq!(
            with_shared(&app.shared, |shared| shared.monitor),
            0,
            "the constructor monitor is the flag"
        );
        app.apply_screens(vec![laptop(), projector()]);
        assert_eq!(with_shared(&app.shared, |shared| shared.monitor), 0);
        assert!(app.church_sees_output());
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

    #[test]
    fn program_only_frees_the_screens_and_still_shows_the_picture_as_live() {
        let mut app = church_app();
        app.saved_screen = Some(projector());
        app.apply_screens(vec![laptop(), projector()]);
        app.set_program_only(true);
        assert!(app.church_sees_output(), "Programa is not dimmed");
        assert!(!app.projector_gone());
        assert_eq!(app.output_frame_px(), [1920, 1080]);
        app.apply_screens(vec![laptop()]);
        assert!(app.church_sees_output(), "no projector is needed");
        assert!(!app.projector_gone());
        assert_eq!(app.church_screen_name(), None);
    }

    #[test]
    fn program_only_is_kept_for_the_next_launch_until_a_screen_is_chosen() {
        let mut app = church_app();
        app.apply_screens(vec![laptop(), projector()]);
        app.set_program_only(true);
        app.program_only_chosen = false;
        app.load_saved_screen();
        assert!(app.program_only());
        app.apply_settings(
            &eframe::egui::Context::default(),
            vec![crate::app::view::SettingsIntent::OutputMonitor(1)],
        );
        assert!(!app.program_only());
        app.load_saved_screen();
        assert!(!app.program_only());
    }
}
