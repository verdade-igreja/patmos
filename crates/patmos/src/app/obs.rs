//! "Ligar ao OBS": the socket, and the media source a live video is played on.
//!
//! The socket lives in [`patmos_obs::ObsClient`]. Connection rows reconnect when they
//! change. The input name and the two scene names do not: they are baked into the next
//! command. This module never asks OBS to create a source.

use std::time::{Duration, Instant};

use eframe::egui;
use patmos_library::{Library, MediaId, MediaKind, VideoEnd};
use patmos_obs::{ObsPlayback, ObsSettings, ObsStatus, ObsVideoEnd, VideoMoment};

use super::live::VideoCommand;
use super::{PatmosApp, view};

const KEY_ENABLED: &str = "obs_enabled";
const KEY_HOST: &str = "obs_host";
const KEY_PORT: &str = "obs_port";
const KEY_PASSWORD: &str = "obs_password";
const KEY_MEDIA_INPUT: &str = "obs_media_input";
const KEY_SCENE_DURING: &str = "obs_scene_during";
const KEY_SCENE_AFTER: &str = "obs_scene_after";
const DEFAULT_MEDIA_INPUT: &str = "Patmos Vídeo";
const TEST_FOR: Duration = Duration::from_secs(3);

/// Input name and the two scene names. A missing input row is the default name.
pub(super) fn load_playback(library: &Library) -> (String, String, String) {
    let value = |key: &str| match library.setting(key) {
        Ok(value) => value,
        Err(err) => {
            log::warn!("{key}: {err}");
            None
        }
    };
    let input = value(KEY_MEDIA_INPUT).unwrap_or_else(|| DEFAULT_MEDIA_INPUT.to_owned());
    let during = value(KEY_SCENE_DURING).unwrap_or_default();
    let after = value(KEY_SCENE_AFTER).unwrap_or_default();
    (input, during, after)
}

pub(super) fn load_settings(library: &Library) -> ObsSettings {
    let value = |key: &str| match library.setting(key) {
        Ok(value) => value,
        Err(err) => {
            log::warn!("{key}: {err}");
            None
        }
    };
    ObsSettings::parse(
        value(KEY_ENABLED).as_deref(),
        value(KEY_HOST).as_deref(),
        value(KEY_PORT).as_deref(),
        value(KEY_PASSWORD).as_deref(),
    )
}

impl PatmosApp {
    fn commit_obs(&mut self) {
        self.obs_settings.host = self.obs_settings.host.trim().to_owned();
        let port = self
            .obs_port_text
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .unwrap_or(self.obs_settings.port);
        self.obs_settings.port = port;
        self.obs_port_text = port.to_string();
        if self.obs_settings == self.obs_saved {
            return;
        }
        let enabled = if self.obs_settings.enabled { "1" } else { "0" };
        let host = self.obs_settings.host.clone();
        let port = self.obs_port_text.clone();
        // Stored as typed. It is a LAN password, called out under the field.
        let password = self.obs_settings.password.clone();
        self.write_setting(KEY_ENABLED, enabled);
        self.write_setting(KEY_HOST, &host);
        self.write_setting(KEY_PORT, &port);
        self.write_setting(KEY_PASSWORD, &password);
        self.obs_client.configure(self.obs_settings.clone());
        self.obs_saved = self.obs_settings.clone();
    }

    fn commit_playback(&mut self) {
        self.obs_media_input = self.obs_media_input.trim().to_owned();
        self.obs_scene_during = self.obs_scene_during.trim().to_owned();
        self.obs_scene_after = self.obs_scene_after.trim().to_owned();
        let saved = (
            self.obs_media_input.clone(),
            self.obs_scene_during.clone(),
            self.obs_scene_after.clone(),
        );
        if saved == self.obs_playback_saved {
            return;
        }
        self.write_setting(KEY_MEDIA_INPUT, &saved.0);
        self.write_setting(KEY_SCENE_DURING, &saved.1);
        self.write_setting(KEY_SCENE_AFTER, &saved.2);
        self.obs_playback_saved = saved;
    }

    pub(in crate::app) fn obs_video_went_live(&mut self, media: MediaId, end: VideoEnd) {
        let Some(url) = self.remote.obs_media_url(media) else {
            log::info!("obs video skipped: no OBS link or no address on this network");
            return;
        };
        self.obs_send(&VideoMoment::GoLive {
            url,
            end: obs_end(end),
        });
    }

    pub(in crate::app) fn obs_video_ended(&mut self, end: VideoEnd) {
        self.obs_send(&VideoMoment::Ended { end: obs_end(end) });
    }

    /// The video item left the output. One video replaced by another is a new go-live,
    /// which sets the new file, so this is only the stop on the way to a song, a deck,
    /// black, or a failed open.
    pub(in crate::app) fn obs_video_left(&mut self) {
        self.obs_send(&VideoMoment::Cleared);
    }

    pub(in crate::app) fn obs_mirror_transport(
        &mut self,
        commands: &[VideoCommand],
        paused: bool,
        position_ms: u64,
    ) {
        for command in commands {
            let moment = match command {
                VideoCommand::PlayPause if paused => VideoMoment::Pause,
                VideoCommand::PlayPause => VideoMoment::Play,
                VideoCommand::Restart => VideoMoment::Restart,
                VideoCommand::SeekBy(_) | VideoCommand::SeekTo(_) => VideoMoment::Seek {
                    cursor_ms: position_ms,
                },
            };
            self.obs_send(&moment);
        }
    }

    pub(in crate::app) fn obs_pump_test(&mut self, ctx: &egui::Context) {
        let Some(until) = self.obs_test_until else {
            return;
        };
        let now = Instant::now();
        if now < until {
            ctx.request_repaint_after(until.saturating_duration_since(now));
            return;
        }
        self.obs_test_until = None;
        self.obs_queue(&VideoMoment::Cleared);
    }

    fn obs_test_first_video(&mut self) {
        let Some(media) = self
            .media
            .iter()
            .find(|media| media.kind == MediaKind::Video)
        else {
            return;
        };
        let Some(url) = self.remote.obs_media_url(media.id) else {
            log::info!("obs test skipped: no OBS link or no address on this network");
            return;
        };
        self.obs_queue(&VideoMoment::GoLive {
            url,
            end: ObsVideoEnd::Background,
        });
        self.obs_test_until = Some(Instant::now() + TEST_FOR);
    }

    fn obs_send(&mut self, moment: &VideoMoment) {
        self.obs_test_until = None;
        self.obs_queue(moment);
    }

    fn obs_queue(&self, moment: &VideoMoment) {
        for command in patmos_obs::commands_for(moment, &self.obs_plan()) {
            self.obs_client.send(command);
        }
    }

    fn obs_plan(&self) -> ObsPlayback {
        ObsPlayback {
            input: self.obs_media_input.clone(),
            scene_during: nonempty(&self.obs_scene_during),
            scene_after: nonempty(&self.obs_scene_after),
        }
    }
}

/// The OBS page and its mark.
impl PatmosApp {
    /// OBS is switched on and not connected: the menu warns.
    pub(in crate::app) fn obs_warning(&self) -> bool {
        self.obs_settings.enabled
            && !matches!(self.obs_client.status(), ObsStatus::Connected { .. })
    }

    pub(in crate::app) fn obs_page(&mut self, ctx: &egui::Context) -> view::ObsIn {
        let status = self.obs_client.status();
        // The thread cannot ask egui to redraw. While the page is open, poll so a toggle and
        // a closed OBS both show up without the operator moving the mouse.
        if self.obs_settings.enabled || !matches!(status, ObsStatus::Off) {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
        let links = self.obs_links_page();
        view::ObsIn {
            on: self.obs_settings.enabled,
            host: self.obs_settings.host.clone(),
            port: self.obs_port_text.clone(),
            password: self.obs_settings.password.clone(),
            status: status_text(&self.tr, &status),
            tone: status_tone(&status),
            missing_input: self.obs_client.missing_input(),
            media_input: self.obs_media_input.clone(),
            scenes: self
                .obs_client
                .list_scenes()
                .into_iter()
                .map(|scene| scene.name)
                .collect(),
            scene_during: self.obs_scene_during.clone(),
            scene_after: self.obs_scene_after.clone(),
            can_test: self
                .media
                .iter()
                .any(|media| media.kind == MediaKind::Video),
            links,
        }
    }

    /// Applies an intent of the OBS page. Returns whether it was one.
    pub(in crate::app) fn obs_intent(
        &mut self,
        ctx: &egui::Context,
        intent: &view::SettingsIntent,
    ) -> bool {
        use view::SettingsIntent as Intent;
        match intent {
            Intent::ObsSwitch(on) => self.obs_settings.enabled = *on,
            Intent::ObsHost(text) => self.obs_settings.host.clone_from(text),
            Intent::ObsPort(text) => self.obs_port_text = text.chars().take(5).collect(),
            Intent::ObsPassword(text) => self.obs_settings.password.clone_from(text),
            Intent::ObsMediaInput(text) => self.obs_media_input.clone_from(text),
            Intent::ObsSceneDuring(name) => self.obs_scene_during.clone_from(name),
            Intent::ObsSceneAfter(name) => self.obs_scene_after.clone_from(name),
            Intent::ObsCommit => self.commit_obs_pages(),
            Intent::ObsTest => {
                self.obs_test_first_video();
                ctx.request_repaint_after(TEST_FOR);
            }
            _ => return false,
        }
        true
    }

    /// Saves what the page holds: the connection (which reconnects only when it changed) and
    /// the video source and scenes.
    pub(in crate::app) fn commit_obs_pages(&mut self) {
        self.commit_obs();
        self.commit_playback();
    }
}

fn nonempty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn obs_end(end: VideoEnd) -> ObsVideoEnd {
    match end {
        VideoEnd::Background => ObsVideoEnd::Background,
        VideoEnd::Loop => ObsVideoEnd::Loop,
        VideoEnd::Hold => ObsVideoEnd::Hold,
    }
}

/// The status sentence. It names the OBS version or the failure and nothing secret.
fn status_text(tr: &crate::i18n::Tr, status: &ObsStatus) -> String {
    match status {
        ObsStatus::Off => tr.t("obs-status-off"),
        ObsStatus::Connecting => tr.t("obs-status-connecting"),
        ObsStatus::Connected { obs_version } => {
            tr.t_args("obs-status-connected", &[("version", obs_version.clone())])
        }
        ObsStatus::Failed(reason) => match reason.as_str() {
            patmos_obs::FAIL_WRONG_PASSWORD => tr.t("obs-status-wrong-password"),
            patmos_obs::FAIL_NOT_FOUND => tr.t("obs-status-not-found"),
            patmos_obs::FAIL_TIMEOUT => tr.t("obs-status-timeout"),
            other => {
                log::debug!("obs: {other}");
                tr.t("obs-status-other")
            }
        },
    }
}

fn status_tone(status: &ObsStatus) -> view::Tone {
    match status {
        ObsStatus::Connected { .. } => view::Tone::Good,
        ObsStatus::Failed(_) => view::Tone::Warning,
        ObsStatus::Off | ObsStatus::Connecting => view::Tone::Neutral,
    }
}
