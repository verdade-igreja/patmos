//! The lyrics of one version as the song page shows them: plain text where a line that is only
//! `[Name]` starts a section.
//!
//! ```text
//! [Verso 1]
//! O vento abre a porta
//! e a casa se enche
//!
//! a mesa já está posta
//!
//! [Refrão]
//! Casa aberta
//! ```
//!
//! - Each section is written once, in section order, under `[Name]`. The order it is sung in lives
//!   only in the arrangement ([`Song::arrangement`]), which the text never holds.
//! - A blank line inside a section is a stanza break, kept as a `--` line ([`Section::lines`]).
//!   Several blank lines are one break, and blank lines at a section's start or end are dropped.
//! - Lines before the first `[Name]` belong to a section with the default name for its place.
//!   A section with an empty name is written under that default name too.
//! - `[Name]` twice is one section: the lines under the second one continue the first, after a
//!   stanza break. Names are compared ignoring case.
//! - A line such as `[ ]`, `[]`, `[Verso` or `[a] b [c]` is not a section line: it is lyrics.
//!
//! [`with_lyrics`] reads a text back onto a version: sections keep their labels and their places
//! in the arrangement by name. The sections whose names match nothing pair up in order with the
//! old ones left over (a name changed in place); an old section still left leaves the
//! arrangement, and a new one still left is added to its end.

use crate::song::{block_name, normalise_pasted_line};
use crate::{Section, Song, Step};

const STANZA_BREAK: &str = "--";

/// The text of `song`'s lyrics. `default_name(i)` names section `i` when its name is empty (the
/// UI passes its localised "Seção {i + 1}").
pub fn lyrics_text(song: &Song, default_name: impl Fn(usize) -> String) -> String {
    let mut blocks = Vec::with_capacity(song.sections.len());
    for (index, section) in song.sections.iter().enumerate() {
        let name = if section.name.is_empty() {
            default_name(index)
        } else {
            section.name.clone()
        };
        let mut block = format!("[{name}]");
        for line in tidy_breaks(&section.lines) {
            block.push('\n');
            if line != STANZA_BREAK {
                block.push_str(line);
            }
        }
        blocks.push(block);
    }
    blocks.join("\n\n")
}

/// `song` with its sections read from `text` (see the module docs). Title, artist, key, extra
/// header lines and the slide rule are kept. Does not validate.
pub fn with_lyrics(song: &Song, text: &str, default_name: impl Fn(usize) -> String) -> Song {
    let parsed = parse(text, &default_name);
    let old_names: Vec<String> = song
        .sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            if section.name.is_empty() {
                default_name(index).to_lowercase()
            } else {
                section.name.to_lowercase()
            }
        })
        .collect();

    // old_for[new] = the old section this new one continues.
    let mut old_for: Vec<Option<usize>> = parsed
        .iter()
        .map(|(name, _)| {
            let name = name.to_lowercase();
            old_names.iter().position(|old| *old == name)
        })
        .collect();
    // Names changed in place: the sections left on both sides pair up in order.
    let mut unmatched_old = (0..song.sections.len())
        .filter(|old| !old_for.contains(&Some(*old)))
        .collect::<Vec<_>>()
        .into_iter();
    for slot in old_for.iter_mut().filter(|slot| slot.is_none()) {
        *slot = unmatched_old.next();
    }

    let mut used: Vec<String> = old_for
        .iter()
        .flatten()
        .map(|&old| song.sections[old].label.clone())
        .collect();
    let mut sections = Vec::with_capacity(parsed.len());
    for (new, (name, lines)) in parsed.into_iter().enumerate() {
        let label = match old_for[new] {
            Some(old) => song.sections[old].label.clone(),
            None => {
                let label = (1..)
                    .map(|n: usize| n.to_string())
                    .find(|label| !used.contains(label))
                    .expect("a free label");
                used.push(label.clone());
                label
            }
        };
        sections.push(Section { label, name, lines });
    }

    // A song that plays each section once, as written, keeps following the text: a section
    // typed or moved in the middle plays there.
    let as_written = song
        .arrangement
        .iter()
        .copied()
        .eq((0..song.sections.len()).map(Step::Section));
    let arrangement = if as_written {
        (0..sections.len()).map(Step::Section).collect()
    } else {
        let mut arrangement: Vec<Step> = song
            .arrangement
            .iter()
            .filter_map(|step| match *step {
                Step::Instrumental => Some(Step::Instrumental),
                Step::Section(old) => old_for
                    .iter()
                    .position(|&mapped| mapped == Some(old))
                    .map(Step::Section),
            })
            .collect();
        for (new, old) in old_for.iter().enumerate() {
            if old.is_none() {
                arrangement.push(Step::Section(new));
            }
        }
        arrangement
    };

    Song {
        sections,
        arrangement,
        ..song.clone()
    }
}

/// The `[Name]` a whole line names, or `None` when the line is lyrics.
fn section_name(line: &str) -> Option<String> {
    let name = block_name(line)?;
    (!name.contains('[') && !name.contains(']')).then_some(name)
}

/// The sections of `text` as (name, lines), in order of first appearance.
fn parse(text: &str, default_name: &impl Fn(usize) -> String) -> Vec<(String, Vec<String>)> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<usize> = None;
    let mut pending_break = false;
    for raw in text.split('\n') {
        let line = normalise_pasted_line(raw);
        if let Some(name) = section_name(&line) {
            let lower = name.to_lowercase();
            let index = match sections
                .iter()
                .position(|(existing, _)| existing.to_lowercase() == lower)
            {
                Some(index) => {
                    // The same name again continues that section after a stanza break.
                    pending_break = !sections[index].1.is_empty();
                    index
                }
                None => {
                    sections.push((name, Vec::new()));
                    pending_break = false;
                    sections.len() - 1
                }
            };
            current = Some(index);
            continue;
        }
        if line.is_empty() {
            if current.is_some_and(|index| !sections[index].1.is_empty()) {
                pending_break = true;
            }
            continue;
        }
        let index = match current {
            Some(index) => index,
            None => {
                sections.push((default_name(sections.len()), Vec::new()));
                current = Some(sections.len() - 1);
                sections.len() - 1
            }
        };
        let lines = &mut sections[index].1;
        if line == STANZA_BREAK {
            pending_break = !lines.is_empty();
            continue;
        }
        if pending_break && !lines.is_empty() {
            lines.push(STANZA_BREAK.to_owned());
        }
        pending_break = false;
        lines.push(line);
    }
    sections
}

/// The lines without `--` at the start, at the end, or right after another `--`.
fn tidy_breaks(lines: &[String]) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    for line in lines {
        if line == STANZA_BREAK && out.last().is_none_or(|last| *last == STANZA_BREAK) {
            continue;
        }
        out.push(line);
    }
    if out.last() == Some(&STANZA_BREAK) {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Step::{Instrumental as I, Section as S};

    fn name(index: usize) -> String {
        format!("Seção {}", index + 1)
    }

    #[test]
    fn a_section_typed_in_the_middle_of_a_plain_song_plays_there() {
        let plain = song(
            vec![section("1", "A", &["um"]), section("2", "B", &["dois"])],
            vec![S(0), S(1)],
        );
        let edited = with_lyrics(&plain, "[A]\num\n[C]\nnovo\n[B]\ndois", name);
        assert_eq!(edited.arrangement, vec![S(0), S(1), S(2)]);
        assert_eq!(edited.sections[1].name, "C");
    }

    fn section(label: &str, name: &str, lines: &[&str]) -> Section {
        Section {
            label: label.to_owned(),
            name: name.to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    fn song(sections: Vec<Section>, arrangement: Vec<Step>) -> Song {
        Song {
            title: "T".to_owned(),
            key: "G".to_owned(),
            sections,
            arrangement,
            ..Song::default()
        }
    }

    /// Shapes today's songs have: custom labels, unnamed sections, a note sung twice, an
    /// instrumental, an unused section, `--` breaks, markup, `//` lines, an empty section.
    fn todays_songs() -> Vec<Song> {
        vec![
            song(
                vec![
                    section("V1", "Verso 1", &["um", "dois"]),
                    section("C", "Refrão", &["**coro**", "_ê_"]),
                    section("N", "", &["// cantar baixo"]),
                    section("P", "Ponte", &["só aqui"]),
                ],
                vec![S(0), S(1), S(2), I, S(1), S(2)],
            ),
            song(
                vec![
                    section("1", "", &["a", "--", "b", "// aparte", "c"]),
                    section("2", "Final", &["Arranjo: não", "{{enfase}}", "##\u{a0}x"]),
                ],
                vec![S(0), S(1)],
            ),
            song(
                vec![section("1", "", &["a"]), section("x", "Vazio", &[])],
                vec![],
            ),
            Song::from_pasted(
                "T",
                "[Verso]\num\ndois\n\n[Refrão]\n**coro**\n\nVerso 2\nlinha\n\n// todos\n\n[Refrão]",
            ),
            Song::from_pasted("T", "A\n\nB\n\nA\n\n--\n\nC"),
            Song::from_pasted("T", ""),
        ]
    }

    #[test]
    fn todays_songs_convert_without_losing_lines() {
        for old in todays_songs() {
            let text = lyrics_text(&old, name);
            let again = with_lyrics(&old, &text, name);
            assert_eq!(again.arrangement, old.arrangement, "{text}");
            assert_eq!(again.sections.len(), old.sections.len(), "{text}");
            for (index, (new, was)) in again.sections.iter().zip(&old.sections).enumerate() {
                assert_eq!(new.label, was.label);
                assert_eq!(new.lines, tidy_breaks(&was.lines), "{text}");
                let expected = if was.name.is_empty() {
                    name(index)
                } else {
                    was.name.clone()
                };
                assert_eq!(new.name, expected);
            }
            assert_eq!((&again.title, &again.key), (&old.title, &old.key));
            assert_eq!(lyrics_text(&with_lyrics(&old, &text, name), name), text);
        }
    }

    #[test]
    fn text_makes_sections_and_the_same_text_again() {
        let text = "[Verso 1]\nO vento abre a porta\ne a casa se enche\n\na mesa já está posta\n\n\
                    [Refrão]\nCasa aberta\n\n[Ponte]";
        let song = with_lyrics(&Song::default(), text, name);
        assert_eq!(
            song.sections,
            [
                section(
                    "1",
                    "Verso 1",
                    &[
                        "O vento abre a porta",
                        "e a casa se enche",
                        "--",
                        "a mesa já está posta"
                    ]
                ),
                section("2", "Refrão", &["Casa aberta"]),
                section("3", "Ponte", &[]),
            ]
        );
        assert_eq!(song.arrangement, [S(0), S(1), S(2)]);
        assert_eq!(lyrics_text(&song, name), text);
    }

    #[test]
    fn a_name_twice_is_one_section() {
        let song = with_lyrics(
            &Song::default(),
            "[Refrão]\na\n\n[Verso]\nb\n\n[refrão]\nc\n\n[Refrão]",
            name,
        );
        assert_eq!(
            song.sections,
            [
                section("1", "Refrão", &["a", "--", "c"]),
                section("2", "Verso", &["b"])
            ]
        );
    }

    #[test]
    fn an_empty_or_unclosed_bracket_line_is_lyrics() {
        let song = with_lyrics(
            &Song::default(),
            "[ ]\n[]\n[Verso\n[a] b [c]\n  [Coro]  \nx",
            name,
        );
        assert_eq!(
            song.sections,
            [
                section("1", "Seção 1", &["[ ]", "[]", "[Verso", "[a] b [c]"]),
                section("2", "Coro", &["x"]),
            ]
        );
    }

    #[test]
    fn blank_lines_collapse_and_edges_are_dropped() {
        let song = with_lyrics(
            &Song::default(),
            "\r\n[A]\r\n\r\n\r\nx\n\n\n\ny\n--\n\nz\n\n",
            name,
        );
        assert_eq!(
            song.sections,
            [section("1", "A", &["x", "--", "y", "--", "z"])]
        );
    }

    #[test]
    fn the_arrangement_follows_names_renames_and_removals() {
        let old = song(
            vec![
                section("V", "Verso", &["v"]),
                section("C", "Refrão", &["c"]),
                section("P", "Ponte", &["p"]),
            ],
            vec![S(0), S(1), I, S(1), S(2)],
        );
        // Refrão moved first, Verso renamed, Ponte renamed to Final.
        let new = with_lyrics(&old, "[Refrão]\nc\n\n[Verso 1]\nv\n\n[Final]\nf", name);
        assert_eq!(
            new.sections,
            [
                section("C", "Refrão", &["c"]),
                section("V", "Verso 1", &["v"]),
                section("P", "Final", &["f"]),
            ]
        );
        assert_eq!(new.arrangement, [S(1), S(0), I, S(0), S(2)]);
        // Ponte gone and a new section: the arrangement drops one and gains the other.
        let new = with_lyrics(&old, "[Verso]\nv\n\n[Refrão]\nc", name);
        assert_eq!(new.arrangement, [S(0), S(1), I, S(1)]);
        let new = with_lyrics(
            &old,
            "[Verso]\nv\n\n[Refrão]\nc\n\n[Ponte]\np\n\n[Fim]\nf",
            name,
        );
        assert_eq!(new.arrangement, [S(0), S(1), I, S(1), S(2), S(3)]);
        assert_eq!(new.sections[3].label, "1");
    }

    #[test]
    fn a_new_label_skips_the_ones_in_use() {
        let old = song(vec![section("1", "A", &["a"])], vec![S(0)]);
        let new = with_lyrics(&old, "[A]\na\n\n[B]\nb", name);
        assert_eq!(new.sections[1].label, "2");
        assert_eq!(new.validate(), Ok(()));
    }
}
