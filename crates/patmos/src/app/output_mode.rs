//! How the output window opens: fullscreen on a monitor, windowed on request, or windowed
//! because the monitor asked for does not exist.

/// What the output window does at startup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputMode {
    /// Borderless fullscreen on the monitor at this index.
    Fullscreen(usize),
    /// A normal resizable window, because `--windowed` was given.
    Windowed,
    /// A normal resizable window, because the requested monitor is not there.
    WindowedNoMonitor,
}

impl OutputMode {
    /// Whether the output is a normal window (asked for or fallen back to).
    #[must_use]
    pub fn is_windowed(self) -> bool {
        !matches!(self, Self::Fullscreen(_))
    }
}

/// Picks the output mode. `monitor_count` is the number of monitors the system reports; `None`
/// when it could not be read, in which case the requested monitor is trusted.
#[must_use]
pub fn choose_output_mode(
    monitor_count: Option<usize>,
    requested_monitor: usize,
    windowed: bool,
) -> OutputMode {
    if windowed {
        OutputMode::Windowed
    } else if monitor_count.is_some_and(|count| requested_monitor >= count) {
        OutputMode::WindowedNoMonitor
    } else {
        OutputMode::Fullscreen(requested_monitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_monitor_does_not_exist_on_one_screen() {
        assert_eq!(
            choose_output_mode(Some(1), 1, false),
            OutputMode::WindowedNoMonitor
        );
        assert!(OutputMode::WindowedNoMonitor.is_windowed());
    }

    #[test]
    fn an_existing_monitor_stays_fullscreen() {
        assert_eq!(
            choose_output_mode(Some(2), 1, false),
            OutputMode::Fullscreen(1)
        );
        assert_eq!(
            choose_output_mode(Some(1), 0, false),
            OutputMode::Fullscreen(0)
        );
        assert!(!OutputMode::Fullscreen(1).is_windowed());
    }

    #[test]
    fn the_index_equal_to_the_count_is_out_of_range() {
        assert_eq!(
            choose_output_mode(Some(3), 3, false),
            OutputMode::WindowedNoMonitor
        );
        assert_eq!(
            choose_output_mode(Some(3), 2, false),
            OutputMode::Fullscreen(2)
        );
    }

    #[test]
    fn explicit_windowed_wins_and_gives_no_notice_mode() {
        assert_eq!(choose_output_mode(Some(1), 1, true), OutputMode::Windowed);
        assert_eq!(choose_output_mode(Some(2), 1, true), OutputMode::Windowed);
        assert_eq!(choose_output_mode(None, 1, true), OutputMode::Windowed);
    }

    #[test]
    fn an_unknown_count_trusts_the_request() {
        assert_eq!(
            choose_output_mode(None, 1, false),
            OutputMode::Fullscreen(1)
        );
    }
}
