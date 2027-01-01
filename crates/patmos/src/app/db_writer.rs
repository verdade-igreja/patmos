//! The library writes a frame makes, done on a thread of their own.
//!
//! The session state (live item, position, clear flags) and the screen state (`ui_*` settings)
//! change on a slide change or a click. Writing them under the library lock on the UI thread
//! made every such frame wait for SQLite, and for any other holder of the lock (the phone
//! remote, Emet). The UI sends them here and never waits.
//!
//! The writer coalesces: of a burst of messages only the last session state and the last text
//! of each key are written, in one lock. A failed write comes back through
//! [`DbWriter::failures`] so the UI can show the notice and send it again. Nothing in the
//! session reads these rows back (they are read at start-up only), so a write landing a few
//! milliseconds later changes nothing the operator sees.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use patmos_library::{Library, LibraryError, SessionState};

enum Message {
    State(SessionState),
    Setting(&'static str, String),
    /// Answered once everything sent before it is written.
    Flush(Sender<()>),
}

/// A write that did not reach the database.
pub(crate) enum Failure {
    State(LibraryError),
    Setting(&'static str, LibraryError),
}

/// The handle the UI keeps. Dropping it writes what is queued, then joins the thread.
pub(crate) struct DbWriter {
    send: Option<Sender<Message>>,
    failed: Receiver<Failure>,
    /// For the writes made here when the thread is gone.
    report: Sender<Failure>,
    library: Arc<Mutex<Library>>,
    thread: Option<JoinHandle<()>>,
}

impl DbWriter {
    /// Spawn the writer. A failed spawn writes on the calling thread instead.
    pub(crate) fn start(library: Arc<Mutex<Library>>) -> Self {
        let (send, receive) = mpsc::channel();
        let (failed_tx, failed) = mpsc::channel();
        let report = failed_tx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-db-writer".to_owned())
            .spawn({
                let library = Arc::clone(&library);
                move || writer(&library, &receive, &failed_tx)
            });
        match spawned {
            Ok(thread) => Self {
                send: Some(send),
                failed,
                report,
                library,
                thread: Some(thread),
            },
            Err(err) => {
                log::error!("library writer thread: {err}");
                Self {
                    send: None,
                    failed,
                    report,
                    library,
                    thread: None,
                }
            }
        }
    }

    pub(crate) fn save_state(&self, state: SessionState) {
        self.send(Message::State(state));
    }

    pub(crate) fn set_setting(&self, key: &'static str, value: String) {
        self.send(Message::Setting(key, value));
    }

    /// Writes that failed since the last call.
    pub(crate) fn failures(&self) -> Vec<Failure> {
        self.failed.try_iter().collect()
    }

    /// Waits until everything sent so far is written. For quitting, and for tests.
    pub(crate) fn flush(&self) {
        let (done, wait) = mpsc::channel();
        if let Some(send) = &self.send
            && send.send(Message::Flush(done)).is_ok()
        {
            let _ = wait.recv();
        }
    }

    fn send(&self, message: Message) {
        let unsent = match &self.send {
            Some(send) => send.send(message).err().map(|err| err.0),
            None => Some(message),
        };
        // No thread to do it: a slow frame is better than a lost write.
        if let Some(message) = unsent {
            log::error!("library writer is gone; writing on the window thread");
            let (send, receive) = mpsc::channel();
            let _ = send.send(message);
            drop(send);
            writer(&self.library, &receive, &self.report);
        }
    }
}

impl Drop for DbWriter {
    fn drop(&mut self) {
        // Closing the channel lets the thread write what is queued and leave.
        self.send = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn writer(library: &Mutex<Library>, receive: &Receiver<Message>, failed: &Sender<Failure>) {
    while let Ok(first) = receive.recv() {
        let mut state = None;
        let mut settings = BTreeMap::new();
        let mut flushes = Vec::new();
        let mut take = |message| match message {
            Message::State(next) => state = Some(next),
            Message::Setting(key, value) => {
                settings.insert(key, value);
            }
            Message::Flush(done) => flushes.push(done),
        };
        take(first);
        while let Ok(more) = receive.try_recv() {
            take(more);
        }
        if state.is_some() || !settings.is_empty() {
            let mut library = super::lock_library(library);
            if let Some(state) = state
                && let Err(err) = library.save_state(&state)
            {
                let _ = failed.send(Failure::State(err));
            }
            for (key, value) in settings {
                if let Err(err) = library.set_setting(key, &value) {
                    let _ = failed.send(Failure::Setting(key, err));
                }
            }
        }
        for done in flushes {
            let _ = done.send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> (tempfile::TempDir, Arc<Mutex<Library>>) {
        let dir = tempfile::tempdir().expect("temp dir");
        let library = Library::open(&dir.path().join("patmos.db")).expect("library");
        (dir, Arc::new(Mutex::new(library)))
    }

    #[test]
    fn the_last_text_of_a_key_is_the_one_stored() {
        let (_dir, library) = library();
        let writer = DbWriter::start(Arc::clone(&library));
        writer.set_setting("ui_panel", "1".to_owned());
        writer.set_setting("ui_panel", "0".to_owned());
        writer.flush();
        let stored = super::super::lock_library(&library)
            .setting("ui_panel")
            .expect("setting");
        assert_eq!(stored.as_deref(), Some("0"));
        assert!(writer.failures().is_empty());
    }

    #[test]
    fn a_write_is_not_lost_when_the_thread_is_gone() {
        let (_dir, library) = library();
        let mut writer = DbWriter::start(Arc::clone(&library));
        writer.send = None;
        writer.set_setting("ui_panel", "1".to_owned());
        let stored = super::super::lock_library(&library)
            .setting("ui_panel")
            .expect("setting");
        assert_eq!(stored.as_deref(), Some("1"));
        assert!(writer.failures().is_empty());
    }

    #[test]
    fn dropping_the_writer_writes_what_is_queued() {
        let (_dir, library) = library();
        let writer = DbWriter::start(Arc::clone(&library));
        writer.set_setting("ui_quick", "1".to_owned());
        drop(writer);
        let stored = super::super::lock_library(&library)
            .setting("ui_quick")
            .expect("setting");
        assert_eq!(stored.as_deref(), Some("1"));
    }

    #[test]
    fn the_ui_does_not_wait_for_a_held_library() {
        let (_dir, library) = library();
        let writer = DbWriter::start(Arc::clone(&library));
        let held = super::super::lock_library(&library);
        let start = std::time::Instant::now();
        writer.set_setting("ui_panel", "1".to_owned());
        assert!(start.elapsed() < std::time::Duration::from_millis(50));
        drop(held);
        writer.flush();
        let stored = super::super::lock_library(&library)
            .setting("ui_panel")
            .expect("setting");
        assert_eq!(stored.as_deref(), Some("1"));
    }

    #[test]
    fn the_clean_close_mark_does_not_wait_for_a_held_library() {
        let (_dir, library) = library();
        let writer = DbWriter::start(Arc::clone(&library));
        let held = super::super::lock_library(&library);
        let start = std::time::Instant::now();
        writer.set_setting("clean_close", "1".to_owned());
        assert!(start.elapsed() < std::time::Duration::from_millis(50));
        drop(held);
        writer.flush();
        let stored = super::super::lock_library(&library)
            .setting("clean_close")
            .expect("setting");
        assert_eq!(stored.as_deref(), Some("1"));
    }
}
