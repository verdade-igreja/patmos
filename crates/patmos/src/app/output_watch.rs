//! Notices when the projector stops drawing while it still has something to show.
//!
//! On Windows the output window has been seen to stop painting after the operator clicks in
//! Patmos: the projector holds the last picture and a live video stands still until someone
//! clicks the output's taskbar entry. The operator window runs this check every frame. When the
//! output owes a picture and has not painted for [`STALL`], it nudges that window and writes
//! the window's state to the log, so the cause can be read from `patmos.log` afterwards.
//!
//! A window the system reports as covered (`occluded`, as a windowed projector behind Patmos on
//! a laptop) is not drawn by macOS until it is shown again. That is expected, so it is logged
//! once at info level, not as a warning every [`NUDGE_EVERY`]. The nudges go on either way.

use std::time::{Duration, Instant};

use eframe::egui;

use super::PatmosApp;
use super::shared::with_shared;

/// How long the output may owe a picture before it counts as stalled. A fade or a video frame
/// is due every 16–33 ms, so one second is well past any slow frame.
pub(in crate::app) const STALL: Duration = Duration::from_secs(1);

/// The shortest time between two nudges of the same stall.
const NUDGE_EVERY: Duration = Duration::from_secs(2);

/// How often the operator window looks again while the output owes a picture.
pub(in crate::app) const RECHECK: Duration = Duration::from_millis(250);

/// What the operator window does after one check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Verdict {
    /// The output painted recently, or owes nothing.
    Fine,
    /// The output has owed a picture for `for_` without painting. Nudge it when `nudge`.
    Stalled { for_: Duration, nudge: bool },
    /// The output painted again after a stall that lasted `for_`.
    Recovered { for_: Duration },
}

#[derive(Debug, Default)]
pub(in crate::app) struct OutputWatch {
    /// When the output started to owe a picture, after a stretch of owing nothing.
    owed_since: Option<Instant>,
    /// When the current stall began. `None` while the output is fine.
    stalled_at: Option<Instant>,
    last_nudge: Option<Instant>,
    /// The covered window was already logged for this stretch of being covered.
    covered_noted: bool,
}

impl OutputWatch {
    /// `owed`: a change waits to be painted, or the operator window keeps asking the output
    /// for frames (a playing video, a running fade). `painted_at`: the output's last full pass.
    pub(in crate::app) fn check(
        &mut self,
        now: Instant,
        owed: bool,
        painted_at: Option<Instant>,
    ) -> Verdict {
        if !owed {
            self.owed_since = None;
            return self.recover(now, painted_at);
        }
        let owed_since = *self.owed_since.get_or_insert(now);
        // The clock starts at the later of "began to owe" and "last painted".
        let waiting_from = painted_at.map_or(owed_since, |painted| painted.max(owed_since));
        let waited = now.saturating_duration_since(waiting_from);
        if waited < STALL {
            return self.recover(now, painted_at);
        }
        let stalled_at = *self.stalled_at.get_or_insert(waiting_from);
        let nudge = self
            .last_nudge
            .is_none_or(|last| now.saturating_duration_since(last) >= NUDGE_EVERY);
        if nudge {
            self.last_nudge = Some(now);
        }
        Verdict::Stalled {
            for_: now.saturating_duration_since(stalled_at),
            nudge,
        }
    }

    /// Whether to write the one line for a covered window: true the first time it is covered,
    /// and again only after it was shown in between.
    pub(in crate::app) fn note_covered(&mut self, covered: bool) -> bool {
        let first = covered && !self.covered_noted;
        self.covered_noted = covered;
        first
    }

    fn recover(&mut self, now: Instant, painted_at: Option<Instant>) -> Verdict {
        let Some(stalled_at) = self.stalled_at else {
            return Verdict::Fine;
        };
        // Owing nothing is not proof the window came back: only a new paint is.
        if painted_at.is_none_or(|painted| painted <= stalled_at) {
            return Verdict::Fine;
        }
        self.stalled_at = None;
        self.last_nudge = None;
        Verdict::Recovered {
            for_: now.saturating_duration_since(stalled_at),
        }
    }
}

impl PatmosApp {
    /// Runs on the operator window each frame the projection is shown. `waking`: this frame
    /// already asked the output to repaint for a fade or the background layer.
    pub(super) fn watch_output(&mut self, ctx: &egui::Context, waking: bool) {
        let output_id = self.output_id;
        let fullscreen = !self.windowed;
        let own_thread = self.own_projector().map(|projector| projector.info());
        let own_window = own_thread.is_some();
        let info =
            own_thread.or_else(|| ctx.input(|input| input.raw.viewports.get(&output_id).cloned()));
        let minimized = info
            .as_ref()
            .is_some_and(|info| info.minimized == Some(true));
        // The output's own ui does not run while it is minimized, so it cannot restore itself.
        // The window with its own thread is restored by `ProjectorWindow`.
        if !own_window {
            for command in super::restore_commands(minimized, fullscreen) {
                ctx.send_viewport_cmd_to(output_id, command);
            }
        }
        let (pending, painted_at) = with_shared(&self.shared, |shared| {
            (shared.pending.is_some(), shared.output_painted_at)
        });
        let owed = pending || waking || self.live_videos.wants_repaint();
        let now = Instant::now();
        let covered = info
            .as_ref()
            .is_some_and(|info| info.occluded == Some(true));
        let was_covered = self.output_watch.covered_noted;
        if !covered {
            self.output_watch.note_covered(false);
        }
        match self.output_watch.check(now, owed, painted_at) {
            Verdict::Fine => {}
            Verdict::Stalled { for_, nudge } => {
                if nudge {
                    if !covered {
                        log::warn!(
                            "output has not painted for {} ms; nudging it ({})",
                            for_.as_millis(),
                            describe(info.as_ref())
                        );
                    } else if self.output_watch.note_covered(true) {
                        log::info!(
                            "the output window is covered by another window, so the system does \
                             not draw it until it is shown; nudging it ({})",
                            describe(info.as_ref())
                        );
                    }
                    if own_window {
                        self.output_frames.waker().wake();
                    } else {
                        ctx.send_viewport_cmd_to(
                            output_id,
                            egui::ViewportCommand::RequestPaintWhileHidden,
                        );
                    }
                }
                ctx.request_repaint_of(output_id);
            }
            // Shown again after being covered is the expected end of that wait.
            Verdict::Recovered { for_ } if was_covered => {
                log::info!("output painted again after {} ms", for_.as_millis());
            }
            Verdict::Recovered { for_ } => {
                log::warn!("output painted again after {} ms", for_.as_millis());
            }
        }
        if owed {
            ctx.request_repaint_after(RECHECK);
        }
    }
}

/// The output window's state as egui last saw it, for the log.
fn describe(info: Option<&egui::ViewportInfo>) -> String {
    let Some(info) = info else {
        return "no viewport info".to_owned();
    };
    format!(
        "minimized {:?}, occluded {:?}, focused {:?}, fullscreen {:?}, inner {:?}, monitor {:?}",
        info.minimized,
        info.occluded,
        info.focused,
        info.fullscreen,
        info.inner_rect.map(|rect| rect.size()),
        info.monitor_size,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_covered_window_is_noted_once_until_it_is_shown_again() {
        let mut watch = OutputWatch::default();
        assert!(watch.note_covered(true));
        assert!(!watch.note_covered(true));
        assert!(!watch.note_covered(true));
        assert!(!watch.note_covered(false));
        assert!(watch.note_covered(true), "covered again after being shown");
    }

    #[test]
    fn an_output_that_owes_nothing_is_fine_however_long_it_waits() {
        let start = Instant::now();
        let mut watch = OutputWatch::default();
        assert_eq!(
            watch.check(start + ms(60_000), false, Some(start)),
            Verdict::Fine
        );
    }

    #[test]
    fn a_change_painted_in_time_is_fine() {
        let start = Instant::now();
        let mut watch = OutputWatch::default();
        assert_eq!(watch.check(start, true, None), Verdict::Fine);
        assert_eq!(
            watch.check(start + ms(900), true, Some(start + ms(20))),
            Verdict::Fine
        );
        // A video keeps owing; frames keep landing.
        assert_eq!(
            watch.check(start + ms(1_800), true, Some(start + ms(1_790))),
            Verdict::Fine
        );
    }

    #[test]
    fn owing_a_second_without_a_paint_stalls_and_nudges_every_two_seconds() {
        let start = Instant::now();
        let painted = Some(start);
        let mut watch = OutputWatch::default();
        assert_eq!(watch.check(start + ms(10), true, painted), Verdict::Fine);
        assert_eq!(
            watch.check(start + ms(1_010), true, painted),
            Verdict::Stalled {
                for_: ms(1_000),
                nudge: true
            }
        );
        assert_eq!(
            watch.check(start + ms(2_000), true, painted),
            Verdict::Stalled {
                for_: ms(1_990),
                nudge: false
            }
        );
        assert_eq!(
            watch.check(start + ms(3_010), true, painted),
            Verdict::Stalled {
                for_: ms(3_000),
                nudge: true
            }
        );
    }

    #[test]
    fn the_clock_starts_when_the_output_began_to_owe_not_at_its_last_paint() {
        // A still slide painted a minute ago, then the operator goes to the next one.
        let start = Instant::now();
        let mut watch = OutputWatch::default();
        let painted = Some(start);
        assert_eq!(
            watch.check(start + ms(60_000), true, painted),
            Verdict::Fine
        );
        assert_eq!(
            watch.check(start + ms(60_500), true, painted),
            Verdict::Fine
        );
        assert!(matches!(
            watch.check(start + ms(61_000), true, painted),
            Verdict::Stalled { .. }
        ));
    }

    #[test]
    fn a_new_paint_ends_the_stall_and_reports_how_long_it_lasted() {
        let start = Instant::now();
        let mut watch = OutputWatch::default();
        watch.check(start, true, Some(start));
        watch.check(start + ms(1_500), true, Some(start));
        assert_eq!(
            watch.check(start + ms(4_000), true, Some(start + ms(3_900))),
            Verdict::Recovered { for_: ms(4_000) }
        );
        assert_eq!(
            watch.check(start + ms(4_100), true, Some(start + ms(4_090))),
            Verdict::Fine
        );
    }

    #[test]
    fn a_stall_that_stops_owing_without_a_paint_stays_open_until_a_paint() {
        let start = Instant::now();
        let mut watch = OutputWatch::default();
        watch.check(start, true, Some(start));
        watch.check(start + ms(1_500), true, Some(start));
        // The video was taken off; nothing owed, but the window never painted.
        assert_eq!(
            watch.check(start + ms(2_000), false, Some(start)),
            Verdict::Fine
        );
        assert_eq!(
            watch.check(start + ms(5_000), false, Some(start + ms(4_000))),
            Verdict::Recovered { for_: ms(5_000) }
        );
    }
}

/// A projector frame later than this, while the previous one asked for it, is logged. At
/// 60 Hz that is six missed frames: a freeze the congregation can see in a moving fundo.
pub(in crate::app) const OUTPUT_GAP: Duration = Duration::from_millis(100);

/// An operator frame longer than this is logged. It holds the projector for as long when both
/// windows draw on one thread (`PATMOS_OUTPUT=viewport`).
const SLOW_OPERATOR_FRAME: Duration = Duration::from_millis(50);

/// The gap before the output frame painted at `now`, when it is worth a log line.
pub(in crate::app) fn output_gap(
    previous: Option<Instant>,
    now: Instant,
    awake: bool,
) -> Option<Duration> {
    let gap = now.saturating_duration_since(previous?);
    (awake && gap >= OUTPUT_GAP).then_some(gap)
}

/// Logs a projector freeze: the output asked for its next frame and waited [`OUTPUT_GAP`] or more.
pub(in crate::app) fn note_output_gap(previous: Option<Instant>, now: Instant, awake: bool) {
    if let Some(gap) = output_gap(previous, now, awake) {
        log::warn!("output frame came {} ms late", gap.as_millis());
    }
}

/// Logs the operator frame when it is dropped after [`SLOW_OPERATOR_FRAME`] or more.
pub(in crate::app) struct SlowFrame(Instant);

impl SlowFrame {
    pub(in crate::app) fn operator() -> Self {
        Self(Instant::now())
    }
}

impl Drop for SlowFrame {
    fn drop(&mut self) {
        let took = self.0.elapsed();
        if took >= SLOW_OPERATOR_FRAME {
            log::debug!("operator frame took {} ms", took.as_millis());
        }
    }
}

#[cfg(test)]
mod gap_tests {
    use std::time::{Duration, Instant};

    use super::{OUTPUT_GAP, output_gap};

    #[test]
    fn only_a_late_frame_after_an_awake_one_counts() {
        let start = Instant::now();
        let late = start + OUTPUT_GAP;
        assert_eq!(output_gap(Some(start), late, true), Some(OUTPUT_GAP));
        assert_eq!(
            output_gap(Some(start), late, false),
            None,
            "an idle output waits"
        );
        assert_eq!(
            output_gap(Some(start), start + Duration::from_millis(33), true),
            None
        );
        assert_eq!(
            output_gap(None, late, true),
            None,
            "the first frame has no gap"
        );
    }
}
