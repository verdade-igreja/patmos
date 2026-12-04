//! A recording session: key presses with timestamps become a song's [`Timing`].
//!
//! The person starts the song in some other player and presses a key at each slide change.
//! Patmos does not listen to the audio. [`Recording::new`] holds the arrangement rows and the
//! timing already stored. Nothing is captured until [`RecordingEvent::Start`].
//!
//! [`RecordingEvent::Mark`] ends the current row. The press is `now − row start`, clamped to
//! 300 ms–120 s, and that clamped value is what gets stored. Where it is stored depends on the
//! [`RecordingMode`]:
//!
//! - [`RecordingMode::MissingOnly`] writes the row's key only when the row has no timing yet: an
//!   instrumental goes to `instrumentals[step]`, a section slide to `slides[(section, slide)]`.
//!   A row that already has a timing is auto-skipped.
//! - [`RecordingMode::All`] (re-record everything) overwrites `slides[(section, slide)]` on the
//!   first row of that slide. A later row of the same slide writes `overrides[(step, slide)]`
//!   when its press differs from that slide duration by more than 15%, and otherwise leaves the
//!   slide duration in force. An instrumental row always writes `instrumentals[step]`.
//! - [`RecordingMode::Occurrence`] re-records one arrangement step into `overrides[(step, slide)]`,
//!   or `instrumentals[step]` when the step is instrumental, and finishes at the end of that step.
//!
//! An auto-skipped row is current, with [`Recording::next_deadline`] at `row start + duration`.
//! [`RecordingEvent::Tick`] at or after that deadline moves to the next row, which starts at the
//! deadline, so a late tick does not shift the schedule. One tick moves one row; a deadline that
//! is still in the past wants another tick. A mark during an auto-skipped row is ignored.
//!
//! [`RecordingEvent::Undo`] reopens the previous row, puts back the timing that row replaced, and
//! restarts it at `now`. Undo after [`RecordingEvent::Stop`] does nothing. Undo after the last
//! row reopens that row. Events that do not apply to the current phase are ignored.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crate::{Row, Timing};

/// Shortest press stored, in milliseconds. Matches the timing model.
const MIN_MS: u32 = 300;
/// Longest press stored, in milliseconds (120 s). Matches the timing model.
const MAX_MS: u32 = 120_000;

/// Which rows a recording session writes, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingMode {
    /// Capture rows that have no timing yet. Rows that already have one are auto-skipped.
    MissingOnly,
    /// Re-record every row. The first take of a slide overwrites it; a repeat that differs by
    /// more than 15% becomes an override.
    All,
    /// Re-record the arrangement step `step` ("Regravar esta ocorrência") and then finish.
    Occurrence {
        /// Index into the arrangement.
        step: usize,
    },
}

/// One key press during a recording session, stamped when the input is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingEvent {
    /// Begin at the first row of the mode. The person presses this as the song starts.
    Start(Instant),
    /// End the current row. Ignored while that row is auto-skipped.
    Mark(Instant),
    /// Advance an auto-skipped row whose deadline has arrived.
    Tick(Instant),
    /// Reopen the previous row and restart it at this instant.
    Undo(Instant),
    /// End the session. Rows that were not marked keep whatever timing they already had.
    Stop(Instant),
}

/// The timing captured so far for one pass through the rows.
#[derive(Debug)]
pub struct Recording {
    rows: Vec<Row>,
    mode: RecordingMode,
    timing: Timing,
    phase: Phase,
    /// Rows already left, newest last, so undo can restore them.
    committed: Vec<Committed>,
}

#[derive(Debug)]
enum Phase {
    /// Waiting for [`RecordingEvent::Start`].
    Ready,
    /// `row` is the one being timed. `deadline` is set only while it is auto-skipped.
    Timing {
        row: usize,
        started: Instant,
        deadline: Option<Instant>,
    },
    /// Nothing left to time. `stopped` means [`RecordingEvent::Stop`] ended it, so undo is closed.
    Finished { stopped: bool },
}

#[derive(Debug)]
struct Committed {
    row: usize,
    changes: Vec<Change>,
}

#[derive(Clone, Copy, Debug)]
enum Slot {
    Slide(usize, usize),
    Override(usize, usize),
    Instrumental(usize),
}

#[derive(Debug)]
struct Change {
    slot: Slot,
    previous: Option<u32>,
}

impl Recording {
    /// A session that has not started. `existing` is kept and added to as rows are marked.
    pub fn new(rows: Vec<Row>, existing: Timing, mode: RecordingMode) -> Recording {
        Self {
            rows,
            mode,
            timing: existing,
            phase: Phase::Ready,
            committed: Vec::new(),
        }
    }

    /// When the current auto-skipped row ends. The UI sends [`RecordingEvent::Tick`] at or after
    /// it. `None` while waiting for a mark, before the start, or once finished.
    pub fn next_deadline(&self) -> Option<Instant> {
        match self.phase {
            Phase::Timing { deadline, .. } => deadline,
            Phase::Ready | Phase::Finished { .. } => None,
        }
    }

    /// Apply one key press. Events that do not apply to this phase are ignored.
    pub fn apply(&mut self, event: RecordingEvent) {
        match event {
            RecordingEvent::Start(now) => self.start(now),
            RecordingEvent::Mark(now) => self.mark(now),
            RecordingEvent::Tick(now) => self.tick(now),
            RecordingEvent::Undo(now) => self.undo(now),
            RecordingEvent::Stop(_) => self.stop(),
        }
    }

    /// The row being timed, including one that is auto-skipped. `None` before the start and
    /// after the session has finished.
    pub fn current(&self) -> Option<usize> {
        match self.phase {
            Phase::Timing { row, .. } => Some(row),
            Phase::Ready | Phase::Finished { .. } => None,
        }
    }

    /// Timing that was already stored, plus what this session has recorded so far.
    pub fn timing(&self) -> &Timing {
        &self.timing
    }

    /// `true` after [`RecordingEvent::Stop`], or after the last row of the mode has been passed.
    pub fn finished(&self) -> bool {
        matches!(self.phase, Phase::Finished { .. })
    }

    fn start(&mut self, now: Instant) {
        if !matches!(self.phase, Phase::Ready) {
            return;
        }
        match self.opening_row() {
            Some(row) => self.begin(row, now),
            None => self.phase = Phase::Finished { stopped: false },
        }
    }

    fn opening_row(&self) -> Option<usize> {
        match self.mode {
            RecordingMode::Occurrence { step } => self.rows.iter().position(|row| row.step == step),
            RecordingMode::MissingOnly | RecordingMode::All => (!self.rows.is_empty()).then_some(0),
        }
    }

    fn mark(&mut self, now: Instant) {
        let (row, started, deadline) = match self.phase {
            Phase::Timing {
                row,
                started,
                deadline,
            } => (row, started, deadline),
            Phase::Ready | Phase::Finished { .. } => return,
        };
        if deadline.is_some() {
            return;
        }
        let ms = clamp_ms(elapsed_ms(started, now));
        let mut changes = Vec::new();
        self.store(row, ms, &mut changes);
        self.complete(row, changes, now);
    }

    fn tick(&mut self, now: Instant) {
        let (row, deadline) = match self.phase {
            Phase::Timing {
                row,
                deadline: Some(deadline),
                ..
            } => (row, deadline),
            Phase::Timing { .. } | Phase::Ready | Phase::Finished { .. } => return,
        };
        if now < deadline {
            return;
        }
        self.complete(row, Vec::new(), deadline);
    }

    fn undo(&mut self, now: Instant) {
        if matches!(self.phase, Phase::Finished { stopped: true }) {
            return;
        }
        let Some(committed) = self.committed.pop() else {
            return;
        };
        for change in committed.changes.into_iter().rev() {
            change.revert(&mut self.timing);
        }
        self.begin(committed.row, now);
    }

    fn stop(&mut self) {
        self.phase = Phase::Finished { stopped: true };
    }

    fn begin(&mut self, row: usize, started: Instant) {
        debug_assert!(row < self.rows.len());
        let deadline = self.deadline_for(row, started);
        self.phase = Phase::Timing {
            row,
            started,
            deadline,
        };
    }

    /// Auto-skip only in [`RecordingMode::MissingOnly`], and only when the row already has a
    /// duration. The deadline is anchored to `started`, which is a mark time or a previous
    /// deadline, not the instant the tick happened to be delivered.
    fn deadline_for(&self, row: usize, started: Instant) -> Option<Instant> {
        if !matches!(self.mode, RecordingMode::MissingOnly) {
            return None;
        }
        let ms = self.timing.duration(&self.rows[row])?;
        Some(started + Duration::from_millis(u64::from(ms)))
    }

    fn complete(&mut self, row: usize, changes: Vec<Change>, next_start: Instant) {
        self.committed.push(Committed { row, changes });
        let next = row + 1;
        if self.ends_at(next) {
            self.phase = Phase::Finished { stopped: false };
        } else {
            self.begin(next, next_start);
        }
    }

    fn ends_at(&self, index: usize) -> bool {
        if index >= self.rows.len() {
            return true;
        }
        match self.mode {
            RecordingMode::Occurrence { step } => self.rows[index].step != step,
            RecordingMode::MissingOnly | RecordingMode::All => false,
        }
    }

    fn store(&mut self, index: usize, ms: u32, changes: &mut Vec<Change>) {
        match self.mode {
            RecordingMode::MissingOnly => self.store_missing(index, ms, changes),
            RecordingMode::All => self.store_all(index, ms, changes),
            RecordingMode::Occurrence { .. } => self.store_occurrence(index, ms, changes),
        }
    }

    fn store_missing(&mut self, index: usize, ms: u32, changes: &mut Vec<Change>) {
        if self.timing.duration(&self.rows[index]).is_some() {
            return;
        }
        let step = self.rows[index].step;
        let slide = self.rows[index].slide;
        match self.rows[index].section {
            None => self.assign(Slot::Instrumental(step), Some(ms), changes),
            Some(section) => self.assign(Slot::Slide(section, slide), Some(ms), changes),
        }
    }

    fn store_all(&mut self, index: usize, ms: u32, changes: &mut Vec<Change>) {
        let step = self.rows[index].step;
        let slide = self.rows[index].slide;
        let Some(section) = self.rows[index].section else {
            self.assign(Slot::Instrumental(step), Some(ms), changes);
            return;
        };
        if self.later_repeat(index) {
            self.store_repeat(section, step, slide, ms, changes);
            return;
        }
        // The first take is the slide duration. Drop an override on this same step so
        // `Timing::duration` reports the take just recorded.
        self.assign(Slot::Slide(section, slide), Some(ms), changes);
        self.assign(Slot::Override(step, slide), None, changes);
    }

    fn store_repeat(
        &mut self,
        section: usize,
        step: usize,
        slide: usize,
        ms: u32,
        changes: &mut Vec<Change>,
    ) {
        let Some(stored) = self.timing.slides.get(&(section, slide)).copied() else {
            self.assign(Slot::Slide(section, slide), Some(ms), changes);
            self.assign(Slot::Override(step, slide), None, changes);
            return;
        };
        if differs_by_more_than_15_percent(clamp_ms(stored), ms) {
            self.assign(Slot::Override(step, slide), Some(ms), changes);
        } else {
            // Close enough: this occurrence uses the slide duration.
            self.assign(Slot::Override(step, slide), None, changes);
        }
    }

    fn store_occurrence(&mut self, index: usize, ms: u32, changes: &mut Vec<Change>) {
        let step = self.rows[index].step;
        let slide = self.rows[index].slide;
        match self.rows[index].section {
            None => self.assign(Slot::Instrumental(step), Some(ms), changes),
            Some(_) => self.assign(Slot::Override(step, slide), Some(ms), changes),
        }
    }

    /// `true` when an earlier row already has this section slide. Instrumental steps never repeat
    /// a key: each one is its own arrangement step.
    fn later_repeat(&self, index: usize) -> bool {
        let Some(section) = self.rows[index].section else {
            return false;
        };
        let slide = self.rows[index].slide;
        self.rows[..index]
            .iter()
            .any(|earlier| earlier.section == Some(section) && earlier.slide == slide)
    }

    fn assign(&mut self, slot: Slot, value: Option<u32>, changes: &mut Vec<Change>) {
        let previous = slot.replace(&mut self.timing, value);
        if previous != value {
            changes.push(Change { slot, previous });
        }
    }
}

impl Slot {
    fn replace(self, timing: &mut Timing, value: Option<u32>) -> Option<u32> {
        match self {
            Slot::Slide(section, slide) => map_replace(&mut timing.slides, (section, slide), value),
            Slot::Override(step, slide) => map_replace(&mut timing.overrides, (step, slide), value),
            Slot::Instrumental(step) => map_replace(&mut timing.instrumentals, step, value),
        }
    }
}

impl Change {
    fn revert(self, timing: &mut Timing) {
        self.slot.replace(timing, self.previous);
    }
}

fn map_replace<K: Ord>(map: &mut BTreeMap<K, u32>, key: K, value: Option<u32>) -> Option<u32> {
    match value {
        Some(ms) => map.insert(key, ms),
        None => map.remove(&key),
    }
}

fn elapsed_ms(started: Instant, now: Instant) -> u32 {
    let millis = now.saturating_duration_since(started).as_millis();
    u32::try_from(millis).unwrap_or(u32::MAX)
}

fn clamp_ms(ms: u32) -> u32 {
    ms.clamp(MIN_MS, MAX_MS)
}

/// More than 15% either way. Exactly 15% stays on the slide duration. `base` and `next` are
/// already clamped, so two presses that both land on 300 ms do not become an override.
fn differs_by_more_than_15_percent(base: u32, next: u32) -> bool {
    let base = i64::from(base);
    let next = i64::from(next);
    (next - base).abs() * 100 > base * 15
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::{Section, Song, Step, Timing, rows};

    use super::{Recording, RecordingEvent, RecordingMode};

    fn at(origin: Instant, ms: u64) -> Instant {
        origin + Duration::from_millis(ms)
    }

    fn arranged(sections: &[(&str, &[&str])], steps: &[Step]) -> Vec<crate::Row> {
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
        rows(&song, &song.arrangement, 1)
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

    #[test]
    fn fresh_song_marks_produce_durations() {
        let rows = arranged(
            &[("V", &["v"]), ("C", &["c"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1), Step::Section(2)],
        );
        let origin = Instant::now();
        let mut recording =
            Recording::new(rows.clone(), Timing::default(), RecordingMode::MissingOnly);
        assert_eq!(recording.current(), None);
        assert!(!recording.finished());
        assert_eq!(recording.next_deadline(), None);

        recording.apply(RecordingEvent::Mark(origin));
        recording.apply(RecordingEvent::Tick(origin));
        assert_eq!(recording.current(), None);

        recording.apply(RecordingEvent::Start(origin));
        assert_eq!(recording.current(), Some(0));
        assert_eq!(recording.next_deadline(), None);

        recording.apply(RecordingEvent::Tick(at(origin, 400)));
        recording.apply(RecordingEvent::Start(at(origin, 400)));
        assert_eq!(recording.current(), Some(0));
        assert!(recording.timing().slides.is_empty());

        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 2_500)));
        recording.apply(RecordingEvent::Mark(at(origin, 3_300)));

        assert!(recording.finished());
        assert_eq!(recording.current(), None);
        assert_eq!(recording.next_deadline(), None);
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000), ((1, 0), 1_500), ((2, 0), 800)], &[], &[])
        );
        assert_eq!(recording.timing().duration(&rows[0]), Some(1_000));
        assert_eq!(recording.timing().duration(&rows[1]), Some(1_500));
        assert_eq!(recording.timing().duration(&rows[2]), Some(800));
        assert!(recording.timing().missing(&rows).is_empty());

        recording.apply(RecordingEvent::Mark(at(origin, 9_000)));
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000), ((1, 0), 1_500), ((2, 0), 800)], &[], &[])
        );
    }

    #[test]
    fn repeated_chorus_auto_skips_using_the_first_timing() {
        // Chorus, chorus again, then a bridge that still needs a mark. The late tick must start
        // the bridge from the deadline, so the bridge's stored duration shows the anchor.
        let rows = arranged(
            &[("C", &["c1", "c2"]), ("B", &["bridge"])],
            &[Step::Section(0), Step::Section(0), Step::Section(1)],
        );
        let origin = Instant::now();
        let mut recording =
            Recording::new(rows.clone(), Timing::default(), RecordingMode::MissingOnly);

        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 2_500)));

        assert_eq!(recording.current(), Some(2));
        assert_eq!(recording.next_deadline(), Some(at(origin, 3_500)));
        assert_eq!(recording.timing().duration(&rows[2]), Some(1_000));

        recording.apply(RecordingEvent::Mark(at(origin, 3_000)));
        recording.apply(RecordingEvent::Tick(at(origin, 3_400)));
        assert_eq!(recording.current(), Some(2));
        assert!(recording.timing().overrides.is_empty());

        recording.apply(RecordingEvent::Tick(at(origin, 3_600)));
        assert_eq!(recording.current(), Some(3));
        assert_eq!(recording.next_deadline(), Some(at(origin, 5_000)));
        assert_eq!(recording.timing().duration(&rows[3]), Some(1_500));

        recording.apply(RecordingEvent::Tick(at(origin, 5_000)));
        assert_eq!(recording.current(), Some(4));
        assert_eq!(recording.next_deadline(), None);

        recording.apply(RecordingEvent::Mark(at(origin, 6_200)));
        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(
                &[((0, 0), 1_000), ((0, 1), 1_500), ((1, 0), 1_200)],
                &[],
                &[],
            )
        );
    }

    #[test]
    fn missing_only_counts_down_rows_that_already_have_timing() {
        let rows = arranged(&[("C", &["c"])], &[Step::Section(0), Step::Section(0)]);
        let existing = timing_of(&[((0, 0), 1_000)], &[((1, 0), 2_500)], &[]);
        let origin = Instant::now();
        let mut recording = Recording::new(rows.clone(), existing, RecordingMode::MissingOnly);

        recording.apply(RecordingEvent::Start(origin));
        assert_eq!(recording.current(), Some(0));
        assert_eq!(recording.next_deadline(), Some(at(origin, 1_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 500)));
        assert_eq!(recording.current(), Some(0));

        recording.apply(RecordingEvent::Tick(at(origin, 1_000)));
        assert_eq!(recording.current(), Some(1));
        assert_eq!(recording.next_deadline(), Some(at(origin, 3_500)));
        assert_eq!(recording.timing().duration(&rows[1]), Some(2_500));

        recording.apply(RecordingEvent::Tick(at(origin, 3_500)));
        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000)], &[((1, 0), 2_500)], &[])
        );
    }

    #[test]
    fn rerecord_all_writes_overrides_for_repeats() {
        let rows = arranged(
            &[("C", &["c1", "c2"])],
            &[Step::Section(0), Step::Section(0)],
        );
        let origin = Instant::now();
        let mut recording = Recording::new(rows.clone(), Timing::default(), RecordingMode::All);

        recording.apply(RecordingEvent::Start(origin));
        assert_eq!(recording.next_deadline(), None);
        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 1_800)));
        recording.apply(RecordingEvent::Mark(at(origin, 3_800)));
        recording.apply(RecordingEvent::Mark(at(origin, 4_600)));

        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000), ((0, 1), 800)], &[((1, 0), 2_000)], &[])
        );
        assert_eq!(recording.timing().duration(&rows[0]), Some(1_000));
        assert_eq!(recording.timing().duration(&rows[2]), Some(2_000));
        assert_eq!(recording.timing().duration(&rows[3]), Some(800));
    }

    #[test]
    fn rerecord_all_keeps_the_slide_when_the_repeat_is_within_15_percent() {
        // 1150 and 850 are exactly 15% off 1000, so they stay on the slide. 1151 and 849 do not.
        let rows = arranged(
            &[("C", &["c"])],
            &[
                Step::Section(0),
                Step::Section(0),
                Step::Section(0),
                Step::Section(0),
                Step::Section(0),
            ],
        );
        let origin = Instant::now();
        let mut recording = Recording::new(rows.clone(), Timing::default(), RecordingMode::All);
        recording.apply(RecordingEvent::Start(origin));
        for mark_at in [1_000, 2_150, 3_000, 4_151, 5_000] {
            recording.apply(RecordingEvent::Mark(at(origin, mark_at)));
        }

        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000)], &[((3, 0), 1_151), ((4, 0), 849)], &[])
        );
        assert_eq!(recording.timing().duration(&rows[1]), Some(1_000));
        assert_eq!(recording.timing().duration(&rows[2]), Some(1_000));
        assert_eq!(recording.timing().duration(&rows[3]), Some(1_151));
        assert_eq!(recording.timing().duration(&rows[4]), Some(849));
    }

    #[test]
    fn rerecord_all_replaces_a_take_that_an_old_override_was_hiding() {
        let rows = arranged(&[("C", &["c"])], &[Step::Section(0), Step::Section(0)]);
        let existing = timing_of(&[((0, 0), 5_000)], &[((0, 0), 9_000), ((1, 0), 9_000)], &[]);
        let origin = Instant::now();
        let mut recording = Recording::new(rows.clone(), existing, RecordingMode::All);

        recording.apply(RecordingEvent::Start(origin));
        assert_eq!(recording.next_deadline(), None);
        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        assert_eq!(recording.timing().duration(&rows[0]), Some(1_000));

        // 1100 is 10% off the new slide duration, so the old override on that step goes away.
        recording.apply(RecordingEvent::Mark(at(origin, 2_100)));
        assert!(recording.finished());
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 1_000)], &[], &[]));
        assert_eq!(recording.timing().duration(&rows[1]), Some(1_000));
    }

    #[test]
    fn occurrence_records_only_that_step() {
        let rows = arranged(
            &[("V", &["v1", "v2"]), ("C", &["c1", "c2"])],
            &[Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        let existing = timing_of(&[((1, 0), 4_000), ((1, 1), 4_000)], &[], &[]);
        let origin = Instant::now();
        let mut recording = Recording::new(
            rows.clone(),
            existing,
            RecordingMode::Occurrence { step: 1 },
        );

        recording.apply(RecordingEvent::Start(origin));
        assert_eq!(recording.current(), Some(2));
        assert_eq!(recording.next_deadline(), None);

        recording.apply(RecordingEvent::Mark(at(origin, 800)));
        assert_eq!(recording.current(), Some(3));
        recording.apply(RecordingEvent::Mark(at(origin, 3_000)));

        assert!(recording.finished());
        assert_eq!(recording.current(), None);
        assert_eq!(
            recording.timing(),
            &timing_of(
                &[((1, 0), 4_000), ((1, 1), 4_000)],
                &[((1, 0), 800), ((1, 1), 2_200)],
                &[],
            )
        );
        assert_eq!(recording.timing().duration(&rows[2]), Some(800));
        assert_eq!(recording.timing().duration(&rows[3]), Some(2_200));
        assert_eq!(recording.timing().duration(&rows[0]), None);
        assert_eq!(recording.timing().missing(&rows), vec![0, 1, 4, 5]);
    }

    #[test]
    fn undo_reopens_the_previous_row_and_removes_what_it_stored() {
        let rows = arranged(
            &[("V", &["v"]), ("C", &["c"])],
            &[Step::Section(0), Step::Section(1)],
        );
        let origin = Instant::now();
        let mut recording = Recording::new(rows, Timing::default(), RecordingMode::MissingOnly);

        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Undo(at(origin, 100)));
        assert_eq!(recording.current(), Some(0));
        assert!(recording.timing().slides.is_empty());

        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 2_500)));
        assert_eq!(recording.current(), None);
        assert!(recording.finished());

        recording.apply(RecordingEvent::Undo(at(origin, 3_000)));
        assert!(!recording.finished());
        assert_eq!(recording.current(), Some(1));
        assert_eq!(recording.next_deadline(), None);
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 1_000)], &[], &[]));

        recording.apply(RecordingEvent::Mark(at(origin, 3_400)));
        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 1_000), ((1, 0), 400)], &[], &[])
        );
    }

    #[test]
    fn undo_restores_timing_a_take_had_replaced() {
        let rows = arranged(&[("C", &["c"])], &[Step::Section(0)]);
        let existing = timing_of(&[((0, 0), 5_000)], &[((0, 0), 9_000)], &[]);
        let origin = Instant::now();
        let mut recording = Recording::new(rows, existing.clone(), RecordingMode::All);

        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 1_000)], &[], &[]));
        assert!(recording.finished());

        recording.apply(RecordingEvent::Undo(at(origin, 1_500)));
        assert!(!recording.finished());
        assert_eq!(recording.current(), Some(0));
        assert_eq!(recording.timing(), &existing);
    }

    #[test]
    fn undo_of_an_auto_skipped_row_counts_it_down_again() {
        let rows = arranged(&[("C", &["c"])], &[Step::Section(0), Step::Section(0)]);
        let existing = timing_of(&[((0, 0), 1_000)], &[], &[]);
        let origin = Instant::now();
        let mut recording = Recording::new(rows, existing, RecordingMode::MissingOnly);

        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Tick(at(origin, 1_000)));
        assert_eq!(recording.current(), Some(1));

        recording.apply(RecordingEvent::Undo(at(origin, 1_500)));
        assert_eq!(recording.current(), Some(0));
        assert_eq!(recording.next_deadline(), Some(at(origin, 2_500)));
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 1_000)], &[], &[]));
    }

    #[test]
    fn stop_early_leaves_missing_rows() {
        let rows = arranged(
            &[("V", &["v"]), ("C", &["c"]), ("B", &["b"])],
            &[Step::Section(0), Step::Section(1), Step::Section(2)],
        );
        let origin = Instant::now();
        let mut recording =
            Recording::new(rows.clone(), Timing::default(), RecordingMode::MissingOnly);

        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Mark(at(origin, 1_000)));
        assert_eq!(recording.current(), Some(1));
        recording.apply(RecordingEvent::Stop(at(origin, 1_200)));

        assert!(recording.finished());
        assert_eq!(recording.current(), None);
        assert_eq!(recording.next_deadline(), None);
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 1_000)], &[], &[]));
        assert_eq!(recording.timing().missing(&rows), vec![1, 2]);

        let saved = recording.timing().clone();
        recording.apply(RecordingEvent::Mark(at(origin, 2_000)));
        recording.apply(RecordingEvent::Tick(at(origin, 2_000)));
        recording.apply(RecordingEvent::Start(at(origin, 2_000)));
        recording.apply(RecordingEvent::Undo(at(origin, 2_000)));
        assert_eq!(recording.timing(), &saved);
        assert!(recording.finished());

        let mut untouched =
            Recording::new(rows.clone(), Timing::default(), RecordingMode::MissingOnly);
        untouched.apply(RecordingEvent::Stop(origin));
        assert!(untouched.finished());
        assert_eq!(untouched.timing().missing(&rows), vec![0, 1, 2]);
    }

    #[test]
    fn instrumental_steps_are_stored_on_their_step() {
        let rows = arranged(
            &[("V", &["verse"])],
            &[Step::Section(0), Step::Instrumental, Step::Section(0)],
        );
        let origin = Instant::now();
        let mut recording =
            Recording::new(rows.clone(), Timing::default(), RecordingMode::MissingOnly);
        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Mark(at(origin, 2_000)));
        recording.apply(RecordingEvent::Mark(at(origin, 6_500)));
        assert_eq!(recording.current(), Some(2));
        assert_eq!(recording.next_deadline(), Some(at(origin, 8_500)));
        assert_eq!(recording.timing().duration(&rows[1]), Some(4_500));

        recording.apply(RecordingEvent::Tick(at(origin, 8_500)));
        assert!(recording.finished());
        assert_eq!(
            recording.timing(),
            &timing_of(&[((0, 0), 2_000)], &[], &[(1, 4_500)])
        );

        let again = arranged(&[("V", &["verse"])], &[Step::Instrumental]);
        let mut rerecord = Recording::new(
            again.clone(),
            timing_of(&[], &[], &[(0, 1_111)]),
            RecordingMode::All,
        );
        rerecord.apply(RecordingEvent::Start(origin));
        rerecord.apply(RecordingEvent::Mark(at(origin, 1_600)));
        assert_eq!(rerecord.timing(), &timing_of(&[], &[], &[(0, 1_600)]));
        assert_eq!(rerecord.timing().duration(&again[0]), Some(1_600));

        let mut one_step = Recording::new(
            rows.clone(),
            Timing::default(),
            RecordingMode::Occurrence { step: 1 },
        );
        one_step.apply(RecordingEvent::Start(origin));
        assert_eq!(one_step.current(), Some(1));
        one_step.apply(RecordingEvent::Mark(at(origin, 1_700)));
        assert!(one_step.finished());
        assert_eq!(one_step.timing(), &timing_of(&[], &[], &[(1, 1_700)]));
        assert_eq!(one_step.timing().duration(&rows[0]), None);
    }

    #[test]
    fn too_short_and_too_long_presses_are_clamped() {
        let cases = [
            (0, 300),
            (100, 300),
            (299, 300),
            (300, 300),
            (301, 301),
            (120_000, 120_000),
            (120_001, 120_000),
            (200_000, 120_000),
        ];
        for (press, stored) in cases {
            let rows = arranged(&[("A", &["a"])], &[Step::Section(0)]);
            let origin = Instant::now();
            let mut recording = Recording::new(rows, Timing::default(), RecordingMode::MissingOnly);
            recording.apply(RecordingEvent::Start(origin));
            recording.apply(RecordingEvent::Mark(at(origin, press)));
            assert_eq!(
                recording.timing().slides.get(&(0, 0)),
                Some(&stored),
                "press {press}"
            );
        }

        // Both presses clamp to 300, so the repeat is not an override.
        let rows = arranged(&[("A", &["a"])], &[Step::Section(0), Step::Section(0)]);
        let origin = Instant::now();
        let mut recording = Recording::new(rows.clone(), Timing::default(), RecordingMode::All);
        recording.apply(RecordingEvent::Start(origin));
        recording.apply(RecordingEvent::Mark(at(origin, 100)));
        recording.apply(RecordingEvent::Mark(at(origin, 300)));
        assert_eq!(recording.timing(), &timing_of(&[((0, 0), 300)], &[], &[]));
        assert_eq!(recording.timing().duration(&rows[1]), Some(300));

        let mut long = Recording::new(rows, Timing::default(), RecordingMode::All);
        long.apply(RecordingEvent::Start(origin));
        long.apply(RecordingEvent::Mark(at(origin, 1_000)));
        long.apply(RecordingEvent::Mark(at(origin, 1_000 + 200_000)));
        assert_eq!(
            long.timing(),
            &timing_of(&[((0, 0), 1_000)], &[((1, 0), 120_000)], &[])
        );
    }

    #[test]
    fn start_with_no_row_to_record_finishes_without_changing_timing() {
        let origin = Instant::now();
        let existing = timing_of(&[((0, 0), 1_000)], &[], &[]);

        let mut empty = Recording::new(Vec::new(), existing.clone(), RecordingMode::MissingOnly);
        empty.apply(RecordingEvent::Start(origin));
        assert!(empty.finished());
        assert_eq!(empty.current(), None);
        assert_eq!(empty.timing(), &existing);

        let rows = arranged(&[("V", &["v"])], &[Step::Section(0)]);
        let mut missing_step = Recording::new(
            rows,
            existing.clone(),
            RecordingMode::Occurrence { step: 5 },
        );
        missing_step.apply(RecordingEvent::Start(origin));
        assert!(missing_step.finished());
        assert_eq!(missing_step.timing(), &existing);
        missing_step.apply(RecordingEvent::Undo(at(origin, 1)));
        assert!(missing_step.finished());
        assert_eq!(missing_step.timing(), &existing);
    }
}
