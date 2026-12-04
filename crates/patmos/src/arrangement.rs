//! Arrangement editor: chips, the section table, and the song those edits make.
//!
//! [`chip_editor`] draws the shared widget. The app saves. [`item_arrangement`] and
//! [`song_with_renamed_sections`] decide what a run-order item writes, and [`NewSongDraft`]
//! turns a paste into sections the operator can still rearrange before saving.

use patmos_core::{Section, Song, SongError, Step};

use crate::i18n::Tr;
use crate::operator::{self};

/// One section while its label and name are edited. The lines stay as they were parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionEdit {
    pub label: String,
    pub name: String,
    pub lines: Vec<String>,
}

/// Which way a selected chip moves in the arrangement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipMove {
    /// Swap with the previous step.
    Earlier,
    /// Swap with the next step.
    Later,
}

/// The chips and the section table open in the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrangementEdit {
    pub sections: Vec<SectionEdit>,
    pub steps: Vec<Step>,
    /// Index into [`Self::steps`]. `None` when the arrangement is empty.
    pub selected: Option<usize>,
}

impl ArrangementEdit {
    /// Sections from `song`, steps from `steps` (the song's arrangement, or an item's own).
    ///
    /// The first chip is selected so the move buttons have a target. An empty arrangement
    /// has no selection, and a new chip is then inserted at the end.
    pub fn from_song(song: &Song, steps: &[Step]) -> Self {
        Self {
            sections: song
                .sections
                .iter()
                .map(|section| SectionEdit {
                    label: section.label.clone(),
                    name: section.name.clone(),
                    lines: section.lines.clone(),
                })
                .collect(),
            steps: steps.to_vec(),
            selected: if steps.is_empty() { None } else { Some(0) },
        }
    }

    /// Swaps the selected chip one step. The selection follows it.
    ///
    /// Does nothing at either end, or when nothing is selected.
    pub fn move_selected(&mut self, direction: ChipMove) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        if index >= self.steps.len() {
            return false;
        }
        let other = match direction {
            ChipMove::Earlier => match index.checked_sub(1) {
                Some(other) => other,
                None => return false,
            },
            ChipMove::Later => {
                let other = index + 1;
                if other >= self.steps.len() {
                    return false;
                }
                other
            }
        };
        self.steps.swap(index, other);
        self.selected = Some(other);
        true
    }

    /// Removes the selected chip.
    ///
    /// The chip that slides into the same index becomes selected, or the new last chip when
    /// the last one was removed. An empty arrangement has no selection.
    pub fn remove_selected(&mut self) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        if index >= self.steps.len() {
            return false;
        }
        self.steps.remove(index);
        self.selected = if self.steps.is_empty() {
            None
        } else {
            Some(index.min(self.steps.len() - 1))
        };
        true
    }

    /// Inserts `section` after the selected chip, or at the end when nothing is selected.
    ///
    /// The new chip is selected. An index that is not a section is refused and the edit
    /// stays as it was.
    pub fn insert_section(&mut self, section: usize) -> bool {
        if section >= self.sections.len() {
            return false;
        }
        self.insert_step(Step::Section(section));
        true
    }

    /// Inserts an instrumental step after the selected chip, or at the end.
    ///
    /// The new chip is selected.
    pub fn insert_instrumental(&mut self) {
        self.insert_step(Step::Instrumental);
    }

    /// A song with this edit's labels, names, lines and steps.
    ///
    /// `title`, `artist`, `key` and `extra` come from the caller: an existing song keeps its
    /// header, and a new song passes the fields the operator typed.
    pub fn to_song(
        &self,
        title: &str,
        artist: &str,
        key: &str,
        extra: &[(String, String)],
    ) -> Song {
        Song {
            title: title.to_owned(),
            artist: artist.to_owned(),
            key: key.to_owned(),
            extra: extra.to_vec(),
            sections: self
                .sections
                .iter()
                .map(|section| Section {
                    label: section.label.clone(),
                    name: section.name.clone(),
                    lines: section.lines.clone(),
                })
                .collect(),
            arrangement: self.steps.clone(),
            ..Song::default()
        }
    }

    fn insert_step(&mut self, step: Step) {
        let at = match self.selected {
            Some(index) if index < self.steps.len() => index + 1,
            _ => self.steps.len(),
        };
        self.steps.insert(at, step);
        self.selected = Some(at);
    }
}

/// Arrangement stored on a run-order item.
///
/// `None` uses the song's own arrangement. Edited steps that are still the song's arrangement
/// stay `None`, including when the operator changed them and then changed them back. Any other
/// list is the item's own copy.
pub fn item_arrangement<'a>(song_steps: &[Step], edited: &'a [Step]) -> Option<&'a [Step]> {
    if edited == song_steps {
        None
    } else {
        Some(edited)
    }
}

/// `base` with this edit's labels and names, keeping the song's arrangement.
///
/// `None` when every label and name is unchanged. An item stores its steps separately; a rename
/// is written on the song so the other items that follow the song keep the song's arrangement.
pub fn song_with_renamed_sections(base: &Song, edit: &ArrangementEdit) -> Option<Song> {
    let changed = base.sections.len() != edit.sections.len()
        || base
            .sections
            .iter()
            .zip(&edit.sections)
            .any(|(section, edited)| section.label != edited.label || section.name != edited.name);
    if !changed {
        return None;
    }
    let mut song = edit.to_song(&base.title, &base.artist, &base.key, &base.extra);
    song.arrangement = base.arrangement.clone();
    Some(song)
}

/// Why Save is disabled, as a Fluent id and placeables.
///
/// Section, line and extra-header numbers are 1-based, the way the operator counts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongProblem {
    pub id: &'static str,
    pub args: Vec<(&'static str, String)>,
}

/// Maps [`SongError`] onto the `song-error-*` messages.
pub fn song_problem(error: &SongError) -> SongProblem {
    match error {
        SongError::EmptyTitle => SongProblem {
            id: "song-error-empty-title",
            args: Vec::new(),
        },
        SongError::BadTitle => SongProblem {
            id: "song-error-bad-title",
            args: Vec::new(),
        },
        SongError::BadArtist => SongProblem {
            id: "song-error-bad-artist",
            args: Vec::new(),
        },
        SongError::BadKey => SongProblem {
            id: "song-error-bad-key",
            args: Vec::new(),
        },
        SongError::BadLabel(label) => SongProblem {
            id: "song-error-bad-label",
            args: vec![("label", label.clone())],
        },
        SongError::DuplicateLabel(label) => SongProblem {
            id: "song-error-duplicate-label",
            args: vec![("label", label.clone())],
        },
        SongError::BadSectionName { section } => SongProblem {
            id: "song-error-bad-section-name",
            args: vec![("section", (section + 1).to_string())],
        },
        SongError::BadLine { section, line } => SongProblem {
            id: "song-error-bad-line",
            args: vec![
                ("section", (section + 1).to_string()),
                ("line", (line + 1).to_string()),
            ],
        },
        SongError::BadExtraName { name, .. } => SongProblem {
            id: "song-error-bad-extra-name",
            args: vec![("name", name.clone())],
        },
        SongError::BadExtraValue { index } => SongProblem {
            id: "song-error-bad-extra-value",
            args: vec![("index", (index + 1).to_string())],
        },
        SongError::MissingSection(_) => SongProblem {
            id: "song-error-missing-section",
            args: Vec::new(),
        },
        SongError::ArrangementWithoutSections => SongProblem {
            id: "song-error-arrangement-without-sections",
            args: Vec::new(),
        },
    }
}

pub(crate) fn chip_text(edit: &ArrangementEdit, step: Step) -> String {
    match step {
        Step::Section(index) => edit
            .sections
            .get(index)
            .map(|section| section.label.clone())
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| "?".to_owned()),
        Step::Instrumental => operator::INSTRUMENTAL_CHIP.to_owned(),
    }
}

pub(crate) fn menu_label(tr: &Tr, index: usize, section: &SectionEdit) -> String {
    let name = display_name(tr, index, &section.name);
    if section.label.is_empty() {
        name
    } else {
        format!("{}  {name}", section.label)
    }
}

pub(crate) fn display_name(tr: &Tr, index: usize, name: &str) -> String {
    if name.is_empty() {
        tr.t_args("section-default-name", &[("n", (index + 1).to_string())])
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grace() -> Song {
        Song {
            title: "Graça".to_owned(),
            artist: "Israel Salazar".to_owned(),
            key: "D".to_owned(),
            extra: vec![("moment".to_owned(), "Celebração".to_owned())],
            slide_rule: Default::default(),
            sections: vec![
                Section {
                    label: "1".to_owned(),
                    name: "Verso".to_owned(),
                    lines: vec!["Graça que me alcançou".to_owned()],
                },
                Section {
                    label: "2".to_owned(),
                    name: "Refrão".to_owned(),
                    lines: vec!["Eterno".to_owned(), "é o teu amor".to_owned()],
                },
                Section {
                    label: "3".to_owned(),
                    name: String::new(),
                    lines: vec!["Amém".to_owned()],
                },
            ],
            arrangement: vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(0),
                Step::Section(2),
            ],
        }
    }

    #[test]
    fn move_selected_swaps_and_follows_the_chip() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &song.arrangement);
        assert_eq!(edit.selected, Some(0));
        assert!(!edit.move_selected(ChipMove::Earlier));
        assert!(edit.move_selected(ChipMove::Later));
        assert_eq!(
            edit.steps,
            vec![
                Step::Section(1),
                Step::Section(0),
                Step::Section(0),
                Step::Section(2),
            ]
        );
        assert_eq!(edit.selected, Some(1));
        edit.selected = Some(edit.steps.len() - 1);
        assert!(!edit.move_selected(ChipMove::Later));
        edit.selected = None;
        assert!(!edit.move_selected(ChipMove::Later));
    }

    #[test]
    fn remove_selected_closes_the_gap_and_keeps_a_chip_selected() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &song.arrangement);
        edit.selected = Some(3);
        assert!(edit.remove_selected());
        assert_eq!(edit.selected, Some(2));
        assert_eq!(edit.steps.len(), 3);
        assert!(edit.remove_selected());
        assert!(edit.remove_selected());
        assert!(edit.remove_selected());
        assert!(edit.steps.is_empty());
        assert_eq!(edit.selected, None);
        assert!(!edit.remove_selected());
    }

    #[test]
    fn insert_goes_after_the_selection_or_at_the_end() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &song.arrangement);
        edit.selected = Some(0);
        assert!(edit.insert_section(2));
        assert_eq!(
            edit.steps,
            vec![
                Step::Section(0),
                Step::Section(2),
                Step::Section(1),
                Step::Section(0),
                Step::Section(2),
            ]
        );
        assert_eq!(edit.selected, Some(1));
        assert!(!edit.insert_section(9));
        assert_eq!(edit.steps.len(), 5);

        edit.selected = None;
        edit.insert_instrumental();
        assert_eq!(edit.steps.last(), Some(&Step::Instrumental));
        assert_eq!(edit.selected, Some(edit.steps.len() - 1));

        let mut empty = ArrangementEdit::from_song(&song, &[]);
        assert_eq!(empty.selected, None);
        assert!(empty.insert_section(0));
        assert_eq!(empty.steps, vec![Step::Section(0)]);
        assert_eq!(empty.selected, Some(0));
    }

    #[test]
    fn to_song_keeps_lines_and_the_header_and_uses_the_edited_steps() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &song.arrangement);
        edit.sections[0].label = "V1".to_owned();
        edit.sections[2].name = "Ponte".to_owned();
        edit.remove_selected();
        let written = edit.to_song(&song.title, &song.artist, &song.key, &song.extra);
        assert_eq!(written.title, "Graça");
        assert_eq!(written.extra, song.extra);
        assert_eq!(written.sections[0].label, "V1");
        assert_eq!(written.sections[0].lines, song.sections[0].lines);
        assert_eq!(written.sections[2].name, "Ponte");
        assert_eq!(written.arrangement, edit.steps);
        assert!(written.validate().is_ok());
    }

    #[test]
    fn a_bad_or_repeated_label_fails_validate_and_is_still_stored() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &song.arrangement);
        edit.sections[0].label = "too long".to_owned();
        let error = edit
            .to_song(&song.title, &song.artist, &song.key, &song.extra)
            .validate()
            .unwrap_err();
        assert_eq!(error, SongError::BadLabel("too long".to_owned()));

        edit.sections[0].label = "2".to_owned();
        let error = edit
            .to_song(&song.title, &song.artist, &song.key, &song.extra)
            .validate()
            .unwrap_err();
        assert_eq!(error, SongError::DuplicateLabel("2".to_owned()));
    }

    #[test]
    fn item_arrangement_is_owned_only_when_it_differs_from_the_song() {
        let song = grace();
        assert_eq!(item_arrangement(&song.arrangement, &song.arrangement), None);
        let edited = [Step::Section(1), Step::Section(0)];
        assert_eq!(
            item_arrangement(&song.arrangement, &edited),
            Some(edited.as_slice())
        );
        assert_eq!(
            item_arrangement(&song.arrangement, &[]),
            Some([].as_slice())
        );
    }

    #[test]
    fn renaming_updates_the_song_and_leaves_its_arrangement_alone() {
        let song = grace();
        let mut edit = ArrangementEdit::from_song(&song, &[Step::Section(1), Step::Instrumental]);
        assert!(song_with_renamed_sections(&song, &edit).is_none());
        edit.sections[0].name = "Verso 1".to_owned();
        let renamed = song_with_renamed_sections(&song, &edit).unwrap();
        assert_eq!(renamed.sections[0].name, "Verso 1");
        assert_eq!(renamed.sections[0].lines, song.sections[0].lines);
        assert_eq!(renamed.arrangement, song.arrangement);
        assert_ne!(renamed.arrangement, edit.steps);
        assert_eq!(renamed.extra, song.extra);
    }

    #[test]
    fn song_problem_uses_one_based_line_numbers() {
        assert_eq!(
            song_problem(&SongError::EmptyTitle).id,
            "song-error-empty-title"
        );
        let bad_label = song_problem(&SongError::BadLabel("**".to_owned()));
        assert_eq!(bad_label.id, "song-error-bad-label");
        assert_eq!(bad_label.args[0].0, "label");
        assert_eq!(bad_label.args[0].1, "**");
        let problem = song_problem(&SongError::BadLine {
            section: 0,
            line: 2,
        });
        assert_eq!(problem.id, "song-error-bad-line");
        assert_eq!(problem.args[0], ("section", "1".to_owned()));
        assert_eq!(problem.args[1], ("line", "3".to_owned()));
        assert_eq!(
            song_problem(&SongError::MissingSection(4)).id,
            "song-error-missing-section"
        );
        assert_eq!(
            song_problem(&SongError::ArrangementWithoutSections).id,
            "song-error-arrangement-without-sections"
        );
        assert!(song_problem(&SongError::MissingSection(4)).args.is_empty());
        assert_eq!(
            song_problem(&SongError::BadTitle).id,
            "song-error-bad-title"
        );
        assert_eq!(
            song_problem(&SongError::BadArtist).id,
            "song-error-bad-artist"
        );
        assert_eq!(song_problem(&SongError::BadKey).id, "song-error-bad-key");
        let section_name = song_problem(&SongError::BadSectionName { section: 1 });
        assert_eq!(section_name.id, "song-error-bad-section-name");
        assert_eq!(section_name.args[0], ("section", "2".to_owned()));
        let extra_name = song_problem(&SongError::BadExtraName {
            index: 0,
            name: "title".to_owned(),
        });
        assert_eq!(extra_name.id, "song-error-bad-extra-name");
        assert_eq!(extra_name.args[0], ("name", "title".to_owned()));
        let extra_value = song_problem(&SongError::BadExtraValue { index: 2 });
        assert_eq!(extra_value.id, "song-error-bad-extra-value");
        assert_eq!(extra_value.args[0], ("index", "3".to_owned()));
    }
}
