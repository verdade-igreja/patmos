//! Counting the monitors, and remembering each screen, before the app starts.
//!
//! egui and eframe never say how many monitors there are; only winit's event loop does, and
//! eframe keeps it private. So this module owns the event loop, wraps eframe's application
//! handler, and reads the screens in `resumed`, just before eframe opens the operator window and
//! runs the app creator. [`screens`] is that list.
//!
//! Owning the loop also lets the projector have a window of its own beside eframe's: its events
//! go to [`crate::app::ProjectorWindow`] and never reach eframe.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

/// One screen the event loop reported, in `available_monitors()` order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// winit's own name, such as `\\.\DISPLAY2` on Windows. Kept to find the screen again.
    pub device: String,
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
            let device = monitor.name().unwrap_or_default();
            Screen {
                name: screen_name(Some(device.as_str())),
                device,
                width: size.width,
                height: size.height,
            }
        })
        .collect()
}

impl Screen {
    /// The stored form: device, name, width and height, separated by tabs.
    #[must_use]
    pub fn to_setting(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}",
            self.device, self.name, self.width, self.height
        )
    }

    /// Reads [`Self::to_setting`]'s form back, or `None` if it is not that form.
    #[must_use]
    pub fn from_setting(value: &str) -> Option<Self> {
        let mut parts = value.split('\t');
        let device = parts.next()?.to_owned();
        let name = parts.next()?.to_owned();
        let width = parts.next()?.parse().ok()?;
        let height = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            device,
            name,
            width,
            height,
        })
    }
}

/// How often the event loop lists the screens again. Listing is a system call; doing it every
/// pass would show on the operator window.
pub const LIST_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Whether `screen` is the saved output. A name alone needs the same size. A device alone is
/// not enough when both names are known and differ.
#[must_use]
pub fn is_saved_screen(saved: &Screen, screen: &Screen) -> bool {
    let names_differ =
        !saved.name.is_empty() && !screen.name.is_empty() && saved.name != screen.name;
    let device = !saved.device.is_empty() && screen.device == saved.device && !names_differ;
    let name_and_size = !saved.name.is_empty()
        && screen.name == saved.name
        && screen.width == saved.width
        && screen.height == saved.height;
    device || name_and_size
}

/// Same physical screen: the device when both have one, else the name.
#[must_use]
pub fn same_screen(left: &Screen, right: &Screen) -> bool {
    if !left.device.is_empty() && !right.device.is_empty() {
        left.device == right.device
    } else {
        !left.name.is_empty() && left.name == right.name
    }
}

/// The index of the saved output screen among `screens`.
///
/// Windows does not always list the screens in the same order, so the index alone can point at
/// the wrong one. The saved index wins if it is one of the matches, else the first match.
/// When nothing matches, the saved index is kept for the caller that only needs a number.
#[must_use]
pub fn find_output(saved_index: usize, saved: Option<&Screen>, screens: &[Screen]) -> usize {
    let Some(saved) = saved else {
        return saved_index;
    };
    let score = |screen: &Screen| {
        if !is_saved_screen(saved, screen) {
            return 0;
        }
        let size = screen.width == saved.width && screen.height == saved.height;
        let device = !saved.device.is_empty() && screen.device == saved.device;
        u8::from(device && size) * 4 + u8::from(size) * 2 + u8::from(device)
    };
    let best = screens.iter().map(score).max().unwrap_or(0);
    if best == 0 {
        return saved_index;
    }
    let mut matches = screens
        .iter()
        .enumerate()
        .filter(|(_, screen)| score(screen) == best)
        .map(|(index, _)| index);
    let first = matches.next().unwrap_or(saved_index);
    if first == saved_index || matches.any(|index| index == saved_index) {
        saved_index
    } else {
        first
    }
}

/// The screen the output may use. `None` when that screen is not in the list.
///
/// One screen left is always the operator's. A missing projector never falls back to another
/// screen.
#[must_use]
pub fn output_screen(
    saved_index: usize,
    saved: Option<&Screen>,
    screens: &[Screen],
) -> Option<usize> {
    if screens.len() <= 1 {
        return None;
    }
    if let Some(saved) = saved {
        let index = find_output(saved_index, Some(saved), screens);
        let found = screens.get(index)?;
        return is_saved_screen(saved, found).then_some(index);
    }
    // Default request is the second screen.
    (saved_index < screens.len()).then_some(saved_index)
}

/// Screens in `now` that were not in `before`, matched by identity, not by size.
#[must_use]
pub fn appeared<'a>(before: &[Screen], now: &'a [Screen]) -> Vec<&'a Screen> {
    now.iter()
        .filter(|screen| !before.iter().any(|old| same_screen(old, screen)))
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
    projector: Option<crate::app::ProjectorWindow>,
    surfaces: crate::gpu_gate::EframeSurfaces,
    listed_at: std::time::Instant,
}

impl Counting<'_> {
    /// Runs `call`, and then what a surface that failed in it needs.
    fn with_eframe(
        &mut self,
        event_loop: &ActiveEventLoop,
        call: impl FnOnce(&mut eframe::EframeWinitApplication<'_>),
    ) {
        let mut call = Some(call);
        let inner = &mut self.inner;
        self.surfaces.run(None, |event| match event {
            Some((id, event)) => inner.window_event(event_loop, id, event),
            None => {
                if let Some(call) = call.take() {
                    call(inner);
                }
            }
        });
    }
}

impl ApplicationHandler<eframe::UserEvent> for Counting<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let screens = listed(event_loop, true);
        self.count.0.store(screens.len(), Ordering::Relaxed);
        remember(screens);
        self.listed_at = std::time::Instant::now();
        self.inner.resumed(event_loop);
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.with_eframe(event_loop, |inner| inner.new_events(event_loop, cause));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: eframe::UserEvent) {
        if let Some(projector) = &mut self.projector
            && projector.user_event(&event)
        {
            return;
        }
        self.with_eframe(event_loop, |inner| inner.user_event(event_loop, event));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(projector) = &mut self.projector
            && projector.window_event(id, &event)
        {
            return;
        }
        let inner = &mut self.inner;
        self.surfaces.run(Some((id, event)), |event| {
            if let Some((id, event)) = event {
                inner.window_event(event_loop, id, event);
            }
        });
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.inner.device_event(event_loop, id, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.listed_at.elapsed() >= LIST_EVERY {
            let screens = listed(event_loop, false);
            if let Ok(mut guard) = SCREENS.lock()
                && *guard != screens
            {
                *guard = screens;
            }
            self.listed_at = std::time::Instant::now();
        }
        self.with_eframe(event_loop, |inner| inner.about_to_wait(event_loop));
        if let Some(projector) = &mut self.projector {
            projector.sync(event_loop);
        }
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        // Its surface uses eframe's GPU device, so it goes first.
        if let Some(projector) = &mut self.projector {
            projector.shut_down();
        }
        self.inner.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.memory_warning(event_loop);
    }
}

/// Like `eframe::run_native`, but the app creator also gets the monitor count, and the window
/// that `projector` asks for is run beside eframe's.
///
/// # Errors
/// The event loop could not be built or run, or the app creator failed.
pub fn run_native(
    app_name: &str,
    options: eframe::NativeOptions,
    projector: Option<Arc<crate::app::ProjectorLink>>,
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
    let mut handler = Counting {
        inner,
        count,
        projector: projector
            .map(|link| crate::app::ProjectorWindow::new(link, event_loop.create_proxy())),
        surfaces: crate::gpu_gate::EframeSurfaces::default(),
        listed_at: std::time::Instant::now(),
    };
    event_loop.run_app(&mut handler)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Screen, find_output};

    fn screen(device: &str, name: &str, width: u32, height: u32) -> Screen {
        Screen {
            device: device.to_owned(),
            name: name.to_owned(),
            width,
            height,
        }
    }

    #[test]
    fn a_screen_is_stored_and_read_back() {
        let projector = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        assert_eq!(
            Screen::from_setting(&projector.to_setting()),
            Some(projector)
        );
        assert_eq!(Screen::from_setting("2"), None);
        assert_eq!(Screen::from_setting("a\tb\twide\t1080"), None);
    }

    #[test]
    fn the_output_follows_its_screen_when_windows_lists_them_in_another_order() {
        let laptop = screen(r"\\.\DISPLAY1", "Built-in", 2560, 1600);
        let projector = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        let before = [laptop.clone(), projector.clone()];
        let after = [projector.clone(), laptop];
        assert_eq!(find_output(1, Some(&projector), &before), 1);
        assert_eq!(find_output(1, Some(&projector), &after), 0);
    }

    #[test]
    fn the_name_finds_the_screen_after_its_device_number_changed() {
        let saved = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        let screens = [
            screen(r"\\.\DISPLAY2", "Built-in", 2560, 1600),
            screen(r"\\.\DISPLAY3", "Epson PJ", 1920, 1080),
        ];
        assert_eq!(find_output(0, Some(&saved), &screens), 1);
    }

    #[test]
    fn twin_screens_are_told_apart_by_size_then_device_then_the_saved_index() {
        let saved = screen(r"\\.\DISPLAY3", "Generic PnP Monitor", 1920, 1080);
        let screens = [
            screen(r"\\.\DISPLAY1", "Generic PnP Monitor", 1366, 768),
            screen(r"\\.\DISPLAY2", "Generic PnP Monitor", 1920, 1080),
            screen(r"\\.\DISPLAY3", "Generic PnP Monitor", 1920, 1080),
        ];
        assert_eq!(find_output(0, Some(&saved), &screens), 2, "device");
        let renumbered = screen(r"\\.\DISPLAY9", "Generic PnP Monitor", 1920, 1080);
        assert_eq!(
            find_output(2, Some(&renumbered), &screens),
            2,
            "saved index"
        );
        assert_eq!(find_output(0, Some(&renumbered), &screens), 1, "first");
    }

    #[test]
    fn without_a_match_or_a_saved_screen_the_saved_index_is_kept() {
        let screens = [screen(r"\\.\DISPLAY1", "Built-in", 2560, 1600)];
        let gone = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        assert_eq!(find_output(1, Some(&gone), &screens), 1);
        assert_eq!(find_output(1, None, &screens), 1);
    }

    #[test]
    fn a_missing_projector_is_not_replaced_by_the_remaining_screen() {
        let laptop = screen(r"\\.\DISPLAY1", "Built-in", 2560, 1600);
        let projector = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        assert_eq!(
            super::output_screen(1, Some(&projector), std::slice::from_ref(&laptop)),
            None
        );
        assert_eq!(
            super::output_screen(1, None, std::slice::from_ref(&laptop)),
            None
        );
        assert_eq!(
            super::output_screen(1, Some(&projector), &[laptop, projector.clone()]),
            Some(1)
        );
    }

    #[test]
    fn a_changing_screen_list_finds_the_projector_when_it_returns_or_moves() {
        let laptop = screen(r"\\.\DISPLAY1", "Built-in", 2560, 1600);
        let projector = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        let only_laptop = [laptop.clone()];
        let both = [laptop.clone(), projector.clone()];
        let swapped = [projector.clone(), laptop];
        assert_eq!(
            super::output_screen(1, Some(&projector), &only_laptop),
            None
        );
        assert_eq!(super::output_screen(1, Some(&projector), &both), Some(1));
        assert_eq!(
            super::output_screen(1, Some(&projector), &only_laptop),
            None
        );
        assert_eq!(super::output_screen(1, Some(&projector), &both), Some(1));
        assert_eq!(super::output_screen(1, Some(&projector), &swapped), Some(0));
        assert_eq!(super::appeared(&only_laptop, &both).len(), 1);
        assert_eq!(super::appeared(&both, &swapped).len(), 0);
    }

    #[test]
    fn twin_generic_names_do_not_put_the_output_on_the_remaining_laptop() {
        let saved = screen(r"\\.\DISPLAY2", "Generic PnP Monitor", 1920, 1080);
        let laptop = screen(r"\\.\DISPLAY1", "Generic PnP Monitor", 1366, 768);
        assert_eq!(
            super::output_screen(1, Some(&saved), std::slice::from_ref(&laptop)),
            None
        );
        let projector = screen(r"\\.\DISPLAY2", "Generic PnP Monitor", 1920, 1080);
        assert_eq!(
            super::output_screen(1, Some(&saved), &[laptop, projector]),
            Some(1)
        );
    }

    #[test]
    fn a_device_number_that_moved_to_the_laptop_is_not_the_projector() {
        let saved = screen(r"\\.\DISPLAY2", "Epson PJ", 1920, 1080);
        let laptop = screen(r"\\.\DISPLAY2", "Built-in", 1366, 768);
        let projector = screen(r"\\.\DISPLAY3", "Epson PJ", 1920, 1080);
        assert_eq!(
            super::output_screen(1, Some(&saved), &[laptop.clone(), projector.clone()]),
            Some(1)
        );
        let twins_saved = screen(r"\\.\DISPLAY2", "Generic PnP Monitor", 1920, 1080);
        let twins_laptop = screen(r"\\.\DISPLAY2", "Generic PnP Monitor", 1366, 768);
        let twins_projector = screen(r"\\.\DISPLAY1", "Generic PnP Monitor", 1920, 1080);
        assert_eq!(
            super::output_screen(1, Some(&twins_saved), &[twins_projector, twins_laptop]),
            Some(0)
        );
    }

    #[test]
    fn a_resolution_change_is_not_a_new_screen() {
        let before = [
            screen("DISPLAY1", "Built-in", 1366, 768),
            screen("DISPLAY2", "Epson PJ", 1920, 1080),
        ];
        let after = [
            screen("DISPLAY1", "Built-in", 1366, 768),
            screen("DISPLAY2", "Epson PJ", 1280, 720),
        ];
        assert!(super::appeared(&before, &after).is_empty());
    }
}
