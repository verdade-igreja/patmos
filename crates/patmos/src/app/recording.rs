//! "Gravar tempos": the recording view that replaces the right column.
//!
//! The output is left alone. Command keys other than Space, Backspace and Escape do nothing,
//! and a click that would go live is ignored. Space and the big button drive [`Recording`]:
//! Space is stamped with [`Instant::now`] in [`read_recording_keys`], when the event is read,
//! before this frame paints. Escape discards, the same way Escape cancels the other operator
//! dialogs. "Concluir" writes the session through [`Library::set_timing`] for the selection's
//! scope: the item's row when that item has its own arrangement, otherwise the song's.
//!
//! An auto-skipped row stays highlighted and shows the time left. The window wakes at the
//! deadline and at least every [`COUNTDOWN_FRAME`] so the number counts down without spinning
//! while a row is waiting for a mark.

use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::recording::{Recording, RecordingEvent, RecordingMode};
use patmos_core::{Row, Song, Timing};
use patmos_library::{ItemId, SongId};

use super::auto_mode::format_slide_duration;
use super::shared::with_shared;
use super::slide_list::step_heading;
use super::view;
use super::{PatmosApp, library_notice};
use crate::i18n::Tr;
use crate::session::{PointerEffect, pointer_effect};

/// "Marcar (Espaço)" / "Iniciar (Espaço)". Tall so the press is easy while looking at the lyric.
pub(in crate::app) const MARK_MIN_HEIGHT: f32 = 64.0;

/// One row in the recording list, including its menu button.
pub(in crate::app) const ROW_MIN_HEIGHT: f32 = 52.0;

/// "Regravar esta ocorrência" on a row.
const MENU_BUTTON: f32 = 36.0;

const _: () = {
    assert!(MARK_MIN_HEIGHT >= 64.0);
    assert!(ROW_MIN_HEIGHT >= 48.0);
    assert!(MENU_BUTTON >= 32.0);
};

/// While an auto-skipped row is counting down, redraw at least this often.
const COUNTDOWN_FRAME: Duration = Duration::from_millis(100);

/// Which pass the view is on. The two radios are the first two; the row menu sets the third.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SessionMode {
    MissingOnly,
    All,
    Occurrence(usize),
}

impl SessionMode {
    fn recording_mode(self) -> RecordingMode {
        match self {
            Self::MissingOnly => RecordingMode::MissingOnly,
            Self::All => RecordingMode::All,
            Self::Occurrence(step) => RecordingMode::Occurrence { step },
        }
    }
}

/// A button in the recording view. The instant is the moment the click was read.
#[derive(Clone, Copy, Debug)]
pub(in crate::app) enum RecordingAction {
    Start(Instant),
    Mark(Instant),
    Undo(Instant),
    Finish,
    Cancel,
    MissingOnly,
    All,
    Occurrence(usize),
}

/// Space, Backspace or Escape, with no modifiers and no key repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecordingKey {
    Space,
    Backspace,
    Escape,
}

/// What one of those keys does to the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyEffect {
    Event(RecordingEvent),
    /// Escape. The view closes and nothing is written.
    Cancel,
}

/// What the column paints. Built before drawing so the buttons can be applied afterwards.
struct RecordingView {
    mode: SessionMode,
    modes_enabled: bool,
    phase: ShownPhase,
    current: HeroText,
    next: Option<HeroText>,
    countdown: Option<String>,
    rows: Vec<RowLine>,
    /// The row kept in view: the one being timed, including an auto-skip, or the row Iniciar
    /// will begin on.
    scroll_to: Option<usize>,
}

struct HeroText {
    text: String,
    markup: bool,
}

struct RowLine {
    step: usize,
    heading: Option<String>,
    text: String,
    markup: bool,
    duration: Option<String>,
    countdown: Option<String>,
    current: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShownPhase {
    Ready,
    Marking,
    Skipping,
    Finished,
}

/// The open session. The rows are the arrangement as it was when the view opened.
pub(in crate::app) struct RecordingSession {
    song: SongId,
    item: Option<ItemId>,
    song_model: Song,
    rows: Vec<Row>,
    mode: SessionMode,
    /// The times the session opened with: leaving with nothing new says nothing.
    saved_before: Timing,
    inner: Recording,
}

/// Keys read from this frame. `now` is [`Instant::now`] immediately after the events are read.
struct KeyRead {
    now: Instant,
    keys: Vec<RecordingKey>,
}

impl RecordingSession {
    fn open(
        song: SongId,
        item: Option<ItemId>,
        song_model: Song,
        rows: Vec<Row>,
        existing: Timing,
    ) -> Self {
        let mode = SessionMode::MissingOnly;
        let saved_before = existing.clone();
        let inner = Recording::new(rows.clone(), existing, mode.recording_mode());
        Self {
            song,
            item,
            song_model,
            rows,
            mode,
            saved_before,
            inner,
        }
    }

    /// The same session with no row open, so no clock kept running while it was away.
    fn closed(mut self) -> Self {
        let timing = self.inner.timing().clone();
        self.inner = Recording::new(self.rows.clone(), timing, self.mode.recording_mode());
        self
    }

    /// Scope and timing "Concluir" writes.
    fn saved(&self) -> (SongId, Option<ItemId>, Timing) {
        (self.song, self.item, self.inner.timing().clone())
    }

    /// The radios. Ignored while a row is open, so a pass is not thrown away by a mis-click.
    fn set_mode(&mut self, mode: SessionMode) {
        if self.inner.current().is_some() || self.mode == mode {
            return;
        }
        let timing = self.inner.timing().clone();
        self.mode = mode;
        self.inner = Recording::new(self.rows.clone(), timing, mode.recording_mode());
    }

    /// "Regravar esta ocorrência". Restarts that step from the timing captured so far.
    fn rerecord_step(&mut self, step: usize) {
        if !self.rows.iter().any(|row| row.step == step) {
            return;
        }
        let timing = self.inner.timing().clone();
        self.mode = SessionMode::Occurrence(step);
        self.inner = Recording::new(
            self.rows.clone(),
            timing,
            RecordingMode::Occurrence { step },
        );
    }

    fn snapshot(&self, tr: &Tr, now: Instant) -> RecordingView {
        let phase = shown_phase(&self.inner);
        let scroll_to = focus_index(&self.inner, &self.rows, self.mode);
        let countdown = skip_remaining(&self.inner, now).map(|left| countdown_text(tr, left));
        let (current, next) = if phase == ShownPhase::Finished {
            (
                HeroText {
                    text: tr.t("record-done"),
                    markup: false,
                },
                None,
            )
        } else {
            let current = scroll_to.and_then(|index| self.rows.get(index));
            let next = scroll_to
                .and_then(|index| next_index(&self.rows, self.mode, index))
                .and_then(|index| self.rows.get(index));
            (
                current.map(|row| hero_text(tr, row)).unwrap_or(HeroText {
                    text: tr.t("record-done"),
                    markup: false,
                }),
                next.map(|row| hero_text(tr, row)),
            )
        };
        let rows = self
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let skipping = scroll_to == Some(index) && phase == ShownPhase::Skipping;
                RowLine {
                    step: row.step,
                    heading: row
                        .first_of_step
                        .then(|| step_heading(tr, &self.song_model, row)),
                    text: row_text(tr, row),
                    markup: row.section.is_some(),
                    duration: self
                        .inner
                        .timing()
                        .duration(row)
                        .map(|ms| format_slide_duration(tr, ms)),
                    countdown: skipping.then(|| countdown.clone()).flatten(),
                    current: scroll_to == Some(index),
                }
            })
            .collect();
        RecordingView {
            mode: self.mode,
            modes_enabled: self.inner.current().is_none(),
            phase,
            current,
            next,
            countdown,
            rows,
            scroll_to,
        }
    }
}

impl PatmosApp {
    /// Opens on the selection. An item with its own arrangement records into that item's row.
    pub(in crate::app) fn open_recording(&mut self) {
        if self.recording.is_some() {
            return;
        }
        let Some(shown) = self.shown.clone() else {
            return;
        };
        if shown.rows.is_empty() {
            self.notice.problem(self.tr.t("notice-no-slides"));
            return;
        }
        let Some((song, item)) = self.shown_scope() else {
            return;
        };
        let existing = match super::lock_library(&self.library).timing(song, item) {
            Ok(timing) => timing,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                return;
            }
        };
        // Its "Desfazer" would now put the old marks over this session.
        self.discarded_recording = None;
        self.recording = Some(RecordingSession::open(
            song, item, shown.song, shown.rows, existing,
        ));
        self.bg_expanded = false;
    }

    pub(in crate::app) fn apply_recording_action(&mut self, action: RecordingAction) {
        match action {
            RecordingAction::Start(now) => self.push_recording_event(RecordingEvent::Start(now)),
            RecordingAction::Mark(now) => self.push_recording_event(RecordingEvent::Mark(now)),
            RecordingAction::Undo(now) => self.push_recording_event(RecordingEvent::Undo(now)),
            RecordingAction::Finish => self.finish_recording(),
            RecordingAction::Cancel => self.cancel_recording(),
            RecordingAction::MissingOnly => self.set_recording_mode(SessionMode::MissingOnly),
            RecordingAction::All => self.set_recording_mode(SessionMode::All),
            RecordingAction::Occurrence(step) => self.rerecord_step(step),
        }
    }

    /// Space, Backspace and Escape. Nothing is read while a modal, a menu or a text edit has
    /// the keys. The stamp is taken here, not when the column is painted.
    pub(in crate::app) fn handle_recording_keys(&mut self, ui: &mut egui::Ui, blocked: bool) {
        if self.recording.is_none() || blocked {
            return;
        }
        let Some(read) = read_recording_keys(ui) else {
            return;
        };
        for key in read.keys {
            let Some(effect) = self
                .recording
                .as_ref()
                .and_then(|session| key_effect(&session.inner, key, read.now))
            else {
                continue;
            };
            match effect {
                KeyEffect::Cancel => self.cancel_recording(),
                KeyEffect::Event(RecordingEvent::Start(at)) => {
                    self.push_recording_event(RecordingEvent::Start(at));
                }
                KeyEffect::Event(RecordingEvent::Mark(at)) => {
                    self.push_recording_event(RecordingEvent::Mark(at));
                }
                KeyEffect::Event(RecordingEvent::Undo(at)) => {
                    self.push_recording_event(RecordingEvent::Undo(at));
                }
                KeyEffect::Event(RecordingEvent::Tick(_) | RecordingEvent::Stop(_)) => {}
            }
        }
    }

    /// Advances auto-skipped rows whose deadline has passed, and asks for the next countdown frame.
    pub(in crate::app) fn drive_recording(&mut self, ctx: &egui::Context) {
        let Some(session) = self.recording.as_mut() else {
            return;
        };
        let cap = session.rows.len().saturating_add(1);
        let now = Instant::now();
        apply_due_ticks(&mut session.inner, now, cap);
        let left = skip_remaining(&session.inner, now);
        match left.map(countdown_wake) {
            Some(None) => ctx.request_repaint(),
            Some(Some(after)) => ctx.request_repaint_after(after),
            None => {}
        }
    }

    /// What the new interface's recording view shows, owned for one frame.
    pub(in crate::app) fn recording_data(&self) -> Option<RecordingData> {
        let session = self.recording.as_ref()?;
        let view = session.snapshot(&self.tr, Instant::now());
        let slide = |text: &HeroText| view::RecordingSlide {
            text: text.text.clone(),
            markup: text.markup,
        };
        Some(RecordingData {
            title: session.song_model.title.clone(),
            mode: match view.mode {
                SessionMode::MissingOnly => view::RecordingMode::MissingOnly,
                SessionMode::All => view::RecordingMode::All,
                SessionMode::Occurrence(_) => view::RecordingMode::Occurrence,
            },
            modes_enabled: view.modes_enabled,
            phase: match view.phase {
                ShownPhase::Ready => view::RecordingPhase::Ready,
                ShownPhase::Marking => view::RecordingPhase::Marking,
                ShownPhase::Skipping => view::RecordingPhase::Skipping,
                ShownPhase::Finished => view::RecordingPhase::Finished,
            },
            current: slide(&view.current),
            next: view.next.as_ref().map(slide),
            countdown: view.countdown.clone(),
            lines: view
                .rows
                .iter()
                .map(|line| view::RecordingLine {
                    step: line.step,
                    heading: line.heading.clone(),
                    slide: view::RecordingSlide {
                        text: line.text.clone(),
                        markup: line.markup,
                    },
                    duration: line.duration.clone(),
                    countdown: line.countdown.clone(),
                    current: line.current,
                })
                .collect(),
            scroll_to: view.scroll_to,
        })
    }

    pub(in crate::app) fn apply_recording_intents(&mut self, intents: Vec<view::RecordingIntent>) {
        for intent in intents {
            let action = match intent {
                view::RecordingIntent::Start(at) => RecordingAction::Start(at),
                view::RecordingIntent::Mark(at) => RecordingAction::Mark(at),
                view::RecordingIntent::Undo(at) => RecordingAction::Undo(at),
                view::RecordingIntent::Finish => RecordingAction::Finish,
                view::RecordingIntent::Cancel => RecordingAction::Cancel,
                view::RecordingIntent::MissingOnly => RecordingAction::MissingOnly,
                view::RecordingIntent::All => RecordingAction::All,
                view::RecordingIntent::Occurrence(step) => RecordingAction::Occurrence(step),
            };
            self.apply_recording_action(action);
        }
    }

    fn push_recording_event(&mut self, event: RecordingEvent) {
        if let Some(session) = self.recording.as_mut() {
            session.inner.apply(event);
        }
    }

    fn set_recording_mode(&mut self, mode: SessionMode) {
        if let Some(session) = self.recording.as_mut() {
            session.set_mode(mode);
        }
    }

    fn rerecord_step(&mut self, step: usize) {
        if let Some(session) = self.recording.as_mut() {
            session.rerecord_step(step);
        }
    }

    fn finish_recording(&mut self) {
        let Some((song, item, timing)) = self.recording.as_ref().map(RecordingSession::saved)
        else {
            return;
        };
        if item.is_some() {
            self.remember_run();
        }
        let saved = super::lock_library(&self.library).set_timing(song, item, &timing);
        self.timing_cache.remove(&(song, item));
        if let Err(err) = saved {
            if item.is_some() {
                self.forget_run();
            }
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        self.recording = None;
        self.refresh_timings();
        self.resync_auto_clock();
    }

    fn cancel_recording(&mut self) {
        let Some(session) = self.recording.take() else {
            return;
        };
        self.resync_auto_clock();
        if session.inner.timing() != &session.saved_before {
            self.discarded_recording = Some(session.closed());
            self.offer_recording_undo();
        }
    }

    /// "Desfazer" after leaving: the recording view comes back with its marks.
    pub(in crate::app) fn undo_discarded_recording(&mut self) {
        if self.recording.is_none()
            && let Some(session) = self.discarded_recording.take()
        {
            self.recording = Some(session);
            self.bg_expanded = false;
            self.notice.retract(&self.tr.t("record-discarded"));
        }
    }

    /// Auto mode kept its flag, but it did not tick. Start the slide's clock over so the time
    /// spent recording is not dumped onto the output as a burst of Next.
    fn resync_auto_clock(&self) {
        with_shared(&self.shared, |shared| {
            if shared.auto.is_running() {
                shared.auto.resync(Instant::now());
            }
        });
    }
}

/// The recording view's data, owned so the view can borrow it for one frame.
pub(in crate::app) struct RecordingData {
    title: String,
    mode: view::RecordingMode,
    modes_enabled: bool,
    phase: view::RecordingPhase,
    current: view::RecordingSlide,
    next: Option<view::RecordingSlide>,
    countdown: Option<String>,
    lines: Vec<view::RecordingLine>,
    scroll_to: Option<usize>,
}

impl RecordingData {
    pub(in crate::app) fn state(&self) -> view::RecordingState<'_> {
        view::RecordingState {
            title: &self.title,
            mode: self.mode,
            modes_enabled: self.modes_enabled,
            phase: self.phase,
            current: &self.current,
            next: self.next.as_ref(),
            countdown: self.countdown.as_deref(),
            lines: &self.lines,
            scroll_to: self.scroll_to,
        }
    }
}

/// Command keys reach the output only when a song is live and the recording view is closed.
pub(in crate::app) fn output_accepts_commands(
    recording_open: bool,
    blocked: bool,
    live: bool,
) -> bool {
    live && !blocked && !recording_open
}

/// A preview click may update the preview. A click that would go live may not, while recording.
pub(in crate::app) fn pointer_allowed(
    recording_open: bool,
    preview_mode: bool,
    double: bool,
) -> bool {
    !recording_open || pointer_effect(preview_mode, double) == PointerEffect::Preview
}

fn read_recording_keys(ui: &mut egui::Ui) -> Option<KeyRead> {
    let keys = ui.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } if modifiers.is_none() => match key {
                    egui::Key::Space => Some(RecordingKey::Space),
                    egui::Key::Backspace => Some(RecordingKey::Backspace),
                    egui::Key::Escape => Some(RecordingKey::Escape),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    if keys.is_empty() {
        return None;
    }
    // The mark's clock is this instant: the key has been read, and the frame has not painted.
    let now = Instant::now();
    ui.input_mut(|input| {
        for key in [egui::Key::Space, egui::Key::Backspace, egui::Key::Escape] {
            input.consume_key(egui::Modifiers::NONE, key);
        }
    });
    Some(KeyRead { now, keys })
}

fn key_effect(recording: &Recording, key: RecordingKey, now: Instant) -> Option<KeyEffect> {
    match key {
        RecordingKey::Escape => Some(KeyEffect::Cancel),
        RecordingKey::Backspace => Some(KeyEffect::Event(RecordingEvent::Undo(now))),
        RecordingKey::Space => {
            if recording.finished() || recording.current().is_none() {
                (!recording.finished()).then_some(KeyEffect::Event(RecordingEvent::Start(now)))
            } else if recording.next_deadline().is_some() {
                None
            } else {
                Some(KeyEffect::Event(RecordingEvent::Mark(now)))
            }
        }
    }
}

fn shown_phase(recording: &Recording) -> ShownPhase {
    if recording.finished() {
        ShownPhase::Finished
    } else if recording.current().is_none() {
        ShownPhase::Ready
    } else if recording.next_deadline().is_some() {
        ShownPhase::Skipping
    } else {
        ShownPhase::Marking
    }
}

fn focus_index(recording: &Recording, rows: &[Row], mode: SessionMode) -> Option<usize> {
    if recording.finished() {
        return None;
    }
    recording.current().or_else(|| opening_index(rows, mode))
}

fn opening_index(rows: &[Row], mode: SessionMode) -> Option<usize> {
    match mode {
        SessionMode::Occurrence(step) => rows.iter().position(|row| row.step == step),
        SessionMode::MissingOnly | SessionMode::All => (!rows.is_empty()).then_some(0),
    }
}

fn next_index(rows: &[Row], mode: SessionMode, focus: usize) -> Option<usize> {
    let next = focus + 1;
    let row = rows.get(next)?;
    match mode {
        SessionMode::Occurrence(step) if row.step != step => None,
        SessionMode::MissingOnly | SessionMode::All | SessionMode::Occurrence(_) => Some(next),
    }
}

fn skip_remaining(recording: &Recording, now: Instant) -> Option<Duration> {
    let deadline = recording.next_deadline()?;
    Some(deadline.saturating_duration_since(now))
}

/// `None` means the deadline is already due: repaint immediately. Otherwise wake at the
/// deadline, but no later than [`COUNTDOWN_FRAME`], so the digits move.
fn countdown_wake(left: Duration) -> Option<Duration> {
    if left.is_zero() {
        None
    } else {
        Some(left.min(COUNTDOWN_FRAME))
    }
}

fn apply_due_ticks(recording: &mut Recording, now: Instant, cap: usize) {
    for _ in 0..cap {
        let Some(deadline) = recording.next_deadline() else {
            return;
        };
        if now < deadline {
            return;
        }
        let before = recording.current();
        recording.apply(RecordingEvent::Tick(now));
        if recording.current() == before && !recording.finished() {
            return;
        }
    }
}

fn countdown_text(tr: &Tr, left: Duration) -> String {
    let ms = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
    tr.t_args("record-left", &[("time", format_slide_duration(tr, ms))])
}

fn hero_text(tr: &Tr, row: &Row) -> HeroText {
    HeroText {
        text: row_text(tr, row),
        markup: row.section.is_some(),
    }
}

fn row_text(tr: &Tr, row: &Row) -> String {
    if row.section.is_none() {
        tr.t("instrumental")
    } else {
        row.text.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use eframe::egui;
    use patmos_core::recording::RecordingEvent;
    use patmos_core::{Song, Step, Timing};
    use patmos_library::{Library, SongId};

    use super::{
        COUNTDOWN_FRAME, RecordingKey, RecordingSession, SessionMode, ShownPhase, apply_due_ticks,
        countdown_wake, key_effect, output_accepts_commands, pointer_allowed, skip_remaining,
    };
    use crate::i18n::Tr;

    fn at(origin: Instant, ms: u64) -> Instant {
        origin + Duration::from_millis(ms)
    }

    fn verse_and_chorus() -> (Song, Vec<patmos_core::Row>) {
        let song = Song::from_pasted("Graça", "verso\n\ncoro");
        let rows = patmos_core::rows(&song, &song.arrangement, 4);
        (song, rows)
    }

    fn repeated_chorus() -> (Song, Vec<patmos_core::Row>) {
        let mut song = Song::from_pasted("Graça", "coro");
        song.arrangement.push(Step::Section(0));
        let rows = patmos_core::rows(&song, &song.arrangement, 4);
        (song, rows)
    }

    fn session(mode_rows: (Song, Vec<patmos_core::Row>)) -> RecordingSession {
        let (song, rows) = mode_rows;
        RecordingSession::open(SongId(1), None, song, rows, Timing::default())
    }

    #[test]
    fn space_is_stamped_with_the_instant_the_key_was_read() {
        let mut session = session(verse_and_chorus());
        let start = Instant::now();
        let effect = key_effect(&session.inner, RecordingKey::Space, start);
        assert_eq!(
            effect,
            Some(super::KeyEffect::Event(RecordingEvent::Start(start)))
        );
        session.inner.apply(effect.unwrap().unwrap_event());
        let mark = at(start, 1_000);
        let effect = key_effect(&session.inner, RecordingKey::Space, mark).unwrap();
        assert_eq!(effect, super::KeyEffect::Event(RecordingEvent::Mark(mark)));
        session.inner.apply(effect.unwrap_event());
        // The stored duration is the gap between the two instants handed in, the read times.
        assert_eq!(
            session.inner.timing().duration(&session.rows[0]),
            Some(1_000)
        );
        assert_eq!(session.inner.current(), Some(1));
    }

    #[test]
    fn the_key_read_stamps_now_before_anything_else_paints() {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            focused: true,
            ..Default::default()
        };
        input.events.push(egui::Event::Key {
            key: egui::Key::Space,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        let before = Instant::now();
        let mut read = None;
        let output = ctx.run_ui(input, |ui| {
            read = super::read_recording_keys(ui);
        });
        output.drop_without_applying_deltas();
        let after = Instant::now();
        let read = read.expect("space");
        assert_eq!(read.keys, vec![RecordingKey::Space]);
        assert!(read.now >= before && read.now <= after);
    }

    #[test]
    fn space_during_an_auto_skip_does_not_mark_and_backspace_reopens() {
        let mut session = session(repeated_chorus());
        let origin = Instant::now();
        session.inner.apply(RecordingEvent::Start(origin));
        session.inner.apply(RecordingEvent::Mark(at(origin, 1_000)));
        assert_eq!(session.inner.current(), Some(1));
        assert!(session.inner.next_deadline().is_some());
        assert_eq!(
            key_effect(&session.inner, RecordingKey::Space, at(origin, 1_200)),
            None
        );
        session.inner.apply(RecordingEvent::Undo(at(origin, 1_200)));
        assert_eq!(session.inner.current(), Some(0));
        assert_eq!(session.inner.timing().duration(&session.rows[0]), None);
        assert_eq!(
            key_effect(&session.inner, RecordingKey::Backspace, at(origin, 1_200)),
            Some(super::KeyEffect::Event(RecordingEvent::Undo(at(
                origin, 1_200
            ))))
        );
    }

    #[test]
    fn escape_cancels_and_a_finished_session_ignores_space() {
        let mut session = session(verse_and_chorus());
        let origin = Instant::now();
        assert_eq!(
            key_effect(&session.inner, RecordingKey::Escape, origin),
            Some(super::KeyEffect::Cancel)
        );
        session.inner.apply(RecordingEvent::Start(origin));
        session.inner.apply(RecordingEvent::Mark(at(origin, 1_000)));
        session.inner.apply(RecordingEvent::Mark(at(origin, 2_000)));
        assert!(session.inner.finished());
        assert_eq!(
            key_effect(&session.inner, RecordingKey::Space, at(origin, 3_000)),
            None
        );
    }

    #[test]
    fn missing_only_is_the_default_and_rerecord_all_waits_for_a_mark() {
        let (song, rows) = verse_and_chorus();
        let existing = Timing {
            slides: [((0, 0), 1_000), ((1, 0), 1_000)].into_iter().collect(),
            ..Timing::default()
        };
        let mut session = RecordingSession::open(
            SongId(1),
            None,
            song.clone(),
            rows.clone(),
            existing.clone(),
        );
        assert_eq!(session.mode, SessionMode::MissingOnly);
        let origin = Instant::now();
        session.inner.apply(RecordingEvent::Start(origin));
        assert_eq!(shown_phase_of(&session), ShownPhase::Skipping);
        // A radio does not restart a row that is already open.
        session.set_mode(SessionMode::All);
        assert_eq!(session.mode, SessionMode::MissingOnly);

        let mut again = RecordingSession::open(SongId(1), None, song, rows, existing);
        again.set_mode(SessionMode::All);
        again.inner.apply(RecordingEvent::Start(origin));
        assert_eq!(again.inner.next_deadline(), None);
        assert_eq!(shown_phase_of(&again), ShownPhase::Marking);
    }

    #[test]
    fn rerecord_this_occurrence_restarts_that_step_only() {
        let mut song = Song::from_pasted("Graça", "verso\n\ncoro");
        song.arrangement = vec![Step::Section(0), Step::Section(1), Step::Section(0)];
        let rows = patmos_core::rows(&song, &song.arrangement, 4);
        let mut session = RecordingSession::open(SongId(7), None, song, rows, Timing::default());
        let origin = Instant::now();
        session.inner.apply(RecordingEvent::Start(origin));
        session.inner.apply(RecordingEvent::Mark(at(origin, 800)));
        session.rerecord_step(session.rows[1].step);
        assert_eq!(session.mode, SessionMode::Occurrence(1));
        assert!(session.inner.current().is_none());
        assert_eq!(session.inner.timing().duration(&session.rows[0]), Some(800));
        let view = session.snapshot(&Tr::new("pt-BR"), origin);
        assert_eq!(view.scroll_to, Some(1));
        assert!(matches!(view.mode, SessionMode::Occurrence(_)));
        session.inner.apply(RecordingEvent::Start(at(origin, 900)));
        session.inner.apply(RecordingEvent::Mark(at(origin, 2_000)));
        assert!(session.inner.finished());
        assert_eq!(
            session.inner.timing().duration(&session.rows[1]),
            Some(1_100)
        );
        assert_eq!(session.inner.timing().duration(&session.rows[2]), Some(800));
    }

    #[test]
    fn an_auto_skip_counts_down_and_a_late_tick_walks_every_due_row() {
        let (song, rows) = repeated_chorus();
        let existing = Timing {
            slides: [((0, 0), 1_000)].into_iter().collect(),
            ..Timing::default()
        };
        let mut session = RecordingSession::open(SongId(1), None, song, rows, existing);
        let origin = Instant::now();
        session.inner.apply(RecordingEvent::Start(origin));
        let left = skip_remaining(&session.inner, at(origin, 400)).unwrap();
        assert_eq!(left, Duration::from_millis(600));
        assert_eq!(countdown_wake(left), Some(COUNTDOWN_FRAME));
        assert_eq!(
            countdown_wake(Duration::from_millis(40)),
            Some(Duration::from_millis(40))
        );
        assert_eq!(countdown_wake(Duration::ZERO), None);

        apply_due_ticks(
            &mut session.inner,
            at(origin, 5_000),
            session.rows.len() + 1,
        );
        assert!(session.inner.finished());
        let view = session.snapshot(&Tr::new("pt-BR"), at(origin, 5_000));
        assert_eq!(view.scroll_to, None);
        assert_eq!(view.phase, ShownPhase::Finished);
        assert_eq!(view.current.text, "Tempos gravados");
        assert!(view.countdown.is_none());
    }

    #[test]
    fn the_current_row_is_the_one_the_list_scrolls_to() {
        let mut session = session(verse_and_chorus());
        let origin = Instant::now();
        let before = session.snapshot(&Tr::new("pt-BR"), origin);
        assert_eq!(before.scroll_to, Some(0));
        assert!(before.rows[0].current);
        assert_eq!(before.phase, ShownPhase::Ready);
        // The labels are read by `view/recording.rs` straight from these keys.
        let pt = Tr::new("pt-BR");
        assert_eq!(pt.t("record-start"), "Começar");
        assert_eq!(pt.t("record-mark"), "Marcar a linha");
        assert_eq!(pt.t("record-undo"), "Desfazer");
        assert_eq!(pt.t("record-missing"), "Só o que falta");
        assert_eq!(pt.t("record-all"), "Tudo");
        assert_eq!(pt.t("record-occurrence"), "Regravar esta ocorrência");
        assert_eq!(pt.t("record-finish"), "Concluir");
        assert_eq!(pt.t("cancel"), "Cancelar");
        assert!(before.rows[0].duration.is_none());
        assert!(before.next.is_some());

        session.inner.apply(RecordingEvent::Start(origin));
        session.inner.apply(RecordingEvent::Mark(at(origin, 1_500)));
        let during = session.snapshot(&Tr::new("pt-BR"), at(origin, 1_500));
        assert_eq!(during.scroll_to, Some(1));
        assert!(during.rows[1].current);
        assert_eq!(during.rows[0].duration.as_deref(), Some("1,5 s"));
        assert!(!during.rows[0].current);

        let english = session.snapshot(&Tr::new("en"), at(origin, 1_500));
        assert_eq!(Tr::new("en").t("record-mark"), "Mark the line");
        assert_eq!(english.rows[0].duration.as_deref(), Some("1.5 s"));
        assert_eq!(Tr::new("en").t("record-missing"), "Only what's missing");
    }

    #[test]
    fn the_output_is_not_moved_while_the_view_is_open() {
        assert!(!output_accepts_commands(true, false, true));
        assert!(!output_accepts_commands(false, true, true));
        assert!(!output_accepts_commands(false, false, false));
        assert!(output_accepts_commands(false, false, true));
        assert!(!pointer_allowed(true, false, false));
        assert!(!pointer_allowed(true, true, true));
        assert!(pointer_allowed(true, true, false));
        assert!(pointer_allowed(false, false, false));
    }

    #[test]
    fn concluir_saves_the_song_scope_and_the_item_scope_through_set_timing() {
        let mut library = Library::open_in_memory().unwrap();
        let song = Song::from_pasted("Graça", "verso\n\ncoro");
        let song_id = library.add_song(&song).unwrap();
        let event = library.create_event("2026-11-29", "Domingo").unwrap();
        let item = library.add_item(event, song_id).unwrap();
        library
            .set_item_arrangement(item, Some(&song.arrangement))
            .unwrap();
        let rows = patmos_core::rows(&song, &song.arrangement, 4);

        let mut song_session =
            RecordingSession::open(song_id, None, song.clone(), rows.clone(), Timing::default());
        mark_both(&mut song_session, 1_000, 2_400);
        let (saved_song, saved_item, song_timing) = song_session.saved();
        assert_eq!((saved_song, saved_item), (song_id, None));
        library
            .set_timing(saved_song, saved_item, &song_timing)
            .unwrap();

        let mut item_session =
            RecordingSession::open(song_id, Some(item), song, rows, Timing::default());
        mark_both(&mut item_session, 1_500, 2_000);
        let (saved_song, saved_item, item_timing) = item_session.saved();
        assert_eq!((saved_song, saved_item), (song_id, Some(item)));
        library
            .set_timing(saved_song, saved_item, &item_timing)
            .unwrap();

        assert_eq!(library.timing(song_id, None).unwrap(), song_timing);
        assert_eq!(library.timing(song_id, Some(item)).unwrap(), item_timing);
        assert_ne!(song_timing, item_timing);
        assert_eq!(song_timing.duration(&song_session.rows[0]), Some(1_000));
        assert_eq!(item_timing.duration(&item_session.rows[1]), Some(500));
    }

    #[test]
    fn the_countdown_wakes_often_enough_to_move() {
        assert!(COUNTDOWN_FRAME <= Duration::from_millis(250));
        assert!(!COUNTDOWN_FRAME.is_zero());
    }

    fn shown_phase_of(session: &RecordingSession) -> ShownPhase {
        super::shown_phase(&session.inner)
    }

    fn mark_both(session: &mut RecordingSession, first: u64, second: u64) {
        let origin = Instant::now();
        session.inner.apply(RecordingEvent::Start(origin));
        session.inner.apply(RecordingEvent::Mark(at(origin, first)));
        session
            .inner
            .apply(RecordingEvent::Mark(at(origin, second)));
    }

    impl super::KeyEffect {
        fn unwrap_event(self) -> RecordingEvent {
            match self {
                Self::Event(event) => event,
                Self::Cancel => panic!("expected a recording event"),
            }
        }
    }
}
