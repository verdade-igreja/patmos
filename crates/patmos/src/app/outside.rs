//! A song on air that is not in the run order: with the run order locked, the service can still
//! show any song (ticket 15-ux/59). Its id is [`ItemId::outside`], and nothing is stored in the
//! run order for it.

use eframe::egui;
use patmos_core::Command;
use patmos_library::{Item, ItemId, Library, RunItem, SongId, TemplateId, VersionId};

use crate::session::{OUTSIDE_VERSION, Selection, outside_item};
use crate::templates::ResolvedTemplate;

use super::keys::apply_command;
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
