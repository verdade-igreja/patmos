//! `PATMOS_STALL_TEST=1`: proves that a busy operator window does not freeze the projector.
//!
//! The operator window stops for [`STALL`] every [`EVERY`], [`STALLS`] times, and the longest
//! wait between two projector frames during each stop goes to the log with the verdict. Put
//! something that moves on the projector first (the fundo animado, or a video): a still slide is
//! not painted again, so it says nothing.

use std::time::{Duration, Instant};

use eframe::egui;

use super::PatmosApp;
use super::output_frame::OutputFrames;
use super::output_watch::OUTPUT_GAP;

const STALL: Duration = Duration::from_millis(300);
const EVERY: Duration = Duration::from_secs(2);
const STALLS: usize = 10;
/// Time to open the windows and compile the shaders.
const FIRST: Duration = Duration::from_secs(8);

pub(in crate::app) struct StallTest {
    next: Instant,
    /// When each stop began and ended.
    stalls: Vec<(Instant, Instant)>,
}

impl StallTest {
    /// Starts keeping the paint times of `frames` when the test is asked for.
    pub(in crate::app) fn from_env(frames: &OutputFrames) -> Option<Self> {
        let on = std::env::var("PATMOS_STALL_TEST").is_ok_and(|value| value.trim() == "1");
        on.then(|| {
            frames.keep_painted();
            Self {
                next: Instant::now() + FIRST,
                stalls: Vec::new(),
            }
        })
    }
}

/// The longest time without a projector frame that touches `from..until`. `None` when nothing
/// was painted before `from` or after `until`: the wait is then not measured.
fn longest_gap(painted: &[Instant], from: Instant, until: Instant) -> Option<Duration> {
    if painted.first().is_none_or(|first| *first > from)
        || painted.last().is_none_or(|last| *last < until)
    {
        return None;
    }
    painted
        .windows(2)
        .filter(|pair| pair[1] > from && pair[0] < until)
        .map(|pair| pair[1] - pair[0])
        .max()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
    /// The projector was not smooth between the stops either: a still picture, or a machine too
    /// slow to tell.
    Unclear,
}

/// `calm` and `stalled`: the longest gap in each stretch without and with a stop.
fn verdict(calm: &[Option<Duration>], stalled: &[Option<Duration>]) -> Verdict {
    let smooth = |gap: &Option<Duration>| gap.is_some_and(|gap| gap < OUTPUT_GAP);
    if calm.is_empty() || calm.iter().filter(|gap| smooth(gap)).count() * 2 < calm.len() {
        Verdict::Unclear
    } else if stalled.iter().all(smooth) {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

fn milliseconds(gaps: &[Option<Duration>]) -> String {
    let texts: Vec<String> = gaps
        .iter()
        .map(|gap| {
            gap.map_or("none".to_owned(), |gap| {
                format!("{:.1}", gap.as_secs_f64() * 1000.0)
            })
        })
        .collect();
    texts.join(", ")
}

impl PatmosApp {
    /// Runs in the operator window's pass, where its slow work would be.
    pub(in crate::app) fn drive_stall_test(&mut self, ctx: &egui::Context) {
        let Some(test) = &mut self.stall_test else {
            return;
        };
        let now = Instant::now();
        if now < test.next {
            ctx.request_repaint_after(test.next - now);
            return;
        }
        if test.stalls.len() < STALLS {
            test.next = now + EVERY;
            let began = Instant::now();
            std::thread::sleep(STALL);
            test.stalls.push((began, Instant::now()));
            ctx.request_repaint_after(EVERY);
            return;
        }
        let stalls = std::mem::take(&mut test.stalls);
        self.stall_test = None;
        self.report_stall_test(ctx, &stalls);
    }

    fn report_stall_test(&self, ctx: &egui::Context, stalls: &[(Instant, Instant)]) {
        let painted = self.output_frames.painted();
        let stalled: Vec<_> = stalls
            .iter()
            .map(|(from, until)| longest_gap(&painted, *from, *until))
            .collect();
        let calm: Vec<_> = stalls
            .iter()
            .map(|(_, until)| longest_gap(&painted, *until + STALL, *until + STALL * 2))
            .collect();
        let verdict = match verdict(&calm, &stalled) {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Unclear => "UNCLEAR (put the fundo animado or a video on the projector first)",
        };
        let info = match self.own_projector() {
            Some(link) => link.info(),
            None => ctx
                .input(|input| input.raw.viewports.get(&self.output_id).cloned())
                .unwrap_or_default(),
        };
        let adapter = self.gpu.as_ref().map(|gpu| gpu.adapter.get_info());
        log::info!(
            "stall test: {verdict}\n  \
             operator stopped {} ms, {} times; output painted by {}\n  \
             longest output gap during each stop, ms: {}\n  \
             longest output gap between the stops, ms: {}\n  \
             system {} {}, adapter {:?}, backend {:?}, driver {:?}\n  \
             output {:?} px, monitor {:?} Hz, scale {:?}, fullscreen {:?}, covered {:?}",
            STALL.as_millis(),
            stalls.len(),
            if self.own_projector().is_some() {
                "its own thread"
            } else {
                "the operator window's thread"
            },
            milliseconds(&stalled),
            milliseconds(&calm),
            std::env::consts::OS,
            std::env::consts::ARCH,
            adapter.as_ref().map(|adapter| adapter.name.as_str()),
            adapter.as_ref().map(|adapter| adapter.backend),
            adapter.as_ref().map(|adapter| adapter.driver_info.as_str()),
            self.output_frame_px(),
            info.monitor_refresh_rate,
            info.native_pixels_per_point,
            info.fullscreen,
            info.occluded,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, ms: &[u64]) -> Vec<Instant> {
        ms.iter()
            .map(|ms| start + Duration::from_millis(*ms))
            .collect()
    }

    fn ms(ms: u64) -> Option<Duration> {
        Some(Duration::from_millis(ms))
    }

    #[test]
    fn the_gap_counts_from_the_frame_before_the_stop_to_the_one_after() {
        let start = Instant::now();
        let time = |ms| start + Duration::from_millis(ms);
        let frozen = at(start, &[0, 16, 32, 340, 356]);
        assert_eq!(longest_gap(&frozen, time(35), time(335)), ms(308));
        let smooth = at(start, &[0, 100, 116, 150, 166, 900]);
        assert_eq!(longest_gap(&smooth, time(101), time(160)), ms(34));
    }

    #[test]
    fn a_stop_without_frames_on_both_sides_is_not_measured() {
        let start = Instant::now();
        let time = |ms| start + Duration::from_millis(ms);
        assert_eq!(longest_gap(&[], time(0), time(10)), None);
        assert_eq!(longest_gap(&at(start, &[5, 20]), time(0), time(10)), None);
        assert_eq!(longest_gap(&at(start, &[0, 5]), time(1), time(10)), None);
    }

    #[test]
    fn only_a_moving_projector_can_pass_or_fail() {
        let smooth = [ms(17), ms(18)];
        assert_eq!(verdict(&smooth, &[ms(20), ms(17)]), Verdict::Pass);
        assert_eq!(verdict(&smooth, &[ms(20), ms(310)]), Verdict::Fail);
        assert_eq!(verdict(&smooth, &[ms(20), None]), Verdict::Fail);
        assert_eq!(verdict(&[ms(2_000), None], &[None]), Verdict::Unclear);
        assert_eq!(verdict(&[], &[]), Verdict::Unclear);
    }
}
