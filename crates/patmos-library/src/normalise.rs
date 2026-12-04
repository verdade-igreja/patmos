//! Folding text so search and duplicate detection ignore case, accents and spacing.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::SongSummary;

/// Unicode lowercase, then NFD, then drop combining marks, then collapse whitespace and trim.
pub fn normalise(text: &str) -> String {
    let stripped: String = text
        .to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect();
    collapse_whitespace(&stripped)
}

/// Songs whose normalised title or artist contains the normalised query.
///
/// An empty query (including one that folds to nothing) matches every summary. The result is
/// sorted by normalised title, then normalised artist, then id.
pub fn filter(summaries: &[SongSummary], query: &str) -> Vec<SongSummary> {
    let query = normalise(query);
    let mut matched: Vec<SongSummary> = if query.is_empty() {
        summaries.to_vec()
    } else {
        summaries
            .iter()
            .filter(|summary| {
                normalise(&summary.title).contains(&query)
                    || normalise(&summary.artist).contains(&query)
            })
            .cloned()
            .collect()
    };
    matched.sort_by_key(|summary| {
        (
            normalise(&summary.title),
            normalise(&summary.artist),
            summary.id,
        )
    });
    matched
}

fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(c);
        }
    }
    out
}
