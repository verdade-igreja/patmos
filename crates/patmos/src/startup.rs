//! Saying why Patmos did not open, and bringing forward the Patmos that already is.

use patmos_library::LibraryError;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;

use crate::i18n::Tr;

/// Why no window opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Another Patmos holds the library and could not be brought to the front.
    AlreadyOpen,
    NoDataDir,
    /// The library did not open. The text is the error's own.
    Library(String),
    /// The window or the graphics did not start.
    Window,
}

/// What the message says under "could not open the library": what is wrong and what to do.
pub(crate) fn library_detail(tr: &Tr, err: &LibraryError) -> String {
    match err {
        LibraryError::Newer => tr.t("startup-newer"),
        err if err.is_damaged() => format!("{}\n\n{err}", tr.t("startup-damaged")),
        err => err.to_string(),
    }
}

/// The message box's text. Every failure but [`Failure::AlreadyOpen`] says where the log is.
pub(crate) fn text(tr: &Tr, failure: &Failure, log: Option<&Path>) -> String {
    let mut text = match failure {
        Failure::AlreadyOpen => return tr.t("startup-locked"),
        Failure::NoDataDir => tr.t("startup-no-data-dir"),
        Failure::Library(error) => format!("{}\n\n{error}", tr.t("startup-library")),
        Failure::Window => tr.t("startup-window"),
    };
    if let Some(log) = log {
        text.push_str("\n\n");
        text.push_str(&tr.t_args("startup-log", &[("path", log.display().to_string())]));
    }
    text
}

/// Logs the failure, shows it in a message box and ends the process. `detail` goes to the log.
pub(crate) fn fail(tr: &Tr, failure: &Failure, log: Option<&Path>, detail: &str) -> ! {
    let message = text(tr, failure, log);
    log::error!("did not start: {detail}");
    eprintln!("{message}");
    // Nobody sees a terminal when the app is opened from an icon.
    rfd::MessageDialog::new()
        .set_level(match failure {
            Failure::AlreadyOpen => rfd::MessageLevel::Info,
            _ => rfd::MessageLevel::Error,
        })
        .set_title("Patmos")
        .set_description(&message)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
    std::process::exit(1);
}

/// The running Patmos writes the port it listens on here, beside its library.
fn port_file(database: &Path) -> PathBuf {
    database.with_file_name("patmos.front")
}

const ASK: &str = "patmos front";
const DONE: &str = "ok";
const WAIT: Duration = Duration::from_secs(1);

/// Listens for a second Patmos and runs `bring` when one asks. The thread lives as long as the
/// process.
pub(crate) fn listen_for_second(
    database: &Path,
    bring: impl Fn() + Send + 'static,
) -> std::io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    std::fs::write(
        port_file(database),
        listener.local_addr()?.port().to_string(),
    )?;
    std::thread::Builder::new()
        .name("second-instance".to_owned())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Err(err) = answer(stream, &bring) {
                    log::warn!("second instance: {err}");
                }
            }
        })?;
    Ok(())
}

fn answer(mut stream: TcpStream, bring: &impl Fn()) -> std::io::Result<()> {
    stream.set_read_timeout(Some(WAIT))?;
    let mut line = String::new();
    BufReader::new(stream.try_clone()?).read_line(&mut line)?;
    if line.trim_end() == ASK {
        bring();
        writeln!(stream, "{DONE}")?;
    }
    Ok(())
}

/// Asks the Patmos that holds `database` to come to the front. `true` when it said it would.
pub(crate) fn ask_front(database: &Path) -> bool {
    let ask = || -> Option<bool> {
        let port: u16 = std::fs::read_to_string(port_file(database))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let mut stream = TcpStream::connect_timeout(&address, WAIT).ok()?;
        stream.set_read_timeout(Some(WAIT)).ok()?;
        writeln!(stream, "{ASK}").ok()?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).ok()?;
        Some(line.trim_end() == DONE)
    };
    ask().unwrap_or(false)
}

/// Wayland does not let a program raise its own window.
pub(crate) fn can_raise_windows() -> bool {
    !(cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some())
}

/// Restores and focuses the operator window.
pub(crate) fn bring_to_front(ctx: &egui::Context) {
    let root = egui::ViewportId::ROOT;
    ctx.send_viewport_cmd_to(root, egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(root, egui::ViewportCommand::Focus);
    ctx.request_repaint_of(root);
}

#[cfg(test)]
mod tests {
    use super::{Failure, ask_front, listen_for_second, text};
    use crate::i18n::Tr;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn every_failure_says_what_happened_and_where_the_log_is() {
        let tr = Tr::new("pt-BR");
        let log = Some(Path::new("/data/patmos.log"));
        let place = "Os detalhes ficaram no arquivo /data/patmos.log";
        assert_eq!(
            text(&tr, &Failure::AlreadyOpen, log),
            "Patmos já está aberto"
        );
        assert_eq!(
            text(&tr, &Failure::NoDataDir, None),
            "Não foi possível achar a pasta da biblioteca."
        );
        assert_eq!(
            text(&tr, &Failure::Library("disk full".to_owned()), log),
            format!("O Patmos não conseguiu abrir a biblioteca.\n\ndisk full\n\n{place}")
        );
        assert_eq!(
            text(&tr, &Failure::Window, log),
            format!(
                "O Patmos não conseguiu abrir a janela. O problema pode ser a placa de vídeo \
                 deste computador.\n\n{place}"
            )
        );
    }

    #[test]
    fn every_failure_has_english_words() {
        let tr = Tr::new("en");
        let log = Some(Path::new("p.log"));
        assert_eq!(
            text(&tr, &Failure::Window, log),
            "Patmos could not open its window. The cause may be this computer's graphics \
             card.\n\nThe details are in the file p.log"
        );
        assert!(
            text(&tr, &Failure::Library("x".to_owned()), None)
                .starts_with("Patmos could not open the library.")
        );
    }

    #[test]
    fn a_second_patmos_brings_the_first_one_forward() {
        let dir = tempfile::tempdir().unwrap();
        let database = dir.path().join("patmos.db");
        assert!(!ask_front(&database), "nobody is listening");
        let asked = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&asked);
        listen_for_second(&database, move || {
            seen.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        assert!(ask_front(&database));
        assert_eq!(asked.load(Ordering::SeqCst), 1);
    }
}
