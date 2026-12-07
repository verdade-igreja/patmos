//! The "Configurações" pages of the new interface: what each page shows, and what
//! its controls do. The drawing is `view/settings.rs`; phone, OBS and sound state live in
//! their own modules, which add the methods used here.

use eframe::egui;
use patmos_library::Library;

use super::view::{self, Topic};
use super::{PatmosApp, shared::with_shared};

/// Library key for the output screen index, stored as a decimal string.
const OUTPUT_MONITOR: &str = "output_monitor";

/// The stored output screen, or `None` when the key is missing or not a [`usize`].
pub(crate) fn saved_output_monitor(library: &Library) -> Option<usize> {
    match library.setting(OUTPUT_MONITOR) {
        Ok(None) => None,
        Ok(Some(value)) => match value.parse() {
            Ok(index) => Some(index),
            Err(_) => {
                log::warn!("output_monitor: {value:?} is not a monitor index");
                None
            }
        },
        Err(err) => {
            log::warn!("output_monitor: {err}");
            None
        }
    }
}

impl PatmosApp {
    /// What the Configurações menu marks.
    pub(super) fn settings_marks(&mut self) -> view::Marks {
        view::Marks {
            phone: self.phone_mark(),
            obs_warning: self.obs_warning(),
            update: self.update_mark(),
        }
    }

    /// The page for the open topic, or `None` for any other topic (Plugins has no page yet).
    pub(super) fn settings_page(&mut self, ctx: &egui::Context) -> Option<view::SettingsPage> {
        Some(match self.floating.topic()? {
            Topic::Phone => view::SettingsPage::Phone(self.phone_page(ctx)),
            Topic::Obs => view::SettingsPage::Obs(self.obs_page(ctx)),
            Topic::Sound => view::SettingsPage::Sound(self.sound_page(ctx)),
            Topic::Output => {
                let screens = crate::monitors::screens()
                    .iter()
                    .enumerate()
                    .map(|(index, screen)| crate::monitors::screen_label(index, screen))
                    .collect();
                view::SettingsPage::Output(view::OutputIn {
                    windowed: self.windowed,
                    monitor: with_shared(&self.shared, |shared| shared.monitor),
                    lyric_fade_ms: self.ui.state.lyric_fade_ms,
                    screens,
                })
            }
            Topic::Diagnostics => view::SettingsPage::Diagnostics(self.diagnostics_page()),
            Topic::Updates => view::SettingsPage::Updates(self.updates_page()),
            _ => return None,
        })
    }

    fn diagnostics_page(&self) -> view::DiagIn {
        let (last_delay, intervals, output_size) = with_shared(&self.shared, |shared| {
            (
                shared.last_delay,
                shared.stats.intervals(),
                shared.output_size,
            )
        });
        view::DiagIn {
            key_to_paint: super::key_to_paint_text(&self.tr, last_delay),
            frames: super::frames_text(&self.tr, intervals),
            output_size: super::output_size_label(&self.tr, output_size),
            stress: self.stress,
            log_path: self
                .log_path
                .as_ref()
                .map(|path| path.display().to_string()),
        }
    }

    /// Applies what the pages asked for.
    pub(super) fn apply_settings(
        &mut self,
        ctx: &egui::Context,
        intents: Vec<view::SettingsIntent>,
    ) {
        use view::SettingsIntent as Intent;
        for intent in intents {
            if self.remote_intent(ctx, &intent)
                || self.obs_intent(ctx, &intent)
                || self.sound_intent(&intent)
                || self.updates_intent(ctx, &intent)
            {
                continue;
            }
            match intent {
                Intent::LyricFade(text) => {
                    if let Some(ms) = super::ui_state::lyric_fade_from_field(text.as_str()) {
                        self.ui.state.lyric_fade_ms = ms;
                        with_shared(&self.shared, |shared| shared.lyric_fade_ms = ms);
                    }
                }
                Intent::OutputMonitor(index) => {
                    // A windowed output is moved by hand, and `SetMonitor` would make it
                    // fullscreen. In fullscreen, changing `shared.monitor` moves the output
                    // on the next frame, and the index is kept for the next launch.
                    if !self.windowed {
                        with_shared(&self.shared, |shared| shared.monitor = index);
                        let stored = index.to_string();
                        if let Err(err) =
                            super::lock_library(&self.library).set_setting(OUTPUT_MONITOR, &stored)
                        {
                            self.notice = Some(super::library_notice(&self.tr, &err));
                        }
                    }
                }
                Intent::Stress(on) => self.stress = on,
                Intent::Copy(text) => ctx.copy_text(text),
                _ => {}
            }
        }
        // A field edited in the OBS page is saved when the page closes, too.
        if self.floating.topic() != Some(Topic::Obs) {
            self.commit_obs_pages();
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui;
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::{PatmosApp, lock_library, view};

    fn app() -> PatmosApp {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        app
    }

    fn setting(app: &PatmosApp, key: &str) -> Option<String> {
        lock_library(&app.library).setting(key).expect("setting")
    }

    #[test]
    fn a_page_exists_for_each_settings_topic_and_not_for_the_placeholders() {
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.settings_page(&ctx).is_none(), "nothing open");
        let kinds = [
            (view::Topic::Phone, "phone"),
            (view::Topic::Obs, "obs"),
            (view::Topic::Sound, "sound"),
            (view::Topic::Output, "output"),
            (view::Topic::Diagnostics, "diagnostics"),
            (view::Topic::Updates, "updates"),
        ];
        for (topic, name) in kinds {
            app.floating.open_topic(topic);
            let page = app.settings_page(&ctx);
            let got = match page {
                Some(view::SettingsPage::Phone(_)) => "phone",
                Some(view::SettingsPage::Obs(_)) => "obs",
                Some(view::SettingsPage::Sound(_)) => "sound",
                Some(view::SettingsPage::Output(_)) => "output",
                Some(view::SettingsPage::Diagnostics(_)) => "diagnostics",
                Some(view::SettingsPage::Updates(_)) => "updates",
                None => "none",
            };
            assert_eq!(got, name);
        }
        for topic in [view::Topic::Plugins, view::Topic::Songs] {
            app.floating.open_topic(topic);
            assert!(app.settings_page(&ctx).is_none(), "{topic:?}");
        }
    }

    #[test]
    fn the_obs_mark_warns_while_it_is_on_and_not_connected() {
        let mut app = app();
        assert!(!app.settings_marks().obs_warning, "OBS is off");
        app.obs_settings.enabled = true;
        assert!(app.settings_marks().obs_warning, "on, and nothing answered");
        assert_eq!(app.settings_marks().phone, None, "the remote is off");
    }

    #[test]
    fn obs_fields_are_drafts_until_a_commit_and_the_port_keeps_five_characters() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Obs);
        app.apply_settings(
            &ctx,
            vec![
                Intent::ObsHost("10.0.0.9".to_owned()),
                Intent::ObsPort("445599999".to_owned()),
                Intent::ObsPassword("segredo".to_owned()),
                Intent::ObsMediaInput("Minha fonte".to_owned()),
            ],
        );
        assert_eq!(app.obs_port_text, "44559");
        assert_eq!(
            setting(&app, "obs_host"),
            None,
            "typing does not save, so OBS does not reconnect on every key"
        );
        app.apply_settings(&ctx, vec![Intent::ObsCommit]);
        assert_eq!(setting(&app, "obs_host").as_deref(), Some("10.0.0.9"));
        assert_eq!(setting(&app, "obs_port").as_deref(), Some("44559"));
        assert_eq!(setting(&app, "obs_password").as_deref(), Some("segredo"));
        assert_eq!(
            setting(&app, "obs_media_input").as_deref(),
            Some("Minha fonte")
        );
        // A scene pick saves with its commit.
        app.apply_settings(
            &ctx,
            vec![
                Intent::ObsSceneDuring("Cena A".to_owned()),
                Intent::ObsCommit,
            ],
        );
        assert_eq!(setting(&app, "obs_scene_during").as_deref(), Some("Cena A"));
    }

    #[test]
    fn a_draft_left_in_the_obs_page_is_saved_when_the_page_closes() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Obs);
        app.apply_settings(&ctx, vec![Intent::ObsHost("10.0.0.4".to_owned())]);
        assert_eq!(setting(&app, "obs_host"), None);
        app.floating.close_topic();
        app.apply_settings(&ctx, Vec::new());
        assert_eq!(setting(&app, "obs_host").as_deref(), Some("10.0.0.4"));
    }

    #[test]
    fn the_sound_page_changes_device_volume_and_mute_and_they_come_back() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.apply_settings(
            &ctx,
            vec![
                Intent::SoundDevice(Some("pulse/hdmi".to_owned())),
                Intent::SoundVolume(0.4),
                Intent::SoundMute(true),
            ],
        );
        assert_eq!(app.sound.device(), Some("pulse/hdmi"));
        assert_eq!(app.sound.volume_percent(), 40);
        assert!(app.sound.is_muted());
        app.flush_sound();
        let reloaded = super::super::sound::SoundSettings::load(&lock_library(&app.library));
        assert_eq!(reloaded.device(), Some("pulse/hdmi"));
        assert_eq!(reloaded.volume_percent(), 40);
        assert!(reloaded.is_muted());

        // The page lists the saved device even when it is not plugged in.
        app.floating.open_topic(view::Topic::Sound);
        let Some(view::SettingsPage::Sound(page)) = app.settings_page(&ctx) else {
            panic!("a sound page");
        };
        assert_eq!(
            page.devices[0].name, None,
            "the first choice is the default"
        );
        assert_eq!(
            page.selected.map(|index| page.devices[index].name.clone()),
            Some(Some("pulse/hdmi".to_owned()))
        );
        assert_eq!(page.percent, 40);
        assert!(page.muted);
    }

    #[test]
    fn saved_output_monitor_is_a_stored_index_or_nothing() {
        let mut library = Library::open_in_memory().expect("library");
        assert_eq!(super::saved_output_monitor(&library), None);
        library.set_setting("output_monitor", "2").expect("setting");
        assert_eq!(super::saved_output_monitor(&library), Some(2));
        library
            .set_setting("output_monitor", "abc")
            .expect("setting");
        assert_eq!(super::saved_output_monitor(&library), None);
    }

    #[test]
    fn the_output_page_is_unavailable_with_windowed_and_moves_the_output_otherwise() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.windowed, "the test app is windowed");
        app.floating.open_topic(view::Topic::Output);
        let Some(view::SettingsPage::Output(page)) = app.settings_page(&ctx) else {
            panic!("an output page");
        };
        assert!(page.windowed);
        app.apply_settings(&ctx, vec![Intent::OutputMonitor(2)]);
        assert_eq!(
            super::with_shared(&app.shared, |shared| shared.monitor),
            0,
            "SetMonitor would make a windowed output fullscreen"
        );
        assert_eq!(
            setting(&app, "output_monitor"),
            None,
            "a windowed choice is not stored"
        );
        app.windowed = false;
        let Some(view::SettingsPage::Output(page)) = app.settings_page(&ctx) else {
            panic!("an output page");
        };
        assert!(!page.windowed);
        app.apply_settings(&ctx, vec![Intent::OutputMonitor(2)]);
        assert_eq!(super::with_shared(&app.shared, |shared| shared.monitor), 2);
        assert_eq!(setting(&app, "output_monitor").as_deref(), Some("2"));
    }

    #[test]
    fn the_lyric_fade_is_saved_while_the_output_is_windowed() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.windowed);
        assert_eq!(app.ui.state.lyric_fade_ms, 100);
        app.apply_settings(&ctx, vec![Intent::LyricFade("250".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 250);
        assert_eq!(
            super::with_shared(&app.shared, |shared| shared.lyric_fade_ms),
            250
        );
        app.persist_ui();
        assert_eq!(setting(&app, "ui_lyric_fade_ms").as_deref(), Some("250"));
        app.apply_settings(&ctx, vec![Intent::LyricFade("nope".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 250);
        app.apply_settings(&ctx, vec![Intent::LyricFade("0".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 0);
    }

    #[test]
    fn the_diagnostics_page_shows_the_timings_the_stress_switch_and_the_log_file() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app().with_log_path(Some("/data/patmos/patmos.log".into()));
        app.floating.open_topic(view::Topic::Diagnostics);
        let Some(view::SettingsPage::Diagnostics(page)) = app.settings_page(&ctx) else {
            panic!("a diagnostics page");
        };
        assert_eq!(page.key_to_paint, "Tecla→tela n/d");
        assert_eq!(page.frames, "Saída: n/d");
        assert_eq!(page.output_size, "Saída —");
        assert_eq!(page.log_path.as_deref(), Some("/data/patmos/patmos.log"));
        assert!(!page.stress);
        app.apply_settings(&ctx, vec![Intent::Stress(true)]);
        assert!(app.stress);
    }
}
