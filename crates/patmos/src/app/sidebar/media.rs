//! Media files: import and drops, the thumbnails, deleting, and the drop target.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use patmos_library::{ItemId, LibraryError, Media, MediaId, MediaKind};

use crate::media;

use super::super::imports::{After, Batch};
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

fn is_text_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
}

impl super::super::PatmosApp {
    /// What is still in the input after a section, the root or an open deck took its drop.
    /// It joins the library and goes nowhere else. A drop on the right column lands here.
    pub(in crate::app) fn take_dropped_elsewhere(&mut self, ui: &mut egui::Ui) {
        let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
        let paths: Vec<PathBuf> = files.iter().map(|file| file.path().to_path_buf()).collect();
        self.take_files(paths);
    }

    /// Files for the library: a text file is lyrics, and with Músicas open a folder is a folder
    /// of them. The rest is media.
    pub(in crate::app) fn take_files(&mut self, paths: Vec<PathBuf>) {
        let songs_open = self.floating.topic() == Some(crate::app::view::Topic::Songs);
        let (songs, media): (Vec<PathBuf>, Vec<PathBuf>) = paths
            .into_iter()
            .partition(|path| is_text_file(path) || (songs_open && path.is_dir()));
        if !songs.is_empty() {
            self.import_songs(songs);
        }
        self.import_files(vec![Batch::files(media)], None, After::Stay);
    }

    /// Files dropped on the run order. One image becomes an image item, one video a video item,
    /// and two or more images (or a folder of images) become one slide deck. They join the
    /// library and go to the target section, else the end.
    pub(in crate::app) fn drop_on_run_order(&mut self, paths: &[PathBuf], into: Option<ItemId>) {
        if self.recording.is_some() {
            self.notice = Some(self.tr.t("run-drop-busy"));
            return;
        }
        if self.run_locked {
            self.notice = Some(self.tr.t("run-locked-notice"));
            return;
        }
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
        let mut batches = vec![Batch::files(videos)];
        let mut note = None;
        if images.len() > 1 {
            let name = crate::deck::deck_name_from_file(&images[0]);
            let gathered = crate::deck::gather_paths(&images);
            note = self.empty_pick_note(&gathered);
            batches.push(Batch::deck(name, gathered.images));
        } else {
            batches.push(Batch::files(images));
        }
        for folder in &folders {
            match crate::deck::gather_folder(folder) {
                Ok(gathered) => {
                    note = self.empty_pick_note(&gathered).or(note);
                    let name = crate::deck::deck_name_from_folder(folder);
                    batches.push(Batch::deck(name, gathered.images));
                }
                Err(err) => {
                    note = Some(
                        self.tr
                            .t_args("import-unreadable", &[("error", err.to_string())]),
                    );
                }
            }
        }
        self.import_files(batches, note, After::AddToRunOrder { target: into });
    }

    /// Why a deck pick has no image to import. `None` when it has one.
    pub(in crate::app) fn empty_pick_note(&self, pick: &crate::deck::ImagePick) -> Option<String> {
        if !pick.images.is_empty() {
            return None;
        }
        Some(if pick.skipped > 0 {
            self.tr.t_count("deck-skipped", pick.skipped)
        } else {
            self.tr.t("deck-none")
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
        self.remember_run();
        let deleted = super::super::lock_library(&self.library).delete_media(id);
        if deleted.is_err() {
            self.forget_run();
        }
        match deleted {
            Ok(()) => {
                self.pending_delete_media = None;
                self.thumb_textures.remove(&id);
                self.thumb_colours.remove(&id);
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
                    self.media_serial += 1;
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                // A deck that lost its last image is gone. A live image that remains is clamped.
                self.sync_live_deck(ctx);
            }
            Err(err) => {
                self.pending_delete_media = None;
                self.thumb_textures.remove(&id);
                self.thumb_colours.remove(&id);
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
        let mut backgrounds = HashMap::new();
        {
            let library = super::super::lock_library(&self.library);
            self.media = library.media()?;
            self.media_serial += 1;
            self.event_background = library.event_background(self.event.id)?;
            for item in &self.items {
                if let Some(id) = library.item_background(item.id())? {
                    backgrounds.insert(item.id(), id);
                }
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
        // One a turn: a library full of pictures fills in without a long frame.
        if let Some(done) = self.thumbs.poll()
            && self.media.iter().any(|media| media.id == done.id)
        {
            match done.image {
                Some(image) => {
                    let texture = ctx.load_texture(
                        format!("media-{}", done.id.0),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumb_failed.remove(&done.id);
                    self.thumb_textures.insert(done.id, texture);
                    self.thumb_colours.insert(done.id, done.colours);
                }
                None => {
                    self.thumb_failed.insert(done.id);
                    self.thumb_colours.remove(&done.id);
                }
            }
        }
        let jobs: Vec<ThumbSource> = self
            .media
            .iter()
            .filter(|media| {
                !self.thumb_textures.contains_key(&media.id)
                    && !self.thumb_failed.contains(&media.id)
            })
            .filter_map(|media| thumb_source(media, &self.videos))
            .collect();
        for ThumbSource { id, path, kept } in jobs {
            if !self.thumbs.request(id, &path, kept) {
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
        self.swatch_of(media)
    }

    pub(in crate::app) fn swatch_of(&self, media: &Media) -> Swatch {
        if let Some(texture) = self.thumb_textures.get(&media.id) {
            return Swatch::Image(texture.clone());
        }
        match media.kind {
            MediaKind::Video => Swatch::Film,
            MediaKind::Image => Swatch::Pending,
        }
    }
}
/// Where a thumbnail comes from.
struct ThumbSource {
    id: MediaId,
    path: PathBuf,
    /// The file an image's thumbnail is kept in.
    kept: Option<PathBuf>,
}

/// Images use the file. Videos use the probed thumbnail once the probe worker has it.
/// Runs every frame: memory only, no library lock and no file system call.
fn thumb_source(
    media: &Media,
    videos: &crate::app::videos::VideoBackgrounds,
) -> Option<ThumbSource> {
    let (path, kept) = match media.kind {
        MediaKind::Image => {
            let kept = media
                .path
                .parent()
                .map(|dir| patmos_library::thumbnail_in(dir, media));
            (media.path.clone(), kept)
        }
        MediaKind::Video => (videos.thumbnail(media.id)?.to_path_buf(), None),
    };
    Some(ThumbSource {
        id: media.id,
        path,
        kept,
    })
}

pub(in crate::app) fn file_label(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string())
}
