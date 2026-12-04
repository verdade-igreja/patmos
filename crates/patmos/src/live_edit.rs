//! Live edit: replace one slide's text and keep every repeat of that section in step.
//!
//! The operator types into one row. The lines live on the section, so each later row of the
//! same section shows the same change. The app writes the song and rebuilds playback.

use patmos_core::Song;

/// Song after the text of one slide is replaced.
///
/// `section` and `slide` are the indexes a slide-list row carries, counted at `max_lines` (the
/// selection's template). `new_text` is the box contents, split on `\n`.
/// [`Section::replace_slide`](patmos_core::Section::replace_slide) trims, drops blank lines, and
/// tags an untagged section so the other slides keep their boundaries.
///
/// `None` when `section` or `slide` is not a slide of this song, so a stale row does not panic.
pub fn edited_song(
    song: &Song,
    section: usize,
    slide: usize,
    new_text: &str,
    max_lines: usize,
) -> Option<Song> {
    let current = song.sections.get(section)?;
    if slide >= current.slides(max_lines).len() {
        return None;
    }
    let mut edited = song.clone();
    let lines: Vec<&str> = new_text.split('\n').collect();
    edited.sections[section].replace_slide(slide, &lines, max_lines);
    Some(edited)
}

#[cfg(test)]
mod tests {
    use patmos_core::{DEFAULT_MAX_LINES, Section, Song, Step};

    use super::edited_song;

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|line| (*line).to_owned()).collect()
    }

    /// Untagged 5-line section, `max_lines` 2, slide 1 edited the way the song model specifies:
    /// the other chunks stay, blanks drop, and both arrangement repeats show the new text.
    #[test]
    fn edited_song_replaces_one_slide_and_every_repeat_of_that_section() {
        let song = Song {
            title: "Graça".to_owned(),
            artist: "Israel Salazar".to_owned(),
            key: "D".to_owned(),
            extra: vec![("moment".to_owned(), "Celebração".to_owned())],
            slide_rule: Default::default(),
            sections: vec![
                Section {
                    label: "1".to_owned(),
                    name: "Verso".to_owned(),
                    lines: lines(&["a", "b", "c", "d", "e"]),
                },
                Section {
                    label: "2".to_owned(),
                    name: "Refrão".to_owned(),
                    lines: lines(&["r1", "r2"]),
                },
            ],
            arrangement: vec![Step::Section(0), Step::Section(1), Step::Section(0)],
        };

        let edited = edited_song(&song, 0, 1, "  X  \n \nY\n\tZ\t", DEFAULT_MAX_LINES)
            .expect("slide 1 exists");

        assert_eq!(edited.title, song.title);
        assert_eq!(edited.artist, song.artist);
        assert_eq!(edited.key, song.key);
        assert_eq!(edited.extra, song.extra);
        assert_eq!(edited.arrangement, song.arrangement);
        assert_eq!(edited.sections[0].label, "1");
        assert_eq!(edited.sections[0].name, "Verso");
        assert_eq!(
            edited.sections[0].lines,
            lines(&["a", "b", "--", "X", "Y", "Z", "--", "e"])
        );
        assert_eq!(edited.sections[1], song.sections[1]);
        assert!(edited.validate().is_ok());
        assert_eq!(song.sections[0].lines, lines(&["a", "b", "c", "d", "e"]));

        let shown: Vec<_> = patmos_core::rows(&edited, &edited.arrangement, DEFAULT_MAX_LINES)
            .iter()
            .map(|row| (row.step, row.section, row.slide, row.text.clone()))
            .collect();
        assert_eq!(
            shown,
            vec![
                (0, Some(0), 0, "a\nb".to_owned()),
                (0, Some(0), 1, "X\nY\nZ".to_owned()),
                (0, Some(0), 2, "e".to_owned()),
                (1, Some(1), 0, "r1\nr2".to_owned()),
                (2, Some(0), 0, "a\nb".to_owned()),
                (2, Some(0), 1, "X\nY\nZ".to_owned()),
                (2, Some(0), 2, "e".to_owned()),
            ]
        );

        assert!(edited_song(&song, 9, 0, "x", DEFAULT_MAX_LINES).is_none());
        assert!(edited_song(&song, 0, 9, "x", DEFAULT_MAX_LINES).is_none());
    }
}
