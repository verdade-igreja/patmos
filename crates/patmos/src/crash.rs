//! Crash reports for a release build.
//!
//! A debug build, and a release build with no `SENTRY_DSN`, stays silent. Panics and native
//! crashes go to Sentry. Logs, traces, metrics, and personal data do not.

use std::sync::atomic::{AtomicBool, Ordering};

/// Set when the compiled DSN is non-empty and still not a DSN. Read after the logger exists.
static DSN_REJECTED: AtomicBool = AtomicBool::new(false);

/// The DSN a build reports with, or `None` when it stays silent.
pub(crate) fn reporting_dsn(debug_build: bool, raw: Option<&str>) -> Option<&str> {
    if debug_build {
        return None;
    }
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Starts crash reporting. `None` when this build stays silent or the DSN is unusable.
/// Hold the guard until `main` returns so events flush.
pub(crate) fn init() -> Option<sentry::ClientInitGuard> {
    let dsn = reporting_dsn(cfg!(debug_assertions), option_env!("SENTRY_DSN"))?;
    let parsed = match dsn.parse::<sentry::types::Dsn>() {
        Ok(parsed) => parsed,
        Err(_) => {
            DSN_REJECTED.store(true, Ordering::Relaxed);
            return None;
        }
    };
    let minidump = sentry::integrations::minidump::MinidumpIntegration::new();
    let mut options = sentry::ClientOptions::new()
        .maybe_release(sentry::release_name!())
        .environment("release")
        .sample_rate(1.0)
        .traces_sample_rate(0.0)
        .send_default_pii(false)
        .server_name("")
        .before_send(clear_identity)
        .add_integration(minidump);
    options.dsn = Some(parsed);
    Some(sentry::init(options))
}

/// Logs a rejected `SENTRY_DSN` once the logger is up. Before that, the log is ignored.
pub(crate) fn warn_if_dsn_rejected() {
    if DSN_REJECTED.load(Ordering::Relaxed) {
        log::warn!("SENTRY_DSN is not a valid DSN; crash reporting is off");
    }
}

fn clear_identity(
    mut event: sentry::protocol::Event<'static>,
) -> Option<sentry::protocol::Event<'static>> {
    event.user = None;
    event.server_name = None;
    Some(event)
}

#[cfg(test)]
mod tests {
    use super::reporting_dsn;

    #[test]
    fn a_debug_build_does_not_report() {
        assert_eq!(reporting_dsn(true, Some("https://example.ingest/1")), None);
    }

    #[test]
    fn a_missing_dsn_does_not_report() {
        assert_eq!(reporting_dsn(false, None), None);
    }

    #[test]
    fn a_blank_dsn_does_not_report() {
        assert_eq!(reporting_dsn(false, Some(" \t")), None);
    }

    #[test]
    fn a_release_build_reports_the_trimmed_dsn() {
        assert_eq!(
            reporting_dsn(false, Some("  https://example.ingest/1\n")),
            Some("https://example.ingest/1"),
        );
    }
}
