//! "Ligado a": what the chosen item was made from, what was made from it, and the lyrics and
//! slides that use it.

use patmos_library::{MediaId, SongBackground};

use super::super::PatmosApp;
use super::super::view::RunLibrary as Library;
use super::Pick;

impl PatmosApp {
    /// The names and what each chooses, of the row `key` of the list `kind`.
    pub(super) fn links_of(&self, kind: Library, key: i64) -> Vec<(String, Pick)> {
        let mut links = Vec::new();
        match kind {
            Library::Media => {
                let file = MediaId(key);
                let origin = self.library_panel.made_from.get(&file);
                if let Some(look) = origin.and_then(|look| self.link_to_look(*look)) {
                    links.push(look);
                }
                self.links_to_songs(SongBackground::Media(file), &mut links);
                for deck in &self.library_panel.decks {
                    if deck.images.contains(&file) {
                        links.push((deck.name.clone(), Pick::Deck(deck.clone())));
                    }
                }
            }
            Library::Looks => {
                let Ok(look) = u64::try_from(key) else {
                    return links;
                };
                for media in &self.media {
                    if self.library_panel.made_from.get(&media.id) == Some(&look) {
                        links.push((media.name.clone(), Pick::Media(media.id)));
                    }
                }
                self.links_to_songs(SongBackground::Look(look), &mut links);
            }
            Library::Slides => {
                let deck = usize::try_from(key)
                    .ok()
                    .and_then(|at| self.library_panel.decks.get(at));
                let images = deck.map(|deck| deck.images.as_slice()).unwrap_or_default();
                for media in &self.media {
                    if images.contains(&media.id) {
                        links.push((media.name.clone(), Pick::Media(media.id)));
                    }
                }
            }
            Library::All | Library::Songs | Library::Announcements => {}
        }
        links
    }

    /// A fundo that was deleted is no link.
    fn link_to_look(&self, look: u64) -> Option<(String, Pick)> {
        let stored = self.backdrop.look_stored_name(look)?;
        let name = super::super::settings::display_name(&self.tr, &stored);
        Some((name, Pick::Look(look)))
    }

    fn links_to_songs(&self, own: SongBackground, links: &mut Vec<(String, Pick)>) {
        for song in &self.summaries {
            if self.song_backgrounds.get(&song.id) == Some(&own) {
                links.push((song.title.clone(), Pick::Song(song.id, None)));
            }
        }
    }
}
