//! The Atualizações page's logic. No test reaches the internet or runs an installer: the
//! workers talk to a closed local port, and the launcher is a recorder.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_library::{ItemId, Library};

use super::*;
use crate::app::lock_library;
use crate::app::tests::app_on;

/// A port nothing listens on: a request fails at once with a network error.
const DEAD: &str = "http://127.0.0.1:1";

fn release_json(tag: &str, installer: bool) -> String {
    let version = tag.trim_start_matches('v');
    let assets = if installer {
        format!(
            r#"[{{"name":"patmos-setup-{version}.exe","browser_download_url":"{DEAD}/a.exe"}},
                {{"name":"SHA256SUMS.txt","browser_download_url":"{DEAD}/s.txt"}}]"#
        )
    } else {
        "[]".to_owned()
    };
    format!(
        r#"{{"tag_name":"{tag}","body":"Fixes for {tag}","html_url":"{DEAD}/r","assets":{assets}}}"#
    )
}

fn release(tag: &str, installer: bool) -> Release {
    Release::from_json(&release_json(tag, installer)).expect("release")
}

struct Rig {
    app: PatmosApp,
    ctx: egui::Context,
    /// The paths the launcher was asked to run.
    launched: Rc<RefCell<Vec<PathBuf>>>,
    sender: mpsc::Sender<Msg>,
}

impl Rig {
    fn new() -> Self {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        app.updates.client = Arc::new(Client::new(DEAD, "owner/patmos"));
        app.updates.current = Version::parse("0.4.0").unwrap();
        app.updates.can_install = true;
        let launched = Rc::new(RefCell::new(Vec::new()));
        let record = launched.clone();
        app.updates.launcher = Box::new(move |path| {
            record.borrow_mut().push(path.to_owned());
            Ok(())
        });
        let (sender, inbox) = mpsc::channel();
        app.updates.inbox = Some(inbox);
        Self {
            app,
            ctx: egui::Context::default(),
            launched,
            sender,
        }
    }

    fn deliver(&mut self, message: Msg) {
        self.sender.send(message).unwrap();
        self.app.pump_updates(&self.ctx);
    }

    fn press(&mut self, intent: view::SettingsIntent) {
        self.app.apply_settings(&self.ctx, vec![intent]);
    }

    fn state(&self) -> view::UpdateState {
        self.app.updates_page().state
    }

    /// Waits for a worker to answer, up to a few seconds.
    fn settle(&mut self) {
        let end = Instant::now() + Duration::from_secs(5);
        while self.app.updates.busy() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
            self.app.pump_updates(&self.ctx);
        }
    }

    fn found(&mut self, tag: &str, installer: bool) {
        self.deliver(Msg::Checked(Ok(Found::Newer(release(tag, installer)))));
    }
}

#[test]
fn checking_for_updates_at_start_is_on_by_default_and_saved_when_changed() {
    let mut rig = Rig::new();
    assert!(rig.app.updates_page().check_on_open);
    rig.press(view::SettingsIntent::UpdatesCheckOnOpen(false));
    assert!(!rig.app.updates_page().check_on_open);
    let saved = lock_library(&rig.app.library).setting(KEY_CHECK_ON_OPEN);
    assert_eq!(saved.unwrap().as_deref(), Some("0"));
    rig.press(view::SettingsIntent::UpdatesCheckOnOpen(true));
    let saved = lock_library(&rig.app.library).setting(KEY_CHECK_ON_OPEN);
    assert_eq!(saved.unwrap().as_deref(), Some("1"));
}

#[test]
fn a_saved_off_switch_is_read_at_start() {
    let mut library = Library::open_in_memory().expect("library");
    library.set_setting(KEY_CHECK_ON_OPEN, "0").unwrap();
    assert!(!Updates::load(&library).check_on_open);
    let fresh = Library::open_in_memory().expect("library");
    assert!(
        Updates::load(&fresh).check_on_open,
        "on when nothing is saved"
    );
}

#[test]
fn with_the_option_off_no_request_is_made_at_start() {
    let mut rig = Rig::new();
    rig.app.updates.inbox = None;
    rig.app.updates.check_on_open = false;
    let mut app = rig.app.with_update_check();
    app.pump_updates(&rig.ctx);
    assert!(app.updates.inbox.is_none(), "no worker was started");
    assert!(matches!(app.updates.phase, Phase::Idle));
}

#[test]
fn with_the_option_on_one_check_is_made_at_start_and_a_failure_is_plain() {
    let mut rig = Rig::new();
    rig.app.updates.inbox = None;
    rig.app.updates.check_on_open = true;
    let mut app = rig.app.with_update_check();
    app.pump_updates(&rig.ctx);
    assert!(app.updates.inbox.is_some(), "a worker was started");
    // The closed port answers at once, and this pump also reads the inbox, so the
    // check can already be a failure before we look.
    assert!(
        matches!(
            app.updates_page().state,
            view::UpdateState::Checking | view::UpdateState::Failed(_)
        ),
        "the check is in flight or already a plain failure: {:?}",
        app.updates_page().state
    );
    let end = Instant::now() + Duration::from_secs(20);
    while app.updates.busy() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
        app.pump_updates(&rig.ctx);
    }
    assert!(
        matches!(app.updates_page().state, view::UpdateState::Failed(_)),
        "a closed port is a plain failure, not a crash: {:?}",
        app.updates_page().state
    );
    assert!(!app.update_mark());
}

#[test]
fn asking_to_check_runs_a_worker_once_even_if_pressed_twice() {
    let mut rig = Rig::new();
    rig.app.updates.inbox = None;
    rig.press(view::SettingsIntent::UpdatesCheck);
    assert_eq!(rig.state(), view::UpdateState::Checking);
    rig.press(view::SettingsIntent::UpdatesCheck);
    assert_eq!(rig.state(), view::UpdateState::Checking);
    rig.settle();
    assert!(matches!(rig.state(), view::UpdateState::Failed(_)));
}

#[test]
fn a_404_shows_the_not_found_message_and_installs_nothing() {
    let mut rig = Rig::new();
    rig.deliver(Msg::Checked(Err(Error::NotFound)));
    assert_eq!(
        rig.state(),
        view::UpdateState::Failed(view::UpdateProblem::NotFound)
    );
    rig.press(view::SettingsIntent::UpdatesInstall);
    rig.press(view::SettingsIntent::UpdatesInstallNow);
    assert!(rig.launched.borrow().is_empty());
    assert!(!rig.app.update_mark());
}

#[test]
fn the_same_version_says_you_are_on_the_latest() {
    let mut rig = Rig::new();
    rig.deliver(Msg::Checked(Ok(Found::UpToDate)));
    assert_eq!(rig.state(), view::UpdateState::UpToDate);
    assert!(!rig.app.update_mark());
}

#[test]
fn a_newer_version_is_shown_with_its_notes_and_marks_the_menu() {
    let mut rig = Rig::new();
    assert!(!rig.app.settings_marks().update);
    rig.found("v0.4.1", true);
    assert_eq!(
        rig.state(),
        view::UpdateState::Available {
            version: "0.4.1".to_owned(),
            notes: "Fixes for v0.4.1".to_owned(),
            installable: true,
        }
    );
    assert!(rig.app.settings_marks().update);
}

#[test]
fn without_an_installer_the_page_offers_the_link_and_install_does_nothing() {
    let mut rig = Rig::new();
    rig.app.updates.can_install = false;
    rig.found("v0.4.1", true);
    assert!(matches!(
        rig.state(),
        view::UpdateState::Available {
            installable: false,
            ..
        }
    ));
    rig.press(view::SettingsIntent::UpdatesInstall);
    assert!(matches!(rig.state(), view::UpdateState::Available { .. }));
    let mut rig = Rig::new();
    rig.found("v0.4.1", false);
    assert!(matches!(
        rig.state(),
        view::UpdateState::Available {
            installable: false,
            ..
        }
    ));
}

#[test]
fn install_with_nothing_live_starts_the_download_at_once() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.app.live = None;
    rig.press(view::SettingsIntent::UpdatesInstall);
    assert!(matches!(rig.state(), view::UpdateState::Downloading { .. }));
}

#[test]
fn install_asks_first_when_something_is_live() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.app.live = Some(ItemId(1));
    rig.press(view::SettingsIntent::UpdatesInstall);
    assert_eq!(
        rig.state(),
        view::UpdateState::Confirming {
            version: "0.4.1".to_owned()
        }
    );
    assert!(rig.app.update_mark(), "still waiting to be installed");
    rig.press(view::SettingsIntent::UpdatesCancel);
    assert!(matches!(rig.state(), view::UpdateState::Available { .. }));
    rig.press(view::SettingsIntent::UpdatesInstall);
    rig.press(view::SettingsIntent::UpdatesConfirm);
    assert!(matches!(rig.state(), view::UpdateState::Downloading { .. }));
    assert!(
        rig.launched.borrow().is_empty(),
        "nothing runs before the file is checked"
    );
}

#[test]
fn confirm_and_cancel_do_nothing_when_nothing_was_asked() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.press(view::SettingsIntent::UpdatesConfirm);
    assert!(matches!(rig.state(), view::UpdateState::Available { .. }));
    rig.press(view::SettingsIntent::UpdatesCancel);
    assert!(matches!(rig.state(), view::UpdateState::Available { .. }));
}

#[test]
fn download_progress_is_a_percent_or_unknown() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.app.updates.phase = Phase::Downloading {
        so_far: 0,
        total: None,
    };
    rig.deliver(Msg::Progress(250, Some(1000)));
    assert_eq!(
        rig.state(),
        view::UpdateState::Downloading { percent: Some(25) }
    );
    rig.deliver(Msg::Progress(250, None));
    assert_eq!(
        rig.state(),
        view::UpdateState::Downloading { percent: None }
    );
    rig.deliver(Msg::Progress(5, Some(0)));
    assert_eq!(
        rig.state(),
        view::UpdateState::Downloading { percent: None },
        "a zero total is not a division"
    );
}

#[test]
fn a_verified_download_runs_the_installer_when_nothing_is_live() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.app.live = None;
    let path = PathBuf::from("patmos-setup-0.4.1.exe");
    rig.deliver(Msg::Downloaded(Ok(path.clone())));
    assert_eq!(*rig.launched.borrow(), vec![path]);
}

#[test]
fn a_download_that_ends_while_something_is_live_waits_for_a_click() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.app.live = Some(ItemId(1));
    let path = PathBuf::from("patmos-setup-0.4.1.exe");
    rig.deliver(Msg::Downloaded(Ok(path.clone())));
    assert_eq!(rig.state(), view::UpdateState::Ready);
    assert!(rig.launched.borrow().is_empty());
    rig.press(view::SettingsIntent::UpdatesInstallNow);
    assert_eq!(*rig.launched.borrow(), vec![path]);
}

#[test]
fn a_refused_download_installs_nothing() {
    let mut rig = Rig::new();
    rig.found("v0.4.1", true);
    rig.deliver(Msg::Downloaded(Err(Error::HashMismatch)));
    assert_eq!(
        rig.state(),
        view::UpdateState::Failed(view::UpdateProblem::Hash)
    );
    assert!(rig.launched.borrow().is_empty());
    assert!(!rig.app.update_mark());
}

#[test]
fn an_installer_that_will_not_start_is_reported() {
    let mut rig = Rig::new();
    rig.app.updates.launcher = Box::new(|_| Err(io::Error::other("no")));
    rig.found("v0.4.1", true);
    rig.app.live = None;
    rig.deliver(Msg::Downloaded(Ok(PathBuf::from("x.exe"))));
    assert_eq!(
        rig.state(),
        view::UpdateState::Failed(view::UpdateProblem::Install)
    );
}

#[test]
fn every_problem_has_a_sentence_in_both_languages() {
    use view::UpdateProblem as P;
    for lang in ["pt-BR", "en"] {
        let tr = crate::i18n::Tr::new(lang);
        for problem in [
            P::NotFound,
            P::Network,
            P::Malformed,
            P::Missing,
            P::Hash,
            P::Disk,
            P::Install,
        ] {
            let id = view::updates_problem_id(problem);
            let text = tr.t(id);
            assert!(!text.is_empty() && text != id, "{lang}: {id}");
        }
    }
}
