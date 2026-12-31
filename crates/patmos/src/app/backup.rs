//! "Cópia de segurança" (Configurações ▸ Sistema): the copy is written and read on its own
//! thread, which reports how far it is. What the copy holds is `patmos_library`'s.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;
use patmos_library::{BackupError, stage_restore, write_backup};

use super::file_dialog::DialogRequest;
use super::view;
use super::{PatmosApp, lock_library};

/// When the last copy was made, as the page shows it.
const KEY_LAST: &str = "backup_last";
/// Set at startup by `main` after a restore: where the library before it is.
pub(crate) const KEY_KEPT: &str = "restore_kept";

enum Report {
    Step(u64, u64),
    Done(Result<(), BackupError>),
}

struct Job {
    reports: Receiver<Report>,
    cancel: Arc<AtomicBool>,
    /// The file written, or `None` while one is read to restore it.
    saving: Option<PathBuf>,
    fraction: f32,
}

#[derive(Default)]
pub(in crate::app) struct Backup {
    job: Option<Job>,
    note: Option<view::BackupNote>,
}

impl PatmosApp {
    pub(in crate::app) fn backup_page(&self) -> view::BackupIn {
        view::BackupIn {
            last: lock_library(&self.library).setting(KEY_LAST).ok().flatten(),
            note: self.backup.note.clone(),
        }
    }

    /// The line for the progress row, and how full its bar is.
    pub(in crate::app) fn backup_progress(&self) -> Option<(String, f32)> {
        let job = self.backup.job.as_ref()?;
        let key = if job.saving.is_some() {
            "backup-saving"
        } else {
            "backup-reading"
        };
        Some((self.tr.t(key), job.fraction))
    }

    pub(in crate::app) fn cancel_backup(&mut self) {
        if let Some(job) = &self.backup.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// "Salvar cópia…": asks where.
    pub(in crate::app) fn ask_backup_file(&mut self) {
        if self.backup.job.is_none() {
            let day = chrono::Local::now().format("%Y-%m-%d");
            self.open_file_dialog(DialogRequest::SaveBackup {
                title: self.tr.t("backup-save-title"),
                file_name: format!("patmos-{day}.zip"),
                filter_name: self.tr.t("backup-filter"),
            });
        }
    }

    /// "Restaurar…": asks which file, unless something is on air.
    pub(in crate::app) fn ask_restore_file(&mut self) {
        if self.backup.job.is_some() {
            return;
        }
        if self.output_on_air() {
            self.backup.note = Some(view::BackupNote::Live);
            return;
        }
        self.open_file_dialog(DialogRequest::OpenBackup {
            title: self.tr.t("backup-restore-title"),
            filter_name: self.tr.t("backup-filter"),
        });
    }

    pub(in crate::app) fn save_backup(&mut self, to: PathBuf) {
        let library = Arc::clone(&self.library);
        let file = to.clone();
        self.start_backup(Some(to), move |progress| {
            let scratch = tempfile::tempdir()?;
            let snapshot = scratch.path().join("patmos.db");
            let media = {
                let library = lock_library(&library);
                library.snapshot(&snapshot)?;
                library.media_dir()
            };
            write_backup(&snapshot, &media, &file, progress)
        });
    }

    pub(in crate::app) fn restore_backup(&mut self, from: PathBuf) {
        // It may have gone on air while the dialog was open.
        if self.output_on_air() {
            self.backup.note = Some(view::BackupNote::Live);
            return;
        }
        let dir = lock_library(&self.library).dir().to_path_buf();
        self.start_backup(None, move |progress| stage_restore(&from, &dir, progress));
    }

    fn start_backup(
        &mut self,
        saving: Option<PathBuf>,
        work: impl FnOnce(&mut dyn FnMut(u64, u64) -> bool) -> Result<(), BackupError> + Send + 'static,
    ) {
        if self.backup.job.is_some() {
            return;
        }
        let (tx, reports) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let asked = Arc::clone(&cancel);
        let spawned = std::thread::Builder::new()
            .name("patmos-backup".to_owned())
            .spawn(move || {
                let mut progress = |done, total| {
                    let _ = tx.send(Report::Step(done, total));
                    !asked.load(Ordering::Relaxed)
                };
                let result = work(&mut progress);
                let _ = tx.send(Report::Done(result));
            });
        match spawned {
            Ok(_) => {
                self.backup.note = None;
                self.backup.job = Some(Job {
                    reports,
                    cancel,
                    saving,
                    fraction: 0.0,
                });
            }
            Err(err) => {
                log::warn!("backup thread: {err}");
                self.backup.note = Some(view::BackupNote::Failed);
            }
        }
    }

    /// Takes in what the thread reported.
    pub(in crate::app) fn poll_backup(&mut self, ctx: &egui::Context) {
        let Some(job) = self.backup.job.as_mut() else {
            return;
        };
        let result = loop {
            match job.reports.try_recv() {
                Ok(Report::Step(done, total)) => {
                    job.fraction = (done as f64 / total.max(1) as f64) as f32;
                }
                Ok(Report::Done(result)) => break result,
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                    return;
                }
                Err(TryRecvError::Disconnected) => {
                    break Err(BackupError::Io(std::io::Error::other("the thread died")));
                }
            }
        };
        let saving = self.backup.job.take().and_then(|job| job.saving);
        self.backup.note = match (result, saving) {
            (Ok(()), Some(file)) => {
                let now = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
                if let Err(err) = lock_library(&self.library).set_setting(KEY_LAST, &now) {
                    log::warn!("backup date: {err}");
                }
                Some(view::BackupNote::Saved(file.display().to_string()))
            }
            (Ok(()), None) => Some(view::BackupNote::Ready),
            (Err(BackupError::Cancelled), _) => None,
            (Err(BackupError::Damaged), _) => Some(view::BackupNote::Damaged),
            (Err(BackupError::Newer), _) => Some(view::BackupNote::Newer),
            (Err(err), _) => {
                log::warn!("backup: {err}");
                Some(view::BackupNote::Failed)
            }
        };
        ctx.request_repaint();
    }

    /// After a restore: says where the library that was there is, once.
    pub(in crate::app) fn say_where_the_old_library_is(&mut self) {
        let kept = {
            let mut library = lock_library(&self.library);
            let kept = library.setting(KEY_KEPT).ok().flatten().unwrap_or_default();
            if !kept.is_empty() {
                let _ = library.set_setting(KEY_KEPT, "");
            }
            kept
        };
        if !kept.is_empty() {
            self.notice
                .info(self.tr.t_args("backup-restored", &[("folder", kept)]));
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    fn finish(app: &mut PatmosApp) {
        let ctx = egui::Context::default();
        for _ in 0..1000 {
            app.poll_backup(&ctx);
            if app.backup.job.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the copy did not finish");
    }

    #[test]
    fn a_copy_is_saved_dated_and_read_back_and_refused_while_live() {
        let dir = tempfile::tempdir().expect("dir");
        let library = Library::open(&dir.path().join("lib").join("patmos.db")).expect("open");
        let (mut app, _) = app_on(library);
        assert_eq!(app.backup_page().last, None);
        let file = dir.path().join("copia.zip");
        app.save_backup(file.clone());
        assert!(app.backup_progress().is_some());
        finish(&mut app);
        assert_eq!(
            app.backup.note,
            Some(view::BackupNote::Saved(file.display().to_string()))
        );
        assert!(app.backup_page().last.is_some());

        app.restore_backup(file.clone());
        finish(&mut app);
        assert_eq!(app.backup.note, Some(view::BackupNote::Ready));

        std::fs::write(&file, "cut").expect("write");
        app.restore_backup(file);
        finish(&mut app);
        assert_eq!(app.backup.note, Some(view::BackupNote::Damaged));
    }
}
