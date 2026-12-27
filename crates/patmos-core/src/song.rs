//! A song: sections of lyrics, the arrangement, and how lines become slides. No I/O.

use std::error::Error;
use std::fmt;
use std::ops::Range;

/// Lines per slide until templates choose otherwise.
pub const DEFAULT_MAX_LINES: usize = 2;

const SLIDE_BREAK: &str = "--";
/// A line that starts with this is a comment: a whole block of them is a note, and one inside a
/// lyric block is never projected.
const COMMENT_PREFIX: &str = "//";
const HASH_LYRIC_PREFIX: &str = "## ";

/// How a section's lines become slides when it has no `--` break.
///
/// `Lines(0)` counts as `Lines(1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideRule {
    /// The whole section is one slide.
    Paragraph,
    /// Consecutive chunks of this many lines.
    Lines(usize),
}

impl Default for SlideRule {
    fn default() -> Self {
        SlideRule::Lines(DEFAULT_MAX_LINES)
    }
}

impl SlideRule {
    /// Lines in one slide of a section that has `total` projected lines (at least 1).
    fn chunk(self, total: usize) -> usize {
        match self {
            SlideRule::Paragraph => total.max(1),
            SlideRule::Lines(lines) => lines.max(1),
        }
    }
}

/// A named part of a song whose text exists only once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Short unique label inside the song: 1–8 ASCII letters or digits, e.g. "1", "C", "V2".
    pub label: String,
    /// Display name, e.g. "Refrão". Empty means the UI shows a generated name
    /// (Fluent `section-default-name`, "Seção {n}" with n = index + 1).
    pub name: String,
    /// Non-empty trimmed lines. A line that is exactly `--` is a tagged slide break. A line that
    /// starts with `//` is a comment: when every line is one, the section is a note
    /// ([`Section::is_note`]); otherwise it is never part of a slide.
    pub lines: Vec<String>,
}

/// One step of an arrangement. `Section` is an index into [`Song::sections`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Section(usize),
    Instrumental,
}

/// What the first lines of a paste in "Nova música" are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstLines {
    /// The first line is the title, not lyrics.
    pub title: bool,
    /// The line after the title is who wrote the song. It counts only with `title`.
    pub artist: bool,
}

impl Default for FirstLines {
    fn default() -> Self {
        Self {
            title: true,
            artist: false,
        }
    }
}

/// Where the first two lines with text are in a paste, counted from 0 with the empty ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PasteHead {
    pub first: Option<usize>,
    pub second: Option<usize>,
    /// The second is right under the first, has an empty line after it, and is not the name of a
    /// stanza: it reads like an author, not like lyrics.
    pub second_alone: bool,
}

impl PasteHead {
    pub fn of(text: &str) -> Self {
        let lines: Vec<String> = text.lines().map(normalise_pasted_line).collect();
        let mut full = (0..lines.len()).filter(|index| !lines[*index].is_empty());
        let (first, second, third) = (full.next(), full.next(), full.next());
        Self {
            first,
            second,
            second_alone: match (first, second, third) {
                (Some(first), Some(second), Some(third)) => {
                    second == first + 1
                        && third > second + 1
                        && stanza_label(&lines[second]).is_none()
                }
                _ => false,
            },
        }
    }
}

/// A song and the order its sections are sung.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Song {
    pub title: String,
    /// May be empty.
    pub artist: String,
    /// Musical key. May be empty.
    pub key: String,
    /// Other header lines, in order, written back as read.
    pub extra: Vec<(String, String)>,
    /// How sections without `--` breaks become slides.
    pub slide_rule: SlideRule,
    pub sections: Vec<Section>,
    pub arrangement: Vec<Step>,
}

/// The lines of one slide, as a range into [`Section::lines`] and the text shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlideText {
    /// The lines of [`Section::lines`] this slide shows. `--` lines are never inside the range.
    pub lines: Range<usize>,
    /// Those lines joined with `\n`.
    pub text: String,
}

/// Why [`Song::validate`] rejected a song.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongError {
    EmptyTitle,
    /// Leading or trailing whitespace, or a `\n` or `\r`, in the title.
    BadTitle,
    /// Leading or trailing whitespace, or a `\n` or `\r`, in the artist.
    BadArtist,
    /// Leading or trailing whitespace, or a `\n` or `\r`, in the key.
    BadKey,
    /// Empty, longer than 8, or not ASCII alphanumeric.
    BadLabel(String),
    DuplicateLabel(String),
    /// The section name has leading or trailing whitespace, or a `\n` or `\r`.
    /// `section` is a 0-based index into [`Song::sections`].
    BadSectionName {
        section: usize,
    },
    /// Empty after trimming, starting with `## `, starting or ending with whitespace,
    /// or containing a `\n` or `\r`.
    BadLine {
        section: usize,
        line: usize,
    },
    /// Not `[a-z_]+`, or one of `title`, `artist`, `key`, `slide_rule`, `arrangement`.
    /// `index` is a 0-based index into [`Song::extra`].
    BadExtraName {
        index: usize,
        name: String,
    },
    /// Leading or trailing whitespace, or a `\n` or `\r`, in an extra value.
    /// `index` is a 0-based index into [`Song::extra`].
    BadExtraValue {
        index: usize,
    },
    /// An arrangement step names a section index that does not exist.
    MissingSection(usize),
    /// The arrangement is not empty, and the song has no sections.
    ///
    /// A file with no `##` line is read as pasted text and drops the arrangement, so this song
    /// cannot round-trip.
    ArrangementWithoutSections,
}

impl fmt::Display for SongError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SongError::EmptyTitle => write!(f, "song title is empty"),
            SongError::BadTitle => {
                write!(f, "song title has surrounding whitespace or a newline")
            }
            SongError::BadArtist => {
                write!(f, "song artist has surrounding whitespace or a newline")
            }
            SongError::BadKey => write!(f, "song key has surrounding whitespace or a newline"),
            SongError::BadLabel(label) => write!(f, "bad section label {label:?}"),
            SongError::DuplicateLabel(label) => write!(f, "duplicate section label {label:?}"),
            SongError::BadSectionName { section } => {
                write!(
                    f,
                    "section {section} name has surrounding whitespace or a newline"
                )
            }
            SongError::BadLine { section, line } => {
                write!(f, "bad line {line} in section {section}")
            }
            SongError::BadExtraName { index, name } => {
                write!(f, "bad extra name {name:?} at {index}")
            }
            SongError::BadExtraValue { index } => {
                write!(
                    f,
                    "extra value {index} has surrounding whitespace or a newline"
                )
            }
            SongError::MissingSection(index) => {
                write!(f, "arrangement references missing section {index}")
            }
            SongError::ArrangementWithoutSections => {
                write!(f, "arrangement is set but the song has no sections")
            }
        }
    }
}

impl Error for SongError {}

impl Song {
    /// Builds a song from pasted lyrics.
    ///
    /// The title is trimmed. A title that is only whitespace is stored empty. An internal newline
    /// in the title is kept, and [`Song::validate`] then rejects it.
    ///
    /// A leading BOM is stripped, newlines are normalised, and each line is trimmed. Leading and
    /// trailing blank lines are dropped. Blocks separated by blank lines become sections; identical
    /// blocks (case-sensitive) are one section, and every occurrence is recorded in the arrangement.
    /// Labels are `"1"`, `"2"`, … in order of first appearance. After trimming, a line that starts
    /// with `## ` keeps that text, with the space rewritten to a non-breaking space.
    /// Empty or whitespace-only text yields no sections and an empty arrangement.
    ///
    /// A block whose lines all start with `//` is a note: its own section (never merged with
    /// another), kept with its `//` lines. A `//` line inside any other block is dropped. When the
    /// first line of a block is `[Name]`, that is the section's name and not a lyric line; a block
    /// that is only `[Name]` adds the section of that name (compared ignoring case) to the
    /// arrangement again, and is dropped when no section has that name. The slide rule is the default.
    pub fn from_pasted(title: &str, text: &str) -> Song {
        let mut sections: Vec<Section> = Vec::new();
        let mut arrangement = Vec::new();
        for block in pasted_blocks(text) {
            if block.iter().all(|line| is_comment(line)) {
                arrangement.push(Step::Section(sections.len()));
                sections.push(Section {
                    label: (sections.len() + 1).to_string(),
                    name: String::new(),
                    lines: block,
                });
                continue;
            }
            let mut lines: Vec<String> =
                block.into_iter().filter(|line| !is_comment(line)).collect();
            let name = block_name(&lines[0]);
            if name.is_some() {
                lines.remove(0);
            }
            let name = name.unwrap_or_default();
            if lines.is_empty() {
                let again = sections
                    .iter()
                    .position(|section| section.name.to_lowercase() == name.to_lowercase());
                if let Some(index) = again {
                    arrangement.push(Step::Section(index));
                }
                continue;
            }
            let index = sections
                .iter()
                .position(|section| section.lines == lines && !section.is_note());
            let index = if let Some(index) = index {
                index
            } else {
                let index = sections.len();
                sections.push(Section {
                    label: (index + 1).to_string(),
                    name,
                    lines,
                });
                index
            };
            arrangement.push(Step::Section(index));
        }
        Song {
            title: title.trim().to_owned(),
            sections,
            arrangement,
            ..Song::default()
        }
    }

    /// What "Nova música" makes of a paste. The first line is the title; the rest is read like
    /// [`Song::from_pasted`], with what lyrics copied from a site often carry:
    ///
    /// - A stanza whose first line is a short label ending in `:` ("Refrão:", "Chorus:",
    ///   "Ponte:") is named by it.
    /// - A stanza of one line ending in `…` or `...` that starts an earlier stanza repeats it.
    /// - A stanza left without a name is called `verse` and its number ("Verso 1", "Verso 2").
    pub fn from_new_paste(text: &str, verse: &str) -> Song {
        Song::from_new_paste_as(text, verse, FirstLines::default())
    }

    /// [`Song::from_new_paste`] with the first lines read as `first` says. With no title line the
    /// whole paste is lyrics, and their first line is also the title, so the song can be saved.
    pub fn from_new_paste_as(text: &str, verse: &str, first: FirstLines) -> Song {
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        let normalised = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines = normalised.split('\n');
        let mut head = || {
            lines
                .by_ref()
                .map(normalise_pasted_line)
                .find(|line| !line.is_empty())
                .unwrap_or_default()
        };
        let title = if first.title { head() } else { String::new() };
        let artist = if first.title && first.artist {
            head()
        } else {
            String::new()
        };
        let rest: Vec<&str> = lines.collect();
        let mut named = Vec::new();
        for block in pasted_blocks(&rest.join("\n")) {
            match stanza_label(&block[0]) {
                Some(label) if block.len() > 1 => {
                    named.push(format!("[{label}]"));
                    named.extend(block.into_iter().skip(1));
                }
                _ => named.extend(block),
            }
            named.push(String::new());
        }
        let mut song = Song::from_pasted(&title, &named.join("\n"));
        song.artist = artist;
        if !first.title {
            song.title = song
                .sections
                .iter()
                .find(|section| !section.is_note())
                .and_then(|section| section.lines.first())
                .cloned()
                .unwrap_or_default();
        }
        song.fold_abbreviated_repeats();
        let mut count = 0;
        for section in &mut song.sections {
            if section.name.is_empty() && !section.is_note() {
                count += 1;
                section.name = format!("{verse} {count}");
            }
        }
        song
    }

    /// A one-line section ending in an ellipsis that starts an earlier section becomes that
    /// section again in the arrangement.
    fn fold_abbreviated_repeats(&mut self) {
        let mut index = 0;
        while index < self.sections.len() {
            let earlier = match self.sections[index].lines.as_slice() {
                [only] => abbreviation(only).and_then(|stem| {
                    let stem = stem.to_lowercase();
                    self.sections[..index].iter().position(|section| {
                        !section.is_note()
                            && section
                                .lines
                                .first()
                                .is_some_and(|first| first.to_lowercase().starts_with(&stem))
                    })
                }),
                _ => None,
            };
            let Some(earlier) = earlier else {
                index += 1;
                continue;
            };
            self.sections.remove(index);
            for step in &mut self.arrangement {
                if let Step::Section(at) = step {
                    if *at == index {
                        *at = earlier;
                    } else if *at > index {
                        *at -= 1;
                    }
                }
            }
        }
        for (at, section) in self.sections.iter_mut().enumerate() {
            section.label = (at + 1).to_string();
        }
    }

    /// Every section once, in section order.
    pub fn default_arrangement(&self) -> Vec<Step> {
        (0..self.sections.len()).map(Step::Section).collect()
    }

    /// Checks the title, header fields, labels, lines and arrangement references.
    ///
    /// The first failure wins, in this order: an empty title; a title, artist or key with leading
    /// or trailing whitespace or a newline; each extra name, then that value; each section's
    /// label, then a duplicate of an earlier label, then its name, then each line; then a
    /// non-empty arrangement on a song with no sections; then each arrangement step.
    pub fn validate(&self) -> Result<(), SongError> {
        if self.title.is_empty() {
            return Err(SongError::EmptyTitle);
        }
        if bad_single_line(&self.title) {
            return Err(SongError::BadTitle);
        }
        if bad_single_line(&self.artist) {
            return Err(SongError::BadArtist);
        }
        if bad_single_line(&self.key) {
            return Err(SongError::BadKey);
        }
        for (index, (name, value)) in self.extra.iter().enumerate() {
            if !valid_extra_name(name) {
                return Err(SongError::BadExtraName {
                    index,
                    name: name.clone(),
                });
            }
            if bad_single_line(value) {
                return Err(SongError::BadExtraValue { index });
            }
        }
        for (section_index, section) in self.sections.iter().enumerate() {
            if !valid_label(&section.label) {
                return Err(SongError::BadLabel(section.label.clone()));
            }
            if self.sections[..section_index]
                .iter()
                .any(|earlier| earlier.label == section.label)
            {
                return Err(SongError::DuplicateLabel(section.label.clone()));
            }
            if bad_single_line(&section.name) {
                return Err(SongError::BadSectionName {
                    section: section_index,
                });
            }
            for (line_index, line) in section.lines.iter().enumerate() {
                if bad_line(line) {
                    return Err(SongError::BadLine {
                        section: section_index,
                        line: line_index,
                    });
                }
            }
        }
        if self.sections.is_empty() && !self.arrangement.is_empty() {
            return Err(SongError::ArrangementWithoutSections);
        }
        for step in &self.arrangement {
            if let Step::Section(index) = *step
                && index >= self.sections.len()
            {
                return Err(SongError::MissingSection(index));
            }
        }
        Ok(())
    }

    /// True when any section has a line other than `--` and a `//` comment.
    pub fn has_lyrics(&self) -> bool {
        self.sections.iter().any(|section| {
            section
                .lines
                .iter()
                .any(|line| line != SLIDE_BREAK && !is_comment(line))
        })
    }
}

impl Section {
    /// True when the section has lines and every one is a `//` comment: a note for the operator,
    /// shown as one empty slide.
    pub fn is_note(&self) -> bool {
        !self.lines.is_empty() && self.lines.iter().all(|line| is_comment(line))
    }

    /// The text of a note ([`Section::is_note`]): each line without its `//` and the spaces after
    /// it, joined with `\n`. `None` for a section that is not a note.
    pub fn note_text(&self) -> Option<String> {
        self.is_note().then(|| {
            self.lines
                .iter()
                .map(|line| line[COMMENT_PREFIX.len()..].trim())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }

    /// Slides of this section with `max_lines` lines each; see [`Section::slides_by`].
    /// `max_lines` of 0 counts as 1.
    pub fn slides(&self, max_lines: usize) -> Vec<SlideText> {
        self.slides_by(SlideRule::Lines(max_lines))
    }

    /// Slides of this section.
    ///
    /// A note is one slide with no text. Otherwise, `//` lines are never shown. When any line is
    /// exactly `--`, slides are the runs between those breaks; empty runs are dropped, and a run
    /// may be longer than the rule says. Otherwise the lines are consecutive chunks by `rule`.
    pub fn slides_by(&self, rule: SlideRule) -> Vec<SlideText> {
        if self.is_note() {
            return vec![SlideText {
                lines: 0..self.lines.len(),
                text: String::new(),
            }];
        }
        if self.lines.iter().any(|line| line == SLIDE_BREAK) {
            slides_between_breaks(&self.lines)
        } else {
            slides_in_chunks(&self.lines, rule)
        }
    }

    /// Replaces the lines of one slide, for `max_lines` lines per slide.
    /// See [`Section::replace_slide_by`].
    pub fn replace_slide(&mut self, slide: usize, new_lines: &[&str], max_lines: usize) {
        self.replace_slide_by(slide, new_lines, SlideRule::Lines(max_lines));
    }

    /// Replaces the lines of one slide.
    ///
    /// When the section has no `--` line yet, `--` is inserted between its current chunks by
    /// `rule` first, so the other slides keep their boundaries.
    /// `new_lines` are trimmed and blank ones are dropped. When none remain, the slide and one
    /// adjacent `--` are removed.
    ///
    /// # Panics
    ///
    /// Panics if `slide` is not a slide of this section by `rule`.
    pub fn replace_slide_by(&mut self, slide: usize, new_lines: &[&str], rule: SlideRule) {
        if !self.lines.iter().any(|line| line == SLIDE_BREAK) {
            tag_chunks(&mut self.lines, rule);
        }
        let range = self.slides_by(rule)[slide].lines.clone();
        let cleaned: Vec<String> = new_lines
            .iter()
            .filter_map(|line| {
                let trimmed = line.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            })
            .collect();
        if cleaned.is_empty() {
            remove_slide_run(&mut self.lines, range);
        } else {
            self.lines.splice(range, cleaned);
        }
    }
}

fn is_comment(line: &str) -> bool {
    line.starts_with(COMMENT_PREFIX)
}

/// The name in a first line of the form `[Name]`.
pub(crate) fn block_name(line: &str) -> Option<String> {
    let name = line.strip_prefix('[')?.strip_suffix(']')?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The name in a stanza's first line of the form `Refrão:`: a short label, at most three
/// words, with nothing after the colon.
fn stanza_label(line: &str) -> Option<&str> {
    let label = line.strip_suffix(':')?.trim();
    let short = !label.is_empty()
        && label.chars().count() <= 24
        && label.split_whitespace().count() <= 3
        && !label.contains([':', '[', ']']);
    short.then_some(label)
}

/// The start of a line written short with `…` or `...`, when it is long enough to point at one.
fn abbreviation(line: &str) -> Option<&str> {
    let stem = line
        .strip_suffix('…')
        .or_else(|| line.strip_suffix("..."))?
        .trim();
    (stem.chars().count() >= 3).then_some(stem)
}

fn pasted_blocks(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let normalised = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut blocks = Vec::new();
    let mut current = Vec::new();
    for raw in normalised.split('\n') {
        let line = normalise_pasted_line(raw);
        if line.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

pub(crate) fn normalise_pasted_line(line: &str) -> String {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix(HASH_LYRIC_PREFIX) {
        format!("##\u{00A0}{rest}")
    } else {
        trimmed.to_owned()
    }
}

fn valid_label(label: &str) -> bool {
    !label.is_empty() && label.len() <= 8 && label.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// A header field or section name must stay on one file line: no surrounding whitespace, and no
/// `\n` or `\r` anywhere. Surrounding whitespace is whatever [`str::trim`] removes.
fn bad_single_line(value: &str) -> bool {
    value != value.trim() || value.contains('\n') || value.contains('\r')
}

/// `[a-z_]+`, excluding the header names the song file reserves.
fn valid_extra_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        && !matches!(name, "title" | "artist" | "key" | "arrangement")
}

/// A lyric line must stay one file line: no surrounding whitespace, no `## ` prefix, and no
/// `\n` or `\r` anywhere (a newline would split the line when the song is written).
fn bad_line(line: &str) -> bool {
    line.is_empty()
        || line != line.trim()
        || line.starts_with(HASH_LYRIC_PREFIX)
        || line.contains('\n')
        || line.contains('\r')
}

fn slide_text(lines: &[String], range: Range<usize>) -> SlideText {
    let text = lines[range.start..range.end]
        .iter()
        .filter(|line| !is_comment(line))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    SlideText { lines: range, text }
}

fn slides_in_chunks(lines: &[String], rule: SlideRule) -> Vec<SlideText> {
    let shown: Vec<usize> = (0..lines.len())
        .filter(|&index| !is_comment(&lines[index]))
        .collect();
    shown
        .chunks(rule.chunk(shown.len()))
        .map(|chunk| slide_text(lines, chunk[0]..chunk[chunk.len() - 1] + 1))
        .collect()
}

fn slides_between_breaks(lines: &[String]) -> Vec<SlideText> {
    let mut slides = Vec::new();
    let mut start = 0;
    let mut push_run = |start: usize, end: usize| {
        if lines[start..end].iter().any(|line| !is_comment(line)) {
            slides.push(slide_text(lines, start..end));
        }
    };
    for (index, line) in lines.iter().enumerate() {
        if line == SLIDE_BREAK {
            push_run(start, index);
            start = index + 1;
        }
    }
    push_run(start, lines.len());
    slides
}

fn tag_chunks(lines: &mut Vec<String>, rule: SlideRule) {
    let shown = lines.iter().filter(|line| !is_comment(line)).count();
    let chunk = rule.chunk(shown);
    if shown <= chunk {
        return;
    }
    let mut tagged = Vec::with_capacity(lines.len() + lines.len() / chunk);
    let mut seen = 0;
    for line in lines.iter() {
        if !is_comment(line) {
            if seen > 0 && seen % chunk == 0 {
                tagged.push(SLIDE_BREAK.to_owned());
            }
            seen += 1;
        }
        tagged.push(line.clone());
    }
    *lines = tagged;
}

fn remove_slide_run(lines: &mut Vec<String>, range: Range<usize>) {
    let start = range.start;
    lines.drain(range);
    if start > 0 && lines.get(start - 1).is_some_and(|line| line == SLIDE_BREAK) {
        lines.remove(start - 1);
    } else if lines.get(start).is_some_and(|line| line == SLIDE_BREAK) {
        lines.remove(start);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_MAX_LINES, FirstLines, PasteHead, Section, SlideRule, SlideText, Song, SongError,
        Step,
    };

    #[test]
    fn the_first_lines_of_a_paste_are_what_the_operator_says() {
        let text = "Casa aberta\nBanda do Pátio\n\nO vento abre\na porta";
        let read = |title, artist| {
            let song = Song::from_new_paste_as(text, "Verso", FirstLines { title, artist });
            let lines: Vec<String> = song
                .sections
                .iter()
                .flat_map(|section| section.lines.clone())
                .collect();
            (song.title, song.artist, lines.len())
        };
        let own = |title: &str, artist: &str, lines| (title.to_owned(), artist.to_owned(), lines);
        assert_eq!(read(true, true), own("Casa aberta", "Banda do Pátio", 2));
        assert_eq!(read(true, false), own("Casa aberta", "", 3));
        assert_eq!(read(false, false), own("Casa aberta", "", 4));
        assert_eq!(read(false, true), own("Casa aberta", "", 4));
        let one = Song::from_new_paste_as(
            "Casa aberta",
            "Verso",
            FirstLines {
                title: false,
                artist: false,
            },
        );
        assert_eq!(one.title, "Casa aberta");
        assert_eq!(one.sections.len(), 1);
    }

    #[test]
    fn an_author_is_a_line_alone_right_under_the_title() {
        let alone = |text: &str| PasteHead::of(text).second_alone;
        assert!(alone("Casa aberta\nBanda do Pátio\n\nO vento abre"));
        assert!(alone(
            "\n\nCasa aberta\r\nBanda do Pátio\r\n\r\nO vento abre"
        ));
        assert!(!alone("Casa aberta\n\nO vento abre\na porta"));
        assert!(!alone("O vento abre\na porta\ne entra"));
        assert!(!alone("Casa aberta\nRefrão:\n\nCanta"));
        assert!(!alone("Casa aberta\nBanda do Pátio"));
        assert!(!alone(""));
        let head = PasteHead::of("\nCasa\nBanda\n\nCanta");
        assert_eq!((head.first, head.second), (Some(1), Some(2)));
    }

    #[test]
    fn a_new_paste_takes_the_title_names_the_chorus_and_folds_the_repeat() {
        let text = "Casa aberta\n\nO vento abre a porta\ne a casa fica em paz\nUma luz na mesa\n\
                    espera quem chegar\n\nRefrão:\nCanta, casa, canta\no dia já chegou\n\
                    Há pão no meio da sala\ne lugar para os dois\n\nO vento abre a porta…";
        let song = Song::from_new_paste(text, "Verso");
        assert_eq!(song.title, "Casa aberta");
        let names: Vec<&str> = song.sections.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Verso 1", "Refrão"]);
        assert_eq!(song.sections[1].lines.len(), 4);
        assert_eq!(
            song.arrangement,
            [Step::Section(0), Step::Section(1), Step::Section(0)]
        );
        assert!(song.validate().is_ok());
    }

    #[test]
    fn a_new_paste_numbers_its_verses_and_repeats_an_equal_stanza() {
        let text = "T\n\nUm\ndois\n\nTrês\n\nUm\ndois\n\nChorus:\nLa\n\nNo...";
        let song = Song::from_new_paste(text, "Verse");
        let names: Vec<&str> = song.sections.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Verse 1", "Verse 2", "Chorus", "Verse 3"]);
        assert_eq!(
            song.arrangement,
            [0, 1, 0, 2, 3].map(Step::Section).to_vec(),
            "an equal stanza repeats; a short line with too little to point at stays"
        );
    }

    fn owned(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_owned()).collect()
    }

    fn section(label: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: String::new(),
            lines: owned(lines),
        }
    }

    fn built(title: &str, sections: Vec<Section>, arrangement: Vec<Step>) -> Song {
        Song {
            title: title.to_owned(),
            sections,
            arrangement,
            ..Song::default()
        }
    }

    fn headed(title: &str, artist: &str, key: &str) -> Song {
        let mut song = built(title, vec![section("1", &["A"])], vec![Step::Section(0)]);
        song.artist = artist.to_owned();
        song.key = key.to_owned();
        song
    }

    #[test]
    fn paste_collapses_repeated_blocks_and_records_each_occurrence() {
        assert_eq!(DEFAULT_MAX_LINES, 2);
        let song = Song::from_pasted("Graça", "A\n\nB\n\nA\n\nC\n\nA");
        assert_eq!(song.title, "Graça");
        assert_eq!(song.artist, "");
        assert_eq!(song.key, "");
        assert!(song.extra.is_empty());
        assert_eq!(
            song.sections,
            vec![
                section("1", &["A"]),
                section("2", &["B"]),
                section("3", &["C"]),
            ]
        );
        assert_eq!(
            song.arrangement,
            vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(0),
                Step::Section(2),
                Step::Section(0),
            ]
        );
        assert_eq!(
            song.default_arrangement(),
            vec![Step::Section(0), Step::Section(1), Step::Section(2)]
        );
        assert!(song.has_lyrics());
        assert!(song.validate().is_ok());

        let repeated = Song::from_pasted("T", "Alpha \nBeta\n\nalpha\nBeta\n\nAlpha\nBeta");
        assert_eq!(
            repeated
                .sections
                .iter()
                .map(|s| s.lines.clone())
                .collect::<Vec<_>>(),
            vec![owned(&["Alpha", "Beta"]), owned(&["alpha", "Beta"])]
        );
        assert_eq!(
            repeated.arrangement,
            vec![Step::Section(0), Step::Section(1), Step::Section(0)]
        );
    }

    #[test]
    fn paste_names_a_block_from_a_bracket_first_line() {
        // Ported: a `[Name]` first line used to stay as lyric text; it now names the block.
        let song = Song::from_pasted("T", "[Refrão]\nGraça\n\n[Refrão]\nGraça\n\nVerso");
        let mut named = section("1", &["Graça"]);
        named.name = "Refrão".to_owned();
        assert_eq!(song.sections, vec![named, section("2", &["Verso"])]);
        assert_eq!(
            song.arrangement,
            vec![Step::Section(0), Step::Section(0), Step::Section(1)]
        );
    }

    #[test]
    fn paste_repeats_a_named_section_by_a_name_only_block_ignoring_case() {
        let text = "[Refrão]\nGraça\n\nVerso\n\n[refrão]\n\n[Ponte]\n\n[REFRÃO]";
        let song = Song::from_pasted("T", text);
        assert_eq!(song.sections.len(), 2);
        assert_eq!(song.sections[0].name, "Refrão");
        assert_eq!(song.sections[0].lines, owned(&["Graça"]));
        // `[Ponte]` names no section: dropped.
        assert_eq!(
            song.arrangement,
            vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(0),
                Step::Section(0)
            ]
        );
        assert!(song.validate().is_ok());
    }

    #[test]
    fn paste_turns_a_block_of_comment_lines_into_a_note() {
        let text =
            "A\n\n// instrumental\n//  todos cantam\n\nB\n\n// instrumental\n// todos cantam";
        let song = Song::from_pasted("T", text);
        assert_eq!(song.sections.len(), 4, "notes are never merged");
        assert!(!song.sections[0].is_note());
        assert!(song.sections[1].is_note());
        assert_eq!(
            song.sections[1].note_text().as_deref(),
            Some("instrumental\ntodos cantam")
        );
        assert_eq!(song.sections[0].note_text(), None);
        assert_eq!(
            song.arrangement,
            vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(2),
                Step::Section(3)
            ]
        );
        // A note is one empty slide for any rule.
        for rule in [
            SlideRule::Paragraph,
            SlideRule::Lines(1),
            SlideRule::Lines(0),
        ] {
            let slides = song.sections[1].slides_by(rule);
            assert_eq!(slides.len(), 1);
            assert_eq!(slides[0].text, "");
        }
        assert!(song.has_lyrics());
        assert!(!Song::from_pasted("T", "// só nota").has_lyrics());
        assert!(song.validate().is_ok());
    }

    #[test]
    fn paste_drops_a_comment_line_inside_a_lyric_block() {
        let song = Song::from_pasted("T", "[Verso]\nA\n// cantar baixo\nB\n\nA\nB");
        assert_eq!(
            song.sections.len(),
            1,
            "the comment does not make blocks differ"
        );
        assert_eq!(song.sections[0].lines, owned(&["A", "B"]));
        assert_eq!(song.arrangement, vec![Step::Section(0), Step::Section(0)]);
    }

    fn texts(section: &Section, rule: SlideRule) -> Vec<String> {
        section
            .slides_by(rule)
            .into_iter()
            .map(|slide| slide.text)
            .collect()
    }

    #[test]
    fn slide_rule_paragraph_and_one_to_six_lines() {
        let verse = section("1", &["a", "b", "c", "d", "e", "f", "g"]);
        assert_eq!(
            texts(&verse, SlideRule::Paragraph),
            vec!["a\nb\nc\nd\ne\nf\ng"]
        );
        assert_eq!(texts(&verse, SlideRule::Lines(1)).len(), 7);
        assert_eq!(
            texts(&verse, SlideRule::Lines(2)),
            vec!["a\nb", "c\nd", "e\nf", "g"]
        );
        assert_eq!(
            texts(&verse, SlideRule::Lines(3)),
            vec!["a\nb\nc", "d\ne\nf", "g"]
        );
        assert_eq!(
            texts(&verse, SlideRule::Lines(4)),
            vec!["a\nb\nc\nd", "e\nf\ng"]
        );
        assert_eq!(
            texts(&verse, SlideRule::Lines(5)),
            vec!["a\nb\nc\nd\ne", "f\ng"]
        );
        assert_eq!(
            texts(&verse, SlideRule::Lines(6)),
            vec!["a\nb\nc\nd\ne\nf", "g"]
        );
        assert_eq!(texts(&verse, SlideRule::Lines(0)).len(), 7, "0 counts as 1");
        assert_eq!(verse.slides(2), verse.slides_by(SlideRule::Lines(2)));
        assert_eq!(SlideRule::default(), SlideRule::Lines(DEFAULT_MAX_LINES));
        assert_eq!(Song::default().slide_rule, SlideRule::default());
    }

    #[test]
    fn manual_breaks_win_over_every_rule() {
        let tagged = section("1", &["a", "b", "--", "c", "d", "e"]);
        for rule in [
            SlideRule::Paragraph,
            SlideRule::Lines(1),
            SlideRule::Lines(6),
        ] {
            assert_eq!(texts(&tagged, rule), vec!["a\nb", "c\nd\ne"]);
        }
    }

    #[test]
    fn comment_lines_never_reach_a_slide() {
        let from_file = section("1", &["a", "// aside", "b", "c"]);
        assert_eq!(texts(&from_file, SlideRule::Lines(2)), vec!["a\nb", "c"]);
        assert_eq!(texts(&from_file, SlideRule::Paragraph), vec!["a\nb\nc"]);
        let broken = section("1", &["a", "--", "// aside", "--", "b"]);
        assert_eq!(texts(&broken, SlideRule::Lines(2)), vec!["a", "b"]);
    }

    #[test]
    fn replace_slide_by_paragraph_edits_the_whole_section() {
        let mut verse = section("1", &["a", "b", "c"]);
        verse.replace_slide_by(0, &["x"], SlideRule::Paragraph);
        assert_eq!(verse.lines, owned(&["x"]));
    }

    #[test]
    fn paste_normalises_newlines_bom_spaces_and_blank_runs() {
        let text = "\u{FEFF}\r\n  Alpha  \r\n\r\n\r\nBeta\r\r\rGamma  \n\n";
        let song = Song::from_pasted("T", text);
        assert_eq!(
            song.sections
                .iter()
                .map(|s| s.lines.clone())
                .collect::<Vec<_>>(),
            vec![owned(&["Alpha"]), owned(&["Beta"]), owned(&["Gamma"])]
        );
        assert_eq!(
            song.arrangement,
            vec![Step::Section(0), Step::Section(1), Step::Section(2)]
        );

        let spaced = Song::from_pasted("T", "A \n   \n \nA\n\n\n\nB  ");
        assert_eq!(
            spaced
                .sections
                .iter()
                .map(|s| s.lines.clone())
                .collect::<Vec<_>>(),
            vec![owned(&["A"]), owned(&["B"])]
        );
        assert_eq!(
            spaced.arrangement,
            vec![Step::Section(0), Step::Section(0), Step::Section(1)]
        );
    }

    #[test]
    fn paste_of_empty_or_whitespace_has_no_sections() {
        for text in [
            "",
            "   ",
            "\n\n",
            "\r\n \r\n",
            "\u{FEFF}",
            "\u{FEFF}\n\n  \r",
            "\t\u{00A0}\n",
        ] {
            let song = Song::from_pasted("T", text);
            assert_eq!(song.title, "T");
            assert!(song.sections.is_empty(), "{text:?}");
            assert!(song.arrangement.is_empty(), "{text:?}");
            assert!(!song.has_lyrics(), "{text:?}");
            assert!(song.validate().is_ok(), "{text:?}");
            assert!(song.default_arrangement().is_empty(), "{text:?}");
        }
    }

    #[test]
    fn paste_rewrites_a_hash_space_line() {
        let song = Song::from_pasted("T", "  ## Refrão  \r\nainda\n\n## outro");
        assert_eq!(
            song.sections[0].lines,
            owned(&["##\u{00A0}Refrão", "ainda"])
        );
        assert_eq!(song.sections[1].lines, owned(&["##\u{00A0}outro"]));
        assert!(song.validate().is_ok());

        // Trim runs first, so a line that is only "## " loses the space and is not rewritten.
        // "##" does not start or end with whitespace, so the song stays valid.
        let bare = Song::from_pasted("T", "## ");
        assert_eq!(bare.sections[0].lines, owned(&["##"]));
        assert!(bare.validate().is_ok());
    }

    #[test]
    fn slides_chunk_by_max_lines_and_zero_means_one() {
        let section = section("1", &["a", "b", "c", "d", "e"]);
        assert_eq!(
            section.slides(2),
            vec![slide(0..2, "a\nb"), slide(2..4, "c\nd"), slide(4..5, "e"),]
        );
        assert_eq!(
            section.slides(3),
            vec![slide(0..3, "a\nb\nc"), slide(3..5, "d\ne")]
        );
        assert_eq!(
            section.slides(0),
            vec![
                slide(0..1, "a"),
                slide(1..2, "b"),
                slide(2..3, "c"),
                slide(3..4, "d"),
                slide(4..5, "e"),
            ]
        );
    }

    #[test]
    fn slides_follow_tagged_breaks_and_drop_empty_runs() {
        let section = section(
            "1",
            &["--", "a", "b", "c", "--", "--", "d", "e", "f", "g", "--"],
        );
        let slides = section.slides(2);
        assert_eq!(
            slides,
            vec![slide(1..4, "a\nb\nc"), slide(6..10, "d\ne\nf\ng")]
        );
        assert_eq!(section.slides(0), slides);
        assert!(slides.iter().all(|slide| {
            section.lines[slide.lines.clone()]
                .iter()
                .all(|line| line != "--")
        }));
    }

    #[test]
    fn section_with_no_lyric_lines_has_no_slides() {
        assert!(section("1", &[]).slides(2).is_empty());
        assert!(section("1", &[]).slides(0).is_empty());
        assert!(section("1", &["--", "--"]).slides(2).is_empty());

        let mut song = Song::from_pasted("T", "word");
        assert!(song.has_lyrics());
        song.sections[0].lines = owned(&["--", "--"]);
        assert!(!song.has_lyrics());
        song.sections[0].lines.push("word".to_owned());
        assert!(song.has_lyrics());
    }

    #[test]
    fn validate_reports_each_error() {
        assert_eq!(
            Song::from_pasted("", "A").validate(),
            Err(SongError::EmptyTitle)
        );

        assert_eq!(
            built("T", vec![section("", &["A"])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLabel(String::new()))
        );
        assert_eq!(
            built(
                "T",
                vec![section("123456789", &["A"])],
                vec![Step::Section(0)]
            )
            .validate(),
            Err(SongError::BadLabel("123456789".to_owned()))
        );
        assert_eq!(
            built("T", vec![section("_", &["A"])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLabel("_".to_owned()))
        );
        assert_eq!(
            built("T", vec![section("--", &["A"])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLabel("--".to_owned()))
        );
        assert_eq!(
            built("T", vec![section("Refrão", &["A"])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLabel("Refrão".to_owned()))
        );
        assert_eq!(
            built(
                "T",
                vec![section("1", &["A"]), section("1", &["B"])],
                vec![Step::Section(0), Step::Section(1)]
            )
            .validate(),
            Err(SongError::DuplicateLabel("1".to_owned()))
        );

        assert_eq!(
            built("T", vec![section("1", &["ok", ""])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLine {
                section: 0,
                line: 1
            })
        );
        assert_eq!(
            built(
                "T",
                vec![section("1", &["ok", "   "])],
                vec![Step::Section(0)]
            )
            .validate(),
            Err(SongError::BadLine {
                section: 0,
                line: 1
            })
        );
        assert_eq!(
            built("T", vec![section("1", &["end "])], vec![Step::Section(0)]).validate(),
            Err(SongError::BadLine {
                section: 0,
                line: 0
            })
        );
        assert_eq!(
            built(
                "T",
                vec![section("1", &["ok"]), section("2", &["## Verse"])],
                vec![Step::Section(0)]
            )
            .validate(),
            Err(SongError::BadLine {
                section: 1,
                line: 0
            })
        );
        assert_eq!(
            built(
                "T",
                vec![section("1", &["uma\nlinha"])],
                vec![Step::Section(0)]
            )
            .validate(),
            Err(SongError::BadLine {
                section: 0,
                line: 0
            })
        );
        assert_eq!(
            built(
                "T",
                vec![section("1", &["ok", "duas\rlinhas"])],
                vec![Step::Section(0)]
            )
            .validate(),
            Err(SongError::BadLine {
                section: 0,
                line: 1
            })
        );

        assert_eq!(
            built(
                "T",
                vec![section("1", &["A"])],
                vec![Step::Section(0), Step::Section(2)]
            )
            .validate(),
            Err(SongError::MissingSection(2))
        );
    }

    #[test]
    fn validate_rejects_an_arrangement_when_there_are_no_sections() {
        let instrumental = built("T", vec![], vec![Step::Instrumental]);
        assert_eq!(
            instrumental.validate(),
            Err(SongError::ArrangementWithoutSections)
        );
        assert_eq!(
            instrumental.validate().unwrap_err().to_string(),
            "arrangement is set but the song has no sections"
        );
        assert_eq!(
            built("T", vec![], vec![Step::Section(0)]).validate(),
            Err(SongError::ArrangementWithoutSections)
        );
        assert_eq!(built("T", vec![], vec![]).validate(), Ok(()));
    }

    #[test]
    fn validate_accepts_an_instrumental_step() {
        let mut song = Song::from_pasted("Graça", "verso\n\nrefrão\n\nverso");
        song.artist = "Israel Salazar".to_owned();
        song.key = "D".to_owned();
        song.extra = vec![("moment".to_owned(), "Celebração".to_owned())];
        song.arrangement = vec![
            Step::Section(0),
            Step::Instrumental,
            Step::Section(1),
            Step::Section(0),
        ];
        song.sections[0].label = "V1".to_owned();
        song.sections[0].name = "Verso".to_owned();
        song.sections[1].label = "C".to_owned();
        assert_eq!(song.validate(), Ok(()));
        assert!(song.has_lyrics());

        let distinct = built(
            "T",
            vec![
                section("A", &["a"]),
                section("a", &["b"]),
                section("ABCD1234", &["--"]),
                section("c", &["##\u{00A0}ok"]),
            ],
            vec![
                Step::Section(0),
                Step::Instrumental,
                Step::Section(3),
                Step::Section(2),
            ],
        );
        assert_eq!(distinct.validate(), Ok(()));
        assert!(distinct.has_lyrics());

        let breaks_only = built(
            "T",
            vec![section("1", &["--", "--"])],
            vec![Step::Instrumental],
        );
        assert_eq!(breaks_only.validate(), Ok(()));
        assert!(!breaks_only.has_lyrics());
    }

    #[test]
    fn from_pasted_trims_the_title() {
        let song = Song::from_pasted(" \tGraça\u{00A0}\n", "linha");
        assert_eq!(song.title, "Graça");
        assert_eq!(song.validate(), Ok(()));

        let blank = Song::from_pasted(" \n\t", "linha");
        assert_eq!(blank.title, "");
        assert_eq!(blank.validate(), Err(SongError::EmptyTitle));

        let broken = Song::from_pasted(" Graça\nMaior ", "linha");
        assert_eq!(broken.title, "Graça\nMaior");
        assert_eq!(broken.validate(), Err(SongError::BadTitle));
    }

    #[test]
    fn validate_rejects_surrounding_whitespace_and_newlines() {
        assert_eq!(headed(" A", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(headed("A ", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(headed("   ", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(headed("\n", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(headed("\tA", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(
            headed("A\u{00A0}", "", "").validate(),
            Err(SongError::BadTitle)
        );
        assert_eq!(headed("A\nB", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(headed("A\rB", "", "").validate(), Err(SongError::BadTitle));
        assert_eq!(
            headed("A\nB", "", "").validate().unwrap_err().to_string(),
            "song title has surrounding whitespace or a newline"
        );

        assert_eq!(headed("T", " A", "").validate(), Err(SongError::BadArtist));
        assert_eq!(headed("T", "A\t", "").validate(), Err(SongError::BadArtist));
        assert_eq!(
            headed("T", "A\nB", "").validate(),
            Err(SongError::BadArtist)
        );
        assert_eq!(
            headed("T", " A", "").validate().unwrap_err().to_string(),
            "song artist has surrounding whitespace or a newline"
        );

        assert_eq!(headed("T", "", " D").validate(), Err(SongError::BadKey));
        assert_eq!(headed("T", "", "D\r").validate(), Err(SongError::BadKey));
        assert_eq!(headed("T", "", "D\n").validate(), Err(SongError::BadKey));
        assert_eq!(
            headed("T", "", " D").validate().unwrap_err().to_string(),
            "song key has surrounding whitespace or a newline"
        );

        let mut named = headed("T", "", "");
        named.sections[0].name = " Verso".to_owned();
        assert_eq!(
            named.validate(),
            Err(SongError::BadSectionName { section: 0 })
        );
        named.sections[0].name = "Verso ".to_owned();
        assert_eq!(
            named.validate(),
            Err(SongError::BadSectionName { section: 0 })
        );

        let mut second = built(
            "T",
            vec![section("1", &["A"]), section("2", &["B"])],
            vec![Step::Section(0), Step::Section(1)],
        );
        second.sections[1].name = "Refrão\n2".to_owned();
        assert_eq!(
            second.validate(),
            Err(SongError::BadSectionName { section: 1 })
        );
        assert_eq!(
            second.validate().unwrap_err().to_string(),
            "section 1 name has surrounding whitespace or a newline"
        );

        let mut value = headed("T", "", "");
        value.extra = vec![("note".to_owned(), " ao vivo".to_owned())];
        assert_eq!(value.validate(), Err(SongError::BadExtraValue { index: 0 }));
        value.extra = vec![("note".to_owned(), "ao vivo ".to_owned())];
        assert_eq!(value.validate(), Err(SongError::BadExtraValue { index: 0 }));
        value.extra = vec![
            ("moment".to_owned(), "Celebração".to_owned()),
            ("note".to_owned(), "ao\nvivo".to_owned()),
        ];
        assert_eq!(value.validate(), Err(SongError::BadExtraValue { index: 1 }));
        assert_eq!(
            value.validate().unwrap_err().to_string(),
            "extra value 1 has surrounding whitespace or a newline"
        );
    }

    #[test]
    fn validate_rejects_extra_names_that_are_not_free_headers() {
        let mut song = headed("T", "A", "D");
        for name in [
            "",
            "Moment",
            "note-1",
            "1a",
            "has space",
            "Title",
            "title",
            "artist",
            "key",
            "arrangement",
        ] {
            song.extra = vec![(name.to_owned(), "x".to_owned())];
            assert_eq!(
                song.validate(),
                Err(SongError::BadExtraName {
                    index: 0,
                    name: name.to_owned(),
                }),
                "{name:?}"
            );
        }

        song.extra = vec![
            ("moment".to_owned(), "Celebração".to_owned()),
            ("arrangement".to_owned(), "1".to_owned()),
        ];
        let err = song.validate().unwrap_err();
        assert_eq!(
            err,
            SongError::BadExtraName {
                index: 1,
                name: "arrangement".to_owned(),
            }
        );
        assert_eq!(err.to_string(), "bad extra name \"arrangement\" at 1");
    }

    #[test]
    fn validate_reports_the_first_header_failure() {
        assert_eq!(headed("", " A", "").validate(), Err(SongError::EmptyTitle));
        assert_eq!(
            headed(" T", " A", " D").validate(),
            Err(SongError::BadTitle)
        );
        assert_eq!(
            headed("T", " A", " D").validate(),
            Err(SongError::BadArtist)
        );
        assert_eq!(headed("T", "A", " D").validate(), Err(SongError::BadKey));

        let mut song = headed("T", "A", "D");
        song.extra = vec![("Moment".to_owned(), " x".to_owned())];
        assert_eq!(
            song.validate(),
            Err(SongError::BadExtraName {
                index: 0,
                name: "Moment".to_owned(),
            })
        );

        let mut bad_label = built("T", vec![section(" ", &["A"])], vec![Step::Section(0)]);
        bad_label.sections[0].name = " x".to_owned();
        assert_eq!(
            bad_label.validate(),
            Err(SongError::BadLabel(" ".to_owned()))
        );

        let mut named = headed("T", "", "");
        named.sections[0].name = " x".to_owned();
        named.sections[0].lines = owned(&["ok", ""]);
        assert_eq!(
            named.validate(),
            Err(SongError::BadSectionName { section: 0 })
        );
    }

    #[test]
    fn replace_slide_tags_an_untagged_section_without_moving_the_others() {
        let mut untagged = section("1", &["a", "b", "c", "d", "e"]);
        let before = untagged.slides(2);
        untagged.replace_slide(1, &["  X  ", " ", "Y", "\tZ\t"], 2);
        assert_eq!(
            untagged.lines,
            owned(&["a", "b", "--", "X", "Y", "Z", "--", "e"])
        );
        let after = untagged.slides(2);
        assert_eq!(after[0], before[0]);
        assert_eq!(after[1], slide(3..6, "X\nY\nZ"));
        assert_eq!(after[2], slide(7..8, "e"));
        assert_eq!(after[2].text, before[2].text);

        let mut by_one = section("1", &["a", "b", "c"]);
        by_one.replace_slide(1, &["Z"], 0);
        assert_eq!(by_one.lines, owned(&["a", "--", "Z", "--", "c"]));

        let mut only = section("1", &["a", "b"]);
        only.replace_slide(0, &["x", "y", "z"], 2);
        assert_eq!(only.lines, owned(&["x", "y", "z"]));
    }

    #[test]
    fn replace_slide_with_nothing_removes_the_slide_and_one_break() {
        let mut middle = section("1", &["a", "b", "c", "d", "e"]);
        middle.replace_slide(1, &["  ", ""], 2);
        assert_eq!(middle.lines, owned(&["a", "b", "--", "e"]));
        assert_eq!(
            middle.slides(2),
            vec![slide(0..2, "a\nb"), slide(3..4, "e")]
        );

        let mut first = section("1", &["a", "b", "c", "d", "e"]);
        first.replace_slide(0, &[], 2);
        assert_eq!(first.lines, owned(&["c", "d", "--", "e"]));

        let mut last = section("1", &["a", "b", "c", "d", "e"]);
        last.replace_slide(2, &[""], 2);
        assert_eq!(last.lines, owned(&["a", "b", "--", "c", "d"]));
    }

    #[test]
    fn replace_slide_in_a_tagged_section_changes_only_that_run() {
        let mut section = section("1", &["a", "b", "--", "c", "d", "e", "f", "--", "g"]);
        let before = section.slides(2);
        assert_eq!(before[1].text, "c\nd\ne\nf");
        section.replace_slide(1, &["  only  ", " "], 2);
        assert_eq!(section.lines, owned(&["a", "b", "--", "only", "--", "g"]));
        let after = section.slides(2);
        assert_eq!(after[0], before[0]);
        assert_eq!(after[1], slide(3..4, "only"));
        assert_eq!(after[2].text, "g");
        assert_eq!(section.lines[after[2].lines.clone()], owned(&["g"]));
    }

    fn slide(lines: std::ops::Range<usize>, text: &str) -> SlideText {
        SlideText {
            lines,
            text: text.to_owned(),
        }
    }
}
