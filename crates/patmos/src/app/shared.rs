//! Output state shared by the operator window and the output viewport.
//!
//! The lock is held only to apply a command or copy the state, never while drawing.
//! Video handles stay on `App`. Only their textures are here, so the deferred output
//! viewport reads textures and nothing else.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{OnAir, OnAirSet};
use patmos_core::auto_mode::AutoMode;
use patmos_core::{Fade, FrameStats, OutputState, Playback};
use patmos_library::ItemId;

use crate::session::{RestoredLive, Selection};

use super::Shown;
use super::live::{DeckPlayback, Live, VideoCommand};
pub(in crate::app) struct Shared {
    /// `None` when nothing is live. The output is then black.
    pub(in crate::app) live: Option<Live>,
    /// Frames for live video items, keyed by the run-order id. A texture outlives its handle
    /// until the picture fade that leaves that item has ended.
    pub(in crate::app) video_frames: HashMap<i64, egui::TextureHandle>,
    /// Drained each frame. Nothing pushes a command yet except tests.
    pub(in crate::app) video_commands: Vec<VideoCommand>,
    pub(in crate::app) fade: Fade,
    /// Input time of the newest output change that has not been painted yet.
    pub(in crate::app) pending: Option<Instant>,
    /// Frame times recorded by the output viewport.
    pub(in crate::app) stats: FrameStats,
    pub(in crate::app) last_delay: Option<Duration>,
    pub(in crate::app) monitor: usize,
    /// Milliseconds of one lyric-fade leg. Copied from `ui_lyric_fade_ms`. Zero cuts.
    pub(in crate::app) lyric_fade_ms: u32,
    /// The Telas page is showing a test pattern on the output. Not saved.
    pub(in crate::app) test_pattern: bool,
    /// The output's real size in pixels, once that viewport has reported one.
    pub(in crate::app) output_size: Option<[u32; 2]>,
    /// Command keys are ignored while the operator is typing or a modal is open.
    pub(in crate::app) keys_blocked: bool,
    /// Position or clear flags changed in either window and have not been saved yet.
    pub(in crate::app) state_dirty: bool,
    /// Not saved. A restart starts stopped; `--start-auto` arms the recovered live item.
    pub(in crate::app) auto: AutoMode,
    /// A playback command ran and the phone snapshot has not been published for it yet.
    pub(in crate::app) remote_dirty: bool,
    /// Announcements on air. Not saved: a restart starts with none. Drawn by the output window
    /// and the live monitor over whatever is shown, a frozen output included.
    pub(in crate::app) on_air: OnAirSet,
    /// F5: the output keeps showing what it shows. `live` still takes every command, so the
    /// operator, the phone and section autoplay go on as usual, but [`retarget`] publishes
    /// nothing until [`set_frozen`] lifts it. Saved by the operator window (`ui_frozen`).
    /// Preto is the exception: it still blacks the wall, and a second press puts [`Self::held`]
    /// back.
    pub(in crate::app) frozen: bool,
    /// The picture Congelar holds, with Preto off. Lifting Preto while frozen shows this.
    pub(in crate::app) held: OutputState,
    /// Preto with nothing live. The wall is already black; this hides an announcement on air.
    pub(in crate::app) idle_black: bool,
    /// Something was put on air while black: the notice bar says how to see it.
    pub(in crate::app) black_waiting: bool,
    /// A section autoplay is running (set by the operator window each frame). While it is, the
    /// Auto toggle of either window stops it instead of starting the slide clock.
    pub(in crate::app) section_autoplay: bool,
    /// An Auto toggle asked to stop the running section autoplay. The operator window takes it.
    pub(in crate::app) stop_section_autoplay: bool,
    /// F7 on the output window. The operator window owns the viewport and applies this.
    /// Not saved.
    pub(in crate::app) toggle_projection: bool,
    /// F8 on the output window. The operator window owns the undo stack and applies this.
    /// Not saved.
    pub(in crate::app) reset_show: bool,
    /// The output's last frame asked for the next one (a fade, or the fundo animado moving),
    /// so a long wait before the next frame is a stall the operator can see.
    pub(in crate::app) output_awake: bool,
    /// The output window's last full pass. The operator window reads it to notice a stalled
    /// projector ([`super::output_watch`]).
    pub(in crate::app) output_painted_at: Option<Instant>,
}

pub(in crate::app) fn with_shared<R>(
    shared: &Mutex<Shared>,
    f: impl FnOnce(&mut Shared) -> R,
) -> R {
    f(&mut lock_shared(shared))
}

pub(in crate::app) fn current_output(shared: &Shared) -> OutputState {
    shared
        .live
        .as_ref()
        .map(Live::output)
        .unwrap_or(OutputState::Black)
}

/// True when Preto is on: a live item is blacked, or nothing is live and [`Shared::idle_black`].
pub(in crate::app) fn output_blacked(shared: &Shared) -> bool {
    shared.idle_black || shared.live.as_ref().is_some_and(|live| live.clear().black)
}

/// A live item, an announcement, or a frozen picture the wall is still holding.
pub(in crate::app) fn anything_on_output(shared: &Shared) -> bool {
    shared.live.is_some()
        || !shared.on_air.is_empty()
        || (shared.frozen && shared.held != OutputState::Black)
}

/// The picture Congelar holds: what the live item would show with Preto off.
pub(in crate::app) fn picture_without_preto(shared: &Shared) -> OutputState {
    shared
        .live
        .as_ref()
        .map(Live::picture)
        .unwrap_or(OutputState::Black)
}

/// Preto with nothing live lasts only while something is still on the output.
pub(in crate::app) fn drop_idle_black_if_empty(shared: &mut Shared) {
    if !anything_on_output(shared) {
        shared.idle_black = false;
    }
}

/// Publishes a new picture on the output, crossfading to it. While [`Shared::frozen`] it does
/// nothing: the output keeps its picture and [`set_frozen`] publishes what `live` shows by then,
/// so a later ask of the same kind replaces an earlier one.
pub(in crate::app) fn retarget(shared: &mut Shared, after: OutputState) {
    if shared.frozen {
        return;
    }
    publish_picture(shared, after);
}

/// Preto while Congelar is on: the wall still changes, and the freeze stays.
pub(in crate::app) fn retarget_black(shared: &mut Shared, after: OutputState) {
    publish_picture(shared, after);
}

fn publish_picture(shared: &mut Shared, after: OutputState) {
    let now = Instant::now();
    if !shared.fade.is_running(now) {
        shared.stats = FrameStats::new();
    }
    // `origin` is the same side `Fade::retarget` keeps, so the clock matches that pair.
    let from = shared.fade.origin(now);
    let duration = crate::output::fade_duration(&from, &after, shared.lyric_fade_ms);
    // A line change over a running line change goes on from the opacity on screen.
    let legs = shared.fade.is_running(now)
        && crate::output::lyric_pair(&shared.fade.from, &shared.fade.to)
        && crate::output::lyric_pair(&from, &after);
    shared.fade = if legs {
        shared.fade.retarget_legs(after, now, duration)
    } else {
        shared.fade.retarget(after, now, duration)
    };
    shared.pending = Some(now);
}

/// Freezes the output, or lifts the freeze and applies what was asked meanwhile (the picture
/// `live` shows now, as one crossfade). Returns whether the flag changed.
pub(in crate::app) fn set_frozen(shared: &mut Shared, frozen: bool) -> bool {
    if shared.frozen == frozen {
        return false;
    }
    shared.frozen = frozen;
    if frozen {
        shared.held = picture_without_preto(shared);
    } else {
        let held = current_output(shared);
        if shared.fade.to != held {
            retarget(shared, held);
        }
        shared.remote_dirty = true;
    }
    true
}

/// What the first frame shows. The fade is already settled on `output`, so nothing fades in.
///
/// `max_lines` is the restored song's template. The caller sets the template key before the
/// fade is settled. A restored video is paused at 0 by the window, not by this function.
pub(in crate::app) fn restored_start(
    restored: Option<RestoredLive>,
    max_lines: usize,
) -> (
    Option<ItemId>,
    Option<Selection>,
    Option<Shown>,
    Option<Live>,
    OutputState,
) {
    let Some(restored) = restored else {
        return (None, None, None, None, OutputState::Black);
    };
    match restored {
        RestoredLive::Song {
            item,
            song,
            arrangement,
            position,
            clear,
        } => {
            let Some(mut playback) = Playback::new(&song, &arrangement, max_lines) else {
                return (None, None, None, None, OutputState::Black);
            };
            playback.restore(position, clear);
            let output = playback.output();
            let rows = playback.rows().to_vec();
            let shown = Shown {
                song,
                arrangement,
                rows,
            };
            (
                Some(item),
                Some(match item.outside_song() {
                    Some(song) => Selection::Song(song),
                    None => Selection::Item(item),
                }),
                Some(shown),
                Some(Live::Song(playback)),
                output,
            )
        }
        RestoredLive::Deck {
            item,
            images,
            fits,
            index,
            black,
            looping,
            interval_ms,
        } => {
            let Some(playback) = DeckPlayback::at(item, images, index, black, looping, interval_ms)
            else {
                return (None, None, None, None, OutputState::Black);
            };
            let live = Live::Deck(playback.fitted(fits));
            let output = live.output();
            (
                Some(item),
                Some(Selection::Item(item)),
                None,
                Some(live),
                output,
            )
        }
    }
}

/// An empty [`Shared`] for tests.
#[cfg(test)]
pub(in crate::app) fn test_shared() -> Shared {
    Shared {
        live: None,
        video_frames: HashMap::new(),
        video_commands: Vec::new(),
        fade: settled_output(OutputState::Black, Instant::now()),
        pending: None,
        stats: FrameStats::new(),
        last_delay: None,
        monitor: 1,
        lyric_fade_ms: super::ui_state::DEFAULT_LYRIC_FADE_MS,
        test_pattern: false,
        output_size: None,
        keys_blocked: false,
        state_dirty: false,
        auto: AutoMode::new(),
        remote_dirty: false,
        on_air: OnAirSet::new(),
        frozen: false,
        held: OutputState::Black,
        idle_black: false,
        black_waiting: false,
        section_autoplay: false,
        stop_section_autoplay: false,
        toggle_projection: false,
        reset_show: false,
        output_painted_at: None,
        output_awake: false,
    }
}

/// A finished fade already showing `state`, so the first paint is that picture and not a fade
/// from black.
pub(in crate::app) fn settled_output(state: OutputState, now: Instant) -> Fade {
    Fade::settled(state, now.checked_sub(Fade::DURATION).unwrap_or(now))
}

fn lock_shared(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Removes the announcements whose time is up and returns what is still on air, asking the
/// windows in `viewports` to redraw ([`request_on_air_repaint`]).
pub(in crate::app) fn on_air_frame(
    shared: &Mutex<Shared>,
    ctx: &egui::Context,
    viewports: &[egui::ViewportId],
    now: Instant,
) -> Vec<OnAir> {
    let on_air = with_shared(shared, |shared| {
        shared.on_air.expire(now);
        drop_idle_black_if_empty(shared);
        shared.on_air.clone()
    });
    request_on_air_repaint(ctx, viewports, &on_air, now);
    on_air.entries().to_vec()
}

/// Asks `viewports` to redraw for what is on air: every frame while a text scrolls, else when
/// the next timed one ends.
pub(in crate::app) fn request_on_air_repaint(
    ctx: &egui::Context,
    viewports: &[egui::ViewportId],
    on_air: &OnAirSet,
    now: Instant,
) {
    let motion = on_air.has_motion();
    let next = on_air.next_expiry(now);
    for viewport in viewports {
        if motion {
            ctx.request_repaint_of(*viewport);
        } else if let Some(wait) = next {
            ctx.request_repaint_after_for(wait, *viewport);
        }
    }
}

#[cfg(test)]
mod freeze_tests {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use eframe::egui;
    use patmos_core::{Command, OutputState, Playback, Song};

    use super::super::auto_mode::toggle_auto;
    use super::super::keys::{apply_auto_step, apply_command};
    use super::super::live::{DeckPlayback, Live};
    use super::super::section_autoplay::{Run, Settings, Step, Tick};
    use super::super::show_live;
    use super::{Shared, current_output, set_frozen, test_shared};
    use patmos_library::{ItemId, MediaId};

    const SONG: &str = "Um\nDois\n\nTres\nQuatro\n\nCinco\nSeis\n\nSete\nOito";

    fn song_live() -> Live {
        let song = Song::from_pasted("Graça", SONG);
        Live::Song(Playback::new(&song, &song.arrangement, 2).expect("rows"))
    }

    fn shared_with(live: Live) -> Mutex<Shared> {
        let mut shared = test_shared();
        shared.fade = super::settled_output(live.output(), Instant::now());
        shared.live = Some(live);
        Mutex::new(shared)
    }

    fn on_output(shared: &Mutex<Shared>) -> OutputState {
        shared.lock().unwrap().fade.to.clone()
    }

    fn model(shared: &Mutex<Shared>) -> OutputState {
        current_output(&shared.lock().unwrap())
    }

    fn freeze(shared: &Mutex<Shared>, on: bool) {
        assert!(set_frozen(&mut shared.lock().unwrap(), on));
    }

    #[test]
    fn a_frozen_output_publishes_nothing_for_any_command() {
        let ctx = egui::Context::default();
        let id = egui::ViewportId::ROOT;
        let shared = shared_with(song_live());
        let before = on_output(&shared);
        freeze(&shared, true);
        for command in [
            Command::Next,
            Command::Next,
            Command::Previous,
            Command::GoTo(2),
            Command::GoToSection(0),
            Command::ToggleClearText,
            Command::ToggleClearText,
            Command::ToggleClearBackground,
            Command::ToggleClearBackground,
            Command::Next,
        ] {
            apply_command(&shared, command, &ctx, id);
            assert_eq!(on_output(&shared), before, "{command:?}");
            assert!(shared.lock().unwrap().pending.is_none(), "{command:?}");
        }
        // The model moved on: the operator's state is live, only the picture is held.
        assert_ne!(model(&shared), on_output(&shared));
        // Preto is the exception: the wall goes black at once, and a second press
        // gives the held picture back, still frozen.
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        assert_eq!(on_output(&shared), OutputState::Black);
        assert!(shared.lock().unwrap().frozen);
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        assert_eq!(on_output(&shared), before);
        assert!(shared.lock().unwrap().frozen);
    }

    #[test]
    fn going_live_ending_and_a_new_item_are_held_too() {
        let ctx = egui::Context::default();
        let id = egui::ViewportId::ROOT;
        let shared = shared_with(song_live());
        let before = on_output(&shared);
        freeze(&shared, true);
        let deck = DeckPlayback::at(
            ItemId(9),
            vec![MediaId(1), MediaId(2)],
            0,
            false,
            false,
            Some(1_000),
        )
        .expect("images");
        show_live(&shared, Live::Deck(deck), &ctx, id);
        assert_eq!(on_output(&shared), before);
        // Auto mode's step goes the same way.
        assert!(apply_auto_step(&shared, &ctx, id));
        assert_eq!(on_output(&shared), before);
        // A video file ending, a background change, taking the item off: every path ends in
        // `retarget`, which holds.
        super::retarget(&mut shared.lock().unwrap(), OutputState::Black);
        assert_eq!(on_output(&shared), before);
    }

    #[test]
    fn the_unfreeze_applies_what_was_asked_and_a_later_ask_replaces_an_earlier_one() {
        let ctx = egui::Context::default();
        let id = egui::ViewportId::ROOT;
        let shared = shared_with(song_live());
        let first = on_output(&shared);
        freeze(&shared, true);
        apply_command(&shared, Command::Next, &ctx, id);
        apply_command(&shared, Command::Next, &ctx, id);
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        assert_eq!(on_output(&shared), first);
        freeze(&shared, false);
        let after = on_output(&shared);
        assert_ne!(after, first);
        assert_eq!(
            after,
            model(&shared),
            "the second Next, not black, is shown"
        );
        assert!(shared.lock().unwrap().pending.is_some());

        // Asks that cancel out leave nothing to publish.
        let shared = shared_with(song_live());
        freeze(&shared, true);
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        apply_command(&shared, Command::ToggleBlack, &ctx, id);
        freeze(&shared, false);
        assert_eq!(on_output(&shared), model(&shared));
    }

    #[test]
    fn freezing_twice_or_thawing_twice_changes_nothing() {
        let shared = shared_with(song_live());
        assert!(!set_frozen(&mut shared.lock().unwrap(), false));
        freeze(&shared, true);
        assert!(!set_frozen(&mut shared.lock().unwrap(), true));
        freeze(&shared, false);
    }

    #[test]
    fn an_announcement_still_goes_on_air_and_stops_while_frozen() {
        // `on_air` is not part of the picture: the freeze never touches it.
        let shared = shared_with(song_live());
        freeze(&shared, true);
        let mut guard = shared.lock().unwrap();
        let key = guard.on_air.publish(
            1,
            "Aviso",
            "Culto agora",
            patmos_core::announce::AnnouncePos::Bottom,
            patmos_core::announce::AnnounceMotion::Still,
            None,
            Instant::now(),
        );
        assert!(key.is_some());
        assert_eq!(guard.on_air.entries().len(), 1);
        assert!(guard.on_air.stop_all());
        assert!(guard.on_air.entries().is_empty());
    }

    #[test]
    fn a_section_autoplay_step_is_held_while_frozen_and_applied_at_the_unfreeze() {
        // D13: the autoplay's tick goes through the normal go-live path, so it is held.
        let ctx = egui::Context::default();
        let id = egui::ViewportId::ROOT;
        let shared = shared_with(song_live());
        let shown = on_output(&shared);
        let t0 = Instant::now();
        let steps = vec![Step::Image(ItemId(2)), Step::Image(ItemId(3))];
        let (mut run, _) = Run::start(ItemId(1), steps, Settings::default(), t0).unwrap();
        freeze(&shared, true);
        let Tick::Show(step) = run.tick(t0 + Duration::from_secs(10), false) else {
            panic!("the clock keeps running while frozen");
        };
        let deck =
            DeckPlayback::at(step.item(), vec![MediaId(3)], 0, false, false, None).expect("images");
        show_live(&shared, Live::Deck(deck), &ctx, id);
        assert_eq!(on_output(&shared), shown, "held");
        freeze(&shared, false);
        assert_eq!(on_output(&shared), model(&shared));
        assert_ne!(on_output(&shared), shown);
    }

    #[test]
    fn the_auto_toggle_stops_a_running_section_autoplay_and_does_nothing_else() {
        let shared = shared_with(song_live());
        // No autoplay: A starts the slide clock, as before.
        assert!(toggle_auto(&shared, Instant::now()));
        assert!(shared.lock().unwrap().auto.is_running());
        assert!(!shared.lock().unwrap().stop_section_autoplay);
        assert!(toggle_auto(&shared, Instant::now()));
        assert!(!shared.lock().unwrap().auto.is_running());

        // A section autoplay on: the press asks to stop it and leaves the clock alone.
        shared.lock().unwrap().section_autoplay = true;
        assert!(toggle_auto(&shared, Instant::now()));
        assert!(shared.lock().unwrap().stop_section_autoplay);
        assert!(!shared.lock().unwrap().auto.is_running());
    }
}

#[cfg(test)]
mod lyric_fade_tests {
    use std::time::{Duration, Instant};

    use patmos_core::{BackgroundKey, Fade, OutputState, TemplateKey};

    use super::{retarget, settled_output, test_shared};

    fn show(text: &str, background: Option<BackgroundKey>) -> OutputState {
        OutputState::Show {
            text: Some(text.to_owned()),
            background,
            template: TemplateKey(0),
        }
    }

    fn text_of(state: &OutputState) -> Option<&str> {
        match state {
            OutputState::Show { text, .. } => text.as_deref(),
            _ => None,
        }
    }

    #[test]
    fn retarget_times_a_lyric_change_as_two_legs_and_does_not_keep_a_third_text() {
        let key = Some(BackgroundKey(4));
        let mut shared = test_shared();
        shared.lyric_fade_ms = 2_000;
        shared.fade = settled_output(show("one", key), Instant::now());

        retarget(&mut shared, show("two", key));
        assert_eq!(shared.fade.duration, Duration::from_millis(4_000));
        assert_eq!(text_of(&shared.fade.from), Some("one"));
        assert_eq!(text_of(&shared.fade.to), Some("two"));

        retarget(&mut shared, show("three", key));
        assert_eq!(text_of(&shared.fade.from), Some("one"));
        assert_eq!(text_of(&shared.fade.to), Some("three"));
        assert_ne!(text_of(&shared.fade.from), Some("two"));
        assert_ne!(text_of(&shared.fade.to), Some("two"));
        assert_eq!(shared.fade.duration, Duration::from_millis(4_000));

        shared.lyric_fade_ms = 0;
        retarget(&mut shared, show("four", key));
        assert_eq!(shared.fade.duration, Duration::ZERO);
        assert!(!shared.fade.is_running(Instant::now()));
        assert_eq!(shared.fade.progress(Instant::now()), 1.0);
        assert_eq!(text_of(&shared.fade.to), Some("four"));
        assert_ne!(text_of(&shared.fade.from), Some("two"));
        assert_ne!(text_of(&shared.fade.to), Some("three"));

        shared.lyric_fade_ms = 50;
        retarget(&mut shared, OutputState::Black);
        assert_eq!(
            shared.fade.duration,
            Fade::DURATION,
            "a picture change keeps the 300 ms crossfade"
        );
    }
}
