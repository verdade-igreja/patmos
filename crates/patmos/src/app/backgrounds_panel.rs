//! The backgrounds panel under the live monitor and the player behind
//! "Pré-visualizar". What the panel draws is `view/backgrounds.rs`.
//!
//! A pick sets the override of the background chain, "use for all" (D4): the chain itself is
//! unchanged, and the item, run-order and template backgrounds keep their own entries. A second
//! click on the chosen one gives the override back, so the chain decides again. The preview
//! player opens a second decoder of its own, looping and silent, and never touches the output.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_library::{Media, MediaId, MediaKind, Playlist, PlaylistId, SongBackground, SongId};
use patmos_video::{AudioOutput, Video, VideoError, VideoOptions};

use crate::i18n::Tr;

use super::fundo_search::{colours_of_recipe, matches, wheel_place};
use super::view::{
    self, BackgroundPlace, BackgroundsFilter, BackgroundsSort, FundoTile, SettingsIntent,
};
use super::{Action, Choosing, Flag, PatmosApp, Swatch, lock_library};

/// The player does not need more than this: it fits a window panel.
const PREVIEW_RENDER: [u32; 2] = [1280, 720];

const KEY_MADE_VIDEOS: &str = "made_videos";

/// The videos exported from a fundo animado, by the digest of their bytes.
pub(in crate::app) fn made_videos(
    library: &patmos_library::Library,
) -> std::collections::HashSet<String> {
    let text = library.setting(KEY_MADE_VIDEOS).ok().flatten();
    text.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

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

pub(in crate::app) enum Opened {
    Opening(Receiver<Result<Video, VideoError>>),
    Playing(Video),
    /// An image: no player, the picture's own texture.
    Still,
}

/// The open player: a file, or a fundo animado look playing in the same sheet.
pub(in crate::app) enum BackgroundPreview {
    File {
        media: MediaId,
        name: String,
        opened: Opened,
        texture: Option<egui::TextureHandle>,
    },
    Look {
        id: u64,
        name: String,
        recipe: patmos_backdrop::Recipe,
        started: Instant,
    },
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
    filter: Option<BackgroundsFilter>,
    sort: BackgroundsSort,
    tiles: Vec<TileData>,
    chosen: Option<i64>,
    /// The song open in the centre, when it is in the run order.
    song: Option<String>,
    goes: view::BackgroundGoes,
    own: Option<i64>,
    run: Option<i64>,
    own_on_air: bool,
    own_look: Option<u64>,
    look_on_air: Option<u64>,
    can_export: bool,
    encaixe: Option<patmos_core::Encaixe>,
    hidden: bool,
    selected: Vec<i64>,
    looks: Vec<FundoTile>,
    /// Files and looks in the order of the grid.
    order: Vec<BackgroundPlace>,
    /// Saved rows choice, 1 to 4.
    rows: u8,
    /// The search field. Empty matches every name.
    search: String,
    /// A colour is chosen from the header button.
    colour_on: bool,
    /// Fundos fills the middle column.
    expanded: bool,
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

/// Where a background goes in the list: its colour when that is the order, then its name without
/// case or accents. The key settles two of the same name.
type SortKey = (u8, String, i64);

fn sort_key(
    sort: BackgroundsSort,
    name: &str,
    colours: Option<&[super::fundo_search::Colour]>,
    key: i64,
) -> SortKey {
    let place = match sort {
        BackgroundsSort::Name => 0,
        BackgroundsSort::Colour => wheel_place(colours),
    };
    (place, patmos_library::normalise(name), key)
}

/// A file the panel lists, with its name as shown.
struct Listed {
    id: MediaId,
    /// Its place in `PatmosApp::media`.
    at: usize,
    name: String,
    sort: SortKey,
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
            filter: self.filter,
            sort: self.sort,
            tiles,
            chosen: self.chosen,
            scope: view::BackgroundScope {
                song: self.song.as_deref(),
                goes: self.goes,
                own: self.own,
                run: self.run,
                own_on_air: self.own_on_air,
                own_look: self.own_look,
                look_on_air: self.look_on_air,
                can_export: self.can_export,
            },
            hidden: self.hidden,
            selected: &self.selected,
            enabled: true,
            encaixe: self.encaixe,
            looks: &self.looks,
            order: &self.order,
            rows: self.rows,
            search: &self.search,
            colour_on: self.colour_on,
            expanded: self.expanded,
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

    /// The files the open playlist, the filter and the search leave, in the order shown. A colour
    /// word finds a file by its thumbnail's colours too.
    fn listed_files(&self) -> Vec<Listed> {
        let playlist = open_playlist(&self.bg_lists.playlists, self.ui.state.bg_playlist);
        let Some(members) = self
            .bg_lists
            .playlists
            .get(playlist)
            .and_then(|list| self.bg_lists.members.get(&list.id))
        else {
            return Vec::new();
        };
        let en = self.tr.lang() == "en";
        let places: HashMap<MediaId, usize> = self
            .media
            .iter()
            .enumerate()
            .map(|(at, media)| (media.id, at))
            .collect();
        let mut files: Vec<Listed> = members
            .iter()
            .filter_map(|id| {
                let at = *places.get(id)?;
                let media = &self.media[at];
                if !self.passes_filter(media) {
                    return None;
                }
                let name = patmos_library::shown_name(media.recipe.as_deref(), &media.name, en);
                let colours = self.thumb_colours.get(id).map(Vec::as_slice);
                matches(&name, colours, &self.bg_search).then(|| Listed {
                    id: *id,
                    at,
                    sort: sort_key(self.ui.state.bg_sort, &name, colours, id.0),
                    name,
                })
            })
            .collect();
        files.sort_by(|a, b| a.sort.cmp(&b.sort));
        files
    }

    /// "Só favoritos" is a switch of expanded Fundos, and only looks can be favourites.
    fn only_favourites(&self) -> bool {
        self.bg_expanded && self.backdrop.filter() == view::FAVOURITES_FILTER
    }

    fn passes_filter(&self, media: &Media) -> bool {
        if self.only_favourites() {
            return false;
        }
        let made = media.recipe.is_some() || self.made_videos.contains(&media.sha256);
        match self.ui.state.bg_filter {
            None => true,
            Some(BackgroundsFilter::Images) => media.kind == MediaKind::Image && !made,
            Some(BackgroundsFilter::Videos) => media.kind == MediaKind::Video,
            Some(BackgroundsFilter::Made) => made,
        }
    }

    /// The fundos animados listed beside the files, with their place in the order. They are in
    /// no playlist, so they show with the first one, "Fundos".
    fn listed_looks(&mut self, playlist: usize, ctx: &egui::Context) -> Vec<(SortKey, FundoTile)> {
        let wanted = matches!(
            self.ui.state.bg_filter,
            None | Some(BackgroundsFilter::Made)
        );
        let open = self.ui.state.visibility.fundos || self.bg_expanded;
        if !wanted || !open || playlist != 0 {
            return Vec::new();
        }
        let recipes: HashMap<u64, [String; 4]> = self
            .backdrop
            .all_tiles()
            .into_iter()
            .map(|tile| (tile.id, tile.recipe.colors))
            .collect();
        let only_favourites = self.only_favourites();
        let mut looks: Vec<(SortKey, FundoTile)> = self
            .strip_looks(ctx)
            .into_iter()
            .filter(|look| look.favorite || !only_favourites)
            .filter_map(|look| {
                let colours = recipes.get(&look.id).map(colours_of_recipe);
                let colours = colours.as_deref();
                matches(&look.name, colours, &self.bg_search).then(|| {
                    let key = i64::try_from(look.id).unwrap_or(i64::MAX);
                    let sort = sort_key(self.ui.state.bg_sort, &look.name, colours, key);
                    (sort, look)
                })
            })
            .collect();
        looks.sort_by(|a, b| a.0.cmp(&b.0));
        looks
    }

    /// The panel's data for this frame. The lists are read again when the media list changed.
    pub(in crate::app) fn backgrounds_data(&mut self, ctx: &egui::Context) -> BackgroundsData {
        if self.bg_lists.seen != Some(self.media.len()) {
            self.refresh_background_lists();
        }
        let playlist = open_playlist(&self.bg_lists.playlists, self.ui.state.bg_playlist);
        self.settle_background_choice();
        let files = self.listed_files();
        self.drop_hidden_background_selection(&files);
        let (look_keys, looks): (Vec<SortKey>, Vec<FundoTile>) =
            self.listed_looks(playlist, ctx).into_iter().unzip();
        let mut order: Vec<(&SortKey, BackgroundPlace)> = files
            .iter()
            .enumerate()
            .map(|(at, file)| (&file.sort, BackgroundPlace::File(at)))
            .chain(
                look_keys
                    .iter()
                    .enumerate()
                    .map(|(at, key)| (key, BackgroundPlace::Look(at))),
            )
            .collect();
        order.sort_by(|a, b| a.0.cmp(b.0));
        let order = order.into_iter().map(|(_, place)| place).collect();
        let tiles = files
            .into_iter()
            .map(|file| {
                let media = &self.media[file.at];
                TileData {
                    key: file.id.0,
                    name: file.name,
                    swatch: self.swatch_of(media),
                    video: media.kind == MediaKind::Video,
                    pixels: match (media.width, media.height) {
                        (Some(width), Some(height)) if width > 0 && height > 0 => {
                            Some([width, height])
                        }
                        _ => None,
                    },
                }
            })
            .collect();
        let song = self.open_run_song();
        let (own, own_look) = song
            .as_ref()
            .map_or((None, None), |(item, _)| self.own_background_of(*item));
        let (on_air, look_on_air) = self
            .live
            .map_or((None, None), |item| self.own_background_of(item));
        BackgroundsData {
            playlists: self
                .bg_lists
                .playlists
                .iter()
                .map(|list| playlist_label(&self.tr, list))
                .collect(),
            playlist,
            filter: self.ui.state.bg_filter,
            sort: self.ui.state.bg_sort,
            tiles,
            looks,
            order,
            chosen: on_air.or(self.background_override).map(|id| id.0),
            goes: if let Some(choosing) = self.bg_choosing {
                match choosing {
                    Choosing::Item(_) => view::BackgroundGoes::Choosing,
                    Choosing::Song(_) => view::BackgroundGoes::ChoosingSong,
                }
            } else if own.is_some() || own_look.is_some() {
                view::BackgroundGoes::Song
            } else {
                view::BackgroundGoes::RunOrder
            },
            song: song.map(|(_, name)| name),
            own: own.map(|id| id.0),
            run: self.background_override.map(|id| id.0),
            own_on_air: on_air.is_some() || look_on_air.is_some(),
            own_look,
            look_on_air,
            can_export: self.backdrop.can_export && !self.backdrop.exporting(),
            encaixe: shared_encaixe(self),
            hidden: super::with_shared(&self.shared, |shared| {
                shared.live.as_ref().is_some_and(|live| {
                    let clear = live.clear();
                    clear.black || clear.background
                })
            }),
            selected: if self.media_list
                == Some(super::MediaList::Backgrounds(self.ui.state.bg_filter))
            {
                self.media_pick.ids.iter().map(|id| id.0).collect()
            } else {
                Vec::new()
            },
            rows: self.ui.state.visibility.fundos_rows,
            search: self.bg_search.clone(),
            colour_on: self.bg_colour.is_some(),
            expanded: self.bg_expanded,
        }
    }

    /// A file the search hides leaves the selection. The live background stays on air.
    fn drop_hidden_background_selection(&mut self, files: &[Listed]) {
        if self.media_list != Some(super::MediaList::Backgrounds(self.ui.state.bg_filter)) {
            return;
        }
        let shown: std::collections::HashSet<MediaId> = files.iter().map(|file| file.id).collect();
        self.media_pick.ids.retain(|id| shown.contains(id));
        if self
            .media_pick
            .anchor
            .is_some_and(|anchor| !shown.contains(&anchor))
        {
            self.media_pick.anchor = self.media_pick.ids.first().copied();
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
                view::BackgroundsIntent::Search(text) => {
                    self.bg_search = text;
                    self.bg_colour = None;
                }
                view::BackgroundsIntent::Colour(colour) => {
                    if self.bg_colour == Some(colour) {
                        self.bg_colour = None;
                        self.bg_search.clear();
                    } else {
                        self.bg_colour = Some(colour);
                        self.bg_search =
                            super::fundo_search::word_of(colour, self.tr.lang() == "en").to_owned();
                    }
                }
                view::BackgroundsIntent::ToggleExpand => {
                    if self.recording.is_none() && self.page.is_none() {
                        self.bg_expanded = !self.bg_expanded;
                        if self.bg_expanded && !self.ui.state.visibility.fundos {
                            self.toggle_flag(Flag::Fundos);
                        }
                    }
                }
                view::BackgroundsIntent::ToggleFold => {
                    if self.bg_expanded {
                        self.bg_expanded = false;
                    }
                    self.toggle_flag(Flag::Fundos);
                }
                view::BackgroundsIntent::Rows(rows) => {
                    self.ui.state.visibility.fundos_rows = rows.clamp(1, 4);
                }
                view::BackgroundsIntent::Playlist(index) => {
                    if let Some(list) = self.bg_lists.playlists.get(index) {
                        self.ui.state.bg_playlist = Some(list.id.0);
                    }
                }
                view::BackgroundsIntent::Filter(filter) => self.ui.state.bg_filter = filter,
                view::BackgroundsIntent::Sort(sort) => self.ui.state.bg_sort = sort,
                view::BackgroundsIntent::NewLook => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropNew]);
                    self.open_fundo_sheet();
                }
                view::BackgroundsIntent::EditLook(id) => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropEdit(Some(id))]);
                    self.open_fundo_sheet();
                }
                view::BackgroundsIntent::PressLook { id, double } => {
                    self.press_look(id, double, ctx)
                }
                view::BackgroundsIntent::UseLook(id) => {
                    // Not `BackdropTile`: "Use as background" puts nothing on air.
                    if super::recording::pointer_allowed(
                        self.recording.is_some(),
                        self.preview_mode,
                        true,
                    ) && self.backdrop.click_tile(id)
                    {
                        self.store_backdrop();
                    }
                }
                view::BackgroundsIntent::LookOff => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropOff]);
                }
                view::BackgroundsIntent::FavoriteLook(id) => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropFavorite(id)]);
                }
                view::BackgroundsIntent::ExportLook(id) => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropExport(Some(id))]);
                }
                view::BackgroundsIntent::DeleteLook(id) => {
                    self.apply_settings(ctx, vec![SettingsIntent::BackdropDelete(id)]);
                }
                view::BackgroundsIntent::Select { gesture, .. } => self.pick_background(gesture),
                view::BackgroundsIntent::Press { key, double } => {
                    self.press_background(key, double, actions, ctx);
                }
                view::BackgroundsIntent::UseForSong(key) => {
                    if self.recording.is_none()
                        && let Some((item, _)) = self.open_run_song()
                    {
                        self.bg_choosing = None;
                        self.set_song_background(item, Some(MediaId(key)), ctx);
                    }
                }
                view::BackgroundsIntent::UseLookForSong(id) => {
                    if self.recording.is_none()
                        && let Some((item, _)) = self.open_run_song()
                    {
                        self.bg_choosing = None;
                        self.set_song_look(item, id, ctx);
                    }
                }
                view::BackgroundsIntent::UseRunOrder => {
                    if self.recording.is_none()
                        && let Some((item, _)) = self.open_run_song()
                    {
                        self.set_song_background(item, None, ctx);
                    }
                }
                view::BackgroundsIntent::StopChoosing => self.bg_choosing = None,
                view::BackgroundsIntent::Import => {
                    let open = open_playlist(&self.bg_lists.playlists, self.ui.state.bg_playlist);
                    if let Some(list) = self.bg_lists.playlists.get(open) {
                        let request = super::file_dialog::DialogRequest::Backgrounds {
                            title: self.tr.t("bg-import-title"),
                            filter_name: self.tr.t("media-file-filter"),
                            playlist: list.id,
                        };
                        self.open_file_dialog(request);
                    }
                }
                view::BackgroundsIntent::Publish(key) => {
                    self.bg_choosing = None;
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
                view::BackgroundsIntent::PreviewLook(id) => self.open_look_preview(id),
                view::BackgroundsIntent::Rename(key) => self.begin_media_rename(MediaId(key)),
            }
        }
        self.release_closed_media_list();
    }

    pub(in crate::app) fn select_all_media(&mut self) {
        if super::library_panel::library_topic(self.floating.topic()).is_some() {
            self.choose_rows(patmos_core::Gesture::All);
            return;
        }
        let deck = self.selection_item().and_then(|id| {
            self.rows().find_map(|item| match item {
                patmos_library::RunItem::Deck(deck) if item.id() == id => {
                    Some((id.0, deck.images.clone()))
                }
                _ => None,
            })
        });
        let (list, scope) = if let Some((id, images)) = deck {
            (images, super::MediaList::Deck(id))
        } else {
            (
                self.listed_files().iter().map(|file| file.id).collect(),
                super::MediaList::Backgrounds(self.ui.state.bg_filter),
            )
        };
        if list.is_empty() {
            return;
        }
        self.choose_media(&list, patmos_core::Gesture::All, scope);
    }

    fn pick_background(&mut self, gesture: patmos_core::Gesture<i64>) {
        let list: Vec<MediaId> = self.listed_files().iter().map(|file| file.id).collect();
        self.choose_media(
            &list,
            super::gesture_media(gesture),
            super::MediaList::Backgrounds(self.ui.state.bg_filter),
        );
    }

    /// Remembers a video just exported from a fundo animado: once imported, it is under "Criados".
    pub(in crate::app) fn note_made_video(&mut self) {
        let Some(digest) = self.backdrop.take_exported() else {
            return;
        };
        if self.made_videos.insert(digest) {
            let mut all: Vec<&String> = self.made_videos.iter().collect();
            all.sort();
            let text = serde_json::to_string(&all).unwrap_or_default();
            self.writer.set_setting(KEY_MADE_VIDEOS, text);
        }
    }

    /// A look just saved from the strip is listed there, whatever was filtered before.
    pub(in crate::app) fn show_saved_look(&mut self) {
        if !matches!(
            self.ui.state.bg_filter,
            None | Some(BackgroundsFilter::Made)
        ) {
            self.ui.state.bg_filter = None;
        }
        self.ui.state.bg_playlist = None;
        self.bg_search.clear();
        self.bg_colour = None;
    }

    /// The files of every Fundos collection, as they were last read.
    pub(in crate::app) fn listed_backgrounds(&self) -> std::collections::HashSet<MediaId> {
        self.bg_lists.members.values().flatten().copied().collect()
    }

    /// The song open in the centre, when it is a row of the run order.
    pub(in crate::app) fn open_run_song(&self) -> Option<(patmos_library::ItemId, String)> {
        let open = self.selection_item()?;
        let item = self.items.iter().find(|item| item.id() == open)?;
        matches!(item, patmos_library::RunItem::Song(_))
            .then(|| (open, super::sidebar::run_item_label(self, item).0))
    }

    /// "Fundo desta música…": opens that song and Fundos. The next tile clicked is its own
    /// background; the wall does not change until then.
    pub(in crate::app) fn choose_song_background(
        &mut self,
        item: patmos_library::ItemId,
        ctx: &egui::Context,
    ) {
        if self.recording.is_some() {
            return;
        }
        if self.selection_item() != Some(item) {
            if !self.settle_slide_edit(ctx) {
                return;
            }
            self.select_item(item);
        }
        if self.page.is_some() || self.floating.topic().is_some() {
            self.leave_page();
        }
        self.ui.state.visibility.fundos = true;
        self.bg_choosing = Some(Choosing::Item(item));
    }

    /// "Fundo desta música…" in the library: the next tile clicked is the song's own
    /// background, in every run order.
    pub(in crate::app) fn choose_library_song_background(
        &mut self,
        song: SongId,
        ctx: &egui::Context,
    ) {
        if self.recording.is_some() || !self.settle_slide_edit(ctx) {
            return;
        }
        if self.page.is_some() || self.floating.topic().is_some() {
            self.leave_page();
        }
        self.ui.state.visibility.fundos = true;
        self.bg_choosing = Some(Choosing::Song(song));
    }

    /// Gives what is being chosen for that background. `false` when nothing is being chosen.
    fn take_choice(&mut self, chosen: SongBackground, ctx: &egui::Context) -> bool {
        let Some(choosing) = self.bg_choosing else {
            return false;
        };
        if self.recording.is_some() {
            return true;
        }
        self.bg_choosing = None;
        match (choosing, chosen) {
            (Choosing::Song(song), chosen) => {
                self.set_library_song_background(song, Some(chosen), ctx);
            }
            (Choosing::Item(item), SongBackground::Media(media)) => {
                self.set_song_background(item, Some(media), ctx);
            }
            (Choosing::Item(item), SongBackground::Look(look)) => {
                self.set_song_look(item, look, ctx);
            }
        }
        true
    }

    /// The choice ends when its song is no longer the open one, or Fundos is not on screen.
    fn settle_background_choice(&mut self) {
        let stays = self.bg_choosing.is_none_or(|choosing| {
            let song_stays = match choosing {
                Choosing::Item(item) => self.selection_item() == Some(item),
                Choosing::Song(_) => true,
            };
            song_stays
                && self.ui.state.visibility.fundos
                && self.recording.is_none()
                && self.page.is_none()
                && self.floating.topic().is_none()
        });
        if !stays {
            self.bg_choosing = None;
        }
    }

    /// A click on a tile when it means a song's own background: always while one is being
    /// chosen, and by the on-air rule when the open song already has its own. `false` leaves the
    /// click to the whole run order.
    fn press_own_background(&mut self, key: i64, double: bool, ctx: &egui::Context) -> bool {
        let media = MediaId(key);
        if self.bg_choosing.is_some() {
            if self.recording.is_none() {
                self.pick_background(patmos_core::Gesture::Click(key));
            }
            return self.take_choice(SongBackground::Media(media), ctx);
        }
        let Some((item, _)) = self.open_run_song() else {
            return false;
        };
        let (own, own_look) = self.own_background_of(item);
        if own.is_none() && own_look.is_none() {
            return false;
        }
        let gesture = if double {
            view::Gesture::DoubleClick
        } else {
            view::Gesture::Click
        };
        let Some(act) = view::on_air(gesture, !self.preview_mode, own == Some(media)) else {
            return true;
        };
        let go_live = act == view::Act::GoLive;
        if !super::recording::pointer_allowed(self.recording.is_some(), self.preview_mode, go_live)
        {
            return true;
        }
        self.pick_background(patmos_core::Gesture::Click(key));
        if go_live {
            self.set_song_background(item, Some(media), ctx);
            if self.live == Some(item) {
                self.asked_background_on_air(ctx);
            }
        }
        true
    }

    /// A plain click or double click on a tile, through the centre's on-air rule: switch off, a
    /// click selects and a double click puts it on air; switch on, a click puts it on air. Going
    /// on air also selects it. While a recording is open, nothing goes on air.
    pub(in crate::app) fn press_background(
        &mut self,
        key: i64,
        double: bool,
        actions: &mut Vec<Action>,
        ctx: &egui::Context,
    ) {
        if self.press_own_background(key, double, ctx) {
            return;
        }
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
            // The file has to be the picture: a look that is on would hide it.
            if self.backdrop.on {
                self.apply_settings(ctx, vec![SettingsIntent::BackdropOff]);
            }
            self.set_background_override(Some(MediaId(key)), ctx);
            self.asked_background_on_air(ctx);
        }
    }

    /// [`Self::press_own_background`] for a look.
    fn press_own_look(&mut self, id: u64, double: bool, ctx: &egui::Context) -> bool {
        if self.bg_choosing.is_some() {
            if self.recording.is_none() {
                self.backdrop.select_look(id);
            }
            return self.take_choice(SongBackground::Look(id), ctx);
        }
        let Some((item, _)) = self.open_run_song() else {
            return false;
        };
        let (own_media, own) = self.own_background_of(item);
        if own.is_none() && own_media.is_none() {
            return false;
        }
        let gesture = if double {
            view::Gesture::DoubleClick
        } else {
            view::Gesture::Click
        };
        let Some(act) = view::on_air(gesture, !self.preview_mode, own == Some(id)) else {
            return true;
        };
        let go_live = act == view::Act::GoLive;
        if !super::recording::pointer_allowed(self.recording.is_some(), self.preview_mode, go_live)
        {
            return true;
        }
        self.backdrop.select_look(id);
        if go_live {
            self.set_song_look(item, id, ctx);
            if self.live == Some(item) {
                self.asked_background_on_air(ctx);
            }
        }
        true
    }

    /// A click or double click on a fundo animado look, through the same on-air rule as a file.
    pub(in crate::app) fn press_look(&mut self, id: u64, double: bool, ctx: &egui::Context) {
        if self.press_own_look(id, double, ctx) {
            return;
        }
        let gesture = if double {
            view::Gesture::DoubleClick
        } else {
            view::Gesture::Click
        };
        let live = self.backdrop.on
            && self
                .backdrop
                .all_tiles()
                .iter()
                .any(|tile| tile.id == id && tile.live);
        let Some(act) = view::on_air(gesture, !self.preview_mode, live) else {
            return;
        };
        let go_live = act == view::Act::GoLive;
        if !super::recording::pointer_allowed(self.recording.is_some(), self.preview_mode, go_live)
        {
            return;
        }
        if go_live {
            self.apply_settings(ctx, vec![SettingsIntent::BackdropTile(id)]);
        } else {
            self.backdrop.select_look(id);
        }
    }

    /// The on-air gesture asked for a background. A song keeps its text. A picture or a video
    /// leaves. Nothing on air shows the background alone. Hide all and hide background lift.
    pub(in crate::app) fn asked_background_on_air(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() {
            return;
        }
        self.lift_hidden_background(ctx);
        let song_live = super::with_shared(&self.shared, |shared| {
            matches!(shared.live, Some(super::live::Live::Song(_)))
        });
        if song_live {
            self.sync_background(ctx);
            return;
        }
        let already = super::with_shared(&self.shared, |shared| {
            matches!(shared.live, Some(super::live::Live::Background { .. }))
        });
        if already {
            self.sync_background(ctx);
            return;
        }
        self.drop_crash_offer();
        self.drop_reset_undo();
        self.stop_auto_because_another_item();
        self.commit_leave_video();
        self.live = None;
        self.live_song = None;
        let resolved = self.templates.resolve(None);
        let live = super::live::Live::Background {
            background: self.current_resolution().key,
            template: resolved.key,
            clear: patmos_core::Clear::default(),
        };
        super::show_live(&self.shared, live, ctx, self.output_id);
        self.persist();
    }

    /// Lifts black and a hidden background so the picture just asked for can be seen.
    fn lift_hidden_background(&mut self, ctx: &egui::Context) {
        let clear = super::with_shared(&self.shared, |shared| {
            shared.live.as_ref().map(super::live::Live::clear)
        });
        let Some(clear) = clear else {
            return;
        };
        if clear.black {
            super::keys::apply_command(
                &self.shared,
                patmos_core::Command::ToggleBlack,
                ctx,
                self.output_id,
            );
        }
        let hidden = super::with_shared(&self.shared, |shared| {
            shared
                .live
                .as_ref()
                .is_some_and(|live| live.clear().background)
        });
        if hidden {
            super::keys::apply_command(
                &self.shared,
                patmos_core::Command::ToggleClearBackground,
                ctx,
                self.output_id,
            );
        }
    }

    /// Opens the fundo animado editor as a sheet over the main screen.
    pub(in crate::app) fn open_fundo_sheet(&mut self) {
        if self.backdrop.editing() {
            self.drop_fundo_undo();
            self.floating.open_sheet(view::Sheet::Fundo);
            self.fundo_sheet = true;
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
            self.bg_preview = Some(BackgroundPreview::File {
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
                self.bg_preview = Some(BackgroundPreview::File {
                    media,
                    name,
                    opened: Opened::Opening(rx),
                    texture: None,
                });
            }
            Err(err) => {
                log::warn!("could not open the background preview: {err}");
                self.notice
                    .problem(self.tr.t_args("bg-preview-failed", &[("name", name)]));
            }
        }
    }

    /// Opens the sheet on a look, playing, without putting it on the projector.
    fn open_look_preview(&mut self, id: u64) {
        let Some(recipe) = self.backdrop.look_recipe(id) else {
            return;
        };
        let stored = self
            .backdrop
            .look_stored_name(id)
            .unwrap_or_else(|| id.to_string());
        self.bg_preview = Some(BackgroundPreview::Look {
            id,
            name: look_shown_name(&self.tr, &stored),
            recipe,
            started: Instant::now(),
        });
    }

    pub(in crate::app) fn close_background_preview(&mut self) {
        self.bg_preview = None;
    }

    /// The look preview sheet is open.
    pub(in crate::app) fn look_preview_open(&self) -> bool {
        matches!(self.bg_preview, Some(BackgroundPreview::Look { .. }))
    }

    /// The look preview is asking the window to keep painting.
    pub(in crate::app) fn look_preview_moves(&self) -> bool {
        self.look_preview_open()
    }

    /// Takes the opened video, uploads its newest frame, and closes the player when its file
    /// left the library or failed to open.
    pub(in crate::app) fn pump_background_preview(&mut self, ctx: &egui::Context) {
        if let Some(BackgroundPreview::Look { id, .. }) = self.bg_preview.as_ref() {
            let id = *id;
            if self.backdrop.look_recipe(id).is_none() {
                self.bg_preview = None;
                return;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }
        let Some(BackgroundPreview::File {
            media,
            name,
            opened,
            texture,
        }) = self.bg_preview.as_mut()
        else {
            return;
        };
        if !self.media.iter().any(|file| file.id == *media) {
            self.bg_preview = None;
            return;
        }
        if let Opened::Opening(rx) = opened {
            match rx.try_recv() {
                Ok(Ok(video)) => *opened = Opened::Playing(video),
                Ok(Err(err)) => {
                    log::warn!("background preview {name}: {err}");
                    let name = name.clone();
                    self.bg_preview = None;
                    self.notice
                        .problem(self.tr.t_args("bg-preview-failed", &[("name", name)]));
                    return;
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(32));
                }
                Err(TryRecvError::Disconnected) => {
                    let name = name.clone();
                    self.bg_preview = None;
                    self.notice
                        .problem(self.tr.t_args("bg-preview-failed", &[("name", name)]));
                    return;
                }
            }
        }
        if let Opened::Playing(video) = opened {
            if let Some(frame) = video.take_frame() {
                let image = super::video_texture::frame_image(&frame);
                match texture.as_mut() {
                    Some(handle) => handle.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        *texture = Some(ctx.load_texture(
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
        match self.bg_preview.as_ref()? {
            BackgroundPreview::File {
                media,
                name,
                opened,
                texture,
            } => Some(view::PreviewState {
                title: name,
                frame: match opened {
                    Opened::Still => self
                        .texture(crate::background::media_background_key(*media))
                        .or_else(|| self.thumb_textures.get(media)),
                    _ => texture.as_ref(),
                },
                sample,
                look: None,
                aspect: self.output_aspect(),
                placed: {
                    let (mode, pixels) = self.encaixe_of_media(*media);
                    Some((mode, pixels, self.output_frame_px()))
                },
            }),
            BackgroundPreview::Look {
                name,
                recipe,
                started,
                ..
            } => Some(view::PreviewState {
                title: name,
                frame: None,
                sample,
                look: Some(view::FundoPicture::Moving {
                    recipe: recipe.clone(),
                    started: *started,
                    at: Instant::now(),
                }),
                aspect: self.output_aspect(),
                placed: None,
            }),
        }
    }

    /// The image the open preview sheet shows, which must stay decoded.
    pub(in crate::app) fn background_preview_still(&self) -> Option<MediaId> {
        match self.bg_preview.as_ref() {
            Some(BackgroundPreview::File {
                media,
                opened: Opened::Still,
                ..
            }) => Some(*media),
            _ => None,
        }
    }

    /// The name of the library file the chain puts behind the live picture, for the row
    /// under Programa. `None` for the built-in black or the `--background` file.
    pub(in crate::app) fn live_background_name(&self) -> Option<String> {
        // A fundo animado that is on covers the file behind a song or alone.
        let look_shows = super::with_shared(&self.shared, |shared| {
            matches!(
                shared.live,
                Some(super::live::Live::Song(_) | super::live::Live::Background { .. }) | None
            )
        });
        let key = self.current_resolution().key;
        if look_shows && let Some(id) = key.look_id() {
            let stored = self.backdrop.look_stored_name(id)?;
            return Some(look_shown_name(&self.tr, &stored));
        }
        if self.backdrop.on
            && look_shows
            && !key.is_own()
            && let Some(stored) = self.backdrop.live_name()
        {
            return Some(look_shown_name(&self.tr, &stored));
        }
        let id = crate::background::media_id_from_key(key)?;
        self.media.iter().find(|media| media.id == id).map(|media| {
            patmos_library::shown_name(media.recipe.as_deref(), &media.name, self.tr.lang() == "en")
        })
    }
}

/// The name a look shows in the operator window.
fn look_shown_name(tr: &Tr, stored: &str) -> String {
    if let Some(id) = stored.strip_prefix("look:") {
        return tr.t(&format!("plugins-look-{id}"));
    }
    if let Some(number) = stored.strip_prefix("recipe:") {
        return tr.t_args("plugins-recipe", &[("n", number.to_owned())]);
    }
    stored.to_owned()
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    fn list(id: i64, name: &str) -> Playlist {
        Playlist {
            id: PlaylistId(id),
            name: name.to_owned(),
            position: id,
            builtin: false,
        }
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
        let data = app.backgrounds_data(&egui::Context::default());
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
        assert_eq!(
            app.backgrounds_data(&egui::Context::default()).tiles.len(),
            2
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Videos,
            ))],
            &mut actions,
            &ctx,
        );
        assert_eq!(app.ui.state.bg_filter, Some(BackgroundsFilter::Videos));
        assert!(
            app.backgrounds_data(&egui::Context::default())
                .tiles
                .is_empty(),
            "no video in it"
        );
        assert!(actions.is_empty(), "browsing changes nothing on air");
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut actions,
            &ctx,
        );
        assert_eq!(app.ui.state.bg_filter, Some(BackgroundsFilter::Made));
        let generated = app.backgrounds_data(&egui::Context::default());
        assert!(
            generated.tiles.is_empty(),
            "no shipped stills in this fixture"
        );
        assert!(
            generated.looks.is_empty(),
            "the looks go with the first playlist"
        );
        assert!(actions.is_empty(), "browsing changes nothing on air");
    }

    #[test]
    fn criados_lists_the_shipped_stills_and_imagens_does_not() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        lock_library(&app.library)
            .ensure_generated_stills()
            .expect("stills");
        app.refresh_media().expect("media");
        app.refresh_background_lists();
        let ctx = egui::Context::default();
        app.ui.state.bg_filter = Some(BackgroundsFilter::Images);
        let images = app.backgrounds_data(&ctx);
        assert_eq!(
            images.tiles.len(),
            1,
            "the imported picture stays on Imagens"
        );
        assert_eq!(images.tiles[0].name, "a.png");
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        let generated = app.backgrounds_data(&ctx);
        let names: Vec<_> = generated
            .tiles
            .iter()
            .map(|tile| tile.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Âmbar",
                "Ardósia",
                "Azul",
                "Bege",
                "Brasa",
                "Carvão",
                "Céu",
                "Crepúsculo",
                "Dourado",
                "Floresta",
                "Horizonte",
                "Índigo",
                "Marinho",
                "Musgo",
                "Névoa",
                "Noite",
                "Oceano",
                "Oliva",
                "Outono",
                "Poente",
                "Terracota",
                "Turquesa",
                "Verde",
                "Vinho",
            ]
        );
        app.tr = crate::i18n::Tr::new("en");
        let english = app.backgrounds_data(&ctx);
        let names: Vec<_> = english
            .tiles
            .iter()
            .map(|tile| tile.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Amber",
                "Autumn",
                "Beige",
                "Blue",
                "Charcoal",
                "Dusk",
                "Ember",
                "Forest",
                "Gold",
                "Green",
                "Horizon",
                "Indigo",
                "Marine",
                "Mist",
                "Moss",
                "Night",
                "Ocean",
                "Olive",
                "Sky",
                "Slate",
                "Sunset",
                "Terracotta",
                "Turquoise",
                "Wine",
            ]
        );
        search(app, "night");
        let found = app.backgrounds_data(&ctx);
        assert_eq!(found.tiles.len(), 1);
        assert_eq!(found.tiles[0].name, "Night");
    }

    #[test]
    fn a_generated_still_is_a_background_and_survives_a_restart() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let night = {
            let mut library = Library::open(&path).expect("library");
            library.ensure_generated_stills().expect("stills");
            let night = library
                .media()
                .expect("media")
                .into_iter()
                .find(|file| file.recipe.as_deref() == Some("noite"))
                .expect("Noite")
                .id;
            let (id, mut template) = library.templates().expect("templates").remove(0);
            template.background = Some(patmos_core::MediaKey(night.0));
            library.update_template(id, &template).expect("default");
            let event = library.create_event("2026-12-24", "Culto").expect("event");
            library
                .set_event_background(event, Some(night))
                .expect("event background");
            library
                .save_state(&patmos_library::SessionState {
                    event,
                    live_item: None,
                    position: patmos_core::Position::Row(0),
                    clear: patmos_core::Clear::default(),
                    preview_mode: false,
                    background_override: Some(night),
                })
                .expect("override");
            night
        };
        let library = Library::open(&path).expect("reopen");
        let media = library.get_media(night).expect("still");
        assert!(media.path.is_file());
        let template = library.templates().expect("templates").remove(0).1;
        assert_eq!(template.background, Some(patmos_core::MediaKey(night.0)));
        let event = library.events().expect("events")[0].id;
        assert_eq!(library.event_background(event).expect("event"), Some(night));
        assert_eq!(
            library
                .load_state()
                .expect("state")
                .unwrap()
                .background_override,
            Some(night)
        );
    }

    #[test]
    fn the_shipped_stills_are_painted_off_the_calling_thread() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.pump_generated(&ctx);
        let added = app
            .generated
            .wait(std::time::Duration::from_secs(300))
            .expect("painted");
        assert_eq!(added, 24);
        let painter = app.generated.paint_thread().expect("worker");
        assert_ne!(painter, std::thread::current().id());
        app.refresh_media().expect("media");
        app.refresh_background_lists();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.backgrounds_data(&ctx).tiles.len(), 24);
        app.pump_generated(&ctx);
        assert_eq!(app.backgrounds_data(&ctx).tiles.len(), 24, "once");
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
        let _ = app.backgrounds_data(&egui::Context::default());
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(1)],
            &mut Vec::new(),
            &ctx,
        );

        // Switch off: a click selects, a double click goes on air.
        app.preview_mode = true;
        assert!(press(app, first, false).is_empty());
        assert_eq!(app.media_pick.ids, [first]);
        assert_eq!(
            app.backgrounds_data(&egui::Context::default()).selected,
            [first.0]
        );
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
        assert!(
            !app.backgrounds_data(&egui::Context::default()).hidden,
            "nothing live hides nothing"
        );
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
        assert_eq!(
            app.backgrounds_data(&egui::Context::default()).chosen,
            Some(first.0)
        );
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
    fn use_now_and_the_quick_tile_show_a_look_with_nothing_on_air() {
        for quick_tile in [false, true] {
            let mut fixture = fixture();
            let app = &mut fixture.app;
            let ctx = egui::Context::default();
            let look = first_look(app);
            let alone = |app: &PatmosApp| {
                super::super::with_shared(&app.shared, |shared| {
                    matches!(
                        shared.live,
                        Some(super::super::live::Live::Background { .. })
                    )
                })
            };
            app.apply_background_intents(
                vec![view::BackgroundsIntent::UseLook(look)],
                &mut Vec::new(),
                &ctx,
            );
            assert!(!alone(app), "\"Use as background\" puts nothing on air");
            let ask = if quick_tile {
                SettingsIntent::BackdropTile(look)
            } else {
                SettingsIntent::BackdropUse
            };
            app.apply_settings(&ctx, vec![ask]);
            assert!(alone(app), "quick tile: {quick_tile}");
        }
    }

    #[test]
    fn a_look_on_air_is_named_as_the_operator_knows_it() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        ask_file(app, fixture.images[0], &ctx);
        let file = app.live_background_name().expect("file name");
        let id = first_look(app);
        ask_look(app, id, &ctx);
        let shown = look_shown_name(&app.tr, app.backdrop.entry_name(id).expect("name"));
        assert!(!shown.starts_with("look:"), "{shown}");
        assert_ne!(shown, file);
        assert_eq!(app.live_background_name(), Some(shown.clone()));
        assert_eq!(app.live_title(), Some(shown));
    }

    #[test]
    fn previewing_a_look_opens_the_sheet_and_leaves_the_output_alone() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let look = first_look(app);
        let before = fade_to(app);
        let chosen = app.background_override;
        let on = app.backdrop.on;
        app.apply_background_intents(
            vec![view::BackgroundsIntent::PreviewLook(look)],
            &mut Vec::new(),
            &ctx,
        );
        assert!(app.look_preview_open(), "the sheet is open");
        assert!(app.look_preview_moves(), "the look is playing");
        assert_eq!(fade_to(app), before);
        assert_eq!(app.background_override, chosen);
        assert_eq!(app.backdrop.on, on);
        app.close_background_preview();
        assert!(!app.look_preview_open());
        assert!(
            !app.look_preview_moves(),
            "closing stops the extra animation"
        );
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
        app.bg_preview = Some(BackgroundPreview::File {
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
        app.bg_preview = Some(BackgroundPreview::File {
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
        let _ = app.backgrounds_data(&egui::Context::default());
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
        assert_eq!(
            app.backgrounds_data(&egui::Context::default()).encaixe,
            None
        );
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
            app.backgrounds_data(&egui::Context::default()).encaixe,
            Some(patmos_core::Encaixe::Fit)
        );
        select(app, patmos_core::Gesture::Click(first.0));
        assert_eq!(
            app.backgrounds_data(&egui::Context::default()).encaixe,
            Some(patmos_core::Encaixe::Fit)
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Videos,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        assert!(app.media_pick.ids.is_empty());
    }

    #[test]
    fn criados_lists_every_look() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.ui.state.bg_filter, Some(BackgroundsFilter::Made));
        let data = app.backgrounds_data(&ctx);
        assert!(data.tiles.is_empty());
        assert_eq!(data.looks.len(), app.backdrop.look_count());
        assert!(data.looks.len() > 1, "the stock looks");
        app.select_all_media();
        assert!(
            app.media_pick.ids.is_empty(),
            "a look is not a file to select"
        );
    }

    #[test]
    fn range_and_select_all_follow_the_list_across_rows() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library = Library::open(&dir.path().join("patmos.db")).expect("library");
        let mut images = Vec::new();
        for index in 0..8 {
            let path = dir.path().join(format!("{index}.png"));
            image::RgbImage::from_pixel(32, 18, image::Rgb([30 + index as u8, 40, 80]))
                .save(&path)
                .expect("png");
            images.push(library.import_media(&path).expect("media"));
        }
        let fundos = library.playlists().expect("lists")[0].id;
        for id in &images {
            library.add_to_playlist(fundos, *id).expect("member");
        }
        let (mut app, _) = app_on(library);
        app.media = lock_library(&app.library).media().expect("media");
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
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
        select(&mut app, patmos_core::Gesture::Click(images[0].0));
        select(&mut app, patmos_core::Gesture::Range(images[6].0));
        assert_eq!(app.media_pick.ids, images[..=6]);
        app.select_all_media();
        assert_eq!(app.media_pick.ids, images);
        let _ = dir;
    }

    #[test]
    fn a_press_on_a_look_follows_the_centres_rule() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let ids: Vec<u64> = app
            .backdrop
            .all_tiles()
            .iter()
            .map(|tile| tile.id)
            .collect();
        let press = |app: &mut PatmosApp, id: u64, double: bool| {
            app.apply_background_intents(
                vec![view::BackgroundsIntent::PressLook { id, double }],
                &mut Vec::new(),
                &ctx,
            );
        };
        let live = |app: &PatmosApp| {
            app.backdrop
                .all_tiles()
                .into_iter()
                .find(|tile| tile.live)
                .map(|tile| tile.id)
        };

        // Switch off: a click selects, a double click goes on air.
        app.preview_mode = true;
        press(app, ids[1], false);
        assert_eq!(app.backdrop.selected(), Some(ids[1]));
        assert_eq!(live(app), None, "a click only selects");
        press(app, ids[1], true);
        assert_eq!(live(app), Some(ids[1]));

        // Switch on: a click goes on air.
        app.preview_mode = false;
        press(app, ids[2], false);
        assert_eq!(live(app), Some(ids[2]));
        assert_eq!(app.backdrop.selected(), Some(ids[2]));

        app.apply_background_intents(
            vec![view::BackgroundsIntent::LookOff],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(live(app), None, "Tirar fundo turns the layer off");
    }

    #[test]
    fn novo_fundo_opens_the_sheet_and_closing_it_keeps_nothing() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let count = app.backdrop.look_count();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Images,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::NewLook],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        assert!(app.backdrop.editing());
        assert_eq!(
            app.ui.state.bg_filter,
            Some(BackgroundsFilter::Images),
            "opening the editor leaves the tab"
        );
        app.apply_settings(
            &ctx,
            vec![view::SettingsIntent::BackdropName("Noite".to_owned())],
        );
        // Esc, the close button or a click beside the sheet.
        app.floating.close_sheet();
        app.sync_fundo_sheet();
        assert!(!app.backdrop.editing());
        assert_eq!(app.backdrop.typed_name(), None, "the typed name is dropped");
        assert_eq!(app.backdrop.look_count(), count, "nothing was saved");
        assert_eq!(app.ui.state.bg_filter, Some(BackgroundsFilter::Images));

        // Editar…, then Voltar in the editor: the sheet follows.
        let first = app.backdrop.all_tiles()[0].id;
        app.apply_background_intents(
            vec![view::BackgroundsIntent::EditLook(first)],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropBack]);
        app.sync_fundo_sheet();
        assert_eq!(app.floating.sheet(), None);
    }

    #[test]
    fn a_look_saved_from_novo_fundo_is_listed_whatever_was_filtered() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        for tab in [
            None,
            Some(BackgroundsFilter::Images),
            Some(BackgroundsFilter::Videos),
            Some(BackgroundsFilter::Made),
        ] {
            app.apply_background_intents(
                vec![view::BackgroundsIntent::Filter(tab)],
                &mut Vec::new(),
                &ctx,
            );
            let before = app.ui.state.bg_filter;
            app.apply_background_intents(
                vec![view::BackgroundsIntent::NewLook],
                &mut Vec::new(),
                &ctx,
            );
            assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo), "{tab:?}");
            assert_eq!(app.ui.state.bg_filter, before, "{tab:?}");
            app.floating.close_sheet();
            app.sync_fundo_sheet();
        }
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Images,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        let count = app.backdrop.look_count();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::NewLook],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_settings(
            &ctx,
            vec![
                view::SettingsIntent::BackdropName("Noite".to_owned()),
                view::SettingsIntent::BackdropSaveNew,
                view::SettingsIntent::BackdropBack,
            ],
        );
        app.sync_fundo_sheet();
        assert_eq!(app.ui.state.bg_filter, None, "Imagens would hide it");
        assert_eq!(app.backdrop.look_count(), count + 1);
        let data = app.backgrounds_data(&ctx);
        assert!(
            data.looks.iter().any(|look| look.name == "Noite"),
            "the saved look is listed"
        );
    }

    #[test]
    fn apagar_from_the_strip_asks_and_the_live_look_is_never_asked() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropNew]);
        app.apply_settings(
            &ctx,
            vec![
                view::SettingsIntent::BackdropName("Noite".to_owned()),
                view::SettingsIntent::BackdropSaveNew,
                view::SettingsIntent::BackdropBack,
            ],
        );
        let saved = app.backdrop.selected().expect("the saved look");
        app.apply_background_intents(
            vec![view::BackgroundsIntent::DeleteLook(saved)],
            &mut Vec::new(),
            &ctx,
        );
        let page = app.fundo_sheet(&ctx, false).expect("the dialog's data");
        assert_eq!(page.delete.as_ref().map(|(id, ..)| *id), Some(saved));
        assert!(
            app.fundo_sheet(&ctx, true).is_none(),
            "the Plugins page asks itself"
        );
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropDeleteAnswer(true)]);
        assert!(app.backdrop.entry_name(saved).is_none());
        assert!(
            app.fundo_sheet(&ctx, false).is_none(),
            "nothing left to ask"
        );
    }

    #[test]
    fn the_fundo_sheet_keeps_the_window_repainting_until_it_closes() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        assert!(
            crate::app::projection_shown(app.projection_toggles),
            "the projector is on"
        );
        app.backdrop.set_on(true);
        let fade = crate::app::with_shared(&app.shared, |shared| shared.fade.clone());
        assert!(
            !app.backdrop.output_moves(&fade),
            "nothing animated is on air"
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::NewLook],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));

        let (watched, woken) = watched_root();
        let fade = crate::app::with_shared(&app.shared, |shared| shared.fade.clone());
        app.keep_backdrop_moving(&watched, &fade);
        assert_eq!(
            *woken.lock().unwrap(),
            [egui::ViewportId::ROOT],
            "the open sheet keeps the preview moving"
        );

        app.floating.close_sheet();
        app.sync_fundo_sheet();
        assert_eq!(app.floating.sheet(), None);
        let (watched, woken) = watched_root();
        let fade = crate::app::with_shared(&app.shared, |shared| shared.fade.clone());
        app.keep_backdrop_moving(&watched, &fade);
        assert!(
            woken.lock().unwrap().is_empty(),
            "closing the sheet stops the busy repaint"
        );
    }

    fn watched_root() -> (
        egui::Context,
        std::sync::Arc<std::sync::Mutex<Vec<egui::ViewportId>>>,
    ) {
        let ctx = egui::Context::default();
        let woken = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&woken);
        ctx.set_request_repaint_callback(move |info| seen.lock().unwrap().push(info.viewport_id));
        (ctx, woken)
    }

    fn named_images(names: &[&str]) -> (tempfile::TempDir, PatmosApp, Vec<MediaId>) {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library = Library::open(&dir.path().join("patmos.db")).expect("library");
        let mut images = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let path = dir.path().join(name);
            image::RgbImage::from_pixel(32, 18, image::Rgb([30 + index as u8, 40, 80]))
                .save(&path)
                .expect("png");
            images.push(library.import_media(&path).expect("media"));
        }
        let fundos = library.playlists().expect("lists")[0].id;
        for id in &images {
            library.add_to_playlist(fundos, *id).expect("member");
        }
        let (mut app, _) = app_on(library);
        app.media = lock_library(&app.library).media().expect("media");
        (dir, app, images)
    }

    fn search(app: &mut PatmosApp, query: &str) {
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Search(query.to_owned())],
            &mut Vec::new(),
            &egui::Context::default(),
        );
    }

    #[test]
    fn graca_finds_the_file_named_graca() {
        let (_dir, mut app, images) = named_images(&["Graça.png", "Cruz.png"]);
        let ctx = egui::Context::default();
        search(&mut app, "graca");
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.tiles.len(), 1);
        assert_eq!(data.tiles[0].key, images[0].0);
        assert_eq!(data.tiles[0].name, "Graça.png");
    }

    #[test]
    fn a_hidden_file_leaves_the_selection_and_the_live_one_stays_on_air() {
        let (_dir, mut app, images) = named_images(&["Graça.png", "Cruz.png"]);
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Select {
                key: images[0].0,
                gesture: patmos_core::Gesture::Click(images[0].0),
            }],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Select {
                key: images[1].0,
                gesture: patmos_core::Gesture::Toggle(images[1].0),
            }],
            &mut Vec::new(),
            &ctx,
        );
        app.set_background_override(Some(images[1]), &ctx);
        search(&mut app, "graca");
        let data = app.backgrounds_data(&ctx);
        assert_eq!(
            data.selected,
            [images[0].0],
            "Cruz is hidden, so not selected"
        );
        assert_eq!(
            app.background_override,
            Some(images[1]),
            "the live background stays on air"
        );
        assert_eq!(
            app.current_resolution().key,
            crate::background::media_background_key(images[1])
        );
    }

    #[test]
    fn shift_range_and_ctrl_a_touch_only_what_the_search_shows() {
        let (_dir, mut app, images) = named_images(&["Céu azul.png", "Cruz.png", "Mar azul.png"]);
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        search(&mut app, "azul");
        let _ = app.backgrounds_data(&ctx);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Select {
                key: images[0].0,
                gesture: patmos_core::Gesture::Click(images[0].0),
            }],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Select {
                key: images[2].0,
                gesture: patmos_core::Gesture::Range(images[2].0),
            }],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.media_pick.ids, [images[0], images[2]]);
        app.select_all_media();
        assert_eq!(app.media_pick.ids, [images[0], images[2]]);
    }

    #[test]
    fn the_query_stays_when_the_tab_or_playlist_changes_and_clears_on_a_new_app() {
        let (_dir, mut app, _) = named_images(&["Graça.png", "Cruz.png"]);
        let ctx = egui::Context::default();
        search(&mut app, "graca");
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Videos,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.backgrounds_data(&ctx).search, "graca");
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Images,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(0)],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.backgrounds_data(&ctx).search, "graca");
        let library = Library::open_in_memory().expect("library");
        let (fresh, _) = app_on(library);
        assert!(fresh.bg_search.is_empty(), "a restart starts with no query");
    }

    #[test]
    fn a_look_search_matches_the_translated_look_name() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        search(app, "raios");
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.looks.len(), 1);
        assert!(
            data.looks[0].name.to_lowercase().contains("raios"),
            "{}",
            data.looks[0].name
        );
    }

    fn expand(app: &mut PatmosApp) {
        app.apply_background_intents(
            vec![view::BackgroundsIntent::ToggleExpand],
            &mut Vec::new(),
            &egui::Context::default(),
        );
    }

    fn run_frame(app: &mut PatmosApp) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(1280.0, 680.0),
                )),
                ..Default::default()
            },
            |ui| app.new_frame(ui, None, None),
        )
        .drop_without_applying_deltas();
    }

    #[test]
    fn expand_and_collapse_toggle_the_panel_and_leave_the_output_alone() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Publish(fixture.images[0].0)],
            &mut Vec::new(),
            &ctx,
        );
        app.set_background_override(Some(fixture.images[0]), &ctx);
        let before = app.current_resolution().key;
        assert!(!app.bg_expanded);
        expand(app);
        assert!(app.bg_expanded);
        assert_eq!(app.current_resolution().key, before);
        expand(app);
        assert!(!app.bg_expanded);
        assert_eq!(app.current_resolution().key, before);
    }

    #[test]
    fn search_tab_and_playlist_carry_over_expanding_and_collapsing() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Search("a".into())],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Playlist(1)],
            &mut Vec::new(),
            &ctx,
        );
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Videos,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        expand(app);
        let data = app.backgrounds_data(&ctx);
        assert!(data.expanded);
        assert_eq!(data.search, "a");
        assert_eq!(data.playlist, 1);
        assert_eq!(data.filter, Some(BackgroundsFilter::Videos));
        expand(app);
        let data = app.backgrounds_data(&ctx);
        assert!(!data.expanded);
        assert_eq!(data.search, "a");
        assert_eq!(data.playlist, 1);
        assert_eq!(data.filter, Some(BackgroundsFilter::Videos));
    }

    #[test]
    fn opening_a_page_a_roteiro_item_or_a_recording_closes_expanded() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        expand(app);
        app.open_page(view::Page::Song);
        assert!(!app.bg_expanded, "a page closes expanded");

        app.close_page();
        expand(app);
        app.take_middle_column();
        assert!(!app.bg_expanded, "a roteiro item closes expanded");

        expand(app);
        {
            let mut library = lock_library(&app.library);
            library
                .add_song(&crate::operator::sample_song())
                .expect("song");
        }
        let song = lock_library(&app.library).summaries().expect("songs")[0].id;
        let item = lock_library(&app.library)
            .add_item(app.event.id, song)
            .expect("item");
        app.reload_items().expect("items");
        app.select_item(item);
        app.open_recording();
        assert!(app.recording.is_some(), "recording starts");
        assert!(!app.bg_expanded, "recording closes expanded");
    }

    #[test]
    fn opening_a_topic_closes_expanded_and_leaving_it_does_not_restore_it() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        expand(app);
        app.floating.open_topic(view::Topic::Settings);
        run_frame(app);
        assert!(!app.bg_expanded);
        app.floating.close_topic();
        run_frame(app);
        assert!(!app.bg_expanded);
    }

    #[test]
    fn a_saved_session_that_ended_expanded_starts_docked() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let library = Library::open(&path).expect("library");
        let (mut app, _) = app_on(library);
        expand(&mut app);
        assert!(app.bg_expanded);
        app.persist_ui();
        app.flush_writes();
        drop(app);
        let library = Library::open(&path).expect("reopen");
        let (restarted, _) = app_on(library);
        assert!(!restarted.bg_expanded, "the app never starts expanded");
    }

    #[test]
    fn novo_fundo_opens_the_editor_over_the_expanded_panel() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        expand(app);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::NewLook],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        assert!(app.bg_expanded, "the editor opens over the expanded panel");
    }

    /// Two songs in the run order, the first one open. "Domingo" lists both images.
    fn two_songs(app: &mut PatmosApp) -> [patmos_library::ItemId; 2] {
        let items = ["Manhã no monte", "Outra canção"].map(|title| {
            let mut song = crate::operator::sample_song();
            song.title = title.to_owned();
            let mut library = lock_library(&app.library);
            let song = library.add_song(&song).expect("song");
            library.add_item(app.event.id, song).expect("item")
        });
        app.reload_items().expect("items");
        app.summaries = lock_library(&app.library).summaries().expect("songs");
        app.ui.state.bg_playlist = Some(app.bg_lists.playlists.last().map_or(0, |l| l.id.0));
        app.preview_mode = false;
        app.select_item(items[0]);
        items
    }

    fn click(app: &mut PatmosApp, key: MediaId, ctx: &egui::Context) {
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Press {
                key: key.0,
                double: false,
            }],
            &mut actions,
            ctx,
        );
        app.apply_actions(actions, ctx);
    }

    fn choose(app: &mut PatmosApp, item: patmos_library::ItemId, ctx: &egui::Context) {
        app.choose_song_background(item, ctx);
        assert_eq!(app.bg_choosing, Some(super::Choosing::Item(item)));
    }

    /// The picture behind the words on the wall.
    fn wall(app: &PatmosApp) -> Option<MediaId> {
        show_key(&fade_to(app)).and_then(crate::background::media_id_from_key)
    }

    #[test]
    fn two_songs_with_their_own_backgrounds_each_show_their_own() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        app.set_song_background(one, Some(first), &ctx);
        app.set_song_background(two, Some(second), &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(wall(app), Some(first));
        app.go_live(two, 0, &ctx);
        assert_eq!(wall(app), Some(second));

        // One gives its own up: it shows the run order's, before and after the other.
        app.set_background_override(Some(first), &ctx);
        assert_eq!(wall(app), Some(second), "the song on air keeps its own");
        app.select_item(two);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::UseRunOrder],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(
            wall(app),
            Some(first),
            "\"Usar o do roteiro\" is seen at once"
        );
        assert_eq!(
            lock_library(&app.library)
                .item_background(two)
                .expect("read"),
            None
        );
        app.set_song_background(one, Some(second), &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(wall(app), Some(second));
        app.go_live(two, 0, &ctx);
        assert_eq!(
            wall(app),
            Some(first),
            "the next without one shows the run order's"
        );
    }

    #[test]
    fn choosing_for_a_song_not_on_air_changes_nothing_on_the_wall() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        app.set_background_override(Some(first), &ctx);
        app.go_live(one, 0, &ctx);
        let before = fade_to(app);

        app.ui.state.visibility.fundos = false;
        choose(app, two, &ctx);
        assert!(app.ui.state.visibility.fundos, "Fundos opens to choose in");
        assert_eq!(
            app.selection_item(),
            Some(two),
            "\"desta música\" is the open one"
        );
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.goes, view::BackgroundGoes::Choosing);
        click(app, second, &ctx);
        assert_eq!(app.bg_choosing, None, "one tile, and the choice is over");
        assert_eq!(app.item_backgrounds.get(&two), Some(&second));
        assert_eq!(
            app.background_override,
            Some(first),
            "the run order's stays"
        );
        assert_eq!(fade_to(app), before);

        // The header and the marks say whose each picture is.
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.goes, view::BackgroundGoes::Song);
        assert_eq!(data.song.as_deref(), Some("Outra canção"));
        assert_eq!(data.chosen, Some(first.0), "amber is what is on the wall");
        assert_eq!(data.own, Some(second.0));
        assert!(!data.own_on_air);

        // Now a click is for this song, since the header says so.
        click(app, first, &ctx);
        assert_eq!(app.item_backgrounds.get(&two), Some(&first));
        assert_eq!(fade_to(app), before);

        // Undo gives the earlier one back.
        app.undo_run(&ctx);
        assert_eq!(app.item_backgrounds.get(&two), Some(&second));

        // The other song has none: its clicks are for the whole run order again.
        app.select_item(one);
        assert_eq!(
            app.backgrounds_data(&ctx).goes,
            view::BackgroundGoes::RunOrder
        );
        click(app, second, &ctx);
        assert_eq!(app.background_override, Some(second));
        assert_eq!(wall(app), Some(second));
        assert_eq!(app.item_backgrounds.get(&one), None);
    }

    #[test]
    fn the_choice_ends_with_its_button_another_song_and_a_folded_strip() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);

        choose(app, one, &ctx);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::StopChoosing],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.bg_choosing, None);

        choose(app, one, &ctx);
        app.select_item(two);
        let _ = app.backgrounds_data(&ctx);
        assert_eq!(app.bg_choosing, None, "another song is open");

        choose(app, two, &ctx);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::ToggleFold],
            &mut Vec::new(),
            &ctx,
        );
        let _ = app.backgrounds_data(&ctx);
        assert_eq!(app.bg_choosing, None, "there is nothing to click");
        assert!(app.item_backgrounds.is_empty());
    }

    #[test]
    fn a_fundo_animado_is_the_run_orders_and_does_not_cover_a_songs_own() {
        let mut fixture = fixture();
        let [first, _] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        let look = first_look(app);
        app.set_song_background(one, Some(first), &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(wall(app), Some(first));
        let named = app
            .media
            .iter()
            .find(|media| media.id == first)
            .map(|media| media.name.clone());
        assert_eq!(app.live_background_name(), named);
        assert!(app.backgrounds_data(&ctx).own_on_air);

        // The open song has its own, so a look asked now is its own too.
        ask_look(app, look, &ctx);
        assert!(!app.backdrop.on, "the run order's layer stays off");
        assert_eq!(look_on_wall(app), Some(look));

        // Without one, the click is the run order's.
        app.set_song_background(one, None, &ctx);
        ask_look(app, look, &ctx);
        assert!(app.backdrop.on);
        app.go_live(two, 0, &ctx);
        assert!(crate::backdrop::shows_lyrics(&fade_to(app)));
        assert_eq!(look_on_wall(app), None);

        // And while one is chosen for a song, it is that song's.
        choose(app, two, &ctx);
        app.backdrop.set_on(false);
        ask_look(app, look, &ctx);
        assert!(!app.backdrop.on);
        assert_eq!(app.bg_choosing, None);
        assert_eq!(look_on_wall(app), Some(look));
    }

    fn look_on_wall(app: &PatmosApp) -> Option<u64> {
        show_key(&fade_to(app)).and_then(patmos_core::BackgroundKey::look_id)
    }

    #[test]
    fn songs_with_looks_of_their_own_each_wear_their_own_until_it_is_deleted() {
        let mut fixture = fixture();
        let [first, _] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        let looks: Vec<u64> = app
            .backdrop
            .all_tiles()
            .iter()
            .map(|tile| tile.id)
            .collect();
        let [a, b] = [looks[1], looks[2]];
        app.set_song_look(one, a, &ctx);
        app.set_song_look(two, b, &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(look_on_wall(app), Some(a));
        assert!(app.live_background_name().is_some(), "Programa names it");
        app.go_live(two, 0, &ctx);
        assert_eq!(look_on_wall(app), Some(b));

        // A look, then a still, then none.
        app.set_song_background(two, Some(first), &ctx);
        assert_eq!(wall(app), Some(first));
        assert_eq!(look_on_wall(app), None);
        app.set_song_background(two, None, &ctx);
        assert_eq!(wall(app), None);
        assert_eq!(look_on_wall(app), None);

        // The one deleted leaves its song with the run order's.
        app.go_live(one, 0, &ctx);
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropDelete(a)]);
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropDeleteAnswer(true)]);
        assert_eq!(look_on_wall(app), None);
        assert!(app.item_looks.is_empty());
    }

    #[test]
    fn a_songs_look_does_not_survive_a_restart() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let ctx = egui::Context::default();
        {
            let (mut app, _) = crate::app::tests::app_on(Library::open(&path).expect("library"));
            let [one, _] = two_songs(&mut app);
            let look = app.backdrop.all_tiles()[0].id;
            app.set_song_look(one, look, &ctx);
            app.go_live(one, 0, &ctx);
            assert_eq!(look_on_wall(&app), Some(look));
        }
        let (mut app, _) = crate::app::tests::app_on(Library::open(&path).expect("library"));
        assert!(app.item_looks.is_empty());
        let one = app.items[0].id();
        app.go_live(one, 0, &ctx);
        assert_eq!(look_on_wall(&app), None);
    }

    fn song_of(app: &PatmosApp, item: patmos_library::ItemId) -> patmos_library::SongId {
        app.song_item(item).expect("a song").song
    }

    #[test]
    fn a_song_shows_its_own_background_between_the_items_and_the_run_orders() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        let song = song_of(app, one);
        app.set_background_override(Some(first), &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(wall(app), Some(first), "none of its own: the run order's");

        // Changed while on air, the wall follows.
        app.set_library_song_background(song, Some(SongBackground::Media(second)), &ctx);
        assert_eq!(wall(app), Some(second));
        // The Biblioteca shows the song over it, and no other song.
        app.floating.open_topic(crate::app::view::Topic::Songs);
        app.reload_summaries().expect("summaries");
        let _ = app.library_data(&ctx);
        let data = app.library_data(&ctx).expect("the library is open");
        let rows = app.library_rows(&data);
        let mut behind = Vec::new();
        for index in 0..crate::app::view::LibraryRowSource::len(&rows) {
            crate::app::view::LibraryRowSource::row(&rows, index, &mut |row| {
                behind.push(row.behind.is_some());
            });
        }
        assert_eq!(
            behind.iter().filter(|shown| **shown).count(),
            1,
            "{behind:?}"
        );
        app.floating.close_topic();
        // The item's own is over the song's, and clearing it gives the song's back.
        app.set_song_background(one, Some(first), &ctx);
        app.set_background_override(Some(second), &ctx);
        assert_eq!(wall(app), Some(first));
        app.set_song_background(one, None, &ctx);
        assert_eq!(wall(app), Some(second));

        // While another song is on air, changing it changes nothing.
        app.set_background_override(Some(first), &ctx);
        app.go_live(two, 0, &ctx);
        let before = fade_to(app);
        app.set_library_song_background(song, None, &ctx);
        app.set_library_song_background(song, Some(SongBackground::Media(second)), &ctx);
        assert_eq!(fade_to(app), before);

        let looks: Vec<u64> = app
            .backdrop
            .all_tiles()
            .iter()
            .map(|tile| tile.id)
            .collect();
        app.set_library_song_background(song, Some(SongBackground::Look(looks[1])), &ctx);
        app.go_live(one, 0, &ctx);
        assert_eq!(look_on_wall(app), Some(looks[1]));
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropDelete(looks[1])]);
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropDeleteAnswer(true)]);
        assert_eq!(wall(app), Some(first), "the look deleted, it has none");
        assert!(app.song_backgrounds.is_empty());
        assert!(
            lock_library(&app.library)
                .song_backgrounds()
                .expect("read")
                .is_empty()
        );
    }

    #[test]
    fn a_background_chosen_in_the_library_is_the_songs_in_every_run_order() {
        let mut fixture = fixture();
        let [first, second] = fixture.images;
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        let [one, two] = two_songs(app);
        let song = song_of(app, one);
        app.set_background_override(Some(first), &ctx);
        app.go_live(two, 0, &ctx);
        let before = fade_to(app);

        app.choose_library_song_background(song, &ctx);
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.goes, view::BackgroundGoes::ChoosingSong);
        click(app, second, &ctx);
        assert_eq!(app.bg_choosing, None);
        assert_eq!(fade_to(app), before);
        assert_eq!(
            app.item_backgrounds.get(&one),
            None,
            "not copied to the item"
        );
        assert_eq!(app.background_override, Some(first));

        // The same song added again wears it too.
        app.add_picks(vec![crate::app::library_panel::Pick::Song(song, None)]);
        let again = app.items.last().expect("added").id();
        app.go_live(again, 0, &ctx);
        assert_eq!(wall(app), Some(second));
    }

    #[test]
    fn a_songs_own_background_survives_a_restart_and_its_file_deleted_leaves_none() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let ctx = egui::Context::default();
        let look = {
            let (mut app, _) = crate::app::tests::app_on(Library::open(&path).expect("library"));
            let [one, _] = two_songs(&mut app);
            let look = app.backdrop.all_tiles()[0].id;
            let song = song_of(&app, one);
            app.set_library_song_background(song, Some(SongBackground::Look(look)), &ctx);
            look
        };
        let (mut app, _) = crate::app::tests::app_on(Library::open(&path).expect("library"));
        let one = app.items[0].id();
        app.go_live(one, 0, &ctx);
        assert_eq!(look_on_wall(&app), Some(look));
    }

    #[test]
    fn only_favourites_is_a_filter_of_expanded_fundos() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let _ = app.backgrounds_data(&ctx);
        app.ui.state.visibility.fundos = true;
        let look = first_look(app);
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropFavorite(look)]);
        app.apply_settings(&ctx, vec![SettingsIntent::BackdropFilter(1)]);
        app.bg_expanded = true;
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.tiles().len(), 0, "files are no favourites");
        assert_eq!(
            data.looks.iter().map(|look| look.id).collect::<Vec<_>>(),
            [look]
        );
        app.bg_expanded = false;
        let docked = app.backgrounds_data(&ctx);
        assert!(
            !docked.tiles().is_empty() && docked.looks.len() > 1,
            "the strip shows all"
        );
    }

    fn fade_to(app: &PatmosApp) -> patmos_core::OutputState {
        crate::app::with_shared(&app.shared, |shared| shared.fade.to.clone())
    }

    fn show_key(state: &patmos_core::OutputState) -> Option<patmos_core::BackgroundKey> {
        match state {
            patmos_core::OutputState::Show { background, .. } => *background,
            _ => None,
        }
    }

    fn show_text(state: &patmos_core::OutputState) -> Option<&str> {
        match state {
            patmos_core::OutputState::Show { text, .. } => text.as_deref(),
            _ => None,
        }
    }

    fn ask_file(app: &mut PatmosApp, key: MediaId, ctx: &egui::Context) {
        app.preview_mode = true;
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Press {
                key: key.0,
                double: true,
            }],
            &mut actions,
            ctx,
        );
        app.apply_actions(actions, ctx);
        app.sync_background(ctx);
    }

    fn ask_look(app: &mut PatmosApp, id: u64, ctx: &egui::Context) {
        app.preview_mode = true;
        app.apply_background_intents(
            vec![view::BackgroundsIntent::PressLook { id, double: true }],
            &mut Vec::new(),
            ctx,
        );
        app.sync_background(ctx);
    }

    fn first_look(app: &PatmosApp) -> u64 {
        app.backdrop.all_tiles().first().expect("a seeded look").id
    }

    fn put_song_on_air(app: &mut PatmosApp, ctx: &egui::Context) -> patmos_library::ItemId {
        let song = lock_library(&app.library)
            .add_song(&crate::operator::sample_song())
            .expect("song");
        let item = lock_library(&app.library)
            .add_item(app.event.id, song)
            .expect("item");
        app.reload_items().expect("items");
        app.select_item(item);
        app.go_live(item, 0, ctx);
        item
    }

    fn put_image_on_air(
        app: &mut PatmosApp,
        media: MediaId,
        ctx: &egui::Context,
    ) -> patmos_library::ItemId {
        let item = lock_library(&app.library)
            .add_image_item(app.event.id, media)
            .expect("image item");
        app.reload_items().expect("items");
        app.go_live(item, 0, ctx);
        item
    }

    #[test]
    fn a_file_asked_on_air_shows_alone_when_nothing_is_live() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let key = crate::background::media_background_key(fixture.images[0]);
        ask_file(app, fixture.images[0], &ctx);
        let output = fade_to(app);
        assert_eq!(show_key(&output), Some(key), "{output:?}");
        assert_eq!(show_text(&output), None);
        assert_eq!(app.live, None, "no run-order item");
        assert_eq!(
            crate::app::with_shared(&app.shared, |shared| {
                crate::app::shared::current_output(shared)
            }),
            output,
            "the live preview reads the same picture"
        );
    }

    #[test]
    fn a_look_asked_on_air_shows_alone_when_nothing_is_live() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let id = first_look(app);
        ask_look(app, id, &ctx);
        assert!(app.backdrop.on);
        let output = fade_to(app);
        assert!(
            matches!(
                output,
                patmos_core::OutputState::Show {
                    background: Some(_),
                    text: None,
                    ..
                }
            ),
            "{output:?}"
        );
        assert_eq!(app.live, None);
    }

    #[test]
    fn a_file_asked_on_air_changes_behind_a_song_and_keeps_the_text() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        put_song_on_air(app, &ctx);
        let before = fade_to(app);
        let text = show_text(&before).expect("song text").to_owned();
        ask_file(app, fixture.images[0], &ctx);
        let after = fade_to(app);
        assert_eq!(show_text(&after), Some(text.as_str()));
        assert_eq!(
            show_key(&after),
            Some(crate::background::media_background_key(fixture.images[0]))
        );
        assert!(app.live.is_some());
    }

    #[test]
    fn a_look_asked_on_air_changes_behind_a_song_and_keeps_the_text() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        put_song_on_air(app, &ctx);
        let text = show_text(&fade_to(app)).expect("song text").to_owned();
        ask_look(app, first_look(app), &ctx);
        assert!(app.backdrop.on);
        assert_eq!(show_text(&fade_to(app)), Some(text.as_str()));
        assert!(app.live.is_some());
    }

    #[test]
    fn a_file_asked_on_air_takes_over_a_picture() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let picture = put_image_on_air(app, fixture.images[0], &ctx);
        assert_eq!(app.live, Some(picture));
        ask_file(app, fixture.images[1], &ctx);
        assert_eq!(app.live, None, "the picture is no longer live");
        assert_eq!(
            show_key(&fade_to(app)),
            Some(crate::background::media_background_key(fixture.images[1]))
        );
    }

    #[test]
    fn a_look_asked_on_air_takes_over_a_picture() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let picture = put_image_on_air(app, fixture.images[0], &ctx);
        ask_look(app, first_look(app), &ctx);
        assert_eq!(app.live, None);
        assert_ne!(app.live, Some(picture));
        assert!(app.backdrop.on);
        assert!(matches!(
            fade_to(app),
            patmos_core::OutputState::Show {
                background: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn asking_a_file_on_air_lifts_hide_all_and_hide_background() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        put_song_on_air(app, &ctx);
        crate::app::keys::apply_command(
            &app.shared,
            patmos_core::Command::ToggleBlack,
            &ctx,
            app.output_id,
        );
        assert_eq!(fade_to(app), patmos_core::OutputState::Black);
        ask_file(app, fixture.images[0], &ctx);
        assert_ne!(fade_to(app), patmos_core::OutputState::Black);
        assert_eq!(
            show_key(&fade_to(app)),
            Some(crate::background::media_background_key(fixture.images[0]))
        );

        crate::app::keys::apply_command(
            &app.shared,
            patmos_core::Command::ToggleClearBackground,
            &ctx,
            app.output_id,
        );
        assert_eq!(show_key(&fade_to(app)), None);
        ask_file(app, fixture.images[1], &ctx);
        assert_eq!(
            show_key(&fade_to(app)),
            Some(crate::background::media_background_key(fixture.images[1]))
        );
    }

    #[test]
    fn asking_a_look_on_air_lifts_hide_all_and_hide_background() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        put_song_on_air(app, &ctx);
        crate::app::keys::apply_command(
            &app.shared,
            patmos_core::Command::ToggleBlack,
            &ctx,
            app.output_id,
        );
        ask_look(app, first_look(app), &ctx);
        assert_ne!(fade_to(app), patmos_core::OutputState::Black);
        assert!(app.backdrop.on);

        crate::app::keys::apply_command(
            &app.shared,
            patmos_core::Command::ToggleClearBackground,
            &ctx,
            app.output_id,
        );
        ask_look(app, first_look(app), &ctx);
        assert!(show_key(&fade_to(app)).is_some());
    }

    #[test]
    fn use_as_background_with_nothing_on_air_leaves_the_output_black() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        let mut actions = Vec::new();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Publish(fixture.images[0].0)],
            &mut actions,
            &ctx,
        );
        app.apply_actions(actions, &ctx);
        assert_eq!(app.background_override, Some(fixture.images[0]));
        assert_eq!(fade_to(app), patmos_core::OutputState::Black);

        let look = first_look(app);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::UseLook(look)],
            &mut Vec::new(),
            &ctx,
        );
        assert!(app.backdrop.on);
        assert_eq!(fade_to(app), patmos_core::OutputState::Black);

        put_song_on_air(app, &ctx);
        assert_eq!(
            show_key(&fade_to(app)),
            Some(crate::background::media_background_key(fixture.images[0]))
        );
        assert!(show_text(&fade_to(app)).is_some());
    }

    #[test]
    fn startup_with_a_stored_override_leaves_the_output_black() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let _image = {
            let mut library = Library::open(&path).expect("library");
            let file = dir.path().join("kept.png");
            image::RgbImage::from_pixel(32, 18, image::Rgb([30, 40, 80]))
                .save(&file)
                .expect("png");
            let image = library.import_media(&file).expect("media");
            let fundos = library.playlists().expect("lists")[0].id;
            library.add_to_playlist(fundos, image).expect("member");
            let event = library.create_event("2026-12-24", "Culto").expect("event");
            library
                .save_state(&patmos_library::SessionState {
                    event,
                    live_item: None,
                    position: patmos_core::Position::Row(0),
                    clear: patmos_core::Clear::default(),
                    preview_mode: false,
                    background_override: Some(image),
                })
                .expect("state");
            image
        };
        let library = Library::open(&path).expect("reopen");
        let (app, _) = app_on(library);
        assert_eq!(
            app.background_override, None,
            "a background ends with Patmos"
        );
        assert_eq!(fade_to(&app), patmos_core::OutputState::Black);
        assert!(crate::app::with_shared(&app.shared, |shared| shared
            .live
            .is_none()));
    }

    #[test]
    fn f1_takes_a_background_shown_alone_off_the_projector() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        ask_file(app, fixture.images[0], &ctx);
        assert_ne!(fade_to(app), patmos_core::OutputState::Black);
        app.reset_presentation(&ctx);
        assert_eq!(fade_to(app), patmos_core::OutputState::Black);
        assert!(crate::app::with_shared(&app.shared, |shared| shared
            .live
            .is_none()));
    }

    #[test]
    fn a_recording_blocks_putting_a_background_on_air() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        put_song_on_air(app, &ctx);
        app.open_recording();
        assert!(app.recording.is_some());
        let before = fade_to(app);
        ask_file(app, fixture.images[0], &ctx);
        assert_eq!(fade_to(app), before);
        assert_eq!(app.background_override, None);
        ask_look(app, first_look(app), &ctx);
        assert!(!app.backdrop.on);
        assert_eq!(fade_to(app), before);
    }

    fn coloured_images(files: &[(&str, [u8; 3])]) -> (tempfile::TempDir, PatmosApp, Vec<MediaId>) {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library = Library::open(&dir.path().join("patmos.db")).expect("library");
        let mut images = Vec::new();
        for (name, rgb) in files {
            let path = dir.path().join(name);
            image::RgbImage::from_pixel(32, 18, image::Rgb(*rgb))
                .save(&path)
                .expect("png");
            images.push(library.import_media(&path).expect("media"));
        }
        let fundos = library.playlists().expect("lists")[0].id;
        for id in &images {
            library.add_to_playlist(fundos, *id).expect("member");
        }
        let (mut app, _) = app_on(library);
        app.media = lock_library(&app.library).media().expect("media");
        (dir, app, images)
    }

    fn wait_for_thumb_colours(app: &mut PatmosApp) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_secs(5) {
            app.pump_thumbs(&ctx);
            if app.media.iter().all(|media| {
                app.thumb_colours.contains_key(&media.id) || app.thumb_failed.contains(&media.id)
            }) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("thumbnails did not arrive");
    }

    #[test]
    fn a_file_with_no_thumbnail_is_found_by_name_then_joins_colour_results() {
        let (_dir, mut app, images) = coloured_images(&[
            ("Azul.png", [40, 160, 50]),
            ("Cruz.png", [40, 90, 180]),
            ("Campo.png", [50, 140, 55]),
        ]);
        let ctx = egui::Context::default();
        search(&mut app, "azul");
        let before = app.backgrounds_data(&ctx);
        assert_eq!(
            before.tiles.iter().map(|tile| tile.key).collect::<Vec<_>>(),
            [images[0].0],
            "before the thumbnail, only the name matches"
        );
        wait_for_thumb_colours(&mut app);
        let after = app.backgrounds_data(&ctx);
        let keys: Vec<i64> = after.tiles.iter().map(|tile| tile.key).collect();
        assert!(keys.contains(&images[0].0), "name match stays: {keys:?}");
        assert!(keys.contains(&images[1].0), "blue picture joins: {keys:?}");
        assert!(
            !keys.contains(&images[2].0),
            "green picture stays out: {keys:?}"
        );
    }

    #[test]
    fn colour_words_in_pt_and_en_find_the_picture_in_either_language() {
        let (_dir, mut app, images) = coloured_images(&[("Cruz.png", [40, 90, 180])]);
        wait_for_thumb_colours(&mut app);
        let ctx = egui::Context::default();
        for query in ["azul", "blue"] {
            search(&mut app, query);
            let data = app.backgrounds_data(&ctx);
            assert_eq!(data.tiles.len(), 1, "{query}");
            assert_eq!(data.tiles[0].key, images[0].0, "{query}");
        }
        app.tr = crate::i18n::Tr::new("en");
        for query in ["azul", "blue"] {
            search(&mut app, query);
            let data = app.backgrounds_data(&ctx);
            assert_eq!(data.tiles.len(), 1, "en {query}");
        }
    }

    #[test]
    fn the_colour_button_and_a_typed_word_are_the_same_search() {
        let (_dir, mut app, images) =
            coloured_images(&[("Cruz.png", [40, 90, 180]), ("Campo.png", [50, 140, 55])]);
        wait_for_thumb_colours(&mut app);
        let ctx = egui::Context::default();
        search(&mut app, "azul");
        let typed: Vec<i64> = app
            .backgrounds_data(&ctx)
            .tiles
            .iter()
            .map(|tile| tile.key)
            .collect();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Colour(
                super::super::fundo_search::Colour::Blue,
            )],
            &mut Vec::new(),
            &ctx,
        );
        let data = app.backgrounds_data(&ctx);
        assert!(data.colour_on);
        assert_eq!(data.search, "azul");
        let picked: Vec<i64> = data.tiles.iter().map(|tile| tile.key).collect();
        assert_eq!(typed, picked);
        assert_eq!(picked, [images[0].0]);
    }

    #[test]
    fn a_look_search_matches_a_look_by_the_recipe_colours() {
        let mut fixture = fixture();
        let app = &mut fixture.app;
        let ctx = egui::Context::default();
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Filter(Some(
                BackgroundsFilter::Made,
            ))],
            &mut Vec::new(),
            &ctx,
        );
        search(app, "laranja");
        let data = app.backgrounds_data(&ctx);
        assert!(
            data.looks
                .iter()
                .any(|look| look.name.to_lowercase().contains("raios")
                    || look.name.to_lowercase().contains("light")),
            "Light rays is orange in the recipe: {:?}",
            data.looks.iter().map(|look| &look.name).collect::<Vec<_>>()
        );
        search(app, "orange");
        let english = app.backgrounds_data(&ctx);
        assert_eq!(
            data.looks.iter().map(|look| look.id).collect::<Vec<_>>(),
            english.looks.iter().map(|look| look.id).collect::<Vec<_>>(),
            "laranja and orange are the same search"
        );
    }

    fn shown(data: &BackgroundsData) -> Vec<&str> {
        data.order
            .iter()
            .map(|place| match place {
                BackgroundPlace::File(at) => data.tiles[*at].name.as_str(),
                BackgroundPlace::Look(at) => data.looks[*at].name.as_str(),
            })
            .collect()
    }

    #[test]
    fn with_no_filter_files_and_looks_are_one_list_by_name_without_accents() {
        let (_dir, mut app, _) = named_images(&["Zinco.png", "água.png", "Arco.png", "Ábaco.png"]);
        let ctx = egui::Context::default();
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.looks.len(), app.backdrop.look_count());
        let all = shown(&data);
        assert_eq!(all.len(), 4 + data.looks.len());
        let folded: Vec<String> = all
            .iter()
            .map(|name| patmos_library::normalise(name))
            .collect();
        assert!(folded.is_sorted(), "{all:?}");
        let files: Vec<&str> = data.tiles.iter().map(|tile| tile.name.as_str()).collect();
        assert_eq!(files, ["Ábaco.png", "água.png", "Arco.png", "Zinco.png"]);
        let look = all.iter().position(|name| *name == "Raios de luz");
        let last = all.iter().position(|name| *name == "Zinco.png");
        assert!(look < last, "a look stands among the files: {all:?}");

        app.ui.state.bg_filter = Some(BackgroundsFilter::Images);
        assert!(app.backgrounds_data(&ctx).looks.is_empty());
        search(&mut app, "arco");
        assert_eq!(shown(&app.backgrounds_data(&ctx)), ["Arco.png"]);
        app.ui.state.bg_filter = Some(BackgroundsFilter::Videos);
        assert!(shown(&app.backgrounds_data(&ctx)).is_empty());
        app.ui.state.bg_filter = None;
        assert!(shown(&app.backgrounds_data(&ctx)).contains(&"Arco.png"));
    }

    #[test]
    fn by_colour_goes_around_the_wheel_and_a_file_with_no_colour_yet_goes_last() {
        let (_dir, mut app, _) = coloured_images(&[
            ("A preto.png", [6, 6, 6]),
            ("B azul.png", [40, 90, 180]),
            ("C branco.png", [250, 250, 250]),
            ("D vermelho.png", [200, 20, 20]),
            ("E azul.png", [44, 90, 180]),
            ("F verde.png", [40, 160, 50]),
        ]);
        let ctx = egui::Context::default();
        app.ui.state.bg_filter = Some(BackgroundsFilter::Images);
        app.apply_background_intents(
            vec![view::BackgroundsIntent::Sort(BackgroundsSort::Colour)],
            &mut Vec::new(),
            &ctx,
        );
        let before = app.backgrounds_data(&ctx);
        assert_eq!(shown(&before)[0], "A preto.png", "by name until they come");
        wait_for_thumb_colours(&mut app);
        let wheel = [
            "D vermelho.png",
            "F verde.png",
            "B azul.png",
            "E azul.png",
            "C branco.png",
            "A preto.png",
        ];
        assert_eq!(shown(&app.backgrounds_data(&ctx)), wheel);
        let red = app.media.iter().find(|file| file.name == "D vermelho.png");
        let red = red.expect("red").id;
        app.thumb_colours.remove(&red);
        let last = app.backgrounds_data(&ctx);
        assert_eq!(shown(&last).last(), Some(&"D vermelho.png"));
    }

    #[test]
    fn a_video_exported_from_a_look_is_under_criados_and_under_videos() {
        let (_dir, mut app, images) = named_images(&["culto.png", "exportado.png"]);
        let ctx = egui::Context::default();
        // The list needs no real video: only its kind and its bytes' digest.
        for file in &mut app.media {
            file.kind = MediaKind::Video;
        }
        let made = app.media.iter().find(|file| file.id == images[1]);
        let digest = made.expect("the file").sha256.clone();
        app.backdrop.set_exported(digest.clone());
        app.note_made_video();
        let looks = app.backdrop.look_count();
        app.ui.state.bg_filter = Some(BackgroundsFilter::Made);
        let data = app.backgrounds_data(&ctx);
        assert_eq!(data.tiles.len(), 1);
        assert_eq!(data.tiles[0].name, "exportado.png");
        assert_eq!(data.looks.len(), looks);
        app.ui.state.bg_filter = Some(BackgroundsFilter::Videos);
        assert_eq!(app.backgrounds_data(&ctx).tiles.len(), 2);
        app.writer.flush();
        let kept = made_videos(&lock_library(&app.library));
        assert!(kept.contains(&digest), "a restart still knows it");
    }

    #[test]
    fn desfazer_in_the_fundo_editor_gives_back_every_change_one_at_a_time() {
        let mut fixture = fixture();
        let ctx = egui::Context::default();
        let app = &mut fixture.app;
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropNew]);
        let first = app.backdrop.draft().clone();
        assert!(!app.backdrop.can_undo());
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropBrightness(0.2)]);
        let second = app.backdrop.draft().clone();
        app.apply_settings(
            &ctx,
            vec![view::SettingsIntent::BackdropName("Noite".into())],
        );
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropUndo]);
        assert_eq!(app.backdrop.typed_name(), None);
        assert_eq!(app.backdrop.draft(), &second);
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropUndo]);
        assert_eq!(app.backdrop.draft(), &first);
        assert!(!app.backdrop.can_undo());
    }
}
