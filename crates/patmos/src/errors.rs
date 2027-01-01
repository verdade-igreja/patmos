//! What the operator reads when something fails: what happened and what to do. The technical text
//! goes to the log only.

use std::io::ErrorKind;

use patmos_library::LibraryError;

use crate::i18n::Tr;

/// The sentence for `err`. Logs what the library said.
pub(crate) fn library_error(tr: &Tr, err: &LibraryError) -> String {
    log::warn!("library: {err}");
    let id = match err {
        // A failed statement rolls its transaction back, so nothing is lost.
        LibraryError::Sqlite(_) => "error-generic",
        LibraryError::Io(err) => match err.kind() {
            ErrorKind::StorageFull => "error-disk-full",
            ErrorKind::PermissionDenied => "error-permission",
            ErrorKind::NotFound => "error-file-gone",
            _ => "error-file",
        },
        LibraryError::SongFile(_) => "error-song-file",
        LibraryError::Invalid(err) => return crate::app::song_problem_text(tr, err),
        LibraryError::NotFound => "error-not-found",
        LibraryError::Locked => "error-already-open",
        LibraryError::BadDate(_) => "error-bad-date",
        LibraryError::UnsupportedMedia => "error-unsupported-media",
        LibraryError::Protected => "error-built-in",
        LibraryError::Duplicate(name) => {
            return tr.t_args("error-duplicate", &[("name", name.clone())]);
        }
        LibraryError::InvalidTemplate(_) => "error-template",
        LibraryError::InvalidTiming(_) => "error-timing",
        LibraryError::Migration(_) => "error-migration",
        LibraryError::Newer => "startup-newer",
        LibraryError::NotSong => "error-not-song",
        LibraryError::WrongMediaKind => "error-wrong-media",
        LibraryError::EmptyDeck => "error-empty-deck",
        LibraryError::EmptyName => "error-empty-name",
        LibraryError::LastVersion => "error-last-version",
        LibraryError::EventLocked => "run-locked-notice",
        LibraryError::EmptyLabel => "error-empty-label",
        LibraryError::BadTime(_) => "error-bad-time",
        LibraryError::InvalidEncaixe => "error-encaixe",
    };
    tr.t(id)
}

#[cfg(test)]
mod tests {
    use patmos_core::{SongError, SongFileError, SongFileErrorKind, TemplateError, TimingError};

    use super::*;

    fn io(kind: ErrorKind) -> LibraryError {
        LibraryError::Io(std::io::Error::new(kind, "SECRET internal"))
    }

    fn every_variant() -> Vec<LibraryError> {
        let secret = "SECRET internal".to_owned();
        vec![
            LibraryError::Sqlite(rusqlite::Error::InvalidQuery),
            io(ErrorKind::StorageFull),
            io(ErrorKind::PermissionDenied),
            io(ErrorKind::NotFound),
            io(ErrorKind::Other),
            LibraryError::SongFile(SongFileError {
                line: 1,
                kind: SongFileErrorKind::MissingTitle,
            }),
            LibraryError::Invalid(SongError::EmptyTitle),
            LibraryError::NotFound,
            LibraryError::Locked,
            LibraryError::BadDate(secret.clone()),
            LibraryError::UnsupportedMedia,
            LibraryError::Protected,
            LibraryError::Duplicate("Culto".to_owned()),
            LibraryError::InvalidTemplate(TemplateError::Name),
            LibraryError::InvalidTiming(TimingError { line: 1 }),
            LibraryError::Migration(secret.clone()),
            LibraryError::NotSong,
            LibraryError::WrongMediaKind,
            LibraryError::EmptyDeck,
            LibraryError::EmptyName,
            LibraryError::LastVersion,
            LibraryError::EventLocked,
            LibraryError::EmptyLabel,
            LibraryError::BadTime(secret),
            LibraryError::InvalidEncaixe,
        ]
    }

    #[test]
    fn every_library_error_has_its_own_plain_text_in_both_languages() {
        for lang in ["pt-BR", "en"] {
            let tr = Tr::new(lang);
            let mut seen = std::collections::HashSet::new();
            for err in every_variant() {
                let text = library_error(&tr, &err);
                assert!(!text.is_empty() && !text.starts_with("error-"), "{text}");
                // "run order is locked" is also plain English.
                if !matches!(err, LibraryError::EventLocked) {
                    assert!(!text.contains(&err.to_string()), "{lang}: {text}");
                }
                assert!(!text.contains("SECRET"), "{lang}: {text}");
                assert!(seen.insert(text.clone()), "{lang}: repeated {text}");
            }
        }
    }
}
