//! Crossfade between two output states, including the interruption rule.

use std::time::{Duration, Instant};

use crate::OutputState;

#[derive(Clone, Debug)]
pub struct Fade {
    pub from: OutputState,
    pub to: OutputState,
    pub start: Instant,
    /// How long this fade runs, chosen when it starts.
    ///
    /// Zero is already finished: [`Self::progress`] is 1.0 and [`Self::is_running`] is false.
    /// A text-only lyric change stores two legs here; a whole-picture fade stores [`Self::DURATION`].
    pub duration: Duration,
}

impl Fade {
    pub const DURATION: Duration = Duration::from_millis(300);

    /// A finished fade showing `state` (`from` == `to`).
    pub fn settled(state: OutputState, now: Instant) -> Self {
        Self {
            from: state.clone(),
            to: state,
            start: now,
            duration: Self::DURATION,
        }
    }

    /// The state [`Self::retarget`] keeps as `from`: `to` once this fade is half done, otherwise `from`.
    pub fn origin(&self, now: Instant) -> OutputState {
        if self.progress(now) >= 0.5 {
            self.to.clone()
        } else {
            self.from.clone()
        }
    }

    /// 0.0 at `start`, 1.0 from `start + duration` on. A zero duration is already 1.0.
    pub fn progress(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed >= self.duration {
            return 1.0;
        }
        let duration_ns = self.duration.as_nanos() as f64;
        let elapsed_ns = elapsed.as_nanos() as f64;
        (elapsed_ns / duration_ns) as f32
    }

    pub fn is_running(&self, now: Instant) -> bool {
        self.progress(now) < 1.0
    }

    /// A new fade to `to` starting at `now`, running for `duration`.
    ///
    /// `from` is this fade's `to` when the fade is at least half done, otherwise this fade's `from`.
    /// `duration` is the new fade's clock. Zero finishes on this frame.
    pub fn retarget(&self, to: OutputState, now: Instant, duration: Duration) -> Self {
        Self {
            from: self.origin(now),
            to,
            start: now,
            duration,
        }
    }

    /// Like [`Self::retarget`], for a line change while another line change runs: the line on
    /// screen keeps its opacity and goes on fading out, so nothing jumps back to full.
    ///
    /// Before halfway the outgoing line is still leaving, and the new fade starts at the same
    /// point of its first leg. From halfway the incoming line is arriving; it becomes the
    /// outgoing line, and the new fade starts where its first leg has that opacity. A settled
    /// fade starts the new one from the beginning.
    pub fn retarget_legs(&self, to: OutputState, now: Instant, duration: Duration) -> Self {
        let progress = if self.from == self.to {
            1.0
        } else {
            self.progress(now)
        };
        let (from, at) = if progress < 0.5 {
            (self.from.clone(), progress)
        } else {
            (self.to.clone(), 1.0 - progress)
        };
        let start = now.checked_sub(duration.mul_f32(at)).unwrap_or(now);
        Self {
            from,
            to,
            start,
            duration,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::Fade;
    use crate::{BackgroundKey, OutputState, TemplateKey};

    fn show(text: &str) -> OutputState {
        OutputState::Show {
            text: Some(text.to_owned()),
            background: Some(BackgroundKey::BUILT_IN),
            template: TemplateKey(0),
        }
    }

    #[test]
    fn settled_shows_one_state() {
        let now = Instant::now();
        let state = show("one");
        let fade = Fade::settled(state.clone(), now);
        assert_eq!(fade.from, state);
        assert_eq!(fade.to, state);
        assert_eq!(fade.start, now);
        assert_eq!(Fade::DURATION, Duration::from_millis(300));
    }

    #[test]
    fn progress_is_zero_at_the_start_and_one_when_the_duration_has_elapsed() {
        let start = Instant::now();
        let fade = Fade::settled(OutputState::Black, start);
        assert_eq!(fade.progress(start), 0.0);
        assert_eq!(fade.progress(start + Fade::DURATION / 2), 0.5);
        assert_eq!(fade.progress(start + Fade::DURATION), 1.0);
        assert_eq!(
            fade.progress(start + Fade::DURATION + Duration::from_secs(2)),
            1.0
        );
        assert_eq!(fade.progress(start - Duration::from_millis(50)), 0.0);
    }

    #[test]
    fn is_running_until_the_duration_has_elapsed() {
        let start = Instant::now();
        let fade = Fade::settled(OutputState::Black, start);
        assert!(fade.is_running(start));
        assert!(fade.is_running(start + Duration::from_millis(299)));
        assert!(!fade.is_running(start + Fade::DURATION));
        assert!(!fade.is_running(start + Fade::DURATION + Duration::from_millis(1)));
    }

    #[test]
    fn retarget_keeps_from_before_halfway_and_to_from_halfway_on() {
        let start = Instant::now();
        let from = show("from");
        let to = show("to");
        let next = show("next");
        let fade = Fade {
            from: from.clone(),
            to: to.clone(),
            start,
            duration: Fade::DURATION,
        };

        let early = fade.retarget(
            next.clone(),
            start + Duration::from_millis(149),
            Fade::DURATION,
        );
        assert_eq!(early.from, from);
        assert_eq!(early.to, next);
        assert_eq!(early.start, start + Duration::from_millis(149));
        assert_eq!(early.progress(early.start), 0.0);
        assert_eq!(early.duration, Fade::DURATION);

        let half = fade.retarget(next.clone(), start + Fade::DURATION / 2, Fade::DURATION);
        assert_eq!(half.from, to);
        assert_eq!(half.to, next);
        assert_eq!(half.start, start + Fade::DURATION / 2);

        let late = fade.retarget(
            OutputState::Black,
            start + Duration::from_millis(300),
            Fade::DURATION,
        );
        assert_eq!(late.from, to);
        assert_eq!(late.to, OutputState::Black);
    }

    #[test]
    fn a_zero_duration_is_already_finished() {
        let start = Instant::now();
        let fade = Fade {
            from: show("out"),
            to: show("in"),
            start,
            duration: Duration::ZERO,
        };
        assert_eq!(fade.progress(start), 1.0);
        assert_eq!(
            fade.progress(start + Duration::from_secs(2)),
            1.0,
            "a finished cut stays finished"
        );
        assert!(!fade.is_running(start));
    }

    #[test]
    fn the_stored_duration_is_the_clock_not_the_picture_fade() {
        let start = Instant::now();
        let fade = Fade {
            from: show("out"),
            to: show("in"),
            start,
            duration: Duration::from_millis(200),
        };
        assert_eq!(fade.progress(start + Duration::from_millis(100)), 0.5);
        assert!(fade.is_running(start + Duration::from_millis(199)));
        assert!(!fade.is_running(start + Duration::from_millis(200)));
        // A 100 ms leg (200 ms in all) is not stretched across the 300 ms picture fade.
        assert!(!fade.is_running(start + Fade::DURATION));

        let long = Fade {
            duration: Duration::from_millis(4_000),
            ..fade.clone()
        };
        let at_picture_fade = long.progress(start + Fade::DURATION);
        assert!((at_picture_fade - 0.075).abs() < 0.001, "{at_picture_fade}");
        assert!(long.is_running(start + Fade::DURATION));
        assert!(long.is_running(start + Duration::from_millis(3_999)));
        assert!(!long.is_running(start + Duration::from_millis(4_000)));
    }

    #[test]
    fn retarget_keeps_one_previous_text_and_drops_the_other() {
        let start = Instant::now();
        let one = show("one");
        let two = show("two");
        let three = show("three");
        let fade = Fade {
            from: one.clone(),
            to: two.clone(),
            start,
            duration: Duration::from_millis(200),
        };

        let early = fade.retarget(
            three.clone(),
            start + Duration::from_millis(40),
            Duration::from_millis(200),
        );
        assert_eq!(early.from, one);
        assert_eq!(early.to, three);
        assert!(early.from != two && early.to != two);

        let late = fade.retarget(
            three.clone(),
            start + Duration::from_millis(100),
            Duration::from_millis(2_000),
        );
        assert_eq!(late.from, two);
        assert_eq!(late.to, three);
        assert_eq!(late.duration, Duration::from_millis(2_000));
        assert!(late.is_running(late.start + Fade::DURATION));
        assert!(late.from != one && late.to != one);
    }

    #[test]
    fn retarget_legs_keeps_the_line_on_screen_at_its_opacity() {
        let start = Instant::now();
        let clock = Duration::from_millis(200);
        let fade = Fade::settled(show("one"), start).retarget(show("two"), start, clock);

        // 40 ms in: "one" is leaving at 60 %. The new fade is 40 ms into its first leg.
        let early_at = start + Duration::from_millis(40);
        let early = fade.retarget_legs(show("three"), early_at, clock);
        assert_eq!(early.from, show("one"));
        assert_eq!(early.to, show("three"));
        assert!((early.progress(early_at) - 0.2).abs() < 1e-3);

        // 160 ms in: "two" is arriving at 60 %. It leaves from 60 %: 20 % into the new fade.
        let late_at = start + Duration::from_millis(160);
        let late = fade.retarget_legs(show("three"), late_at, clock);
        assert_eq!(late.from, show("two"));
        assert!((late.progress(late_at) - 0.2).abs() < 1e-3);

        let settled = Fade::settled(show("one"), start);
        let fresh = settled.retarget_legs(show("two"), start, clock);
        assert_eq!(fresh.progress(start), 0.0);
        assert_eq!(fresh.from, show("one"));
    }
}
