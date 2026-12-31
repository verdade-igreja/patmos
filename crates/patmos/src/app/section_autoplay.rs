//! Section autoplay: a section's images, videos and decks shown one after the other.
//!
//! [`Settings`] are saved per section as JSON (`section_auto`). [`Run`] is the pure
//! clock: it takes the instant and whether the live video ended, and says what to show next. The
//! application (see `PatmosApp::drive_section_autoplay`) shows each [`Step`] live, so a fake clock
//! tests the order, deck paging, video end, loop and stop without a window.
//!
//! Per D9: each image of a deck stays the section's seconds, an image uses the section's
//! seconds, and a video plays to its end.

use std::time::{Duration, Instant};

use eframe::egui;
use patmos_library::{ItemId, RunItem, VideoEnd};
use serde::{Deserialize, Serialize};

use super::live::Live;
use super::shared::{current_output, with_shared};
use super::{PatmosApp, lock_library};

/// Seconds per item before the operator chooses.
pub(in crate::app) const DEFAULT_SECS: u32 = 10;
pub(in crate::app) const MIN_SECS: u32 = 1;
pub(in crate::app) const MAX_SECS: u32 = 3600;

/// How one item gives way to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::app) enum Transition {
    /// The picture changes at once.
    Cut,
    /// The output's own fade. Libraries stored "slide" for a transition that was never drawn.
    #[default]
    #[serde(alias = "slide")]
    Fade,
}

/// What the section's gear menu holds. Saved as JSON on the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::app) struct Settings {
    pub secs: u32,
    /// At the end: start again (`true`) or stop (`false`).
    #[serde(rename = "loop")]
    pub looping: bool,
    pub transition: Transition,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            secs: DEFAULT_SECS,
            looping: false,
            transition: Transition::default(),
        }
    }
}

impl Settings {
    /// Reads the stored JSON. Nothing stored, or text that does not parse, is the defaults.
    pub(in crate::app) fn parse(stored: Option<&str>) -> Self {
        let mut settings: Self = stored
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        settings.secs = settings.secs.clamp(MIN_SECS, MAX_SECS);
        settings
    }

    pub(in crate::app) fn to_json(self) -> String {
        serde_json::to_string(&self).unwrap_or_else(|_| "{}".to_owned())
    }

    fn interval(self) -> Duration {
        Duration::from_secs(u64::from(self.secs.clamp(MIN_SECS, MAX_SECS)))
    }
}

/// One thing to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Step {
    /// An image item.
    Image(ItemId),
    /// One image of a deck, by index.
    DeckImage { item: ItemId, index: usize },
    /// A video. `until_end` is false for a video set to loop, which never ends: it then stays
    /// the section's seconds like an image.
    Video { item: ItemId, until_end: bool },
}

impl Step {
    pub(in crate::app) fn item(self) -> ItemId {
        match self {
            Self::Image(item) | Self::DeckImage { item, .. } | Self::Video { item, .. } => item,
        }
    }
}

/// The steps of the section whose header is `header`: its images, videos and decks, in order,
/// a deck as one step per image. Songs and announcements are skipped, a deck with no image
/// too. Empty when `header` is not a section.
pub(in crate::app) fn steps_of(items: &[RunItem], header: ItemId) -> Vec<Step> {
    let Some(start) = items.iter().position(|item| item.id() == header) else {
        return Vec::new();
    };
    if !matches!(items[start], RunItem::Section(_)) {
        return Vec::new();
    }
    let mut steps = Vec::new();
    for item in &items[start + 1..] {
        match item {
            RunItem::Section(_) => break,
            RunItem::Image(image) => steps.push(Step::Image(image.id)),
            RunItem::Video(video) => steps.push(Step::Video {
                item: video.id,
                until_end: video.end != VideoEnd::Loop,
            }),
            RunItem::Deck(deck) => {
                steps.extend((0..deck.images.len()).map(|index| Step::DeckImage {
                    item: deck.id,
                    index,
                }));
            }
            RunItem::Song(_) | RunItem::Announcement(_) => {}
        }
    }
    steps
}

/// What the clock asks for at an instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Tick {
    /// Nothing yet.
    Idle,
    /// Show this step now.
    Show(Step),
    /// The end was reached and the section does not loop. The run is over.
    Finished,
}

/// A running autoplay: which section, where it is and when the step on screen ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct Run {
    pub header: ItemId,
    steps: Vec<Step>,
    settings: Settings,
    at: usize,
    shown: Instant,
}

impl Run {
    /// Starts at the first step, shown at `now`. `None` when the section has nothing to show.
    pub(in crate::app) fn start(
        header: ItemId,
        steps: Vec<Step>,
        settings: Settings,
        now: Instant,
    ) -> Option<(Self, Step)> {
        let first = *steps.first()?;
        Some((
            Self {
                header,
                steps,
                settings,
                at: 0,
                shown: now,
            },
            first,
        ))
    }

    pub(in crate::app) fn settings(&self) -> Settings {
        self.settings
    }

    /// The step on screen.
    pub(in crate::app) fn current(&self) -> Step {
        self.steps[self.at]
    }

    /// Takes new settings while running: the next step uses them, the one on screen keeps its
    /// own start.
    pub(in crate::app) fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
    }

    /// When the step on screen ends by itself, or `None` while a video plays to its end.
    pub(in crate::app) fn deadline(&self) -> Option<Instant> {
        match self.current() {
            Step::Video {
                until_end: true, ..
            } => None,
            _ => Some(self.shown + self.settings.interval()),
        }
    }

    /// Advances when the step on screen is over: its time is up, or the video ended.
    pub(in crate::app) fn tick(&mut self, now: Instant, video_ended: bool) -> Tick {
        let over = match self.current() {
            Step::Video {
                until_end: true, ..
            } => video_ended,
            _ => now >= self.shown + self.settings.interval(),
        };
        if !over {
            return Tick::Idle;
        }
        let next = if self.at + 1 < self.steps.len() {
            self.at + 1
        } else if self.settings.looping {
            0
        } else {
            return Tick::Finished;
        };
        self.at = next;
        self.shown = now;
        Tick::Show(self.steps[next])
    }
}

/// What the gear menu changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Patch {
    Secs(u32),
    Looping(bool),
    Transition(Transition),
}

impl Patch {
    pub(in crate::app) fn apply(self, mut settings: Settings) -> Settings {
        match self {
            Self::Secs(secs) => settings.secs = secs.clamp(MIN_SECS, MAX_SECS),
            Self::Looping(looping) => settings.looping = looping,
            Self::Transition(transition) => settings.transition = transition,
        }
        settings
    }
}

/// The autoplay on, and the item it last put on the output (to tell a manual go-live).
pub(in crate::app) struct Running {
    pub run: Run,
    /// The item on the output right after the autoplay's own last show.
    pub expected: Option<ItemId>,
}

/// Puts `run` in the one slot there is: an autoplay already on is dropped (one at a time).
pub(in crate::app) fn install(slot: &mut Option<Running>, run: Run) {
    *slot = Some(Running {
        run,
        expected: None,
    });
}

/// The operator put something else on the output (or took it off) since the autoplay's last
/// show: the autoplay must stop.
pub(in crate::app) fn manual_go_live(expected: Option<ItemId>, live: Option<ItemId>) -> bool {
    expected.is_some() && expected != live
}

impl PatmosApp {
    /// The saved settings of a section.
    pub(in crate::app) fn section_settings(&self, header: ItemId) -> Settings {
        let stored = self.items.iter().find_map(|item| match item {
            RunItem::Section(section) if section.id == header => section.auto.as_deref(),
            _ => None,
        });
        Settings::parse(stored)
    }

    /// Whether the autoplay of this section is on.
    pub(in crate::app) fn section_autoplay_on(&self, header: ItemId) -> bool {
        self.section_auto
            .as_ref()
            .is_some_and(|running| running.run.header == header)
    }

    /// How many steps the section's autoplay would show.
    pub(in crate::app) fn section_autoplay_steps(&self, header: ItemId) -> usize {
        steps_of(&self.items, header).len()
    }

    /// Saves one change of a section's settings, at once. A running autoplay of that section
    /// takes it for its next step. Works while the run order is locked.
    pub(in crate::app) fn patch_section_auto(&mut self, header: ItemId, patch: Patch) {
        let settings = patch.apply(self.section_settings(header));
        self.remember_run();
        let saved = lock_library(&self.library).set_section_auto(header, Some(&settings.to_json()));
        if saved.is_err() {
            self.forget_run();
        }
        match saved {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice = Some(super::library_notice(&self.tr, &err));
                }
                if let Some(running) = self.section_auto.as_mut()
                    && running.run.header == header
                {
                    running.run.set_settings(settings);
                }
            }
            Err(err) => self.notice = Some(super::library_notice(&self.tr, &err)),
        }
    }

    /// "Iniciar autoplay". One at a time: another section's autoplay stops first.
    pub(in crate::app) fn start_section_autoplay(&mut self, header: ItemId, ctx: &egui::Context) {
        if self.recording.is_some() {
            return;
        }
        let settings = self.section_settings(header);
        let steps = steps_of(&self.items, header);
        let Some((run, first)) = Run::start(header, steps, settings, Instant::now()) else {
            self.section_auto = None;
            self.notice = Some(self.tr.t("auto-section-empty"));
            return;
        };
        install(&mut self.section_auto, run);
        self.show_autoplay_step(first, settings.transition, ctx);
        ctx.request_repaint();
    }

    /// "Parar autoplay". The item on the output stays.
    pub(in crate::app) fn stop_section_autoplay(&mut self, ctx: &egui::Context) {
        if self.section_auto.take().is_some() {
            ctx.request_repaint();
        }
    }

    /// Puts one step on the output as if the operator had clicked it, and remembers which item
    /// is then live. If the item could not go live, the autoplay stops.
    fn show_autoplay_step(&mut self, step: Step, transition: Transition, ctx: &egui::Context) {
        let item = step.item();
        match step {
            Step::Video { .. } => {
                if self.live == Some(item) && self.live_videos.has_player(item) {
                    // The same video again (a section of one video that loops): play it again.
                    super::live_video::push_video_command(
                        &self.shared,
                        super::live::VideoCommand::Restart,
                    );
                } else {
                    self.go_live(item, 0, ctx);
                }
            }
            Step::Image(_) => self.go_live(item, 0, ctx),
            Step::DeckImage { index, .. } => self.go_live(item, index, ctx),
        }
        if transition == Transition::Cut {
            // The output's fade is settled on what it is going to show: no fade. A frozen
            // output keeps its picture: the step is held like any other ask (D13).
            with_shared(&self.shared, |shared| {
                if shared.frozen {
                    return;
                }
                let now = Instant::now();
                let after = current_output(shared);
                shared.fade = patmos_core::Fade::settled(after, now);
            });
            ctx.request_repaint_of(self.output_id);
        }
        let live = self.live;
        match self.section_auto.as_mut() {
            Some(running) if live == Some(item) => running.expected = live,
            _ => self.section_auto = None,
        }
    }

    /// One step of the clock, once per operator frame. Stops when the operator put something
    /// else on the output, when the item left the run order, and at the end of a section that
    /// does not loop. Schedules the repaint for the moment the item on screen ends.
    pub(in crate::app) fn drive_section_autoplay(&mut self, ctx: &egui::Context) {
        // The Auto toggle (A, the bar's button, the output window) stops a running autoplay.
        let stop = with_shared(&self.shared, |shared| {
            std::mem::take(&mut shared.stop_section_autoplay)
        });
        if stop {
            self.stop_section_autoplay(ctx);
        }
        let on = self.section_auto.is_some();
        with_shared(&self.shared, |shared| shared.section_autoplay = on);
        let Some(running) = self.section_auto.as_ref() else {
            return;
        };
        let header = running.run.header;
        let gone = !self.items.iter().any(|item| item.id() == header);
        if self.recording.is_some() || gone || manual_go_live(running.expected, self.live) {
            self.section_auto = None;
            ctx.request_repaint();
            return;
        }
        let now = Instant::now();
        let ended = self.live_video_ended();
        let Some(running) = self.section_auto.as_mut() else {
            return;
        };
        match running.run.tick(now, ended) {
            Tick::Idle => {}
            Tick::Finished => {
                self.section_auto = None;
                ctx.request_repaint();
                return;
            }
            Tick::Show(step) => {
                let transition = running.run.settings().transition;
                self.show_autoplay_step(step, transition, ctx);
            }
        }
        if let Some(running) = self.section_auto.as_ref() {
            // A video that plays to its end is polled; the others wake at their deadline.
            match running.run.deadline() {
                Some(deadline) => {
                    ctx.request_repaint_after(deadline.saturating_duration_since(now))
                }
                None => ctx.request_repaint_after(Duration::from_millis(100)),
            }
        }
    }

    /// The live item is a video that reached its end.
    fn live_video_ended(&self) -> bool {
        with_shared(&self.shared, |shared| {
            matches!(&shared.live, Some(Live::Video { ended: true, .. }))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use patmos_library::{DeckItem, ImageItem, MediaId, SectionItem, VideoItem};

    fn section(id: i64) -> RunItem {
        RunItem::Section(SectionItem {
            id: ItemId(id),
            name: "S".into(),
            auto: None,
            special: false,
            fixed: false,
        })
    }

    fn image(id: i64) -> RunItem {
        RunItem::Image(ImageItem {
            id: ItemId(id),
            media: MediaId(id),
        })
    }

    fn video(id: i64, end: VideoEnd) -> RunItem {
        RunItem::Video(VideoItem {
            id: ItemId(id),
            media: MediaId(id),
            end,
            volume: 100,
        })
    }

    fn deck(id: i64, images: usize) -> RunItem {
        RunItem::Deck(DeckItem {
            id: ItemId(id),
            deck: patmos_library::DeckId(id),
            name: "D".into(),
            images: (0..images).map(|n| MediaId(100 + n as i64)).collect(),
            fits: Vec::new(),
            interval_ms: None,
            looping: false,
        })
    }

    fn run_of(settings: Settings, steps: Vec<Step>, now: Instant) -> Run {
        Run::start(ItemId(1), steps, settings, now).unwrap().0
    }

    fn secs(secs: u32, looping: bool) -> Settings {
        Settings {
            secs,
            looping,
            transition: Transition::Fade,
        }
    }

    #[test]
    fn steps_follow_the_run_order_up_to_the_next_section() {
        let items = vec![
            image(9),
            section(1),
            image(2),
            RunItem::Announcement(patmos_library::AnnouncementItem {
                id: ItemId(3),
                announcement: 1,
            }),
            deck(4, 3),
            video(5, VideoEnd::Hold),
            deck(6, 0),
            video(7, VideoEnd::Loop),
            section(8),
            image(10),
        ];
        assert_eq!(
            steps_of(&items, ItemId(1)),
            vec![
                Step::Image(ItemId(2)),
                Step::DeckImage {
                    item: ItemId(4),
                    index: 0
                },
                Step::DeckImage {
                    item: ItemId(4),
                    index: 1
                },
                Step::DeckImage {
                    item: ItemId(4),
                    index: 2
                },
                Step::Video {
                    item: ItemId(5),
                    until_end: true
                },
                Step::Video {
                    item: ItemId(7),
                    until_end: false
                },
            ]
        );
        // A loose item is not a section.
        assert!(steps_of(&items, ItemId(9)).is_empty());
        assert!(steps_of(&items, ItemId(404)).is_empty());
    }

    #[test]
    fn images_and_deck_pages_each_take_the_sections_seconds_in_order() {
        let t0 = Instant::now();
        let steps = vec![
            Step::Image(ItemId(2)),
            Step::DeckImage {
                item: ItemId(4),
                index: 0,
            },
            Step::DeckImage {
                item: ItemId(4),
                index: 1,
            },
        ];
        let mut run = run_of(secs(10, false), steps, t0);
        assert_eq!(run.current(), Step::Image(ItemId(2)));
        assert_eq!(run.deadline(), Some(t0 + Duration::from_secs(10)));
        assert_eq!(run.tick(t0 + Duration::from_secs(9), false), Tick::Idle);
        let t1 = t0 + Duration::from_secs(10);
        assert_eq!(
            run.tick(t1, false),
            Tick::Show(Step::DeckImage {
                item: ItemId(4),
                index: 0
            })
        );
        // The clock restarts at the moment of the change.
        assert_eq!(run.tick(t1 + Duration::from_secs(9), false), Tick::Idle);
        let t2 = t1 + Duration::from_secs(10);
        assert_eq!(
            run.tick(t2, false),
            Tick::Show(Step::DeckImage {
                item: ItemId(4),
                index: 1
            })
        );
        // At the end of a section that does not loop, it is over.
        assert_eq!(
            run.tick(t2 + Duration::from_secs(10), false),
            Tick::Finished
        );
    }

    #[test]
    fn a_video_plays_to_its_end_whatever_the_seconds() {
        let t0 = Instant::now();
        let steps = vec![
            Step::Video {
                item: ItemId(5),
                until_end: true,
            },
            Step::Image(ItemId(2)),
        ];
        let mut run = run_of(secs(5, false), steps, t0);
        assert_eq!(run.deadline(), None);
        assert_eq!(run.tick(t0 + Duration::from_secs(600), false), Tick::Idle);
        let ended = t0 + Duration::from_secs(601);
        assert_eq!(run.tick(ended, true), Tick::Show(Step::Image(ItemId(2))));
        assert_eq!(run.deadline(), Some(ended + Duration::from_secs(5)));
    }

    #[test]
    fn a_looping_video_takes_the_seconds_like_an_image() {
        let t0 = Instant::now();
        let steps = vec![
            Step::Video {
                item: ItemId(7),
                until_end: false,
            },
            Step::Image(ItemId(2)),
        ];
        let mut run = run_of(secs(5, false), steps, t0);
        assert_eq!(run.tick(t0 + Duration::from_secs(4), true), Tick::Idle);
        assert_eq!(
            run.tick(t0 + Duration::from_secs(5), false),
            Tick::Show(Step::Image(ItemId(2)))
        );
    }

    #[test]
    fn looping_starts_again_and_not_looping_stops() {
        let t0 = Instant::now();
        let steps = vec![Step::Image(ItemId(2)), Step::Image(ItemId(3))];
        let mut looping = run_of(secs(5, true), steps.clone(), t0);
        let mut now = t0;
        let mut shown = Vec::new();
        for _ in 0..5 {
            now += Duration::from_secs(5);
            if let Tick::Show(step) = looping.tick(now, false) {
                shown.push(step.item().0);
            }
        }
        assert_eq!(shown, vec![3, 2, 3, 2, 3]);
        let mut once = run_of(secs(5, false), steps, t0);
        assert_eq!(
            once.tick(t0 + Duration::from_secs(5), false),
            Tick::Show(Step::Image(ItemId(3)))
        );
        assert_eq!(
            once.tick(t0 + Duration::from_secs(10), false),
            Tick::Finished
        );
    }

    #[test]
    fn starting_another_section_replaces_the_one_that_runs() {
        let t0 = Instant::now();
        let steps = vec![Step::Image(ItemId(2))];
        let first = Run::start(ItemId(1), steps.clone(), Settings::default(), t0)
            .unwrap()
            .0;
        let second = Run::start(ItemId(8), steps, Settings::default(), t0)
            .unwrap()
            .0;
        let mut slot = None;
        install(&mut slot, first);
        assert_eq!(slot.as_ref().unwrap().run.header, ItemId(1));
        install(&mut slot, second);
        assert_eq!(slot.as_ref().unwrap().run.header, ItemId(8));
    }

    #[test]
    fn another_item_going_live_stops_the_autoplay() {
        // Nothing shown yet: nothing to compare with.
        assert!(!manual_go_live(None, Some(ItemId(5))));
        // Still the item the autoplay put on the output.
        assert!(!manual_go_live(Some(ItemId(2)), Some(ItemId(2))));
        // The operator sent another item, or took the output off.
        assert!(manual_go_live(Some(ItemId(2)), Some(ItemId(5))));
        assert!(manual_go_live(Some(ItemId(2)), None));
    }

    #[test]
    fn settings_come_back_after_a_restart() {
        let mut library = patmos_library::Library::open_in_memory().unwrap();
        let event = library.create_event("2026-12-04", "Culto").unwrap();
        let header = library.add_section(event, "Imagens", None).unwrap();
        let chosen = Settings {
            secs: 30,
            looping: true,
            transition: Transition::Cut,
        };
        library
            .set_section_auto(header, Some(&chosen.to_json()))
            .unwrap();
        // A restart reads the run order again and parses the stored text.
        let items = library.run_order(event).unwrap();
        let stored = match &items[0] {
            RunItem::Section(section) => section.auto.clone(),
            other => panic!("expected a section, got {other:?}"),
        };
        assert_eq!(Settings::parse(stored.as_deref()), chosen);
    }

    #[test]
    fn a_section_with_nothing_to_show_does_not_start() {
        assert!(Run::start(ItemId(1), Vec::new(), Settings::default(), Instant::now()).is_none());
    }

    #[test]
    fn new_seconds_apply_from_the_next_step() {
        let t0 = Instant::now();
        let steps = vec![Step::Image(ItemId(2)), Step::Image(ItemId(3))];
        let mut run = run_of(secs(10, false), steps, t0);
        run.set_settings(Patch::Secs(3).apply(run.settings()));
        // The step on screen was started at t0 and now ends at t0 + 3.
        assert_eq!(
            run.tick(t0 + Duration::from_secs(3), false),
            Tick::Show(Step::Image(ItemId(3)))
        );
    }

    #[test]
    fn settings_round_trip_and_bad_text_is_the_defaults() {
        let settings = Settings {
            secs: 30,
            looping: true,
            transition: Transition::Cut,
        };
        assert_eq!(Settings::parse(Some(&settings.to_json())), settings);
        assert_eq!(Settings::parse(None), Settings::default());
        assert_eq!(Settings::parse(Some("not json")), Settings::default());
        // Missing fields take the defaults. Seconds are kept in range.
        let partial = Settings::parse(Some(r#"{"loop":true,"secs":99999}"#));
        assert!(partial.looping);
        assert_eq!(partial.secs, MAX_SECS);
        assert_eq!(partial.transition, Transition::Fade);
    }

    #[test]
    fn a_stored_slide_transition_is_read_as_the_fade() {
        let stored = Settings::parse(Some(r#"{"secs":12,"loop":true,"transition":"slide"}"#));
        assert_eq!(stored.transition, Transition::Fade);
        assert_eq!(
            (stored.secs, stored.looping),
            (12, true),
            "the rest is kept"
        );
    }

    #[test]
    fn a_patch_changes_one_field_and_keeps_seconds_in_range() {
        let base = Settings::default();
        assert_eq!(Patch::Secs(0).apply(base).secs, MIN_SECS);
        assert!(Patch::Looping(true).apply(base).looping);
        assert_eq!(
            Patch::Transition(Transition::Cut).apply(base).transition,
            Transition::Cut
        );
        assert_eq!(Patch::Looping(true).apply(base).secs, base.secs);
    }
}
