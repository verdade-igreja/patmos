//! The projector window, painted by its own thread.
//!
//! Three parts:
//! - [`ProjectorLink`]: the operator window says here what window it wants, and reads how it is.
//! - [`ProjectorWindow`]: the main thread's side. It owns the winit window and does every window
//!   call (macOS and Windows allow them on no other thread), and turns its keys into commands.
//! - [`render`]: the thread that paints and presents. A busy operator window does not stop it.
//!
//! `PATMOS_OUTPUT=viewport` turns all this off: the output is then a deferred viewport that
//! eframe paints on the operator window's thread, as before. The same happens by itself when the
//! window or its thread fails again and again.

mod render;
mod wake;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::UserEvent;
use eframe::egui;
use eframe::egui_wgpu::RenderState;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

use super::output_frame::{self, OutputFrames};
use super::shared::Shared;
use render::{Control, Geometry, RenderThread, Screen};

pub(in crate::app) use wake::Waker;

/// Set to `viewport` for the old output window.
const OUTPUT_ENV: &str = "PATMOS_OUTPUT";

/// How often the window's state is read again while nothing happens to it.
const LOOK_AGAIN: Duration = Duration::from_millis(500);

/// Quitting waits this long for the render thread.
const LAST_FRAME: Duration = Duration::from_secs(2);

/// A thread that ran this long before it failed starts the count of failures again.
const HEALTHY: Duration = Duration::from_secs(10);

/// Failures in a row before the output goes back to the deferred viewport.
const FAILURES: u32 = 3;

/// What the render thread and the keys read. Handles only: cheap to clone.
#[derive(Clone)]
pub(in crate::app) struct Source {
    pub(in crate::app) gpu: RenderState,
    /// The operator window's context, woken by what happens here.
    pub(in crate::app) ctx: egui::Context,
    pub(in crate::app) shared: Arc<Mutex<Shared>>,
    pub(in crate::app) frames: Arc<OutputFrames>,
    pub(in crate::app) output_id: egui::ViewportId,
}

struct Wanted {
    builder: egui::ViewportBuilder,
    source: Source,
}

/// Between the operator window and [`ProjectorWindow`].
#[derive(Default)]
pub struct ProjectorLink {
    /// `None` while the projection is off.
    wanted: Mutex<Option<Wanted>>,
    info: Mutex<egui::ViewportInfo>,
    failed: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ProjectorLink {
    /// `None` when `PATMOS_OUTPUT=viewport` asks for the old output window.
    #[must_use]
    pub fn from_env() -> Option<Arc<Self>> {
        let own_thread = own_thread_wanted(std::env::var(OUTPUT_ENV).ok().as_deref());
        log::info!(
            "output window: {}",
            if own_thread {
                "its own render thread"
            } else {
                "deferred viewport (PATMOS_OUTPUT)"
            }
        );
        own_thread.then(Arc::default)
    }

    /// Asks for the window, or for `builder`'s changes to it. The main thread applies them when
    /// the operator window's pass is over.
    pub(in crate::app) fn show(
        &self,
        builder: egui::ViewportBuilder,
        source: impl FnOnce() -> Source,
    ) {
        let mut wanted = lock(&self.wanted);
        match &mut *wanted {
            Some(wanted) => wanted.builder = builder,
            None => {
                *wanted = Some(Wanted {
                    builder,
                    source: source(),
                });
            }
        }
    }

    pub(in crate::app) fn hide(&self) {
        *lock(&self.wanted) = None;
    }

    pub(in crate::app) fn info(&self) -> egui::ViewportInfo {
        lock(&self.info).clone()
    }

    /// The window could not be kept up. The operator window shows the deferred viewport instead.
    pub(in crate::app) fn has_failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
}

fn own_thread_wanted(setting: Option<&str>) -> bool {
    !setting.is_some_and(|value| value.trim().eq_ignore_ascii_case("viewport"))
}

/// Lets the render thread wake the main thread without touching the operator window's context,
/// whose lock is held while that window tessellates.
struct Notifier {
    proxy: EventLoopProxy<UserEvent>,
    asked: Arc<AtomicBool>,
    output_id: egui::ViewportId,
}

impl Notifier {
    fn notify(&self) {
        self.asked.store(true, Ordering::Release);
        // The loop is gone only when the app is.
        let _ = self.proxy.send_event(UserEvent::RequestRepaint {
            viewport_id: self.output_id,
            when: Instant::now(),
            cumulative_pass_nr: 0,
        });
    }
}

/// Tells the main thread that the render thread ended, a panic included.
struct Farewell(Notifier);

impl Drop for Farewell {
    fn drop(&mut self) {
        self.0.notify();
    }
}

struct Painter {
    control: Arc<Control>,
    thread: JoinHandle<Screen>,
    started: Instant,
}

/// The open window. Fields drop in this order: the surface lives in `painter`.
struct Open {
    painter: Option<Painter>,
    keys: egui_winit::State,
    info: egui::ViewportInfo,
    looked: Instant,
    builder: egui::ViewportBuilder,
    source: Source,
    window: Arc<Window>,
}

/// A window whose thread was told to stop.
struct Closing {
    painter: Painter,
    window: Arc<Window>,
}

/// The main thread's side of the projector window.
pub struct ProjectorWindow {
    link: Arc<ProjectorLink>,
    proxy: EventLoopProxy<UserEvent>,
    asked: Arc<AtomicBool>,
    open: Option<Open>,
    closing: Vec<Closing>,
    failures: u32,
}

impl ProjectorWindow {
    #[must_use]
    pub fn new(link: Arc<ProjectorLink>, proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            link,
            proxy,
            asked: Arc::default(),
            open: None,
            closing: Vec::new(),
            failures: 0,
        }
    }

    /// Runs before the event loop sleeps, so after every pass of the operator window: opens,
    /// changes or closes the window as asked, and puts back a minimized one.
    pub fn sync(&mut self, event_loop: &ActiveEventLoop) {
        self.let_go_of_closed();
        let link = Arc::clone(&self.link);
        let wanted = lock(&link.wanted);
        let Some(wanted) = wanted.as_ref().filter(|_| !link.has_failed()) else {
            drop(wanted);
            self.close();
            return;
        };
        if let Some(open) = &mut self.open
            && open.builder != wanted.builder
            && open.change(wanted.builder.clone())
        {
            self.close();
        }
        if self.open.is_none() {
            match Open::new(event_loop, wanted) {
                Ok(open) => self.open = Some(open),
                Err(err) => {
                    log::error!("the projector window did not open: {err}");
                    self.count_failure(&wanted.source);
                    return;
                }
            }
        }
        let source = wanted.source.clone();
        self.keep_painting(&source);
        if let Some(open) = &mut self.open {
            if open.looked.elapsed() >= LOOK_AGAIN {
                open.look();
            }
            open.restore();
            *lock(&link.info) = open.info.clone();
        }
    }

    /// Starts the render thread, and again after it lost its surface or failed.
    fn keep_painting(&mut self, source: &Source) {
        let Some(open) = &mut self.open else {
            return;
        };
        if let Some(painter) = open.painter.take_if(|painter| painter.thread.is_finished()) {
            if painter.started.elapsed() >= HEALTHY {
                self.failures = 0;
            }
            let lost = painter.control.is_lost();
            // The old surface goes before the new one: some systems allow one per window.
            let ended = painter.thread.join().map(drop);
            if !lost || ended.is_err() || painter.started.elapsed() < HEALTHY {
                log::error!("the projector's thread stopped; starting it again");
                self.count_failure(source);
            }
        }
        if self.link.has_failed() {
            return;
        }
        let Some(open) = &mut self.open else {
            return;
        };
        if open.painter.is_some() {
            return;
        }
        let notifier = || Notifier {
            proxy: self.proxy.clone(),
            asked: Arc::clone(&self.asked),
            output_id: source.output_id,
        };
        match open.start_painter(notifier(), Farewell(notifier())) {
            Ok(painter) => open.painter = Some(painter),
            Err(err) => {
                log::error!("the projector cannot paint: {err}");
                self.count_failure(source);
            }
        }
    }

    fn count_failure(&mut self, source: &Source) {
        self.failures += 1;
        if self.failures >= FAILURES {
            log::error!("the projector goes back to the operator window's thread");
            self.link.failed.store(true, Ordering::Release);
        }
        // Tries again, or shows the deferred viewport.
        source.ctx.request_repaint_after(LOOK_AGAIN);
    }

    /// Handles an event of the projector window. `false` when it is of another window.
    pub fn window_event(&mut self, id: WindowId, event: &WindowEvent) -> bool {
        let Some(open) = self.open.as_mut().filter(|open| open.window.id() == id) else {
            // Late events of a window that is closing: eframe does not know it either.
            return self.closing.iter().any(|closing| closing.window.id() == id);
        };
        open.event(event);
        *lock(&self.link.info) = open.info.clone();
        true
    }

    /// Handles a wake from the render thread. `false` when `event` is eframe's.
    pub fn user_event(&mut self, event: &UserEvent) -> bool {
        // The other events are a screen reader's, for eframe's own window.
        let UserEvent::RequestRepaint { viewport_id, .. } = event else {
            return false;
        };
        let Some(open) = &self.open else {
            return false;
        };
        if *viewport_id != open.source.output_id || !self.asked.swap(false, Ordering::AcqRel) {
            return false;
        }
        open.source.ctx.request_repaint();
        true
    }

    fn close(&mut self) {
        let Some(mut open) = self.open.take() else {
            return;
        };
        open.window.set_visible(false);
        *lock(&self.link.info) = egui::ViewportInfo::default();
        if let Some(painter) = open.painter.take() {
            painter.control.stop();
            open.source.frames.waker().wake();
            self.closing.push(Closing {
                painter,
                window: Arc::clone(&open.window),
            });
        }
    }

    fn let_go_of_closed(&mut self) {
        for closed in self
            .closing
            .extract_if(.., |closing| closing.painter.thread.is_finished())
        {
            closed.finish();
        }
    }

    /// Before the event loop ends: the surface goes, then the window.
    pub fn shut_down(&mut self) {
        self.close();
        let until = Instant::now() + LAST_FRAME;
        while Instant::now() < until {
            self.let_go_of_closed();
            if self.closing.is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        log::warn!("the projector's thread did not stop in time");
        // Dropping the window under a running surface could crash; the process ends anyway.
        self.closing.drain(..).for_each(std::mem::forget);
    }
}

impl Closing {
    fn finish(self) {
        // A panic was logged by the panic hook. The surface drops here, before the window.
        let _ = self.painter.thread.join().map(drop);
    }
}

impl Open {
    fn new(event_loop: &ActiveEventLoop, wanted: &Wanted) -> Result<Self, String> {
        let source = wanted.source.clone();
        // Sizes in the builder are in points of the operator window's zoom, as eframe reads them.
        let window = egui_winit::create_window(&source.ctx, event_loop, &wanted.builder)
            .map_err(|err| err.to_string())?;
        let keys = egui_winit::State::new(
            egui::Context::default(),
            egui::ViewportId::ROOT,
            event_loop,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let mut info = egui::ViewportInfo::default();
        egui_winit::update_viewport_info(&mut info, &source.ctx, &window, true);
        Ok(Self {
            painter: None,
            keys,
            info,
            looked: Instant::now(),
            builder: wanted.builder.clone(),
            source,
            window: Arc::new(window),
        })
    }

    fn start_painter(&self, notifier: Notifier, farewell: Farewell) -> Result<Painter, String> {
        let screen = Screen::new(&self.source.gpu, Arc::clone(&self.window))?;
        let control = Arc::new(Control::default());
        control.set_geometry(self.geometry());
        let (source, for_thread) = (self.source.clone(), Arc::clone(&control));
        let thread = std::thread::Builder::new()
            .name("patmos-projector".to_owned())
            .spawn(move || {
                let _farewell = farewell;
                RenderThread::new(source, for_thread, notifier, screen).run()
            })
            .map_err(|err| err.to_string())?;
        Ok(Painter {
            control,
            thread,
            started: Instant::now(),
        })
    }

    /// Applies what changed in the builder. `true` when only a new window can show it.
    fn change(&mut self, builder: egui::ViewportBuilder) -> bool {
        let (commands, new_window) = self.builder.patch(builder);
        if !new_window {
            self.apply(commands);
        }
        new_window
    }

    fn apply(&mut self, commands: Vec<egui::ViewportCommand>) {
        // Only screenshots and the clipboard ask for something back, and neither is sent here.
        let mut asked = Vec::new();
        egui_winit::process_viewport_commands(
            &self.source.ctx,
            &mut self.info,
            commands,
            &self.window,
            &mut asked,
        );
        self.look();
    }

    /// The system can minimize a window that has no such button.
    fn restore(&mut self) {
        let minimized = self.info.minimized == Some(true);
        let fullscreen = self.builder.fullscreen == Some(true);
        let commands = super::restore_commands(minimized, fullscreen);
        if !commands.is_empty() {
            self.apply(commands);
        }
    }

    fn geometry(&self) -> Geometry {
        let size = self.window.inner_size();
        Geometry {
            size: [size.width, size.height],
            scale: self.window.scale_factor() as f32,
            refresh_hz: self.info.monitor_refresh_rate,
        }
    }

    /// Reads the window's state and hands its size to the render thread.
    fn look(&mut self) {
        self.looked = Instant::now();
        egui_winit::update_viewport_info(&mut self.info, &self.source.ctx, &self.window, false);
        if let Some(painter) = &self.painter
            && painter.control.set_geometry(self.geometry())
        {
            self.source.frames.waker().wake();
        }
    }

    fn event(&mut self, event: &WindowEvent) {
        let _ = self.keys.on_window_event(&self.window, event);
        match event {
            // The operator decides when the projection ends (F7), not the window.
            WindowEvent::CloseRequested => {}
            WindowEvent::KeyboardInput { .. } => self.run_keys(),
            WindowEvent::Occluded(covered) => {
                self.info.occluded = Some(*covered);
                self.source.frames.waker().wake();
            }
            // A still picture was uncovered.
            WindowEvent::RedrawRequested => self.source.frames.waker().wake(),
            WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Moved(_)
            | WindowEvent::Focused(_) => self.look(),
            _ => {}
        }
    }

    /// Runs the command of a key at once, so it works while the operator window is minimized.
    fn run_keys(&mut self) {
        let input = self.keys.take_egui_input(&self.window);
        let Source {
            ctx,
            shared,
            frames,
            output_id,
            ..
        } = &self.source;
        let keys = self.keys.egui_ctx().clone();
        keys.run_ui(input, |ui| {
            output_frame::run_output_keys(ui, ctx, shared, frames, *output_id);
        })
        .drop_without_applying_deltas();
    }
}

#[cfg(test)]
mod tests;
