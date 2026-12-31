//! Updates from GitHub (Configurações > Atualizações): what the page shows and what its
//! controls do.
//!
//! The network work is [`patmos_update`]. Here it runs on short-lived worker threads, each
//! answering through a channel that [`PatmosApp::pump_updates`] drains once a frame, so the
//! window never waits for GitHub. A check starts only when the person asks, or once at start
//! when "Procurar atualizações ao abrir" is on (the default); with it off, no request is made.
//!
//! Installing is Windows-only: the verified installer runs silently and Patmos closes so the
//! installer can replace the files, then starts again. When something is live, the page asks
//! first, and a download that finishes while something is live waits for a click.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use patmos_library::Library;
use patmos_update::{Client, Error, Found, Release, Version};

use super::{PatmosApp, view};

const KEY_CHECK_ON_OPEN: &str = "updates_check_on_open";

type Launcher = Box<dyn Fn(&Path) -> io::Result<()>>;

enum Phase {
    Idle,
    Checking,
    UpToDate,
    Failed(view::UpdateProblem),
    /// `release` holds a newer version.
    Available,
    /// Install was pressed while something is live.
    Confirming,
    Downloading {
        so_far: u64,
        total: Option<u64>,
    },
    /// Downloaded and verified; waiting because something is live.
    Ready(PathBuf),
}

enum Msg {
    Checked(Result<Found, Error>),
    Progress(u64, Option<u64>),
    Downloaded(Result<PathBuf, Error>),
}

pub(in crate::app) struct Updates {
    client: Arc<Client>,
    current: Version,
    check_on_open: bool,
    /// A check at start is still to be made. Set by [`PatmosApp::with_update_check`].
    startup_check: bool,
    phase: Phase,
    release: Option<Release>,
    inbox: Option<Receiver<Msg>>,
    /// Only Windows has an installer.
    can_install: bool,
    launcher: Launcher,
}

impl Updates {
    pub(in crate::app) fn load(library: &Library) -> Self {
        let check_on_open = match library.setting(KEY_CHECK_ON_OPEN) {
            Ok(value) => value.as_deref() != Some("0"),
            Err(err) => {
                log::warn!("{KEY_CHECK_ON_OPEN}: {err}");
                true
            }
        };
        let current = Version::parse(env!("CARGO_PKG_VERSION")).expect("the package version");
        Self::with_client(
            Client::new(patmos_update::API_BASE, patmos_update::REPO),
            current,
            check_on_open,
        )
    }

    pub(in crate::app) fn check_on_open(&self) -> bool {
        self.check_on_open
    }

    fn with_client(client: Client, current: Version, check_on_open: bool) -> Self {
        Self {
            client: Arc::new(client),
            current,
            check_on_open,
            startup_check: false,
            phase: Phase::Idle,
            release: None,
            inbox: None,
            can_install: cfg!(windows),
            launcher: Box::new(patmos_update::start_install),
        }
    }

    fn busy(&self) -> bool {
        matches!(self.phase, Phase::Checking | Phase::Downloading { .. })
    }

    fn installable(&self) -> bool {
        self.can_install && self.release.as_ref().is_some_and(Release::has_installer)
    }

    /// A newer version was found and is not installed yet.
    pub(in crate::app) fn has_update(&self) -> bool {
        self.release.is_some()
            && matches!(
                self.phase,
                Phase::Available | Phase::Confirming | Phase::Downloading { .. } | Phase::Ready(_)
            )
    }

    fn check(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        self.phase = Phase::Checking;
        self.release = None;
        let (sender, inbox) = mpsc::channel();
        self.inbox = Some(inbox);
        let client = self.client.clone();
        let current = self.current.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(Msg::Checked(client.latest(&current)));
            ctx.request_repaint();
        });
    }

    fn download(&mut self, ctx: &egui::Context) {
        let Some(release) = self.release.clone() else {
            return;
        };
        self.phase = Phase::Downloading {
            so_far: 0,
            total: None,
        };
        let (sender, inbox) = mpsc::channel();
        self.inbox = Some(inbox);
        let client = self.client.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let dir = std::env::temp_dir().join("patmos-update");
            let progress_to = sender.clone();
            let progress_ctx = ctx.clone();
            let result = client.download(&release, &dir, &mut |so_far, total| {
                let _ = progress_to.send(Msg::Progress(so_far, total));
                progress_ctx.request_repaint();
            });
            let _ = sender.send(Msg::Downloaded(result));
            ctx.request_repaint();
        });
    }

    fn state(&self) -> view::UpdateState {
        use view::UpdateState as State;
        let version = || {
            self.release
                .as_ref()
                .map(|release| release.version.to_string())
                .unwrap_or_default()
        };
        match &self.phase {
            Phase::Idle => State::Idle,
            Phase::Checking => State::Checking,
            Phase::UpToDate => State::UpToDate,
            Phase::Failed(problem) => State::Failed(*problem),
            Phase::Available => State::Available {
                version: version(),
                notes: self
                    .release
                    .as_ref()
                    .map(|release| release.notes.clone())
                    .unwrap_or_default(),
                installable: self.installable(),
            },
            Phase::Confirming => State::Confirming { version: version() },
            Phase::Downloading { so_far, total } => State::Downloading {
                percent: total
                    .filter(|total| *total > 0)
                    .map(|total| (so_far.saturating_mul(100) / total).min(100) as u8),
            },
            Phase::Ready(_) => State::Ready,
        }
    }
}

fn problem(error: &Error) -> view::UpdateProblem {
    use view::UpdateProblem as Problem;
    match error {
        Error::NotFound => Problem::NotFound,
        Error::Network(_) => Problem::Network,
        Error::Malformed(_) => Problem::Malformed,
        Error::MissingAsset => Problem::Missing,
        Error::HashMismatch => Problem::Hash,
        Error::Disk(_) => Problem::Disk,
    }
}

impl PatmosApp {
    /// Check for a new version once, when the window opens, unless the person turned that off.
    /// Call from `main` only: tests and other callers make no request.
    #[must_use]
    pub fn with_update_check(mut self) -> Self {
        self.updates.startup_check = self.updates.check_on_open;
        self
    }

    pub(super) fn update_mark(&self) -> bool {
        self.updates.has_update()
    }

    pub(super) fn updates_page(&self) -> view::UpdatesIn {
        view::UpdatesIn {
            current: self.updates.current.to_string(),
            state: self.updates.state(),
            check_on_open: self.updates.check_on_open,
            has_log: self.log_path.is_some(),
        }
    }

    /// Starts the check at start (once) and takes in what the workers sent.
    pub(super) fn pump_updates(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.updates.startup_check) {
            self.updates.check(ctx);
        }
        let Some(inbox) = &self.updates.inbox else {
            return;
        };
        let messages: Vec<Msg> = inbox.try_iter().collect();
        for message in messages {
            match message {
                Msg::Checked(Ok(Found::UpToDate)) => self.updates.phase = Phase::UpToDate,
                Msg::Checked(Ok(Found::Newer(release))) => {
                    self.updates.release = Some(release);
                    self.updates.phase = Phase::Available;
                }
                Msg::Checked(Err(error)) => self.updates.phase = Phase::Failed(problem(&error)),
                Msg::Progress(so_far, total) => {
                    if matches!(self.updates.phase, Phase::Downloading { .. }) {
                        self.updates.phase = Phase::Downloading { so_far, total };
                    }
                }
                Msg::Downloaded(Ok(path)) => {
                    // Something went live while the file came down: wait for a click.
                    if self.output_on_air() {
                        self.updates.phase = Phase::Ready(path);
                    } else {
                        self.install(ctx, &path);
                    }
                }
                Msg::Downloaded(Err(error)) => {
                    self.updates.phase = Phase::Failed(problem(&error));
                }
            }
        }
    }

    /// Runs the verified installer and closes Patmos so it can replace the files.
    fn install(&mut self, ctx: &egui::Context, path: &Path) {
        match (self.updates.launcher)(path) {
            Ok(()) => {
                self.allow_update_close();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(err) => {
                log::warn!("starting the installer: {err}");
                self.updates.phase = Phase::Failed(view::UpdateProblem::Install);
            }
        }
    }

    /// Whether `intent` belongs to the Atualizações page, and its effect.
    pub(super) fn updates_intent(
        &mut self,
        ctx: &egui::Context,
        intent: &view::SettingsIntent,
    ) -> bool {
        use view::SettingsIntent as Intent;
        match intent {
            Intent::UpdatesCheck => self.updates.check(ctx),
            Intent::UpdatesInstall => {
                if matches!(self.updates.phase, Phase::Available) && self.updates.installable() {
                    if self.output_on_air() {
                        self.updates.phase = Phase::Confirming;
                    } else {
                        self.updates.download(ctx);
                    }
                }
            }
            Intent::UpdatesConfirm => {
                if matches!(self.updates.phase, Phase::Confirming) {
                    self.updates.download(ctx);
                }
            }
            Intent::UpdatesCancel => {
                if matches!(self.updates.phase, Phase::Confirming) {
                    self.updates.phase = Phase::Available;
                }
            }
            Intent::UpdatesInstallNow => {
                if let Phase::Ready(path) = &self.updates.phase {
                    let path = path.clone();
                    self.install(ctx, &path);
                }
            }
            Intent::UpdatesOpenPage => {
                if let Some(release) = &self.updates.release {
                    ctx.open_url(egui::OpenUrl::new_tab(release.page_url.clone()));
                }
            }
            Intent::UpdatesCheckOnOpen(on) => {
                self.updates.check_on_open = *on;
                self.write_setting(KEY_CHECK_ON_OPEN, if *on { "1" } else { "0" });
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests;
