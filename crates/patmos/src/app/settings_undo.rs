//! "Desfazer" of Configurações: the switches and choices changed on its pages, newest last.
//! Each step is the intent that puts the earlier value back. Actions (a backup, an update,
//! forgetting a phone) and the typed fields, which undo their own typing, are not kept.

use std::mem::{Discriminant, discriminant};

use eframe::egui;

use super::PatmosApp;
use super::shared::with_shared;
use super::view::{self, SettingsIntent as Intent};

const CAP: usize = 100;

#[derive(Default)]
pub(in crate::app) struct SettingsUndo {
    steps: Vec<Intent>,
    /// The slider being dragged: all it does is one step.
    dragging: Option<Discriminant<Intent>>,
}

impl SettingsUndo {
    pub(in crate::app) fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

impl PatmosApp {
    /// The intent that would leave things as they are now, for a change "Desfazer" gives back.
    pub(in crate::app) fn settings_now(&self, intent: &Intent) -> Option<Intent> {
        Some(match intent {
            Intent::SoundDevice(_) => Intent::SoundDevice(self.sound.device().map(str::to_owned)),
            Intent::SoundVolume(_) => {
                Intent::SoundVolume(f32::from(self.sound.volume_percent()) / 100.0)
            }
            Intent::SoundMute(_) => Intent::SoundMute(self.sound.is_muted()),
            Intent::Language(_) => Intent::Language(
                view::LANGUAGES
                    .iter()
                    .position(|(lang, _)| *lang == self.language)?,
            ),
            Intent::OutputMonitor(_) | Intent::OutputProgramOnly => {
                if self.program_only() {
                    Intent::OutputProgramOnly
                } else {
                    Intent::OutputMonitor(with_shared(&self.shared, |shared| shared.monitor))
                }
            }
            Intent::LyricFade(_) | Intent::LyricFadeMs(_) => {
                Intent::LyricFadeMs(self.ui.state.lyric_fade_ms)
            }
            Intent::LyricSmooth(_) => Intent::LyricSmooth(self.ui.state.lyric_smooth),
            Intent::ResumeLive(_) => Intent::ResumeLive(self.ui.state.resume_live),
            Intent::PhoneSwitch(_) | Intent::ObsRemoteOn => {
                Intent::PhoneSwitch(self.remote.enabled())
            }
            Intent::ObsSwitch(_) => Intent::ObsSwitch(self.obs_settings.enabled),
            Intent::ObsSceneDuring(_) => Intent::ObsSceneDuring(self.obs_scene_during.clone()),
            Intent::ObsSceneAfter(_) => Intent::ObsSceneAfter(self.obs_scene_after.clone()),
            Intent::UpdatesCheckOnOpen(_) => {
                Intent::UpdatesCheckOnOpen(self.updates.check_on_open())
            }
            _ => return None,
        })
    }

    /// Keeps `before` when what it describes changed since. `intent` is what was applied.
    pub(in crate::app) fn keep_setting(&mut self, intent: &Intent, before: Intent) {
        if self.settings_now(intent).as_ref() == Some(&before) {
            return;
        }
        let slider = matches!(intent, Intent::SoundVolume(_) | Intent::LyricFadeMs(_))
            .then(|| discriminant(intent));
        if slider.is_none() || slider != self.settings_undo.dragging {
            self.settings_undo.steps.push(before);
            if self.settings_undo.steps.len() > CAP {
                self.settings_undo.steps.remove(0);
            }
        }
        self.settings_undo.dragging = slider;
    }

    /// The slider was let go: its next change is a new step.
    pub(in crate::app) fn end_setting_drag(&mut self) {
        self.settings_undo.dragging = None;
    }

    pub(in crate::app) fn forget_settings_undo(&mut self) {
        self.settings_undo = SettingsUndo::default();
    }

    /// Puts the last changed switch or choice back.
    pub(in crate::app) fn undo_setting(&mut self, ctx: &egui::Context) {
        self.settings_undo.dragging = None;
        let Some(step) = self.settings_undo.steps.pop() else {
            return;
        };
        let kept = self.settings_undo.steps.len();
        let obs = matches!(
            step,
            Intent::ObsSwitch(_) | Intent::ObsSceneDuring(_) | Intent::ObsSceneAfter(_)
        );
        self.apply_settings(ctx, vec![step]);
        if obs {
            self.commit_obs_pages();
        }
        // Putting it back is not a new change.
        self.settings_undo.steps.truncate(kept);
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    #[test]
    fn desfazer_gives_back_switches_and_choices_one_at_a_time() {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        let ctx = egui::Context::default();
        let language = app.language.clone();
        let fade = app.ui.state.lyric_fade_ms;
        let other = view::LANGUAGES
            .iter()
            .position(|(lang, _)| *lang != language)
            .expect("two languages");
        app.apply_settings(&ctx, vec![Intent::Language(other)]);
        app.apply_settings(&ctx, vec![Intent::LyricFadeMs(fade + 100)]);
        app.apply_settings(&ctx, vec![Intent::ResumeLive(true)]);
        // Chosen again: nothing changed, so there is nothing more to give back.
        app.apply_settings(&ctx, vec![Intent::ResumeLive(true)]);

        app.apply_settings(&ctx, vec![Intent::SettingsUndo]);
        assert!(!app.ui.state.resume_live);
        app.apply_settings(&ctx, vec![Intent::SettingsUndo]);
        assert_eq!(app.ui.state.lyric_fade_ms, fade);
        app.apply_settings(&ctx, vec![Intent::SettingsUndo]);
        assert_eq!(app.language, language);
        assert!(app.settings_undo.is_empty());
    }
}
