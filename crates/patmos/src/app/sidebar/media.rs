//! Media files: import and drops, the thumbnails, deleting, and the drop target.

use patmos_kit::ThemeExt;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use patmos_library::{Library, LibraryError, Media, MediaId, MediaKind};

use crate::media;
use crate::operator::{self};

use super::super::{Swatch, library_notice};
/// An image or video the library accepts, by extension.
fn is_media_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            media::MEDIA_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(ext))
        })
}

impl super::super::PatmosApp {
    /// Imports each file. Returns the ids that are in the library now (a duplicate returns the id
    /// it already had), in order; the first failure becomes the notice.
    pub(in crate::app) fn import_media_paths(&mut self, paths: &[PathBuf]) -> Vec<MediaId> {
        if paths.is_empty() {
            return Vec::new();
        }
        let mut first_error = None;
        let mut imported = Vec::new();
        for path in paths {
            match super::super::lock_library(&self.library).import_media(path) {
                Ok(id) => imported.push(id),
                Err(err) => {
                    if first_error.is_none() {
                        first_error = Some((file_label(path), err.to_string()));
                    }
                }
            }
        }
        if let Err(err) = self.refresh_media() {
            self.notice = Some(library_notice(&self.tr, &err));
            return imported;
        }
        if let Some((file, error)) = first_error {
            self.notice = Some(
                self.tr
                    .t_args("notice-media-import", &[("file", file), ("error", error)]),
            );
        } else if !imported.is_empty() {
            self.notice = None;
        }
        imported
    }
    /// New interface: what is still in the input after the run order took its drop. It joins the
    /// library and goes nowhere else (K32).
    pub(in crate::app) fn take_dropped_elsewhere(&mut self, ui: &mut egui::Ui) {
        let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
        let paths: Vec<PathBuf> = files.iter().map(|file| file.path().to_path_buf()).collect();
        let _ = self.import_media_paths(&paths);
    }

    /// Files dropped on the run order. One image becomes an image item, one video a video item,
    /// and two or more images (or a folder of images) become one slide deck. They join the
    /// library and go to the target section, else the end.
    pub(in crate::app) fn drop_on_run_order(&mut self, paths: &[PathBuf]) {
        if self.recording.is_some() {
            self.notice = Some(self.tr.t("run-drop-busy"));
            return;
        }
        if self.run_locked {
            self.notice = Some(self.tr.t("run-locked-notice"));
            return;
        }
        let mut picks = Vec::new();
        let mut images = Vec::new();
        let mut videos = Vec::new();
        let mut folders = Vec::new();
        for path in paths {
            if path.is_dir() {
                folders.push(path.clone());
            } else if crate::deck::is_image_file(path) {
                images.push(path.clone());
            } else if is_media_file(path) {
                videos.push(path.clone());
            }
        }
        for id in self.import_media_paths(&videos) {
            picks.push(super::super::library_panel::Pick::Media(id));
        }
        if images.len() == 1 {
            for id in self.import_media_paths(&images) {
                picks.push(super::super::library_panel::Pick::Media(id));
            }
        } else if images.len() > 1 {
            let gathered = crate::deck::gather_paths(&images);
            let name = crate::deck::deck_name_from_file(&images[0]);
            if let Some(deck) = self.deck_from_files(&name, &gathered) {
                picks.push(super::super::library_panel::Pick::Deck(deck));
            }
        }
        for folder in &folders {
            let gathered = match crate::deck::gather_folder(folder) {
                Ok(gathered) => gathered,
                Err(err) => {
                    self.notice = Some(
                        self.tr
                            .t_args("import-unreadable", &[("error", err.to_string())]),
                    );
                    continue;
                }
            };
            let name = crate::deck::deck_name_from_folder(folder);
            if let Some(deck) = self.deck_from_files(&name, &gathered) {
                picks.push(super::super::library_panel::Pick::Deck(deck));
            }
        }
        self.add_picks(picks);
    }

    /// Imports the images of a dropped deck. `None` when none of them could be stored.
    fn deck_from_files(
        &mut self,
        name: &str,
        pick: &crate::deck::ImagePick,
    ) -> Option<patmos_library::DeckEntry> {
        if pick.images.is_empty() {
            self.notice = Some(if pick.skipped > 0 {
                self.tr.t_count("deck-skipped", pick.skipped)
            } else {
                self.tr.t("deck-none")
            });
            return None;
        }
        let ids = self.import_media_paths(&pick.images);
        if ids.is_empty() {
            return None;
        }
        Some(patmos_library::DeckEntry {
            name: name.to_owned(),
            images: ids,
        })
    }

    pub(in crate::app) fn refuse_drop(&mut self, why: crate::app::view::RunDropRefusal) {
        use crate::app::view::RunDropRefusal;
        self.notice = Some(self.tr.t(match why {
            RunDropRefusal::Locked => "run-locked-notice",
            RunDropRefusal::Busy => "run-drop-busy",
        }));
    }

    /// `true` when the row was written. The caller leaves the choose-background mode only then.
    pub(in crate::app) fn set_event_background(&mut self, media: Option<MediaId>) -> bool {
        match super::super::lock_library(&self.library).set_event_background(self.event.id, media) {
            Ok(()) => {
                self.event_background = media;
                true
            }
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                false
            }
        }
    }
    pub(in crate::app) fn confirm_delete_media(&mut self, id: MediaId, ctx: &egui::Context) {
        self.videos.drop_media(id);
        let deleted = super::super::lock_library(&self.library).delete_media(id);
        match deleted {
            Ok(()) => {
                self.pending_delete_media = None;
                self.thumb_textures.remove(&id);
                self.thumb_failed.remove(&id);
                self.background_failed.remove(&id);
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                if let Err(err) = self.reload_templates() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.settle_selection();
                if let Err(err) = self.refresh_media() {
                    self.media.retain(|media| media.id != id);
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                // A deck that lost its last image is gone. A live image that remains is clamped.
                self.sync_live_deck(ctx);
            }
            Err(err) => {
                self.pending_delete_media = None;
                self.thumb_textures.remove(&id);
                self.thumb_failed.remove(&id);
                self.background_failed.remove(&id);
                self.notice = Some(library_notice(&self.tr, &err));
                // A file that could not be removed leaves the row in place.
                if let Err(refresh) = self.refresh_media() {
                    self.notice = Some(library_notice(&self.tr, &refresh));
                }
            }
        }
    }
    /// Media list plus the event and item backgrounds. Newest media stays first.
    pub(in crate::app) fn refresh_media(&mut self) -> Result<(), LibraryError> {
        self.media = super::super::lock_library(&self.library).media()?;
        self.event_background =
            super::super::lock_library(&self.library).event_background(self.event.id)?;
        let mut backgrounds = HashMap::new();
        for item in &self.items {
            if let Some(id) =
                super::super::lock_library(&self.library).item_background(item.id())?
            {
                backgrounds.insert(item.id(), id);
            }
        }
        self.item_backgrounds = backgrounds;
        // A deleted media is gone from this list. Drop the override so the next save does not
        // write an id the foreign key already cleared.
        if self
            .background_override
            .is_some_and(|id| !self.media.iter().any(|media| media.id == id))
        {
            self.background_override = None;
        }
        Ok(())
    }
    pub(in crate::app) fn pump_thumbs(&mut self, ctx: &egui::Context) {
        for done in self.thumbs.poll() {
            if !self.media.iter().any(|media| media.id == done.id) {
                continue;
            }
            match done.image {
                Some(thumb) => {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [thumb.width as usize, thumb.height as usize],
                        &thumb.rgba,
                    );
                    let texture = ctx.load_texture(
                        format!("media-{}", done.id.0),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumb_failed.remove(&done.id);
                    self.thumb_textures.insert(done.id, texture);
                }
                None => {
                    self.thumb_failed.insert(done.id);
                }
            }
        }
        let jobs: Vec<(MediaId, PathBuf)> = self
            .media
            .iter()
            .filter(|media| {
                !self.thumb_textures.contains_key(&media.id)
                    && !self.thumb_failed.contains(&media.id)
            })
            .filter_map(|media| {
                let library = super::super::lock_library(&self.library);
                thumb_source(media, &library)
            })
            .collect();
        for (id, path) in jobs {
            if !self.thumbs.request(id, &path) {
                self.thumb_failed.insert(id);
            }
        }
        if self.thumbs.is_pending() {
            ctx.request_repaint_after(Duration::from_millis(32));
        }
    }
    pub(in crate::app) fn swatch_for(&self, id: MediaId) -> Swatch {
        let Some(media) = self.media.iter().find(|media| media.id == id) else {
            return Swatch::Pending;
        };
        if let Some(texture) = self.thumb_textures.get(&id) {
            return Swatch::Image(texture.clone());
        }
        match media.kind {
            MediaKind::Video => Swatch::Film,
            MediaKind::Image => Swatch::Pending,
        }
    }
}
/// Images use the file. Videos use the probed thumbnail once it has been written.
fn thumb_source(media: &Media, library: &Library) -> Option<(MediaId, PathBuf)> {
    let path = match media.kind {
        MediaKind::Image => media.path.clone(),
        MediaKind::Video => {
            let thumb = library.thumbnail_path(media);
            if !thumb.is_file() {
                return None;
            }
            thumb
        }
    };
    Some((media.id, path))
}

pub(in crate::app) fn paint_drop_target(ctx: &egui::Context, label: &str) {
    let rect = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("media-drop"),
    ));
    painter.rect_filled(rect, 0.0, painter.theme().accent.wash);
    painter.rect_stroke(
        rect.shrink(3.0),
        0.0,
        egui::Stroke::new(3.0, painter.theme().accent.base),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        operator::bold(20.0),
        painter.theme().text.primary,
    );
}

fn file_label(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string())
}
