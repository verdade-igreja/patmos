//! Which run-order changes end the live item.

use patmos_library::{ItemId, RunItem, SongId, SongSummary};

use super::selection::Selection;

/// Removing this run-order item ends the live item.
pub fn removing_ends_live(live: Option<ItemId>, item: ItemId) -> bool {
    live == Some(item)
}

/// Deleting `song` ends the live item when that item is the song.
pub fn deleting_ends_live(items: &[RunItem], live: Option<ItemId>, song: SongId) -> bool {
    matches!(
        live,
        Some(live) if live.outside_song() == Some(song) || items.iter().any(|item| {
            item.as_song()
                .is_some_and(|row| row.id == live && row.song == song)
        })
    )
}

/// The selection when it still points at an item or a song that is in the lists.
///
/// A missing item or song becomes `None`: the slide list has nothing to show.
pub fn kept_selection(
    selection: Option<Selection>,
    items: &[RunItem],
    summaries: &[SongSummary],
) -> Option<Selection> {
    match selection {
        Some(Selection::Item(id)) if items.iter().any(|item| item.id() == id) => selection,
        Some(Selection::Song(id)) if summaries.iter().any(|summary| summary.id == id) => selection,
        _ => None,
    }
}
