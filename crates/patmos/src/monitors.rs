//! Counting the monitors, and remembering each screen, before the app starts.
//!
//! egui and eframe never say how many monitors there are; only winit's event loop does, and
//! eframe keeps it private. So this module owns the event loop, wraps eframe's application
//! handler, and reads the screens in `resumed`, just before eframe opens the operator window and
//! runs the app creator. [`screens`] is that list.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

/// One screen the event loop reported, in `available_monitors()` order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

/// Screens from the latest `available_monitors()` walk. Empty until `resumed`.
static SCREENS: Mutex<Vec<Screen>> = Mutex::new(Vec::new());

/// A clone of the screens remembered from the event loop, or empty if the mutex is poisoned.
#[must_use]
pub fn screens() -> Vec<Screen> {
    SCREENS
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

/// `"{name} · {width}×{height}"`. An empty name is `Monitor {index+1}`.
#[must_use]
pub fn screen_label(index: usize, screen: &Screen) -> String {
    let name = if screen.name.is_empty() {
        format!("Monitor {}", index + 1)
    } else {
        screen.name.clone()
    };
    format!("{name} · {}×{}", screen.width, screen.height)
}

fn remember(screens: Vec<Screen>) {
    if let Ok(mut guard) = SCREENS.lock() {
        *guard = screens;
    }
}

fn listed(event_loop: &ActiveEventLoop, log_each: bool) -> Vec<Screen> {
    event_loop
        .available_monitors()
        .enumerate()
        .map(|(index, monitor)| {
            let size = monitor.size();
            if log_each {
                let position = monitor.position();
                log::info!(
                    "monitor {index}: {:?} {}x{} at {},{} scale {}",
                    monitor.name(),
                    size.width,
                    size.height,
                    position.x,
                    position.y,
                    monitor.scale_factor()
                );
            }
            Screen {
                name: screen_name(monitor.name().as_deref()),
                width: size.width,
                height: size.height,
            }
        })
        .collect()
}

/// Windows: the monitor's friendly name. Otherwise the winit name without a leading `\\.\`.
fn screen_name(winit_name: Option<&str>) -> String {
    let raw = winit_name.unwrap_or("");
    #[cfg(windows)]
    if let Some(friendly) = display_string(raw) {
        return friendly;
    }
    raw.strip_prefix(r"\\.\").unwrap_or(raw).to_owned()
}

/// `DeviceString` from `EnumDisplayDevicesW` for `device` (`\\.\DISPLAYn`). Empty is not a name.
#[cfg(windows)]
fn display_string(device: &str) -> Option<String> {
    if device.is_empty() {
        return None;
    }
    let mut wide: Vec<u16> = device.encode_utf16().collect();
    wide.push(0);
    let mut info = DisplayDeviceW {
        cb: DISPLAY_DEVICEW_SIZE,
        device_name: [0; 32],
        device_string: [0; 128],
        state_flags: 0,
        device_id: [0; 128],
        device_key: [0; 128],
    };
    let ok = unsafe { EnumDisplayDevicesW(wide.as_ptr(), 0, &mut info, 0) };
    if ok == 0 {
        return None;
    }
    let end = info
        .device_string
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(info.device_string.len());
    let name = String::from_utf16_lossy(&info.device_string[..end]);
    let name = name.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_owned())
    }
}

/// `DISPLAY_DEVICEW.cb`. The layout below is that many bytes.
#[cfg(windows)]
const DISPLAY_DEVICEW_SIZE: u32 = 840;

#[cfg(windows)]
const _: () = assert!(std::mem::size_of::<DisplayDeviceW>() == DISPLAY_DEVICEW_SIZE as usize);

#[cfg(windows)]
#[repr(C)]
struct DisplayDeviceW {
    cb: u32,
    device_name: [u16; 32],
    device_string: [u16; 128],
    state_flags: u32,
    device_id: [u16; 128],
    device_key: [u16; 128],
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplayDevicesW(
        device: *const u16,
        dev_num: u32,
        display_device: *mut DisplayDeviceW,
        flags: u32,
    ) -> i32;
}

/// Stored in the count until `resumed` has run.
const UNKNOWN: usize = usize::MAX;

/// The monitor count, shared with the app creator. `None` until the event loop has resumed.
#[derive(Clone)]
pub struct MonitorCount(Arc<AtomicUsize>);

impl MonitorCount {
    fn new() -> Self {
        Self(Arc::new(AtomicUsize::new(UNKNOWN)))
    }

    #[must_use]
    pub fn get(&self) -> Option<usize> {
        match self.0.load(Ordering::Relaxed) {
            UNKNOWN => None,
            count => Some(count),
        }
    }
}

struct Counting<'a> {
    inner: eframe::EframeWinitApplication<'a>,
    count: MonitorCount,
}

impl ApplicationHandler<eframe::UserEvent> for Counting<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let screens = listed(event_loop, true);
        self.count.0.store(screens.len(), Ordering::Relaxed);
        remember(screens);
        self.inner.resumed(event_loop);
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.inner.new_events(event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: eframe::UserEvent) {
        self.inner.user_event(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.inner.window_event(event_loop, id, event);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.inner.device_event(event_loop, id, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let screens = listed(event_loop, false);
        if let Ok(mut guard) = SCREENS.lock()
            && *guard != screens
        {
            *guard = screens;
        }
        self.inner.about_to_wait(event_loop);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.memory_warning(event_loop);
    }
}

/// Like `eframe::run_native`, but the app creator also gets the monitor count.
///
/// # Errors
/// The event loop could not be built or run, or the app creator failed.
pub fn run_native(
    app_name: &str,
    options: eframe::NativeOptions,
    creator: impl FnOnce(
        &eframe::CreationContext<'_>,
        Option<usize>,
    ) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>>
    + 'static,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = winit::event_loop::EventLoop::with_user_event().build()?;
    let count = MonitorCount::new();
    let seen = count.clone();
    let inner = eframe::create_native(
        app_name,
        options,
        Box::new(move |creation| creator(creation, seen.get())),
        &event_loop,
    );
    let mut handler = Counting { inner, count };
    event_loop.run_app(&mut handler)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Screen, screen_label};

    #[test]
    fn screen_label_names_the_monitor_and_its_resolution() {
        let named = Screen {
            name: "Dell U2720Q".to_owned(),
            width: 1920,
            height: 1080,
        };
        assert_eq!(screen_label(0, &named), "Dell U2720Q · 1920×1080");

        let unnamed = Screen {
            name: String::new(),
            width: 1920,
            height: 1080,
        };
        assert_eq!(screen_label(0, &unnamed), "Monitor 1 · 1920×1080");
    }
}
