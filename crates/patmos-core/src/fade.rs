//! Crossfade between two output states, including the interruption rule.

use std::time::{Duration, Instant};

use crate::OutputState;

#[derive(Clone, Debug)]
pub struct Fade {
    pub from: OutputState,
    pub to: OutputState,
    pub start: Instant,
}

impl Fade {
    pub const DURATION: Duration = Duration::from_millis(300);

    /// A finished fade showing `state` (`from` == `to`).
    pub fn settled(state: OutputState, now: Instant) -> Self {
        Self {
            from: state.clone(),
            to: state,
            start: now,
        }
    }

    /// 0.0 at `start`, 1.0 from `start + DURATION` on.
    pub fn progress(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed >= Self::DURATION {
            return 1.0;
        }
        let duration_ns = Self::DURATION.as_nanos() as f64;
        let elapsed_ns = elapsed.as_nanos() as f64;
        (elapsed_ns / duration_ns) as f32
    }

    pub fn is_running(&self, now: Instant) -> bool {
        self.progress(now) < 1.0
    }

    /// A new fade to `to` starting at `now`.
    ///
    /// `from` is this fade's `to` when the fade is at least half done, otherwise this fade's `from`.
    pub fn retarget(&self, to: OutputState, now: Instant) -> Self {
        let from = if self.progress(now) >= 0.5 {
            self.to.clone()
        } else {
            self.from.clone()
        };
        Self {
            from,
            to,
            start: now,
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
        };

        let early = fade.retarget(next.clone(), start + Duration::from_millis(149));
        assert_eq!(early.from, from);
        assert_eq!(early.to, next);
        assert_eq!(early.start, start + Duration::from_millis(149));
        assert_eq!(early.progress(early.start), 0.0);

        let half = fade.retarget(next.clone(), start + Fade::DURATION / 2);
        assert_eq!(half.from, to);
        assert_eq!(half.to, next);
        assert_eq!(half.start, start + Fade::DURATION / 2);

        let late = fade.retarget(OutputState::Black, start + Duration::from_millis(300));
        assert_eq!(late.from, to);
        assert_eq!(late.to, OutputState::Black);
    }
}
