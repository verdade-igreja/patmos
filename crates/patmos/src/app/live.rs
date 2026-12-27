//! What is on the output: one song, one video item, one image of a deck, or a background alone.

use patmos_core::{
    BackgroundKey, Clear, Command, Encaixe, OutputState, Playback, Position, TemplateKey,
};
use patmos_library::{ItemId, MediaId, VideoEnd};

use crate::background::media_background_key;

/// One image of a deck on the output.
///
/// Next, Previous, GoTo and Black follow song rows. Every other command is ignored. At the last
/// image, Next does nothing. Auto mode is the path that wraps, and only when [`Self::looping`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct DeckPlayback {
    pub item: ItemId,
    pub images: Vec<MediaId>,
    /// How each image meets the frame, in the order of [`Self::images`].
    pub fits: Vec<Encaixe>,
    pub index: usize,
    pub black: bool,
    pub looping: bool,
    /// Every image lasts this long in auto mode. `None` means auto mode is unavailable.
    pub interval_ms: Option<u32>,
}

impl DeckPlayback {
    /// Starts at `index`, clamped to the last image. `None` when `images` is empty.
    pub(in crate::app) fn at(
        item: ItemId,
        images: Vec<MediaId>,
        index: usize,
        black: bool,
        looping: bool,
        interval_ms: Option<u32>,
    ) -> Option<Self> {
        if images.is_empty() {
            return None;
        }
        Some(Self {
            item,
            index: index.min(images.len() - 1),
            images,
            fits: Vec::new(),
            black,
            looping,
            interval_ms,
        })
    }

    /// With each image's encaixe. An image without one is [`Encaixe::Fit`].
    pub(in crate::app) fn fitted(mut self, fits: Vec<Encaixe>) -> Self {
        self.fits = fits;
        self
    }

    pub(in crate::app) fn interval(&self) -> Option<std::time::Duration> {
        self.interval_ms
            .map(|ms| std::time::Duration::from_millis(u64::from(ms)))
    }

    pub(in crate::app) fn position(&self) -> Position {
        Position::Row(self.index)
    }

    pub(in crate::app) fn clear(&self) -> Clear {
        Clear {
            black: self.black,
            text: false,
            background: false,
        }
    }

    /// Manual Next. False at the last image, including when the deck loops.
    pub(in crate::app) fn can_step_next(&self) -> bool {
        self.index + 1 < self.images.len()
    }

    pub(in crate::app) fn can_step_previous(&self) -> bool {
        self.index > 0
    }

    /// Auto mode can leave this image. A looping deck can leave the last one.
    pub(in crate::app) fn can_auto_next(&self) -> bool {
        self.can_step_next() || (self.looping && !self.images.is_empty())
    }

    pub(in crate::app) fn output(&self) -> OutputState {
        if self.black {
            return OutputState::Black;
        }
        let Some(id) = self.images.get(self.index) else {
            return OutputState::Black;
        };
        OutputState::DeckImage {
            key: media_background_key(*id),
            encaixe: self.fits.get(self.index).copied().unwrap_or_default(),
        }
    }

    /// The image on screen, then the previous and next ones, so the cache can decode them.
    ///
    /// A looping deck treats the ends as neighbours.
    pub(in crate::app) fn prefetch(&self) -> Vec<MediaId> {
        let len = self.images.len();
        if len == 0 {
            return Vec::new();
        }
        let mut ids = Vec::with_capacity(3);
        let mut push = |index: usize| {
            if let Some(id) = self.images.get(index)
                && !ids.contains(id)
            {
                ids.push(*id);
            }
        };
        push(self.index);
        if self.index > 0 {
            push(self.index - 1);
        } else if self.looping && len > 1 {
            push(len - 1);
        }
        if self.index + 1 < len {
            push(self.index + 1);
        } else if self.looping && len > 1 {
            push(0);
        }
        ids
    }

    /// Keeps the image that is showing when it is still in `images`. Otherwise clamps `index`.
    ///
    /// `false` when `images` is empty: the caller removes the deck instead.
    pub(in crate::app) fn adopt(
        &mut self,
        images: Vec<MediaId>,
        fits: Vec<Encaixe>,
        looping: bool,
        interval_ms: Option<u32>,
    ) -> bool {
        if images.is_empty() {
            return false;
        }
        let index = kept_image_index(&self.images, self.index, &images);
        let changed = self.images != images
            || self.fits != fits
            || self.index != index
            || self.looping != looping
            || self.interval_ms != interval_ms;
        self.images = images;
        self.fits = fits;
        self.index = index;
        self.looping = looping;
        self.interval_ms = interval_ms;
        changed
    }

    /// Song-row commands. Next stops at the last image.
    pub(in crate::app) fn apply(&mut self, command: Command) -> bool {
        match command {
            Command::Next => self.step_forward(false),
            Command::Previous => {
                if !self.can_step_previous() {
                    return false;
                }
                self.index -= 1;
                true
            }
            Command::GoTo(row) => {
                if row >= self.images.len() || row == self.index {
                    return false;
                }
                self.index = row;
                true
            }
            Command::ToggleBlack => {
                self.black = !self.black;
                true
            }
            Command::GoToSection(_) | Command::ToggleClearText | Command::ToggleClearBackground => {
                false
            }
        }
    }

    /// The step auto mode applies. Wraps to the first image when this deck loops.
    pub(in crate::app) fn apply_auto_next(&mut self) -> bool {
        self.step_forward(true)
    }

    fn step_forward(&mut self, from_auto: bool) -> bool {
        if self.images.is_empty() {
            return false;
        }
        if self.can_step_next() {
            self.index += 1;
            return true;
        }
        if from_auto && self.looping {
            self.index = 0;
            return true;
        }
        false
    }
}

/// The index to keep after the deck's images change.
///
/// The image that was showing stays showing when it is still in the deck. When it was removed,
/// the old index is clamped to the last image that remains.
pub(in crate::app) fn kept_image_index(
    previous: &[MediaId],
    index: usize,
    next: &[MediaId],
) -> usize {
    if next.is_empty() {
        return 0;
    }
    if let Some(id) = previous.get(index)
        && let Some(found) = next.iter().position(|image| image == id)
    {
        return found;
    }
    index.min(next.len() - 1)
}

/// Commands for the live video handle. Both viewports push these into [`super::shared::Shared`].
///
/// Keys and the right-column controls push them. [`super::live_video`] drains the vec onto the
/// handle. There is no second channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum VideoCommand {
    PlayPause,
    Restart,
    /// Milliseconds, negative to seek backward. The arrow keys use ∓/± 5 s.
    SeekBy(i64),
    /// Absolute position in milliseconds. The seek bar uses this.
    SeekTo(u64),
}

/// The item on the output.
#[derive(Clone)]
pub(in crate::app) enum Live {
    Song(Playback),
    Video {
        item: ItemId,
        media: MediaId,
        end: VideoEnd,
        black: bool,
        ended: bool,
        /// Painted when `ended` and `end` is [`VideoEnd::Background`].
        background: BackgroundKey,
        template: TemplateKey,
    },
    Deck(DeckPlayback),
    /// The background on the projector with no run-order item. `self.live` stays `None`.
    Background {
        background: BackgroundKey,
        template: TemplateKey,
        clear: Clear,
    },
}

impl Live {
    pub(in crate::app) fn video(
        item: ItemId,
        media: MediaId,
        end: VideoEnd,
        black: bool,
        background: BackgroundKey,
        template: TemplateKey,
    ) -> Self {
        Self::Video {
            item,
            media,
            end,
            black,
            ended: false,
            background,
            template,
        }
    }

    pub(in crate::app) fn media(&self) -> Option<MediaId> {
        match self {
            Self::Video { media, .. } => Some(*media),
            Self::Song(_) | Self::Deck(_) | Self::Background { .. } => None,
        }
    }

    pub(in crate::app) fn song(&self) -> Option<&Playback> {
        match self {
            Self::Song(playback) => Some(playback),
            Self::Video { .. } | Self::Deck(_) | Self::Background { .. } => None,
        }
    }

    pub(in crate::app) fn song_mut(&mut self) -> Option<&mut Playback> {
        match self {
            Self::Song(playback) => Some(playback),
            Self::Video { .. } | Self::Deck(_) | Self::Background { .. } => None,
        }
    }

    pub(in crate::app) fn position(&self) -> Position {
        match self {
            Self::Song(playback) => playback.position(),
            Self::Deck(deck) => deck.position(),
            Self::Video { .. } | Self::Background { .. } => Position::Row(0),
        }
    }

    pub(in crate::app) fn clear(&self) -> Clear {
        match self {
            Self::Song(playback) => playback.clear(),
            Self::Deck(deck) => deck.clear(),
            Self::Video { black, .. } => Clear {
                black: *black,
                text: false,
                background: false,
            },
            Self::Background { clear, .. } => *clear,
        }
    }

    /// The background key last set. A video keeps it while the picture is the frame or black,
    /// so a background video can stay open and paused.
    pub(in crate::app) fn background(&self) -> BackgroundKey {
        match self {
            Self::Song(playback) => playback.background(),
            Self::Video { background, .. } | Self::Background { background, .. } => *background,
            // A deck image is the picture itself, not a background behind text.
            Self::Deck(_) => BackgroundKey::BUILT_IN,
        }
    }

    pub(in crate::app) fn set_background(&mut self, key: BackgroundKey) {
        match self {
            Self::Song(playback) => playback.set_background(key),
            Self::Video { background, .. } | Self::Background { background, .. } => {
                *background = key;
            }
            Self::Deck(_) => {}
        }
    }

    pub(in crate::app) fn set_template(&mut self, key: TemplateKey) {
        match self {
            Self::Song(playback) => playback.set_template(key),
            Self::Video { template, .. } | Self::Background { template, .. } => *template = key,
            Self::Deck(_) => {}
        }
    }

    /// What the live video does when the file finishes. A song is left alone.
    ///
    /// `true` when the stored end changed. The caller compares [`Self::output`] around this,
    /// because an item that has already ended may switch between the last frame and the background.
    pub(in crate::app) fn set_end(&mut self, end: VideoEnd) -> bool {
        match self {
            Self::Video { end: current, .. } => {
                if *current == end {
                    false
                } else {
                    *current = end;
                    true
                }
            }
            Self::Song(_) | Self::Deck(_) | Self::Background { .. } => false,
        }
    }

    pub(in crate::app) fn video_end(&self) -> Option<VideoEnd> {
        match self {
            Self::Video { end, .. } => Some(*end),
            Self::Song(_) | Self::Deck(_) | Self::Background { .. } => None,
        }
    }

    /// The file reached the end, or a later playback error was treated as the end.
    ///
    /// [`VideoEnd::Loop`] never ends, so this leaves a looping item unchanged.
    pub(in crate::app) fn set_ended(&mut self) -> bool {
        match self {
            Self::Video {
                end: VideoEnd::Loop,
                ..
            }
            | Self::Song(_)
            | Self::Deck(_)
            | Self::Background { .. } => false,
            Self::Video { ended, .. } => {
                if *ended {
                    false
                } else {
                    *ended = true;
                    true
                }
            }
        }
    }

    /// The viewer restarted or sought a video that had ended, so it plays again and the output
    /// shows the picture instead of the background or black. `true` when `ended` was cleared.
    pub(in crate::app) fn clear_ended(&mut self) -> bool {
        match self {
            Self::Video { ended, .. } if *ended => {
                *ended = false;
                true
            }
            Self::Video { .. } | Self::Song(_) | Self::Deck(_) | Self::Background { .. } => false,
        }
    }

    pub(in crate::app) fn output(&self) -> OutputState {
        match self {
            Self::Song(playback) => playback.output(),
            Self::Video {
                item,
                end,
                black,
                ended,
                background,
                template,
                ..
            } => {
                if *black {
                    return OutputState::Black;
                }
                if *ended && *end == VideoEnd::Background {
                    return OutputState::Show {
                        text: None,
                        background: Some(*background),
                        template: *template,
                    };
                }
                OutputState::Video { item: item.0 }
            }
            Self::Deck(deck) => deck.output(),
            Self::Background {
                background,
                template,
                clear,
            } => {
                if clear.black {
                    return OutputState::Black;
                }
                OutputState::Show {
                    text: None,
                    background: (!clear.background).then_some(*background),
                    template: *template,
                }
            }
        }
    }

    /// What the live item would show with Preto off.
    pub(in crate::app) fn picture(&self) -> OutputState {
        match self {
            Self::Song(playback) => {
                let mut shown = playback.clone();
                if shown.clear().black {
                    shown.apply(Command::ToggleBlack);
                }
                shown.output()
            }
            Self::Video { black: true, .. } => {
                let mut shown = self.clone();
                if let Self::Video { black, .. } = &mut shown {
                    *black = false;
                }
                shown.output()
            }
            Self::Deck(deck) if deck.black => {
                let mut shown = deck.clone();
                shown.black = false;
                shown.output()
            }
            Self::Background { clear, .. } if clear.black => {
                let mut shown = self.clone();
                if let Self::Background { clear, .. } = &mut shown {
                    clear.black = false;
                }
                shown.output()
            }
            _ => self.output(),
        }
    }

    /// A song can always start the clock. A deck can when it has an interval.
    pub(in crate::app) fn auto_available(&self) -> bool {
        match self {
            Self::Song(_) => true,
            Self::Deck(deck) => deck.interval_ms.is_some(),
            Self::Video { .. } | Self::Background { .. } => false,
        }
    }

    /// The step auto mode applies. A deck wraps on this path when it loops.
    pub(in crate::app) fn apply_auto_next(&mut self) -> bool {
        match self {
            Self::Song(playback) => playback.apply(Command::Next),
            Self::Deck(deck) => deck.apply_auto_next(),
            Self::Video { .. } | Self::Background { .. } => false,
        }
    }

    /// Applies a core command.
    ///
    /// A song delegates to [`Playback::apply`]. A deck accepts Next, Previous, GoTo and Black.
    /// A video accepts only [`Command::ToggleBlack`]. Every other command returns false.
    pub(in crate::app) fn apply(&mut self, command: Command) -> bool {
        match self {
            Self::Song(playback) => playback.apply(command),
            Self::Deck(deck) => deck.apply(command),
            Self::Background { clear, .. } => match command {
                Command::ToggleBlack => {
                    clear.black = !clear.black;
                    true
                }
                Command::ToggleClearBackground => {
                    clear.background = !clear.background;
                    true
                }
                Command::ToggleClearText => {
                    clear.text = !clear.text;
                    true
                }
                Command::Next | Command::Previous | Command::GoTo(_) | Command::GoToSection(_) => {
                    false
                }
            },
            Self::Video { black, .. } => match command {
                Command::ToggleBlack => {
                    *black = !*black;
                    true
                }
                Command::Next
                | Command::Previous
                | Command::GoTo(_)
                | Command::GoToSection(_)
                | Command::ToggleClearText
                | Command::ToggleClearBackground => false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use patmos_core::auto_mode::AutoMode;
    use patmos_core::{BackgroundKey, Command, Encaixe, OutputState, Song, TemplateKey};
    use patmos_library::{ItemId, MediaId, VideoEnd};

    use super::{DeckPlayback, Live, kept_image_index};
    use crate::background::media_background_key;

    fn video(end: VideoEnd) -> Live {
        Live::video(
            ItemId(4),
            MediaId(8),
            end,
            false,
            BackgroundKey(3),
            TemplateKey(2),
        )
    }

    #[test]
    fn video_black_hides_the_picture() {
        let mut live = video(VideoEnd::Hold);
        assert_eq!(live.output(), OutputState::Video { item: 4 });
        assert!(live.apply(Command::ToggleBlack));
        assert_eq!(live.output(), OutputState::Black);
        assert!(live.clear().black);
        assert!(!live.clear().text);
        assert!(!live.clear().background);
        assert!(live.apply(Command::ToggleBlack));
        assert_eq!(live.output(), OutputState::Video { item: 4 });
    }

    #[test]
    fn black_wins_over_an_ended_background() {
        let mut live = video(VideoEnd::Background);
        assert!(live.set_ended());
        assert!(live.apply(Command::ToggleBlack));
        assert_eq!(live.output(), OutputState::Black);
        assert!(live.apply(Command::ToggleBlack));
        assert_eq!(
            live.output(),
            OutputState::Show {
                text: None,
                background: Some(BackgroundKey(3)),
                template: TemplateKey(2),
            }
        );
    }

    #[test]
    fn background_end_shows_the_chain_with_no_text() {
        let mut live = video(VideoEnd::Background);
        assert_eq!(live.output(), OutputState::Video { item: 4 });
        assert!(live.set_ended());
        assert_eq!(
            live.output(),
            OutputState::Show {
                text: None,
                background: Some(BackgroundKey(3)),
                template: TemplateKey(2),
            }
        );
        assert!(!live.set_ended());
    }

    #[test]
    fn a_restart_after_the_end_brings_the_video_back() {
        let mut live = video(VideoEnd::Background);
        assert!(!live.clear_ended());
        assert!(live.set_ended());
        assert!(matches!(live.output(), OutputState::Show { .. }));
        assert!(live.clear_ended());
        assert_eq!(live.output(), OutputState::Video { item: 4 });
        assert!(!live.clear_ended());
        assert!(live.set_ended());
    }

    #[test]
    fn hold_end_keeps_the_last_frame() {
        let mut live = video(VideoEnd::Hold);
        assert!(live.set_ended());
        assert_eq!(live.output(), OutputState::Video { item: 4 });
    }

    #[test]
    fn loop_never_ends() {
        let mut live = video(VideoEnd::Loop);
        assert!(!live.set_ended());
        assert_eq!(live.output(), OutputState::Video { item: 4 });
    }

    #[test]
    fn a_non_black_command_does_not_change_a_video() {
        let mut live = video(VideoEnd::Hold);
        let before = live.output();
        for command in [
            Command::Next,
            Command::Previous,
            Command::GoTo(1),
            Command::GoToSection(0),
            Command::ToggleClearText,
            Command::ToggleClearBackground,
        ] {
            assert!(!live.apply(command), "{command:?}");
            assert_eq!(live.output(), before);
            assert!(!live.clear().black);
        }
    }

    #[test]
    fn a_song_still_accepts_black() {
        let song = Song::from_pasted("Graça", "Graça que me alcançou");
        let playback = patmos_core::Playback::new(&song, &song.arrangement, 4).expect("rows");
        let mut live = Live::Song(playback);
        assert!(live.apply(Command::ToggleBlack));
        assert_eq!(live.output(), OutputState::Black);
        assert!(live.song().is_some());
    }

    fn sample(looping: bool) -> DeckPlayback {
        DeckPlayback::at(
            ItemId(9),
            vec![MediaId(1), MediaId(2), MediaId(3)],
            0,
            false,
            looping,
            Some(5_000),
        )
        .expect("images")
    }

    #[test]
    fn deck_navigation_stops_at_the_last_image_and_loops_only_for_auto_mode() {
        let mut deck = sample(true);
        assert_eq!(
            deck.output(),
            OutputState::DeckImage {
                key: media_background_key(MediaId(1)),
                encaixe: Encaixe::Fit,
            }
        );
        assert!(deck.apply(Command::Next));
        assert!(deck.apply(Command::Next));
        assert_eq!(deck.index, 2);
        assert!(!deck.can_step_next());
        assert!(!deck.apply(Command::Next));
        assert_eq!(deck.index, 2);
        assert!(deck.apply_auto_next());
        assert_eq!(deck.index, 0);
        assert_eq!(
            deck.output(),
            OutputState::DeckImage {
                key: media_background_key(MediaId(1)),
                encaixe: Encaixe::Fit,
            }
        );

        let mut once = sample(false);
        assert!(once.apply(Command::GoTo(2)));
        assert!(!once.apply_auto_next());
        assert_eq!(once.index, 2);
        assert!(!once.apply(Command::GoTo(9)));
        assert_eq!(once.index, 2);
        assert!(once.apply(Command::Previous));
        assert_eq!(once.index, 1);
        assert!(once.apply(Command::GoTo(0)));
        assert!(!once.apply(Command::Previous));
        assert!(!once.apply(Command::GoToSection(0)));
        assert!(!once.apply(Command::ToggleClearText));
        assert!(!once.apply(Command::ToggleClearBackground));
        assert_eq!(once.index, 0);
        assert!(once.apply(Command::ToggleBlack));
        assert_eq!(once.output(), OutputState::Black);
        assert!(once.clear().black);
        assert!(!once.clear().text);

        let mut live = Live::Deck(sample(false));
        assert!(live.apply(Command::GoTo(2)));
        assert!(!live.apply_auto_next());
        assert_eq!(live.position(), patmos_core::Position::Row(2));
        let Live::Deck(shown) = &live else {
            panic!("deck");
        };
        assert_eq!(shown.prefetch(), vec![MediaId(3), MediaId(2)]);
    }

    #[test]
    fn deleting_the_live_image_clamps_the_index() {
        let previous = [MediaId(1), MediaId(2), MediaId(3)];
        assert_eq!(kept_image_index(&previous, 2, &[MediaId(1), MediaId(2)]), 1);
        assert_eq!(kept_image_index(&previous, 0, &[MediaId(2), MediaId(3)]), 0);
        assert_eq!(kept_image_index(&previous, 0, &[MediaId(2), MediaId(1)]), 1);
        let mut deck = sample(false);
        assert!(!deck.adopt(Vec::new(), Vec::new(), false, None));
        assert!(deck.adopt(vec![MediaId(3)], Vec::new(), false, Some(5_000)));
        assert_eq!(deck.index, 0);
        assert_eq!(deck.prefetch(), vec![MediaId(3)]);
    }

    #[test]
    fn deck_auto_mode_uses_one_interval_and_loops_on_synthetic_instants() {
        let origin = Instant::now();
        let at = |ms: u64| origin + Duration::from_millis(ms);
        let interval = Some(Duration::from_millis(5_000));
        let mut auto = AutoMode::new();
        auto.toggle(origin);
        let mut deck = sample(true);

        assert_eq!(
            auto.tick_fixed(at(4_999), interval, deck.can_auto_next()),
            None
        );
        assert_eq!(
            auto.remaining_fixed(at(1_000), interval),
            Some(Duration::from_millis(4_000))
        );
        assert_eq!(
            auto.tick_fixed(at(5_000), interval, deck.can_auto_next()),
            Some(Command::Next)
        );
        assert!(deck.apply_auto_next());
        auto.resync(at(5_000));
        assert_eq!(deck.index, 1);
        assert_eq!(
            auto.tick_fixed(at(5_000), interval, deck.can_auto_next()),
            None
        );

        assert!(deck.apply(Command::Next));
        auto.resync(at(6_000));
        assert_eq!(deck.index, 2);
        assert_eq!(
            auto.tick_fixed(at(10_999), interval, deck.can_auto_next()),
            None
        );
        assert_eq!(
            auto.tick_fixed(at(11_000), interval, deck.can_auto_next()),
            Some(Command::Next)
        );
        assert!(deck.apply_auto_next());
        auto.resync(at(11_000));
        assert_eq!(deck.index, 0);
        assert!(auto.is_running());

        let mut stopped = AutoMode::new();
        stopped.toggle(origin);
        let last = DeckPlayback::at(
            ItemId(9),
            vec![MediaId(1), MediaId(2)],
            1,
            false,
            false,
            None,
        )
        .expect("images");
        assert!(!last.can_auto_next());
        assert_eq!(
            stopped.tick_fixed(origin, interval, last.can_auto_next()),
            None
        );
        assert!(!stopped.is_running());

        let mut missing = AutoMode::new();
        missing.toggle(origin);
        assert_eq!(missing.tick_fixed(at(9_000), None, true), None);
        assert!(!missing.is_running());
        assert!(missing.remaining_fixed(at(9_000), None).is_none());
    }
}
