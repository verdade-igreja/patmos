//! Logs on stderr, and also in `<data dir>/patmos.log`.
//!
//! A release build on Windows has no console, so the file is the record of start-up. A file
//! already larger than 5 MB is replaced at start; a smaller one is appended.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Local;

use crate::session::database_path;

/// Replace the log at start once it is larger than this. 5 MB, as 5 × 1024 × 1024 bytes.
const LOG_TRUNCATE_ABOVE: u64 = 5 * 1024 * 1024;

/// `patmos.log` beside `patmos.db`. `None` when there is no data directory.
pub(crate) fn log_path(data_dir: Option<&Path>) -> Option<PathBuf> {
    database_path(data_dir).map(|db| db.with_file_name("patmos.log"))
}

/// Installs the process logger. Failure to open the file leaves stderr logging in place.
pub(crate) fn init(data_dir: Option<&Path>) {
    let mut builder = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(
        "info,eframe=warn,egui_wgpu=warn,wgpu_core=warn,wgpu_hal=warn,naga=warn",
    ));
    let logger = builder.build();
    let max_level = logger.filter();
    let installed: Box<dyn log::Log> = match open_in(data_dir) {
        Ok(Some(file)) => Box::new(FileLog {
            inner: logger,
            file: Mutex::new(file),
        }),
        Ok(None) => Box::new(logger),
        Err(err) => {
            eprintln!("could not open the Patmos log: {err}");
            Box::new(logger)
        }
    };
    log::set_boxed_logger(installed).expect("the logger is installed once");
    log::set_max_level(max_level);
}

/// Opens `<data dir>/patmos.log` when the directory can be named.
fn open_in(data_dir: Option<&Path>) -> io::Result<Option<File>> {
    let Some(path) = log_path(data_dir) else {
        return Ok(None);
    };
    open_log(&path).map(Some)
}

/// Creates the data directory when needed. Replaces the file when it is over [`LOG_TRUNCATE_ABOVE`].
fn open_log(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let truncate = fs::metadata(path)
        .map(|meta| meta.len() > LOG_TRUNCATE_ABOVE)
        .unwrap_or(false);
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    if truncate {
        options.truncate(true);
    } else {
        options.append(true);
    }
    options.open(path)
}

/// stderr via env_logger, plus one plain line in the log file.
struct FileLog {
    inner: env_logger::Logger,
    file: Mutex<File>,
}

impl log::Log for FileLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        self.inner.enabled(metadata)
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.inner.matches(record) {
            return;
        }
        self.inner.log(record);
        let line = format!(
            "[{time} {level:<5} {target}] {args}\n",
            time = Local::now().format("%Y-%m-%dT%H:%M:%S"),
            level = record.level(),
            target = record.target(),
            args = record.args(),
        );
        let mut file = self.file.lock().unwrap_or_else(|err| err.into_inner());
        let _ = file.write_all(line.as_bytes());
        let _ = file.flush();
    }

    fn flush(&self) {
        self.inner.flush();
        let mut file = self.file.lock().unwrap_or_else(|err| err.into_inner());
        let _ = file.flush();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::{LOG_TRUNCATE_ABOVE, log_path, open_log};

    fn scratch(name: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("patmos-log-{name}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn log_path_sits_next_to_the_database() {
        let dir = std::path::PathBuf::from("/tmp/patmos-data");
        assert_eq!(log_path(Some(&dir)), Some(dir.join("patmos.log")));
    }

    #[test]
    fn open_log_creates_the_data_dir() {
        let dir = scratch("create");
        let path = dir.join("patmos.log");
        {
            let mut file = open_log(&path).unwrap();
            writeln!(file, "hi").unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hi\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_over_5_mb_is_replaced_and_a_smaller_one_is_appended() {
        let dir = scratch("size");
        let path = dir.join("patmos.log");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(&path)
            .unwrap()
            .set_len(LOG_TRUNCATE_ABOVE + 1)
            .unwrap();
        {
            let mut file = open_log(&path).unwrap();
            writeln!(file, "fresh").unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "fresh\n");

        {
            let mut file = open_log(&path).unwrap();
            writeln!(file, "more").unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "fresh\nmore\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_of_exactly_5_mb_is_appended() {
        let dir = scratch("exact");
        let path = dir.join("patmos.log");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(&path)
            .unwrap()
            .set_len(LOG_TRUNCATE_ABOVE)
            .unwrap();
        {
            let mut file = open_log(&path).unwrap();
            writeln!(file, "kept").unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes.len(), LOG_TRUNCATE_ABOVE as usize + "kept\n".len());
        assert!(bytes.ends_with(b"kept\n"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
