//! Image decks: which files belong in one, and the order their names sort in.
//!
//! A folder or a picked list keeps image files and counts the rest. Names sort so `img2` comes
//! before `img10`. Importing those files into the library is the window's job.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// Extensions the library stores as images, converted or not. A deck skips anything else. A
/// moving GIF turns out to be a video only when it is read, and is left out then.
pub(crate) const IMAGE_EXTENSIONS: &[&str] =
    &["png", "jpg", "jpeg", "webp", "heic", "heif", "bmp", "gif"];

/// Image files to import, in natural name order, and how many other files were left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImagePick {
    pub images: Vec<PathBuf>,
    pub skipped: usize,
}

/// `true` when `path` has an image extension the library accepts.
pub(crate) fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|candidate| ext.eq_ignore_ascii_case(candidate))
        })
}

/// A file a deck can be made of: an image, or a PDF, which gives one image per page.
pub(crate) fn is_deck_file(path: &Path) -> bool {
    is_image_file(path) || crate::pdf::is_pdf(path)
}

/// What the deck pickers offer.
pub(crate) const DECK_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "heic", "heif", "bmp", "gif", "pdf",
];

/// The folder's own name. Empty when the path has none.
pub(crate) fn deck_name_from_folder(folder: &Path) -> String {
    folder
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_owned()
}

/// The first file's name without its extension.
pub(crate) fn deck_name_from_file(path: &Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .or_else(|| path.file_name().and_then(|name| name.to_str()))
        .unwrap_or("")
        .to_owned()
}

/// Images from a file picker, in natural name order. Directories are ignored.
///
/// A file that is not an image counts as skipped.
pub(crate) fn gather_paths(paths: &[PathBuf]) -> ImagePick {
    let mut images = Vec::new();
    let mut skipped = 0;
    for path in paths {
        if !path.is_file() {
            continue;
        }
        if is_deck_file(path) {
            images.push(path.clone());
        } else {
            skipped += 1;
        }
    }
    images.sort_by(|left, right| natural_path_cmp(left, right));
    ImagePick { images, skipped }
}

/// Files directly inside `folder`. Subfolders are not walked and are not counted.
pub(crate) fn gather_folder(folder: &Path) -> std::io::Result<ImagePick> {
    let mut images = Vec::new();
    let mut skipped = 0;
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if !path.is_file() {
            continue;
        }
        if is_deck_file(&path) {
            images.push(path);
        } else {
            skipped += 1;
        }
    }
    images.sort_by(|left, right| natural_path_cmp(left, right));
    Ok(ImagePick { images, skipped })
}

/// File-name order where a run of digits compares as a number, so `img2` < `img10`.
pub(crate) fn natural_cmp(left: &str, right: &str) -> Ordering {
    let mut left = left.chars().peekable();
    let mut right = right.chars().peekable();
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                let left_digits = take_digits(&mut left);
                let right_digits = take_digits(&mut right);
                match cmp_digits(&left_digits, &right_digits) {
                    Ordering::Equal => {}
                    order => return order,
                }
            }
            (Some(_), Some(_)) => {
                let left_text = take_text(&mut left);
                let right_text = take_text(&mut right);
                match left_text.to_lowercase().cmp(&right_text.to_lowercase()) {
                    Ordering::Equal => {}
                    order => return order,
                }
            }
        }
    }
}

fn natural_path_cmp(left: &Path, right: &Path) -> Ordering {
    let left_name = left
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let right_name = right
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    natural_cmp(left_name, right_name).then_with(|| left_name.cmp(right_name))
}

fn take_digits(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut out = String::new();
    while let Some(ch) = chars.peek().copied() {
        if !ch.is_ascii_digit() {
            break;
        }
        out.push(ch);
        chars.next();
    }
    out
}

fn take_text(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut out = String::new();
    while let Some(ch) = chars.peek().copied() {
        if ch.is_ascii_digit() {
            break;
        }
        out.push(ch);
        chars.next();
    }
    out
}

/// Numeric compare that ignores leading zeros and does not overflow.
fn cmp_digits(left: &str, right: &str) -> Ordering {
    let left = trim_zeros(left);
    let right = trim_zeros(right);
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

fn trim_zeros(digits: &str) -> &str {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() { "0" } else { trimmed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_sort_puts_img2_before_img10() {
        assert_eq!(natural_cmp("img2.png", "img10.png"), Ordering::Less);
        assert_eq!(natural_cmp("img10.png", "img2.png"), Ordering::Greater);
        assert_eq!(natural_cmp("img2", "img2"), Ordering::Equal);
        assert_eq!(natural_cmp("IMG2.png", "img10.png"), Ordering::Less);
        assert_eq!(natural_cmp("a2", "a10"), Ordering::Less);
        assert_eq!(natural_cmp("img02.png", "img2.png"), Ordering::Equal);

        let mut names = ["img10.png", "img2.png", "img1.png", "notes.txt"];
        names.sort_by(|left, right| natural_cmp(left, right));
        assert_eq!(names, ["img1.png", "img2.png", "img10.png", "notes.txt"]);
    }

    #[test]
    fn a_folder_keeps_images_in_natural_order_and_counts_the_rest() {
        let root = std::env::temp_dir().join(format!("patmos-deck-sort-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for name in ["img10.png", "img2.jpg", "notes.txt", "img1.webp"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        std::fs::create_dir_all(root.join("nested")).unwrap();
        std::fs::write(root.join("nested").join("img3.png"), b"x").unwrap();

        let pick = gather_folder(&root).unwrap();
        let names: Vec<_> = pick
            .images
            .iter()
            .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["img1.webp", "img2.jpg", "img10.png"]);
        assert_eq!(pick.skipped, 1);
        assert_eq!(
            deck_name_from_folder(&root),
            root.file_name().unwrap().to_str().unwrap()
        );
        assert_eq!(deck_name_from_file(&pick.images[0]), "img1");

        let mixed = gather_paths(&[
            root.join("notes.txt"),
            root.join("img10.png"),
            root.join("img2.jpg"),
            root.join("nested"),
        ]);
        assert_eq!(mixed.skipped, 1);
        assert_eq!(mixed.images.len(), 2);
        assert!(mixed.images[0].ends_with("img2.jpg"));
        assert!(mixed.images[1].ends_with("img10.png"));

        let _ = std::fs::remove_dir_all(&root);
    }
}
