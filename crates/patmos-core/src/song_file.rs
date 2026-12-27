//! One UTF-8 song file: a header, then either named sections or pasted lyrics.
//!
//! [`parse`] strips a leading BOM and turns `\r\n` and `\r` into `\n`. Header lines run up to the
//! first line that is `---` after trimming. Each non-blank header line is `name: value`, split at
//! the first colon, both sides trimmed. `name` must match `[a-z_]+`. `title`, `artist`, `key`,
//! `slide_rule` and `arrangement` may appear at most once. Any other name may repeat and is kept, in order, on
//! [`Song::extra`]. A missing `title` is an error. An empty title is kept and then fails
//! [`Song::validate`].
//!
//! A body line is a section marker when, with trailing whitespace removed and no leading
//! whitespace, it is `##` or it starts with `## `. A body that contains a marker is structured:
//! lines before the first marker must be blank, and `##` with no label is
//! [`SongFileErrorKind::BadSectionHeader`]. Each marker starts a section; the following non-blank
//! lines are that section's lines, trimmed. A body with no marker is pasted text
//! ([`Song::from_pasted`]), and an `arrangement` header is then ignored.
//!
//! `slide_rule` is `paragraph` (a whole section per slide) or `lines N` with N at least 1; absent
//! means [`SlideRule::default`], and [`write`] leaves it out then. Any other value is
//! [`SongFileErrorKind::BadHeader`]. A section whose lines all start with `//` is a note (see
//! [`Section::is_note`]): it is written and read like any section, with its `//` lines.
//!
//! When the arrangement header is used, its value is space-separated labels and `_` is an
//! instrumental step. Absent means [`Song::default_arrangement`]. Present and empty means an empty
//! arrangement. An unknown label is an error on the arrangement line.
//!
//! [`parse`] then runs [`Song::validate`]. A failure that belongs to one section (a bad or
//! duplicate label, the section name, or a line) is reported on that section's `##` line. A
//! missing separator, a missing title, and any other validation failure (empty title, a header
//! field, a step that names no section) are reported on line 1. Lines are 1-based in the
//! normalised text.
//!
//! [`write`] emits `title`, then `artist` and `key` when they are non-empty, then `extra` in
//! order, then `slide_rule` when it is not the default, then `arrangement` (always; the value is empty when the arrangement is empty), then
//! `---`, then each section as `## <label> <name>` with no trailing space when the name is empty.
//! Sections are separated by one blank line. The file uses `\n` and ends with `\n`.

use std::error::Error;
use std::fmt;

use crate::{Section, SlideRule, Song, SongError, Step};

const SEPARATOR: &str = "---";
const SECTION_PREFIX: &str = "## ";
const BARE_SECTION: &str = "##";
const INSTRUMENTAL: &str = "_";

/// Why a song file could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongFileErrorKind {
    /// No line is `---` after trimming.
    MissingSeparator,
    /// The header has no `title` line.
    MissingTitle,
    /// A header line has no colon, or its name is not `[a-z_]+`.
    BadHeader,
    /// `title`, `artist`, `key`, `slide_rule` or `arrangement` appears again.
    DuplicateHeader(String),
    /// An arrangement token is not `_` and not a section label.
    UnknownLabel(String),
    /// A non-blank line appears before the first `##` section.
    TextBeforeSection,
    /// A `##` line has no label.
    BadSectionHeader,
    /// The file has no text. Only [`crate::read_song`] says this.
    Empty,
    /// The song was read, then [`Song::validate`] rejected it.
    Invalid(SongError),
}

/// A song file [`parse`] rejected, with the 1-based line in the normalised text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongFileError {
    pub line: usize,
    pub kind: SongFileErrorKind,
}

impl fmt::Display for SongFileErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SongFileErrorKind::MissingSeparator => write!(f, "missing --- separator"),
            SongFileErrorKind::MissingTitle => write!(f, "missing title"),
            SongFileErrorKind::BadHeader => write!(f, "bad header line"),
            SongFileErrorKind::DuplicateHeader(name) => write!(f, "duplicate header {name:?}"),
            SongFileErrorKind::UnknownLabel(label) => {
                write!(f, "unknown arrangement label {label:?}")
            }
            SongFileErrorKind::TextBeforeSection => write!(f, "text before the first section"),
            SongFileErrorKind::BadSectionHeader => write!(f, "section header has no label"),
            SongFileErrorKind::Empty => write!(f, "no text"),
            SongFileErrorKind::Invalid(err) => write!(f, "{err}"),
        }
    }
}

impl fmt::Display for SongFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{kind} on line {line}",
            kind = self.kind,
            line = self.line
        )
    }
}

impl Error for SongFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            SongFileErrorKind::Invalid(err) => Some(err),
            _ => None,
        }
    }
}

/// Whether `text` starts with a header of this format: a separator, and first of all a line
/// `name: value` with a name only this format uses.
pub(crate) fn has_header(text: &str) -> bool {
    let normalised = normalise(text);
    let mut lines = normalised.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty());
    let known = first
        .and_then(|line| line.split_once(':'))
        .is_some_and(|(name, _)| {
            ["title", "artist", "key", "slide_rule", "arrangement"].contains(&name.trim())
        });
    known && lines.any(|line| line == SEPARATOR)
}

/// Parses a song file. See the module docs for the format and for which line an error uses.
pub fn parse(text: &str) -> Result<Song, SongFileError> {
    let normalised = normalise(text);
    let lines: Vec<&str> = normalised.split('\n').collect();
    let Some(separator) = lines.iter().position(|line| line.trim() == SEPARATOR) else {
        return Err(file_error(1, SongFileErrorKind::MissingSeparator));
    };
    let header = parse_header(&lines[..separator])?;
    let body = &lines[separator + 1..];
    let (song, section_lines) = if body.iter().any(|line| section_header(line).is_some()) {
        let (song, section_lines) = parse_sections(&header, body, separator)?;
        (song, Some(section_lines))
    } else {
        (parse_pasted(&header, body), None)
    };
    if let Err(err) = song.validate() {
        let line = line_of_invalid(&song, section_lines.as_deref(), &err);
        return Err(file_error(line, SongFileErrorKind::Invalid(err)));
    }
    Ok(song)
}

/// Writes `song` as a song file. Does not validate.
///
/// An arrangement step whose section index does not exist is written as that index in decimal.
/// [`Song::validate`] rejects a title, artist, key, section name or extra value that has
/// surrounding whitespace or a newline, an extra name that is not a free `[a-z_]+` header, a
/// lyric line that contains a newline, and a non-empty arrangement on a song with no sections,
/// so those songs are not part of the round trip.
pub fn write(song: &Song) -> String {
    let mut out = String::new();
    push_header(&mut out, "title", &song.title);
    for (name, value) in [("artist", &song.artist), ("key", &song.key)] {
        if !value.is_empty() {
            push_header(&mut out, name, value);
        }
    }
    for (name, value) in &song.extra {
        push_header(&mut out, name, value);
    }
    if song.slide_rule != SlideRule::default() {
        push_header(&mut out, "slide_rule", &slide_rule_value(song.slide_rule));
    }
    push_header(&mut out, "arrangement", &arrangement_value(song));
    out.push_str("---\n");
    for (index, section) in song.sections.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(SECTION_PREFIX);
        out.push_str(&section.label);
        if !section.name.is_empty() {
            out.push(' ');
            out.push_str(&section.name);
        }
        out.push('\n');
        for line in &section.lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

struct Header {
    title: String,
    artist: String,
    key: String,
    extra: Vec<(String, String)>,
    slide_rule: SlideRule,
    /// Present even when the value is empty. The usize is the header's line.
    arrangement: Option<(String, usize)>,
}

enum Marker {
    Header { label: String, name: String },
    MissingLabel,
}

fn normalise(text: &str) -> String {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn file_error(line: usize, kind: SongFileErrorKind) -> SongFileError {
    SongFileError { line, kind }
}

fn parse_header(lines: &[&str]) -> Result<Header, SongFileError> {
    let mut title = None;
    let mut artist = None;
    let mut key = None;
    let mut slide_rule = None;
    let mut extra = Vec::new();
    let mut arrangement = None;
    for (index, line) in lines.iter().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((name, value)) = trimmed.split_once(':') else {
            return Err(file_error(line_no, SongFileErrorKind::BadHeader));
        };
        let name = name.trim();
        let value = value.trim();
        if !valid_header_name(name) {
            return Err(file_error(line_no, SongFileErrorKind::BadHeader));
        }
        match name {
            "title" => set_once(&mut title, name, value, line_no)?,
            "artist" => set_once(&mut artist, name, value, line_no)?,
            "key" => set_once(&mut key, name, value, line_no)?,
            "slide_rule" => {
                if slide_rule.is_some() {
                    return Err(file_error(
                        line_no,
                        SongFileErrorKind::DuplicateHeader(name.to_owned()),
                    ));
                }
                let Some(rule) = parse_slide_rule(value) else {
                    return Err(file_error(line_no, SongFileErrorKind::BadHeader));
                };
                slide_rule = Some(rule);
            }
            "arrangement" => {
                if arrangement.is_some() {
                    return Err(file_error(
                        line_no,
                        SongFileErrorKind::DuplicateHeader(name.to_owned()),
                    ));
                }
                arrangement = Some((value.to_owned(), line_no));
            }
            _ => extra.push((name.to_owned(), value.to_owned())),
        }
    }
    let Some(title) = title else {
        return Err(file_error(1, SongFileErrorKind::MissingTitle));
    };
    Ok(Header {
        title,
        artist: artist.unwrap_or_default(),
        key: key.unwrap_or_default(),
        extra,
        slide_rule: slide_rule.unwrap_or_default(),
        arrangement,
    })
}

fn set_once(
    slot: &mut Option<String>,
    name: &str,
    value: &str,
    line: usize,
) -> Result<(), SongFileError> {
    if slot.is_some() {
        return Err(file_error(
            line,
            SongFileErrorKind::DuplicateHeader(name.to_owned()),
        ));
    }
    *slot = Some(value.to_owned());
    Ok(())
}

fn valid_header_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
}

fn parse_pasted(header: &Header, body: &[&str]) -> Song {
    let mut song = Song::from_pasted(&header.title, &body.join("\n"));
    song.artist = header.artist.clone();
    song.key = header.key.clone();
    song.extra = header.extra.clone();
    song.slide_rule = header.slide_rule;
    song
}

fn parse_slide_rule(value: &str) -> Option<SlideRule> {
    if value == "paragraph" {
        return Some(SlideRule::Paragraph);
    }
    let lines: usize = value.strip_prefix("lines ")?.trim().parse().ok()?;
    (lines >= 1).then_some(SlideRule::Lines(lines))
}

fn slide_rule_value(rule: SlideRule) -> String {
    match rule {
        SlideRule::Paragraph => "paragraph".to_owned(),
        SlideRule::Lines(lines) => format!("lines {}", lines.max(1)),
    }
}

fn parse_sections(
    header: &Header,
    body: &[&str],
    separator: usize,
) -> Result<(Song, Vec<usize>), SongFileError> {
    let mut sections = Vec::new();
    let mut section_lines = Vec::new();
    for (offset, line) in body.iter().enumerate() {
        let line_no = separator + offset + 2;
        match section_header(line) {
            Some(Marker::Header { label, name }) => {
                sections.push(Section {
                    label,
                    name,
                    lines: Vec::new(),
                });
                section_lines.push(line_no);
            }
            Some(Marker::MissingLabel) => {
                return Err(file_error(line_no, SongFileErrorKind::BadSectionHeader));
            }
            None if line.trim().is_empty() => {}
            None => match sections.last_mut() {
                Some(section) => section.lines.push(line.trim().to_owned()),
                None => return Err(file_error(line_no, SongFileErrorKind::TextBeforeSection)),
            },
        }
    }
    let mut song = Song {
        title: header.title.clone(),
        artist: header.artist.clone(),
        key: header.key.clone(),
        extra: header.extra.clone(),
        slide_rule: header.slide_rule,
        sections,
        arrangement: Vec::new(),
    };
    song.arrangement = resolve_arrangement(header, &song)?;
    Ok((song, section_lines))
}

fn section_header(line: &str) -> Option<Marker> {
    let line = line.trim_end();
    if line == BARE_SECTION {
        return Some(Marker::MissingLabel);
    }
    let rest = line.strip_prefix(SECTION_PREFIX)?.trim();
    if rest.is_empty() {
        return Some(Marker::MissingLabel);
    }
    Some(split_header(rest))
}

fn split_header(rest: &str) -> Marker {
    match rest.split_once(char::is_whitespace) {
        Some((label, name)) => Marker::Header {
            label: label.to_owned(),
            name: name.trim().to_owned(),
        },
        None => Marker::Header {
            label: rest.to_owned(),
            name: String::new(),
        },
    }
}

fn resolve_arrangement(header: &Header, song: &Song) -> Result<Vec<Step>, SongFileError> {
    let Some((value, line)) = &header.arrangement else {
        return Ok(song.default_arrangement());
    };
    if value.is_empty() {
        return Ok(Vec::new());
    }
    let mut steps = Vec::new();
    for token in value.split_whitespace() {
        if token == INSTRUMENTAL {
            steps.push(Step::Instrumental);
            continue;
        }
        let Some(index) = song
            .sections
            .iter()
            .position(|section| section.label == token)
        else {
            return Err(file_error(
                *line,
                SongFileErrorKind::UnknownLabel(token.to_owned()),
            ));
        };
        steps.push(Step::Section(index));
    }
    Ok(steps)
}

fn line_of_invalid(song: &Song, section_lines: Option<&[usize]>, err: &SongError) -> usize {
    let Some(section_lines) = section_lines else {
        return 1;
    };
    section_index(song, err)
        .and_then(|index| section_lines.get(index).copied())
        .unwrap_or(1)
}

fn section_index(song: &Song, err: &SongError) -> Option<usize> {
    match err {
        SongError::BadLabel(label) => song
            .sections
            .iter()
            .position(|section| section.label == label.as_str()),
        SongError::DuplicateLabel(label) => song
            .sections
            .iter()
            .enumerate()
            .filter(|(_, section)| section.label == label.as_str())
            .nth(1)
            .map(|(index, _)| index),
        SongError::BadLine { section, .. } | SongError::BadSectionName { section } => {
            Some(*section)
        }
        SongError::EmptyTitle
        | SongError::BadTitle
        | SongError::BadArtist
        | SongError::BadKey
        | SongError::BadExtraName { .. }
        | SongError::BadExtraValue { .. }
        | SongError::MissingSection(_)
        | SongError::ArrangementWithoutSections => None,
    }
}

fn push_header(out: &mut String, name: &str, value: &str) {
    out.push_str(name);
    out.push(':');
    if !value.is_empty() {
        out.push(' ');
        out.push_str(value);
    }
    out.push('\n');
}

fn arrangement_value(song: &Song) -> String {
    song.arrangement
        .iter()
        .map(|step| match step {
            Step::Instrumental => INSTRUMENTAL.to_owned(),
            Step::Section(index) => song
                .sections
                .get(*index)
                .map(|section| section.label.clone())
                .unwrap_or_else(|| index.to_string()),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{SongFileError, SongFileErrorKind, parse, write};
    use crate::{Section, SlideRule, Song, SongError, Step};

    fn section(label: &str, name: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: name.to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    fn song(
        title: &str,
        artist: &str,
        key: &str,
        extra: &[(&str, &str)],
        sections: Vec<Section>,
        arrangement: Vec<Step>,
    ) -> Song {
        Song {
            title: title.to_owned(),
            artist: artist.to_owned(),
            key: key.to_owned(),
            extra: extra
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            slide_rule: Default::default(),
            sections,
            arrangement,
        }
    }

    fn assert_file(song: &Song, text: &str) {
        assert_eq!(song.validate(), Ok(()));
        assert_eq!(write(song), text);
        assert_eq!(parse(text), Ok(song.clone()));
    }

    fn assert_err(text: &str, line: usize, kind: SongFileErrorKind) {
        assert_eq!(parse(text), Err(SongFileError { line, kind }), "{text:?}");
    }

    #[test]
    fn round_trip_plain_song() {
        let song = song(
            "Graça",
            "Israel Salazar",
            "D",
            &[("moment", "Celebração")],
            vec![
                section("1", "Verso 1", &["Graça que me alcançou", "ainda"]),
                section("2", "Refrão", &["Tua graça"]),
            ],
            vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        assert_file(
            &song,
            "\
title: Graça
artist: Israel Salazar
key: D
moment: Celebração
arrangement: 1 2 1
---
## 1 Verso 1
Graça que me alcançou
ainda

## 2 Refrão
Tua graça
",
        );
    }

    #[test]
    fn round_trip_empty_arrangement() {
        let song = song(
            "Graça",
            "Israel Salazar",
            "",
            &[],
            vec![section("1", "Verso", &["linha"])],
            vec![],
        );
        assert_file(
            &song,
            "\
title: Graça
artist: Israel Salazar
arrangement:
---
## 1 Verso
linha
",
        );
    }

    #[test]
    fn round_trip_instrumental_step() {
        let song = song(
            "Graça",
            "",
            "D",
            &[],
            vec![
                section("V", "Verso", &["linha"]),
                section("C", "Refrão", &["coro"]),
            ],
            vec![
                Step::Section(0),
                Step::Instrumental,
                Step::Section(1),
                Step::Section(0),
            ],
        );
        assert_file(
            &song,
            "\
title: Graça
key: D
arrangement: V _ C V
---
## V Verso
linha

## C Refrão
coro
",
        );
    }

    #[test]
    fn round_trip_extra_with_repeated_names() {
        let song = song(
            "Graça",
            "A",
            "G",
            &[
                ("moment", "Celebração"),
                ("note", "ao vivo"),
                ("note", "ensaio"),
            ],
            vec![section("1", "Verso", &["linha"])],
            vec![Step::Section(0)],
        );
        assert_file(
            &song,
            "\
title: Graça
artist: A
key: G
moment: Celebração
note: ao vivo
note: ensaio
arrangement: 1
---
## 1 Verso
linha
",
        );
    }

    #[test]
    fn round_trip_tagged_slide_breaks() {
        let song = song(
            "Graça",
            "A",
            "",
            &[],
            vec![section(
                "1",
                "Verso",
                &["##\u{00A0}Refrão", "--", "duas", "três"],
            )],
            vec![Step::Section(0)],
        );
        assert_file(
            &song,
            "\
title: Graça
artist: A
arrangement: 1
---
## 1 Verso
##\u{00A0}Refrão
--
duas
três
",
        );
    }

    #[test]
    fn round_trip_section_with_empty_name() {
        let song = song(
            "Graça",
            "A",
            "D",
            &[],
            vec![section("1", "", &["linha"])],
            vec![Step::Section(0)],
        );
        let text = "\
title: Graça
artist: A
key: D
arrangement: 1
---
## 1
linha
";
        assert!(!text.contains("## 1 "));
        assert_file(&song, text);
    }

    #[test]
    fn round_trip_without_artist_or_key() {
        let song = song(
            "Graça",
            "",
            "",
            &[("moment", "Comunhão")],
            vec![section("1", "Verso", &["linha"])],
            vec![Step::Section(0)],
        );
        let text = "\
title: Graça
moment: Comunhão
arrangement: 1
---
## 1 Verso
linha
";
        assert!(!text.contains("artist:"));
        assert!(!text.contains("key:"));
        assert_file(&song, text);
    }

    #[test]
    fn repertoire_file_keeps_extra_headers_and_collapses_a_repeated_chorus() {
        let text = "\
title: Graça
artist: Israel Salazar
moment: Celebração
lyrics_source: https://example.test/graca
multitrack: https://example.test/mt
note: ao vivo
lyrics: fetched
---
Graça que me alcançou
Graça que me sustém

Sua graça

Graça que me alcançou
Graça que me sustém
";
        let song = song(
            "Graça",
            "Israel Salazar",
            "",
            &[
                ("moment", "Celebração"),
                ("lyrics_source", "https://example.test/graca"),
                ("multitrack", "https://example.test/mt"),
                ("note", "ao vivo"),
                ("lyrics", "fetched"),
            ],
            vec![
                section("1", "", &["Graça que me alcançou", "Graça que me sustém"]),
                section("2", "", &["Sua graça"]),
            ],
            vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        assert_eq!(parse(text), Ok(song.clone()));
        assert_eq!(parse(&write(&song)), Ok(song));
    }

    #[test]
    fn repertoire_file_with_an_empty_body_has_no_sections() {
        let text = "\
title: Sem Letra
artist: Alguém
moment: Comunhão
lyrics_source: https://example.test/none
multitrack: https://example.test/mt
note: sem letra
lyrics: missing
---
";
        let song = song(
            "Sem Letra",
            "Alguém",
            "",
            &[
                ("moment", "Comunhão"),
                ("lyrics_source", "https://example.test/none"),
                ("multitrack", "https://example.test/mt"),
                ("note", "sem letra"),
                ("lyrics", "missing"),
            ],
            vec![],
            vec![],
        );
        assert_eq!(parse(text), Ok(song.clone()));
        assert_eq!(parse(&format!("{text}\n\n  \n")), Ok(song.clone()));
        assert_eq!(parse(&write(&song)), Ok(song));
    }

    #[test]
    fn crlf_and_bom_files_parse() {
        let song = song(
            "Graça",
            "A",
            "",
            &[],
            vec![section("1", "Verso", &["linha"])],
            vec![Step::Section(0)],
        );
        assert_eq!(
            parse("\u{FEFF}title: Graça\r\nartist: A\r\n---\r\n## 1 Verso\r\nlinha\r\n"),
            Ok(song.clone())
        );
        assert_eq!(
            parse("title: Graça\rartist: A\r---\r## 1 Verso\rlinha\r"),
            Ok(song)
        );
    }

    #[test]
    fn separator_with_trailing_spaces_counts_and_fields_are_trimmed() {
        let text = " \ttitle :  Graça  \n---  \n## 1 Verso  \n  linha  \n";
        assert_eq!(
            parse(text),
            Ok(song(
                "Graça",
                "",
                "",
                &[],
                vec![section("1", "Verso", &["linha"])],
                vec![Step::Section(0)],
            ))
        );
    }

    #[test]
    fn reports_each_error_kind_with_its_line() {
        assert_err("", 1, SongFileErrorKind::MissingSeparator);
        assert_err(
            "title: Graça\nartist: A\n",
            1,
            SongFileErrorKind::MissingSeparator,
        );
        assert_err(
            "artist: A\n---\n## 1\nlinha\n",
            1,
            SongFileErrorKind::MissingTitle,
        );
        assert_err(
            "title: Graça\nnot a header\n---\n",
            2,
            SongFileErrorKind::BadHeader,
        );
        assert_err(
            "title: Graça\n\nTitle: X\n---\n",
            3,
            SongFileErrorKind::BadHeader,
        );
        assert_err(
            "title: A\nartist: B\ntitle: C\n---\n",
            3,
            SongFileErrorKind::DuplicateHeader("title".to_owned()),
        );
        assert_err(
            "title: Graça\narrangement: 1 Z\n---\n## 1\nlinha\n",
            2,
            SongFileErrorKind::UnknownLabel("Z".to_owned()),
        );
        assert_err(
            "title: Graça\n---\noops\n## 1\nlinha\n",
            3,
            SongFileErrorKind::TextBeforeSection,
        );
        assert_err(
            "title: Graça\n---\n##\n",
            3,
            SongFileErrorKind::BadSectionHeader,
        );
        assert_err(
            "title: Graça\n---\n## \n",
            3,
            SongFileErrorKind::BadSectionHeader,
        );
        assert_err(
            "title: Graça\n---\n## _\nlinha\n",
            3,
            SongFileErrorKind::Invalid(SongError::BadLabel("_".to_owned())),
        );
        assert_err(
            "title: Graça\n---\n## 1\nok\n\n## 123456789\nlinha\n",
            6,
            SongFileErrorKind::Invalid(SongError::BadLabel("123456789".to_owned())),
        );
        assert_err(
            "\nartist: A\ntitle:\n---\n## 1\nlinha\n",
            1,
            SongFileErrorKind::Invalid(SongError::EmptyTitle),
        );

        let missing = parse("artist: A\n---\n").unwrap_err();
        assert_eq!(missing.to_string(), "missing title on line 1");
        assert!(missing.source().is_none());

        let invalid = parse("title: Graça\n---\n## _\nlinha\n").unwrap_err();
        assert_eq!(invalid.to_string(), "bad section label \"_\" on line 3");
        assert_eq!(
            invalid.source().map(ToString::to_string).as_deref(),
            Some("bad section label \"_\"")
        );
    }

    #[test]
    fn arrangement_header_defaults_empties_or_is_ignored_for_a_pasted_body() {
        let two = song(
            "Graça",
            "",
            "",
            &[],
            vec![
                section("C", "Coro", &["coro"]),
                section("V", "Verso", &["verso"]),
            ],
            vec![Step::Section(0), Step::Section(1)],
        );
        assert_eq!(
            parse("title: Graça\n---\n\n## C Coro\ncoro\n\n## V Verso\nverso\n"),
            Ok(two)
        );

        let empty = song(
            "Graça",
            "",
            "",
            &[],
            vec![section("1", "", &["linha"]), section("2", "", &["outra"])],
            vec![],
        );
        assert_eq!(
            parse("title: Graça\narrangement:\n---\n## 1\nlinha\n\n## 2\noutra\n"),
            Ok(empty.clone())
        );
        assert_eq!(
            parse("title: Graça\narrangement:   \n---\n## 1\nlinha\n\n## 2\noutra\n"),
            Ok(empty)
        );

        let pasted = song(
            "Graça",
            "",
            "",
            &[("moment", "Celebração")],
            vec![section("1", "", &["verso"]), section("2", "", &["coro"])],
            vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        assert_eq!(
            parse(
                "title: Graça\narrangement: 9 _ no-such\nmoment: Celebração\n---\nverso\n\ncoro\n\nverso\n"
            ),
            Ok(pasted)
        );
        let pasted_without_moment = song(
            "Graça",
            "",
            "",
            &[],
            vec![section("1", "", &["verso"]), section("2", "", &["coro"])],
            vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        assert_eq!(
            parse("title: Graça\narrangement:\n---\nverso\n\ncoro\n\nverso\n"),
            Ok(pasted_without_moment)
        );
    }

    #[test]
    fn round_trip_hand_built_songs_at_the_valid_edges() {
        let songs = round_trip_songs();
        assert_eq!(songs.len(), 12);
        let mut rejected = 0;
        for song in songs {
            match song.validate() {
                Ok(()) => assert_eq!(parse(&write(&song)), Ok(song.clone()), "{song:?}"),
                Err(SongError::BadLine { .. } | SongError::ArrangementWithoutSections) => {
                    rejected += 1;
                }
                Err(err) => panic!("unexpected {err} for {song:?}"),
            }
        }
        assert_eq!(
            rejected, 2,
            "the newline line and the sectionless arrangement"
        );
    }

    /// The valid edges, plus the two songs [`Song::validate`] rejects so they stay out of the
    /// round trip: a lyric line that contains a newline, and an arrangement with no sections.
    fn round_trip_songs() -> Vec<Song> {
        let mut songs = hand_built_songs();
        songs.push(song(
            "Quebra",
            "A",
            "",
            &[],
            vec![section("1", "Verso", &["uma\nlinha"])],
            vec![Step::Section(0)],
        ));
        songs.push(song("Pausa", "", "", &[], vec![], vec![Step::Instrumental]));
        songs
    }

    /// One song per edge that [`Song::validate`] now allows and that must survive `write` then
    /// `parse`: empty fields, internal whitespace, extra-name shape, and the file forms from
    /// the song file format.
    fn hand_built_songs() -> Vec<Song> {
        vec![
            song(
                "T",
                "",
                "",
                &[],
                vec![section("1", "", &["linha"])],
                vec![Step::Section(0)],
            ),
            song(
                "Graça Maior",
                "Israel Salazar",
                "F#",
                &[],
                vec![section("V1", "Verso 1", &["uma linha"])],
                vec![Step::Section(0)],
            ),
            song(
                "Pausa",
                "A",
                "",
                &[],
                vec![section("1", "Verso", &["linha"])],
                vec![],
            ),
            song(
                "Graça",
                "",
                "D",
                &[],
                vec![
                    section("V", "Verso", &["linha"]),
                    section("C", "Refrão", &["coro"]),
                ],
                vec![
                    Step::Section(0),
                    Step::Instrumental,
                    Step::Section(1),
                    Step::Section(0),
                ],
            ),
            song(
                "Graça",
                "A",
                "G",
                &[("note", "ao vivo"), ("note", ""), ("note", "ensaio")],
                vec![section("1", "Verso", &["linha"])],
                vec![Step::Section(0)],
            ),
            song(
                "Nomes",
                "B",
                "",
                &[
                    ("_", "x"),
                    ("a", "y"),
                    ("lyrics_source", "https://example.test/graca"),
                    ("title_", "kept"),
                    ("arrangements", "no"),
                ],
                vec![section("1", "", &["linha"])],
                vec![Step::Section(0)],
            ),
            song(
                "Quebra",
                "A",
                "",
                &[],
                vec![section(
                    "1",
                    "Verso",
                    &["##\u{00A0}Refrão", "--", "duas", "três"],
                )],
                vec![Step::Section(0)],
            ),
            song(
                "Sem Letra",
                "Alguém",
                "",
                &[("moment", "Comunhão")],
                vec![],
                vec![],
            ),
            song(
                "Á",
                "Z",
                "Bb",
                &[],
                vec![section("ABCD1234", "C", &["--"])],
                vec![Step::Instrumental],
            ),
            song(
                "Um",
                "Dois Tres",
                "",
                &[("titles", "keep"), ("note", "ao\tvivo")],
                vec![
                    section("1", "Refrão", &["linha"]),
                    section("2", "", &["outra"]),
                ],
                vec![Step::Section(0), Step::Section(1), Step::Section(0)],
            ),
        ]
    }

    #[test]
    fn round_trip_slide_rule_and_notes() {
        let mut named = section("1", "Refrão", &["Graça", "// baixo", "Amor"]);
        named.name = "Refrão".to_owned();
        let mut rule_song = song(
            "T",
            "",
            "",
            &[],
            vec![
                named,
                section("2", "", &["// instrumental", "//todos cantam"]),
            ],
            vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        );
        for (rule, header) in [
            (SlideRule::Paragraph, "slide_rule: paragraph\n"),
            (SlideRule::Lines(4), "slide_rule: lines 4\n"),
            (SlideRule::Lines(1), "slide_rule: lines 1\n"),
            (SlideRule::Lines(2), ""),
        ] {
            rule_song.slide_rule = rule;
            let text = write(&rule_song);
            assert!(
                text.contains(&format!("{header}arrangement: 1 2 1\n")),
                "{text}"
            );
            assert_eq!(parse(&text), Ok(rule_song.clone()));
            assert_eq!(write(&parse(&text).expect("parses")), text);
        }
        assert_eq!(
            rule_song.sections[1].note_text().as_deref(),
            Some("instrumental\ntodos cantam")
        );
    }

    #[test]
    fn slide_rule_applies_to_pasted_bodies_and_bad_values_fail() {
        let pasted =
            parse("title: T\nslide_rule: paragraph\n---\nA\nB\n\n// nota\n").expect("parses");
        assert_eq!(pasted.slide_rule, SlideRule::Paragraph);
        assert!(pasted.sections[1].is_note());
        for bad in ["lines 0", "lines x", "lines", "three", ""] {
            assert_err(
                &format!("title: T\nslide_rule: {bad}\n---\nA\n"),
                2,
                SongFileErrorKind::BadHeader,
            );
        }
        assert_err(
            "title: T\nslide_rule: paragraph\nslide_rule: lines 2\n---\nA\n",
            3,
            SongFileErrorKind::DuplicateHeader("slide_rule".to_owned()),
        );
    }

    #[test]
    fn old_files_without_a_rule_read_and_write_as_before() {
        let text = "title: T\nmoment: x\narrangement: 1\n---\n## 1\nA\n";
        let parsed = parse(text).expect("parses");
        assert_eq!(parsed.slide_rule, SlideRule::default());
        assert_eq!(write(&parsed), text);
    }
}
