//! Paints the shipped stills off the window thread.
//!
//! The 1920×1080 pictures take long enough that the output would stall if the window
//! painted them. The worker reports when the library has them; the window then reads the
//! media list again.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle, ThreadId};
use std::time::Duration;

use eframe::egui;
use patmos_library::{Library, LibraryError};

/// The paint job, started once.
pub(in crate::app) struct GeneratedStills {
    done: Option<Receiver<Result<usize, LibraryError>>>,
    thread: Option<JoinHandle<()>>,
    started: bool,
    finished: bool,
    paint_thread: Arc<Mutex<Option<ThreadId>>>,
}

impl GeneratedStills {
    pub(in crate::app) fn new() -> Self {
        Self {
            done: None,
            thread: None,
            started: false,
            finished: false,
            paint_thread: Arc::new(Mutex::new(None)),
        }
    }

    /// Starts the worker the first time. Later calls do nothing.
    pub(in crate::app) fn start(&mut self, library: Arc<Mutex<Library>>, ctx: &egui::Context) {
        if self.started {
            return;
        }
        self.started = true;
        let (tx, rx) = mpsc::channel();
        self.done = Some(rx);
        let paint_thread = Arc::clone(&self.paint_thread);
        let wake = ctx.clone();
        let spawned = thread::Builder::new()
            .name("patmos-generated".to_owned())
            .spawn(move || {
                *paint_thread
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) =
                    Some(thread::current().id());
                let result = Library::ensure_generated_stills_shared(&library);
                let _ = tx.send(result);
                wake.request_repaint();
            });
        match spawned {
            Ok(thread) => self.thread = Some(thread),
            Err(err) => {
                log::error!("generated stills thread: {err}");
                self.finished = true;
            }
        }
    }

    /// The worker's answer, once. `None` while it is still painting.
    pub(in crate::app) fn poll(&mut self) -> Option<Result<usize, LibraryError>> {
        let done = self.done.as_ref()?;
        match done.try_recv() {
            Ok(result) => {
                self.finished = true;
                self.done = None;
                Some(result)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.finished = true;
                self.done = None;
                None
            }
        }
    }

    pub(in crate::app) fn is_running(&self) -> bool {
        self.started && !self.finished
    }

    #[cfg(test)]
    pub(in crate::app) fn paint_thread(&self) -> Option<ThreadId> {
        *self
            .paint_thread
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Waits until the worker has answered. Tests only: the window never waits.
    #[cfg(test)]
    pub(in crate::app) fn wait(&mut self, timeout: Duration) -> Result<usize, LibraryError> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if let Some(result) = self.poll() {
                return result;
            }
            if self.finished {
                return Ok(0);
            }
            if std::time::Instant::now() >= deadline {
                return Err(LibraryError::Io(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "generated stills did not finish",
                )));
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl super::PatmosApp {
    /// Starts the stills on the first frame and reads them in when the worker is done.
    pub(in crate::app) fn pump_generated(&mut self, ctx: &egui::Context) {
        self.generated
            .start(std::sync::Arc::clone(&self.library), ctx);
        let Some(result) = self.generated.poll() else {
            if self.generated.is_running() {
                ctx.request_repaint_after(Duration::from_millis(32));
            }
            return;
        };
        match result {
            Ok(_) => {
                if let Err(err) = self.refresh_media() {
                    self.notice.problem(super::library_notice(&self.tr, &err));
                }
            }
            Err(err) => {
                log::warn!("generated stills: {err}");
                self.notice.problem(super::library_notice(&self.tr, &err));
            }
        }
    }
}

impl Drop for GeneratedStills {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
