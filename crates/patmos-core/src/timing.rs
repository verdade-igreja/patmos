//! How long each slide stays on the output, in milliseconds.
//!
//! A section slide's duration lives in [`Timing::slides`] under `(section, slide)` and applies
//! wherever that slide repeats. [`Timing::overrides`] is one occurrence sung differently, keyed by
//! `(arrangement step, slide)`. [`Timing::instrumentals`] is an instrumental step, keyed by the
//! arrangement step.
//!
//! [`Timing::duration`] reads an instrumental row (`section: None`) from `instrumentals`, and a
//! section row from `overrides` then `slides`. [`Timing::detour_duration`] reads `slides` only.
//! A stored duration is clamped to 300 ms–120 s when it is read. The maps themselves stay as
//! stored, and [`write`] / [`parse`] round-trip those integers.
//!
//! [`Timing::prune`] drops keys that do not name a current section slide or arrangement step.
//! It does not renumber: removing a section or a step from the middle shifts later indices, and
//! a key that still lands on something of the right shape is kept. Slide counts come from
//! [`crate::Section::slides`], so `max_lines` of 0 counts as 1.
//!
//! The text form is one entry per line: `s <section> <slide> <ms>`, `o <step> <slide> <ms>`,
//! `i <step> <ms>`. [`parse`] strips a leading BOM and turns `\r\n` and `\r` into `\n`. Blank
//! lines are ignored. Any other line that is not one of those entries, or that repeats a key, is
//! a [`TimingError`] on that 1-based line. [`write`] emits slides, then overrides, then
//! instrumentals, each in key order, and ends with `\n` when it is not empty.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::{Row, Song, Step};

/// Shortest slide duration, in milliseconds.
const MIN_MS: u32 = 300;
/// Longest slide duration, in milliseconds (120 s).
const MAX_MS: u32 = 120_000;

/// How long each slide of a song stays on the output, in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Timing {
    /// Duration of each section slide, wherever it repeats.
    pub slides: BTreeMap<(usize, usize), u32>,
    /// One occurrence recorded again: `(arrangement step, slide)` overrides [`Self::slides`].
    pub overrides: BTreeMap<(usize, usize), u32>,
    /// Instrumental steps, keyed by arrangement step.
    pub instrumentals: BTreeMap<usize, u32>,
}

/// A timing file [`parse`] rejected, naming the 1-based line in the normalised text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimingError {
    /// 1-based line in the normalised text.
    pub line: usize,
}

impl Timing {
    /// The duration of `row`, or `None` when it has no timing.
    ///
    /// An instrumental row (`section: None`) reads [`Self::instrumentals`] at `row.step`. A
    /// section row reads [`Self::overrides`] at `(row.step, row.slide)`, otherwise
    /// [`Self::slides`] at `(section, slide)`. The stored milliseconds are clamped to
    /// 300 ms–120 s.
    pub fn duration(&self, row: &Row) -> Option<u32> {
        let ms = match row.section {
            None => self.instrumentals.get(&row.step).copied(),
            Some(section) => self
                .overrides
                .get(&(row.step, row.slide))
                .or_else(|| self.slides.get(&(section, row.slide)))
                .copied(),
        };
        ms.map(clamp_ms)
    }

    /// Duration of a detour slide: [`Self::slides`] at `(section, slide)`, clamped to
    /// 300 ms–120 s. Overrides are not used.
    pub fn detour_duration(&self, section: usize, slide: usize) -> Option<u32> {
        self.slides.get(&(section, slide)).copied().map(clamp_ms)
    }

    /// Indices of `rows` that still need a timing, in order.
    pub fn missing(&self, rows: &[Row]) -> Vec<usize> {
        rows.iter()
            .enumerate()
            .filter_map(|(index, row)| self.duration(row).is_none().then_some(index))
            .collect()
    }

    /// Drops entries whose section, slide or step no longer exists, keeping the rest.
    ///
    /// A slide key is kept when that section still has that slide at `max_lines`. An override is
    /// kept when that arrangement step is still a section step with that slide. An instrumental
    /// key is kept when that step is still [`Step::Instrumental`]. `max_lines` of 0 counts as 1,
    /// matching [`crate::Section::slides`]. Indices are not renumbered.
    pub fn prune(&mut self, song: &Song, arrangement: &[Step], max_lines: usize) {
        let counts: Vec<usize> = song
            .sections
            .iter()
            .map(|section| section.slides(max_lines).len())
            .collect();
        let count = |section: usize| counts.get(section).copied().unwrap_or(0);
        self.slides
            .retain(|&(section, slide), _| slide < count(section));
        self.overrides
            .retain(|&(step, slide), _| match arrangement.get(step).copied() {
                Some(Step::Section(section)) => slide < count(section),
                _ => false,
            });
        self.instrumentals
            .retain(|&step, _| matches!(arrangement.get(step).copied(), Some(Step::Instrumental)));
    }
}

impl fmt::Display for TimingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad timing on line {}", self.line)
    }
}

impl Error for TimingError {}

/// Writes the compact text form. See the module docs for the line shape and the order.
pub fn write(timing: &Timing) -> String {
    let mut out = String::new();
    for (&(section, slide), &ms) in &timing.slides {
        push_line(&mut out, &format!("s {section} {slide} {ms}"));
    }
    for (&(step, slide), &ms) in &timing.overrides {
        push_line(&mut out, &format!("o {step} {slide} {ms}"));
    }
    for (&step, &ms) in &timing.instrumentals {
        push_line(&mut out, &format!("i {step} {ms}"));
    }
    out
}

/// Parses the compact text form. See the module docs for what is accepted and which line an
/// error names.
pub fn parse(text: &str) -> Result<Timing, TimingError> {
    let normalised = normalise(text);
    let mut timing = Timing::default();
    for (index, line) in normalised.split('\n').enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        parse_entry(&mut timing, trimmed, line_no)?;
    }
    Ok(timing)
}

fn clamp_ms(ms: u32) -> u32 {
    ms.clamp(MIN_MS, MAX_MS)
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push('\n');
}

fn normalise(text: &str) -> String {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn parse_entry(timing: &mut Timing, line: &str, line_no: usize) -> Result<(), TimingError> {
    let mut parts = line.split_whitespace();
    let kind = parts.next().ok_or(TimingError { line: line_no })?;
    match kind {
        "s" => {
            let section = parse_usize(parts.next(), line_no)?;
            let slide = parse_usize(parts.next(), line_no)?;
            let ms = parse_u32(parts.next(), line_no)?;
            reject_extra(parts.next(), line_no)?;
            insert(&mut timing.slides, (section, slide), ms, line_no)?;
        }
        "o" => {
            let step = parse_usize(parts.next(), line_no)?;
            let slide = parse_usize(parts.next(), line_no)?;
            let ms = parse_u32(parts.next(), line_no)?;
            reject_extra(parts.next(), line_no)?;
            insert(&mut timing.overrides, (step, slide), ms, line_no)?;
        }
        "i" => {
            let step = parse_usize(parts.next(), line_no)?;
            let ms = parse_u32(parts.next(), line_no)?;
            reject_extra(parts.next(), line_no)?;
            insert(&mut timing.instrumentals, step, ms, line_no)?;
        }
        _ => return Err(TimingError { line: line_no }),
    }
    Ok(())
}

fn parse_usize(token: Option<&str>, line: usize) -> Result<usize, TimingError> {
    parse_token(token, line)
}

fn parse_u32(token: Option<&str>, line: usize) -> Result<u32, TimingError> {
    parse_token(token, line)
}

fn parse_token<T: std::str::FromStr>(token: Option<&str>, line: usize) -> Result<T, TimingError> {
    token
        .and_then(|token| token.parse().ok())
        .ok_or(TimingError { line })
}

fn reject_extra(extra: Option<&str>, line: usize) -> Result<(), TimingError> {
    if extra.is_some() {
        Err(TimingError { line })
    } else {
        Ok(())
    }
}

fn insert<K>(map: &mut BTreeMap<K, u32>, key: K, ms: u32, line: usize) -> Result<(), TimingError>
where
    K: Ord,
{
    if map.insert(key, ms).is_some() {
        Err(TimingError { line })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Timing, parse, write};
    use crate::{Row, Section, Song, Step};

    fn row(step: usize, section: Option<usize>, slide: usize) -> Row {
        Row {
            step,
            section,
            slide,
            first_of_step: slide == 0,
            text: String::new(),
        }
    }

    fn section(label: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: String::new(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    fn built(sections: Vec<Section>, arrangement: Vec<Step>) -> Song {
        Song {
            title: "T".to_owned(),
            sections,
            arrangement,
            ..Song::default()
        }
    }

    fn stored(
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

    /// Section A has two slides, B and C one each. Steps: A, instrumental, B, C.
    fn arranged() -> (Song, Vec<Step>) {
        let arrangement = vec![
            Step::Section(0),
            Step::Instrumental,
            Step::Section(1),
            Step::Section(2),
        ];
        let song = built(
            vec![
                section("A", &["a", "b", "c", "d"]),
                section("B", &["e", "f"]),
                section("C", &["g", "h"]),
            ],
            arrangement.clone(),
        );
        (song, arrangement)
    }

    /// Valid entries plus keys that already name nothing.
    fn populated() -> Timing {
        stored(
            &[
                ((0, 0), 1_000),
                ((0, 1), 1_100),
                ((1, 0), 2_000),
                ((2, 0), 3_000),
                ((9, 0), 9_000),
            ],
            &[
                ((0, 0), 1_500),
                ((0, 1), 1_600),
                ((0, 5), 1_700),
                ((1, 0), 4_400),
                ((2, 0), 2_200),
                ((2, 1), 2_210),
                ((3, 0), 3_300),
                ((8, 0), 8_800),
            ],
            &[(0, 5_100), (1, 5_000), (4, 5_400)],
        )
    }

    #[test]
    fn override_beats_the_section_slide() {
        let mut timing = Timing::default();
        timing.slides.insert((0, 0), 1_000);
        timing.slides.insert((0, 1), 1_500);
        timing.overrides.insert((2, 0), 2_500);

        assert_eq!(timing.duration(&row(0, Some(0), 0)), Some(1_000));
        assert_eq!(timing.duration(&row(2, Some(0), 0)), Some(2_500));
        assert_eq!(timing.duration(&row(2, Some(0), 1)), Some(1_500));
        assert_eq!(timing.duration(&row(1, Some(0), 0)), Some(1_000));
        assert_eq!(timing.detour_duration(0, 0), Some(1_000));
        assert_eq!(timing.detour_duration(0, 1), Some(1_500));
        assert_eq!(timing.detour_duration(1, 0), None);
    }

    #[test]
    fn instrumental_steps_read_their_own_duration() {
        let mut timing = Timing::default();
        timing.instrumentals.insert(4, 8_000);
        timing.slides.insert((0, 0), 1_000);
        timing.overrides.insert((4, 0), 9_999);

        assert_eq!(timing.duration(&row(4, None, 0)), Some(8_000));
        assert_eq!(timing.duration(&row(4, None, 3)), Some(8_000));
        assert_eq!(timing.duration(&row(5, None, 0)), None);
        assert_eq!(timing.duration(&row(4, Some(0), 0)), Some(9_999));
    }

    #[test]
    fn missing_rows_are_the_ones_without_a_duration() {
        let mut timing = Timing::default();
        timing.slides.insert((0, 0), 1_000);
        timing.overrides.insert((2, 1), 1_800);
        timing.instrumentals.insert(3, 4_000);
        let rows = vec![
            row(0, Some(0), 0),
            row(0, Some(0), 1),
            row(2, Some(0), 1),
            row(2, Some(1), 0),
            row(3, None, 0),
            row(4, None, 0),
        ];
        assert_eq!(timing.missing(&rows), vec![1, 3, 5]);
        assert_eq!(timing.missing(&[]), Vec::<usize>::new());
    }

    #[test]
    fn prune_drops_a_section_that_was_removed() {
        let (mut song, arrangement) = arranged();
        song.sections.pop();
        let mut timing = populated();
        timing.prune(&song, &arrangement, 2);
        assert_eq!(
            timing,
            stored(
                &[((0, 0), 1_000), ((0, 1), 1_100), ((1, 0), 2_000)],
                &[((0, 0), 1_500), ((0, 1), 1_600), ((2, 0), 2_200)],
                &[(1, 5_000)],
            )
        );
    }

    #[test]
    fn prune_drops_a_slide_when_the_section_has_fewer_lines() {
        let (mut song, arrangement) = arranged();
        song.sections[0].lines = section("A", &["a", "b"]).lines;
        let mut timing = populated();
        timing.prune(&song, &arrangement, 2);
        assert_eq!(
            timing,
            stored(
                &[((0, 0), 1_000), ((1, 0), 2_000), ((2, 0), 3_000)],
                &[((0, 0), 1_500), ((2, 0), 2_200), ((3, 0), 3_300),],
                &[(1, 5_000)],
            )
        );

        // `max_lines` of 0 counts as 1, so both lines are still slides.
        let mut timing = stored(&[((0, 0), 1_000), ((0, 1), 1_100)], &[], &[]);
        let short = built(vec![section("A", &["a", "b"])], vec![]);
        timing.prune(&short, &[], 0);
        assert_eq!(
            timing,
            stored(&[((0, 0), 1_000), ((0, 1), 1_100)], &[], &[])
        );
        timing.prune(&short, &[], 2);
        assert_eq!(timing, stored(&[((0, 0), 1_000)], &[], &[]));
    }

    #[test]
    fn prune_drops_a_step_that_was_removed() {
        let (song, mut arrangement) = arranged();
        arrangement.pop();
        let mut timing = populated();
        timing.prune(&song, &arrangement, 2);
        assert_eq!(
            timing,
            stored(
                &[
                    ((0, 0), 1_000),
                    ((0, 1), 1_100),
                    ((1, 0), 2_000),
                    ((2, 0), 3_000),
                ],
                &[((0, 0), 1_500), ((0, 1), 1_600), ((2, 0), 2_200)],
                &[(1, 5_000)],
            )
        );

        // The instrumental step is gone, and so is every override past the new end.
        let mut timing = populated();
        timing.prune(&song, &[Step::Section(0)], 2);
        assert_eq!(
            timing,
            stored(
                &[
                    ((0, 0), 1_000),
                    ((0, 1), 1_100),
                    ((1, 0), 2_000),
                    ((2, 0), 3_000),
                ],
                &[((0, 0), 1_500), ((0, 1), 1_600)],
                &[],
            )
        );
    }

    #[test]
    fn durations_are_clamped_to_300_ms_through_120_s() {
        let mut timing = Timing::default();
        timing.slides.insert((0, 0), 0);
        timing.slides.insert((0, 1), 299);
        timing.slides.insert((0, 2), 300);
        timing.slides.insert((1, 0), 120_000);
        timing.slides.insert((1, 1), 120_001);
        timing.slides.insert((2, 0), 5_000);
        timing.overrides.insert((4, 0), 50);
        timing.instrumentals.insert(7, u32::MAX);

        assert_eq!(timing.duration(&row(0, Some(0), 0)), Some(300));
        assert_eq!(timing.detour_duration(0, 0), Some(300));
        assert_eq!(timing.detour_duration(0, 1), Some(300));
        assert_eq!(timing.detour_duration(0, 2), Some(300));
        assert_eq!(timing.detour_duration(1, 0), Some(120_000));
        assert_eq!(timing.detour_duration(1, 1), Some(120_000));
        assert_eq!(timing.duration(&row(4, Some(2), 0)), Some(300));
        assert_eq!(timing.duration(&row(0, Some(2), 0)), Some(5_000));
        assert_eq!(timing.duration(&row(7, None, 0)), Some(120_000));
        assert!(timing.missing(&[row(0, Some(0), 0)]).is_empty());
    }

    #[test]
    fn parse_of_write_round_trips() {
        let stored = stored(
            &[((0, 0), 10), ((0, 1), 1_500), ((1, 0), 2_000)],
            &[((2, 1), 1_700), ((3, 0), 1_800)],
            &[(1, 4_000), (4, 9_000)],
        );
        let text = "\
s 0 0 10
s 0 1 1500
s 1 0 2000
o 2 1 1700
o 3 0 1800
i 1 4000
i 4 9000
";
        assert_eq!(write(&stored), text);
        assert_eq!(parse(text).unwrap(), stored);
        assert_eq!(parse(&write(&stored)).unwrap(), stored);
        assert_eq!(write(&parse(text).unwrap()), text);

        let reordered = "\u{FEFF}i 4 9000\r\n\r\n  o 3 0 1800 \n\ns 1 0 2000\r\ns 0 1 1500\ns 0 0 10\no 2 1 1700\ni 1 4000\n";
        assert_eq!(parse(reordered).unwrap(), stored);

        assert_eq!(write(&Timing::default()), "");
        assert_eq!(parse("").unwrap(), Timing::default());
        assert_eq!(parse("\n\n").unwrap(), Timing::default());
        assert_eq!(
            parse(&write(&Timing::default())).unwrap(),
            Timing::default()
        );
    }

    #[test]
    fn parse_errors_name_the_line() {
        let cases = [
            ("nope", 1),
            ("S 0 0 1000", 1),
            ("s 0 0", 1),
            ("s 0 0 1000 extra", 1),
            ("i 1", 1),
            ("i 1 2 3", 1),
            ("o 1 2", 1),
            ("s x 0 1000", 1),
            ("s 0 0 -1", 1),
            ("s 0 0 4294967296", 1),
            ("s 0 0 1000\nnope", 2),
            ("s 0 0 1000\r\nnope", 2),
            ("\n\nnope", 3),
            ("s 0 0 1000\ns 0 0 2000", 2),
            ("i 1 1000\ni 1 2000", 2),
            ("o 1 0 1000\no 1 0 2000", 2),
        ];
        for (text, line) in cases {
            let err = parse(text).expect_err(text);
            assert_eq!(err.line, line, "{text:?}");
            assert_eq!(
                err.to_string(),
                format!("bad timing on line {line}"),
                "{text:?}"
            );
        }
    }
}
