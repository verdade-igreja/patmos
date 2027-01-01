//! Native open and save dialogs.
//!
//! On Windows the operator and the output are two top-level windows. A synchronous `rfd` dialog
//! on the winit thread then sticks: the shell view inside `IFileDialog` lists nothing (rfd 263).
//! The dialog runs on a thread named `patmos-file-dialog`, with no owner window, and this thread
//! keeps pumping until the choice arrives. A parent HWND owned by the UI thread would attach the
//! input queues, and every directory change would stall.
//!
//! Linux asks the XDG portal, and the call waits for the operator's answer. On the window thread
//! that would hold the output for as long as the picker is open, so it runs on the same thread
//! as on Windows.
//!
//! macOS stays on the main thread, which the OS requires.

use std::path::PathBuf;

use patmos_library::{ItemId, MediaId, PlaylistId, SongId};

use super::imports::{After, Batch};

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

/// What the operator asked to pick. The strings are already translated.
pub(in crate::app) enum DialogRequest {
    ImportFolder {
        title: String,
    },
    DeckFiles {
        title: String,
        filter_name: String,
        /// Section the new deck is moved under once it has been appended. `None` is the end.
        target: Option<ItemId>,
    },
    DeckFolder {
        title: String,
        target: Option<ItemId>,
    },
    MediaFiles {
        title: String,
        filter_name: String,
    },
    /// The file that takes the place of `id`.
    ReplaceMedia {
        id: MediaId,
        title: String,
        filter_name: String,
    },
    /// Files that join this playlist of Fundos.
    Backgrounds {
        title: String,
        filter_name: String,
        playlist: PlaylistId,
    },
    /// Images appended to a deck that is already open.
    AppendDeckImages {
        item: ItemId,
        title: String,
        filter_name: String,
    },
    LibraryDeckImages {
        deck: patmos_library::DeckId,
        title: String,
        filter_name: String,
    },
    ExportSong {
        id: SongId,
        title: String,
        file_name: String,
        filter_name: String,
    },
    /// Where "Exportar…" puts a copy of a media file.
    ExportMedia {
        id: MediaId,
        title: String,
        file_name: String,
        extension: String,
    },
    /// Where "Salvar cópia…" writes.
    SaveBackup {
        title: String,
        file_name: String,
        filter_name: String,
    },
    /// The copy "Restaurar…" reads.
    OpenBackup {
        title: String,
        filter_name: String,
    },
    /// A looping video of the backdrop draft. The encode starts after the path comes back.
    ExportBackdrop {
        title: String,
        file_name: String,
        filter_name: String,
        extension: String,
    },
}

/// The dialog's answer. A `None` path is the operator cancelling.
pub(in crate::app) enum DialogResult {
    ImportFolder(Option<PathBuf>),
    DeckFiles {
        paths: Option<Vec<PathBuf>>,
        target: Option<ItemId>,
    },
    DeckFolder {
        folder: Option<PathBuf>,
        target: Option<ItemId>,
    },
    MediaFiles(Option<Vec<PathBuf>>),
    ReplaceMedia {
        id: MediaId,
        path: Option<PathBuf>,
    },
    Backgrounds {
        paths: Option<Vec<PathBuf>>,
        playlist: PlaylistId,
    },
    AppendDeckImages {
        item: ItemId,
        paths: Option<Vec<PathBuf>>,
    },
    LibraryDeckImages {
        deck: patmos_library::DeckId,
        paths: Option<Vec<PathBuf>>,
    },
    ExportSong {
        id: SongId,
        path: Option<PathBuf>,
    },
    ExportBackdrop {
        path: Option<PathBuf>,
    },
    ExportMedia {
        id: MediaId,
        path: Option<PathBuf>,
    },
    SaveBackup(Option<PathBuf>),
    OpenBackup(Option<PathBuf>),
    /// The dialog thread left without a choice. Only the Windows dialog thread builds one;
    /// other platforms cancel by returning a `None` path from the dialog itself.
    #[cfg_attr(not(any(windows, test)), allow(dead_code))]
    Cancelled,
}

/// Shows `request` and returns the choice. No owner window is set.
fn pick(request: DialogRequest) -> DialogResult {
    match request {
        DialogRequest::ImportFolder { title } => {
            let dir = rfd::FileDialog::new().set_title(title).pick_folder();
            DialogResult::ImportFolder(dir)
        }
        DialogRequest::DeckFiles {
            title,
            filter_name,
            target,
        } => {
            let paths = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, crate::deck::DECK_EXTENSIONS)
                .pick_files();
            DialogResult::DeckFiles { paths, target }
        }
        DialogRequest::DeckFolder { title, target } => {
            let folder = rfd::FileDialog::new().set_title(title).pick_folder();
            DialogResult::DeckFolder { folder, target }
        }
        DialogRequest::MediaFiles { title, filter_name } => {
            let mut extensions = crate::media::MEDIA_EXTENSIONS.to_vec();
            extensions.push("txt");
            let paths = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, &extensions)
                .pick_files();
            DialogResult::MediaFiles(paths)
        }
        DialogRequest::ReplaceMedia {
            id,
            title,
            filter_name,
        } => {
            let path = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, crate::media::MEDIA_EXTENSIONS)
                .pick_file();
            DialogResult::ReplaceMedia { id, path }
        }
        DialogRequest::Backgrounds {
            title,
            filter_name,
            playlist,
        } => {
            let paths = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, crate::media::MEDIA_EXTENSIONS)
                .pick_files();
            DialogResult::Backgrounds { paths, playlist }
        }
        DialogRequest::AppendDeckImages {
            item,
            title,
            filter_name,
        } => {
            let paths = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, crate::deck::DECK_EXTENSIONS)
                .pick_files();
            DialogResult::AppendDeckImages { item, paths }
        }
        DialogRequest::LibraryDeckImages {
            deck,
            title,
            filter_name,
        } => {
            let paths = rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, crate::deck::DECK_EXTENSIONS)
                .pick_files();
            DialogResult::LibraryDeckImages { deck, paths }
        }
        DialogRequest::ExportSong {
            id,
            title,
            file_name,
            filter_name,
        } => {
            let path = rfd::FileDialog::new()
                .set_title(title)
                .set_file_name(file_name)
                .add_filter(filter_name, &["txt"])
                .save_file();
            DialogResult::ExportSong { id, path }
        }
        DialogRequest::ExportMedia {
            id,
            title,
            file_name,
            extension,
        } => {
            let path = rfd::FileDialog::new()
                .set_title(title)
                .set_file_name(file_name)
                .add_filter(extension.to_uppercase(), &[extension.as_str()])
                .save_file();
            DialogResult::ExportMedia { id, path }
        }
        DialogRequest::SaveBackup {
            title,
            file_name,
            filter_name,
        } => DialogResult::SaveBackup(
            rfd::FileDialog::new()
                .set_title(title)
                .set_file_name(file_name)
                .add_filter(filter_name, &["zip"])
                .save_file(),
        ),
        DialogRequest::OpenBackup { title, filter_name } => DialogResult::OpenBackup(
            rfd::FileDialog::new()
                .set_title(title)
                .add_filter(filter_name, &["zip"])
                .pick_file(),
        ),
        DialogRequest::ExportBackdrop {
            title,
            file_name,
            filter_name,
            extension,
        } => {
            let path = rfd::FileDialog::new()
                .set_title(title)
                .set_file_name(file_name)
                .add_filter(filter_name, &[extension.as_str()])
                .save_file();
            DialogResult::ExportBackdrop { path }
        }
    }
}

/// One in-flight dialog. A second [`DialogSlot::begin`] is ignored until this one resolves.
pub(in crate::app) struct DialogSlot {
    pending: Option<Receiver<DialogResult>>,
}

impl DialogSlot {
    pub(in crate::app) fn new() -> Self {
        Self { pending: None }
    }

    pub(in crate::app) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Stores `rx` when nothing is pending. `false` means a dialog is already in flight.
    pub(in crate::app) fn begin(&mut self, rx: Receiver<DialogResult>) -> bool {
        if self.pending.is_some() {
            return false;
        }
        self.pending = Some(rx);
        true
    }

    /// The finished choice, or a cancel when the sender is gone. `None` while it is still open.
    pub(in crate::app) fn poll(&mut self) -> Option<DialogResult> {
        let rx = self.pending.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.pending = None;
                Some(result)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                Some(DialogResult::Cancelled)
            }
        }
    }
}

/// Sends [`DialogResult::Cancelled`] once when the dialog thread leaves without delivering.
struct CancelOnDrop {
    tx: Option<Sender<DialogResult>>,
}

impl CancelOnDrop {
    fn new(tx: Sender<DialogResult>) -> Self {
        Self { tx: Some(tx) }
    }

    /// The choice was produced. Drop must not send a second message.
    fn deliver(mut self, result: DialogResult) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(result);
        }
    }
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(DialogResult::Cancelled);
        }
    }
}

/// Runs `pick_one` on `patmos-file-dialog` and stores the receiver.
///
/// A dialog that is already pending is left as it is: this returns without starting another.
/// The thread is not joined, so the UI thread can keep pumping. A failed spawn drops the sender,
/// and the next poll treats that as a cancel instead of leaving the slot stuck.
fn begin_on_thread(
    slot: &mut DialogSlot,
    pick_one: impl FnOnce() -> DialogResult + Send + 'static,
) {
    if slot.is_pending() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    if !slot.begin(rx) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("patmos-file-dialog".to_owned())
        .spawn(move || {
            let guard = CancelOnDrop::new(tx);
            let result = pick_one();
            guard.deliver(result);
        });
    if let Err(err) = spawned {
        log::warn!("file dialog: {err}");
        let _ = slot.poll();
    }
}

impl super::PatmosApp {
    pub(in crate::app) fn open_file_dialog(&mut self, request: DialogRequest) {
        if cfg!(target_os = "macos") {
            self.apply_file_dialog(pick(request));
        } else {
            begin_on_thread(&mut self.file_dialog, move || pick(request));
        }
    }

    pub(super) fn poll_file_dialog(&mut self) {
        if let Some(result) = self.file_dialog.poll() {
            self.apply_file_dialog(result);
        }
    }

    pub(super) fn wake_file_dialog(&self, ctx: &eframe::egui::Context) {
        if self.file_dialog.is_pending() {
            ctx.request_repaint_after(std::time::Duration::from_millis(32));
        }
    }

    fn apply_file_dialog(&mut self, result: DialogResult) {
        match result {
            DialogResult::ImportFolder(dir) => self.apply_import_folder(dir),
            DialogResult::DeckFiles { paths, target } => self.apply_deck_files(paths, target),
            DialogResult::DeckFolder { folder, target } => self.apply_deck_folder(folder, target),
            DialogResult::MediaFiles(paths) => self.apply_media_files(paths),
            DialogResult::ReplaceMedia { id, path } => {
                if let Some(path) = path {
                    self.replace_media(id, path);
                }
            }
            DialogResult::SaveBackup(path) => {
                if let Some(path) = path {
                    self.save_backup(path);
                }
            }
            DialogResult::OpenBackup(path) => {
                if let Some(path) = path {
                    self.restore_backup(path);
                }
            }
            DialogResult::Backgrounds { paths, playlist } => {
                self.import_files(
                    vec![Batch::files(paths.unwrap_or_default())],
                    None,
                    After::AddToPlaylist { playlist },
                );
            }
            DialogResult::AppendDeckImages { item, paths } => {
                if let Some(paths) = paths {
                    self.append_dropped_to_deck(item, &paths);
                }
            }
            DialogResult::LibraryDeckImages { deck, paths } => {
                if let Some(paths) = paths {
                    let after = super::imports::After::AppendToLibraryDeck { deck };
                    self.import_deck_images(&paths, after);
                }
            }
            DialogResult::ExportSong { id, path } => self.apply_export_song(id, path),
            DialogResult::ExportBackdrop { path } => {
                let projector =
                    super::shared::with_shared(&self.shared, |shared| shared.output_size);
                self.backdrop.start_export(path, projector);
            }
            DialogResult::ExportMedia { id, path } => {
                if let Some(path) = path {
                    self.copy_media_out(id, path);
                }
            }
            DialogResult::Cancelled => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_thread_goes_on_while_the_picker_is_open() {
        let mut slot = DialogSlot::new();
        let (answer, wait) = mpsc::channel::<()>();
        begin_on_thread(&mut slot, move || {
            let _ = wait.recv();
            DialogResult::ImportFolder(None)
        });
        // The picker is open: polling returns at once, with nothing.
        assert!(slot.poll().is_none());
        assert!(slot.is_pending());
        answer.send(()).unwrap();
        let start = std::time::Instant::now();
        let result = loop {
            if let Some(result) = slot.poll() {
                break result;
            }
            assert!(start.elapsed().as_secs() < 5, "the answer arrives");
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert!(matches!(result, DialogResult::ImportFolder(None)));
        assert!(!slot.is_pending());
    }

    #[test]
    fn pending_slot_takes_one_result_and_a_dropped_sender_cancels() {
        let mut slot = DialogSlot::new();
        let (tx, rx) = mpsc::channel();
        assert!(slot.begin(rx));
        assert!(slot.is_pending());

        let (second_tx, second_rx) = mpsc::channel();
        assert!(
            !slot.begin(second_rx),
            "a second dialog is ignored while one is pending"
        );
        drop(second_tx);
        assert!(slot.poll().is_none());
        assert!(slot.is_pending());

        let (once_tx, once_rx) = mpsc::channel();
        let guard = CancelOnDrop::new(once_tx);
        guard.deliver(DialogResult::ImportFolder(None));
        assert!(matches!(
            once_rx.recv(),
            Ok(DialogResult::ImportFolder(None))
        ));
        assert!(
            once_rx.recv().is_err(),
            "delivering the choice sends nothing else"
        );

        tx.send(DialogResult::ImportFolder(None)).unwrap();
        assert!(matches!(
            slot.poll(),
            Some(DialogResult::ImportFolder(None))
        ));
        assert!(!slot.is_pending());

        let (tx, rx) = mpsc::channel();
        assert!(slot.begin(rx));
        drop(CancelOnDrop::new(tx));
        assert!(matches!(slot.poll(), Some(DialogResult::Cancelled)));
        assert!(!slot.is_pending());

        let (tx, rx) = mpsc::channel();
        assert!(slot.begin(rx), "the slot is free after a cancel");
        drop(tx);
        assert!(
            matches!(slot.poll(), Some(DialogResult::Cancelled)),
            "a sender that vanished without a message is a cancel, not a stuck slot"
        );
        assert!(!slot.is_pending());
    }
}
