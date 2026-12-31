//! One list of everything in the library, its search, its orders and its filters (part 16).
//!
//! Pure: [`find`] works on the [`Entry`]s it is given and on the songs `SongIndex` found, so it is
//! tested without a library. An entry is folded once, when it is made: a search only compares.

// The kinds, the filters and "Por nome" wait for the rest of ticket 16-02.
#![allow(dead_code)]

use std::collections::HashMap;

use patmos_library::{PlaylistId, fold_search};

use super::fundo_search::{Colour, colour_of_query};

/// What an item is, as the kinds of the wall name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::app) enum Kind {
    Song,
    Image,
    Video,
    Look,
    Slides,
    Announcement,
}

impl Kind {
    /// The words that find a kind, folded, in both languages.
    fn words(self) -> &'static str {
        match self {
            Kind::Song => "letra letras musica musicas lyrics song songs",
            Kind::Image => "imagem imagens foto fotos image images picture",
            Kind::Video => "video videos",
            Kind::Look => "fundo animado fundos animados animated background",
            Kind::Slides => "slide slides",
            Kind::Announcement => "anuncio anuncios aviso avisos announcement announcements",
        }
    }
}

/// When an item was last in a service. Larger is newer, field by field.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::app) struct Used {
    /// `YYYY-MM-DD` of the newest run order up to today that has it; empty for none.
    pub date: String,
    /// `announcements.last_used`.
    pub announced: i64,
    /// `media.added_at`.
    pub added: i64,
}

/// One thing of the library.
#[derive(Clone, Debug)]
pub(in crate::app) struct Entry {
    pub kind: Kind,
    /// The id of the thing within its kind.
    pub key: i64,
    pub name: String,
    pub in_run: bool,
    pub colours: Vec<Colour>,
    pub collections: Vec<PlaylistId>,
    pub used: Used,
    folded_name: String,
    /// The author and the kind's words.
    folded_more: String,
}

impl Entry {
    pub(in crate::app) fn new(kind: Kind, key: i64, name: String, author: &str) -> Self {
        let folded_name = fold_search(&name);
        let folded_more = format!("{}\n{}", fold_search(author), kind.words());
        Self {
            kind,
            key,
            name,
            in_run: false,
            colours: Vec::new(),
            collections: Vec::new(),
            used: Used::default(),
            folded_name,
            folded_more,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::app) enum Order {
    #[default]
    Recent,
    Name,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct Query {
    pub text: String,
    pub kind: Option<Kind>,
    pub collection: Option<PlaylistId>,
    pub colour: Option<Colour>,
    pub order: Order,
}

/// One entry that answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct Found {
    /// Its place among the entries.
    pub at: usize,
    /// A song only its lyrics answered: the wall shows the line.
    pub by_lyrics: bool,
}

/// What answers `query`, best first: the name starts with the text, the name has it, then the
/// author, the colour or the kind, then the lyrics. Within each, in the order asked.
///
/// `songs` is what `SongIndex::search` found for the same text: the song's id, and whether only
/// its lyrics answered.
pub(in crate::app) fn find(
    entries: &[Entry],
    query: &Query,
    songs: &HashMap<i64, bool>,
) -> Vec<Found> {
    let text = fold_search(&query.text);
    let text = text.trim();
    let colour = colour_of_query(&query.text);
    let mut ranked: Vec<(u8, Found)> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| query.kind.is_none_or(|kind| entry.kind == kind))
        .filter(|(_, entry)| {
            query
                .collection
                .is_none_or(|list| entry.collections.contains(&list))
        })
        .filter(|(_, entry)| {
            query
                .colour
                .is_none_or(|wanted| entry.colours.contains(&wanted))
        })
        .filter_map(|(at, entry)| {
            let found = |rank, by_lyrics| Some((rank, Found { at, by_lyrics }));
            if text.is_empty() {
                return found(0, false);
            }
            if entry.folded_name.starts_with(text) {
                return found(0, false);
            }
            if entry.folded_name.contains(text) {
                return found(1, false);
            }
            if entry.folded_more.contains(text)
                || colour.is_some_and(|wanted| entry.colours.contains(&wanted))
            {
                return found(2, false);
            }
            let by_lyrics = *songs.get(&entry.key).filter(|_| entry.kind == Kind::Song)?;
            // A hit that is not of the lyrics matched words of the title or author apart.
            found(if by_lyrics { 3 } else { 2 }, by_lyrics)
        })
        .collect();
    ranked.sort_by(|(rank_a, a), (rank_b, b)| {
        let (a, b) = (&entries[a.at], &entries[b.at]);
        let recent = match query.order {
            Order::Recent => b.used.cmp(&a.used),
            Order::Name => std::cmp::Ordering::Equal,
        };
        rank_a
            .cmp(rank_b)
            .then(recent)
            .then_with(|| a.folded_name.cmp(&b.folded_name))
            .then_with(|| a.key.cmp(&b.key))
    });
    ranked.into_iter().map(|(_, found)| found).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: Kind, key: i64, name: &str) -> Entry {
        Entry::new(kind, key, name.to_owned(), "")
    }

    fn names<'a>(entries: &'a [Entry], query: &Query, songs: &HashMap<i64, bool>) -> Vec<&'a str> {
        find(entries, query, songs)
            .iter()
            .map(|found| entries[found.at].name.as_str())
            .collect()
    }

    fn text(text: &str) -> Query {
        Query {
            text: text.to_owned(),
            ..Query::default()
        }
    }

    fn one_of_each() -> Vec<Entry> {
        vec![
            entry(Kind::Song, 1, "Ceia do Senhor"),
            entry(Kind::Image, 2, "Mesa da ceia"),
            entry(Kind::Video, 3, "Ondas"),
            entry(Kind::Look, 4, "Maré"),
            entry(Kind::Slides, 5, "Retiro"),
            entry(Kind::Announcement, 6, "Cantina"),
        ]
    }

    #[test]
    fn each_kind_is_found_by_name_without_accents_or_case() {
        let entries = one_of_each();
        let none = HashMap::new();
        for (typed, name) in [
            ("SENHOR", "Ceia do Senhor"),
            ("mesa", "Mesa da ceia"),
            ("onda", "Ondas"),
            ("mare", "Maré"),
            ("retiro", "Retiro"),
            ("cantina", "Cantina"),
        ] {
            assert_eq!(names(&entries, &text(typed), &none), [name], "{typed}");
        }
    }

    #[test]
    fn a_name_that_starts_with_the_text_comes_before_one_that_has_it_and_the_kind() {
        let mut entries = one_of_each();
        entries.push(entry(Kind::Song, 7, "Fotos antigas"));
        let none = HashMap::new();
        assert_eq!(
            names(&entries, &text("ceia"), &none),
            ["Ceia do Senhor", "Mesa da ceia"]
        );
        assert_eq!(
            names(&entries, &text("foto"), &none),
            ["Fotos antigas", "Mesa da ceia"],
            "the second is an image"
        );
    }

    #[test]
    fn the_author_and_a_line_of_the_lyrics_find_a_song() {
        let entries = vec![
            Entry::new(Kind::Song, 1, "Alfa".to_owned(), "Vencedores"),
            entry(Kind::Song, 2, "Beta"),
            entry(Kind::Image, 2, "Outra"),
        ];
        let lyrics = HashMap::from([(2, true)]);
        assert_eq!(
            names(&entries, &text("vencedores"), &HashMap::new()),
            ["Alfa"]
        );
        let found = find(&entries, &text("graça sem fim"), &lyrics);
        assert_eq!(
            found,
            [Found {
                at: 1,
                by_lyrics: true
            }],
            "not the image 2"
        );
    }

    #[test]
    fn a_colour_word_finds_a_blue_image_and_a_blue_fundo() {
        let mut entries = one_of_each();
        entries[1].colours = vec![Colour::Blue];
        entries[3].colours = vec![Colour::Blue];
        let none = HashMap::new();
        assert_eq!(
            names(&entries, &text("Azul"), &none),
            ["Maré", "Mesa da ceia"]
        );
    }

    #[test]
    fn the_last_used_comes_first_or_the_names_go_in_order() {
        let mut entries = vec![
            entry(Kind::Song, 1, "Alfa"),
            entry(Kind::Song, 2, "Beta"),
            entry(Kind::Announcement, 3, "Gama"),
            entry(Kind::Image, 4, "Delta"),
            entry(Kind::Look, 5, "Eta"),
        ];
        entries[1].used.date = "2026-03-01".to_owned();
        entries[0].used.date = "2026-01-04".to_owned();
        entries[2].used.announced = 9;
        entries[3].used.added = 9;
        let none = HashMap::new();
        assert_eq!(
            names(&entries, &Query::default(), &none),
            ["Beta", "Alfa", "Gama", "Delta", "Eta"]
        );
        let by_name = Query {
            order: Order::Name,
            ..Query::default()
        };
        assert_eq!(
            names(&entries, &by_name, &none),
            ["Alfa", "Beta", "Delta", "Eta", "Gama"]
        );
    }

    #[test]
    fn each_filter_narrows_a_search() {
        let mut entries = one_of_each();
        entries[1].collections = vec![PlaylistId(7)];
        entries[1].colours = vec![Colour::Red];
        let none = HashMap::new();
        for query in [
            Query {
                kind: Some(Kind::Image),
                ..text("ceia")
            },
            Query {
                collection: Some(PlaylistId(7)),
                ..text("ceia")
            },
            Query {
                colour: Some(Colour::Red),
                ..text("ceia")
            },
        ] {
            assert_eq!(
                names(&entries, &query, &none),
                ["Mesa da ceia"],
                "{query:?}"
            );
        }
    }

    /// Run with `--release -- --ignored --nocapture` and write the time in ticket 16-01.
    #[test]
    #[ignore = "a measurement"]
    fn one_letter_over_a_large_library() {
        let mut entries = Vec::new();
        for (kind, count) in [(Kind::Song, 5_000), (Kind::Image, 2_000), (Kind::Look, 200)] {
            for key in 0..count {
                let name = format!("Item número {key} da coleção de louvor");
                entries.push(Entry::new(kind, key, name, "Ministério Vencedores"));
            }
        }
        let songs = HashMap::new();
        let started = std::time::Instant::now();
        let found = find(&entries, &text("l"), &songs);
        println!(
            "{} of {} in {:?}",
            found.len(),
            entries.len(),
            started.elapsed()
        );
    }
}
