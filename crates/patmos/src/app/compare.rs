//! "Comparar": the lyrics in Patmos beside the ones Emet sent, after both sides changed. What
//! its view is given and what its intents do; the drawing is `view/compare.rs`.
//!
//! "Usar a do Emet" swaps the two texts: Emet's becomes the song's main one and the one that
//! was there stays as the version "Patmos". "Usar a do Patmos" changes nothing.

use patmos_core::to_text;
use patmos_library::{Library, LibraryError, SongId, VersionId};

use super::view;
use super::{PatmosApp, library_notice, lock_library};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct Compare {
    song: SongId,
    emet: VersionId,
}

pub(in crate::app) struct CompareData {
    title: String,
    rows: Vec<view::CompareRow>,
}

impl CompareData {
    pub(in crate::app) fn state(&self) -> view::CompareState<'_> {
        view::CompareState {
            song: &self.title,
            rows: &self.rows,
        }
    }
}

/// The version Emet's text of `song` came into: the last of them that is not the main one.
pub(in crate::app) fn emet_version_of(library: &Library, song: SongId) -> Option<VersionId> {
    library
        .versions(song)
        .ok()?
        .iter()
        .skip(1)
        .rfind(|version| crate::emet::emet_version_name(&version.name))
        .map(|version| version.id)
}

/// The two texts line by line: lines both have are side by side and unmarked; between them,
/// what only one side has is marked and set across from the other side's.
pub(in crate::app) fn diff(left: &str, right: &str) -> Vec<view::CompareRow> {
    let left: Vec<&str> = left.trim_end().lines().map(str::trim_end).collect();
    let right: Vec<&str> = right.trim_end().lines().map(str::trim_end).collect();
    // common[i][j]: the longest common run of lines from left[i..] and right[j..].
    let mut common = vec![vec![0_u32; right.len() + 1]; left.len() + 1];
    for i in (0..left.len()).rev() {
        for j in (0..right.len()).rev() {
            common[i][j] = if left[i] == right[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let mut rows = Vec::new();
    let (mut only_left, mut only_right) = (Vec::new(), Vec::new());
    let flush = |rows: &mut Vec<view::CompareRow>, a: &mut Vec<&str>, b: &mut Vec<&str>| {
        for at in 0..a.len().max(b.len()) {
            rows.push(view::CompareRow {
                left: a.get(at).map(|line| (*line).to_owned()),
                right: b.get(at).map(|line| (*line).to_owned()),
                changed: true,
            });
        }
        a.clear();
        b.clear();
    };
    let (mut i, mut j) = (0, 0);
    while i < left.len() || j < right.len() {
        if i < left.len() && j < right.len() && left[i] == right[j] {
            flush(&mut rows, &mut only_left, &mut only_right);
            rows.push(view::CompareRow {
                left: Some(left[i].to_owned()),
                right: Some(right[j].to_owned()),
                changed: false,
            });
            i += 1;
            j += 1;
        } else if j >= right.len() || (i < left.len() && common[i + 1][j] >= common[i][j + 1]) {
            only_left.push(left[i]);
            i += 1;
        } else {
            only_right.push(right[j]);
            j += 1;
        }
    }
    flush(&mut rows, &mut only_left, &mut only_right);
    rows
}

/// Puts Emet's text in the song's main version; the text that was there takes the other
/// version, renamed "Patmos".
fn use_emet(library: &mut Library, at: Compare) -> Result<(), LibraryError> {
    let versions = library.versions(at.song)?;
    let main = versions.first().ok_or(LibraryError::NotFound)?.id;
    let patmos = library.get_version_song(main)?;
    let emet = library.get_version_song(at.emet)?;
    let mut new_main = patmos.clone();
    new_main.sections = emet.sections;
    new_main.arrangement = emet.arrangement;
    library.update_version(main, &new_main, false)?;
    library.update_version(at.emet, &patmos, false)?;
    let name = (1..)
        .map(|n| match n {
            1 => "Patmos".to_owned(),
            n => format!("Patmos {n}"),
        })
        .find(|name| versions.iter().all(|version| &version.name != name))
        .unwrap_or_default();
    library.rename_version(at.emet, &name)
}

impl PatmosApp {
    /// "Comparar" for `song`. Nothing when Emet sent no other text for it.
    pub(in crate::app) fn open_compare(&mut self, song: SongId) {
        let emet = emet_version_of(&lock_library(&self.library), song);
        let Some(emet) = emet else {
            return;
        };
        self.open_page(view::Page::Compare);
        if self.page == Some(view::Page::Compare) {
            self.compare = Some(Compare { song, emet });
        }
    }

    pub(in crate::app) fn compare_data(&self) -> Option<CompareData> {
        if self.page != Some(view::Page::Compare) {
            return None;
        }
        let at = self.compare?;
        let library = lock_library(&self.library);
        let patmos = library.get_song(at.song).ok()?;
        let emet = library.get_version_song(at.emet).ok()?;
        Some(CompareData {
            title: patmos.title.clone(),
            rows: diff(&to_text(&patmos), &to_text(&emet)),
        })
    }

    pub(in crate::app) fn apply_compare_intents(&mut self, intents: Vec<view::CompareIntent>) {
        for intent in intents {
            let Some(at) = self.compare else {
                return;
            };
            if intent == view::CompareIntent::UseEmet {
                let done = use_emet(&mut lock_library(&self.library), at);
                if let Err(err) = done {
                    self.notice.problem(library_notice(&self.tr, &err));
                    return;
                }
                if let Err(err) = self.reload_lists() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.notice.info(self.tr.t("compare-used-emet"));
            }
            self.compare = None;
            self.close_page();
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::Song;

    use super::super::tests::app_on;
    use super::*;

    fn marked(left: &str, right: &str) -> Vec<(Option<String>, Option<String>)> {
        diff(left, right)
            .into_iter()
            .filter(|row| row.changed)
            .map(|row| (row.left, row.right))
            .collect()
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn a_word_a_section_and_an_order_are_marked_and_equal_texts_are_not() {
        assert_eq!(
            marked("um\ndois\ntrês", "um\nduas\ntrês"),
            [(some("dois"), some("duas"))]
        );
        assert_eq!(
            marked("um", "um\n\n[Ponte]\nluz"),
            [
                (None, some("")),
                (None, some("[Ponte]")),
                (None, some("luz"))
            ]
        );
        let moved = marked("[A]\na\n\n[B]\nb", "[B]\nb\n\n[A]\na");
        assert!(!moved.is_empty());
        assert!(marked("um\ndois", "um\ndois\n").is_empty());
    }

    #[test]
    fn using_emet_swaps_the_texts_and_using_patmos_changes_nothing() {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        let (song, emet) = {
            let mut library = lock_library(&app.library);
            let song = library
                .add_song(&Song::from_pasted("Casa", "a porta abre"))
                .expect("song");
            let emet = library
                .create_version(song, "Emet", &Song::from_pasted("Casa", "a porta fecha"))
                .expect("version");
            (song, emet)
        };
        let text = |app: &PatmosApp, version| {
            to_text(
                &lock_library(&app.library)
                    .get_version_song(version)
                    .unwrap(),
            )
        };
        let main = lock_library(&app.library).versions(song).unwrap()[0].id;
        app.open_compare(song);
        let data = app.compare_data().expect("open");
        assert_eq!(data.rows.iter().filter(|row| row.changed).count(), 1);
        app.apply_compare_intents(vec![view::CompareIntent::UsePatmos]);
        assert_eq!(app.page, None);
        assert!(text(&app, main).contains("abre"));

        app.open_compare(song);
        app.apply_compare_intents(vec![view::CompareIntent::UseEmet]);
        assert_eq!(app.page, None);
        assert!(text(&app, main).contains("fecha"));
        assert!(text(&app, emet).contains("abre"));
        let versions = lock_library(&app.library).versions(song).unwrap();
        assert_eq!(versions[1].name, "Patmos");
        assert_eq!(emet_version_of(&lock_library(&app.library), song), None);
    }
}
