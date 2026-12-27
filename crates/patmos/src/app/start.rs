//! The first steps of a new install (`view::start`): when they show, what counts as done, and what
//! each button does.

use eframe::egui;
use patmos_library::RunItem;

use super::ui_state::Start;
use super::view::{self, SettingsIntent, StartIntent};
use super::{PatmosApp, with_shared};

/// What the view borrows for one frame.
pub(in crate::app) struct StartData {
    screen: Option<String>,
    testing: bool,
    screen_done: bool,
    songs_done: bool,
}

impl StartData {
    pub(in crate::app) fn state(&self) -> view::StartState<'_> {
        view::StartState {
            screen: self.screen.as_deref(),
            testing: self.testing,
            screen_done: self.screen_done,
            songs_done: self.songs_done,
        }
    }
}

impl PatmosApp {
    /// Decides once, on the first start: only a library with no song and no item is new. Then the
    /// steps end by themselves when the run order has an item.
    pub(in crate::app) fn settle_start(&mut self) {
        let started = self
            .items
            .iter()
            .any(|item| !matches!(item, RunItem::Section(_)));
        self.ui.state.start = match self.ui.state.start {
            Start::Done => return,
            Start::Unknown if started || !self.summaries.is_empty() => Start::Done,
            Start::Unknown => Start::Open,
            Start::Open | Start::Seen if started => Start::Done,
            same => same,
        };
    }

    /// The steps are on screen: they are not over, and nothing covers the empty centre.
    pub(in crate::app) fn start_shown(&self) -> bool {
        matches!(self.ui.state.start, Start::Open | Start::Seen)
            && self.centre_open() == view::OpenItem::Nothing
            && self.recording.is_none()
            && !self.centre_covered()
    }

    pub(in crate::app) fn start_data(&self) -> Option<StartData> {
        if !self.start_shown() {
            return None;
        }
        Some(StartData {
            screen: self.church_screen_name(),
            testing: with_shared(&self.shared, |shared| shared.test_pattern),
            screen_done: self.ui.state.start == Start::Seen,
            songs_done: !self.summaries.is_empty(),
        })
    }

    pub(in crate::app) fn apply_start_intents(
        &mut self,
        intents: Vec<StartIntent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            match intent {
                StartIntent::Test => {
                    // The screen plugged in after Patmos opened was only offered until now.
                    if self.church_offer.is_some() {
                        self.use_offered_screen();
                    }
                    if !super::projection_shown(self.projection_toggles) {
                        self.toggle_projection();
                    }
                    self.apply_settings(ctx, vec![SettingsIntent::OutputTest(true)]);
                }
                StartIntent::Seen => {
                    self.apply_settings(ctx, vec![SettingsIntent::OutputTest(false)]);
                    self.ui.state.start = Start::Seen;
                }
                StartIntent::Screens => self.floating.open_topic(view::Topic::Output),
                StartIntent::Paste => self.open_new_song(),
                StartIntent::ImportFolder => self.import_picked_folder(),
                StartIntent::MakeRun => {
                    self.library_target = None;
                    self.floating.open_topic(view::Topic::Songs);
                }
                StartIntent::Emet => self.floating.open_topic(view::Topic::Emet),
                StartIntent::Skip => self.ui.state.start = Start::Done,
            }
        }
    }
}
