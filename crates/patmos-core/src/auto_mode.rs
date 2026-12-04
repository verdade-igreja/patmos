//! Auto mode moves to the next slide when the current slide's timing has elapsed.
//!
//! The clock follows the slide on the output. [`AutoMode::tick`] returns [`Command::Next`] once
//! that long has passed. It does not move [`Playback`]; the caller applies the command and then
//! [`AutoMode::resync`], which starts the new slide's clock at that instant. A manual move does
//! the same resync, so the slide just shown gets its full duration. Until that resync, a later
//! tick still returns `Next`.
//!
//! A row reads [`Timing::duration`]: an instrumental step from `instrumentals`, a section slide
//! from its override or else `slides`. A detour reads [`Timing::detour_duration`], the section
//! slide only. Those methods clamp to 300 ms–120 s, and that clamped value is the clock.
//!
//! A slide with no timing does not advance. Tick returns `None` and auto mode stays running until
//! the operator moves. Black and the clear flags are ignored.
//!
//! Tick stops auto mode and returns `None` when [`Playback::can_next`] is false. That is the last
//! row, and the last slide of a detour whose return row does not exist. Earlier slides of that
//! detour still advance. The stop happens on the tick that sees the position, so the move onto
//! that slide leaves auto mode running until the next tick.

use std::time::{Duration, Instant};

use crate::{Command, Playback, Position, Timing};

/// Follows a song's timing from the slide currently shown.
///
/// [`Self::new`] is stopped. [`Self::toggle`] starts the clock at `now`, or stops it.
#[derive(Debug, Default)]
pub struct AutoMode {
    /// `true` after toggle starts it, until toggle again or [`Self::tick`] stops it.
    running: bool,
    /// When the slide on the output started. `None` while stopped.
    slide_started: Option<Instant>,
}

impl AutoMode {
    /// Stopped, with no slide clock. [`Self::toggle`] starts it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the clock at `now`, or stops it when it was running.
    pub fn toggle(&mut self, now: Instant) {
        if self.running {
            self.stop();
        } else {
            self.running = true;
            self.slide_started = Some(now);
        }
    }

    /// `true` from [`Self::toggle`] on until it is toggled off or [`Self::tick`] stops it.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Restarts the current slide's clock at `now`.
    ///
    /// The app calls this after every position change, manual or from a [`Command::Next`] this
    /// mode returned. While stopped, this does nothing.
    pub fn resync(&mut self, now: Instant) {
        if self.running {
            self.slide_started = Some(now);
        }
    }

    /// [`Command::Next`] when the current slide's duration has elapsed.
    ///
    /// `None` while this is stopped, while the slide has no timing, or while the duration has not
    /// elapsed. Stops itself and returns `None` when [`Playback::can_next`] is false: the last
    /// row, or a detour whose return row does not exist.
    ///
    /// Does not change `playback`. After applying the command, call [`Self::resync`].
    pub fn tick(&mut self, now: Instant, playback: &Playback, timing: &Timing) -> Option<Command> {
        if !self.running {
            return None;
        }
        if !playback.can_next() {
            self.stop();
            return None;
        }
        let started = self.slide_started?;
        let total = Duration::from_millis(u64::from(slide_ms(playback, timing)?));
        (now.saturating_duration_since(started) >= total).then_some(Command::Next)
    }

    /// Time left on the current slide.
    ///
    /// `None` when stopped or when the slide has no timing. Zero once the duration has elapsed,
    /// until [`Self::resync`]. A slide that the next tick will stop on still reports its time
    /// left until that tick.
    pub fn remaining(
        &self,
        now: Instant,
        playback: &Playback,
        timing: &Timing,
    ) -> Option<Duration> {
        if !self.running {
            return None;
        }
        let started = self.slide_started?;
        let total = Duration::from_millis(u64::from(slide_ms(playback, timing)?));
        Some(total.saturating_sub(now.saturating_duration_since(started)))
    }

    /// [`Command::Next`] when `interval` has elapsed.
    ///
    /// A deck uses this: every image lasts the same `interval`. `can_advance` is false on the
    /// last image of a deck that does not loop. `None` means the deck has no interval, so auto
    /// mode is unavailable and the clock stops. Does not move playback. After applying the step,
    /// call [`Self::resync`].
    pub fn tick_fixed(
        &mut self,
        now: Instant,
        interval: Option<Duration>,
        can_advance: bool,
    ) -> Option<Command> {
        if !self.running {
            return None;
        }
        if !can_advance || interval.is_none() {
            self.stop();
            return None;
        }
        let started = self.slide_started?;
        let total = interval?;
        (now.saturating_duration_since(started) >= total).then_some(Command::Next)
    }

    /// Time left on a deck image that lasts `interval`.
    ///
    /// `None` when stopped or when `interval` is `None`. Zero once the interval has elapsed,
    /// until [`Self::resync`].
    pub fn remaining_fixed(&self, now: Instant, interval: Option<Duration>) -> Option<Duration> {
        if !self.running {
            return None;
        }
        let started = self.slide_started?;
        let total = interval?;
        Some(total.saturating_sub(now.saturating_duration_since(started)))
    }

    fn stop(&mut self) {
        self.running = false;
        self.slide_started = None;
    }
}

/// Clamped duration of the slide on the output, or `None` when it has no timing.
fn slide_ms(playback: &Playback, timing: &Timing) -> Option<u32> {
    match playback.position() {
        Position::Row(index) => timing.duration(playback.rows().get(index)?),
        Position::Detour { section, slide, .. } => timing.detour_duration(section, slide),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::{Command, Playback, Position, Section, Song, Step, Timing};

    use super::AutoMode;

    fn at(origin: Instant, ms: u64) -> Instant {
        origin + Duration::from_millis(ms)
    }

    fn millis(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    fn play(sections: &[(&str, &[&str])], steps: &[Step]) -> Playback {
        let song = Song {
            title: "T".to_owned(),
            sections: sections
                .iter()
                .map(|(label, lines)| Section {
                    label: (*label).to_owned(),
                    name: String::new(),
                    lines: lines.iter().map(|line| (*line).to_owned()).collect(),
                })
                .collect(),
            arrangement: steps.to_vec(),
            ..Song::default()
        };
        Playback::new(&song, steps, 2).expect("rows")
    }

    fn timing_of(
        slides: &[((usize, usize), u32)],
        overrides: &[((usize, usize), u32)],
        instrumentals: &[(usize, u32)],
    ) -> Timing {
        Timing {
            slides: slides.iter().copied().collect(),
            overrides: overrides.iter().copied().collect(),
            instrumentals: instrumentals.iter().copied().collect(),
        }
    }

    fn started(origin: Instant) -> AutoMode {
        let mut auto = AutoMode::new();
        auto.toggle(origin);
        auto
    }

    /// What the app does with a tick that asked to move: apply it, then restart the clock.
    fn apply_tick(
        auto: &mut AutoMode,
        playback: &mut Playback,
        timing: &Timing,
        now: Instant,
    ) -> Option<Command> {
        let command = auto.tick(now, playback, timing);
        if let Some(command) = command {
            assert!(playback.apply(command));
            auto.resync(now);
        }
        command
    }

    #[test]
    fn advances_after_the_slide_duration() {
        // Row 0's override is 2_000; the section slide is 9_000. Row 1 is the slide's 4_000.
        let mut playback = play(
            &[("A", &["a1", "--", "a2"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        let timing = timing_of(
            &[((0, 0), 9_000), ((0, 1), 4_000), ((1, 0), 1_000)],
            &[((0, 0), 2_000)],
            &[],
        );
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(auto.tick(at(origin, 1_999), &playback, &timing), None);
        assert_eq!(playback.position(), Position::Row(0));
        assert!(auto.is_running());

        assert_eq!(
            auto.tick(at(origin, 2_000), &playback, &timing),
            Some(Command::Next)
        );
        // The clock stays until resync, so a second tick still says the slide is over.
        assert_eq!(
            auto.tick(at(origin, 2_000), &playback, &timing),
            Some(Command::Next)
        );
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 2_000)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(1));
        assert_eq!(auto.tick(at(origin, 2_000), &playback, &timing), None);

        assert_eq!(auto.tick(at(origin, 5_999), &playback, &timing), None);
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 6_000)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(2));
        assert!(auto.is_running());
    }

    #[test]
    fn resync_restarts_the_clock_after_a_manual_move() {
        let mut playback = play(
            &[("A", &["a"]), ("B", &["b"]), ("C", &["c"])],
            &[Step::Section(0), Step::Section(1), Step::Section(2)],
        );
        let timing = timing_of(
            &[((0, 0), 5_000), ((1, 0), 5_000), ((2, 0), 5_000)],
            &[],
            &[],
        );
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(auto.tick(at(origin, 4_000), &playback, &timing), None);
        assert!(playback.apply(Command::Next));
        auto.resync(at(origin, 4_000));
        assert_eq!(playback.position(), Position::Row(1));

        // 4_999 into the new slide. Without the resync the clock from 0 would already have fired.
        assert_eq!(auto.tick(at(origin, 8_999), &playback, &timing), None);
        assert!(auto.is_running());
        assert_eq!(
            auto.tick(at(origin, 9_000), &playback, &timing),
            Some(Command::Next)
        );
    }

    #[test]
    fn waits_without_timing_then_resumes_after_the_operator_moves() {
        // Slide a2 (section 0, slide 1) has no timing. a3 does, and B is after it so a3 is not last.
        let mut playback = play(
            &[("A", &["a1", "--", "a2", "--", "a3"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        let timing = timing_of(&[((0, 0), 1_000), ((0, 2), 800)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 1_000)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(1));

        assert_eq!(auto.tick(at(origin, 61_000), &playback, &timing), None);
        assert!(auto.is_running());
        assert_eq!(auto.remaining(at(origin, 61_000), &playback, &timing), None);

        assert!(playback.apply(Command::Next));
        auto.resync(at(origin, 61_000));
        assert_eq!(playback.position(), Position::Row(2));
        assert_eq!(auto.tick(at(origin, 61_799), &playback, &timing), None);
        assert_eq!(
            auto.tick(at(origin, 61_800), &playback, &timing),
            Some(Command::Next)
        );
        assert!(auto.is_running());
    }

    #[test]
    fn a_detour_uses_the_section_slide_duration() {
        let mut playback = play(
            &[("A", &["a1", "--", "a2"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 0,
            }
        );
        // The arrangement row's override is 8_000. The detour uses the section slide, 1_000.
        let timing = timing_of(
            &[((0, 0), 1_000), ((0, 1), 2_500), ((1, 0), 9_000)],
            &[((0, 0), 8_000)],
            &[],
        );
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(
            auto.remaining(origin, &playback, &timing),
            Some(millis(1_000))
        );
        assert_eq!(auto.tick(at(origin, 999), &playback, &timing), None);
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 1_000)),
            Some(Command::Next)
        );
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 0,
            }
        );
        // The row that was left has a successor, so the last detour slide still advances.
        assert_eq!(
            auto.remaining(at(origin, 1_000), &playback, &timing),
            Some(millis(2_500))
        );
        assert_eq!(auto.tick(at(origin, 3_499), &playback, &timing), None);
        assert!(auto.is_running());
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 3_500)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(1));
        assert!(auto.is_running());
    }

    #[test]
    fn a_detour_without_timing_waits() {
        let mut playback = play(
            &[("A", &["a"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        assert!(playback.apply(Command::GoToSection(0)));
        let timing = Timing::default();
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(auto.tick(at(origin, 60_000), &playback, &timing), None);
        assert!(auto.is_running());
        assert_eq!(auto.remaining(at(origin, 60_000), &playback, &timing), None);
        assert!(matches!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 0,
            }
        ));
    }

    #[test]
    fn stops_itself_on_the_last_row() {
        let mut playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        let timing = timing_of(&[((0, 0), 1_000), ((0, 1), 4_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 1_000)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(1));
        assert!(auto.is_running());
        assert_eq!(
            auto.remaining(at(origin, 1_000), &playback, &timing),
            Some(millis(4_000))
        );

        assert_eq!(auto.tick(at(origin, 1_000), &playback, &timing), None);
        assert!(!auto.is_running());
        assert_eq!(playback.position(), Position::Row(1));
        assert_eq!(auto.remaining(at(origin, 1_000), &playback, &timing), None);
        assert_eq!(auto.tick(at(origin, 50_000), &playback, &timing), None);
        assert!(!auto.is_running());

        // Already there when it is turned on: the first tick stops, without playing the duration.
        let mut playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        assert!(playback.apply(Command::GoTo(1)));
        let mut auto = started(origin);
        assert!(auto.is_running());
        assert_eq!(auto.tick(origin, &playback, &timing), None);
        assert!(!auto.is_running());
        assert_eq!(playback.position(), Position::Row(1));
    }

    #[test]
    fn stops_itself_when_a_detour_cannot_return() {
        let mut playback = play(
            &[("A", &["a1", "--", "a2"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        assert!(playback.apply(Command::GoTo(2)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 2,
            }
        );
        let timing = timing_of(&[((0, 0), 1_000), ((0, 1), 5_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        // The earlier detour slide still advances. The last one cannot return, so it stops.
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 1_000)),
            Some(Command::Next)
        );
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 2,
            }
        );
        assert!(auto.is_running());
        assert_eq!(auto.tick(at(origin, 1_000), &playback, &timing), None);
        assert!(!auto.is_running());
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 2,
            }
        );
        assert_eq!(auto.tick(at(origin, 6_000), &playback, &timing), None);

        // One slide, and the row it left is the last row: the first tick stops.
        let mut playback = play(
            &[("A", &["a"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1)],
        );
        assert!(playback.apply(Command::GoTo(1)));
        assert!(playback.apply(Command::GoToSection(0)));
        let timing = timing_of(&[((0, 0), 5_000)], &[], &[]);
        let mut auto = started(origin);
        assert_eq!(auto.tick(origin, &playback, &timing), None);
        assert!(!auto.is_running());
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 1,
            }
        );
        assert_eq!(auto.tick(at(origin, 5_000), &playback, &timing), None);
    }

    #[test]
    fn toggle_off_stops_and_toggle_on_restarts_the_clock() {
        let playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        let timing = timing_of(&[((0, 0), 1_000), ((0, 1), 1_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = AutoMode::new();

        assert!(!auto.is_running());
        assert_eq!(auto.tick(origin, &playback, &timing), None);
        assert_eq!(auto.remaining(origin, &playback, &timing), None);
        auto.resync(origin);
        assert!(!auto.is_running());

        auto.toggle(origin);
        assert!(auto.is_running());
        assert_eq!(auto.tick(at(origin, 400), &playback, &timing), None);

        auto.toggle(at(origin, 400));
        assert!(!auto.is_running());
        assert_eq!(auto.tick(at(origin, 5_000), &playback, &timing), None);
        assert_eq!(auto.remaining(at(origin, 5_000), &playback, &timing), None);
        auto.resync(at(origin, 5_000));
        assert!(!auto.is_running());
        assert_eq!(playback.position(), Position::Row(0));

        auto.toggle(at(origin, 5_000));
        assert_eq!(auto.tick(at(origin, 5_999), &playback, &timing), None);
        assert!(auto.is_running());
        assert_eq!(
            auto.tick(at(origin, 6_000), &playback, &timing),
            Some(Command::Next)
        );
    }

    #[test]
    fn remaining_counts_down_the_current_slide() {
        let playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        let timing = timing_of(&[((0, 0), 1_000), ((0, 1), 1_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(
            auto.remaining(origin, &playback, &timing),
            Some(millis(1_000))
        );
        assert_eq!(
            auto.remaining(at(origin, 250), &playback, &timing),
            Some(millis(750))
        );
        assert_eq!(
            auto.remaining(at(origin, 1_000), &playback, &timing),
            Some(millis(0))
        );
        assert_eq!(
            auto.remaining(at(origin, 1_500), &playback, &timing),
            Some(millis(0))
        );
        assert!(auto.is_running());
        assert_eq!(
            auto.tick(at(origin, 1_500), &playback, &timing),
            Some(Command::Next)
        );

        auto.toggle(at(origin, 1_500));
        assert_eq!(auto.remaining(at(origin, 1_500), &playback, &timing), None);

        let playback = play(&[("A", &["a"])], &[Step::Section(0)]);
        let auto = started(origin);
        assert_eq!(auto.remaining(origin, &playback, &Timing::default()), None);
        assert!(auto.is_running());
    }

    #[test]
    fn clear_flags_do_not_stop_it() {
        let mut playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        assert!(playback.apply(Command::ToggleBlack));
        assert!(playback.apply(Command::ToggleClearText));
        assert!(playback.apply(Command::ToggleClearBackground));
        let timing = timing_of(&[((0, 0), 1_000), ((0, 1), 1_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(auto.tick(at(origin, 999), &playback, &timing), None);
        assert_eq!(
            apply_tick(&mut auto, &mut playback, &timing, at(origin, 1_000)),
            Some(Command::Next)
        );
        assert_eq!(playback.position(), Position::Row(1));
        assert!(playback.clear().black);
        assert!(playback.clear().text);
        assert!(playback.clear().background);
        assert!(auto.is_running());
    }

    #[test]
    fn an_instrumental_step_advances_after_its_timing() {
        let playback = play(&[("A", &["a"])], &[Step::Instrumental, Step::Section(0)]);
        // 9_000 is the section slide. The instrumental row must use its own 1_500.
        let timing = timing_of(&[((0, 0), 9_000)], &[], &[(0, 1_500)]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(playback.position(), Position::Row(0));
        assert_eq!(auto.tick(at(origin, 1_499), &playback, &timing), None);
        assert_eq!(
            auto.remaining(at(origin, 1_499), &playback, &timing),
            Some(millis(1))
        );
        assert_eq!(
            auto.tick(at(origin, 1_500), &playback, &timing),
            Some(Command::Next)
        );
    }

    #[test]
    fn a_stored_duration_below_300_ms_counts_as_300() {
        let playback = play(&[("A", &["a1", "--", "a2"])], &[Step::Section(0)]);
        let timing = timing_of(&[((0, 0), 50), ((0, 1), 1_000)], &[], &[]);
        let origin = Instant::now();
        let mut auto = started(origin);

        assert_eq!(
            auto.remaining(origin, &playback, &timing),
            Some(millis(300))
        );
        assert_eq!(auto.tick(at(origin, 299), &playback, &timing), None);
        assert_eq!(
            auto.tick(at(origin, 300), &playback, &timing),
            Some(Command::Next)
        );
    }
}
