//! One song on the output: the arrangement expanded into rows, the live position (including a
//! detour) and the clear flags.

use crate::template::TemplateKey;
use crate::{Encaixe, Song, Step};

/// One slide of an arrangement played in full, or one instrumental step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Index into the arrangement. Steps that contributed no row still count.
    pub step: usize,
    /// `None` for an instrumental step.
    pub section: Option<usize>,
    /// Index into that section's slides. `0` for an instrumental step.
    pub slide: usize,
    /// First row of its step.
    pub first_of_step: bool,
    /// The slide text. Empty for an instrumental step.
    pub text: String,
}

/// The arrangement played in full.
///
/// A step whose section has no slides, or whose index does not exist, contributes no rows.
/// Each row's `step` is the index in `arrangement`.
pub fn rows(song: &Song, arrangement: &[Step], max_lines: usize) -> Vec<Row> {
    let mut built = Vec::new();
    for (step, arrangement_step) in arrangement.iter().enumerate() {
        match *arrangement_step {
            Step::Instrumental => built.push(Row {
                step,
                section: None,
                slide: 0,
                first_of_step: true,
                text: String::new(),
            }),
            Step::Section(index) => {
                let Some(section) = song.sections.get(index) else {
                    continue;
                };
                for (slide, slide_text) in section.slides(max_lines).iter().enumerate() {
                    built.push(Row {
                        step,
                        section: Some(index),
                        slide,
                        first_of_step: slide == 0,
                        text: slide_text.text.clone(),
                    });
                }
            }
        }
    }
    built
}

/// What the operator asked playback to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Next,
    Previous,
    /// Row index. Out of range does nothing.
    GoTo(usize),
    /// Section index. Out of range, or a section with no slides, does nothing.
    GoToSection(usize),
    ToggleBlack,
    ToggleClearText,
    ToggleClearBackground,
}

/// Where playback is in the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Row(usize),
    /// Showing `slide` of `section` outside the arrangement, entered from row `left`.
    Detour {
        section: usize,
        slide: usize,
        left: usize,
    },
}

/// The three clear flags. Black hides the whole output; the others hide one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Clear {
    pub black: bool,
    pub text: bool,
    pub background: bool,
}

/// Which background the output paints.
///
/// [`Self::BUILT_IN`] is solid black. The app maps a library image `MediaId(n)` to
/// `BackgroundKey(n as u64 + 1)` and the `--background` file to `BackgroundKey(u64::MAX)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BackgroundKey(pub u64);

impl BackgroundKey {
    /// Solid black, used when nothing else sets a background.
    pub const BUILT_IN: Self = Self(0);
    /// Set on the picture a song has of its own. The `--background` key has every bit set, so
    /// the top bit tells the two apart.
    const OWN: u64 = 1 << 62;
    /// With [`Self::OWN`]: the item wears a fundo animado look of its own, and the rest of the
    /// key is the look's id.
    const LOOK: u64 = 1 << 61;

    /// The key of an item that wears the fundo animado look `id`.
    pub const fn look(id: u64) -> Self {
        Self(Self::OWN | Self::LOOK | id)
    }

    pub const fn look_id(self) -> Option<u64> {
        if self.is_own() && self.0 & Self::LOOK != 0 {
            Some(self.0 & (Self::LOOK - 1))
        } else {
            None
        }
    }

    /// The same picture, as the live item's own background. It is not covered by the generated
    /// background, which belongs to the whole run order.
    pub const fn own(self) -> Self {
        Self(self.0 | Self::OWN)
    }

    pub const fn is_own(self) -> bool {
        self.0 >> 62 == 1
    }

    /// The key of the picture itself, whoever chose it.
    pub const fn plain(self) -> Self {
        if self.is_own() {
            Self(self.0 & !Self::OWN)
        } else {
            self
        }
    }
}

/// What the output shows. Everything that draws the output reads only this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputState {
    Black,
    Show {
        text: Option<String>,
        /// `None` when the background layer is cleared.
        background: Option<BackgroundKey>,
        /// [`TemplateKey`]`(0)` paints as [`crate::Template::standard`] until a saved template
        /// is resolved.
        template: TemplateKey,
    },
    /// A live video item. `item` is the run-order id.
    ///
    /// The frame is fitted and letterboxed on black. Text, the template, and the background
    /// are not drawn. No texture yet paints as black.
    Video {
        item: i64,
    },
    /// One image of a deck, placed on black by `encaixe`: the image's own in that deck, or the
    /// file's for an image that is a run-order item. No texture yet paints as black.
    ///
    /// Nothing puts a deck on the output yet. The variant is painted the same way as a
    /// video so a fade between it and any other state fades each side whole.
    DeckImage {
        key: BackgroundKey,
        encaixe: Encaixe,
    },
}

/// Plays one arrangement of one song.
#[derive(Clone)]
pub struct Playback {
    /// Slide texts of each section, in section order. A detour reads these.
    slides: Vec<Vec<String>>,
    rows: Vec<Row>,
    position: Position,
    clear: Clear,
    /// Painted when the background layer is not cleared.
    background: BackgroundKey,
    /// Painted by [`Self::output`]. [`TemplateKey`]`(0)` until [`Self::set_template`].
    template: TemplateKey,
}

impl Playback {
    /// `None` when the arrangement has no rows. Starts at row 0 with [`Clear::default`].
    pub fn new(song: &Song, arrangement: &[Step], max_lines: usize) -> Option<Playback> {
        let built = rows(song, arrangement, max_lines);
        if built.is_empty() {
            return None;
        }
        Some(Self {
            slides: section_slides(song, max_lines),
            rows: built,
            position: Position::Row(0),
            clear: Clear::default(),
            background: BackgroundKey::BUILT_IN,
            template: TemplateKey(0),
        })
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn clear(&self) -> Clear {
        self.clear
    }

    /// Crash recovery.
    ///
    /// An invalid position becomes the nearest valid row: a row index is clamped, and a detour
    /// whose section, slide or `left` does not exist becomes `Row(left)` clamped.
    pub fn restore(&mut self, position: Position, clear: Clear) {
        self.position = self.valid_position(position);
        self.clear = clear;
    }

    /// Background [`Self::output`] shows when that layer is not cleared.
    ///
    /// Starts as [`BackgroundKey::BUILT_IN`]. Clearing the background hides whatever key is set;
    /// setting a key does not itself clear or show the layer.
    pub fn set_background(&mut self, key: BackgroundKey) {
        self.background = key;
    }

    /// The key last passed to [`Self::set_background`].
    ///
    /// Clearing the background or turning the output black hides that key in [`Self::output`].
    /// This still returns it, so a background video can stay open and paused.
    pub fn background(&self) -> BackgroundKey {
        self.background
    }

    /// Template [`Self::output`] paints with.
    ///
    /// Starts as [`TemplateKey`]`(0)`, which paints as [`crate::Template::standard`] until a
    /// saved template is resolved. [`Self::rebuild`] keeps the key, as it keeps the background.
    /// A different key makes [`Self::output`] differ, so the existing fade runs.
    pub fn set_template(&mut self, key: TemplateKey) {
        self.template = key;
    }

    /// `Black` when the black flag is on. Otherwise the current slide's text, or `None` for an
    /// instrumental row or when text is cleared, over [`Self::set_background`] unless that layer
    /// is cleared too. The template is whatever [`Self::set_template`] stored.
    pub fn output(&self) -> OutputState {
        if self.clear.black {
            return OutputState::Black;
        }
        OutputState::Show {
            text: if self.clear.text {
                None
            } else {
                self.current_text()
            },
            background: (!self.clear.background).then_some(self.background),
            template: self.template,
        }
    }

    /// Applies a command.
    ///
    /// Returns `true` when the position or the clear flags changed, which is when the app
    /// repaints and saves state. Compare [`Self::output`] before and after to decide whether to
    /// fade: the position can change while the output stays the same.
    pub fn apply(&mut self, command: Command) -> bool {
        let before_position = self.position;
        let before_clear = self.clear;
        match command {
            Command::Next => self.go_next(),
            Command::Previous => self.go_previous(),
            Command::GoTo(index) => {
                if index < self.rows.len() {
                    self.position = Position::Row(index);
                }
            }
            Command::GoToSection(section) => self.go_to_section(section),
            Command::ToggleBlack => self.clear.black = !self.clear.black,
            Command::ToggleClearText => self.clear.text = !self.clear.text,
            Command::ToggleClearBackground => self.clear.background = !self.clear.background,
        }
        self.position != before_position || self.clear != before_clear
    }

    /// `true` when [`Command::Next`] or [`Command::Previous`] would change the position.
    ///
    /// Any other command returns `false`. Previous can leave every detour, because it returns
    /// to the row that was left. Next stops on the last row, and on the last slide of a detour
    /// when that row has no successor.
    pub fn would_move(&self, command: Command) -> bool {
        match command {
            Command::Previous => match self.position {
                Position::Row(index) => index > 0,
                Position::Detour { .. } => true,
            },
            Command::Next => self.next_position().is_some(),
            Command::GoTo(_)
            | Command::GoToSection(_)
            | Command::ToggleBlack
            | Command::ToggleClearText
            | Command::ToggleClearBackground => false,
        }
    }

    /// `true` when [`Command::Next`] would change the position.
    ///
    /// False on the last row, and on the last slide of a detour when the row it left has no
    /// successor. This is [`Self::would_move`] with [`Command::Next`].
    pub fn can_next(&self) -> bool {
        self.would_move(Command::Next)
    }

    /// Rebuilds rows after the song or the arrangement changed.
    ///
    /// A [`Position::Row`] stays on the same `(step, slide)` when that row still exists, otherwise
    /// the last row whose step is `<=` the old step, otherwise row 0. A detour stays while its
    /// section and slide still exist, and otherwise ends at `Row(left)` clamped. Returns `false`
    /// without changing `self` when the new arrangement has no rows.
    pub fn rebuild(&mut self, song: &Song, arrangement: &[Step], max_lines: usize) -> bool {
        let new_rows = rows(song, arrangement, max_lines);
        if new_rows.is_empty() {
            return false;
        }
        let new_slides = section_slides(song, max_lines);
        let position = self.rebuilt_position(&new_rows, &new_slides);
        self.slides = new_slides;
        self.rows = new_rows;
        self.position = position;
        true
    }

    /// Where [`Command::Next`] goes from here. `None` when it would stay.
    pub fn next_position(&self) -> Option<Position> {
        let row = |left: usize| {
            let next = left.checked_add(1)?;
            (next < self.rows.len()).then_some(Position::Row(next))
        };
        match self.position {
            Position::Row(index) => row(index),
            Position::Detour {
                section,
                slide,
                left,
            } => {
                let count = self.slides.get(section).map_or(0, Vec::len);
                match slide.checked_add(1) {
                    Some(slide) if slide < count => Some(Position::Detour {
                        section,
                        slide,
                        left,
                    }),
                    _ => row(left),
                }
            }
        }
    }

    fn go_next(&mut self) {
        if let Some(next) = self.next_position() {
            self.position = next;
        }
    }

    fn go_previous(&mut self) {
        match self.position {
            Position::Row(index) if index > 0 => {
                self.position = Position::Row(index - 1);
            }
            Position::Detour {
                section,
                slide,
                left,
            } if slide > 0 => {
                self.position = Position::Detour {
                    section,
                    slide: slide - 1,
                    left,
                };
            }
            // A detour kept by `rebuild` may have `left` past the new rows. Clamp, as `restore`
            // does, so the position is always a real row.
            Position::Detour { left, .. } => {
                self.position = Position::Row(self.clamp_row(left));
            }
            Position::Row(_) => {}
        }
    }

    fn go_to_section(&mut self, section: usize) {
        if self
            .slides
            .get(section)
            .is_none_or(|slides| slides.is_empty())
        {
            return;
        }
        let from = match self.position {
            Position::Row(index) => index,
            Position::Detour { left, .. } => left,
        };
        if let Some(row) = self.rows.iter().enumerate().find_map(|(index, row)| {
            (index > from && row.first_of_step && row.section == Some(section)).then_some(index)
        }) {
            self.position = Position::Row(row);
        } else {
            self.position = Position::Detour {
                section,
                slide: 0,
                left: from,
            };
        }
    }

    fn current_text(&self) -> Option<String> {
        match self.position {
            Position::Row(index) => {
                let row = self.rows.get(index)?;
                row.section.is_some().then(|| row.text.clone())
            }
            Position::Detour { section, slide, .. } => self
                .slides
                .get(section)
                .and_then(|slides| slides.get(slide))
                .cloned(),
        }
    }

    fn valid_position(&self, position: Position) -> Position {
        match position {
            Position::Row(index) => Position::Row(self.clamp_row(index)),
            Position::Detour {
                section,
                slide,
                left,
            } => {
                let slide_exists = self
                    .slides
                    .get(section)
                    .is_some_and(|slides| slide < slides.len());
                if slide_exists && left < self.rows.len() {
                    position
                } else {
                    Position::Row(self.clamp_row(left))
                }
            }
        }
    }

    fn rebuilt_position(&self, new_rows: &[Row], new_slides: &[Vec<String>]) -> Position {
        match self.position {
            Position::Row(index) => {
                let step = self.rows[index].step;
                let slide = self.rows[index].slide;
                if let Some(found) = new_rows
                    .iter()
                    .position(|row| row.step == step && row.slide == slide)
                {
                    Position::Row(found)
                } else if let Some(found) = new_rows.iter().rposition(|row| row.step <= step) {
                    Position::Row(found)
                } else {
                    Position::Row(0)
                }
            }
            Position::Detour {
                section,
                slide,
                left,
            } => {
                let slide_exists = new_slides
                    .get(section)
                    .is_some_and(|slides| slide < slides.len());
                if slide_exists {
                    Position::Detour {
                        section,
                        slide,
                        left,
                    }
                } else {
                    Position::Row(left.min(new_rows.len() - 1))
                }
            }
        }
    }

    fn clamp_row(&self, index: usize) -> usize {
        index.min(self.rows.len() - 1)
    }
}

fn section_slides(song: &Song, max_lines: usize) -> Vec<Vec<String>> {
    song.sections
        .iter()
        .map(|section| {
            section
                .slides(max_lines)
                .into_iter()
                .map(|slide| slide.text)
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        BackgroundKey, Clear, Command, OutputState, Playback, Position, Row, TemplateKey, rows,
    };
    use crate::{Section, Song, Step};

    fn section(label: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: String::new(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    fn song(sections: Vec<Section>, arrangement: Vec<Step>) -> Song {
        Song {
            title: "T".to_owned(),
            sections,
            arrangement,
            ..Song::default()
        }
    }

    fn row(
        step: usize,
        section: Option<usize>,
        slide: usize,
        first_of_step: bool,
        text: &str,
    ) -> Row {
        Row {
            step,
            section,
            slide,
            first_of_step,
            text: text.to_owned(),
        }
    }

    fn show(text: Option<&str>, background: bool) -> OutputState {
        OutputState::Show {
            text: text.map(str::to_owned),
            background: background.then_some(BackgroundKey::BUILT_IN),
            template: TemplateKey(0),
        }
    }

    /// Sections A (two slides), B (one), C (two), D (none). Arrangement A B A C _ dangling D.
    fn fixture() -> (Song, Vec<Step>) {
        let arrangement = vec![
            Step::Section(0),
            Step::Section(1),
            Step::Section(0),
            Step::Section(2),
            Step::Instrumental,
            Step::Section(9),
            Step::Section(3),
        ];
        let song = song(
            vec![
                section("A", &["a1", "--", "a2"]),
                section("B", &["b"]),
                section("C", &["c1", "--", "c2"]),
                section("D", &["--"]),
            ],
            arrangement.clone(),
        );
        (song, arrangement)
    }

    fn start() -> Playback {
        let (song, arrangement) = fixture();
        Playback::new(&song, &arrangement, 2).expect("fixture has rows")
    }

    #[test]
    fn an_own_key_is_the_same_picture_and_the_flags_key_is_never_one() {
        let key = BackgroundKey(9);
        assert!(!key.is_own());
        assert!(key.own().is_own());
        assert_ne!(key.own(), key);
        assert_eq!(key.own().plain(), key);
        assert_eq!(key.plain(), key);
        let flag = BackgroundKey(u64::MAX);
        assert!(!flag.is_own());
        assert_eq!(flag.plain(), flag);
    }

    #[test]
    fn rows_skip_steps_with_no_slides_and_mark_the_first_of_each_step() {
        let (song, arrangement) = fixture();
        assert_eq!(
            rows(&song, &arrangement, 2),
            vec![
                row(0, Some(0), 0, true, "a1"),
                row(0, Some(0), 1, false, "a2"),
                row(1, Some(1), 0, true, "b"),
                row(2, Some(0), 0, true, "a1"),
                row(2, Some(0), 1, false, "a2"),
                row(3, Some(2), 0, true, "c1"),
                row(3, Some(2), 1, false, "c2"),
                row(4, None, 0, true, ""),
            ]
        );
    }

    #[test]
    fn rows_chunk_untagged_lines_and_zero_max_lines_means_one() {
        let song = song(vec![section("A", &["a", "b", "c"])], vec![Step::Section(0)]);
        assert_eq!(
            rows(&song, &song.arrangement, 2),
            vec![
                row(0, Some(0), 0, true, "a\nb"),
                row(0, Some(0), 1, false, "c"),
            ]
        );
        assert_eq!(
            rows(&song, &song.arrangement, 0),
            vec![
                row(0, Some(0), 0, true, "a"),
                row(0, Some(0), 1, false, "b"),
                row(0, Some(0), 2, false, "c"),
            ]
        );
    }

    #[test]
    fn new_is_none_without_rows_and_starts_at_the_first_row() {
        let (song, _) = fixture();
        assert!(Playback::new(&song, &[], 2).is_none());
        assert!(Playback::new(&song, &[Step::Section(9), Step::Section(3)], 2).is_none());
        let empty = Song {
            title: "T".to_owned(),
            ..Song::default()
        };
        assert!(Playback::new(&empty, &[Step::Section(0)], 2).is_none());

        let playback = start();
        assert_eq!(playback.position(), Position::Row(0));
        assert_eq!(playback.clear(), Clear::default());
        assert_eq!(playback.rows().len(), 8);
        assert_eq!(playback.output(), show(Some("a1"), true));

        let instrumental = Playback::new(&song, &[Step::Instrumental], 2).expect("one row");
        assert_eq!(instrumental.rows().len(), 1);
        assert_eq!(instrumental.output(), show(None, true));
    }

    #[test]
    fn navigation_stops_at_the_ends_and_ignores_go_to_out_of_range() {
        let mut playback = start();
        assert!(!playback.apply(Command::Previous));
        assert_eq!(playback.position(), Position::Row(0));

        assert!(playback.apply(Command::Next));
        assert_eq!(playback.position(), Position::Row(1));
        assert!(playback.apply(Command::Previous));
        assert_eq!(playback.position(), Position::Row(0));

        assert!(playback.apply(Command::GoTo(7)));
        assert_eq!(playback.position(), Position::Row(7));
        assert!(!playback.apply(Command::Next));
        assert!(!playback.apply(Command::GoTo(7)));
        assert!(!playback.apply(Command::GoTo(8)));
        assert!(!playback.apply(Command::GoTo(usize::MAX)));
        assert_eq!(playback.position(), Position::Row(7));
    }

    #[test]
    fn go_to_section_moves_to_the_next_later_repeat() {
        let mut playback = start();
        // The next A after row 0 starts at row 3.
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(playback.position(), Position::Row(3));

        // From the middle of the first A, still that later first slide.
        let mut playback = start();
        assert!(playback.apply(Command::GoTo(1)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(playback.position(), Position::Row(3));

        assert!(playback.apply(Command::GoTo(0)));
        assert!(playback.apply(Command::GoToSection(1)));
        assert_eq!(playback.position(), Position::Row(2));
    }

    #[test]
    fn a_detour_walks_its_slides_then_returns_after_left() {
        let mut playback = start();
        // Row 3 is the last time A starts, so A has nothing later.
        assert!(playback.apply(Command::GoTo(3)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 3,
            }
        );
        assert_eq!(playback.output(), show(Some("a1"), true));

        assert!(playback.apply(Command::Next));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 3,
            }
        );
        assert_eq!(playback.output(), show(Some("a2"), true));
        assert!(playback.apply(Command::Previous));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 3,
            }
        );

        assert!(playback.apply(Command::Next));
        let before = playback.output();
        assert!(playback.apply(Command::Next));
        // Row 4 is A's second slide again, so the picture does not change.
        assert_eq!(playback.position(), Position::Row(4));
        assert_eq!(playback.output(), before);

        assert!(playback.apply(Command::GoTo(6)));
        assert_eq!(playback.position(), Position::Row(6));
    }

    #[test]
    fn a_detour_from_the_last_row_stops_when_its_slides_end() {
        let mut playback = start();
        assert!(playback.apply(Command::GoTo(7)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 7,
            }
        );
        assert!(playback.apply(Command::Next));
        assert!(!playback.apply(Command::Next));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 7,
            }
        );
        assert!(!playback.apply(Command::GoTo(8)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 7,
            }
        );
    }

    #[test]
    fn previous_from_the_first_detour_slide_returns_to_left() {
        let mut playback = start();
        assert!(playback.apply(Command::GoTo(3)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Previous));
        assert_eq!(playback.position(), Position::Row(3));
        assert_eq!(playback.output(), show(Some("a1"), true));
    }

    #[test]
    fn a_second_detour_keeps_the_first_left() {
        let mut playback = start();
        assert!(playback.apply(Command::GoTo(4)));
        assert!(playback.apply(Command::GoToSection(0)));
        // B does not start after row 4, so the detour is replaced and `left` stays.
        assert!(playback.apply(Command::GoToSection(1)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 1,
                slide: 0,
                left: 4,
            }
        );
        assert_eq!(playback.output(), show(Some("b"), true));
        // C does start after that same `left`, so this leaves the detour.
        assert!(playback.apply(Command::GoToSection(2)));
        assert_eq!(playback.position(), Position::Row(5));
    }

    #[test]
    fn go_to_section_ignores_an_unknown_or_empty_section() {
        let mut playback = start();
        assert!(playback.apply(Command::GoTo(2)));
        assert!(!playback.apply(Command::GoToSection(3)));
        assert!(!playback.apply(Command::GoToSection(9)));
        assert!(!playback.apply(Command::GoToSection(usize::MAX)));
        assert_eq!(playback.position(), Position::Row(2));

        assert!(playback.apply(Command::GoTo(4)));
        assert!(playback.apply(Command::GoToSection(0)));
        let detour = playback.position();
        assert!(!playback.apply(Command::GoToSection(3)));
        assert!(!playback.apply(Command::GoToSection(9)));
        assert_eq!(playback.position(), detour);
    }

    #[test]
    fn output_covers_black_clears_and_an_instrumental_row() {
        let mut playback = start();
        assert_eq!(playback.output(), show(Some("a1"), true));

        assert!(playback.apply(Command::ToggleBlack));
        assert!(playback.clear().black);
        assert_eq!(playback.output(), OutputState::Black);
        assert!(playback.apply(Command::ToggleBlack));
        assert_eq!(playback.output(), show(Some("a1"), true));

        assert!(playback.apply(Command::ToggleClearText));
        assert_eq!(playback.output(), show(None, true));
        assert!(playback.apply(Command::ToggleClearBackground));
        assert_eq!(playback.output(), show(None, false));
        assert!(playback.apply(Command::ToggleBlack));
        assert_eq!(playback.output(), OutputState::Black);
        assert!(playback.apply(Command::ToggleBlack));
        assert!(playback.apply(Command::ToggleClearText));
        assert!(playback.apply(Command::ToggleClearBackground));
        assert_eq!(playback.output(), show(Some("a1"), true));

        assert!(playback.apply(Command::GoTo(7)));
        assert_eq!(playback.output(), show(None, true));
        // The flag changes even though an instrumental row already has no text.
        assert!(playback.apply(Command::ToggleClearText));
        assert!(playback.clear().text);
        assert_eq!(playback.output(), show(None, true));
    }

    #[test]
    fn set_background_is_shown_until_the_background_is_cleared() {
        let mut playback = start();
        let key = BackgroundKey(6);
        playback.set_background(key);
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a1".to_owned()),
                background: Some(key),
                template: TemplateKey(0),
            }
        );

        assert!(playback.apply(Command::Next));
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a2".to_owned()),
                background: Some(key),
                template: TemplateKey(0),
            }
        );

        assert!(playback.apply(Command::ToggleClearBackground));
        assert_eq!(playback.background(), key);
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a2".to_owned()),
                background: None,
                template: TemplateKey(0),
            }
        );
        assert!(playback.apply(Command::ToggleClearBackground));
        assert_eq!(playback.background(), key);
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a2".to_owned()),
                background: Some(key),
                template: TemplateKey(0),
            }
        );
        assert!(playback.apply(Command::ToggleBlack));
        assert_eq!(playback.output(), OutputState::Black);
        assert_eq!(playback.background(), key);
        assert!(playback.apply(Command::ToggleBlack));

        let (song, arrangement) = fixture();
        assert!(playback.rebuild(&song, &arrangement, 2));
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a2".to_owned()),
                background: Some(key),
                template: TemplateKey(0),
            }
        );
    }

    #[test]
    fn moving_while_black_changes_the_position_and_keeps_the_output_black() {
        let mut playback = start();
        assert!(playback.apply(Command::ToggleBlack));
        assert!(playback.apply(Command::Next));
        assert_eq!(playback.position(), Position::Row(1));
        assert_eq!(playback.output(), OutputState::Black);
        assert!(playback.apply(Command::GoTo(7)));
        assert_eq!(playback.output(), OutputState::Black);
        assert!(playback.apply(Command::ToggleBlack));
        assert_eq!(playback.output(), show(None, true));
    }

    #[test]
    fn restore_clamps_an_invalid_position_and_keeps_a_valid_detour() {
        let mut playback = start();
        let flags = Clear {
            black: true,
            text: true,
            background: false,
        };
        playback.restore(Position::Row(100), flags);
        assert_eq!(playback.position(), Position::Row(7));
        assert_eq!(playback.clear(), flags);
        assert_eq!(playback.output(), OutputState::Black);

        playback.restore(Position::Row(3), Clear::default());
        assert_eq!(playback.position(), Position::Row(3));
        assert_eq!(playback.output(), show(Some("a1"), true));

        playback.restore(
            Position::Detour {
                section: 0,
                slide: 1,
                left: 2,
            },
            Clear {
                black: false,
                text: false,
                background: true,
            },
        );
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 2,
            }
        );
        assert_eq!(playback.output(), show(Some("a2"), false));

        playback.restore(
            Position::Detour {
                section: 9,
                slide: 0,
                left: 2,
            },
            Clear::default(),
        );
        assert_eq!(playback.position(), Position::Row(2));

        playback.restore(
            Position::Detour {
                section: 0,
                slide: 5,
                left: 4,
            },
            Clear::default(),
        );
        assert_eq!(playback.position(), Position::Row(4));

        playback.restore(
            Position::Detour {
                section: 0,
                slide: 0,
                left: 40,
            },
            Clear::default(),
        );
        assert_eq!(playback.position(), Position::Row(7));

        playback.restore(
            Position::Detour {
                section: 9,
                slide: 0,
                left: usize::MAX,
            },
            Clear::default(),
        );
        assert_eq!(playback.position(), Position::Row(7));
    }

    #[test]
    fn rebuild_keeps_the_step_and_slide_and_falls_back_when_it_is_gone() {
        let (mut song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        // Row 4 is step 2, slide 1 ("a2"). An extra B slide shifts that row to index 5.
        assert!(playback.apply(Command::GoTo(4)));
        assert!(playback.apply(Command::ToggleClearBackground));
        song.sections[0].lines = section("A", &["a1", "--", "changed"]).lines;
        song.sections[1].lines = section("B", &["b", "--", "b2"]).lines;
        assert!(playback.rebuild(&song, &arrangement, 2));
        assert_eq!(playback.rows()[4].slide, 0);
        assert_eq!(playback.position(), Position::Row(5));
        assert_eq!(playback.rows()[5].step, 2);
        assert_eq!(playback.rows()[5].slide, 1);
        assert_eq!(playback.rows()[5].text, "changed");
        assert!(playback.clear().background);
        assert_eq!(playback.output(), show(Some("changed"), false));

        // Step 1 no longer has a slide. The last row at step <= 1 is step 0's second slide.
        let (song, _) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(2)));
        let without_b = vec![
            Step::Section(0),
            Step::Section(3),
            Step::Section(0),
            Step::Section(2),
            Step::Instrumental,
        ];
        assert!(playback.rebuild(&song, &without_b, 2));
        assert_eq!(playback.position(), Position::Row(1));
        assert_eq!(playback.rows()[1].step, 0);
        assert_eq!(playback.rows()[1].slide, 1);
        assert_eq!(playback.rows()[1].text, "a2");

        // Nothing remains at step <= 0, so the position is row 0 of whatever is left.
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(1)));
        let later = vec![Step::Section(3), Step::Section(9), Step::Section(0)];
        assert!(playback.rebuild(&song, &later, 2));
        assert!(playback.rows().iter().all(|row| row.step > 0));
        assert_eq!(playback.position(), Position::Row(0));
        assert_eq!(playback.rows()[0].step, 2);
        assert_eq!(playback.rows()[0].text, "a1");
    }

    #[test]
    fn rebuild_keeps_a_detour_while_its_slide_exists() {
        let (mut song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(7)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Next));
        song.sections[0].lines = section("A", &["a1", "--", "changed"]).lines;
        assert!(playback.rebuild(&song, &[Step::Section(0)], 2));
        // The section and slide survived a shorter arrangement, so `left` is kept even though
        // it is past the new rows.
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 7,
            }
        );
        assert_eq!(playback.output(), show(Some("changed"), true));
        assert_eq!(playback.rows().len(), 2);
        assert!(playback.apply(Command::Previous));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 7,
            }
        );
        assert!(playback.apply(Command::Previous));
        assert_eq!(playback.position(), Position::Row(1));

        let (mut song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(3)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Next));
        song.sections[0].lines = section("A", &["only"]).lines;
        assert!(playback.rebuild(&song, &arrangement, 2));
        assert_eq!(playback.position(), Position::Row(3));
        assert_eq!(playback.rows()[3].text, "c1");

        let (mut song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(7)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Next));
        song.sections[0].lines = section("A", &["only"]).lines;
        assert!(playback.rebuild(&song, &[Step::Section(0)], 2));
        assert_eq!(playback.position(), Position::Row(0));
        assert_eq!(playback.output(), show(Some("only"), true));
    }

    #[test]
    fn rebuild_of_an_empty_arrangement_leaves_playback_unchanged() {
        let (song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoTo(4)));
        assert!(playback.apply(Command::ToggleClearText));
        let rows_before = playback.rows().to_vec();
        let position = playback.position();
        let clear = playback.clear();
        let output = playback.output();

        assert!(!playback.rebuild(&song, &[], 2));
        assert!(!playback.rebuild(&song, &[Step::Section(3), Step::Section(9)], 2));
        assert_eq!(playback.rows(), rows_before.as_slice());
        assert_eq!(playback.position(), position);
        assert_eq!(playback.clear(), clear);
        assert_eq!(playback.output(), output);
    }

    #[test]
    fn rebuild_on_a_max_lines_change_keeps_the_step_and_slide() {
        let song = song(
            vec![
                section("A", &["a", "b", "c", "d"]),
                section("B", &["e", "f", "g", "h"]),
            ],
            vec![Step::Section(0), Step::Section(1)],
        );
        let arrangement = song.arrangement.clone();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        // max_lines 2: A0 "a\nb", A1 "c\nd", B0 "e\nf", B1 "g\nh". Row 2 is step 1, slide 0.
        assert!(playback.apply(Command::GoTo(2)));
        assert_eq!(playback.rows()[2].text, "e\nf");
        assert!(playback.rebuild(&song, &arrangement, 1));
        // Step 0 now has four slides, so step 1 slide 0 moves, and the position follows it.
        assert_eq!(playback.rows()[4].step, 1);
        assert_eq!(playback.rows()[4].slide, 0);
        assert_eq!(playback.rows()[4].text, "e");
        assert_eq!(playback.position(), Position::Row(4));

        // Slide 0 still exists when more lines fit on it, so the position stays on that slide.
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.rebuild(&song, &arrangement, 4));
        assert_eq!(playback.position(), Position::Row(0));
        assert_eq!(playback.rows()[0].step, 0);
        assert_eq!(playback.rows()[0].slide, 0);
        assert_eq!(playback.rows()[0].text, "a\nb\nc\nd");
        assert_eq!(playback.rows().len(), 2);

        // A detour slide that still exists keeps its section, slide and `left`.
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Next));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 0,
            }
        );
        assert!(playback.rebuild(&song, &arrangement, 1));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 0,
            }
        );
    }

    #[test]
    fn set_template_is_on_the_output_and_survives_a_rebuild() {
        let (song, arrangement) = fixture();
        let mut playback = Playback::new(&song, &arrangement, 2).expect("rows");
        playback.set_template(TemplateKey(3));
        assert_eq!(
            playback.output(),
            OutputState::Show {
                text: Some("a1".to_owned()),
                background: Some(BackgroundKey::BUILT_IN),
                template: TemplateKey(3),
            }
        );
        assert!(playback.rebuild(&song, &arrangement, 1));
        assert!(matches!(
            playback.output(),
            OutputState::Show {
                template: TemplateKey(3),
                ..
            }
        ));
    }

    #[test]
    fn next_position_is_always_where_next_goes() {
        let mut playback = start();
        for command in [
            Command::GoToSection(1),
            Command::GoToSection(0),
            Command::GoToSection(1),
            Command::GoTo(0),
        ] {
            playback.apply(command);
            for _ in 0..20 {
                let said = playback.next_position();
                let before = playback.position();
                let moved = playback.apply(Command::Next);
                assert_eq!(moved, said.is_some());
                assert_eq!(playback.position(), said.unwrap_or(before));
            }
        }
    }

    #[test]
    fn previous_and_next_stop_at_the_ends_and_a_detour_can_still_leave() {
        let mut playback = start();
        assert!(!playback.would_move(Command::Previous));
        assert!(playback.would_move(Command::Next));
        assert!(!playback.would_move(Command::ToggleBlack));

        while playback.would_move(Command::Next) {
            assert!(playback.apply(Command::Next));
        }
        assert!(matches!(playback.position(), Position::Row(7)));
        assert!(!playback.would_move(Command::Next));
        assert!(playback.would_move(Command::Previous));

        assert!(playback.apply(Command::GoToSection(0)));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 0,
                left: 7,
            }
        );
        assert!(playback.would_move(Command::Previous));
        assert!(playback.would_move(Command::Next));
        assert!(playback.apply(Command::Next));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 7,
            }
        );
        assert!(!playback.would_move(Command::Next));
        assert!(playback.would_move(Command::Previous));
    }

    #[test]
    fn can_next_is_false_on_the_last_row_and_a_detour_that_cannot_return() {
        let mut playback = start();
        assert!(playback.can_next());

        assert!(playback.apply(Command::GoTo(7)));
        assert!(!playback.can_next());
        assert!(matches!(playback.position(), Position::Row(7)));

        // Section A still has another slide, so Next would move, then it would not.
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.can_next());
        assert!(playback.apply(Command::Next));
        assert_eq!(
            playback.position(),
            Position::Detour {
                section: 0,
                slide: 1,
                left: 7,
            }
        );
        assert!(!playback.can_next());
    }
}
