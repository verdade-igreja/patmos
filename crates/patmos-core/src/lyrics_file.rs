//! A text file someone else's program wrote, read as a song: [`decode`] its bytes, then
//! [`read_song`] the text.
//!
//! A file in Patmos's own format is still [`crate::parse`]d. Anything else is lyrics, read like a
//! paste in "Nova música" ([`Song::from_new_paste`]). Such a file is usually named after the
//! song, so no line of it is taken for the title unless it reads as one.

use crate::song_file::{SongFileError, SongFileErrorKind, has_header};
use crate::{Song, parse};

/// A first line longer than this is lyrics, not a title.
const TITLE_CHARS: usize = 40;

/// What 0x80 to 0x9F are in Windows-1252. The five bytes it leaves out are U+FFFD.
const WINDOWS_1252: [char; 32] = [
    '€', '\u{FFFD}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{FFFD}', 'Ž',
    '\u{FFFD}', '\u{FFFD}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{FFFD}',
    'ž', 'Ÿ',
];

/// The text of a file: UTF-8, UTF-16 when it starts with that mark (Notepad's "Unicode"), else
/// Windows-1252, which never fails.
pub fn decode(bytes: &[u8]) -> String {
    let wide = |pair: fn([u8; 2]) -> u16| {
        let (pairs, _) = bytes[2..].as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().copied().map(pair).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, ..] => return wide(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => return wide(u16::from_be_bytes),
        _ => {}
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes
            .iter()
            .map(|byte| match byte {
                0x80..=0x9F => WINDOWS_1252[usize::from(byte - 0x80)],
                _ => char::from(*byte),
            })
            .collect(),
    }
}

/// The song in a file named `name` (without its extension). `verse` names a stanza with no name,
/// as in [`Song::from_new_paste`].
///
/// The first line is the title when it is the file's name, or a short line on its own that no
/// later line repeats. Otherwise the title is `name` and every line stays in the lyrics.
pub fn read_song(name: &str, text: &str, verse: &str) -> Result<Song, SongFileError> {
    if has_header(text) {
        return parse(text);
    }
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let invalid = |kind| SongFileError { line: 1, kind };
    let Some(first) = text.lines().position(|line| !line.trim().is_empty()) else {
        return Err(invalid(SongFileErrorKind::Empty));
    };
    let named = titled_by_first_line(name, &text, first);
    let song = if named {
        Song::from_new_paste(&text, verse)
    } else {
        Song::from_new_paste(&format!("{name}\n\n{text}"), verse)
    };
    song.validate()
        .map_err(|err| invalid(SongFileErrorKind::Invalid(err)))?;
    Ok(song)
}

fn titled_by_first_line(name: &str, text: &str, first: usize) -> bool {
    let same = |a: &str, b: &str| plain(a) == plain(b);
    let mut lines = text.lines().skip(first);
    let title = lines.next().unwrap_or_default().trim();
    let rest: Vec<&str> = lines.map(str::trim).collect();
    if rest.iter().all(|line| line.is_empty()) {
        return false;
    }
    same(title, name)
        || (rest.first().is_some_and(|line| line.is_empty())
            && title.chars().count() <= TITLE_CHARS
            && !title.ends_with(':')
            && !title.starts_with('[')
            && !rest.iter().any(|line| same(line, title)))
}

/// Letters and digits only, in lowercase: "01 - Graça" and "graça" still differ, "Graça!" and
/// "graça" do not.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str, text: &str) -> Song {
        read_song(name, text, "Verso").expect("a song")
    }

    fn lines(song: &Song) -> Vec<&str> {
        song.sections
            .iter()
            .flat_map(|section| section.lines.iter().map(String::as_str))
            .collect()
    }

    #[test]
    fn a_short_line_on_its_own_is_the_title() {
        let song = read("arquivo 12", "Rio de Paz\n\nCorre o rio\nSem parar\n");
        assert_eq!(song.title, "Rio de Paz");
        assert_eq!(lines(&song), ["Corre o rio", "Sem parar"]);
        // The file's name is the title even with no blank line after it.
        let song = read("Rio de Paz", "RIO DE PAZ!\nCorre o rio\n");
        assert_eq!(song.title, "RIO DE PAZ!");
        assert_eq!(lines(&song), ["Corre o rio"]);
    }

    #[test]
    fn the_file_name_is_the_title_when_the_first_line_is_lyrics() {
        for text in [
            // It runs on.
            "Corre o rio\nSem parar\n\nOutra vez",
            // It comes back later.
            "Corre o rio\n\nSem parar\n\nCorre o rio\nPara o mar",
            // Too long for a title.
            "Corre o rio que nasce lá no alto da montanha azul\n\nSem parar",
            // Nothing else in the file.
            "Corre o rio",
            // A stanza's name.
            "Refrão:\n\nCorre o rio",
        ] {
            let song = read("Rio de Paz", text);
            assert_eq!(song.title, "Rio de Paz", "{text:?}");
            assert!(lines(&song).contains(&"Corre o rio") || text.contains("montanha"));
        }
    }

    #[test]
    fn patmos_own_files_are_read_as_before_and_say_what_is_wrong() {
        let song = read("x", "title: Rio\nartist: Ana\n---\n## A Verso\nCorre\n");
        assert_eq!((song.title.as_str(), song.artist.as_str()), ("Rio", "Ana"));
        let error = read_song("x", "title: Rio\nsem dois pontos\n---\n", "Verso").unwrap_err();
        assert_eq!((error.line, error.kind), (2, SongFileErrorKind::BadHeader));
        // A line of dashes between stanzas does not make a header.
        assert_eq!(read("Rio", "Corre\nSem parar\n---\nOutra").title, "Rio");
    }

    #[test]
    fn a_file_with_no_text_is_not_a_song() {
        for text in ["", "\u{FEFF}", " \r\n\t\r\n"] {
            let error = read_song("x", text, "Verso").unwrap_err();
            assert_eq!(error.kind, SongFileErrorKind::Empty);
        }
    }

    #[test]
    fn old_windows_files_keep_their_accents() {
        assert_eq!(decode("Graça – é".as_bytes()), "Graça – é");
        assert_eq!(
            decode(b"Gra\xE7a \x96 cora\xE7\xE3o \x93a\x94"),
            "Graça – coração “a”"
        );
        assert_eq!(decode(&[0xFF, 0xFE, b'G', 0, 0xE7, 0]), "Gç");
        assert_eq!(decode(&[0xFE, 0xFF, 0, b'G', 0, 0xE7]), "Gç");
    }
}
