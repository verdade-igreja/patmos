//! Auto mode on the live item.
//!
//! The clock is [`AutoMode`] in [`Shared`]. It is not saved: a restart starts stopped, unless
//! `--start-auto` armed it for the recovered live item. Each frame, after keys and clicks have
//! been applied, [`PatmosApp::drive_auto`] calls [`AutoMode::tick`]. A manual move resyncs inside
//! [`super::keys::apply_command`] (and when a new playback is installed), so the slide just shown
//! gets its full duration and that same frame does not also advance.
//!
//! An item plays its own timing row only when it has its own arrangement. Otherwise it plays the
//! song's. The slide list uses the selection's row; the clock uses the live item's.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::{Playback, Position, Song, Step, Timing};
use patmos_library::{Item, ItemId, LibraryError, SongId};

use crate::i18n::Tr;
use crate::session::Selection;

use super::shared::{Shared, with_shared};
use super::{PatmosApp, library_notice};

/// What the strip under the live monitor draws while auto mode is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) enum AutoView {
    /// Stopped, or running with nothing on the output.
    Off,
    /// Running on a slide that has no timing.
    Waiting,
    /// Fraction of the slide still left, from 1 down to 0.
    Remaining(f32),
}

/// The timing row `item` plays. Its own row only when the item has its own arrangement.
pub(in crate::app) fn item_timing_scope(item: &Item) -> (SongId, Option<ItemId>) {
    if item.arrangement.is_some() {
        (item.song, Some(item.id))
    } else {
        (item.song, None)
    }
}

/// Smallest `max_lines` among the event and the items that share the song arrangement.
///
/// A slide that any of them still shows is kept. One item's template cannot drop a slide
/// another item of the same song arrangement still uses.
pub(in crate::app) fn tightest_max_lines(event_lines: usize, shared_item_lines: &[usize]) -> usize {
    shared_item_lines
        .iter()
        .copied()
        .fold(event_lines, usize::min)
}

/// `auto: next from row N`. A detour is not a row; the log uses the row it will return to.
pub(in crate::app) fn logged_row(position: Position) -> usize {
    match position {
        Position::Row(index) => index,
        Position::Detour { left, .. } => left,
    }
}

/// Clamped duration of the slide on the output, or `None` when it has no timing.
pub(in crate::app) fn slide_duration(playback: &Playback, timing: &Timing) -> Option<Duration> {
    let ms = match playback.position() {
        Position::Row(index) => timing.duration(playback.rows().get(index)?),
        Position::Detour { section, slide, .. } => timing.detour_duration(section, slide),
    }?;
    Some(Duration::from_millis(u64::from(ms)))
}

/// The strip for a running clock. `remaining` and `total` come from the slide on the output.
pub(in crate::app) fn auto_view(
    running: bool,
    remaining: Option<Duration>,
    total: Option<Duration>,
) -> AutoView {
    if !running {
        return AutoView::Off;
    }
    match (remaining, total) {
        (Some(left), Some(total)) if !total.is_zero() => {
            let fraction = left.as_secs_f32() / total.as_secs_f32();
            AutoView::Remaining(fraction.clamp(0.0, 1.0))
        }
        (Some(left), _) => AutoView::Remaining(if left.is_zero() { 0.0 } else { 1.0 }),
        (None, _) => AutoView::Waiting,
    }
}

/// Whole seconds when the duration lands on one, otherwise one decimal.
///
/// 1000 ms is `1 s`. 1500 ms is `1,5 s` in pt-BR and `1.5 s` in English.
pub(in crate::app) fn format_slide_duration(tr: &Tr, ms: u32) -> String {
    let seconds = if ms.is_multiple_of(1000) {
        (ms / 1000).to_string()
    } else {
        tr.decimal(f64::from(ms) / 1000.0)
    };
    tr.t_args("slide-duration", &[("seconds", seconds)])
}

/// "Auto · 6 s". `ms` is the time still left, counted up to whole seconds so the label reads
/// 6, 5, …, 1 like a countdown.
pub(in crate::app) fn format_auto_left(tr: &Tr, ms: u32) -> String {
    let whole = ms.div_ceil(1000).saturating_mul(1000);
    tr.t_args(
        "monitor-auto-running",
        &[("time", format_slide_duration(tr, whole))],
    )
}

/// How long the operator window may sleep while Auto runs: until the slide is due, the
/// countdown's next whole second, or [`AUTO_REDRAW`] for the bar, whichever comes first.
pub(in crate::app) fn auto_redraw_in(left: Duration) -> Duration {
    let into_second =
        Duration::from_nanos(u64::try_from(left.as_nanos() % 1_000_000_000).unwrap_or(0));
    let next_second = if into_second.is_zero() {
        Duration::from_secs(1)
    } else {
        into_second
    };
    left.min(next_second).min(AUTO_REDRAW)
}

/// The Auto bar under Programa moves at least this often.
const AUTO_REDRAW: Duration = Duration::from_millis(250);

/// Starts the clock, or stops it. Does nothing when nothing is live and it is already stopped.
///
/// Returns whether the flag changed, so the caller can ask for a repaint.
pub(in crate::app) fn toggle_auto(shared: &Mutex<Shared>, now: Instant) -> bool {
    with_shared(shared, |shared| {
        // A section autoplay owns the clock: the first press stops it and does nothing else.
        if shared.section_autoplay {
            shared.stop_section_autoplay = true;
            return true;
        }
        let available = shared
            .live
            .as_ref()
            .is_some_and(super::live::Live::auto_available);
        if !available && !shared.auto.is_running() {
            return false;
        }
        shared.auto.toggle(now);
        true
    })
}

impl PatmosApp {
    /// The live item's timing and the selection's. Runs every frame, so it reads SQLite only
    /// for a scope not in the cache yet (a new selection or live item, or after a write).
    pub(in crate::app) fn refresh_timings(&mut self) {
        self.live_timing = self.read_timing(self.live_scope());
        self.shown_timing = self.read_timing(self.shown_scope());
    }

    /// Arms auto mode when `--start-auto` found a recovered live item.
    pub(in crate::app) fn arm_auto(&mut self, now: Instant) {
        if self.auto_can_start() {
            with_shared(&self.shared, |shared| {
                if !shared.auto.is_running() {
                    shared.auto.toggle(now);
                }
            });
        }
    }

    /// A live song, or a live deck that has an interval. A deck with no interval cannot start.
    pub(in crate::app) fn auto_can_start(&self) -> bool {
        with_shared(&self.shared, |shared| {
            shared
                .live
                .as_ref()
                .is_some_and(super::live::Live::auto_available)
        })
    }

    pub(in crate::app) fn toggle_auto_at(&mut self, ctx: &egui::Context, now: Instant) {
        if toggle_auto(&self.shared, now) {
            ctx.request_repaint();
        }
    }

    /// One automatic step, then a repaint at the moment the slide on screen ends.
    ///
    /// Called once per operator frame, after every click and key from this frame has already
    /// resynced. The output window's keys land in the deferred pass, so they resync for the
    /// next frame. An idle window sleeps until the deadline instead of redrawing continuously.
    pub(in crate::app) fn drive_auto(&mut self, ctx: &egui::Context) {
        // Recording leaves the output where it is. The clock restarts when the view closes.
        if self.recording.is_some() {
            return;
        }
        let now = Instant::now();
        let timing = self.live_timing.clone();
        let from_row = with_shared(&self.shared, |shared| {
            let playback = match &shared.live {
                Some(super::live::Live::Song(playback)) => playback,
                _ => return None,
            };
            if !shared.auto.is_running() {
                return None;
            }
            let row = logged_row(playback.position());
            shared.auto.tick(now, playback, &timing).map(|_| row)
        });
        if let Some(row) = from_row {
            let before = with_shared(&self.shared, |shared| {
                shared
                    .live
                    .as_ref()
                    .and_then(super::live::Live::song)
                    .map(Playback::position)
            });
            super::keys::apply_command(
                &self.shared,
                patmos_core::Command::Next,
                ctx,
                self.output_id,
            );
            let after = with_shared(&self.shared, |shared| {
                shared
                    .live
                    .as_ref()
                    .and_then(super::live::Live::song)
                    .map(Playback::position)
            });
            if before != after {
                log::info!("auto: next from row {row}");
            }
        }
        let from_image = with_shared(&self.shared, |shared| {
            let deck = match &shared.live {
                Some(super::live::Live::Deck(deck)) => deck,
                _ => return None,
            };
            if !shared.auto.is_running() {
                return None;
            }
            let interval = deck.interval();
            let index = deck.index;
            let can = deck.can_auto_next();
            shared.auto.tick_fixed(now, interval, can).map(|_| index)
        });
        if let Some(index) = from_image
            && super::keys::apply_auto_step(&self.shared, ctx, self.output_id)
        {
            log::info!("auto: next from deck image {index}");
        }
        let left = with_shared(&self.shared, |shared| {
            if !shared.auto.is_running() {
                return None;
            }
            match &shared.live {
                Some(super::live::Live::Song(playback)) => {
                    shared.auto.remaining(now, playback, &timing)
                }
                Some(super::live::Live::Deck(deck)) => {
                    shared.auto.remaining_fixed(now, deck.interval())
                }
                _ => None,
            }
        });
        match left {
            Some(left) if left.is_zero() => ctx.request_repaint(),
            Some(left) => ctx.request_repaint_after(auto_redraw_in(left)),
            None => {}
        }
    }

    /// Effective `max_lines` of the event and of each run-order item, in run order.
    pub(in crate::app) fn lines_signature(&self) -> Vec<(Option<ItemId>, usize)> {
        let mut counts = vec![(None, self.templates.resolve(None).template.max_lines)];
        for item in &self.items {
            counts.push((
                Some(item.id()),
                self.templates.resolve(Some(item.id())).template.max_lines,
            ));
        }
        counts
    }

    /// Prunes when a template's effective `max_lines` changed since the last frame.
    pub(in crate::app) fn sync_line_counts(&mut self) {
        let counts = self.lines_signature();
        if counts == self.line_counts {
            return;
        }
        let mut songs: Vec<SongId> = self
            .items
            .iter()
            .filter_map(|item| item.as_song().map(|song| song.song))
            .collect();
        if let Some(song) = self.selected_song_id() {
            songs.push(song);
        }
        songs.sort_by_key(|id| id.0);
        songs.dedup();
        for song in songs {
            self.prune_song(song);
        }
        // After the prune, so a failed read is tried again on the next frame.
        self.line_counts = counts;
    }

    /// Drops timings that no longer name a slide, and saves each scope that changed.
    ///
    /// The song's row is pruned with [`tightest_max_lines`]. Each item that has its own
    /// arrangement is pruned with that item's template.
    pub(in crate::app) fn prune_song(&mut self, song_id: SongId) {
        let song = super::lock_library(&self.library).get_song(song_id);
        let song = match song {
            Ok(song) => song,
            Err(err) => {
                self.notice_timing(err, true);
                return;
            }
        };
        let before = super::lock_library(&self.library)
            .capture_run(self.event.id)
            .ok();
        let shared: Vec<usize> = self
            .items
            .iter()
            .filter_map(|item| item.as_song())
            .filter(|item| item.song == song_id && item.arrangement.is_none())
            .map(|item| self.templates.resolve(Some(item.id)).template.max_lines)
            .collect();
        let event_lines = self.templates.resolve(None).template.max_lines;
        self.prune_scope(
            song_id,
            None,
            &song,
            &song.arrangement,
            tightest_max_lines(event_lines, &shared),
        );
        let owned: Vec<_> = self
            .items
            .iter()
            .filter_map(|item| item.as_song())
            .filter(|item| item.song == song_id)
            .filter_map(|item| {
                let steps = item.arrangement.clone()?;
                Some((item.id, item.version, steps))
            })
            .collect();
        for (item, version, arrangement) in owned {
            // The item's own steps name sections of its version, not of the first one.
            let text = super::lock_library(&self.library).get_song_at(song_id, version);
            let text = match text {
                Ok(text) => text,
                Err(err) => {
                    self.notice_timing(err, true);
                    continue;
                }
            };
            let lines = self.templates.resolve(Some(item)).template.max_lines;
            self.prune_scope(song_id, Some(item), &text, &arrangement, lines);
        }
        if let Some(before) = before {
            let after = super::lock_library(&self.library).capture_run(self.event.id);
            if after.is_ok_and(|after| after != before) {
                self.push_run_before(before);
            }
        }
    }

    fn live_scope(&self) -> Option<(SongId, Option<ItemId>)> {
        let live = self.live?;
        self.items
            .iter()
            .find_map(|item| item.as_song().filter(|song| song.id == live))
            .map(item_timing_scope)
    }

    pub(in crate::app) fn shown_scope(&self) -> Option<(SongId, Option<ItemId>)> {
        match self.selection? {
            Selection::Song(id) => Some((id, None)),
            Selection::Item(id) => self
                .items
                .iter()
                .find_map(|item| item.as_song().filter(|song| song.id == id))
                .map(item_timing_scope),
        }
    }

    fn read_timing(&mut self, scope: Option<(SongId, Option<ItemId>)>) -> Timing {
        let Some((song, item)) = scope else {
            return Timing::default();
        };
        if let Some(timing) = self.timing_cache.get(&(song, item)) {
            return timing.clone();
        }
        let timing = super::lock_library(&self.library).timing(song, item);
        match timing {
            Ok(timing) => {
                self.timing_cache.insert((song, item), timing.clone());
                timing
            }
            Err(err) => {
                // A frame that only paints must not replace a notice from a click.
                self.notice_timing(err, false);
                Timing::default()
            }
        }
    }

    fn prune_scope(
        &mut self,
        song_id: SongId,
        item: Option<ItemId>,
        song: &Song,
        arrangement: &[Step],
        max_lines: usize,
    ) {
        let timing = super::lock_library(&self.library).timing(song_id, item);
        let mut timing = match timing {
            Ok(timing) => timing,
            Err(err) => {
                self.notice_timing(err, true);
                return;
            }
        };
        let original = timing.clone();
        timing.prune(song, arrangement, max_lines);
        if timing == original {
            return;
        }
        let saved = super::lock_library(&self.library).set_timing(song_id, item, &timing);
        self.timing_cache.remove(&(song_id, item));
        if let Err(err) = saved {
            self.notice_timing(err, true);
        }
    }

    /// `force` is a prune after an edit. A read during paint only fills an empty notice.
    fn notice_timing(&mut self, err: LibraryError, force: bool) {
        if !force && self.notice.is_some() {
            return;
        }
        let message = library_notice(&self.tr, &err);
        if self.notice.as_ref() != Some(&message) {
            self.notice = Some(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use patmos_core::{Position, Step};
    use patmos_library::{Item, ItemId, SongId};

    use super::{
        AutoView, auto_redraw_in, auto_view, format_auto_left, format_slide_duration,
        item_timing_scope, logged_row, tightest_max_lines,
    };
    use crate::i18n::Tr;

    #[test]
    fn an_item_uses_its_own_timing_only_with_its_own_arrangement() {
        let song = SongId(1);
        let id = ItemId(3);
        let shared = Item {
            id,
            song,
            version: None,
            arrangement: None,
        };
        assert_eq!(item_timing_scope(&shared), (song, None));
        let owned = Item {
            arrangement: Some(vec![Step::Section(0)]),
            ..shared
        };
        assert_eq!(item_timing_scope(&owned), (song, Some(id)));
        let empty = Item {
            arrangement: Some(vec![]),
            ..owned
        };
        assert_eq!(item_timing_scope(&empty), (song, Some(id)));
    }

    #[test]
    fn the_song_timing_keeps_slides_for_the_most_split_template() {
        assert_eq!(tightest_max_lines(4, &[]), 4);
        assert_eq!(tightest_max_lines(4, &[8, 2]), 2);
        assert_eq!(tightest_max_lines(2, &[8]), 2);
    }

    #[test]
    fn a_detour_logs_the_row_it_returns_to() {
        assert_eq!(logged_row(Position::Row(2)), 2);
        assert_eq!(
            logged_row(Position::Detour {
                section: 1,
                slide: 0,
                left: 4,
            }),
            4
        );
    }

    #[test]
    fn the_strip_waits_without_timing_and_shows_the_fraction_left() {
        assert_eq!(auto_view(false, None, None), AutoView::Off);
        assert_eq!(auto_view(true, None, None), AutoView::Waiting);
        assert_eq!(
            auto_view(
                true,
                Some(Duration::from_millis(250)),
                Some(Duration::from_millis(1000)),
            ),
            AutoView::Remaining(0.25)
        );
        assert_eq!(
            auto_view(
                true,
                Some(Duration::ZERO),
                Some(Duration::from_millis(1000))
            ),
            AutoView::Remaining(0.0)
        );
    }

    #[test]
    fn slide_durations_use_the_catalog_decimal() {
        let pt = Tr::new("pt-BR");
        assert_eq!(format_slide_duration(&pt, 1_000), "1 s");
        assert_eq!(format_slide_duration(&pt, 1_500), "1,5 s");
        assert_eq!(format_slide_duration(&pt, 300), "0,3 s");
        assert_eq!(format_auto_left(&pt, 6_000), "Auto · 6 s");
        assert_eq!(format_auto_left(&pt, 5_300), "Auto · 6 s");
        assert_eq!(format_auto_left(&pt, 1), "Auto · 1 s");
        assert_eq!(pt.t("monitor-auto-waiting"), "Auto aguardando · aperte →");
        assert_eq!(pt.t("monitor-frozen"), "Congelado · F5");
        assert_eq!(
            pt.t_args("monitor-background", &[("name", "Montanhas".to_owned())]),
            "Fundo: Montanhas"
        );
        assert_eq!(pt.t("auto"), "Auto");
        assert_eq!(pt.t("key-auto"), "A");

        let en = Tr::new("en");
        assert_eq!(format_slide_duration(&en, 1_500), "1.5 s");
        assert_eq!(format_slide_duration(&en, 1_000), "1 s");
        assert_eq!(format_auto_left(&en, 6_000), "Auto · 6 s");
        assert_eq!(en.t("monitor-auto-waiting"), "Auto waiting · press →");
        assert_eq!(en.t("monitor-frozen"), "Frozen · F5");
        assert_eq!(
            en.t_args("monitor-background", &[("name", "Mountains".to_owned())]),
            "Background: Mountains"
        );
    }

    #[test]
    fn auto_redraws_at_the_next_second_the_bar_or_the_slide_whichever_is_first() {
        use std::time::Duration;
        let ms = Duration::from_millis;
        assert_eq!(auto_redraw_in(ms(5_100)), ms(100));
        assert_eq!(auto_redraw_in(ms(5_600)), ms(250));
        assert_eq!(auto_redraw_in(ms(5_000)), ms(250));
        assert_eq!(auto_redraw_in(ms(40)), ms(40));
    }
}
