//! The text a song editor shows for one version, and the version it makes again.
//!
//! Two forms, both read by [`from_text`]:
//!
//! * Plain pasted lyrics ([`Song::from_pasted`]): blocks separated by blank lines, `[Name]` on a
//!   block's first line, `//` notes. Pasting from another app is this form, and it is read
//!   exactly as before. A text is plain unless its first non-blank line is an arrangement line.
//! * The lossless form, written by [`to_text`] when the plain form would lose something (a
//!   custom label, a section the arrangement never uses, an instrumental step, a note sung twice,
//!   an empty arrangement). It is the body of a song file ([`crate::song_file`]) with the
//!   arrangement as its first line:
//!
//! ```text
//! Arranjo: V1 C _ C
//!
//! ## V1 Verso 1
//! first line
//! second line
//!
//! ## C Refrão
//! // sung twice
//! chorus
//! ```
//!
//! `Arranjo:` is followed by space-separated section labels, and `_` is an instrumental step. An
//! empty value is an empty arrangement. Each `## <label> <name>` line starts a section once, with
//! its label and an optional name; the lines under it (trimmed, blank lines skipped) are the
//! section's lines, `--` breaks, markup and `//` notes included. A section the arrangement does
//! not name is still listed. The text has no trailing newline.
//!
//! [`to_text`] then [`from_text`] gives the same sections and arrangement, and [`from_text`] then
//! [`to_text`] gives the same text, for every song that [`Song::validate`] accepts and for every
//! text [`to_text`] writes.

use std::error::Error;
use std::fmt;

use crate::{Section, Song, Step};

const ARRANGEMENT_PREFIX: &str = "Arranjo:";
const SECTION_PREFIX: &str = "## ";
const BARE_SECTION: &str = "##";
const INSTRUMENTAL: &str = "_";

/// What is wrong with a lossless text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextErrorKind {
    /// An arrangement token is not `_` and not a section label.
    UnknownLabel(String),
    /// A non-blank line sits between the arrangement line and the first `##` line.
    TextBeforeSection,
    /// A `##` line has no label.
    BadSectionHeader,
}

/// A lossless text [`from_text`] rejected, with the 1-based line it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextError {
    pub line: usize,
    pub kind: TextErrorKind,
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            TextErrorKind::UnknownLabel(label) => {
                write!(f, "unknown arrangement label {label:?}")?;
            }
            TextErrorKind::TextBeforeSection => write!(f, "text before the first section")?,
            TextErrorKind::BadSectionHeader => write!(f, "section header has no label")?,
        }
        write!(f, " on line {}", self.line)
    }
}

impl Error for TextError {}

/// The text to show for `song`: plain pasted lyrics when they make the same sections and
/// arrangement again, otherwise the lossless form.
pub fn to_text(song: &Song) -> String {
    let plain = plain_text(song);
    if !plain.trim_start().starts_with(ARRANGEMENT_PREFIX) {
        let again = Song::from_pasted("", &plain);
        if again.sections == song.sections && again.arrangement == song.arrangement {
            return plain;
        }
    }
    lossless_text(song)
}

/// The song `text` says, with `title`, an empty artist and key, no extra header lines and the
/// default slide rule. Does not validate.
pub fn from_text(title: &str, text: &str) -> Result<Song, TextError> {
    let normalised = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let normalised = normalised.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalised.split('\n').collect();
    let Some(first) = lines.iter().position(|line| !line.trim().is_empty()) else {
        return Ok(Song::from_pasted(title, text));
    };
    let Some(value) = lines[first].trim().strip_prefix(ARRANGEMENT_PREFIX) else {
        return Ok(Song::from_pasted(title, text));
    };
    let mut sections: Vec<Section> = Vec::new();
    for (offset, line) in lines[first + 1..].iter().enumerate() {
        let line_no = first + offset + 2;
        match section_header(line) {
            Some(Some((label, name))) => sections.push(Section {
                label,
                name,
                lines: Vec::new(),
            }),
            Some(None) => {
                return Err(TextError {
                    line: line_no,
                    kind: TextErrorKind::BadSectionHeader,
                });
            }
            None if line.trim().is_empty() => {}
            None => match sections.last_mut() {
                Some(section) => section.lines.push(line.trim().to_owned()),
                None => {
                    return Err(TextError {
                        line: line_no,
                        kind: TextErrorKind::TextBeforeSection,
                    });
                }
            },
        }
    }
    let mut arrangement = Vec::new();
    for token in value.split_whitespace() {
        if token == INSTRUMENTAL {
            arrangement.push(Step::Instrumental);
            continue;
        }
        let Some(index) = sections.iter().position(|section| section.label == token) else {
            return Err(TextError {
                line: first + 1,
                kind: TextErrorKind::UnknownLabel(token.to_owned()),
            });
        };
        arrangement.push(Step::Section(index));
    }
    let mut song = Song::from_pasted(title, "");
    song.sections = sections;
    song.arrangement = arrangement;
    Ok(song)
}

/// The lyrics of a song as pasted text: each step of the arrangement as a block, a named section
/// under `[Name]`. Pasting it back makes the same sections, as long as no two sections share
/// their lines. An instrumental step has no text.
pub fn plain_text(song: &Song) -> String {
    let mut blocks = Vec::new();
    for step in &song.arrangement {
        let Step::Section(index) = *step else {
            continue;
        };
        let Some(section) = song.sections.get(index) else {
            continue;
        };
        let mut lines = Vec::new();
        if !section.is_note() && !section.name.is_empty() {
            lines.push(format!("[{}]", section.name));
        }
        lines.extend(section.lines.iter().cloned());
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n\n")
}

fn lossless_text(song: &Song) -> String {
    let steps: Vec<String> = song
        .arrangement
        .iter()
        .map(|step| match step {
            Step::Instrumental => INSTRUMENTAL.to_owned(),
            Step::Section(index) => song
                .sections
                .get(*index)
                .map(|section| section.label.clone())
                .unwrap_or_else(|| index.to_string()),
        })
        .collect();
    let mut out = ARRANGEMENT_PREFIX.to_owned();
    if !steps.is_empty() {
        out.push(' ');
        out.push_str(&steps.join(" "));
    }
    for section in &song.sections {
        out.push_str("\n\n");
        out.push_str(SECTION_PREFIX);
        out.push_str(&section.label);
        if !section.name.is_empty() {
            out.push(' ');
            out.push_str(&section.name);
        }
        for line in &section.lines {
            out.push('\n');
            out.push_str(line);
        }
    }
    out
}

/// `Some(Some((label, name)))` for a `## label name` line, `Some(None)` for a `##` with no
/// label, `None` for any other line. No leading whitespace is allowed.
fn section_header(line: &str) -> Option<Option<(String, String)>> {
    let line = line.trim_end();
    if line == BARE_SECTION {
        return Some(None);
    }
    let rest = line.strip_prefix(SECTION_PREFIX)?.trim();
    if rest.is_empty() {
        return Some(None);
    }
    Some(Some(match rest.split_once(char::is_whitespace) {
        Some((label, name)) => (label.to_owned(), name.trim().to_owned()),
        None => (rest.to_owned(), String::new()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(label: &str, name: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: name.to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    fn song(sections: Vec<Section>, arrangement: Vec<Step>) -> Song {
        let mut song = Song::from_pasted("T", "");
        song.sections = sections;
        song.arrangement = arrangement;
        song
    }

    /// Every shape a version can have that the plain form would lose or must keep.
    fn fixtures() -> Vec<Song> {
        use Step::{Instrumental as I, Section as S};
        vec![
            // Custom labels, a name, a note sung twice, an instrumental, an unused section.
            song(
                vec![
                    section("V1", "Verso 1", &["um", "dois"]),
                    section("C", "Refrão", &["**coro**", "_ê_"]),
                    section("N", "", &["// cantar baixo"]),
                    section("P", "Ponte", &["só aqui"]),
                ],
                vec![S(0), S(1), S(2), I, S(1), S(2)],
            ),
            // `--` breaks, markup, a `//` line inside a lyric block and a lyric that is `Arranjo:`.
            song(
                vec![
                    section("1", "", &["a", "--", "b", "// aparte", "c"]),
                    section(
                        "2",
                        "Final",
                        &["Arranjo: não é a primeira linha", "{{enfase}}"],
                    ),
                ],
                vec![S(0), S(1)],
            ),
            // An empty arrangement and a section with no lines.
            song(
                vec![section("1", "", &["a"]), section("x", "Vazio", &[])],
                vec![],
            ),
            // Instrumental only.
            song(vec![section("1", "", &["a"])], vec![I, S(0), I]),
            // Plain shapes: default labels, a repeat, a named section, a note.
            Song::from_pasted(
                "T",
                "[Verso]\num\ndois\n\n[Refrão]\n**coro**\n\nVerso 2\nlinha\n\n// todos\n\n[Refrão]",
            ),
            Song::from_pasted("T", "A\n\nB\n\nA\n\n--\n\nC"),
            // No sections.
            Song::from_pasted("T", ""),
        ]
    }

    #[test]
    fn a_version_survives_text_and_back() {
        for song in fixtures() {
            assert_eq!(song.validate(), Ok(()), "{song:?}");
            let text = to_text(&song);
            let again = from_text("T", &text).expect("the text is read");
            assert_eq!(again.sections, song.sections, "{text}");
            assert_eq!(again.arrangement, song.arrangement, "{text}");
            assert_eq!(to_text(&again), text);
        }
    }

    #[test]
    fn text_survives_a_version_and_back() {
        for song in fixtures() {
            let text = to_text(&song);
            let version = from_text("T", &text).unwrap();
            assert_eq!(to_text(&version), text);
            assert_eq!(from_text("T", &to_text(&version)).unwrap(), version);
        }
    }

    #[test]
    fn the_plain_form_is_kept_when_it_loses_nothing() {
        let text = "[Verso]\num\ndois\n\n[Refrão]\n**coro**\n\n[Verso]\num\ndois";
        let song = from_text("T", text).unwrap();
        assert_eq!(song, Song::from_pasted("T", text));
        assert_eq!(to_text(&song), text);
    }

    #[test]
    fn the_lossless_form_is_used_for_what_plain_cannot_hold() {
        let song = &fixtures()[0];
        assert_eq!(
            to_text(song),
            "Arranjo: V1 C N _ C N\n\n## V1 Verso 1\num\ndois\n\n## C Refrão\n**coro**\n_ê_\n\n\
             ## N\n// cantar baixo\n\n## P Ponte\nsó aqui"
        );
    }

    #[test]
    fn pasting_the_old_plain_format_reads_as_before() {
        for text in [
            "A\n\nB\n\nA",
            "  ## Refrão  \r\nainda\n\n## outro",
            "[Refrão]\nGraça\n\n[Refrão]",
            "// só nota",
            "",
            "\n\n",
        ] {
            assert_eq!(from_text("T", text).unwrap(), Song::from_pasted("T", text));
        }
    }

    #[test]
    fn the_arrangement_line_may_be_indented_and_the_text_crlf() {
        let song = from_text(
            "T",
            "\r\n  Arranjo: A _ A\r\n\r\n## A Refrão\r\n  coro  \r\n",
        )
        .unwrap();
        assert_eq!(song.sections, [section("A", "Refrão", &["coro"])]);
        assert_eq!(
            song.arrangement,
            [Step::Section(0), Step::Instrumental, Step::Section(0)]
        );
    }

    #[test]
    fn errors_name_their_line() {
        assert_eq!(
            from_text("T", "Arranjo: A B\n\n## A\nx").unwrap_err(),
            TextError {
                line: 1,
                kind: TextErrorKind::UnknownLabel("B".to_owned())
            }
        );
        assert_eq!(
            from_text("T", "\nArranjo: A\nsolta\n## A\nx").unwrap_err(),
            TextError {
                line: 3,
                kind: TextErrorKind::TextBeforeSection
            }
        );
        assert_eq!(
            from_text("T", "Arranjo:\n\n## A\nx\n##\ny").unwrap_err(),
            TextError {
                line: 5,
                kind: TextErrorKind::BadSectionHeader
            }
        );
    }

    #[test]
    fn a_duplicate_label_is_left_to_validation() {
        let song = from_text("T", "Arranjo: A\n\n## A\nx\n\n## A\ny").unwrap();
        assert!(song.validate().is_err());
    }
}
