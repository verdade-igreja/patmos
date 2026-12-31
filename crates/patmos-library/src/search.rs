//! Finding a song by its title, its artist or a line of its lyrics.
//!
//! [`SongIndex`] folds every title, artist and lyric once. A search then only looks for the
//! folded words, so it stays inside a frame with thousands of songs.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::{Arc, Mutex};

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::{Library, LibraryError, SongId, SongSummary, normalise};

/// A query shorter than this (folded) is not looked for in the lyrics: it would match them all.
const LYRICS_MIN_CHARS: usize = 3;
/// Songs whose lyrics are read under one hold of the library lock.
const READ_CHUNK: usize = 250;

/// Case, accents, punctuation, apostrophes and spacing folded: words with one space between.
pub fn fold_search(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    push_folded(&mut out, text);
    out
}

/// Appends the folded words of `text` to `out`, each after a space unless `out` is empty.
fn push_folded(out: &mut String, text: &str) {
    let mut gap = !out.is_empty() && !out.ends_with(' ');
    for c in text.chars().flat_map(char::to_lowercase).nfd() {
        if is_combining_mark(c) || matches!(c, '\'' | '’' | '‘' | '`' | '´') {
            continue;
        }
        if c.is_alphanumeric() {
            if gap {
                out.push(' ');
                gap = false;
            }
            out.push(c);
        } else {
            gap = !out.is_empty() && !out.ends_with(' ');
        }
    }
}

/// The sung lines of a song, of every version, with their folded form.
#[derive(Debug, Default)]
struct Lyrics {
    /// Tells a changed text from the one already folded.
    stamp: u64,
    lines: Vec<Box<str>>,
    /// A space, then every folded line with one space after it, so a phrase may cross lines and
    /// `" word"` finds the start of a word.
    folded: String,
    /// Where each of `lines` starts in `folded`.
    starts: Vec<usize>,
}

impl Lyrics {
    /// From stored song files. Repeated texts (a version that changed only its rule) count once.
    fn read(files: &[String], stamp: u64) -> Lyrics {
        let mut lyrics = Lyrics {
            stamp,
            folded: String::from(" "),
            ..Lyrics::default()
        };
        for (index, file) in files.iter().enumerate() {
            if files[..index].contains(file) {
                continue;
            }
            let body = file.split_once("\n---\n").map_or("", |(_, body)| body);
            for line in body.lines().map(str::trim) {
                if line.is_empty() || line.starts_with("##") || line.starts_with("//") {
                    continue;
                }
                let start = lyrics.folded.len();
                push_folded(&mut lyrics.folded, line);
                if lyrics.folded.len() > start {
                    lyrics.folded.push(' ');
                    lyrics.lines.push(line.into());
                    lyrics.starts.push(start);
                }
            }
        }
        lyrics
    }

    fn line_at(&self, offset: usize) -> usize {
        self.starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
    }
}

#[derive(Debug)]
struct Entry {
    summary: SongSummary,
    title: String,
    /// The title and the artist, for words that name both.
    names: String,
    artist: String,
    lyrics: Arc<Lyrics>,
}

/// Which part of the song answered, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    TitleStarts,
    Title,
    Artist,
    Phrase,
    Words,
}

/// One song found by [`SongIndex::search`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongHit {
    /// Its place in the index, for [`SongIndex::song`] and [`SongIndex::line`].
    pub at: usize,
    /// Only the lyrics answered: [`SongIndex::line`] says which line.
    pub by_lyrics: bool,
}

/// The line of a song that answered a search, with the words to stress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundLine {
    pub text: String,
    /// Byte ranges of `text`, in order.
    pub marks: Vec<Range<usize>>,
}

/// Every song, folded for searching, ordered by title, artist and id.
#[derive(Debug, Default)]
pub struct SongIndex {
    entries: Vec<Entry>,
}

impl SongIndex {
    /// An index of `summaries`. Lyrics already folded in `previous` are kept, so titles are
    /// searchable at once and the lyrics follow with [`Self::read_lyrics`].
    pub fn new(summaries: &[SongSummary], previous: Option<&SongIndex>) -> SongIndex {
        let known: HashMap<SongId, &Entry> = previous
            .iter()
            .flat_map(|index| &index.entries)
            .map(|entry| (entry.summary.id, entry))
            .collect();
        let none = Arc::new(Lyrics::default());
        let mut entries: Vec<(String, String, Entry)> = summaries
            .iter()
            .map(|summary| {
                let title = fold_search(&summary.title);
                let artist = fold_search(&summary.artist);
                let entry = Entry {
                    names: format!("{title} {artist}"),
                    title,
                    artist,
                    lyrics: known
                        .get(&summary.id)
                        .map_or_else(|| Arc::clone(&none), |entry| Arc::clone(&entry.lyrics)),
                    summary: summary.clone(),
                };
                (normalise(&summary.title), normalise(&summary.artist), entry)
            })
            .collect();
        entries.sort_by(|a, b| (&a.0, &a.1, a.2.summary.id).cmp(&(&b.0, &b.1, b.2.summary.id)));
        SongIndex {
            entries: entries.into_iter().map(|(_, _, entry)| entry).collect(),
        }
    }

    /// This index with the lyrics as the library has them now. The lock is held for one batch of
    /// songs at a time, and only a text that changed is folded again.
    pub fn read_lyrics(&self, library: &Mutex<Library>) -> Result<SongIndex, LibraryError> {
        let mut lyrics: HashMap<SongId, Arc<Lyrics>> = HashMap::with_capacity(self.entries.len());
        for chunk in self.entries.chunks(READ_CHUNK) {
            let ids: Vec<SongId> = chunk.iter().map(|entry| entry.summary.id).collect();
            let mut files = {
                let library = library
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                library.song_files(&ids)?
            };
            for entry in chunk {
                let texts = files.remove(&entry.summary.id).unwrap_or_default();
                let mut hasher = DefaultHasher::new();
                texts.hash(&mut hasher);
                // Zero is the stamp of a song whose lyrics were never read.
                let stamp = hasher.finish().max(1);
                let read = if entry.lyrics.stamp == stamp {
                    Arc::clone(&entry.lyrics)
                } else {
                    Arc::new(Lyrics::read(&texts, stamp))
                };
                lyrics.insert(entry.summary.id, read);
            }
        }
        let entries = self
            .entries
            .iter()
            .map(|entry| Entry {
                summary: entry.summary.clone(),
                title: entry.title.clone(),
                names: entry.names.clone(),
                artist: entry.artist.clone(),
                lyrics: lyrics
                    .remove(&entry.summary.id)
                    .unwrap_or_else(|| Arc::clone(&entry.lyrics)),
            })
            .collect();
        Ok(SongIndex { entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The song at a hit's place.
    pub fn song(&self, at: usize) -> Option<&SongSummary> {
        self.entries.get(at).map(|entry| &entry.summary)
    }

    /// The songs that answer `query`: a title that starts with it, a title that has it, the
    /// artist, then the lyrics. The words may come in any order; in the lyrics each must start a
    /// word. An empty query is every song. Songs of one rank keep the order of the index.
    pub fn search(&self, query: &str) -> Vec<SongHit> {
        let query = Query::new(query);
        if query.words.is_empty() {
            return (0..self.entries.len())
                .map(|at| SongHit {
                    at,
                    by_lyrics: false,
                })
                .collect();
        }
        let mut found: Vec<(Rank, usize)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| Some((query.rank(entry)?, at)))
            .collect();
        found.sort_unstable();
        found
            .into_iter()
            .map(|(rank, at)| SongHit {
                at,
                by_lyrics: rank >= Rank::Phrase,
            })
            .collect()
    }

    /// The first `n` sung lines of the song at `at`: what its first slide says.
    pub fn first_lines(&self, at: usize, n: usize) -> impl Iterator<Item = &str> {
        let lines = self.entries.get(at).map(|entry| &entry.lyrics.lines);
        lines.into_iter().flatten().take(n).map(AsRef::as_ref)
    }

    /// The line of the song at `at` that answers `query`: where the phrase starts, else the line
    /// with the most of its words.
    pub fn line(&self, at: usize, query: &str) -> Option<FoundLine> {
        let lyrics = &self.entries.get(at)?.lyrics;
        let query = Query::new(query);
        if query.words.is_empty() {
            return None;
        }
        let line = match lyrics.folded.find(&query.spaced) {
            // One past the space the phrase starts with.
            Some(offset) => lyrics.line_at(offset + 1),
            None => {
                let score = |text: &str| {
                    let folded = format!(" {}", fold_search(text));
                    query
                        .spaced_words
                        .iter()
                        .filter(|word| folded.contains(word.as_str()))
                        .count()
                };
                let mut best = (0, None);
                for (index, text) in lyrics.lines.iter().enumerate() {
                    let score = score(text);
                    if score > best.0 {
                        best = (score, Some(index));
                    }
                }
                best.1?
            }
        };
        let text = lyrics.lines.get(line)?.to_string();
        let marks = words_of(&text)
            .filter(|range| {
                let word = fold_search(&text[range.clone()]);
                query.words.iter().any(|asked| word.starts_with(asked))
            })
            .collect();
        Some(FoundLine { text, marks })
    }
}

/// Where `query` is in `text`, as byte ranges in order. Case and accents are ignored, and a word
/// may be found by a part of it, as in the find of any program.
pub fn find_in(text: &str, query: &str) -> Vec<Range<usize>> {
    let query = crate::normalise(query);
    if query.is_empty() {
        return Vec::new();
    }
    // Each folded byte, and the character of `text` it came from.
    let mut folded = String::with_capacity(text.len());
    let mut from: Vec<Range<usize>> = Vec::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        let whole = at..at + c.len_utf8();
        let before = folded.len();
        if c == ' ' || c == '\t' {
            folded.push(' ');
        } else if c.is_whitespace() {
            // A line ends here: nothing is found across it.
            folded.push('\n');
        } else {
            folded.push_str(&crate::normalise(c.encode_utf8(&mut [0; 4])));
        }
        from.extend(std::iter::repeat_n(whole.clone(), folded.len() - before));
        if folded.len() == before
            && let Some(last) = from.last_mut()
        {
            // A combining accent belongs to the letter before it.
            last.end = whole.end;
        }
    }
    folded
        .match_indices(&query)
        .map(|(at, found)| from[at].start..from[at + found.len() - 1].end)
        .collect()
}

/// The byte ranges of the words of `text`; an apostrophe inside a word belongs to it.
fn words_of(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut chars = text.char_indices().peekable();
    std::iter::from_fn(move || {
        let part = |c: char| {
            c.is_alphanumeric() || is_combining_mark(c) || matches!(c, '\'' | '’' | '‘' | '`' | '´')
        };
        while chars.next_if(|(_, c)| !part(*c)).is_some() {}
        let (start, first) = chars.next()?;
        let mut end = start + first.len_utf8();
        while let Some((at, c)) = chars.next_if(|(_, c)| part(*c)) {
            end = at + c.len_utf8();
        }
        Some(start..end)
    })
}

struct Query {
    phrase: String,
    words: Vec<String>,
    /// `phrase` and each word with a space before: the start of a word in folded lyrics.
    spaced: String,
    spaced_words: Vec<String>,
    lyrics: bool,
}

impl Query {
    fn new(text: &str) -> Query {
        let phrase = fold_search(text);
        let words: Vec<String> = phrase
            .split(' ')
            .filter(|w| !w.is_empty())
            .map(Into::into)
            .collect();
        Query {
            spaced: format!(" {phrase}"),
            spaced_words: words.iter().map(|word| format!(" {word}")).collect(),
            lyrics: phrase.chars().count() >= LYRICS_MIN_CHARS,
            words,
            phrase,
        }
    }

    fn rank(&self, entry: &Entry) -> Option<Rank> {
        let all = |text: &str| self.words.iter().all(|word| text.contains(word.as_str()));
        if entry.title.starts_with(&self.phrase) {
            return Some(Rank::TitleStarts);
        }
        if all(&entry.title) {
            return Some(Rank::Title);
        }
        if entry.artist.contains(&self.phrase) || all(&entry.names) {
            return Some(Rank::Artist);
        }
        if !self.lyrics {
            return None;
        }
        let lyrics = &entry.lyrics.folded;
        if lyrics.contains(&self.spaced) {
            return Some(Rank::Phrase);
        }
        (self.words.len() > 1
            && self
                .spaced_words
                .iter()
                .all(|word| lyrics.contains(word.as_str())))
        .then_some(Rank::Words)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use patmos_core::Song;

    use super::*;

    fn library(songs: &[(&str, &str, &str)]) -> Mutex<Library> {
        let mut library = Library::open_in_memory().expect("library");
        for (title, artist, text) in songs {
            library
                .add_song(&pasted(title, artist, text))
                .expect("song");
        }
        Mutex::new(library)
    }

    fn pasted(title: &str, artist: &str, text: &str) -> Song {
        let mut song = Song::from_pasted(title, text);
        song.artist = (*artist).to_owned();
        song
    }

    fn index(library: &Mutex<Library>) -> SongIndex {
        let summaries = library.lock().unwrap().summaries().expect("summaries");
        SongIndex::new(&summaries, None)
            .read_lyrics(library)
            .expect("lyrics")
    }

    fn titles(index: &SongIndex, query: &str) -> Vec<String> {
        index
            .search(query)
            .into_iter()
            .map(|hit| index.song(hit.at).unwrap().title.clone())
            .collect()
    }

    #[test]
    fn find_in_gives_the_places_in_the_text_as_it_is_written() {
        let text = "Quão grande é o meu Deus\nQUAO e\u{301} grande";
        let found = |query: &str| -> Vec<&str> {
            find_in(text, query)
                .into_iter()
                .map(|range| &text[range])
                .collect()
        };
        assert_eq!(found("quao"), ["Quão", "QUAO"]);
        assert_eq!(found("É"), ["e", "é", "e", "e", "e\u{301}", "e"]);
        assert_eq!(found("ande é"), ["ande é"]);
        assert!(found("deus quao").is_empty(), "not across a line");
        assert!(found("  ").is_empty());
        assert!(found("zzz").is_empty());
    }

    #[test]
    fn folding_ignores_case_accents_punctuation_and_apostrophes() {
        assert_eq!(fold_search("  Graça,  Maior! "), "graca maior");
        assert_eq!(fold_search("Copo d'água"), "copo dagua");
        assert_eq!(fold_search("Copo d’Água"), "copo dagua");
        assert_eq!(fold_search("...—"), "");
    }

    #[test]
    fn titles_come_first_then_artists_then_lyrics() {
        let library = library(&[
            ("Outra", "Zé", "canto a graça todo dia"),
            ("Tua graça", "Zé", "um"),
            ("Noite", "Banda Graça", "dois"),
            ("Graça maior", "Zé", "tres"),
            ("Sol", "Zé", "quatro"),
        ]);
        let index = index(&library);
        assert_eq!(
            titles(&index, "GRACA"),
            ["Graça maior", "Tua graça", "Noite", "Outra"]
        );
        let by_lyrics: Vec<bool> = index.search("graca").iter().map(|h| h.by_lyrics).collect();
        assert_eq!(by_lyrics, [false, false, false, true]);
    }

    #[test]
    fn a_phrase_across_two_lines_and_words_in_any_order_are_found() {
        let library = library(&[(
            "Hino",
            "",
            "Santo é o Senhor,\ndigno de louvor\n\noutra linha",
        )]);
        let index = index(&library);
        assert_eq!(titles(&index, "senhor digno de"), ["Hino"]);
        assert_eq!(
            index.line(0, "senhor digno de"),
            Some(FoundLine {
                text: "Santo é o Senhor,".to_owned(),
                marks: std::iter::once(11..17).collect(),
            })
        );
        assert_eq!(titles(&index, "louvor digno"), ["Hino"]);
        let line = index.line(0, "louvor digno").expect("a line");
        assert_eq!(line.text, "digno de louvor");
        assert_eq!(line.marks, vec![0..5, 9..15]);
        assert!(
            titles(&index, "ouvor").is_empty(),
            "a word matches from its start"
        );
        assert!(titles(&index, "louvor ausente").is_empty());
    }

    #[test]
    fn every_version_is_searched_and_its_markers_are_not() {
        let library = library(&[("Hino", "", "primeira letra")]);
        {
            let mut library = library.lock().unwrap();
            let id = library.summaries().unwrap()[0].id;
            library
                .create_version(id, "Outra", &pasted("Hino", "", "estrofe alternativa"))
                .expect("version");
        }
        let index = index(&library);
        assert_eq!(titles(&index, "alternativa"), ["Hino"]);
        assert_eq!(titles(&index, "primeira"), ["Hino"]);
        assert!(
            titles(&index, "arrangement").is_empty(),
            "the header is not sung"
        );
    }

    #[test]
    fn a_short_query_does_not_reach_the_lyrics() {
        let library = library(&[("Hino", "", "ao rei")]);
        assert!(titles(&index(&library), "ao").is_empty());
        assert_eq!(titles(&index(&library), "ao r"), ["Hino"]);
    }

    #[test]
    fn changed_lyrics_are_read_again_and_the_others_are_kept() {
        let library = library(&[("Um", "", "antiga"), ("Dois", "", "fica")]);
        let first = index(&library);
        let (id, summaries) = {
            let mut library = library.lock().unwrap();
            let before = library.songs_revision();
            let summaries = library.summaries().unwrap();
            let id = summaries.iter().find(|s| s.title == "Um").unwrap().id;
            library
                .update_song(id, &pasted("Um", "", "corrigida"), true)
                .expect("update");
            assert_ne!(library.songs_revision(), before);
            (id, summaries)
        };
        // Titles are searchable at once, with the lyrics known so far.
        let titles_only = SongIndex::new(&summaries, Some(&first));
        assert_eq!(titles(&titles_only, "antiga"), ["Um"]);
        let second = titles_only.read_lyrics(&library).expect("lyrics");
        assert_eq!(titles(&second, "corrigida"), ["Um"]);
        assert!(titles(&second, "antiga").is_empty());
        for (a, b) in first.entries.iter().zip(&second.entries) {
            assert_eq!(a.summary.id, b.summary.id);
            assert_eq!(Arc::ptr_eq(&a.lyrics, &b.lyrics), a.summary.id != id);
        }
    }

    /// 5,000 songs of 24 lines. Ignored: a measure, not a check. Run in release:
    /// `cargo test --release -p patmos-library search::tests::measure -- --ignored --nocapture`
    #[test]
    #[ignore = "a measure; run it by hand in release"]
    fn measure_five_thousand_songs() {
        const WORDS: [&str; 24] = [
            "luz",
            "manhã",
            "monte",
            "campo",
            "graça",
            "canto",
            "coração",
            "terra",
            "alegria",
            "vale",
            "chuva",
            "caminho",
            "estrada",
            "bondade",
            "abrigo",
            "rio",
            "voz",
            "nome",
            "eterno",
            "santo",
            "digno",
            "louvor",
            "paz",
            "esperança",
        ];
        let mut seed = 7_usize;
        let mut word = || {
            seed = seed.wrapping_mul(6_364_136_223).wrapping_add(1_442_695);
            WORDS[(seed >> 16) % WORDS.len()]
        };
        let mut library = Library::open_in_memory().expect("library");
        for number in 0..5_000 {
            let text: Vec<String> = (0..24)
                .map(|line| {
                    let words: Vec<&str> = (0..6).map(|_| word()).collect();
                    let gap = if line % 4 == 3 { "\n" } else { "" };
                    format!("{}{gap}", words.join(" "))
                })
                .collect();
            let title = format!("{} {} {number}", word(), word());
            library
                .add_song(&pasted(&title, "Banda", &text.join("\n")))
                .expect("song");
        }
        let library = Mutex::new(library);
        let start = Instant::now();
        let summaries = library.lock().unwrap().summaries().unwrap();
        println!("summaries: {:?}", start.elapsed());
        let start = Instant::now();
        let names = SongIndex::new(&summaries, None);
        println!("titles folded: {:?}", start.elapsed());
        let start = Instant::now();
        let full = names.read_lyrics(&library).unwrap();
        println!("lyrics read and folded: {:?}", start.elapsed());
        let start = Instant::now();
        let again = full.read_lyrics(&library).unwrap();
        println!("lyrics read again, unchanged: {:?}", start.elapsed());
        for query in [
            "g",
            "gra",
            "digno de louvor",
            "santo rio paz",
            "nada disso existe",
        ] {
            let start = Instant::now();
            let hits = again.search(query);
            println!("{query:?}: {} in {:?}", hits.len(), start.elapsed());
        }
    }
}
