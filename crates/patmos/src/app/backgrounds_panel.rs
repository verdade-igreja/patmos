//! The backgrounds panel under the live monitor and the player behind
//! "Pré-visualizar". What the panel draws is `view/backgrounds.rs`.
//!
//! A pick sets the override of the background chain, "use for all" (D4): the chain itself is
//! unchanged, and the item, run-order and template backgrounds keep their own entries. A second
//! click on the chosen one gives the override back, so the chain decides again. The preview
//! player opens a second decoder of its own, looping and silent, and never touches the output.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui;
use patmos_library::{Media, MediaId, MediaKind, Playlist, PlaylistId};
use patmos_video::{AudioOutput, Video, VideoError, VideoOptions};

use crate::i18n::Tr;

use super::ui_state::BackgroundTab;
use super::view::{self, BackgroundsTab};
use super::{Action, Flag, PatmosApp, Swatch, lock_library};

/// The player does not need more than this: it fits a window panel.
const PREVIEW_RENDER: [u32; 2] = [1280, 720];

/// The playlists and who is in each, in the order they were added. Read again when the library
/// panel changes a membership or the media list changes size.
#[derive(Default)]
pub(in crate::app) struct BackgroundLists {
    playlists: Vec<Playlist>,
    members: HashMap<PlaylistId, Vec<MediaId>>,
    /// Media count the lists were read for.
    seen: Option<usize>,
}

impl BackgroundLists {
    /// Whether `media` is in any playlist.
    fn holds(&self, media: MediaId) -> bool {
        self.members.values().any(|list| list.contains(&media))
    }
}

enum Opened {
    Opening(Receiver<Result<Video, VideoError>>),
    Playing(Video),
    /// An image: no player, the picture's own texture.
    Still,
}

/// The open player: which video, and the latest frame it decoded.
pub(in crate::app) struct BackgroundPreview {
    media: MediaId,
    name: String,
    opened: Opened,
    texture: Option<egui::TextureHandle>,
}

/// One thumbnail, copied out of the application.
struct TileData {
    key: i64,
    name: String,
    swatch: Swatch,
    video: bool,
    pixels: Option<[u32; 2]>,
}

/// The panel, copied out of the application so the view can borrow it.
pub(in crate::app) struct BackgroundsData {
    playlists: Vec<String>,
    playlist: usize,
    tab: BackgroundsTab,
    tiles: Vec<TileData>,
    chosen: Option<i64>,
    encaixe: Option<patmos_core::Encaixe>,
    hidden: bool,
    selected: Vec<i64>,
}

/// The media of `kind` among `members`, in the playlist's order. A member the library no longer
/// lists is left out.
pub(in crate::app) fn files_of(
    media: &[Media],
    members: &[MediaId],
    kind: MediaKind,
) -> Vec<MediaId> {
    members
        .iter()
        .copied()
        .filter(|id| media.iter().any(|file| file.id == *id && file.kind == kind))
        .collect()
}

pub(in crate::app) fn shared_encaixe(app: &PatmosApp) -> Option<patmos_core::Encaixe> {
    let mut modes = app.media_pick.ids.iter().filter_map(|id| {
        app.media
            .iter()
            .find(|media| media.id == *id)
            .map(|media| media.encaixe)
    });
    let first = modes.next()?;
    modes.all(|mode| mode == first).then_some(first)
}

/// The index of the playlist saved as open, or the first ("Fundos") when it is none or gone.
pub(in crate::app) fn open_playlist(playlists: &[Playlist], saved: Option<i64>) -> usize {
    saved
        .and_then(|id| playlists.iter().position(|list| list.id.0 == id))
        .unwrap_or(0)
}

/// The name a playlist shows: the built-in one ("Fundos" in the database) is translated.
pub(in crate::app) fn playlist_label(tr: &Tr, list: &Playlist) -> String {
    if list.builtin {
        tr.t("playlist-builtin")
    } else {
        list.name.clone()
    }
}

fn kind_of(tab: BackgroundsTab) -> MediaKind {
    match tab {
        BackgroundsTab::Images => MediaKind::Image,
        BackgroundsTab::Videos => MediaKind::Video,
    }
}

impl BackgroundsData {
    pub(in crate::app) fn tiles(&self) -> Vec<view::BackgroundTile<'_>> {
        self.tiles
            .iter()
            .map(|tile| view::BackgroundTile {
                key: tile.key,
                name: &tile.name,
                swatch: match &tile.swatch {
                    Swatch::Image(texture) => view::RunSwatch::Image(texture),
                    Swatch::Film => view::RunSwatch::Film,
                    Swatch::Pending => view::RunSwatch::Pending,
                },
                video: tile.video,
                pixels: tile.pixels,
            })
            .collect()
    }

    pub(in crate::app) fn state<'a>(
        &'a self,
        tiles: &'a [view::BackgroundTile<'a>],
    ) -> view::BackgroundsState<'a> {
        view::BackgroundsState {
            playlists: &self.playlists,
            playlist: self.playlist,
            tab: self.tab,
            tiles,
            chosen: self.chosen,
            hidden: self.hidden,
            selected: &self.selected,
            enabled: true,
            encaixe: self.encaixe,
        }
    }
}

impl PatmosApp {
    /// Reads the playlists and their members again.
    pub(in crate::app) fn refresh_background_lists(&mut self) {
        let library = lock_library(&self.library);
        let playlists = library.playlists().unwrap_or_else(|err| {
            log::warn!("playlists: {err}");
            Vec::new()
        });
        let mut members = HashMap::new();
        for list in &playlists {
            let ids = library
                .playlist_media(list.id, None)
                .map(|files| files.into_iter().map(|file| file.id).collect())
                .unwrap_or_default();
            members.insert(list.id, ids);
        }
        drop(library);
        self.bg_lists = BackgroundLists {
            playlists,
            members,
            seen: Some(self.media.len()),
        };
    }

    /// The panel's data for this frame. The lists are read again when the media list changed.
    pub(in crate::app) fn backgrounds_data(&mut self) -> BackgroundsData {
        if self.bg_lists.seen != Some(self.media.len()) {
            self.refresh_background_lists();
        }
        let lists = &self.bg_lists;
        let playlist = open_playlist(&lists.playlists, self.ui.state.bg_playlist);
        let tab = match self.ui.state.bg_tab {
            BackgroundTab::Image => BackgroundsTab::Images,
            BackgroundTab::Video => BackgroundsTab::Videos,
        };
        let members = lists
            .playlists
            .get(playlist)
            .and_then(|list| lists.members.get(&list.id))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let tiles = files_of(&self.media, members, kind_of(tab))
            .into_iter()
            .filter_map(|id| {
                let media = self.media.iter().find(|media| media.id == id)?;
                Some(TileData {
                    key: id.0,
                    name: media.name.clone(),
                    swatch: self.swatch_for(id),
                    video: media.kind == MediaKind::Video,
                    pixels: match (media.width, media.height) {
                        (Some(width), Some(height)) if width > 0 && height > 0 => {
                            Some([width, height])
                        }
                        _ => None,
                    },
                })
            })
            .collect();
        BackgroundsData {
            playlists: lists
                .playlists
                .iter()
                .map(|list| playlist_label(&self.tr, list))
                .collect(),
            playlist,
            tab,
            tiles,
            chosen: self.background_override.map(|id| id.0),
            encaixe: shared_encaixe(self),
            hidden: super::with_shared(&self.shared, |shared| {
                shared.live.as_ref().is_some_and(|live| {
                    let clear = live.clear();
                    clear.black || clear.background
                })
            }),
            selected: if self.media_list
                == Some(super::MediaList::Backgrounds(self.ui.state.bg_tab))
            {
                self.media_pick.ids.iter().map(|id| id.0).collect()
            } else {
                Vec::new()
            },
        }
    }

    pub(in crate::app) fn apply_background_intents(
        &mut self,
        intents: Vec<view::BackgroundsIntent>,
        actions: &mut Vec<Action>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            match intent {
                view::BackgroundsIntent::ToggleFold => self.toggle_flag(Flag::Fundos),
                view::BackgroundsIntent::Playlist(index) => {
                    if let Some(list) = self.bg_lists.playlists.get(index) {
                        self.ui.state.bg_playlist = Some(list.id.0);
                    }
                }
                view::BackgroundsIntent::Tab(tab) => {
                    self.ui.state.bg_tab = match tab {
                        BackgroundsTab::Images => BackgroundTab::Image,
                        BackgroundsTab::Videos => BackgroundTab::Video,
                    };
                }
                view::BackgroundsIntent::Select { gesture, .. } => self.pick_background(gesture),
                view::BackgroundsIntent::Press { key, double } => {
                    self.press_background(key, double, actions);
                }
                view::BackgroundsIntent::Publish(key) => {
                    actions.push(Action::SetBackgroundOverride(Some(MediaId(key))));
                }
                view::BackgroundsIntent::Unpublish => {
                    actions.push(Action::SetBackgroundOverride(None));
                }
                view::BackgroundsIntent::SetEncaixe(mode) => {
                    if !self.media_pick.ids.is_empty() {
                        self.write_encaixe(mode, ctx);
                    }
                }
                view::BackgroundsIntent::Preview(key) => {
                    self.open_background_preview(MediaId(key), ctx)
                }
            }
        }
        self.release_closed_media_list();
    }

    pub(in crate::app) fn select_all_media(&mut self) {
        let deck = self.selection_item().and_then(|id| {
            self.items.iter().find_map(|item| match item {
                patmos_library::RunItem::Deck(deck) if item.id() == id => {
                    Some((id.0, deck.images.clone()))
                }
                _ => None,
            })
        });
        let (list, scope) = if let Some((id, images)) = deck {
            (images, super::MediaList::Deck(id))
        } else if super::library_panel::library_topic(self.floating.topic())
            == Some(super::view::RunLibrary::Media)
        {
            (
                self.media.iter().map(|media| media.id).collect(),
                super::MediaList::Library,
            )
        } else {
            let playlist = open_playlist(&self.bg_lists.playlists, self.ui.state.bg_playlist);
            let kind = match self.ui.state.bg_tab {
                BackgroundTab::Image => MediaKind::Image,
                BackgroundTab::Video => MediaKind::Video,
            };
            let members = self
                .bg_lists
                .playlists
                .get(playlist)
                .and_then(|list| self.bg_lists.members.get(&list.id))
                .cloned()
                .unwrap_or_default();
            (
                files_of(&self.media, &members, kind),
                super::MediaList::Backgrounds(self.ui.state.bg_tab),
            )
        };
        if list.is_empty() {
            return;
        }
        self.choose_media(&list, patmos_core::Gesture::All, scope);
    }

    fn pick_background(&mut self, gesture: patmos_core::Gesture<i64>) {
        let playlist = open_playlist(&self.bg_lists.playlists, self.ui.state.bg_playlist);
        let tab = match self.ui.state.bg_tab {
            BackgroundTab::Image => BackgroundsTab::Images,
            BackgroundTab::Video => BackgroundsTab::Videos,
        };
        let members = self
            .bg_lists
            .playlists
            .get(playlist)
            .and_then(|list| self.bg_lists.members.get(&list.id))
            .cloned()
            .unwrap_or_default();
        let list = files_of(&self.media, &members, kind_of(tab));
        self.choose_media(
            &list,
            super::gesture_media(gesture),
            super::MediaList::Backgrounds(self.ui.state.bg_tab),
        );
    }

    /// A plain click or double click on a tile, through the centre's on-air rule: switch off, a
    /// click selects and a double click puts it on air; switch on, a click puts it on air. Going
    /// on air also selects it. While a recording is open, nothing goes on air.
    fn press_background(&mut self, key: i64, double: bool, actions: &mut Vec<Action>) {
        let gesture = if double {
            view::Gesture::DoubleClick
        } else {
            view::Gesture::Click
        };
        let live = self.background_override == Some(MediaId(key));
        let Some(act) = view::on_air(gesture, !self.preview_mode, live) else {
            return;
        };
        let go_live = act == view::Act::GoLive;
        if !super::recording::pointer_allowed(self.recording.is_some(), self.preview_mode, go_live)
        {
            return;
        }
        self.pick_background(patmos_core::Gesture::Click(key));
        if go_live {
            actions.push(Action::SetBackgroundOverride(Some(MediaId(key))));
        }
    }

    /// A file taken out of its last playlist stops being the chosen background (R4b). Called
    /// after a membership changed and the lists were read again.
    pub(in crate::app) fn clear_orphaned_background(&mut self, media: MediaId) {
        if self.background_override == Some(media) && !self.bg_lists.holds(media) {
            self.bg_orphaned = Some(media);
        }
    }

    /// Gives the override back when [`Self::clear_orphaned_background`] asked for it.
    pub(in crate::app) fn settle_orphaned_background(&mut self, ctx: &egui::Context) {
        if let Some(media) = self.bg_orphaned.take()
            && self.background_override == Some(media)
        {
            self.set_background_override(None, ctx);
        }
    }

    /// Opens the sheet on an image or a video, replacing one that is open.
    fn open_background_preview(&mut self, media: MediaId, ctx: &egui::Context) {
        let Some(file) = self.media.iter().find(|file| file.id == media) else {
            return;
        };
        let path = file.path.clone();
        let name = file.name.clone();
        if file.kind == MediaKind::Image {
            self.bg_preview = Some(BackgroundPreview {
                media,
                name,
                opened: Opened::Still,
                texture: None,
            });
            return;
        }
        let (tx, rx) = mpsc::channel();
        let wake_ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-bg-preview".to_owned())
            .spawn(move || {
                let wake_ctx = wake_ctx;
                let opened = Video::open(
                    &path,
                    VideoOptions {
                        looping: true,
                        silent: true,
                        volume: 0.0,
                        audio: AudioOutput::Null,
                        max_render: PREVIEW_RENDER,
                        paused: false,
                    },
                    Box::new({
                        let ctx = wake_ctx.clone();
                        move || ctx.request_repaint_of(egui::ViewportId::ROOT)
                    }),
                );
                let _ = tx.send(opened);
                wake_ctx.request_repaint_of(egui::ViewportId::ROOT);
            });
        match spawned {
            Ok(_) => {
                self.bg_preview = Some(BackgroundPreview {
                    media,
                    name,
                    opened: Opened::Opening(rx),
                    texture: None,
                });
            }
            Err(err) => {
                log::warn!("could not open the background preview: {err}");
                self.notice = Some(self.tr.t_args("bg-preview-failed", &[("name", name)]));
            }
        }
    }

    pub(in crate::app) fn close_background_preview(&mut self) {
        self.bg_preview = None;
    }

    /// Takes the opened video, uploads its newest frame, and closes the player when its file
    /// left the library or failed to open.
    pub(in crate::app) fn pump_background_preview(&mut self, ctx: &egui::Context) {
        let Some(preview) = self.bg_preview.as_mut() else {
            return;
        };
        if !self.media.iter().any(|file| file.id == preview.media) {
            self.bg_preview = None;
            return;
        }
        if let Opened::Opening(rx) = &preview.opened {
            match rx.try_recv() {
                Ok(Ok(video)) => preview.opened = Opened::Playing(video),
                Ok(Err(err)) => {
                    log::warn!("background preview {}: {err}", preview.name);
                    let name = preview.name.clone();
                    self.bg_preview = None;
                    self.notice = Some(self.tr.t_args("bg-preview-failed", &[("name", name)]));
                    return;
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(32));
                }
                Err(TryRecvError::Disconnected) => {
                    let name = preview.name.clone();
                    self.bg_preview = None;
                    self.notice = Some(self.tr.t_args("bg-preview-failed", &[("name", name)]));
                    return;
                }
            }
        }
        if let Opened::Playing(video) = &preview.opened {
            if let Some(frame) = video.take_frame() {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [frame.size[0] as usize, frame.size[1] as usize],
                    &frame.rgba,
                );
                match preview.texture.as_mut() {
                    Some(texture) => texture.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        preview.texture = Some(ctx.load_texture(
                            "background-preview",
                            image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
                video.recycle(frame);
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    /// The player's title and frame, borrowed for the view.
    pub(in crate::app) fn background_preview_state<'a>(
        &'a self,
        sample: &'a str,
    ) -> Option<view::PreviewState<'a>> {
        self.bg_preview.as_ref().map(|preview| view::PreviewState {
            title: &preview.name,
            frame: match preview.opened {
                Opened::Still => self
                    .texture(crate::background::media_background_key(preview.media))
                    .or_else(|| self.thumb_textures.get(&preview.media)),
                _ => preview.texture.as_ref(),
            },
            sample,
        })
    }

    /// The image the open preview sheet shows, which must stay decoded.
    pub(in crate::app) fn background_preview_still(&self) -> Option<MediaId> {
        self.bg_preview
            .as_ref()
            .filter(|preview| matches!(preview.opened, Opened::Still))
            .map(|preview| preview.media)
    }

    /// The name of the library file the chain puts behind the live picture, for the row
    /// under Programa. `None` for the built-in black or the `--background` file.
    pub(in crate::app) fn live_background_name(&self) -> Option<String> {
        let id = crate::background::media_id_from_key(self.current_resolution().key)?;
        self.media
            .iter()
            .find(|media| media.id == id)
            .map(|media| media.name.clone())
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    fn file(id: i64, kind: MediaKind) -> Media {
        Media {
            id: MediaId(id),
            kind,
            name: format!("m{id}"),
            path: std::path::PathBuf::new(),
            width: None,
            height: None,
            duration_ms: None,
            sha256: String::new(),
            encaixe: patmos_library::Encaixe::Fit,
        }
    }

    fn list(id: i64, name: &str) -> Playlist {
        Playlist {
            id: PlaylistId(id),
            name: name.to_owned(),
            position: id,
            builtin: false,
        }
    }

    #[test]
    fn a_tab_lists_only_its_kind_in_the_playlists_order() {
        let media = [
            file(1, MediaKind::Image),
            file(2, MediaKind::Video),
            file(3, MediaKind::Image),
        ];
        let members = [MediaId(3), MediaId(2), MediaId(1), MediaId(9)];
        assert_eq!(
            files_of(&media, &members, MediaKind::Image),
            [MediaId(3), MediaId(1)],
            "order kept, the gone one left out"
        );
        assert_eq!(files_of(&media, &members, MediaKind::Video), [MediaId(2)]);
        assert!(files_of(&media, &[], MediaKind::Image).is_empty());
    }

    #[test]
    fn the_saved_playlist_opens_and_a_gone_one_falls_back_to_the_first() {
        let lists = [list(1, "Fundos"), list(5, "Domingo")];
        assert_eq!(open_playlist(&lists, None), 0);
        assert_eq!(open_playlist(&lists, Some(5)), 1);
        assert_eq!(open_playlist(&lists, Some(99)), 0);
        assert_eq!(open_playlist(&[], Some(5)), 0);
    }

    struct Fixture {
        _dir: tempfile::TempDir,
        app: PatmosApp,
        images: [MediaId; 2],
        domingo: PlaylistId,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library = Library::open(&dir.path().join("patmos.db")).expect("library");
        let mut images = Vec::new();
        for (name, shade) in [("a.png", 30u8), ("b.png", 90u8)] {
            let path = dir.path().join(name);
            image::RgbImage::from_pixel(32, 18, image::Rgb([shade, 40, 80]))
                .save(&path)
                .expect("png");
            images.push(library.import_media(&path).expect("media"));
        }
        let fundos = library.playlists().expect("lists")[0].id;
        let domingo = library.add_playlist("Domingo").expect("playlist");
        library.add_to_playlist(fundos, images[0]).expect("member");
        library.add_to_playlist(domingo, images[0]).expect("member");
        library.add_to_playlist(domingo, images[1]).expect("member");
        let (mut app, _) = app_on(library);
        app.media = lock_library(&app.library).media().expect("media");
        Fixture {
            _dir: dir,
            app,
            images: [images[0], images[1]],
            domingo,
        }
    }

    #[test]
    fn the_panel_filters_by_playlist_and_tab() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let data = app.backgrounds_data();
        assert_eq!(data.playlists, ["Fundos", "Domingo"]);
        assert_eq!(data.playlist, 0, "Fundos opens first");
        assert_eq!(data.tiles.len(), 1);
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(1)],
            &mut actions,
            &ctx,
        );
        assert_eq!(app.ui.state.bg_playlist, Some(fixture.domingo.0));
        assert_eq!(app.backgrounds_data().tiles.len(), 2);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Tab(BackgroundsTab::Videos)],
            &mut actions,
            &ctx,
        );
        assert_eq!(app.ui.state.bg_tab, BackgroundTab::Video);
        assert!(app.backgrounds_data().tiles.is_empty(), "no video in it");
        assert!(actions.is_empty(), "browsing changes nothing on air");
    }

    #[test]
    fn a_tile_goes_on_air_by_the_centres_rule() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let press = |app: &mut PatmosApp, key: MediaId, double: bool| {
            let mut actions = Vec::new();
            app.apply_background_intents(
                vec![view::BackgroundsIntent::Press { key: key.0, double }],
                &mut actions,
                &ctx,
            );
            actions
        };
        let on_air = |actions: &[Action], key: MediaId| matches!(actions, [Action::SetBackgroundOverride(Some(id))] if *id == key);
        let _ = app.backgrounds_data();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(1)],
            &mut Vec::new(),
            &ctx,
        );

        // Switch off: a click selects, a double click goes on air.
        app.preview_mode = true;
        assert!(press(app, first, false).is_empty());
        assert_eq!(app.media_pick.ids, [first]);
        assert_eq!(app.backgrounds_data().selected, [first.0]);
        assert!(on_air(&press(app, first, true), first));
        app.set_background_override(Some(first), &ctx);
        assert!(
            on_air(&press(app, first, true), first),
            "off: a double click goes again"
        );

        // Switch on: a click goes on air and selects; a double click on the live one does nothing.
        app.preview_mode = false;
        assert!(on_air(&press(app, second, false), second));
        assert_eq!(app.media_pick.ids, [second]);
        app.set_background_override(Some(second), &ctx);
        assert!(press(app, second, true).is_empty());

        // Ctrl/Cmd- and Shift-click only change the selection.
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![
                view::BackgroundsIntent::Select {
                    key: first.0,
                    gesture: patmos_core::Gesture::Toggle(first.0),
                },
                view::BackgroundsIntent::Select {
                    key: second.0,
                    gesture: patmos_core::Gesture::Range(second.0),
                },
            ],
            &mut actions,
            &ctx,
        );
        assert!(actions.is_empty());

        // While a recording is open, a gesture that would go on air changes nothing.
        let song = lock_library(&app.library)
            .add_song(&crate::operator::sample_song())
            .expect("song");
        let item = lock_library(&app.library)
            .add_item(app.event.id, song)
            .expect("song item");
        app.reload_items().expect("items");
        app.select_item(item);
        app.open_recording();
        assert!(app.recording.is_some());
        let before = app.media_pick.ids.clone();
        assert!(press(app, first, false).is_empty());
        assert_eq!(app.media_pick.ids, before, "the click changed nothing");
        app.preview_mode = true;
        assert!(press(app, first, true).is_empty());
        assert!(press(app, first, false).is_empty());
        assert_eq!(app.media_pick.ids, [first], "off: a click still selects");
    }

    #[test]
    fn the_strip_knows_when_the_chosen_background_is_not_seen() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        assert!(!app.backgrounds_data().hidden, "nothing live hides nothing");
    }

    #[test]
    fn folding_the_strip_flips_the_flag_and_a_second_fold_brings_it_back() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        assert!(app.ui.state.visibility.fundos);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::ToggleFold],
            &mut actions,
            &ctx,
        );
        assert!(!app.ui.state.visibility.fundos);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::ToggleFold],
            &mut actions,
            &ctx,
        );
        assert!(app.ui.state.visibility.fundos);
    }

    #[test]
    fn a_pick_sets_the_override_and_the_chosen_one_gives_it_back() {
        let mut fixture = fixture();
        let [first, _] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Publish(first.0)],
            &mut actions,
            &ctx,
        );
        assert!(matches!(
            actions.as_slice(),
            [Action::SetBackgroundOverride(Some(id))] if *id == first
        ));
        // The chain: the override wins over the item's own background.
        app.set_background_override(Some(first), &ctx);
        assert_eq!(app.backgrounds_data().chosen, Some(first.0));
        let mut again = Vec::new();
        app.apply_background_intents(vec![view::BackgroundsIntent::Unpublish], &mut again, &ctx);
        assert!(matches!(
            again.as_slice(),
            [Action::SetBackgroundOverride(None)]
        ));
        assert_eq!(
            app.current_resolution().key,
            crate::background::media_background_key(first)
        );
    }

    #[test]
    fn a_pick_changes_the_resolved_key_as_the_chain_says() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let none = app.current_resolution().key;
        app.set_background_override(Some(second), &ctx);
        let picked = app.current_resolution().key;
        assert_eq!(picked, crate::background::media_background_key(second));
        assert_ne!(picked, none);
        app.set_background_override(Some(first), &ctx);
        assert_eq!(
            app.current_resolution().key,
            crate::background::media_background_key(first)
        );
        app.set_background_override(None, &ctx);
        assert_eq!(
            app.current_resolution().key,
            none,
            "the chain decides again"
        );
    }

    #[test]
    fn taking_the_chosen_file_out_of_its_last_playlist_clears_the_choice() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let domingo = fixture.domingo;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.set_background_override(Some(second), &ctx);
        app.refresh_background_lists();
        // `second` is in Domingo only.
        lock_library(&app.library)
            .remove_from_playlist(domingo, second)
            .expect("remove");
        app.refresh_background_lists();
        app.clear_orphaned_background(second);
        app.settle_orphaned_background(&ctx);
        assert_eq!(app.background_override, None);
        // A file that is still in another playlist keeps the choice.
        app.set_background_override(Some(first), &ctx);
        lock_library(&app.library)
            .remove_from_playlist(domingo, first)
            .expect("remove");
        app.refresh_background_lists();
        app.clear_orphaned_background(first);
        app.settle_orphaned_background(&ctx);
        assert_eq!(app.background_override, Some(first), "still in Fundos");
    }

    #[test]
    fn the_preview_never_touches_the_output() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let before = app.current_resolution().key;
        let live = app.live;
        let output = crate::app::with_shared(&app.shared, |shared| shared.fade.to.clone());
        // An image opens the sheet on its still picture; no decoder is involved.
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Preview(fixture.images[0].0)],
            &mut actions,
            &ctx,
        );
        assert_eq!(
            app.background_preview_still(),
            Some(MediaId(fixture.images[0].0))
        );
        assert!(actions.is_empty());
        assert_eq!(app.current_resolution().key, before);
        assert_eq!(app.live, live);
        assert_eq!(
            crate::app::with_shared(&app.shared, |shared| shared.fade.to.clone()),
            output
        );
        app.close_background_preview();
        app.pump_background_preview(&ctx);
        assert_eq!(app.background_override, None);
    }

    #[test]
    fn a_video_that_fails_to_open_closes_the_player_with_a_notice() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let (tx, rx) = mpsc::channel();
        app.bg_preview = Some(BackgroundPreview {
            media: fixture.images[0],
            name: "Nuvens".to_owned(),
            opened: Opened::Opening(rx),
            texture: None,
        });
        app.pump_background_preview(&ctx);
        assert!(app.bg_preview.is_some(), "still opening");
        tx.send(Err(VideoError::Timeout)).expect("send");
        app.pump_background_preview(&ctx);
        assert!(app.bg_preview.is_none());
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|text| text.contains("Nuvens"))
        );
        assert_eq!(app.background_override, None, "the output was not touched");
    }

    #[test]
    fn the_open_player_blocks_the_keys_and_escape_closes_it() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let (_tx, rx) = mpsc::channel();
        assert!(!app.commands_blocked(false, false));
        app.bg_preview = Some(BackgroundPreview {
            media: fixture.images[0],
            name: "Nuvens".to_owned(),
            opened: Opened::Opening(rx),
            texture: None,
        });
        assert!(app.commands_blocked(false, false));
        let ctx = egui::Context::default();
        let run = |events: Vec<egui::Event>, app: &mut PatmosApp| {
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| app.close_floating_on_escape(ui),
            )
            .drop_without_applying_deltas();
        };
        run(Vec::new(), app);
        assert!(app.bg_preview.is_some());
        run(
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            app,
        );
        assert!(app.bg_preview.is_none());
    }

    #[test]
    fn background_gestures_match_the_deck_and_leaving_the_tab_clears_the_set() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        let _ = app.backgrounds_data();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(1)],
            &mut actions,
            &ctx,
        );
        let select = |app: &mut PatmosApp, gesture: patmos_core::Gesture<i64>| {
            app.apply_background_intents(
                vec![view::BackgroundsIntent::Select {
                    key: match gesture {
                        patmos_core::Gesture::Click(key)
                        | patmos_core::Gesture::Toggle(key)
                        | patmos_core::Gesture::Range(key)
                        | patmos_core::Gesture::Right(key) => key,
                        patmos_core::Gesture::All => 0,
                    },
                    gesture,
                }],
                &mut Vec::new(),
                &ctx,
            );
        };
        select(app, patmos_core::Gesture::Click(first.0));
        assert_eq!(app.media_pick.ids, [first]);
        select(app, patmos_core::Gesture::Range(second.0));
        assert_eq!(app.media_pick.ids, [first, second]);
        select(app, patmos_core::Gesture::Right(first.0));
        assert_eq!(app.media_pick.ids, [first, second], "inside the set");
        select(app, patmos_core::Gesture::Right(second.0));
        assert_eq!(app.media_pick.ids, [first, second]);
        app.media_pick = patmos_core::Pick {
            ids: vec![first],
            anchor: Some(first),
        };
        select(app, patmos_core::Gesture::Right(second.0));
        assert_eq!(app.media_pick.ids, [second], "outside the set");
        lock_library(&app.library)
            .set_encaixe(first, "fill")
            .unwrap();
        lock_library(&app.library)
            .set_encaixe(second, "stretch")
            .unwrap();
        app.refresh_media().unwrap();
        select(app, patmos_core::Gesture::Click(first.0));
        select(app, patmos_core::Gesture::Toggle(second.0));
        assert_eq!(app.backgrounds_data().encaixe, None);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::SetEncaixe(
                patmos_core::Encaixe::Fit,
            )],
            &mut Vec::new(),
            &ctx,
        );
        assert!(
            app.media
                .iter()
                .all(|file| file.encaixe == patmos_library::Encaixe::Fit)
        );
        assert_eq!(
            app.backgrounds_data().encaixe,
            Some(patmos_core::Encaixe::Fit)
        );
        select(app, patmos_core::Gesture::Click(first.0));
        assert_eq!(
            app.backgrounds_data().encaixe,
            Some(patmos_core::Encaixe::Fit)
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Tab(BackgroundsTab::Videos)],
            &mut Vec::new(),
            &ctx,
        );
        assert!(app.media_pick.ids.is_empty());
    }
}
