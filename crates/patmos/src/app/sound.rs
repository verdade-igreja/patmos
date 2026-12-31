//! Output device, volume and mute for a live video.
//!
//! The three values live in the v5 `settings` table. Absent keys are the defaults: the system
//! output, volume 100, not muted. Background videos stay silent and do not read this.
//!
//! [`patmos_video::audio_devices`] opens an mpv core, so the list is collected on a worker and
//! polled on the UI thread. The popup is an [`egui::Area`] rather than [`egui::Popup`]: the
//! device combo is itself a popup, and egui keeps only one popup open.

use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;
use patmos_library::Library;
use patmos_video::{AudioDevice, AudioOutput};

use super::{PatmosApp, view};

const KEY_DEVICE: &str = "audio_device";
const KEY_VOLUME: &str = "video_volume";
const KEY_MUTED: &str = "video_muted";
const DEFAULT_VOLUME: u8 = 100;

/// What a new live video opens with, and what the sound popup edits.
pub(in crate::app) struct SoundSettings {
    /// mpv device name. `None` is the system default (`AudioOutput::Default`).
    device: Option<String>,
    /// 0–100. Mute does not change this.
    volume: u8,
    muted: bool,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            device: None,
            volume: DEFAULT_VOLUME,
            muted: false,
        }
    }
}

impl SoundSettings {
    /// Keys that have no row use the defaults. A bad volume string does too.
    /// An empty device name, and mpv's `"auto"`, are the system default.
    pub(in crate::app) fn load(library: &Library) -> Self {
        let device = match library.setting(KEY_DEVICE) {
            Ok(value) => normalize_device(value),
            Err(err) => {
                log::warn!("audio_device: {err}");
                None
            }
        };
        let volume = match library.setting(KEY_VOLUME) {
            Ok(value) => value
                .as_deref()
                .and_then(parse_volume)
                .unwrap_or(DEFAULT_VOLUME),
            Err(err) => {
                log::warn!("video_volume: {err}");
                DEFAULT_VOLUME
            }
        };
        let muted = match library.setting(KEY_MUTED) {
            Ok(value) => value.as_deref() == Some("1"),
            Err(err) => {
                log::warn!("video_muted: {err}");
                false
            }
        };
        Self {
            device,
            volume,
            muted,
        }
    }

    pub(in crate::app) fn device(&self) -> Option<&str> {
        self.device.as_deref()
    }

    pub(in crate::app) fn volume_percent(&self) -> u8 {
        self.volume
    }

    pub(in crate::app) fn is_muted(&self) -> bool {
        self.muted
    }

    /// Handle volume. Mute is 0; otherwise the stored percent divided by 100.
    pub(in crate::app) fn audible_volume(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            f32::from(self.volume) / 100.0
        }
    }

    pub(in crate::app) fn audio_output(&self) -> AudioOutput {
        match &self.device {
            Some(name) => AudioOutput::Device(name.clone()),
            None => AudioOutput::Default,
        }
    }

    /// Value written for [`KEY_DEVICE`]. Empty means the system default.
    fn stored_device(&self) -> String {
        self.device.clone().unwrap_or_default()
    }

    fn set_volume(&mut self, volume: u8) -> bool {
        let volume = volume.min(DEFAULT_VOLUME);
        if self.volume == volume {
            return false;
        }
        self.volume = volume;
        true
    }

    fn set_muted(&mut self, muted: bool) -> bool {
        if self.muted == muted {
            return false;
        }
        self.muted = muted;
        true
    }

    fn set_device(&mut self, device: Option<String>) -> bool {
        let device = normalize_device(device);
        if self.device == device {
            return false;
        }
        self.device = device;
        true
    }
}

fn normalize_device(value: Option<String>) -> Option<String> {
    value.filter(|name| !name.is_empty() && name != "auto")
}

fn parse_volume(value: &str) -> Option<u8> {
    let parsed = value.parse().ok()?;
    (parsed <= DEFAULT_VOLUME).then_some(parsed)
}

/// Device list from a short-lived mpv core. [`Self::request`] is the only start, and it
/// does not call into mpv on the caller.
pub(in crate::app) struct AudioDevices {
    tx: Sender<Vec<AudioDevice>>,
    rx: Receiver<Vec<AudioDevice>>,
    started: bool,
    inflight: bool,
    devices: Vec<AudioDevice>,
}

impl AudioDevices {
    pub(in crate::app) fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            started: false,
            inflight: false,
            devices: Vec::new(),
        }
    }

    /// Start the worker once. A failed spawn can be tried again.
    pub(in crate::app) fn request(&mut self) {
        if self.started || self.inflight {
            return;
        }
        let tx = self.tx.clone();
        match std::thread::Builder::new()
            .name("patmos-audio-devices".to_owned())
            .spawn(move || {
                let _ = tx.send(patmos_video::audio_devices());
            }) {
            Ok(_) => {
                self.started = true;
                self.inflight = true;
            }
            Err(err) => log::warn!("could not list audio devices: {err}"),
        }
    }

    pub(in crate::app) fn poll(&mut self) {
        while let Ok(devices) = self.rx.try_recv() {
            self.devices = devices;
            self.inflight = false;
        }
    }

    fn is_inflight(&self) -> bool {
        self.inflight
    }

    fn snapshot(&self) -> Vec<AudioDevice> {
        self.devices.clone()
    }
}

impl PatmosApp {
    /// Write a pending edit. The guard is dropped before the caller draws anything else.
    pub(in crate::app) fn flush_sound(&mut self) {
        if !self.sound_dirty {
            return;
        }
        let device = self.sound.stored_device();
        let volume = self.sound.volume_percent().to_string();
        let muted = if self.sound.is_muted() { "1" } else { "0" };
        let saved: Result<(), patmos_library::LibraryError> = {
            let mut library = super::lock_library(&self.library);
            library
                .set_setting(KEY_DEVICE, &device)
                .and_then(|()| library.set_setting(KEY_VOLUME, &volume))
                .and_then(|()| library.set_setting(KEY_MUTED, muted))
        };
        match saved {
            Ok(()) => self.sound_dirty = false,
            Err(err) => self.notice.problem(super::library_notice(&self.tr, &err)),
        }
    }

    /// The video bar's slider. Mute keeps the stored percent for when it is turned off.
    pub(in crate::app) fn set_sound_volume(&mut self, percent: u8) {
        if self.sound.set_volume(percent) {
            self.note_sound();
        }
    }

    pub(in crate::app) fn set_sound_muted(&mut self, muted: bool) {
        if self.sound.set_muted(muted) {
            self.note_sound();
        }
    }

    /// The handle changes now. The settings row is written after this frame's panels.
    fn note_sound(&mut self) {
        self.sound_dirty = true;
        self.apply_live_sound();
    }
}

/// The Som page. The device, the global volume and mute; the video bar's slider
/// and "Mudo" change the same values.
impl PatmosApp {
    pub(in crate::app) fn sound_page(&mut self, ctx: &egui::Context) -> view::SoundIn {
        self.audio_devices.request();
        self.audio_devices.poll();
        if self.audio_devices.is_inflight() {
            ctx.request_repaint();
        }
        let devices = self.audio_devices.snapshot();
        let current = self.sound.device().map(str::to_owned);
        let mut choices = vec![view::DeviceChoice {
            name: None,
            label: self.tr.t("sound-default"),
        }];
        for device in &devices {
            // `"auto"` is mpv's name for the default. The first row is that choice.
            if device.name == "auto" {
                continue;
            }
            choices.push(view::DeviceChoice {
                name: Some(device.name.clone()),
                label: device_label(&devices, &device.name),
            });
        }
        // A saved device that is not plugged in stays on the list, so the choice is kept.
        if let Some(name) = &current
            && !devices.iter().any(|device| device.name == *name)
        {
            choices.push(view::DeviceChoice {
                name: Some(name.clone()),
                label: name.clone(),
            });
        }
        let selected = choices.iter().position(|choice| choice.name == current);
        view::SoundIn {
            devices: choices,
            selected,
            loading: self.audio_devices.is_inflight(),
            volume: f32::from(self.sound.volume_percent()) / 100.0,
            percent: self.sound.volume_percent(),
            muted: self.sound.is_muted(),
            test: self.can_test_sound() && self.sound_test.is_none(),
        }
    }

    /// Applies an intent of the Som page. Returns whether it was one.
    pub(in crate::app) fn sound_intent(
        &mut self,
        intent: &view::SettingsIntent,
        ctx: &egui::Context,
    ) -> bool {
        use view::SettingsIntent as Intent;
        match intent {
            Intent::SoundDevice(device) => {
                if self.sound.set_device(device.clone()) {
                    self.note_sound();
                }
            }
            Intent::SoundVolume(fraction) => {
                self.set_sound_volume((fraction.clamp(0.0, 1.0) * 100.0).round() as u8);
            }
            Intent::SoundMute(muted) => self.set_sound_muted(*muted),
            Intent::SoundTest => self.test_sound(ctx),
            _ => return false,
        }
        true
    }
}

fn device_label(devices: &[AudioDevice], name: &str) -> String {
    devices
        .iter()
        .find(|device| device.name == name)
        .map(|device| {
            if device.description.is_empty() {
                device.name.clone()
            } else {
                device.description.clone()
            }
        })
        .unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use patmos_video::AudioOutput;

    use super::{DEFAULT_VOLUME, KEY_DEVICE, KEY_MUTED, KEY_VOLUME, SoundSettings};

    #[test]
    fn sound_settings_default_when_the_keys_are_absent() {
        assert_eq!(KEY_DEVICE, "audio_device");
        assert_eq!(KEY_VOLUME, "video_volume");
        assert_eq!(KEY_MUTED, "video_muted");
        assert_eq!(DEFAULT_VOLUME, 100);

        let mut library = patmos_library::Library::open_in_memory().unwrap();
        let fresh = SoundSettings::load(&library);
        assert_eq!(fresh.device(), None);
        assert_eq!(fresh.volume_percent(), 100);
        assert!(!fresh.is_muted());
        assert!((fresh.audible_volume() - 1.0).abs() < f32::EPSILON);
        assert_eq!(fresh.audio_output(), AudioOutput::Default);

        library.set_setting(KEY_VOLUME, "40").unwrap();
        library.set_setting(KEY_MUTED, "1").unwrap();
        library.set_setting(KEY_DEVICE, "pulse/hdmi").unwrap();
        let mut stored = SoundSettings::load(&library);
        assert_eq!(stored.volume_percent(), 40);
        assert!(stored.is_muted());
        assert!((stored.audible_volume()).abs() < f32::EPSILON);
        assert_eq!(
            stored.audio_output(),
            AudioOutput::Device("pulse/hdmi".to_owned())
        );
        // Mute leaves the stored percent alone, so clearing it restores that level.
        assert!(stored.set_muted(false));
        assert_eq!(stored.volume_percent(), 40);
        assert!((stored.audible_volume() - f32::from(40_u8) / 100.0).abs() < f32::EPSILON);

        library.set_setting(KEY_VOLUME, "nope").unwrap();
        library.set_setting(KEY_MUTED, "0").unwrap();
        library.set_setting(KEY_DEVICE, "").unwrap();
        let fallback = SoundSettings::load(&library);
        assert_eq!(fallback.volume_percent(), 100);
        assert!(!fallback.is_muted());
        assert_eq!(fallback.device(), None);
        assert_eq!(fallback.audio_output(), AudioOutput::Default);

        library.set_setting(KEY_VOLUME, "0").unwrap();
        library.set_setting(KEY_MUTED, "0").unwrap();
        library.set_setting(KEY_DEVICE, "auto").unwrap();
        let zero = SoundSettings::load(&library);
        assert_eq!(zero.volume_percent(), 0);
        assert!((zero.audible_volume()).abs() < f32::EPSILON);
        assert_eq!(zero.audio_output(), AudioOutput::Default);

        library.set_setting(KEY_VOLUME, "101").unwrap();
        library.set_setting(KEY_MUTED, "2").unwrap();
        let invalid = SoundSettings::load(&library);
        assert_eq!(invalid.volume_percent(), 100);
        assert!(!invalid.is_muted());
    }
}
