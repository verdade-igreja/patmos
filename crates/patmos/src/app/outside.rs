//! A song on air that is not in the run order: with the run order locked, the service can still
//! show any song (ticket 15-ux/59). Its id is [`ItemId::outside`], and nothing is stored in the
//! run order for it.

use std::collections::HashSet;

use eframe::egui;
use patmos_core::Command;
use patmos_library::{
    DeckEntry, DeckItem, ImageItem, Item, ItemId, Library, MediaId, MediaKind, RunItem, SongId,
    TemplateId, VersionId, VideoEnd, VideoItem,
};

use crate::session::{OUTSIDE_VERSION, Selection, outside_item};
use crate::templates::ResolvedTemplate;

use super::keys::apply_command;
use super::library_panel::Pick;
use super::{PatmosApp, library_notice, lock_library};

/// The song as the item it would be, and its own text model.
pub(in crate::app) struct OutsideSong {
    pub(in crate::app) item: Item,
    pub(in crate::app) model: Option<TemplateId>,
}

/// What the last run left on air, when `item` is a song outside the run order.
pub(in crate::app) fn saved(library: &Library, item: ItemId) -> Option<OutsideSong> {
    match outside_item(library, item) {
        Ok(Some(RunItem::Song(item))) => Some(OutsideSong {
            model: library.song_template(item.song).ok().flatten(),
            item,
        }),
        _ => None,
    }
}

impl PatmosApp {
    /// The run order's rows, then the files opened outside it.
    pub(in crate::app) fn rows(&self) -> impl Iterator<Item = &RunItem> {
        self.items.iter().chain(&self.outside_rows)
    }

    /// The row `id` names, in the run order or opened outside it.
    pub(in crate::app) fn row_of(&self, id: ItemId) -> Option<&RunItem> {
        self.rows().find(|row| row.id() == id)
    }

    /// Opens a file or a deck in the centre without adding it: nothing goes on air yet, and a
    /// locked run order does not matter.
    pub(in crate::app) fn open_outside_row(&mut self, row: RunItem, ctx: &egui::Context) {
        if !self.settle_slide_edit(ctx) {
            return;
        }
        let (id, live) = (row.id(), self.live);
        // The one on air stays known. Opened again, it keeps what was set on it.
        self.outside_rows
            .retain(|old| Some(old.id()) == live || old.id() == id);
        if self.row_of(id).is_none() {
            self.outside_rows.push(row);
        }
        self.floating.close_topic();
        self.close_page();
        self.select_item(id);
    }

    /// "Mostrar agora" of an image or a video.
    pub(in crate::app) fn open_outside_media(&mut self, id: MediaId, ctx: &egui::Context) {
        let Some(media) = self.media.iter().find(|media| media.id == id) else {
            return;
        };
        let item = ItemId::outside_media(id);
        let row = if media.kind == MediaKind::Video {
            RunItem::Video(VideoItem {
                id: item,
                media: id,
                end: VideoEnd::Background,
                volume: 100,
            })
        } else {
            RunItem::Image(ImageItem {
                id: item,
                media: id,
            })
        };
        self.open_outside_row(row, ctx);
    }

    /// "Mostrar agora" of a deck of the library.
    pub(in crate::app) fn open_outside_deck(&mut self, deck: &DeckEntry, ctx: &egui::Context) {
        let fits = deck
            .images
            .iter()
            .map(|image| self.encaixe_of_media(*image).0)
            .collect();
        let row = RunItem::Deck(DeckItem {
            id: ItemId::outside_deck(deck.id),
            deck: deck.id,
            name: deck.name.clone(),
            images: deck.images.clone(),
            fits,
            interval_ms: None,
            looping: false,
        });
        self.open_outside_row(row, ctx);
    }

    /// A row opened outside the run order, to change. Nothing of it is stored.
    pub(in crate::app) fn outside_row_mut(&mut self, id: ItemId) -> Option<&mut RunItem> {
        self.outside_rows.iter_mut().find(|row| row.id() == id)
    }

    /// A deleted file takes the rows that were outside the run order with it.
    pub(in crate::app) fn prune_outside_rows(&mut self) {
        let media = &self.media;
        let there = |id: &MediaId| media.iter().any(|file| file.id == *id);
        self.outside_rows.retain(|row| match row {
            RunItem::Image(image) => there(&image.media),
            RunItem::Video(video) => there(&video.media),
            RunItem::Deck(deck) => deck.images.iter().all(there),
            _ => false,
        });
        if let Some(Selection::Item(id)) = self.selection
            && id.is_outside_file()
            && self.row_of(id).is_none()
        {
            self.selection = None;
        }
    }

    /// Whether the centre shows something that is not a row of the run order.
    pub(in crate::app) fn open_is_outside(&self) -> bool {
        match self.selection {
            Some(Selection::Song(_)) => true,
            Some(Selection::Item(id)) => id.is_outside(),
            None => false,
        }
    }

    /// "Adicionar em <seção>" of what the centre shows outside the run order. The centre then
    /// shows the new row, unless what was opened is on air: that one stays as it is.
    pub(in crate::app) fn add_open_outside(&mut self) {
        let pick = match self.selection {
            Some(Selection::Song(song)) => Pick::Song(song, self.plain_version_of(song)),
            Some(Selection::Item(id)) => match self.row_of(id) {
                Some(RunItem::Image(image)) => Pick::Media(image.media),
                Some(RunItem::Video(video)) => Pick::Media(video.media),
                Some(RunItem::Deck(deck)) => Pick::Deck(DeckEntry {
                    id: deck.deck,
                    name: deck.name.clone(),
                    images: deck.images.clone(),
                }),
                Some(RunItem::Song(song)) => Pick::Song(song.song, song.version),
                _ => return,
            },
            None => return,
        };
        let on_air = self.selection_is_live();
        let before: HashSet<ItemId> = self.items.iter().map(RunItem::id).collect();
        self.add_picks(vec![pick]);
        let added = self
            .items
            .iter()
            .map(RunItem::id)
            .find(|id| !before.contains(id));
        if let Some(added) = added
            && !on_air
        {
            self.select_item(added);
        }
    }

    /// The song item `id` names: a run-order row, or the song on air outside it.
    pub(in crate::app) fn song_item(&self, id: ItemId) -> Option<&Item> {
        let outside = self.outside.as_ref().map(|song| &song.item);
        self.items
            .iter()
            .filter_map(RunItem::as_song)
            .chain(outside)
            .find(|song| song.id == id)
    }

    /// [`crate::templates::TemplateStore::resolve`], for a song outside the run order too.
    pub(in crate::app) fn look_of(&self, item: Option<ItemId>) -> ResolvedTemplate {
        let outside = self
            .outside
            .as_ref()
            .filter(|song| item == Some(song.item.id));
        match outside {
            Some(song) => self.templates.resolve_selection(None, song.model),
            None => self.templates.resolve(item),
        }
    }

    pub(in crate::app) fn song_title(&self, song: SongId) -> String {
        self.summaries
            .iter()
            .find(|summary| summary.id == song)
            .map(|summary| summary.title.clone())
            .unwrap_or_else(|| self.tr.t("notice-song"))
    }

    pub(in crate::app) fn refresh_outside_model(&mut self) {
        if let Some(outside) = &mut self.outside {
            outside.model = lock_library(&self.library)
                .song_template(outside.item.song)
                .ok()
                .flatten();
        }
    }

    /// Opens the outside song again on the version it was on air with.
    pub(in crate::app) fn select_outside(&mut self, song: SongId) {
        let version = self
            .outside
            .as_ref()
            .filter(|outside| outside.item.song == song)
            .and_then(|outside| outside.item.version);
        self.open_song_version(song, version);
    }

    fn open_song_version(&mut self, song: SongId, version: Option<VersionId>) {
        self.library_panel.plain_version = version.map(|version| (song, version));
        self.selection = Some(Selection::Song(song));
        self.load_song(song, version, None);
    }

    /// Puts `song` on air without adding it to the run order.
    pub(in crate::app) fn go_live_outside(
        &mut self,
        song: SongId,
        version: Option<VersionId>,
        row: usize,
        ctx: &egui::Context,
    ) {
        self.drop_crash_offer();
        let id = ItemId::outside(song);
        let same = self
            .outside
            .as_ref()
            .is_some_and(|outside| outside.item.id == id && outside.item.version == version);
        if self.live == Some(id) && same {
            apply_command(&self.shared, Command::GoTo(row), ctx, self.output_id);
            self.persist();
            return;
        }
        self.settle_slide_edit(ctx);
        self.drop_reset_undo();
        self.open_song_version(song, version);
        if self.shown.is_none() {
            return;
        }
        // For the crash offer: the id alone does not say which version was on the wall.
        let stored = version.map_or_else(String::new, |version| version.0.to_string());
        let saved = lock_library(&self.library).set_setting(OUTSIDE_VERSION, &stored);
        if let Err(err) = saved {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        let before = self.outside.replace(OutsideSong {
            item: Item {
                id,
                song,
                version,
                arrangement: None,
            },
            model: self.song_model,
        });
        self.put_shown_on_air(id, row, ctx);
        if self.live != Some(id) {
            // No slides to show: what was on air stays, and so does what it was.
            self.outside = before;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    fn png(dir: &Path, name: &str, shade: u8) -> std::path::PathBuf {
        let path = dir.join(name);
        image::RgbImage::from_pixel(2, 2, image::Rgb([shade, 2, 3]))
            .save(&path)
            .unwrap();
        path
    }

    /// An app with two pictures, a video and a library deck, none of them in the run order.
    fn app() -> (PatmosApp, tempfile::TempDir, [MediaId; 3], DeckEntry) {
        let (mut app, _) = app_on(Library::open_in_memory().expect("library"));
        let dir = tempfile::tempdir().unwrap();
        let clip = dir.path().join("clip.mp4");
        std::fs::write(&clip, b"not a real video").unwrap();
        app.import_files(
            vec![super::super::imports::Batch::files(vec![
                png(dir.path(), "um.png", 1),
                png(dir.path(), "dois.png", 9),
                clip,
            ])],
            None,
            super::super::imports::After::Stay,
        );
        app.finish_imports();
        let of = |kind: MediaKind| {
            app.media
                .iter()
                .filter(|media| media.kind == kind)
                .map(|media| media.id)
                .collect::<Vec<_>>()
        };
        let (images, videos) = (of(MediaKind::Image), of(MediaKind::Video));
        let deck = lock_library(&app.library)
            .create_deck("Avisos", &images)
            .unwrap();
        let deck = DeckEntry {
            id: deck,
            name: "Avisos".to_owned(),
            images: images.clone(),
        };
        (app, dir, [images[0], images[1], videos[0]], deck)
    }

    fn lock(app: &mut PatmosApp) {
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.run_locked = true;
    }

    #[test]
    fn a_picture_a_video_and_a_deck_open_and_go_on_air_without_joining_the_run_order() {
        let ctx = egui::Context::default();
        for locked in [false, true] {
            let (mut app, _dir, [image, _, video], deck) = app();
            if locked {
                lock(&mut app);
            }
            for id in [
                ItemId::outside_media(image),
                ItemId::outside_media(video),
                ItemId::outside_deck(deck.id),
            ] {
                if id == ItemId::outside_deck(deck.id) {
                    app.open_outside_deck(&deck, &ctx);
                } else {
                    let media = if id == ItemId::outside_media(image) {
                        image
                    } else {
                        video
                    };
                    app.open_outside_media(media, &ctx);
                }
                assert_eq!(app.selection, Some(Selection::Item(id)), "{locked}");
                assert!(app.open_is_outside());
                assert_ne!(app.live, Some(id), "nothing is on air yet");
                app.go_live(id, 0, &ctx);
                assert_eq!(app.live, Some(id), "locked {locked}");
                app.sync_live_deck(&ctx);
                assert_eq!(app.live, Some(id));
                assert!(app.items.is_empty(), "the run order is as it was");
                assert!(app.session_state().live_item.is_none(), "not restored");
            }
        }
    }

    #[test]
    fn add_in_section_adds_the_open_item_once_and_not_while_locked() {
        let ctx = egui::Context::default();
        let (mut app, _dir, [image, ..], deck) = app();
        app.open_outside_deck(&deck, &ctx);
        app.add_open_outside();
        assert_eq!(app.items.len(), 1);
        assert_eq!(app.selection, Some(Selection::Item(app.items[0].id())));
        assert!(!app.open_is_outside());

        app.open_outside_media(image, &ctx);
        lock(&mut app);
        app.add_open_outside();
        assert_eq!(app.items.len(), 1, "locked");
        assert!(app.open_is_outside());
    }

    #[test]
    fn a_deleted_file_takes_what_was_open_outside_with_it() {
        let ctx = egui::Context::default();
        let (mut app, _dir, [image, ..], _) = app();
        app.open_outside_media(image, &ctx);
        app.go_live(ItemId::outside_media(image), 0, &ctx);
        app.media.retain(|media| media.id != image);
        app.sync_live_deck(&ctx);
        assert_eq!(app.live, None);
        assert_eq!(app.selection, None);
    }
}
