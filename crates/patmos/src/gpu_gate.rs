//! Keeps the threads that use the GPU apart while a window's surface is configured.
//!
//! All windows, videos and large pictures share one device. wgpu configures a surface (at every
//! resize) only when the device is idle, and fails when another thread submits work while it
//! waits. By default that failure ends the app. Here:
//! - a thread that submits work holds [`submitting`] meanwhile;
//! - the projector's thread configures its surface under [`alone`];
//! - eframe configures the other surfaces inside its own calls, out of reach. A failed one keeps
//!   its old configuration, so [`EframeSurfaces`] lets it pass and has it done again under
//!   [`alone`]. A new surface has no old configuration: it is made under [`alone`] at once.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, wgpu};
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::window::WindowId;

static GATE: RwLock<()> = RwLock::new(());

/// eframe failed to configure a surface.
static FAILED: AtomicBool = AtomicBool::new(false);
/// Refused operations so far.
static REFUSED: AtomicUsize = AtomicUsize::new(0);

/// eframe is about to make a surface.
static NEW_SURFACE: AtomicBool = AtomicBool::new(false);

/// Held by a thread other than the window thread while it submits work. Never while it waits
/// for the window thread.
pub(crate) fn submitting() -> RwLockReadGuard<'static, ()> {
    GATE.read().unwrap_or_else(PoisonError::into_inner)
}

/// Held while a surface is configured: no other thread submits.
pub(crate) fn alone() -> RwLockWriteGuard<'static, ()> {
    GATE.write().unwrap_or_else(PoisonError::into_inner)
}

/// eframe opens a window in this pass or the next one.
pub(crate) fn expect_new_surface() {
    NEW_SURFACE.store(true, Ordering::Release);
}

/// Hears from eframe when a surface was lost: it makes a new one at the next paint.
pub(crate) fn hear_lost_surfaces(config: &mut WgpuConfiguration) {
    let decide = Arc::clone(&config.on_surface_status);
    config.on_surface_status = Arc::new(move |status| {
        if matches!(status, wgpu::CurrentSurfaceTexture::Lost) {
            expect_new_surface();
        }
        decide(status)
    });
}

/// Has the card's memory reserved in blocks of 8 to 16 MB. With wgpu's default of up to
/// 256 MB, reserving the next block while a 4K picture came in held the window's frame about
/// 35 ms. A resource that does not fit a block gets one of its own.
pub(crate) fn reserve_small_blocks(config: &mut WgpuConfiguration) {
    if let WgpuSetup::CreateNew(new) = &mut config.wgpu_setup {
        let inner = Arc::clone(&new.device_descriptor);
        new.device_descriptor = Arc::new(move |adapter| {
            let mut descriptor = inner(adapter);
            descriptor.memory_hints = wgpu::MemoryHints::Manual {
                suballocated_device_memory_block_size: (8 << 20)..(16 << 20),
            };
            descriptor
        });
    }
}

/// How many refused operations are written to the log; a broken one can repeat every frame.
const LOGGED: usize = 20;

/// Out of memory or a fault inside wgpu: nothing after it can be trusted. A refused operation
/// (validation) only loses what it was drawing.
fn ends_the_app(error: &wgpu::Error) -> bool {
    !matches!(error, wgpu::Error::Validation { .. })
}

/// Lets a failed configure and a refused operation pass: a service goes on with one picture
/// missing. The other GPU errors end the app, as wgpu does.
pub(crate) fn survive_busy_configures(device: &wgpu::Device) {
    device.on_uncaptured_error(Arc::new(|error: wgpu::Error| {
        if is_busy_configure(&error.to_string()) {
            log::warn!("the GPU was busy while a window changed size; configuring it again");
            FAILED.store(true, Ordering::Release);
        } else if ends_the_app(&error) {
            log::error!("wgpu error: {error}");
            panic!("wgpu error: {error}");
        } else if REFUSED.fetch_add(1, Ordering::Relaxed) < LOGGED {
            log::error!("wgpu error, going on: {error}");
        }
    }));
}

/// wgpu does not export the error's type, only its text.
fn is_busy_configure(error: &str) -> bool {
    error.contains("Failed to wait for GPU to come idle before reconfiguring the Surface")
}

/// Runs eframe's event handling, and repairs what [`survive_busy_configures`] let pass.
#[derive(Default)]
pub(crate) struct EframeSurfaces {
    windows: Vec<WindowId>,
}

impl EframeSurfaces {
    /// `handle` gives an event to eframe. `event` is `None` for a call that is not a window's.
    pub(crate) fn run(
        &mut self,
        event: Option<(WindowId, WindowEvent)>,
        mut handle: impl FnMut(Option<(WindowId, WindowEvent)>),
    ) {
        if let Some((id, event)) = &event {
            match event {
                WindowEvent::Destroyed => self.windows.retain(|window| window != id),
                _ if !self.windows.contains(id) => self.windows.push(*id),
                _ => {}
            }
        }
        let new_surface = NEW_SURFACE.load(Ordering::Acquire);
        if new_surface && matches!(event, Some((_, WindowEvent::RedrawRequested))) {
            // Before the call: a surface that is lost again in it asks again.
            NEW_SURFACE.store(false, Ordering::Release);
        }
        let held = new_surface.then(alone);
        handle(event);
        drop(held);
        if !self.windows.is_empty() && FAILED.swap(false, Ordering::AcqRel) {
            let _alone = alone();
            for id in &self.windows {
                // eframe reads the size from the window. This one is not used.
                let resized = WindowEvent::Resized(PhysicalSize::default());
                handle(Some((*id, resized)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_operation_does_not_end_the_app() {
        let refused = wgpu::Error::Validation {
            source: "refused".into(),
            description: "refused".to_owned(),
        };
        assert!(!ends_the_app(&refused));
        let full = wgpu::Error::OutOfMemory {
            source: "full".into(),
        };
        assert!(ends_the_app(&full));
    }

    #[test]
    fn only_the_busy_configure_is_survived() {
        assert!(is_busy_configure(
            "Validation Error\n\nCaused by:\n  In Surface::configure\n    Failed to wait for GPU \
             to come idle before reconfiguring the Surface\n"
        ));
        assert!(!is_busy_configure(
            "Validation Error\n\nCaused by:\n  In Surface::configure\n    Invalid surface\n"
        ));
    }

    /// One test, because the flags are the process's.
    #[test]
    fn a_failed_configure_is_done_again_alone_and_a_new_surface_is_made_alone() {
        let mut surfaces = EframeSurfaces::default();
        let id = WindowId::dummy();
        let is_alone = || GATE.try_read().is_err();
        let mut calls = Vec::new();
        surfaces.run(Some((id, WindowEvent::Focused(true))), |event| {
            calls.push((event.map(|(_, event)| event), is_alone()));
            if calls.len() == 1 {
                FAILED.store(true, Ordering::Release);
            }
        });
        let resized = WindowEvent::Resized(PhysicalSize::default());
        assert_eq!(
            calls,
            [
                (Some(WindowEvent::Focused(true)), false),
                (Some(resized), true)
            ]
        );

        expect_new_surface();
        let mut held = Vec::new();
        for event in [None, Some((id, WindowEvent::RedrawRequested)), None] {
            surfaces.run(event, |_| held.push(is_alone()));
        }
        assert_eq!(held, [true, true, false], "until the paint that makes it");
    }
}
