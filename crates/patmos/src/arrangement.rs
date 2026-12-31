//! What a run-order item stores of an arrangement, and why a song cannot be saved.

use patmos_core::{SongError, Step};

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

#[cfg(test)]
mod tests {
    use patmos_core::{Section, Song};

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
