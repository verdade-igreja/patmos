//! The `--background` image and the library-background worker the frame pumps each tick.

use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::{BackgroundKey, OutputState};
use patmos_library::{ItemId, MediaId, MediaKind, SongBackground, SongId};

use crate::i18n::Tr;

use crate::background::{self, BackgroundSnapshot, Picture, PictureWatch};

use super::shared::{retarget, settled_output, with_shared};
use super::still_texture::Uploader;
pub struct Background {
    /// `--background`, when that file decoded.
    pub flag: Option<egui::TextureHandle>,
    pub error: Option<String>,
    /// The `--background` flag was passed, including when the file failed.
    pub flag_given: bool,
}

impl super::PatmosApp {
    /// The background the live item, the override, the event, its template and the flag resolve to.
    pub(in crate::app) fn current_resolution(&self) -> background::BackgroundResolution {
        self.resolution_for(self.live)
    }
    /// Item, then override, then event, then that item's template, then the flag, then black.
    ///
    /// `None` is a library song or an empty selection: there is no item background, so the
    /// event's template supplies the template background. A deleted override is ignored, the
    /// same way a deleted item or event background is.
    pub(in crate::app) fn resolution_for(
        &self,
        item: Option<ItemId>,
    ) -> background::BackgroundResolution {
        self.resolve_chain(self.background_override, item)
    }
    fn resolve_chain(
        &self,
        override_id: Option<MediaId>,
        item: Option<ItemId>,
    ) -> background::BackgroundResolution {
        let override_media = self.background_source(override_id);
        let (own_media, own_look) = item.map_or((None, None), |item| self.own_background_of(item));
        let event = self.background_source(self.event_background);
        let template = self.template_background(item);
        let resolved = background::resolve_background(
            override_media,
            own_media,
            event,
            template,
            self.background.flag_given,
        );
        match own_look {
            Some(look) => background::BackgroundResolution {
                key: BackgroundKey::look(look),
            },
            None => resolved,
        }
    }
    /// The background the item has of its own, a file or a look: what was chosen for it in this
    /// run order, else its song's. A file or look that was deleted counts as not there.
    pub(in crate::app) fn own_background_of(&self, item: ItemId) -> (Option<MediaId>, Option<u64>) {
        let look = |look: Option<u64>| look.filter(|look| self.backdrop.has_look(*look));
        let media = self.background_source(self.item_backgrounds.get(&item).copied());
        let its_look = look(self.item_looks.get(&item).copied());
        if media.is_some() || its_look.is_some() {
            return (media, its_look);
        }
        match self
            .song_item(item)
            .and_then(|song| self.song_backgrounds.get(&song.song))
        {
            Some(SongBackground::Media(media)) => (self.background_source(Some(*media)), None),
            Some(SongBackground::Look(id)) => (None, look(Some(*id))),
            None => (None, None),
        }
    }
    pub(in crate::app) fn reload_song_backgrounds(
        &mut self,
    ) -> Result<(), patmos_library::LibraryError> {
        self.song_backgrounds = super::lock_library(&self.library).song_backgrounds()?;
        self.wear_item_looks();
        Ok(())
    }
    /// Gives a library song a background of its own, or none. Every run order shows it, and
    /// the wall changes now when that song is on air without one chosen for the item.
    pub(in crate::app) fn set_library_song_background(
        &mut self,
        song: SongId,
        background: Option<SongBackground>,
        ctx: &egui::Context,
    ) {
        let written = {
            let mut library = super::lock_library(&self.library);
            library
                .set_song_background(song, background)
                .and_then(|()| library.song_backgrounds())
        };
        match written {
            Ok(backgrounds) => {
                self.song_backgrounds = backgrounds;
                self.wear_item_looks();
                self.sync_background(ctx);
            }
            Err(err) => self.notice.problem(super::library_notice(&self.tr, &err)),
        }
    }
    /// Stores the override, writes the state row, and crossfades to the resolved key.
    ///
    /// [`Self::settle_background`] would skip that fade. `None` follows the chain again.
    pub(in crate::app) fn set_background_override(
        &mut self,
        media: Option<MediaId>,
        ctx: &egui::Context,
    ) {
        if media.is_some() {
            self.drop_reset_undo();
        }
        self.background_override = media;
        self.persist();
        self.sync_background(ctx);
    }
    fn template_background(&self, item: Option<ItemId>) -> Option<MediaId> {
        let media = self.look_of(item).template.background?;
        self.background_source(Some(MediaId(media.0)))
    }
    pub(in crate::app) fn background_source(&self, id: Option<MediaId>) -> Option<MediaId> {
        let id = id?;
        self.media.iter().any(|media| media.id == id).then_some(id)
    }
    /// Put the resolved key on playback and settle the fade, so the first frame does not fade in.
    pub(in crate::app) fn settle_background(&mut self) {
        let key = self.current_resolution().key;
        with_shared(&self.shared, |shared| {
            let Some(live) = shared.live.as_mut() else {
                return;
            };
            live.set_background(key);
            let output = live.output();
            shared.fade = settled_output(output, Instant::now());
        });
    }
    /// A changed background crossfades like a slide change. The same key does nothing.
    pub(in crate::app) fn sync_background(&mut self, ctx: &egui::Context) {
        let key = self.current_resolution().key;
        let output_id = self.output_id;
        let changed = with_shared(&self.shared, |shared| {
            let Some(live) = shared.live.as_mut() else {
                return false;
            };
            let before = live.output();
            live.set_background(key);
            let after = live.output();
            if before != after {
                retarget(shared, after);
                true
            } else {
                false
            }
        });
        if changed {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
    }
    /// Output pixels for placement. A missing or zero size is a 16:9 stand-in, so Original
    /// still occupies the same fraction of the preview as it would on that frame.
    pub(in crate::app) fn output_aspect(&self) -> f32 {
        let [width, height] = self.output_frame_px();
        width as f32 / height as f32
    }

    pub(in crate::app) fn output_frame_px(&self) -> [u32; 2] {
        with_shared(&self.shared, |shared| shared.output_size)
            .filter(|size| size[0] > 0 && size[1] > 0)
            .unwrap_or([1920, 1080])
    }

    pub(in crate::app) fn encaixe_of_media(&self, id: MediaId) -> (patmos_core::Encaixe, [u32; 2]) {
        let Some(media) = self.media.iter().find(|media| media.id == id) else {
            return (patmos_core::Encaixe::Fit, [0, 0]);
        };
        let pixels = match (media.width, media.height) {
            (Some(width), Some(height)) if width > 0 && height > 0 => [width, height],
            _ => [0, 0],
        };
        (media.encaixe, pixels)
    }

    pub(in crate::app) fn encaixe_of_key(
        &self,
        key: patmos_core::BackgroundKey,
    ) -> (patmos_core::Encaixe, [u32; 2]) {
        crate::background::media_id_from_key(key)
            .map(|id| self.encaixe_of_media(id))
            .unwrap_or((patmos_core::Encaixe::Fit, [0, 0]))
    }

    pub(in crate::app) fn encaixe_of_item(&self, item: i64) -> (patmos_core::Encaixe, [u32; 2]) {
        let media = self.rows().find_map(|row| match row {
            patmos_library::RunItem::Video(video) if video.id.0 == item => Some(video.media),
            patmos_library::RunItem::Image(image) if image.id.0 == item => Some(image.media),
            _ => None,
        });
        media
            .map(|id| self.encaixe_of_media(id))
            .unwrap_or((patmos_core::Encaixe::Fit, [0, 0]))
    }

    /// Slide preview and library-style stills. A video key is its thumbnail, never a playing frame.
    pub(in crate::app) fn texture(&self, key: BackgroundKey) -> Option<&egui::TextureHandle> {
        self.shown(key, PictureWatch::SlidePreview)
    }
    /// Ao vivo. A video key is the playing frame, or black until the first one.
    pub(in crate::app) fn playing_background(
        &self,
        key: BackgroundKey,
    ) -> Option<&egui::TextureHandle> {
        self.shown(key, PictureWatch::LiveMonitor)
    }
    fn shown(&self, key: BackgroundKey, watch: PictureWatch) -> Option<&egui::TextureHandle> {
        let id = background::media_id_from_key(key);
        let is_video = id.is_some_and(|id| {
            self.media
                .iter()
                .any(|media| media.id == id && media.kind == MediaKind::Video)
        });
        let frame = id.and_then(|id| self.videos.playing_frame(id));
        let black = self.videos.stand_in();
        let still = if is_video {
            id.and_then(|id| {
                self.decoded
                    .get(id)
                    .or_else(|| self.thumb_textures.get(&id))
            })
        } else {
            background::lookup_texture(key, self.background.flag.as_ref(), |id| {
                self.decoded.get(id)
            })
        };
        background::shown_picture(watch, is_video, frame, black, still)
    }
    pub(in crate::app) fn background_snapshot(&self) -> BackgroundSnapshot {
        let owned = |(id, texture): (MediaId, &egui::TextureHandle)| (id, texture.clone());
        BackgroundSnapshot {
            flag: self.background.flag.clone(),
            media: self.decoded.iter().map(owned).collect(),
            video_ids: self.video_ids().collect(),
            frames: self.videos.frame_textures().map(owned).collect(),
            black: self.videos.stand_in().cloned(),
            fits: self.media_fits().collect(),
            item_media: self.item_media().collect(),
        }
    }
    /// True while `snapshot` is the one [`Self::background_snapshot`] would build. Runs every
    /// frame, so it compares in place.
    pub(in crate::app) fn is_background_snapshot(&self, snapshot: &BackgroundSnapshot) -> bool {
        let BackgroundSnapshot {
            flag,
            media,
            video_ids,
            frames,
            black,
            fits,
            item_media,
        } = snapshot;
        fn borrowed(
            textures: &[(MediaId, egui::TextureHandle)],
        ) -> impl Iterator<Item = (MediaId, &egui::TextureHandle)> {
            textures.iter().map(|(id, texture)| (*id, texture))
        }
        flag.as_ref() == self.background.flag.as_ref()
            && black.as_ref() == self.videos.stand_in()
            && borrowed(media).eq(self.decoded.iter())
            && borrowed(frames).eq(self.videos.frame_textures())
            && video_ids.iter().copied().eq(self.video_ids())
            && fits.iter().copied().eq(self.media_fits())
            && item_media.iter().copied().eq(self.item_media())
    }
    fn video_ids(&self) -> impl Iterator<Item = MediaId> {
        self.media
            .iter()
            .filter(|media| media.kind == MediaKind::Video)
            .map(|media| media.id)
    }
    /// Encaixe and stored pixel size of each media file. A missing size is `[0, 0]`.
    fn media_fits(&self) -> impl Iterator<Item = (MediaId, patmos_core::Encaixe, [u32; 2])> {
        self.media.iter().map(|media| {
            let pixels = match (media.width, media.height) {
                (Some(width), Some(height)) if width > 0 && height > 0 => [width, height],
                _ => [0, 0],
            };
            (media.id, media.encaixe, pixels)
        })
    }
    /// The media file each live video or image item paints.
    fn item_media(&self) -> impl Iterator<Item = (i64, MediaId)> {
        self.items.iter().filter_map(|item| {
            let media = match item {
                patmos_library::RunItem::Video(video) => video.media,
                patmos_library::RunItem::Image(image) => image.media,
                _ => return None,
            };
            Some((item.id().0, media))
        })
    }
    /// Media ids the current picture or the running fade still needs.
    fn active_media_ids(&self) -> Vec<MediaId> {
        let mut ids = Vec::new();
        if let Some(id) = background::media_id_from_key(self.current_resolution().key) {
            ids.push(id);
        }
        if self.preview_mode
            && let Some(id) =
                background::media_id_from_key(self.resolution_for(self.selection_item()).key)
        {
            ids.push(id);
        }
        let fade_ids = with_shared(&self.shared, |shared| {
            let mut found = Vec::new();
            for state in [&shared.fade.from, &shared.fade.to] {
                if let OutputState::Show {
                    background: Some(key),
                    ..
                } = state
                    && let Some(id) = background::media_id_from_key(*key)
                {
                    found.push(id);
                }
            }
            found
        });
        ids.extend(fade_ids);
        if let Some(id) = self.template_preview_image() {
            ids.push(id);
        }
        ids.extend(self.deck_image_ids());
        ids.extend(self.background_preview_still());
        ids
    }
    /// The live deck image, its neighbours, and a previewed deck image.
    ///
    /// The fade's deck images stay too, so a transition does not drop the texture it is leaving.
    pub(in crate::app) fn deck_image_ids(&self) -> Vec<MediaId> {
        let mut ids = Vec::new();
        if self.preview_mode
            && let Some(deck) = self.selected_deck_or_image()
            && let Some(index) = self.preview.as_ref().and_then(|slide| slide.row)
            && let Some(id) = deck.images.get(index).copied()
        {
            ids.push(id);
        }
        let live = with_shared(&self.shared, |shared| {
            let mut found = Vec::new();
            if let Some(super::live::Live::Deck(deck)) = &shared.live {
                found.extend(deck.prefetch());
            }
            for state in [&shared.fade.from, &shared.fade.to] {
                if let OutputState::DeckImage { key, .. } = state
                    && let Some(id) = background::media_id_from_key(*key)
                {
                    found.push(id);
                }
            }
            found
        });
        ids.extend(live);
        ids
    }
    pub(in crate::app) fn pump_backgrounds(&mut self, ctx: &egui::Context) {
        for id in self.active_media_ids() {
            self.decoded.touch(id);
        }
        let mut received = false;
        for done in self.background_pump.poll() {
            if !self.media.iter().any(|media| media.id == done.id) {
                continue;
            }
            received = true;
            match done.picture {
                Some(Picture::OnGpu(picture)) => {
                    self.waiting_stills.add(ctx, done.id, picture);
                }
                Some(Picture::Image(image)) => {
                    let texture = ctx.load_texture(
                        format!("background-{}", done.id.0),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.background_failed.remove(&done.id);
                    self.decoded.insert(done.id, texture);
                }
                None => {
                    self.background_failed.insert(done.id);
                }
            }
        }
        if let Some(gpu) = &self.gpu
            && !self.waiting_stills.is_empty()
        {
            for (id, texture) in self.waiting_stills.ready(gpu) {
                if self.media.iter().any(|media| media.id == id) {
                    self.background_failed.remove(&id);
                    self.decoded.insert(id, texture);
                }
                received = true;
            }
            ctx.request_repaint();
        }
        self.request_backgrounds(ctx);
        if received {
            ctx.request_repaint();
            ctx.request_repaint_of(self.output_id);
        }
    }
    /// Decode any shown image that is not cached yet. A failed id is left alone.
    pub(in crate::app) fn request_backgrounds(&mut self, ctx: &egui::Context) {
        let wanted = self.active_media_ids();
        for id in wanted {
            self.decoded.touch(id);
            if self.decoded.get(id).is_some()
                || self.waiting_stills.contains(id)
                || self.background_failed.contains(&id)
            {
                continue;
            }
            let Some(path) = self.background_decode_path(id) else {
                continue;
            };
            let gpu = self.gpu.as_ref().map(Uploader::new);
            if !self.background_pump.request(id, &path, gpu) {
                self.background_failed.insert(id);
            }
        }
        if self.background_pump.is_pending() {
            ctx.request_repaint_after(Duration::from_millis(32));
            ctx.request_repaint_of(self.output_id);
        }
    }
    /// An image is the file itself. A video is its probed thumbnail, once the probe worker
    /// has it. Runs every frame: memory only, no library lock and no file system call.
    fn background_decode_path(&self, id: MediaId) -> Option<std::path::PathBuf> {
        let media = self.media.iter().find(|media| media.id == id)?;
        match media.kind {
            MediaKind::Image => Some(media.path.clone()),
            MediaKind::Video => self.videos.thumbnail(id).map(std::path::Path::to_path_buf),
        }
    }
}
impl Background {
    pub fn new(ctx: &egui::Context, decoded: (Option<egui::ColorImage>, Option<String>)) -> Self {
        let (flag_image, error) = decoded;
        if let Some(error) = &error {
            log::warn!("{error}");
        }
        let flag = flag_image
            .map(|image| ctx.load_texture("background-file", image, egui::TextureOptions::LINEAR));
        let flag_given = flag.is_some() || error.is_some();
        Self {
            flag,
            error,
            flag_given,
        }
    }
}

/// Decode `--background` before the first frame.
///
/// No path means no file and no error. A missing, unreadable or oversized file is an error and
/// no image; black is used instead, and the error is shown on the status line.
pub fn decode_background(
    tr: &Tr,
    path: Option<&Path>,
) -> (Option<egui::ColorImage>, Option<String>) {
    let Some(path) = path else {
        return (None, None);
    };
    match load_image(tr, path) {
        Ok(image) => (Some(image), None),
        Err(error) => (None, Some(error)),
    }
}

fn load_image(tr: &Tr, path: &Path) -> Result<egui::ColorImage, String> {
    match background::decode_background_file(path) {
        Ok(decoded) => Ok(egui::ColorImage::from_rgba_unmultiplied(
            [decoded.width as usize, decoded.height as usize],
            &decoded.rgba,
        )),
        Err(background::BackgroundDecodeError::TooLarge { width, height }) => Err(tr.t_args(
            "background-too-large",
            &[
                ("path", path.display().to_string()),
                ("width", width.to_string()),
                ("height", height.to_string()),
            ],
        )),
        Err(background::BackgroundDecodeError::Failed(error)) => {
            Err(background_error(tr, path, &error))
        }
    }
}

fn background_error(tr: &Tr, path: &Path, err: &impl std::fmt::Display) -> String {
    log::warn!("background {}: {err}", path.display());
    tr.t_args("background-error", &[("path", path.display().to_string())])
}
