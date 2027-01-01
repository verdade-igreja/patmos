//! Patmos: an operator window and an output window.
//!
//! Logs also go to `<data dir>/patmos.log`, and a fatal error before any window opens is a
//! native message box.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod arrangement;
mod awake;
mod backdrop;
mod background;
mod beat;
mod crash;
mod deck;
mod emet;
mod errors;
mod gpu_gate;
mod i18n;
mod icon;
mod language;
mod live_edit;
mod log_file;
mod media;
mod monitors;
mod operator;
mod output;
mod pdf;
mod reveal;
mod session;
mod shortcuts;
mod slide_fonts;
mod startup;
mod templates;
mod video_background;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use clap::Parser;

use chrono::Local;
use patmos_library::ImportMode;

use app::PatmosApp;
use session::{
    database_path, default_event_name, import_and_report, load_session, startup_message,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum Lang {
    /// Brazilian Portuguese.
    #[value(name = "pt-BR")]
    PtBr,
    /// English.
    #[value(name = "en")]
    En,
}

impl Lang {
    fn as_str(self) -> &'static str {
        match self {
            Self::PtBr => "pt-BR",
            Self::En => "en",
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "patmos", about = "Patmos", version)]
struct Args {
    /// Monitor index for the output, in winit's `available_monitors()` order.
    /// Absent: the saved screen, or the second screen. This launch only; it is not stored.
    #[arg(long)]
    output_monitor: Option<usize>,

    /// Open the output as a normal window instead of fullscreen on a monitor.
    #[arg(long)]
    windowed: bool,

    /// Windowed output size, `<W>x<H>` in points. Used with `--windowed`.
    #[arg(long, value_parser = parse_windowed_size, default_value = "960x540")]
    windowed_size: [f32; 2],

    /// Operator window size, `<W>x<H>` in points. Without this flag the window opens maximized.
    #[arg(long, value_parser = parse_windowed_size)]
    operator_size: Option<[f32; 2]>,

    /// PNG or JPEG background. A bad file falls back to black.
    #[arg(long)]
    background: Option<PathBuf>,

    /// Interface language for this launch: `pt-BR` or `en`. Without it, the one chosen in
    /// Configurações, or the system's on the first start.
    #[arg(long, value_enum)]
    lang: Option<Lang>,

    /// Directory for `patmos.db`. Without it, the library uses the platform data directory.
    #[arg(long)]
    data_dir: Option<PathBuf>,

    /// Import every `.txt` song in this directory, print the report and exit.
    #[arg(long)]
    import: Option<PathBuf>,

    /// With `--import`, replace songs that are already in the library.
    #[arg(long, requires = "import")]
    replace: bool,

    /// Start auto mode on the recovered live item. Not saved; a later launch starts stopped.
    #[arg(long)]
    start_auto: bool,

    /// Do not look for a new version when the window opens (for this launch only). The
    /// Atualizações page still checks when asked.
    #[arg(long)]
    no_update_check: bool,

    /// Draw a design screen instead of the operator app. `all` walks every screen.
    /// The other flags are ignored. Compiled only with `--features design`.
    #[cfg(feature = "design")]
    #[arg(long)]
    design: Option<String>,

    /// Print registered design screen names, one per line, and exit.
    /// Compiled only with `--features design`.
    #[cfg(feature = "design")]
    #[arg(long)]
    design_list: bool,

    /// With `--design`, save one PNG per state, language and scale, then exit.
    #[cfg(feature = "design")]
    #[arg(long, requires = "design")]
    screenshots: Option<PathBuf>,

    /// With `--screenshots`, draw off the screen: no window opens.
    #[cfg(feature = "design")]
    #[arg(long, requires = "screenshots")]
    no_window: bool,
}

/// Operator window minimum, in points. The interface fits a small laptop.
const OPERATOR_MIN_INNER_SIZE: [f32; 2] = [960.0, 510.0];

/// Restore size after unmaximize, and the inner size used while maximized.
const OPERATOR_DEFAULT_INNER_SIZE: [f32; 2] = [1280.0, 860.0];

/// Without a system frame the bar also holds the window buttons, so it needs 80 points more
/// before the menus and the shortcuts meet (checked in `top_bar`'s tests).
const FRAMELESS_MIN_INNER_WIDTH: f32 = 1040.0;

fn parse_windowed_size(raw: &str) -> Result<[f32; 2], String> {
    let Some((width, height)) = raw.split_once('x') else {
        return Err(format!("expected <W>x<H>, for example 1440x300, got {raw}"));
    };
    if width.is_empty() || height.is_empty() || height.contains('x') {
        return Err(format!("expected <W>x<H>, for example 1440x300, got {raw}"));
    }
    let width: u32 = width
        .parse()
        .map_err(|_| format!("invalid width in {raw}"))?;
    let height: u32 = height
        .parse()
        .map_err(|_| format!("invalid height in {raw}"))?;
    if width == 0 || height == 0 {
        return Err(format!("windowed size must be at least 1x1, got {raw}"));
    }
    Ok([width as f32, height as f32])
}

fn main() {
    // First, before arguments and the log: the crash reporter re-runs this binary, and in that
    // process `sentry::init` does not return. Nothing above may open the database or a window.
    let _crash_guard = crash::init();
    let args = Args::parse();
    #[cfg(feature = "design")]
    if args.design_list {
        for name in app::design::screen_names() {
            println!("{name}");
        }
        return;
    }
    #[cfg(feature = "design")]
    if let Some(screen) = args.design.as_deref() {
        // Fixtures only: the library, the output window and the other flags stay unused.
        let done = match args.screenshots.as_deref() {
            Some(dir) if args.no_window => app::design::save_without_window(screen, dir),
            dir => app::design::run(screen, dir).map_err(|err| err.to_string()),
        };
        if let Err(err) = done {
            eprintln!("design harness: {err}");
            std::process::exit(1);
        }
        return;
    }
    // The log file lives next to the database, so the arguments come first.
    log_file::init(args.data_dir.as_deref());
    crash::warn_if_dsn_rejected();
    let flag = args.lang.map(Lang::as_str);
    let system = sys_locale::get_locale();
    // Until the library opens, there is no stored choice to read.
    let tr = i18n::Tr::new(flag.unwrap_or_else(|| language::from_system(system.as_deref())));
    let log_path = log_file::log_path(args.data_dir.as_deref());
    let Some(path) = database_path(args.data_dir.as_deref()) else {
        let failure = startup::Failure::NoDataDir;
        startup::fail(&tr, &failure, None, "no data directory");
    };
    // A restore asked for last time takes the library's place before it is opened.
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M").to_string();
    let kept = match patmos_library::apply_pending_restore(&path, &stamp) {
        Ok(kept) => kept,
        Err(err) => {
            let failure = startup::Failure::Library(tr.t("startup-restore-failed"));
            startup::fail(
                &tr,
                &failure,
                log_path.as_deref(),
                &format!("restore: {err}"),
            );
        }
    };
    let mut library = match patmos_library::Library::open(&path) {
        Ok(library) => library,
        // `--import` is a command in a terminal: it says so there.
        Err(err) if args.import.is_some() => die(&startup_message(&tr, &err)),
        Err(patmos_library::LibraryError::Locked) => {
            // Where the other window cannot be raised, it is still asked, and the message says
            // it is open.
            if startup::ask_front(&path) && startup::can_raise_windows() {
                return;
            }
            let failure = startup::Failure::AlreadyOpen;
            startup::fail(&tr, &failure, None, "the library is in use");
        }
        Err(err) => fail_library(&tr, log_path.as_deref(), &err),
    };
    if let Some(kept) = kept
        && let Err(err) = library.set_setting(app::KEY_KEPT, &kept.display().to_string())
    {
        log::warn!("restore note: {err}");
    }
    let tr = i18n::Tr::new(chosen_language(&mut library, flag, system.as_deref()));
    if let Some(dir) = &args.import {
        let mode = if args.replace {
            ImportMode::ReplaceExisting
        } else {
            ImportMode::SkipExisting
        };
        match import_and_report(&mut library, dir, mode, &tr) {
            Ok(report) => {
                println!("{report}");
                return;
            }
            Err(err) => {
                log::error!("import: {err}");
                die(&tr.t("import-unreadable"))
            }
        }
    }
    let today = Local::now().date_naive();
    let name = default_event_name(&tr, today);
    let session = match load_session(library, today, &name) {
        Ok(session) => session,
        Err(err) => fail_library(&tr, log_path.as_deref(), &err),
    };

    let title = tr.t("app-title");
    let decoded = app::decode_background(&tr, args.background.as_deref());
    let saved_monitor = app::saved_output_monitor(&session.library).unwrap_or(1);
    let saved_screen = app::saved_output_screen(&session.library);
    let windowed_size = args.windowed_size;

    let mut native_options = eframe::NativeOptions {
        viewport: operator_viewport(&title, args.operator_size),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    gpu_gate::hear_lost_surfaces(&mut native_options.wgpu_options);
    gpu_gate::reserve_small_blocks(&mut native_options.wgpu_options);

    let projector = app::ProjectorLink::from_env();
    // `tr` goes into the app, and the failure below may need words too.
    let failure_tr = i18n::Tr::new(tr.lang());
    let failure_log = log_path.clone();
    let opened = Arc::new(AtomicBool::new(false));
    let window_opened = Arc::clone(&opened);
    let run = std::panic::AssertUnwindSafe(|| {
        monitors::run_native(
            &title,
            native_options,
            projector.clone(),
            move |creation, monitor_count| {
                // `--output-monitor` is taken as given. Otherwise the saved screen is looked up by
                // name, because Windows can list the screens in another order from one start to
                // the next.
                let listed = monitors::screens();
                let monitor = args.output_monitor.unwrap_or_else(|| {
                    monitors::output_screen(saved_monitor, saved_screen.as_ref(), &listed)
                        .unwrap_or(saved_monitor)
                });
                let mode = app::choose_output_mode(monitor_count, monitor, args.windowed);
                log::info!(
                    "output: {monitor_count:?} monitors, requested {monitor}, windowed flag {}, mode {mode:?}",
                    args.windowed
                );
                operator::apply_style(&creation.egui_ctx);
                window_opened.store(true, Ordering::Relaxed);
                let ctx = creation.egui_ctx.clone();
                if let Err(err) =
                    startup::listen_for_second(&path, move || startup::bring_to_front(&ctx))
                {
                    log::warn!("a second Patmos cannot bring this one forward: {err}");
                }
                let background = app::Background::new(&creation.egui_ctx, decoded);
                let start_auto = args.start_auto;
                let app = PatmosApp::new(
                    background,
                    monitor,
                    mode.is_windowed(),
                    windowed_size,
                    tr,
                    session,
                    start_auto,
                )
                .with_log_path(log_path)
                .with_output_mode(mode)
                .with_projector(projector);
                let app = if args.output_monitor.is_some() {
                    app.with_output_monitor_flag()
                } else {
                    app
                };
                let app = if args.no_update_check {
                    app
                } else {
                    app.with_update_check()
                };
                // macOS: the bar is the title strip and the menus are the system's.
                let app = if cfg!(target_os = "macos") {
                    app.with_title_strip(&creation.egui_ctx)
                } else {
                    // Windows and Linux: no system frame, the bar is the title bar.
                    app.with_custom_frame()
                };
                Ok(Box::new(app))
            },
        )
    });
    let failure = startup::Failure::Window;
    match std::panic::catch_unwind(run) {
        // eframe logs a graphics failure and ends the loop without returning it, so a run that
        // never made the app did not open.
        Ok(Ok(())) if !opened.load(Ordering::Relaxed) => startup::fail(
            &failure_tr,
            &failure,
            failure_log.as_deref(),
            "the event loop ended before the window was made",
        ),
        Ok(Ok(())) => {}
        Ok(Err(err)) if !opened.load(Ordering::Relaxed) => startup::fail(
            &failure_tr,
            &failure,
            failure_log.as_deref(),
            &err.to_string(),
        ),
        Ok(Err(err)) => die(&format!("eframe stopped: {err}")),
        // A panic before the window: the graphics stack often fails this way.
        Err(_) if !opened.load(Ordering::Relaxed) => startup::fail(
            &failure_tr,
            &failure,
            failure_log.as_deref(),
            "panic while starting",
        ),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

fn fail_library(
    tr: &i18n::Tr,
    log: Option<&std::path::Path>,
    err: &patmos_library::LibraryError,
) -> ! {
    let failure = startup::Failure::Library(startup::library_detail(tr, err));
    startup::fail(tr, &failure, log, &err.to_string())
}

/// The language of this run. A first start without `--lang` also stores it, so a later change
/// of the system's language does not change the app's.
fn chosen_language(
    library: &mut patmos_library::Library,
    flag: Option<&str>,
    system: Option<&str>,
) -> &'static str {
    let stored = library.setting(language::KEY).ok().flatten();
    // Every run has written this key since long before the language was stored.
    let used_before = matches!(library.setting("ui_lyric_smooth"), Ok(Some(_)));
    let lang = language::choose(flag, stored.as_deref(), used_before, system);
    if stored.is_none()
        && flag.is_none()
        && let Err(err) = library.set_setting(language::KEY, lang)
    {
        log::warn!("could not store the language: {err}");
    }
    lang
}

/// A failure with nothing to show in a window: a command in a terminal, or a run that had
/// already opened.
fn die(message: &str) -> ! {
    log::error!("{message}");
    eprintln!("{message}");
    std::process::exit(1);
}

/// The operator window. On macOS the content runs under the title bar (see
/// `PatmosApp::with_title_strip`), so the app bar sits beside the window buttons.
///
/// `size` is `None` unless `--operator-size` was given: then the window opens maximized
/// (taskbar and menu bar stay). A passed size keeps that window and does not maximize.
/// Maximize uses the same winit path as the top bar (`ViewportCommand::Maximized`); on
/// Windows an undecorated maximized window is limited to the work area, so it does not
/// cover the taskbar.
fn operator_viewport(title: &str, size: Option<[f32; 2]>) -> eframe::egui::ViewportBuilder {
    let maximized = size.is_none();
    let size = size.unwrap_or(OPERATOR_DEFAULT_INNER_SIZE);
    let builder = eframe::egui::ViewportBuilder::default()
        .with_title(title.to_owned())
        .with_inner_size(size)
        .with_maximized(maximized)
        .with_drag_and_drop(true)
        .with_app_id("patmos")
        .with_icon(icon::window_icon())
        .with_minimize_button(false);
    if cfg!(target_os = "macos") {
        builder
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_min_inner_size(OPERATOR_MIN_INNER_SIZE)
    } else {
        builder.with_decorations(false).with_min_inner_size([
            FRAMELESS_MIN_INNER_WIDTH.max(OPERATOR_MIN_INNER_SIZE[0]),
            OPERATOR_MIN_INNER_SIZE[1],
        ])
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;

    use super::{Args, Lang};

    #[test]
    fn lang_is_optional_and_accepts_pt_br_and_en() {
        let args = Args::try_parse_from(["patmos"]).unwrap();
        assert_eq!(args.lang, None);
        let args = Args::try_parse_from(["patmos", "--lang", "pt-BR"]).unwrap();
        assert_eq!(args.lang.map(Lang::as_str), Some("pt-BR"));
        let args = Args::try_parse_from(["patmos", "--lang", "en"]).unwrap();
        assert_eq!(args.lang.map(Lang::as_str), Some("en"));
        assert!(Args::try_parse_from(["patmos", "--lang", "fr"]).is_err());
    }

    #[test]
    fn data_dir_import_and_replace_parse() {
        let args =
            Args::try_parse_from(["patmos", "--data-dir", "/tmp/p", "--import", "/tmp/songs"])
                .unwrap();
        assert_eq!(args.data_dir, Some(PathBuf::from("/tmp/p")));
        assert_eq!(args.import, Some(PathBuf::from("/tmp/songs")));
        assert!(!args.replace);

        let args = Args::try_parse_from(["patmos", "--import", "/tmp/songs", "--replace"]).unwrap();
        assert!(args.replace);
        assert!(Args::try_parse_from(["patmos", "--replace"]).is_err());
    }

    #[test]
    fn the_update_check_at_start_is_skipped_only_by_its_flag() {
        let args = Args::try_parse_from(["patmos"]).unwrap();
        assert!(!args.no_update_check);
        let args = Args::try_parse_from(["patmos", "--no-update-check"]).unwrap();
        assert!(args.no_update_check);
    }

    #[test]
    fn start_auto_is_off_unless_the_flag_is_set() {
        let args = Args::try_parse_from(["patmos"]).unwrap();
        assert!(!args.start_auto);
        let args = Args::try_parse_from(["patmos", "--start-auto"]).unwrap();
        assert!(args.start_auto);
    }

    #[test]
    fn operator_minimum_is_960_by_510() {
        assert_eq!(super::OPERATOR_MIN_INNER_SIZE, [960.0, 510.0]);
    }

    #[test]
    fn the_operator_window_has_no_minimize_button() {
        // Maximize and close stay. Minimize would hide the controls while the output is up.
        let builder = super::operator_viewport("Patmos", Some([1280.0, 680.0]));
        assert_eq!(builder.minimize_button, Some(false));
        assert_ne!(builder.maximize_button, Some(false));
        assert_ne!(builder.close_button, Some(false));
    }

    #[test]
    fn the_operator_window_opens_maximized_unless_a_size_was_passed() {
        let builder = super::operator_viewport("Patmos", None);
        assert_eq!(builder.maximized, Some(true));
        assert_eq!(
            builder.inner_size,
            Some(eframe::egui::vec2(
                super::OPERATOR_DEFAULT_INNER_SIZE[0],
                super::OPERATOR_DEFAULT_INNER_SIZE[1]
            ))
        );
        assert_ne!(builder.fullscreen, Some(true));

        let builder = super::operator_viewport("Patmos", Some([1280.0, 680.0]));
        assert_eq!(builder.maximized, Some(false));
        assert_eq!(builder.inner_size, Some(eframe::egui::vec2(1280.0, 680.0)));
        assert_ne!(builder.fullscreen, Some(true));
    }

    #[test]
    fn operator_size_is_absent_unless_the_flag_is_set_and_parses() {
        let args = Args::try_parse_from(["patmos"]).unwrap();
        assert_eq!(args.operator_size, None);

        let args = Args::try_parse_from(["patmos", "--operator-size", "1920x860"]).unwrap();
        assert_eq!(args.operator_size, Some([1920.0, 860.0]));

        let args = Args::try_parse_from(["patmos", "--operator-size", "1100x700"]).unwrap();
        assert_eq!(args.operator_size, Some([1100.0, 700.0]));

        assert!(Args::try_parse_from(["patmos", "--operator-size", "wide"]).is_err());
        assert!(Args::try_parse_from(["patmos", "--operator-size", "0x860"]).is_err());
    }

    #[cfg(feature = "design")]
    #[test]
    fn design_flag_selects_a_screen_and_screenshots_need_it() {
        let args = Args::try_parse_from(["patmos", "--design", "main"]).unwrap();
        assert_eq!(args.design.as_deref(), Some("main"));
        assert!(args.screenshots.is_none());
        assert!(!args.design_list);

        let args = Args::try_parse_from(["patmos", "--design-list"]).unwrap();
        assert!(args.design_list);
        assert!(args.design.is_none());

        let args =
            Args::try_parse_from(["patmos", "--design", "all", "--screenshots", "out"]).unwrap();
        assert_eq!(args.design.as_deref(), Some("all"));
        assert_eq!(
            args.screenshots.as_deref(),
            Some(std::path::Path::new("out"))
        );

        assert!(Args::try_parse_from(["patmos", "--screenshots", "out"]).is_err());
    }

    #[cfg(not(feature = "design"))]
    #[test]
    fn design_flag_does_not_exist_without_the_feature() {
        assert!(Args::try_parse_from(["patmos", "--design", "main"]).is_err());
        assert!(Args::try_parse_from(["patmos", "--design-list"]).is_err());
    }
}
