//! The library panels of the new interface: Músicas, Slides, Mídia and Anúncios. What each
//! shows, what is marked, where "Adicionar ao roteiro atual" puts things, and what the panel's
//! other controls do. The drawing is `view/library.rs`.
//!
//! The target is `PatmosApp::library_target`, set by the run order's add buttons: a section, or
//! `None` for the end of the run order. The run order has no empty slots (a template makes
//! sections only), so the "first empty slot" and "empty slot moves on" rules of the mock have
//! nothing to apply to here.

mod links;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use eframe::egui;
use patmos_library::{
    DeckEntry, ItemId, MediaId, MediaKind, Playlist, PlaylistId, RunItem, SongId, SongIndex,
    normalise,
};

use super::fundo_search::Colour;
use super::fundo_search::colours_of_recipe;
use super::imports::{After, Batch};
use super::library_items::{Entry, Kind, Order, Query, find};
use super::song_detail::EditorRequest;
use super::view::{self, RunLibrary, Topic};
use super::{PatmosApp, Swatch, library_notice, lock_library};

/// What the operator marked to add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) enum Pick {
    /// A song on one of its versions. `None` is the first.
    Song(SongId, Option<patmos_library::VersionId>),
    Media(MediaId),
    Deck(DeckEntry),
    Announcement(i64),
    /// A saved fundo animado.
    Look(u64),
}

/// One row of a list, before it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Listed {
    /// Which list it is of. In "Tudo" the rows are of every kind.
    kind: RunLibrary,
    /// A song, a media file, an announcement, or the index of a deck.
    key: i64,
    /// Where the row's data is: the song index, `media`, `decks` or the announcements.
    at: usize,
    /// A song only its lyrics answered: the row shows the line.
    by_lyrics: bool,
}

/// What a list was made from. While it is the same, the list is not filtered again.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ListKey {
    kind: RunLibrary,
    search: String,
    filter: usize,
    collection: Option<usize>,
    by_name: bool,
    /// The serial of the songs, or of the media, and the one of the playlists and decks.
    data: (u64, u64),
    len: usize,
}

/// What the panels keep between frames.
#[derive(Default)]
pub(in crate::app) struct LibraryPanel {
    /// The looks there were when "Criar" opened the editor: a new one is chosen.
    pub(in crate::app) awaiting_look: Option<Vec<u64>>,
    /// "Tudo" shows only the fundos animados: the tab of that name.
    looks_only: bool,
    /// "Tudo" shows only what can go behind the words: where Fundos' expand button leads.
    backgrounds_only: bool,
    /// The fundo animado moving in the panel, and since when.
    playing: Option<(u64, Instant)>,
    /// The fundo animado each made file came from.
    made_from: HashMap<MediaId, u64>,
    pub(in crate::app) picked: Vec<Pick>,
    /// Where Shift+click chooses from: the key of the last row clicked.
    anchor: Option<i64>,
    /// The rows of each tab, and what they were made from: Músicas, Slides, Mídia, Mídia
    /// narrowed by its filter or a collection, and the wall of "Tudo".
    listed: [Option<(ListKey, Rc<[Listed]>)>; 7],
    /// Changes when the playlists or the decks are read again.
    lists_serial: u64,
    /// The search field had the keyboard when the last frame ended.
    pub(in crate::app) searching: bool,
    /// Rows side by side in the list, as last drawn: what ↑ and ↓ step over.
    pub(in crate::app) across: usize,
    /// Scroll the list to this row once.
    reveal: Option<usize>,
    /// Select the text of the search when it takes the focus.
    select_search: bool,
    /// How many times a list was filtered.
    #[cfg(test)]
    filtered: usize,
    /// The name of a new collection while it is typed; `None` when no field is open.
    naming: Option<String>,
    /// Mídia: Tudo (0), Imagens (1) or Vídeos (2).
    filter: usize,
    /// "Tudo" stands by name.
    by_name: bool,
    /// What "Tudo" is kept to.
    only: Option<Kept>,
    /// Mídia: the collection shown, by its index in `playlists`; `None` is all the media.
    collection: Option<usize>,
    /// The library topic on screen, so opening another one starts clean.
    shown: Option<Topic>,
    playlists: Vec<Playlist>,
    members: HashMap<PlaylistId, HashSet<MediaId>>,
    pub(in crate::app) decks: Vec<DeckEntry>,
    /// Media count the playlists were read for.
    media_seen: usize,
    /// The song shown beside the list in Músicas.
    pub(in crate::app) detail: Option<SongId>,
    /// The version whose lyrics show in the detail window. `None` until the window resolves it
    /// (the marked version, else the first).
    pub(in crate::app) looking: Option<patmos_library::VersionId>,
    /// The song and version "Mostrar agora" opened. Kept after the library closes, so an edit
    /// writes that version and the click that puts the song on air adds it.
    /// The line of a song that a search found, until another song is searched for.
    pub(in crate::app) line: Option<(SongId, String)>,
    pub(in crate::app) plain_version: Option<(SongId, patmos_library::VersionId)>,
    /// The name being typed while the version looked at is renamed.
    pub(in crate::app) rename: Option<String>,
    /// What the detail window reads from the library, kept between frames.
    pub(in crate::app) cache: Option<super::song_detail::Cache>,
    /// A version waiting for the confirmation of "Apagar".
    pub(in crate::app) delete_version: Option<super::song_detail::PendingDelete>,
}

/// What a fundo animado's tile shows. `still` is `None` until it is painted, or with no GPU.
struct LookShown {
    name: String,
    live: bool,
    favorite: bool,
    deletable: bool,
    renamable: bool,
    still: Option<egui::TextureHandle>,
    /// How far the video being made of it is.
    percent: Option<u32>,
}

/// One row, copied out of the application so the view can borrow it.
struct RowData {
    kind: RunLibrary,
    /// The words of the first slide, for the picture of a song or an announcement.
    slide: String,
    key: i64,
    title: String,
    detail: String,
    /// The line of the lyrics the search found, in place of `detail`.
    found: Option<patmos_library::FoundLine>,
    tags: Vec<String>,
    on: bool,
    in_run: bool,
    swatch: Option<Swatch>,
    behind: Option<Swatch>,
    pixels: Option<[u32; 2]>,
    lists: Vec<bool>,
    file: bool,
    live: bool,
}

/// What "Tudo" is kept to, by what does not move when the collections are read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    Collection(PlaylistId),
    Colour(Colour),
    Favourites,
}

/// The bit of `library_list` that says this kind is a list.
fn view_bit(kind: RunLibrary) -> u8 {
    1 << kind as u8
}

/// The open library panel, copied out of the application.
pub(in crate::app) struct LibraryData {
    kind: RunLibrary,
    targets: Vec<String>,
    target_ids: Vec<ItemId>,
    target: Option<usize>,
    listed: Rc<[Listed]>,
    /// The index `listed` points into, for Músicas.
    /// The fundos animados of the wall, by their number.
    looks: HashMap<u64, LookShown>,
    songs: Arc<SongIndex>,
    reveal: Option<usize>,
    select_search: bool,
    /// How many each tab found, while something is typed.
    found: Option<[usize; view::LIBRARY_TAB_COUNT]>,
    playlists: Vec<String>,
    counts: Vec<usize>,
    total: usize,
    collection: Option<usize>,
    filter: usize,
    by_name: bool,
    as_list: bool,
    only: Option<view::LibraryOnly>,
    can_undo: Option<bool>,
    chosen: Option<usize>,
    naming: Option<String>,
    search: String,
    marked: usize,
    locked: bool,
    empty: String,
    action: Option<String>,
    fundo_action: Option<String>,
    focus_search: bool,
    preview: Option<super::song_detail::DetailData>,
    playing: Option<view::FundoPicture>,
    /// "Ligado a": the names, and what each one chooses.
    links: Vec<String>,
    link_picks: Vec<Pick>,
    video_percent: Option<u32>,
    hint: String,
    plain: bool,
    announce: Option<AnnounceShown>,
    /// The songs with a background of their own.
    worn: Vec<i64>,
}

/// The Anúncios editor, owned so the view can borrow it for the frame.
struct AnnounceShown {
    chosen: bool,
    name: String,
    text: String,
    pos: patmos_core::announce::AnnouncePos,
    motion: patmos_core::announce::AnnounceMotion,
    secs: Option<u32>,
    on_air: bool,
    focus_text: bool,
    output_aspect: f32,
}

/// The rows of [`LibraryData`], each built when the view draws it.
pub(in crate::app) struct LibraryRows<'a> {
    app: &'a PatmosApp,
    data: &'a LibraryData,
}

fn shown_swatch(swatch: &Swatch) -> view::RunSwatch<'_> {
    match swatch {
        Swatch::Image(texture) => view::RunSwatch::Image(texture),
        Swatch::Film => view::RunSwatch::Film,
        Swatch::Pending => view::RunSwatch::Pending,
    }
}

impl view::LibraryRowSource for LibraryRows<'_> {
    fn len(&self) -> usize {
        self.data.listed.len()
    }

    fn row(&self, index: usize, draw: &mut dyn FnMut(&view::LibraryRow<'_>)) {
        let Some(row) = self.app.library_row(self.data, index) else {
            return;
        };
        draw(&view::LibraryRow {
            kind: row.kind,
            slide: &row.slide,
            key: row.key,
            title: &row.title,
            detail: &row.detail,
            found: row.found.as_ref(),
            tags: &row.tags,
            on: row.on,
            in_run: row.in_run,
            swatch: row.swatch.as_ref().map(shown_swatch),
            behind: row.behind.as_ref().map(shown_swatch),
            lists: &row.lists,
            file: row.file,
            pixels: row.pixels,
            live: row.live,
        });
    }
}

impl LibraryPanel {
    /// The decks and the playlists were not read yet.
    pub(in crate::app) fn never_read(&self) -> bool {
        self.lists_serial == 0
    }
}

impl LibraryRows<'_> {
    pub(in crate::app) fn state(&self) -> view::LibraryState<'_> {
        self.data.state(self)
    }
}

impl LibraryData {
    /// How many items "Adicionar" would add, for the tests.
    #[cfg(test)]
    pub(in crate::app) fn marked(&self) -> usize {
        self.marked
    }

    fn state<'a>(&'a self, rows: &'a LibraryRows<'a>) -> view::LibraryState<'a> {
        view::LibraryState {
            worn: &self.worn,
            kind: self.kind,
            targets: &self.targets,
            target: self.target,
            search: &self.search,
            rows,
            reveal: self.reveal,
            select_search: self.select_search,
            found: self.found,
            playlists: &self.playlists,
            counts: &self.counts,
            total: self.total,
            collection: self.collection,
            filter: self.filter,
            by_name: self.by_name,
            as_list: self.as_list,
            only: self.only,
            can_undo: self.can_undo,
            chosen: self.chosen,
            naming: self.naming.as_deref(),
            marked: self.marked,
            locked: self.locked,
            empty: &self.empty,
            action: self.action.as_deref(),
            fundo_action: self.fundo_action.as_deref(),
            focus_search: self.focus_search,
            preview: self
                .preview
                .as_ref()
                .map(super::song_detail::DetailData::state),
            playing: self.playing.as_ref(),
            links: &self.links,
            video_percent: self.video_percent,
            hint: &self.hint,
            plain: self.plain,
            announce: self.announce.as_ref().map(|edit| view::AnnounceEdit {
                chosen: edit.chosen,
                name: &edit.name,
                text: &edit.text,
                pos: edit.pos,
                motion: edit.motion,
                secs: edit.secs,
                on_air: edit.on_air,
                focus_text: edit.focus_text,
                output_aspect: edit.output_aspect,
            }),
        }
    }
}

/// Where an added item goes: the end of the chosen section (before the next header), else the end
/// of the run order. The special "Anúncios" section stays last, so a loose item goes before it,
/// and before the fixed sections that come there: a loose item is never fixed by where it falls.
pub(in crate::app) fn insert_index(items: &[RunItem], target: Option<ItemId>) -> usize {
    if let Some(target) = target
        && let Some(at) = items.iter().position(|item| item.id() == target)
        && items[at].is_section()
    {
        return items[at + 1..]
            .iter()
            .position(RunItem::is_section)
            .map_or(items.len(), |next| at + 1 + next);
    }
    let mut at = items
        .iter()
        .position(|item| matches!(item, RunItem::Section(section) if section.special))
        .unwrap_or(items.len());
    while let Some(head) = items[..at].iter().rposition(RunItem::is_section) {
        if !matches!(&items[head], RunItem::Section(section) if section.fixed) {
            break;
        }
        at = head;
    }
    at
}

/// Rows of every kind share one choice in "Tudo", so a key says its kind too: the kind is in the
/// high bits, far above any id of the library.
const KIND_SHIFT: u32 = 56;

fn key_in_all(kind: RunLibrary, key: i64) -> i64 {
    let kind = match kind {
        RunLibrary::All | RunLibrary::Songs => 0,
        RunLibrary::Slides => 1,
        RunLibrary::Media => 2,
        RunLibrary::Announcements => 3,
        RunLibrary::Looks => 4,
    };
    key | (kind << KIND_SHIFT)
}

fn kind_and_key(key: i64) -> (RunLibrary, i64) {
    let kind = match key >> KIND_SHIFT {
        0 => RunLibrary::Songs,
        1 => RunLibrary::Slides,
        2 => RunLibrary::Media,
        4 => RunLibrary::Looks,
        _ => RunLibrary::Announcements,
    };
    (kind, key & ((1 << KIND_SHIFT) - 1))
}

fn gesture_in_all(
    kind: RunLibrary,
    gesture: patmos_core::Gesture<i64>,
) -> patmos_core::Gesture<i64> {
    use patmos_core::Gesture;
    match gesture {
        Gesture::Click(key) => Gesture::Click(key_in_all(kind, key)),
        Gesture::Toggle(key) => Gesture::Toggle(key_in_all(kind, key)),
        Gesture::Range(key) => Gesture::Range(key_in_all(kind, key)),
        Gesture::Right(key) => Gesture::Right(key_in_all(kind, key)),
        other => other,
    }
}

fn topic_of(kind: RunLibrary) -> Topic {
    match kind {
        // Fundos animados have no page of their own yet: they are on "Tudo".
        RunLibrary::All | RunLibrary::Looks => Topic::Library,
        RunLibrary::Songs => Topic::Songs,
        RunLibrary::Slides => Topic::Slides,
        RunLibrary::Media => Topic::Media,
        RunLibrary::Announcements => Topic::Announcements,
    }
}

pub(in crate::app) fn library_topic(topic: Option<Topic>) -> Option<RunLibrary> {
    match topic? {
        Topic::Library => Some(RunLibrary::All),
        Topic::Songs => Some(RunLibrary::Songs),
        Topic::Slides => Some(RunLibrary::Slides),
        Topic::Media => Some(RunLibrary::Media),
        Topic::Announcements => Some(RunLibrary::Announcements),
        _ => None,
    }
}

impl PatmosApp {
    /// What the open library panel shows, or `None` when the topic is not a library.
    pub(in crate::app) fn library_data(&mut self, ctx: &egui::Context) -> Option<LibraryData> {
        let topic = self.floating.topic();
        let Some(kind) = library_topic(topic) else {
            // "Editar" comes back to the library as it was: what is marked and searched stays.
            if self.edit_file.is_none() && self.edit_deck.is_none() && self.edit_fundo.is_none() {
                self.library_panel.shown = None;
            }
            return None;
        };
        let turned = self.library_panel.shown != topic;
        if turned {
            // Another tab keeps what was typed. Opening the library starts with an empty search.
            // Both start with nothing marked.
            if self.library_panel.shown.is_none() {
                self.search.clear();
            }
            self.library_panel.shown = topic;
            self.library_panel.picked.clear();
            self.library_panel.anchor = None;
            self.library_panel.detail = None;
            self.library_panel.looking = None;
            self.library_panel.rename = None;
            self.library_panel.cache = None;
            self.library_panel.naming = None;
            self.refresh_library_lists();
        } else if self.library_panel.media_seen != self.media.len() {
            self.refresh_library_lists();
        }
        // The chosen section may be gone.
        let sections: Vec<(ItemId, String)> = self
            .items
            .iter()
            .filter_map(|item| match item {
                RunItem::Section(section) if !section.special => {
                    Some((section.id, section.name.clone()))
                }
                _ => None,
            })
            .collect();
        let target = self
            .library_target
            .and_then(|id| sections.iter().position(|(section, _)| *section == id));
        let typing = !self.search.trim().is_empty();
        let arrived = self.song_search.pump(&self.library, &self.summaries, ctx);
        // The text was typed on another tab, or before the lyrics arrived.
        if typing && (turned || arrived && self.library_panel.picked.is_empty()) {
            self.choose_first();
        }
        let found = self.tab_counts(kind, typing);
        let listed = self.listed(kind);
        let panel = &self.library_panel;
        let empty = match kind {
            RunLibrary::All if panel.looks_only && !typing => self.tr.t("lib-looks-empty"),
            RunLibrary::All if typing => self.tr.t_args(
                "lib-nothing-named",
                &[("name", self.search.trim().to_owned())],
            ),
            RunLibrary::All | RunLibrary::Looks => self.tr.t("lib-all-empty"),
            RunLibrary::Songs if self.summaries.is_empty() => self.tr.t("library-empty"),
            RunLibrary::Songs => self.tr.t("library-no-match"),
            RunLibrary::Media if !self.search.is_empty() => self.tr.t("lib-no-match"),
            RunLibrary::Media => self.tr.t("media-empty"),
            RunLibrary::Slides if !self.search.is_empty() => self.tr.t("lib-no-match"),
            RunLibrary::Slides => self.tr.t("lib-slides-empty"),
            RunLibrary::Announcements if !self.search.is_empty() => self.tr.t("lib-no-match"),
            RunLibrary::Announcements => self.tr.t("an-none"),
        };
        // Slides, Anúncios and an empty Músicas have their "new" rows right under the text.
        let typed = self.search.trim();
        let fundo_action = (kind == RunLibrary::All && !typed.is_empty()).then(|| {
            self.tr
                .t_args("lib-create-look-named", &[("name", typed.to_owned())])
        });
        let action = match kind {
            RunLibrary::All if panel.looks_only => None,
            RunLibrary::All | RunLibrary::Songs if !typed.is_empty() => Some(
                self.tr
                    .t_args("lib-create-song", &[("name", typed.to_owned())]),
            ),
            RunLibrary::Media if typed.is_empty() => Some(self.tr.t("lib-import-media")),
            _ => None,
        };
        // The one file or deck chosen is named; of several, how many.
        let note = match (kind, panel.picked.as_slice()) {
            (RunLibrary::Media, [Pick::Media(id)]) => {
                self.media.iter().find(|item| item.id == *id).map(|item| {
                    match (item.kind, item.duration_ms) {
                        (MediaKind::Video, Some(ms)) => {
                            format!("{} · {}", item.name, crate::media::format_duration(ms))
                        }
                        _ => item.name.clone(),
                    }
                })
            }
            (RunLibrary::Slides, [Pick::Deck(deck)]) => Some(deck.name.clone()),
            _ => None,
        };
        let one_media = kind == RunLibrary::Media && panel.picked.len() == 1;
        let hint = match (kind, panel.picked.len(), note) {
            (RunLibrary::Announcements, ..) => self.tr.t("an-hint"),
            (_, _, Some(note)) => note,
            (_, many, _) if many > 1 => self.tr.t_count("lib-hint-chosen", many),
            (RunLibrary::All | RunLibrary::Looks, ..) => self.tr.t("lib-hint-all"),
            (RunLibrary::Songs, ..) => self.tr.t("lib-hint-songs"),
            (RunLibrary::Media, ..) => self.tr.t("lib-hint-media"),
            (RunLibrary::Slides, ..) => self.tr.t("lib-hint-slides"),
        };
        let counts = panel
            .playlists
            .iter()
            .map(|list| panel.members.get(&list.id).map_or(0, HashSet::len))
            .collect();
        let total = self.media.len();
        let (collection, filter, naming) = (panel.collection, panel.filter, panel.naming.clone());
        let by_name = panel.by_name;
        let picked_len = panel.picked.len();
        let one_pick = matches!(
            panel.picked.as_slice(),
            [Pick::Song(..) | Pick::Media(_) | Pick::Deck(_)]
        );
        let one_deck = matches!(panel.picked.as_slice(), [Pick::Deck(_)]);
        // On "Tudo" the one song chosen is previewed as on Letras.
        let alone = match (kind, self.library_panel.picked.as_slice()) {
            (RunLibrary::All, [Pick::Song(song, _)]) => Some(*song),
            _ => None,
        };
        // Once, not every frame: it reads the marked version.
        if alone.is_some() && alone != self.library_panel.detail {
            self.show_song(alone);
        }
        let looks = if kind == RunLibrary::All {
            self.wall_looks(ctx)
        } else {
            HashMap::new()
        };
        if kind == RunLibrary::All
            && self.floating.sheet() != Some(view::Sheet::Fundo)
            && let Some(before) = self.library_panel.awaiting_look.take()
        {
            // Closed without saving: there is nothing new to choose.
            let mut made = self.backdrop.all_tiles().into_iter().map(|tile| tile.id);
            if let Some(id) = made.rfind(|id| !before.contains(id))
                && looks.contains_key(&id)
            {
                self.show_brought(vec![Pick::Look(id)]);
            }
        }
        if kind == RunLibrary::All {
            self.library_panel
                .picked
                .retain(|pick| !matches!(pick, Pick::Look(id) if !looks.contains_key(id)));
        }
        let playing = self.play_chosen_look(ctx, kind);
        let preview = if kind == RunLibrary::Songs || alone.is_some() {
            self.detail_data()
        } else {
            None
        };
        let announcement_on_air = self.announce.selected_id().is_some_and(|chosen| {
            self.on_air_keys()
                .iter()
                .any(|(announcement, _)| *announcement == chosen)
        });
        let plain = match kind {
            RunLibrary::All => one_pick,
            RunLibrary::Looks => false,
            RunLibrary::Songs => preview.is_some(),
            RunLibrary::Media => one_media,
            RunLibrary::Slides => one_deck,
            RunLibrary::Announcements => {
                announcement_on_air
                    || self.announce.selected_id().is_some()
                        && !self.announce.text().trim().is_empty()
            }
        };
        let announce = (kind == RunLibrary::Announcements).then(|| {
            let look = self.announce.editor_look();
            AnnounceShown {
                chosen: self.announce.selected_id().is_some(),
                name: self.announce.name().to_owned(),
                text: self.announce.text().to_owned(),
                pos: look.pos,
                motion: look.motion,
                secs: look.secs,
                on_air: announcement_on_air,
                focus_text: std::mem::take(&mut self.announce.focus_text),
                output_aspect: self.output_aspect(),
            }
        });
        let marked = if kind == RunLibrary::Announcements {
            usize::from(self.announce.selected_id().is_some())
        } else {
            picked_len
        };
        let chosen = self.chosen_row(kind, &listed);
        let (links, link_picks) = chosen
            .filter(|_| marked == 1)
            .and_then(|at| listed.get(at))
            .map(|row| self.links_of(row.kind, row.key))
            .unwrap_or_default()
            .into_iter()
            .unzip();
        let reveal = self.library_panel.reveal.take();
        let select_search = std::mem::take(&mut self.library_panel.select_search);
        let panel = &self.library_panel;
        Some(LibraryData {
            kind,
            targets: sections.iter().map(|(_, name)| name.clone()).collect(),
            target_ids: sections.iter().map(|(id, _)| *id).collect(),
            target,
            listed,
            chosen,
            songs: Arc::clone(self.song_search.index()),
            looks,
            reveal,
            select_search,
            found,
            playlists: panel
                .playlists
                .iter()
                .map(|list| super::backgrounds_panel::playlist_label(&self.tr, list))
                .collect(),
            counts,
            total,
            collection,
            // On "Tudo" the filter says which of its two tabs is up.
            filter: if kind == RunLibrary::All && panel.backgrounds_only {
                // No tab is lit.
                2
            } else if kind == RunLibrary::All {
                usize::from(panel.looks_only)
            } else {
                filter
            },
            by_name,
            can_undo: (kind == RunLibrary::Announcements).then_some(!self.announce_undo.is_empty()),
            as_list: self.ui.state.library_list & view_bit(kind) != 0,
            only: panel.only.and_then(|kept| match kept {
                Kept::Collection(id) => panel
                    .playlists
                    .iter()
                    .position(|list| list.id == id)
                    .map(view::LibraryOnly::Collection),
                Kept::Colour(colour) => Some(view::LibraryOnly::Colour(colour)),
                Kept::Favourites => Some(view::LibraryOnly::Favourites),
            }),
            naming,
            search: self.search.clone(),
            marked,
            locked: self.run_locked,
            empty,
            action,
            fundo_action,
            focus_search: self.focus_search,
            preview,
            playing,
            links,
            link_picks,
            video_percent: self.backdrop.export_percent().filter(|_| self.making_video),
            hint,
            plain,
            announce,
            worn: self.song_backgrounds.keys().map(|song| song.0).collect(),
        })
    }

    /// Opens the library page on `kind` with nothing typed, ready to choose a row.
    pub(in crate::app) fn open_library_on(&mut self, kind: RunLibrary) {
        let topic = topic_of(kind);
        self.floating.open_topic(topic);
        if self.library_panel.shown != Some(topic) {
            self.library_panel.shown = Some(topic);
            self.refresh_library_lists();
        }
        self.clear_choice();
        self.search.clear();
        self.library_panel.filter = 0;
        self.library_panel.looks_only = false;
        self.library_panel.backgrounds_only = false;
        self.library_panel.collection = None;
        self.library_panel.naming = None;
    }

    /// The library on images, videos and fundos animados: what "expand" on Fundos leads to.
    pub(in crate::app) fn open_library_backgrounds(&mut self) {
        self.open_library_on(RunLibrary::All);
        self.library_panel.backgrounds_only = true;
    }

    /// Scrolls the open list to the row `key`.
    pub(in crate::app) fn reveal_in_library(&mut self, kind: RunLibrary, key: i64) {
        self.library_panel.reveal = self.listed(kind).iter().position(|row| row.key == key);
    }

    /// Reads the playlists, who is in them and the deck library again.
    /// The Músicas panel open on `song` with `version` marked and its detail window beside it:
    /// where a saved song or version leaves the operator, ready for "Adicionar".
    pub(in crate::app) fn open_songs_on(
        &mut self,
        song: SongId,
        version: patmos_library::VersionId,
    ) {
        self.floating.open_topic(Topic::Songs);
        if self.library_panel.shown != Some(Topic::Songs) {
            self.library_panel.shown = Some(Topic::Songs);
            self.refresh_library_lists();
        }
        // The saved song may not match what was typed in the search.
        self.search.clear();
        let panel = &mut self.library_panel;
        panel
            .picked
            .retain(|pick| !matches!(pick, Pick::Song(id, _) if *id == song));
        panel.picked.push(Pick::Song(song, Some(version)));
        panel.detail = Some(song);
        panel.looking = Some(version);
        panel.rename = None;
        panel.cache = None;
    }

    pub(in crate::app) fn refresh_library_lists(&mut self) {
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
        let decks = library.decks().unwrap_or_else(|err| {
            log::warn!("decks: {err}");
            Vec::new()
        });
        let made_from = library.made_from().unwrap_or_else(|err| {
            log::warn!("made from: {err}");
            HashMap::new()
        });
        drop(library);
        self.library_panel.made_from = made_from;
        self.library_panel.playlists = playlists;
        self.library_panel.members = members;
        self.library_panel.decks = decks;
        self.library_panel.lists_serial += 1;
        self.library_panel.media_seen = self.media.len();
        self.refresh_background_lists();
    }

    /// Applies what the library panel asked for.
    pub(in crate::app) fn apply_library_intents(
        &mut self,
        intents: Vec<view::LibraryIntent>,
        data: Option<&LibraryData>,
        ctx: &egui::Context,
    ) {
        use view::LibraryIntent as Intent;
        for intent in intents {
            // A row of "Tudo" says its kind; the rows of a tab are of the tab's.
            let (kind, intent) = match intent {
                Intent::Of(kind, inner) => match *inner {
                    Intent::Click(key) => {
                        (Some(kind), Intent::Choose(patmos_core::Gesture::Click(key)))
                    }
                    inner => (Some(kind), inner),
                },
                intent => (data.map(|data| data.kind), intent),
            };
            let all = self.floating.topic() == Some(Topic::Library);
            match intent {
                // Taken apart above.
                Intent::Of(..) => {}
                Intent::Target(index) => {
                    self.library_target = index
                        .and_then(|index| data.and_then(|data| data.target_ids.get(index)))
                        .copied();
                }
                Intent::Tab(kind) => {
                    if library_topic(self.floating.topic()) == Some(RunLibrary::Announcements) {
                        self.save_announcement_quietly();
                    }
                    if kind == RunLibrary::Media && !self.search.trim().is_empty() {
                        // Everything the search found, not what an older filter leaves of it.
                        self.library_panel.filter = 0;
                        self.library_panel.collection = None;
                    }
                    self.floating.open_topic(topic_of(kind));
                }
                Intent::Link(at) => {
                    let linked = data.and_then(|data| data.link_picks.get(at)).cloned();
                    if let Some(pick) = linked {
                        // "Tudo" has every kind.
                        self.floating.open_topic(Topic::Library);
                        self.library_panel.looks_only = false;
                        self.library_panel.backgrounds_only = false;
                        self.show_brought(vec![pick]);
                    }
                }
                Intent::Plain => self.library_plain(ctx),
                Intent::Undo => self.undo_announcement(ctx),
                Intent::ByName(by_name) => self.library_panel.by_name = by_name,
                Intent::Only(only) => {
                    let panel = &mut self.library_panel;
                    panel.only = only.and_then(|only| match only {
                        view::LibraryOnly::Collection(at) => panel
                            .playlists
                            .get(at)
                            .map(|list| Kept::Collection(list.id)),
                        view::LibraryOnly::Colour(colour) => Some(Kept::Colour(colour)),
                        view::LibraryOnly::Favourites => Some(Kept::Favourites),
                    });
                    panel.picked.clear();
                }
                Intent::AsList(as_list) => {
                    if let Some(kind) = kind {
                        let bit = view_bit(kind);
                        let others = self.ui.state.library_list & !bit;
                        self.ui.state.library_list = others | if as_list { bit } else { 0 };
                    }
                }
                Intent::Filter(filter) => {
                    if library_topic(self.floating.topic()) == Some(RunLibrary::All) {
                        self.library_panel.looks_only = filter == 1;
                        self.library_panel.backgrounds_only = false;
                    } else {
                        self.library_panel.filter = filter.min(2);
                    }
                    self.library_panel.picked.clear();
                }
                Intent::Collection(collection) => {
                    self.library_panel.collection = collection;
                    self.library_panel.picked.clear();
                }
                Intent::StartCollection => self.library_panel.naming = Some(String::new()),
                Intent::CancelCollection => self.library_panel.naming = None,
                Intent::Preview(intent) => self.apply_detail_intents(vec![intent]),
                Intent::Search(text) => self.set_library_search(text),
                Intent::Step { down } => self.step_choice(down),
                Intent::NewSong => self.ask_editor(EditorRequest::NewSong),
                Intent::TextLook => self.open_page(view::Page::TextLook),
                Intent::Edit(key) if kind == Some(RunLibrary::Announcements) => {
                    self.open_library_on(RunLibrary::Announcements);
                    self.apply_announce_intents(vec![view::AnnounceIntent::Select(key)], ctx);
                }
                Intent::Edit(key) => {
                    if kind == Some(RunLibrary::Slides) {
                        let deck = usize::try_from(key)
                            .ok()
                            .and_then(|index| self.library_panel.decks.get(index))
                            .map(|deck| deck.id);
                        if let Some(deck) = deck {
                            self.open_edit_deck(deck);
                        }
                    } else {
                        // A song with one version has no "Editar" in its detail window; this opens
                        // the editor on its first version, or on the one marked for the song.
                        let song = SongId(key);
                        if let Some(version) =
                            self.marked_version(song).or(self.first_version(song))
                        {
                            self.ask_editor(EditorRequest::Edit(version));
                        }
                    }
                }
                Intent::ImportFolder => self.import_picked_folder(),
                Intent::Click(key)
                    if library_topic(self.floating.topic()) == Some(RunLibrary::Announcements) =>
                {
                    self.apply_announce_intents(vec![view::AnnounceIntent::Select(key)], ctx);
                }
                Intent::Click(key) => self.choose_rows(patmos_core::Gesture::Click(key)),
                Intent::Choose(gesture) => self.choose_rows(match kind {
                    Some(kind) if all => gesture_in_all(kind, gesture),
                    _ => gesture,
                }),
                Intent::Export(key) => self.export_song(SongId(key)),
                Intent::SongBackground(key) => {
                    self.choose_library_song_background(SongId(key), ctx);
                }
                Intent::NoSongBackground(key) => {
                    self.set_library_song_background(SongId(key), None, ctx);
                }
                Intent::Delete(key) => match kind {
                    Some(RunLibrary::Songs) => self.pending_delete = Some(SongId(key)),
                    Some(RunLibrary::Media) => self.pending_delete_media = Some(MediaId(key)),
                    Some(RunLibrary::Slides) => {
                        if let Ok(index) = usize::try_from(key) {
                            self.delete_library_deck(index, ctx);
                        }
                    }
                    Some(RunLibrary::Looks) => {
                        // Asks first, as the strip does.
                        if let Ok(id) = u64::try_from(key) {
                            self.apply_settings(
                                ctx,
                                vec![view::SettingsIntent::BackdropDelete(id)],
                            );
                        }
                    }
                    _ => {}
                },
                Intent::Vary(key) => {
                    if let Ok(id) = u64::try_from(key)
                        && self.backdrop.vary_look(id)
                    {
                        let kept = self.backdrop.all_tiles();
                        self.library_panel.awaiting_look =
                            Some(kept.iter().map(|tile| tile.id).collect());
                        self.open_fundo_sheet();
                    }
                }
                Intent::MakeVideo(key) => {
                    if let Ok(id) = u64::try_from(key) {
                        self.make_video_from_look(id);
                    }
                }
                Intent::MakeLyrics(key) => self.make_lyrics_over(MediaId(key)),
                Intent::CopyAnnouncement(key) => self.copy_library_announcement(key),
                Intent::MakeSlides(key) => self.make_slides_from(MediaId(key)),
                Intent::CopyDeck(key) => {
                    if let Ok(index) = usize::try_from(key) {
                        self.copy_library_deck(index);
                    }
                }
                Intent::MakeImage(key) => {
                    if let Ok(id) = u64::try_from(key) {
                        self.make_image_from_look(id);
                    }
                }
                Intent::FavoriteLook(key) => {
                    if let Ok(id) = u64::try_from(key) {
                        self.apply_settings(ctx, vec![view::SettingsIntent::BackdropFavorite(id)]);
                    }
                }
                Intent::RenameCollection(index) => self.begin_collection_rename(index),
                Intent::DeleteCollection(index) => self.delete_collection(index),
                Intent::EditFile(key) => self.open_edit_file(MediaId(key)),
                Intent::EditLook(key) => {
                    if let Ok(id) = u64::try_from(key) {
                        self.open_edit_fundo(ctx, id);
                    }
                }
                Intent::Rename(key) => {
                    if kind == Some(RunLibrary::Looks) {
                        if let Ok(id) = u64::try_from(key)
                            && let Some(stored) = self.backdrop.entry_name(id)
                        {
                            let name = super::settings::display_name(&self.tr, stored);
                            self.name_prompt = Some(super::item_rename::NamePrompt::Look {
                                id,
                                name,
                                fault: None,
                            });
                        }
                    } else if kind == Some(RunLibrary::Media) {
                        self.begin_media_rename(MediaId(key));
                    } else if kind == Some(RunLibrary::Slides)
                        && let Ok(index) = usize::try_from(key)
                    {
                        self.rename_library_deck(index);
                    }
                }
                Intent::Duplicate(key) => {
                    if kind == Some(RunLibrary::Slides)
                        && let Ok(index) = usize::try_from(key)
                    {
                        self.duplicate_library_deck(index);
                    }
                }
                Intent::UseAsBackground(key) => {
                    self.set_event_background(Some(MediaId(key)));
                }
                Intent::PublishMedia(key) => {
                    self.set_background_override(Some(MediaId(key)), ctx);
                }
                Intent::UnpublishMedia => self.set_background_override(None, ctx),
                Intent::SetEncaixe(key, mode) => {
                    let id = MediaId(key);
                    if !self.media_pick.ids.contains(&id) {
                        self.media_pick = patmos_core::Pick {
                            ids: vec![id],
                            anchor: Some(id),
                        };
                    }
                    self.media_list = Some(super::MediaList::Library);
                    self.write_encaixe(mode, ctx);
                }
                Intent::ShowFile(key) => self.reveal_library_file(key, kind),
                Intent::ExportFile(key) => self.export_media_file(MediaId(key)),
                Intent::Add => {
                    if library_topic(self.floating.topic()) == Some(RunLibrary::Announcements) {
                        self.apply_announce_intents(vec![view::AnnounceIntent::Add], ctx);
                    } else if let [Pick::Look(id)] = self.library_panel.picked[..] {
                        // A fundo animado is not an item of the run order: ↵ uses it.
                        self.press_look(id, false, ctx);
                    } else {
                        let mut picks = std::mem::take(&mut self.library_panel.picked);
                        picks.retain(|pick| !matches!(pick, Pick::Look(_)));
                        self.add_picks(picks);
                    }
                    if self.library_panel.searching || !self.search.is_empty() {
                        // Ready for the next search: typing replaces the text.
                        self.focus_search = true;
                        self.library_panel.select_search = true;
                    }
                }
                Intent::NewLook => {
                    let kept = self.backdrop.all_tiles();
                    self.library_panel.awaiting_look =
                        Some(kept.iter().map(|tile| tile.id).collect());
                    self.apply_settings(ctx, vec![view::SettingsIntent::BackdropNew]);
                    self.open_fundo_sheet();
                }
                Intent::NewAnnounce => {
                    let before = self.announce.selected_id();
                    self.apply_announce_intents(vec![view::AnnounceIntent::New], ctx);
                    let made = self.announce.selected_id().filter(|id| before != Some(*id));
                    if let Some(id) = made {
                        // What was typed may not match its name.
                        self.search.clear();
                        let listed = self.listed(RunLibrary::Announcements);
                        self.library_panel.reveal = listed
                            .iter()
                            .position(|row| self.key_of(RunLibrary::Announcements, row) == id);
                    }
                }
                Intent::ChooseFiles => self.choose_media_files(),
                Intent::EmptyAction => {
                    if matches!(kind, Some(RunLibrary::Songs | RunLibrary::All)) {
                        // The first line of the page is the song's title.
                        self.open_new_song_with(format!("{}\n", self.search.trim()));
                    } else {
                        self.choose_media_files();
                    }
                }
                Intent::EmptyFundo => {
                    let name = self.search.trim().to_owned();
                    self.apply_library_intents(vec![view::LibraryIntent::NewLook], data, ctx);
                    self.backdrop.set_typed_name(name);
                }
                Intent::NewDeckImages => self.new_deck_from_files(),
                Intent::NewDeckFolder => self.new_deck_from_folder(),
                Intent::PlaylistName(name) => self.library_panel.naming = Some(name),
                Intent::NewPlaylist => self.new_playlist(),
                Intent::TogglePlaylist { media, playlist } => {
                    let _ = self.toggle_in_playlist(MediaId(media), playlist);
                }
            }
        }
    }

    /// Opens the system file manager on a media file, or on a deck's first image.
    fn reveal_library_file(&mut self, key: i64, kind: Option<RunLibrary>) {
        let media = match kind {
            Some(RunLibrary::Media) => Some(MediaId(key)),
            Some(RunLibrary::Slides) => usize::try_from(key)
                .ok()
                .and_then(|index| self.library_panel.decks.get(index))
                .and_then(|deck| deck.images.first().copied()),
            Some(
                RunLibrary::All | RunLibrary::Songs | RunLibrary::Announcements | RunLibrary::Looks,
            )
            | None => None,
        };
        let Some(media) = media else {
            return;
        };
        let path = self
            .media
            .iter()
            .find(|row| row.id == media)
            .map(|row| row.path.clone());
        let Some(path) = path else {
            return;
        };
        if let Err(err) = crate::reveal::show_in_folder(&path) {
            self.notice.problem({
                log::warn!("show in folder: {err}");
                self.tr.t("show-in-folder-failed")
            });
        }
    }

    /// The rows of the open tab in order, filtered by the search and, in Mídia, by the kind and
    /// the collection. Made again only when one of those or the library changes.
    fn listed(&mut self, kind: RunLibrary) -> Rc<[Listed]> {
        if kind == RunLibrary::All {
            let wall = self.wall_list();
            if self.library_panel.backgrounds_only {
                return wall
                    .iter()
                    .filter(|row| matches!(row.kind, RunLibrary::Media | RunLibrary::Looks))
                    .copied()
                    .collect();
            }
            if self.library_panel.looks_only {
                return wall
                    .iter()
                    .filter(|row| row.kind == RunLibrary::Looks)
                    .copied()
                    .collect();
            }
            return wall;
        }
        let panel = &self.library_panel;
        self.listed_by(kind, panel.filter, panel.collection)
    }

    /// What each tab found, while something is typed.
    fn tab_counts(
        &mut self,
        kind: RunLibrary,
        typing: bool,
    ) -> Option<[usize; view::LIBRARY_TAB_COUNT]> {
        if !typing {
            return None;
        }
        let [songs, slides, images, videos, announcements] = [
            (RunLibrary::Songs, 0),
            (RunLibrary::Slides, 0),
            (RunLibrary::Media, 1),
            (RunLibrary::Media, 2),
            (RunLibrary::Announcements, 0),
        ]
        .map(|(kind, filter)| self.listed_by(kind, filter, None).len());
        let wall = self.wall_list();
        let looks = wall
            .iter()
            .filter(|row| row.kind == RunLibrary::Looks)
            .count();
        let all = if kind == RunLibrary::All {
            wall.len()
        } else {
            songs + slides + images + videos + announcements + looks
        };
        Some([all, songs, images, videos, looks, slides, announcements])
    }

    /// The one fundo animado chosen plays in the panel, and no other (docs/speed.md §2).
    fn play_chosen_look(
        &mut self,
        ctx: &egui::Context,
        kind: RunLibrary,
    ) -> Option<view::FundoPicture> {
        let chosen = match self.library_panel.picked.as_slice() {
            [Pick::Look(id)] if kind == RunLibrary::All => Some(*id),
            _ => None,
        };
        let Some((id, recipe)) = chosen.and_then(|id| Some((id, self.backdrop.look_recipe(id)?)))
        else {
            self.library_panel.playing = None;
            return None;
        };
        let at = Instant::now();
        let started = match self.library_panel.playing {
            Some((playing, since)) if playing == id => since,
            _ => at,
        };
        self.library_panel.playing = Some((id, started));
        // Thirty a second is enough for a small picture of a slow loop.
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
        Some(view::FundoPicture::Moving {
            recipe,
            started,
            at,
        })
    }

    /// The saved fundos animados with their stills, which are painted on a worker.
    fn wall_looks(&mut self, ctx: &egui::Context) -> HashMap<u64, LookShown> {
        if self.backdrop.stills.poll(ctx) {
            ctx.request_repaint();
        }
        self.backdrop
            .kept_tiles()
            .into_iter()
            .map(|tile| {
                let shown = LookShown {
                    name: super::settings::display_name(&self.tr, &tile.stored_name),
                    live: tile.live,
                    favorite: tile.favorite,
                    deletable: self.backdrop.can_delete(tile.id),
                    renamable: self.backdrop.can_rename(tile.id),
                    still: self.backdrop.stills.get(&tile.recipe),
                    percent: self
                        .backdrop
                        .export_percent()
                        .filter(|_| self.making_video && self.video_of == tile.id),
                };
                (tile.id, shown)
            })
            .collect()
    }

    /// The wall of "Tudo": everything, in the order of the last use, kept while nothing that
    /// could change it did. An item just added does not jump away from the pointer.
    fn wall_list(&mut self) -> Rc<[Listed]> {
        let key = ListKey {
            kind: RunLibrary::All,
            by_name: self.library_panel.by_name,
            search: self.search.clone(),
            filter: match self.library_panel.only {
                Some(Kept::Colour(colour)) => colour as usize + 1,
                Some(Kept::Favourites) => usize::MAX,
                _ => 0,
            },
            collection: match self.library_panel.only {
                Some(Kept::Collection(id)) => self
                    .library_panel
                    .playlists
                    .iter()
                    .position(|list| list.id == id),
                _ => None,
            },
            data: (
                self.song_search.serial(),
                self.media_serial
                    .wrapping_add(self.library_panel.lists_serial << 32),
            ),
            len: self.media.len()
                + self.announce.items().len()
                + self
                    .backdrop
                    .kept_tiles()
                    .iter()
                    .map(|tile| 1 + tile.stored_name.len() + 1000 * usize::from(tile.favorite))
                    .sum::<usize>(),
        };
        if let Some((made, rows)) = &self.library_panel.listed[4]
            && *made == key
        {
            return Rc::clone(rows);
        }
        let rows: Rc<[Listed]> = self.wall_rows().into();
        self.library_panel.listed[4] = Some((key, Rc::clone(&rows)));
        rows
    }

    fn wall_rows(&self) -> Vec<Listed> {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let entries = self.wall_entries(&today);
        let index = self.song_search.index();
        let song_at: HashMap<i64, usize> = index
            .search("")
            .into_iter()
            .filter_map(|hit| Some((index.song(hit.at)?.id.0, hit.at)))
            .collect();
        let found_songs: HashMap<i64, bool> = if self.search.trim().is_empty() {
            HashMap::new()
        } else {
            index
                .search(&self.search)
                .into_iter()
                .filter_map(|hit| Some((index.song(hit.at)?.id.0, hit.by_lyrics)))
                .collect()
        };
        let media_at: HashMap<i64, usize> = self
            .media
            .iter()
            .enumerate()
            .map(|(at, media)| (media.id.0, at))
            .collect();
        let decks = &self.library_panel.decks;
        let only = self.library_panel.only;
        let query = Query {
            text: self.search.clone(),
            // A collection that was deleted keeps nothing out.
            collection: match only {
                Some(Kept::Collection(id)) => self
                    .library_panel
                    .playlists
                    .iter()
                    .any(|list| list.id == id)
                    .then_some(id),
                _ => None,
            },
            colour: match only {
                Some(Kept::Colour(colour)) => Some(colour),
                _ => None,
            },
            order: if self.library_panel.by_name {
                Order::Name
            } else {
                Order::Recent
            },
            ..Query::default()
        };
        // A fundo animado is the only thing with a star.
        let favourites: Option<Vec<i64>> = (only == Some(Kept::Favourites)).then(|| {
            self.backdrop
                .kept_tiles()
                .iter()
                .filter(|tile| tile.favorite)
                .filter_map(|tile| i64::try_from(tile.id).ok())
                .collect()
        });
        find(&entries, &query, &found_songs)
            .into_iter()
            .filter_map(|found| {
                let entry = &entries[found.at];
                let (kind, key, at) = match entry.kind {
                    Kind::Song => (RunLibrary::Songs, entry.key, *song_at.get(&entry.key)?),
                    Kind::Image | Kind::Video => {
                        (RunLibrary::Media, entry.key, *media_at.get(&entry.key)?)
                    }
                    Kind::Slides => {
                        let at = decks.iter().position(|deck| deck.id.0 == entry.key)?;
                        (RunLibrary::Slides, at as i64, at)
                    }
                    Kind::Announcement => {
                        let at = self
                            .announce
                            .items()
                            .iter()
                            .position(|item| item.id == entry.key)?;
                        (RunLibrary::Announcements, entry.key, at)
                    }
                    Kind::Look => (RunLibrary::Looks, entry.key, 0),
                };
                if let Some(favourites) = &favourites
                    && !(kind == RunLibrary::Looks && favourites.contains(&key))
                {
                    return None;
                }
                Some(Listed {
                    kind,
                    key,
                    at,
                    by_lyrics: found.by_lyrics,
                })
            })
            .collect()
    }

    fn listed_by(
        &mut self,
        kind: RunLibrary,
        filter: usize,
        collection: Option<usize>,
    ) -> Rc<[Listed]> {
        let panel = &self.library_panel;
        let narrowed = filter != 0 || collection.is_some();
        let (slot, data) = match kind {
            RunLibrary::Songs => (0, (self.song_search.serial(), 0)),
            RunLibrary::Slides => (1, (0, panel.lists_serial)),
            RunLibrary::Media => (
                // Images and videos are counted side by side while something is typed.
                match filter {
                    0 => 2 + usize::from(narrowed),
                    filter => 4 + filter,
                },
                (self.media_serial, panel.lists_serial),
            ),
            // Few, and renamed as they are typed: listed every frame.
            RunLibrary::Announcements | RunLibrary::All | RunLibrary::Looks => {
                return self.list_rows(kind, filter, collection).into();
            }
        };
        let key = ListKey {
            kind,
            search: self.search.clone(),
            filter,
            collection,
            by_name: panel.by_name,
            data,
            len: self.media.len(),
        };
        if let Some((made, rows)) = &panel.listed[slot]
            && *made == key
        {
            return Rc::clone(rows);
        }
        let mut rows = self.list_rows(kind, filter, collection);
        // While something is typed, the best answers stay first.
        if self.search.trim().is_empty() {
            self.order_rows(kind, &mut rows);
        }
        let rows: Rc<[Listed]> = rows.into();
        #[cfg(test)]
        {
            self.library_panel.filtered += 1;
        }
        self.library_panel.listed[slot] = Some((key, Rc::clone(&rows)));
        rows
    }

    /// A tab's rows by the order chosen: the last use, or the name.
    fn order_rows(&self, kind: RunLibrary, rows: &mut [Listed]) {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let entries = self.wall_entries(&today);
        let query = Query {
            order: if self.library_panel.by_name {
                Order::Name
            } else {
                Order::Recent
            },
            ..Query::default()
        };
        let places: HashMap<i64, usize> = find(&entries, &query, &HashMap::new())
            .into_iter()
            .map(|found| &entries[found.at])
            .filter(|entry| match kind {
                RunLibrary::Songs => entry.kind == Kind::Song,
                RunLibrary::Slides => entry.kind == Kind::Slides,
                RunLibrary::Media => matches!(entry.kind, Kind::Image | Kind::Video),
                _ => false,
            })
            .enumerate()
            .map(|(place, entry)| (entry.key, place))
            .collect();
        rows.sort_by_key(|row| {
            let key = match kind {
                // A deck's row is keyed by its place among the decks.
                RunLibrary::Slides => self.library_panel.decks.get(row.at).map(|deck| deck.id.0),
                _ => Some(row.key),
            };
            key.and_then(|key| places.get(&key).copied())
        });
    }

    fn list_rows(&self, kind: RunLibrary, filter: usize, collection: Option<usize>) -> Vec<Listed> {
        let panel = &self.library_panel;
        let query = normalise(&self.search);
        let named = |name: &str| query.is_empty() || normalise(name).contains(&query);
        let plain = |key: i64, at: usize| Listed {
            kind,
            key,
            at,
            by_lyrics: false,
        };
        match kind {
            // Put together from the others by `listed`.
            RunLibrary::All | RunLibrary::Looks => Vec::new(),
            RunLibrary::Songs => {
                let index = self.song_search.index();
                index
                    .search(&self.search)
                    .into_iter()
                    .filter_map(|hit| {
                        Some(Listed {
                            kind,
                            key: index.song(hit.at)?.id.0,
                            at: hit.at,
                            by_lyrics: hit.by_lyrics,
                        })
                    })
                    .collect()
            }
            RunLibrary::Media => {
                let members = collection
                    .and_then(|index| panel.playlists.get(index))
                    .and_then(|list| panel.members.get(&list.id));
                self.media
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| match filter {
                        1 => item.kind != MediaKind::Video,
                        2 => item.kind == MediaKind::Video,
                        _ => true,
                    })
                    .filter(|(_, item)| {
                        collection.is_none() || members.is_some_and(|set| set.contains(&item.id))
                    })
                    .filter(|(_, item)| named(&item.name))
                    .map(|(at, item)| plain(item.id.0, at))
                    .collect()
            }
            RunLibrary::Slides => panel
                .decks
                .iter()
                .enumerate()
                .filter(|(_, deck)| named(&deck.name))
                .map(|(at, _)| plain(at as i64, at))
                .collect(),
            RunLibrary::Announcements => self
                .announce
                .items()
                .iter()
                .enumerate()
                .filter(|(_, item)| named(&item.name))
                .map(|(at, item)| plain(item.id, at))
                .collect(),
        }
    }

    /// Everything the library has, as one list. `today` is `YYYY-MM-DD`.
    pub(in crate::app) fn wall_entries(&self, today: &str) -> Vec<Entry> {
        let panel = &self.library_panel;
        let used = lock_library(&self.library)
            .last_used(today)
            .unwrap_or_else(|err| {
                log::warn!("last used: {err}");
                Default::default()
            });
        let date = |date: Option<&String>| date.cloned().unwrap_or_default();
        let lists = |media: &[MediaId]| -> Vec<PlaylistId> {
            panel
                .playlists
                .iter()
                .filter(|list| {
                    panel
                        .members
                        .get(&list.id)
                        .is_some_and(|set| media.iter().any(|id| set.contains(id)))
                })
                .map(|list| list.id)
                .collect()
        };
        let mut entries = Vec::new();
        let index = self.song_search.index();
        for hit in index.search("") {
            let Some(song) = index.song(hit.at) else {
                continue;
            };
            let mut entry = Entry::new(Kind::Song, song.id.0, song.title.clone(), &song.artist);
            entry.in_run = self
                .items
                .iter()
                .any(|item| item.as_song().is_some_and(|row| row.song == song.id));
            entry.used.date = date(used.songs.get(&song.id));
            entries.push(entry);
        }
        for media in &self.media {
            let kind = match media.kind {
                MediaKind::Image => Kind::Image,
                MediaKind::Video => Kind::Video,
            };
            let mut entry = Entry::new(kind, media.id.0, media.name.clone(), "");
            entry.in_run = self.items.iter().any(|item| match item {
                RunItem::Video(video) => video.media == media.id,
                RunItem::Image(image) => image.media == media.id,
                _ => false,
            });
            entry.colours = self
                .thumb_colours
                .get(&media.id)
                .cloned()
                .unwrap_or_default();
            entry.collections = lists(&[media.id]);
            entry.used.date = date(used.media.get(&media.id));
            entry.used.added = used.added.get(&media.id).copied().unwrap_or_default();
            entries.push(entry);
        }
        for look in self.backdrop.kept_tiles() {
            let name = super::settings::display_name(&self.tr, &look.stored_name);
            let key = i64::try_from(look.id).unwrap_or(i64::MAX);
            let mut entry = Entry::new(Kind::Look, key, name, "");
            entry.colours = colours_of_recipe(&look.recipe.colors);
            entries.push(entry);
        }
        for deck in &panel.decks {
            let mut entry = Entry::new(Kind::Slides, deck.id.0, deck.name.clone(), "");
            entry.in_run = self
                .items
                .iter()
                .any(|item| matches!(item, RunItem::Deck(row) if row.deck == deck.id));
            entry.collections = lists(&deck.images);
            entry.used.date = date(used.decks.get(&deck.id));
            entries.push(entry);
        }
        for item in self.announce.items() {
            let mut entry = Entry::new(Kind::Announcement, item.id, item.name.clone(), "");
            entry.in_run = self
                .items
                .iter()
                .any(|row| matches!(row, RunItem::Announcement(a) if a.announcement == item.id));
            entry.used.date = date(used.announcements.get(&item.id));
            entry.used.announced = item.last_used;
            entries.push(entry);
        }
        entries
    }

    pub(in crate::app) fn library_rows<'a>(&'a self, data: &'a LibraryData) -> LibraryRows<'a> {
        LibraryRows { app: self, data }
    }

    /// Everything one row shows. The view asks for the rows it draws, and only those.
    fn library_row(&self, data: &LibraryData, index: usize) -> Option<RowData> {
        let row = *data.listed.get(index)?;
        let panel = &self.library_panel;
        let used_tag = |used: bool, marked: bool| -> Vec<String> {
            used.then(|| {
                self.tr
                    .t(if marked { "lib-used-again" } else { "lib-used" })
            })
            .into_iter()
            .collect()
        };
        let blank = RowData {
            kind: row.kind,
            slide: String::new(),
            key: row.key,
            title: String::new(),
            detail: String::new(),
            found: None,
            tags: Vec::new(),
            on: false,
            in_run: false,
            swatch: None,
            behind: None,
            pixels: None,
            lists: Vec::new(),
            file: false,
            live: false,
        };
        let pixels = |width: Option<u32>, height: Option<u32>| match (width, height) {
            (Some(width), Some(height)) if width > 0 && height > 0 => Some([width, height]),
            _ => None,
        };
        let all = data.kind == RunLibrary::All;
        Some(match row.kind {
            RunLibrary::All => return None,
            RunLibrary::Looks => {
                let id = u64::try_from(row.key).ok()?;
                let look = data.looks.get(&id)?;
                let live = look.live;
                RowData {
                    title: look.name.clone(),
                    detail: self.tr.t("lib-look"),
                    behind: look.still.clone().map(Swatch::Image),
                    on: panel.picked.contains(&Pick::Look(id)),
                    live,
                    lists: vec![look.favorite, look.deletable, look.renamable],
                    tags: look
                        .percent
                        .map(|percent| format!("{percent} %"))
                        .into_iter()
                        .collect(),
                    ..blank
                }
            }
            RunLibrary::Songs => {
                let summary = data.songs.song(row.at)?;
                let pick = panel.picked.iter().find_map(|pick| match pick {
                    Pick::Song(id, version) if *id == summary.id => Some(*version),
                    _ => None,
                });
                let mut tags: Vec<String> = Vec::new();
                if let Some(Some(_)) = pick
                    && let Some(name) = self.marked_version_name(summary.id)
                {
                    tags.push(name);
                }
                if !summary.has_lyrics {
                    tags.push(self.tr.t("no-lyrics"));
                }
                if summary.unsynced {
                    tags.push(self.tr.t("unsynced"));
                }
                let slide = data
                    .songs
                    .first_lines(row.at, 2)
                    .collect::<Vec<_>>()
                    .join("\n");
                // A look has no still picture yet, so only an image or a video shows.
                let behind = match self.song_backgrounds.get(&summary.id) {
                    Some(patmos_library::SongBackground::Media(media)) => self
                        .background_source(Some(*media))
                        .map(|media| self.swatch_for(media)),
                    _ => None,
                };
                RowData {
                    behind,
                    slide: if slide.is_empty() {
                        summary.title.clone()
                    } else {
                        slide
                    },
                    title: summary.title.clone(),
                    detail: summary.artist.clone(),
                    found: row
                        .by_lyrics
                        .then(|| data.songs.line(row.at, &data.search))
                        .flatten(),
                    tags,
                    on: pick.is_some() || panel.detail == Some(summary.id),
                    in_run: self
                        .items
                        .iter()
                        .any(|item| item.as_song().is_some_and(|song| song.song == summary.id)),
                    ..blank
                }
            }
            RunLibrary::Media => {
                let item = self.media.get(row.at)?;
                let marked = panel.picked.contains(&Pick::Media(item.id));
                let used = self.items.iter().any(|other| match other {
                    RunItem::Video(video) => video.media == item.id,
                    RunItem::Image(image) => image.media == item.id,
                    _ => false,
                });
                RowData {
                    title: item.name.clone(),
                    detail: match (item.kind, item.duration_ms) {
                        (MediaKind::Video, Some(ms)) => crate::media::format_duration(ms),
                        (MediaKind::Video, None) => self.tr.t("find-any-video"),
                        _ => String::new(),
                    },
                    tags: used_tag(used, marked),
                    on: marked,
                    in_run: used,
                    swatch: Some(self.swatch_for(item.id)),
                    pixels: pixels(item.width, item.height),
                    lists: panel
                        .playlists
                        .iter()
                        .map(|list| {
                            panel
                                .members
                                .get(&list.id)
                                .is_some_and(|set| set.contains(&item.id))
                        })
                        .collect(),
                    file: true,
                    ..blank
                }
            }
            RunLibrary::Slides => {
                let deck = panel.decks.get(row.at)?;
                let marked = panel
                    .picked
                    .iter()
                    .any(|pick| matches!(pick, Pick::Deck(other) if other == deck));
                let used = self
                    .items
                    .iter()
                    .any(|item| matches!(item, RunItem::Deck(row) if row.deck == deck.id));
                let first = deck.images.first();
                RowData {
                    title: deck.name.clone(),
                    detail: self.tr.t_count("find-any-images", deck.images.len()),
                    slide: if first.is_none() {
                        deck.name.clone()
                    } else {
                        String::new()
                    },
                    tags: used_tag(used, marked),
                    on: marked,
                    in_run: used,
                    swatch: first.map(|id| self.swatch_for(*id)),
                    pixels: first
                        .and_then(|id| self.media.iter().find(|media| media.id == *id))
                        .and_then(|media| pixels(media.width, media.height)),
                    file: first.is_some(),
                    ..blank
                }
            }
            RunLibrary::Announcements => {
                let item = self.announce.items().get(row.at)?;
                let selected = !all && self.announce.selected_id() == Some(item.id);
                let look = self.announce.look_of(item.id);
                RowData {
                    slide: if all {
                        item.name.clone()
                    } else {
                        String::new()
                    },
                    title: if selected {
                        self.announce.name().to_owned()
                    } else {
                        item.name.clone()
                    },
                    detail: view::detail_line(&self.tr, look.pos, look.motion, look.secs),
                    on: selected || all && panel.picked.contains(&Pick::Announcement(item.id)),
                    live: self.on_air_keys().iter().any(|(id, _)| *id == item.id),
                    ..blank
                }
            }
        })
    }

    /// The search text changed. The first result is chosen, so Enter adds it; with no text,
    /// nothing is chosen.
    pub(in crate::app) fn set_library_search(&mut self, text: String) {
        self.search = text;
        if self.search.trim().is_empty() {
            if library_topic(self.floating.topic()) != Some(RunLibrary::Announcements) {
                self.clear_choice();
            }
        } else {
            self.choose_first();
        }
    }

    fn clear_choice(&mut self) {
        self.library_panel.picked.clear();
        self.library_panel.anchor = None;
        self.show_song(None);
    }

    fn choose_first(&mut self) {
        let Some(kind) = library_topic(self.floating.topic()) else {
            return;
        };
        match self.listed(kind).first() {
            Some(row) => {
                let key = self.key_of(kind, row);
                self.choose_rows(patmos_core::Gesture::Click(key));
                self.library_panel.reveal = Some(0);
            }
            None if kind != RunLibrary::Announcements => self.clear_choice(),
            None => {}
        }
    }

    /// ↑ or ↓ in the search: the row above or below the last one chosen.
    fn step_choice(&mut self, down: bool) {
        let Some(kind) = library_topic(self.floating.topic()) else {
            return;
        };
        let listed = self.listed(kind);
        let Some(last) = listed.len().checked_sub(1) else {
            return;
        };
        let chosen = match kind {
            RunLibrary::Announcements => self.announce.selected_id(),
            _ => self.library_panel.anchor,
        };
        let across = self.library_panel.across.max(1);
        let at = chosen.and_then(|key| listed.iter().position(|row| self.key_of(kind, row) == key));
        let to = match at {
            None => 0,
            Some(at) if down => (at + across).min(last),
            Some(at) => at.saturating_sub(across),
        };
        self.choose_rows(patmos_core::Gesture::Click(self.key_of(kind, &listed[to])));
        self.library_panel.reveal = Some(to);
    }

    /// What a row of the tab `shown` is chosen by.
    fn key_of(&self, shown: RunLibrary, row: &Listed) -> i64 {
        if shown == RunLibrary::All {
            key_in_all(row.kind, row.key)
        } else {
            row.key
        }
    }

    fn pick_key(&self, shown: RunLibrary, pick: &Pick) -> Option<i64> {
        let (kind, key) = match pick {
            Pick::Song(id, _) => (RunLibrary::Songs, id.0),
            Pick::Media(id) => (RunLibrary::Media, id.0),
            Pick::Announcement(id) => (RunLibrary::Announcements, *id),
            Pick::Look(id) => (RunLibrary::Looks, i64::try_from(*id).ok()?),
            Pick::Deck(deck) => (RunLibrary::Slides, self.deck_at(deck)?),
        };
        Some(if shown == RunLibrary::All {
            key_in_all(kind, key)
        } else {
            key
        })
    }

    /// Goes to the files just brought: they are chosen and in view on the page that asked.
    /// Chooses what was just made, on "Tudo" with every kind, and offers to take it back.
    pub(in crate::app) fn finish_made(&mut self, picks: Vec<Pick>, look: u64) {
        let Some(&Pick::Media(made)) = picks.first() else {
            return;
        };
        // It is called what the fundo is called, not what the file was.
        let file = self.media.iter().find(|media| media.id == made);
        if let Some((name, _)) = file.and_then(|media| media.name.rsplit_once('.')) {
            let name = name.to_owned();
            let renamed = lock_library(&self.library).rename_media(made, &name);
            if let Err(err) = renamed.and_then(|()| self.refresh_media()) {
                log::warn!("name of a made image: {err}");
            }
        }
        let kept = lock_library(&self.library).set_made_from(made, look);
        if let Err(err) = kept {
            log::warn!("origin of a made file: {err}");
        }
        self.refresh_library_lists();
        self.library_panel.looks_only = false;
        self.show_brought(picks);
        self.offer_made_undo(made);
    }

    /// The same for slides just made. A deck of that name and those pictures that was there
    /// already is chosen, with nothing to take back.
    pub(in crate::app) fn finish_made_deck(&mut self, made: patmos_library::DeckId) {
        let had = self.library_panel.decks.iter().any(|deck| deck.id == made);
        self.refresh_library_lists();
        let decks = &self.library_panel.decks;
        let Some(deck) = decks.iter().find(|deck| deck.id == made).cloned() else {
            return;
        };
        self.library_panel.looks_only = false;
        let name = deck.name.clone();
        self.show_brought(vec![Pick::Deck(deck)]);
        if !had {
            self.offer_made_deck_undo(made, name);
        }
    }

    pub(in crate::app) fn show_brought(&mut self, mut picks: Vec<Pick>) {
        let Some(
            kind @ (RunLibrary::All
            | RunLibrary::Media
            | RunLibrary::Slides
            | RunLibrary::Announcements),
        ) = library_topic(self.floating.topic())
        else {
            return;
        };
        // A deck just made is picked before the library has given it a number.
        if picks.iter().any(|pick| matches!(pick, Pick::Deck(_))) {
            self.refresh_library_lists();
            for pick in &mut picks {
                let Pick::Deck(deck) = pick else { continue };
                let stored = self
                    .library_panel
                    .decks
                    .iter()
                    .rev()
                    .find(|other| other.name == deck.name && other.images == deck.images);
                if let Some(stored) = stored {
                    *deck = stored.clone();
                }
            }
        }
        // What was typed may not match the new names.
        self.search.clear();
        self.library_panel.anchor = picks.first().and_then(|pick| self.pick_key(kind, pick));
        self.library_panel.picked = picks;
        let listed = self.listed(kind);
        self.library_panel.reveal = self.chosen_row(kind, &listed);
    }

    /// Where the first chosen item stands among `listed`, for the side panel.
    fn chosen_row(&self, shown: RunLibrary, listed: &[Listed]) -> Option<usize> {
        let key = self.pick_key(shown, self.library_panel.picked.first()?)?;
        listed.iter().position(|row| self.key_of(shown, row) == key)
    }

    fn deck_at(&self, deck: &DeckEntry) -> Option<i64> {
        self.library_panel
            .decks
            .iter()
            .position(|other| other == deck)
            .map(|at| at as i64)
    }

    fn pick_of(&self, kind: RunLibrary, key: i64) -> Option<Pick> {
        match kind {
            RunLibrary::All => match kind_and_key(key) {
                (RunLibrary::Announcements, id) => Some(Pick::Announcement(id)),
                (kind, key) => self.pick_of(kind, key),
            },
            RunLibrary::Looks => u64::try_from(key).ok().map(Pick::Look),
            RunLibrary::Songs => Some(Pick::Song(SongId(key), None)),
            RunLibrary::Media => Some(Pick::Media(MediaId(key))),
            RunLibrary::Slides => usize::try_from(key)
                .ok()
                .and_then(|at| self.library_panel.decks.get(at))
                .cloned()
                .map(Pick::Deck),
            RunLibrary::Announcements => None,
        }
    }

    /// A click on a row, with or without Shift and Ctrl/Cmd, as in any list: what is chosen is
    /// what "Adicionar" adds. Músicas shows the last song clicked beside the list.
    pub(in crate::app) fn choose_rows(&mut self, gesture: patmos_core::Gesture<i64>) {
        use patmos_core::Gesture;
        let Some(kind) = library_topic(self.floating.topic()) else {
            return;
        };
        if kind == RunLibrary::Announcements {
            // One is edited at a time.
            if let Gesture::Click(id) = gesture {
                self.choose_announcement(id);
            }
            return;
        }
        let listed = self.listed(kind);
        let keys: Vec<i64> = listed.iter().map(|row| self.key_of(kind, row)).collect();
        let before: Vec<(i64, Pick)> = self
            .library_panel
            .picked
            .iter()
            .filter_map(|pick| Some((self.pick_key(kind, pick)?, pick.clone())))
            .collect();
        let chosen = patmos_core::pick(
            &keys,
            &patmos_core::Pick {
                ids: before.iter().map(|(key, _)| *key).collect(),
                anchor: self.library_panel.anchor,
            },
            gesture,
        );
        self.library_panel.anchor = chosen.anchor;
        if matches!(kind, RunLibrary::Media | RunLibrary::All) {
            let media = |key: i64| match kind {
                RunLibrary::All => match kind_and_key(key) {
                    (RunLibrary::Media, id) => Some(MediaId(id)),
                    _ => None,
                },
                _ => Some(MediaId(key)),
            };
            self.media_pick = patmos_core::Pick {
                ids: chosen.ids.iter().filter_map(|key| media(*key)).collect(),
                anchor: chosen.anchor.and_then(media),
            };
            self.media_list = Some(super::MediaList::Library);
        }
        let known: HashMap<i64, Pick> = before.into_iter().collect();
        self.library_panel.picked = chosen
            .ids
            .iter()
            .filter_map(|key| known.get(key).cloned().or_else(|| self.pick_of(kind, *key)))
            .collect();
        if kind == RunLibrary::Songs {
            let last = match gesture {
                Gesture::Click(key) | Gesture::Toggle(key) | Gesture::Range(key)
                    if chosen.ids.contains(&key) =>
                {
                    Some(key)
                }
                _ => chosen.ids.last().copied(),
            };
            if let (Gesture::Click(_), Some(key)) = (gesture, last) {
                self.click_song(SongId(key));
            } else {
                self.show_song(last.map(SongId));
            }
        }
    }

    /// The tags on the row `key`.
    #[cfg(test)]
    pub(in crate::app) fn tags_of_row(&mut self, key: i64) -> Vec<String> {
        let data = self
            .library_data(&egui::Context::default())
            .expect("a library is open");
        let at = data.listed.iter().position(|row| row.key == key);
        at.and_then(|at| self.library_row(&data, at))
            .map(|row| row.tags)
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(in crate::app) fn listed_media(&mut self) -> Vec<MediaId> {
        self.listed(RunLibrary::Media)
            .iter()
            .map(|row| MediaId(row.key))
            .collect()
    }

    /// "Mostrar agora": what is chosen opens in the centre without joining the run order, and
    /// nothing goes on air yet. A song opens on the version looked at.
    fn library_plain(&mut self, ctx: &egui::Context) {
        let Some(shown) = library_topic(self.floating.topic()) else {
            return;
        };
        if shown == RunLibrary::Announcements {
            self.toggle_announcement_on_air(ctx);
            return;
        }
        let panel = &self.library_panel;
        let pick = match (shown, panel.picked.as_slice(), panel.detail) {
            (RunLibrary::Songs, _, Some(song)) => Pick::Song(song, panel.looking),
            (RunLibrary::Songs | RunLibrary::Announcements, ..) => return,
            (_, [pick], _) => pick.clone(),
            _ => return,
        };
        match pick {
            Pick::Song(song, version) => {
                if !self.settle_slide_edit(ctx) {
                    return;
                }
                self.library_panel.plain_version = version.map(|version| (song, version));
                self.floating.close_topic();
                self.selection = Some(crate::session::Selection::Song(song));
                self.load_song(song, version, None);
            }
            Pick::Media(id) => self.open_outside_media(id, ctx),
            Pick::Deck(deck) => self.open_outside_deck(&deck, ctx),
            Pick::Announcement(_) | Pick::Look(_) => {}
        }
    }

    /// Adds `picks` to the target, in order, each after the one before. Stops at the first
    /// refusal (a locked run order) and says why.
    pub(in crate::app) fn add_picks(&mut self, picks: Vec<Pick>) {
        if picks.is_empty() {
            return;
        }
        self.remember_run();
        let items = self.items.clone();
        let target = if picks
            .iter()
            .all(|pick| matches!(pick, Pick::Announcement(_)))
        {
            self.library_target
        } else {
            self.open_section(self.library_target, &items)
        };
        let mut at = insert_index(&self.items, target);
        let mut added = 0;
        for pick in picks {
            // An announcement goes to its own section, wherever the target is.
            if let Pick::Announcement(id) = pick {
                self.add_announcement_to_run(id, false);
                continue;
            }
            let result = {
                let mut library = lock_library(&self.library);
                match &pick {
                    Pick::Song(song, version) => {
                        library.add_item_version(self.event.id, *song, *version)
                    }
                    Pick::Media(id) => match self.media.iter().find(|media| media.id == *id) {
                        Some(file) if file.kind == MediaKind::Video => {
                            library.add_video_item(self.event.id, *id)
                        }
                        _ => library.add_image_item(self.event.id, *id),
                    },
                    Pick::Deck(deck) if deck.id.0 != 0 => {
                        library.add_library_deck(self.event.id, deck.id)
                    }
                    Pick::Deck(deck) => {
                        library.add_deck_item(self.event.id, &deck.name, &deck.images)
                    }
                    // Added above.
                    // No row of the run order is a fundo animado.
                    Pick::Announcement(_) | Pick::Look(_) => continue,
                }
                .and_then(|item| {
                    library.move_item(item, at)?;
                    Ok(item)
                })
            };
            match result {
                Ok(item) => {
                    self.run_reveal = Some(item);
                    added += 1;
                    at += 1;
                }
                Err(err) => {
                    self.notice.problem(library_notice(&self.tr, &err));
                    break;
                }
            }
        }
        if let Err(err) = self.reload_items() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        if added == 0 {
            self.forget_run();
        }
        if added > 0 {
            self.refresh_library_lists();
        }
    }

    /// "Escolher nova mídia do computador": the files join the library and go to the target.
    fn choose_media_files(&mut self) {
        let title = self.tr.t("lib-upload");
        let filter_name = self.tr.t("lib-upload-filter");
        self.open_file_dialog(super::file_dialog::DialogRequest::MediaFiles { title, filter_name });
    }

    pub(in crate::app) fn apply_media_files(&mut self, paths: Option<Vec<PathBuf>>) {
        let Some(paths) = paths else {
            return;
        };
        // One dialog for everything: a text file is lyrics, the rest is media.
        let (songs, media): (Vec<PathBuf>, Vec<PathBuf>) = paths
            .into_iter()
            .partition(|path| super::sidebar::media::is_text_file(path));
        if !songs.is_empty() {
            self.import_songs(songs);
        }
        self.add_media_files(&media);
    }

    /// Imports `paths` (K19: errors and duplicates as in the old Mídia tab), then adds what was
    /// imported to the target chosen now.
    pub(in crate::app) fn add_media_files(&mut self, paths: &[PathBuf]) {
        self.import_files(
            vec![Batch::files(paths.to_vec())],
            None,
            After::AddToRunOrder {
                target: self.library_target,
            },
        );
    }

    /// Moves rows appended since `before` under `target` (the section chosen when the dialog
    /// opened). A deck dialog no longer blocks, so this runs when the choice comes back.
    pub(in crate::app) fn place_added_items(
        &mut self,
        before: HashSet<ItemId>,
        target: Option<ItemId>,
    ) {
        let added: Vec<ItemId> = self
            .items
            .iter()
            .map(RunItem::id)
            .filter(|id| !before.contains(id))
            .collect();
        if added.is_empty() {
            return;
        }
        let without = |items: &[RunItem]| -> Vec<RunItem> {
            let other = items.iter().filter(|item| !added.contains(&item.id()));
            other.cloned().collect()
        };
        // With only fixed sections and none chosen, a section of this run order's own takes them.
        let rest = without(&self.items);
        let target = self.open_section(target, &rest);
        let mut at = insert_index(&without(&self.items), target);
        for id in added {
            if lock_library(&self.library).move_item(id, at).is_ok() {
                at += 1;
            }
        }
        if let Err(err) = self.reload_items() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        self.refresh_library_lists();
    }

    fn new_playlist(&mut self) {
        let name = self.library_panel.naming.clone().unwrap_or_default();
        let added = lock_library(&self.library).add_playlist(&name);
        match added {
            Ok(_) => {
                self.library_panel.naming = None;
                self.refresh_library_lists();
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    fn begin_collection_rename(&mut self, index: usize) {
        if let Some(list) = self.library_panel.playlists.get(index)
            && !list.builtin
        {
            self.name_prompt = Some(super::item_rename::NamePrompt::Collection {
                id: list.id,
                name: list.name.clone(),
                fault: None,
            });
        }
    }

    /// The files stay in the library; "Desfazer" puts the collection back.
    fn delete_collection(&mut self, index: usize) {
        let Some(list) = self.library_panel.playlists.get(index).cloned() else {
            return;
        };
        let done = {
            let mut library = lock_library(&self.library);
            library
                .capture_playlist(list.id)
                .and_then(|kept| library.delete_playlist(list.id).map(|()| kept))
        };
        match done {
            Ok(kept) => {
                // The grid stays on the collection it showed, or goes to all the media.
                self.library_panel.collection = match self.library_panel.collection {
                    Some(shown) if shown == index => None,
                    Some(shown) if shown > index => Some(shown - 1),
                    other => other,
                };
                self.library_panel.picked.clear();
                self.refresh_library_lists();
                self.offer_collection_undo(kept);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    pub(in crate::app) fn collection_at(&self, list: patmos_library::PlaylistId) -> Option<usize> {
        self.library_panel
            .playlists
            .iter()
            .position(|other| other.id == list)
    }

    /// Each collection's name, and whether `file` is in it.
    pub(in crate::app) fn collections_of(&self, file: MediaId) -> Vec<(String, bool)> {
        let panel = &self.library_panel;
        panel
            .playlists
            .iter()
            .map(|list| {
                let inside = panel
                    .members
                    .get(&list.id)
                    .is_some_and(|set| set.contains(&file));
                let name = super::backgrounds_panel::playlist_label(&self.tr, list);
                (name, inside)
            })
            .collect()
    }

    pub(in crate::app) fn toggle_in_playlist(
        &mut self,
        media: MediaId,
        playlist: usize,
    ) -> Option<patmos_library::PlaylistId> {
        let list = self.library_panel.playlists.get(playlist)?.id;
        let inside = self
            .library_panel
            .members
            .get(&list)
            .is_some_and(|set| set.contains(&media));
        let done = {
            let mut library = lock_library(&self.library);
            if inside {
                library.remove_from_playlist(list, media)
            } else {
                library.add_to_playlist(list, media)
            }
        };
        match done {
            Ok(()) => {
                self.refresh_library_lists();
                if inside {
                    self.clear_orphaned_background(media);
                }
                Some(list)
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                None
            }
        }
    }

    /// Ctrl/Cmd+F: opens Músicas (unless a library is open) and focuses its search.
    pub(in crate::app) fn open_library_search(&mut self) {
        if library_topic(self.floating.topic()).is_none() {
            self.floating.open_topic(Topic::Songs);
        }
        self.focus_search = true;
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::{Library, SectionItem};

    use super::super::tests::app_on;
    use super::*;

    fn section(id: i64, special: bool) -> RunItem {
        RunItem::Section(SectionItem {
            id: ItemId(id),
            name: format!("S{id}"),
            auto: None,
            special,
            fixed: false,
        })
    }

    fn image(id: i64) -> RunItem {
        RunItem::Image(patmos_library::ImageItem {
            id: ItemId(id),
            media: MediaId(1),
        })
    }

    #[test]
    fn a_chosen_section_takes_the_item_at_its_end_and_no_target_means_the_end() {
        // [A, a1, a2, B, b1]
        let items = [
            section(1, false),
            image(2),
            image(3),
            section(4, false),
            image(5),
        ];
        assert_eq!(insert_index(&items, Some(ItemId(1))), 3, "end of A");
        assert_eq!(insert_index(&items, Some(ItemId(4))), 5, "end of B");
        assert_eq!(insert_index(&items, None), 5, "no target: the end");
        assert_eq!(insert_index(&items, Some(ItemId(99))), 5, "gone: the end");
        assert_eq!(
            insert_index(&items, Some(ItemId(2))),
            5,
            "not a section: the end"
        );
        // An empty section takes it right under its header.
        let empty = [section(1, false), section(2, false)];
        assert_eq!(insert_index(&empty, Some(ItemId(1))), 1);
        assert_eq!(insert_index(&[], None), 0);
    }

    #[test]
    fn a_loose_item_goes_before_the_announcements_section() {
        let items = [image(1), section(2, false), image(3), section(4, true)];
        assert_eq!(insert_index(&items, None), 3);
        assert_eq!(
            insert_index(&items, Some(ItemId(2))),
            3,
            "end of its section"
        );
    }

    fn app() -> PatmosApp {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        app
    }

    fn add_song(app: &PatmosApp, title: &str) -> SongId {
        let mut song = patmos_core::Song::from_pasted(title, "Linha um\nLinha dois");
        song.artist = "Banda".to_owned();
        lock_library(&app.library).add_song(&song).expect("song id")
    }

    fn titles(app: &PatmosApp) -> Vec<String> {
        app.items
            .iter()
            .map(|item| match item {
                RunItem::Section(section) => format!("[{}]", section.name),
                RunItem::Song(song) => {
                    lock_library(&app.library)
                        .get_song(song.song)
                        .expect("song")
                        .title
                }
                _ => "?".to_owned(),
            })
            .collect()
    }

    /// Every row of the open list, as the view would get it.
    fn all_rows(app: &mut PatmosApp) -> Vec<RowData> {
        let data = app
            .library_data(&eframe::egui::Context::default())
            .expect("a library is open");
        (0..data.listed.len())
            .filter_map(|index| app.library_row(&data, index))
            .collect()
    }

    #[test]
    fn a_file_brought_from_the_library_is_chosen_there() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        app.floating.open_topic(Topic::Library);
        app.library_data(&ctx).expect("a library is open");
        app.set_library_search("nada".to_owned());
        app.apply_media_files(Some(vec![png(dir.path(), "um.png", 1)]));
        app.finish_imports();
        let data = app.library_data(&ctx).expect("a library is open");
        assert!(app.search.is_empty());
        let chosen = data.chosen.expect("the new image");
        assert_eq!(data.listed[chosen].kind, RunLibrary::Media);
        assert_eq!(app.library_panel.picked, [Pick::Media(app.media[0].id)]);
    }

    #[test]
    fn slides_made_from_the_library_are_chosen_there() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        app.floating.open_topic(Topic::Library);
        app.library_data(&ctx).expect("a library is open");
        let files = vec![png(dir.path(), "um.png", 1), png(dir.path(), "dois.png", 2)];
        app.apply_deck_files(Some(files), None);
        app.finish_imports();
        let data = app.library_data(&ctx).expect("a library is open");
        let chosen = data.chosen.expect("the new slides");
        assert_eq!(data.listed[chosen].kind, RunLibrary::Slides);
    }

    #[test]
    fn a_fundo_animado_is_on_the_wall_and_enter_uses_it() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let tile = app.backdrop.all_tiles().remove(0);
        app.backdrop.toggle_favorite(tile.id);
        app.floating.open_topic(Topic::Library);
        let data = app.library_data(&ctx).expect("a library is open");
        let at = data
            .listed
            .iter()
            .position(|row| row.kind == RunLibrary::Looks)
            .expect("the favourite is on the wall");
        let row = app.library_row(&data, at).expect("a row");
        assert_eq!(row.kind, RunLibrary::Looks);
        assert!(!row.title.is_empty() && !row.live);
        let key = key_in_all(RunLibrary::Looks, row.key);
        app.choose_rows(patmos_core::Gesture::Click(key));
        assert_eq!(app.library_panel.picked, [Pick::Look(tile.id)]);
        app.apply_library_intents(vec![view::LibraryIntent::Add], None, &ctx);
        assert!(app.items.is_empty(), "not an item of the run order");
        assert!(app.backdrop.on, "it is the background now");
    }

    #[test]
    fn a_fundo_animado_that_leaves_the_wall_is_no_longer_chosen() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let tile = app.backdrop.all_tiles().remove(0);
        app.backdrop.toggle_favorite(tile.id);
        app.floating.open_topic(Topic::Library);
        app.library_data(&ctx).expect("a library is open");
        let key = i64::try_from(tile.id).unwrap();
        app.choose_rows(patmos_core::Gesture::Click(key_in_all(
            RunLibrary::Looks,
            key,
        )));
        // A stock look that stops being a favourite is not kept any more.
        app.apply_library_intents(
            vec![view::LibraryIntent::Of(
                RunLibrary::Looks,
                Box::new(view::LibraryIntent::FavoriteLook(key)),
            )],
            None,
            &ctx,
        );
        app.library_data(&ctx).expect("a library is open");
        assert!(app.library_panel.picked.is_empty());
    }

    #[test]
    fn deleting_a_fundo_animado_from_the_library_asks_first() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Library);
        let tile = app
            .backdrop
            .all_tiles()
            .into_iter()
            .find(|tile| app.backdrop.can_delete(tile.id))
            .expect("a look that can be deleted");
        let key = i64::try_from(tile.id).unwrap();
        app.apply_library_intents(
            vec![view::LibraryIntent::Of(
                RunLibrary::Looks,
                Box::new(view::LibraryIntent::Delete(key)),
            )],
            None,
            &ctx,
        );
        let page = app.fundo_sheet(&ctx, false).expect("the question is up");
        assert_eq!(page.delete.map(|(id, ..)| id), Some(tile.id));
        assert!(
            app.backdrop
                .all_tiles()
                .iter()
                .any(|look| look.id == tile.id)
        );
    }

    #[test]
    fn a_favourite_chosen_in_the_library_is_the_strip_s_favourite_too() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Library);
        let tile = app.backdrop.all_tiles().into_iter().next().expect("a look");
        let key = i64::try_from(tile.id).unwrap();
        let favorite = |app: &PatmosApp| {
            app.backdrop
                .all_tiles()
                .iter()
                .any(|look| look.id == tile.id && look.favorite)
        };
        let before = tile.favorite;
        for expected in [!before, before] {
            app.apply_library_intents(
                vec![view::LibraryIntent::Of(
                    RunLibrary::Looks,
                    Box::new(view::LibraryIntent::FavoriteLook(key)),
                )],
                None,
                &ctx,
            );
            // A look that is no longer kept leaves the list.
            if expected {
                assert!(favorite(&app));
            } else {
                assert!(!favorite(&app));
            }
        }
    }

    #[test]
    fn expand_on_fundos_opens_the_library_on_what_can_be_a_background() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        lock_library(&app.library).add_announcement("Ceia").unwrap();
        app.reload_announcements();
        let look = app.backdrop.all_tiles().first().map(|tile| tile.id);
        app.backdrop.toggle_favorite(look.expect("a look"));
        app.apply_background_intents(
            vec![view::BackgroundsIntent::ToggleExpand],
            &mut Vec::new(),
            &ctx,
        );
        assert_eq!(app.floating.topic(), Some(Topic::Library));
        let listed = app.listed(RunLibrary::All);
        assert!(!listed.is_empty(), "the kept fundos are there");
        assert!(
            listed
                .iter()
                .all(|row| matches!(row.kind, RunLibrary::Media | RunLibrary::Looks))
        );
        // The "Tudo" tab gives everything back.
        app.apply_library_intents(vec![view::LibraryIntent::Filter(0)], None, &ctx);
        assert!(app.listed(RunLibrary::All).len() > listed.len());
    }

    #[test]
    fn only_favourites_keeps_the_fundos_with_a_star() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Library);
        let tile = app.backdrop.all_tiles().into_iter().next().expect("a look");
        if !tile.favorite {
            app.backdrop.toggle_favorite(tile.id);
        }
        let only = Some(view::LibraryOnly::Favourites);
        app.apply_library_intents(vec![view::LibraryIntent::Only(only)], None, &ctx);
        let stars = app
            .backdrop
            .all_tiles()
            .iter()
            .filter(|t| t.favorite)
            .count();
        let listed = app.listed(RunLibrary::All);
        assert_eq!(listed.len(), stars);
        assert!(listed.iter().all(|row| row.kind == RunLibrary::Looks));
    }

    #[test]
    fn a_new_announcement_is_scrolled_to_and_the_search_that_hid_it_is_cleared() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        for name in ["Almoço", "Ceia"] {
            lock_library(&app.library).add_announcement(name).unwrap();
        }
        app.reload_announcements();
        app.floating.open_topic(Topic::Announcements);
        app.search = "Ceia".to_owned();
        app.apply_library_intents(vec![view::LibraryIntent::NewAnnounce], None, &ctx);
        assert!(app.search.is_empty());
        let made = app.announce.selected_id().expect("the new one is chosen");
        let row = app.library_panel.reveal.expect("its row is asked for");
        let listed = app.listed(RunLibrary::Announcements);
        assert_eq!(app.key_of(RunLibrary::Announcements, &listed[row]), made);
    }

    #[test]
    fn a_fundo_made_from_criar_is_chosen_when_the_editor_closes() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Library);
        app.apply_library_intents(vec![view::LibraryIntent::NewLook], None, &ctx);
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        app.library_data(&ctx).expect("a library is open");
        assert!(app.library_panel.picked.is_empty(), "still being made");
        let before = app.backdrop.all_tiles().len();
        app.apply_settings(
            &ctx,
            vec![
                view::SettingsIntent::BackdropName("Noite".to_owned()),
                view::SettingsIntent::BackdropSaveNew,
                view::SettingsIntent::BackdropBack,
            ],
        );
        assert!(app.backdrop.all_tiles().len() > before, "a look was saved");
        app.sync_fundo_sheet();
        let data = app.library_data(&ctx).expect("a library is open");
        assert!(matches!(app.library_panel.picked[..], [Pick::Look(_)]));
        assert!(data.reveal.is_some(), "its row is scrolled to");
    }

    #[test]
    fn nothing_found_on_tudo_offers_a_fundo_with_that_name() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Library);
        app.library_data(&ctx).expect("a library is open");
        app.search = "maré".to_owned();
        app.library_data(&ctx).expect("a library is open");
        assert_eq!(app.search, "maré");
        app.apply_library_intents(vec![view::LibraryIntent::EmptyFundo], None, &ctx);
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        assert_eq!(app.backdrop.typed_name(), Some("maré"));
    }

    #[test]
    fn the_fundos_animados_tab_shows_them_alone_and_tudo_brings_the_rest_back() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let tile = app.backdrop.all_tiles().remove(0);
        app.backdrop.toggle_favorite(tile.id);
        lock_library(&app.library).add_announcement("Ceia").unwrap();
        app.reload_announcements();
        app.floating.open_topic(Topic::Library);
        let everything = app.library_data(&ctx).unwrap().listed.len();
        app.apply_library_intents(vec![view::LibraryIntent::Filter(1)], None, &ctx);
        let data = app.library_data(&ctx).unwrap();
        assert!(!data.listed.is_empty() && data.listed.len() < everything);
        assert!(data.listed.iter().all(|row| row.kind == RunLibrary::Looks));
        app.apply_library_intents(vec![view::LibraryIntent::Filter(0)], None, &ctx);
        assert_eq!(app.library_data(&ctx).unwrap().listed.len(), everything);
    }

    #[test]
    fn only_the_chosen_fundo_animado_plays_in_the_panel() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let id = app.backdrop.all_tiles()[0].id;
        assert!(app.play_chosen_look(&ctx, RunLibrary::All).is_none());
        app.library_panel.picked = vec![Pick::Look(id)];
        assert!(app.play_chosen_look(&ctx, RunLibrary::All).is_some());
        let since = app.library_panel.playing;
        assert!(app.play_chosen_look(&ctx, RunLibrary::All).is_some());
        assert_eq!(
            app.library_panel.playing, since,
            "the loop does not restart"
        );
        assert!(app.play_chosen_look(&ctx, RunLibrary::Songs).is_none());
    }

    #[test]
    fn a_variation_is_a_new_fundo_and_the_first_stays_as_it_was() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let first = app.backdrop.all_tiles()[0].id;
        let was = app.backdrop.look_recipe(first).unwrap();
        app.apply_library_intents(
            vec![view::LibraryIntent::Vary(i64::try_from(first).unwrap())],
            None,
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(view::Sheet::Fundo));
        assert!(!app.backdrop.can_overwrite(), "no Salvar over the first");
        app.apply_settings(
            &ctx,
            vec![
                view::SettingsIntent::BackdropSpeed(was.loop_seconds + 1.0),
                view::SettingsIntent::BackdropName("Outro".to_owned()),
                view::SettingsIntent::BackdropSaveNew,
            ],
        );
        assert_eq!(app.backdrop.look_recipe(first).unwrap(), was);
        assert!(
            app.backdrop
                .all_tiles()
                .iter()
                .any(|tile| tile.stored_name == "Outro")
        );
    }

    #[test]
    fn a_made_video_comes_into_the_library_and_a_failed_one_says_so() {
        let mut app = app();
        app.floating.open_topic(view::Topic::Library);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Aurora.mp4");
        std::fs::write(&path, b"not decoded here").unwrap();
        app.backdrop.finish_export_for_test(path);
        app.making_video = true;
        app.poll_made_video();
        app.finish_imports();
        assert!(app.media.iter().any(|media| media.name == "Aurora"));
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.offer_finished_export();
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    }

    #[test]
    fn slides_and_a_copy_are_made_and_desfazer_takes_the_copy_away() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(view::Topic::Library);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Ceia.png");
        image::save_buffer(&path, &[7; 16], 2, 2, image::ExtendedColorType::Rgba8).unwrap();
        app.import_files(vec![Batch::files(vec![path])], None, After::Stay);
        app.finish_imports();
        let picture = app.media.iter().find(|m| m.name == "Ceia.png").unwrap().id;
        app.make_slides_from(picture);
        let names = |app: &PatmosApp| -> Vec<String> {
            let decks = lock_library(&app.library).decks().unwrap();
            decks.into_iter().map(|deck| deck.name).collect()
        };
        assert_eq!(names(&app), ["Ceia"]);
        app.copy_library_deck(0);
        assert_eq!(names(&app), ["Ceia (cópia)", "Ceia"]);
        app.apply_notice_action(&ctx);
        assert_eq!(names(&app), ["Ceia"]);
    }

    #[test]
    fn lyrics_made_over_a_picture_keep_it_behind_them() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Ceia.png");
        image::save_buffer(&path, &[7; 16], 2, 2, image::ExtendedColorType::Rgba8).unwrap();
        app.import_files(vec![Batch::files(vec![path])], None, After::Stay);
        app.finish_imports();
        let picture = app.media.iter().find(|m| m.name == "Ceia.png").unwrap().id;
        app.make_lyrics_over(picture);
        app.apply_new_song_intents(
            vec![view::NewSongIntent::Text(
                "Santo\nSanto é o Senhor".to_owned(),
            )],
            &ctx,
        );
        app.apply_new_song_intents(vec![view::NewSongIntent::SaveOnly], &ctx);
        let kept: Vec<_> = app.song_backgrounds.values().cloned().collect();
        assert_eq!(kept, [patmos_library::SongBackground::Media(picture)]);
    }

    #[test]
    fn an_announcement_is_copied() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(view::Topic::Library);
        let id = {
            let mut library = lock_library(&app.library);
            let id = library.add_announcement("Retiro").unwrap();
            library
                .update_announcement(id, "Retiro", "Sábado, 8h")
                .unwrap();
            id
        };
        app.copy_library_announcement(id);
        let texts = |app: &PatmosApp| -> Vec<(String, String)> {
            let all = lock_library(&app.library).announcements().unwrap();
            all.into_iter().map(|a| (a.name, a.text)).collect()
        };
        assert_eq!(texts(&app)[0].0, "Retiro (cópia)");
        assert_eq!(texts(&app)[0].1, "Sábado, 8h");
        app.apply_notice_action(&ctx);
        assert_eq!(texts(&app).len(), 1);
    }

    #[test]
    fn a_picture_is_linked_to_its_fundo_and_to_the_slides_of_it() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Ceia.png");
        image::save_buffer(&path, &[7; 16], 2, 2, image::ExtendedColorType::Rgba8).unwrap();
        app.floating.open_topic(view::Topic::Library);
        let look = app.backdrop.all_tiles()[0].id;
        app.import_files(vec![Batch::files(vec![path])], None, After::Made(look));
        app.finish_imports();
        let picture = app.media.iter().find(|m| m.name == "Ceia").unwrap().id;
        app.make_slides_from(picture);
        let kinds: Vec<Pick> = app
            .links_of(RunLibrary::Media, picture.0)
            .into_iter()
            .map(|(_, pick)| pick)
            .collect();
        assert!(matches!(kinds[..], [Pick::Look(id), Pick::Deck(_)] if id == look));
        let of_look = app.links_of(RunLibrary::Looks, i64::try_from(look).unwrap());
        assert_eq!(of_look[0].1, Pick::Media(picture));
        assert_eq!(app.links_of(RunLibrary::Slides, 0)[0].0, "Ceia");
    }

    #[test]
    fn closing_in_the_middle_of_a_video_leaves_nothing_in_the_library() {
        let library = tempfile::tempdir().unwrap();
        let db = library.path().join("patmos.db");
        {
            let (mut app, _) = app_on(patmos_library::Library::open(&db).unwrap());
            let look = app.backdrop.all_tiles()[0].id;
            app.make_video_from_look(look);
        }
        let stored = patmos_library::Library::open(&db).unwrap();
        let videos = stored.media().unwrap();
        assert!(
            !videos
                .iter()
                .any(|m| m.kind == patmos_library::MediaKind::Video)
        );
    }

    #[test]
    fn a_made_image_is_chosen_and_desfazer_takes_it_away() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(view::Topic::Library);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Aurora.png");
        image::save_buffer(&path, &[7; 16], 2, 2, image::ExtendedColorType::Rgba8).unwrap();
        app.import_files(vec![Batch::files(vec![path])], None, After::Made(3));
        app.finish_imports();
        let named: Vec<_> = app.media.iter().map(|m| m.name.clone()).collect();
        let made = app.media.iter().find(|m| m.name == "Aurora");
        let made = made
            .unwrap_or_else(|| panic!("{named:?} {:?}", app.notice_action_label()))
            .id;
        assert_eq!(app.library_panel.picked, [Pick::Media(made)]);
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.apply_notice_action(&ctx);
        assert!(app.media.iter().all(|m| m.id != made));
    }

    #[test]
    fn a_deleted_fundo_animado_comes_back_with_desfazer() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let id = app
            .backdrop
            .all_tiles()
            .into_iter()
            .find(|tile| app.backdrop.can_delete(tile.id))
            .expect("a look that can be deleted")
            .id;
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropDelete(id)]);
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropDeleteAnswer(true)]);
        assert!(!app.backdrop.has_look(id));
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.apply_notice_action(&ctx);
        assert!(app.backdrop.has_look(id));
    }

    #[test]
    fn a_song_chosen_on_tudo_has_its_preview_in_the_panel() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let song = add_song(&app, "Um");
        app.reload_summaries().expect("summaries");
        app.floating.open_topic(Topic::Library);
        app.library_data(&ctx).expect("a library is open");
        app.apply_library_intents(
            vec![view::LibraryIntent::Of(
                RunLibrary::Songs,
                Box::new(view::LibraryIntent::Click(song.0)),
            )],
            None,
            &ctx,
        );
        let data = app.library_data(&ctx).expect("a library is open");
        assert!(data.preview.is_some());
        assert_eq!(app.library_panel.detail, Some(song));
    }

    #[test]
    fn choosing_in_the_library_changes_nothing_on_the_output() {
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let one = add_song(&app, "Um");
        let two = add_song(&app, "Dois");
        let item = lock_library(&app.library)
            .add_item(app.event.id, one)
            .expect("item");
        app.reload_items().expect("items");
        app.reload_summaries().expect("summaries");
        app.select_item(item);
        app.go_live(item, 0, &ctx);
        let wall =
            |app: &PatmosApp| crate::app::with_shared(&app.shared, |shared| shared.fade.to.clone());
        let before = wall(&app);
        assert_ne!(before, patmos_core::OutputState::Black, "on air");

        app.floating.open_topic(Topic::Library);
        for intent in [
            view::LibraryIntent::Of(
                RunLibrary::Songs,
                Box::new(view::LibraryIntent::Click(two.0)),
            ),
            view::LibraryIntent::Step { down: true },
            view::LibraryIntent::Search("Do".to_owned()),
        ] {
            let data = app.library_data(&ctx);
            app.apply_library_intents(vec![intent], data.as_ref(), &ctx);
            assert_eq!(wall(&app), before);
        }
    }

    #[test]
    fn a_tab_lists_by_last_use_or_by_name_and_a_search_keeps_its_own_order() {
        let mut app = app();
        add_song(&app, "Alfa");
        let used = add_song(&app, "Beta");
        lock_library(&app.library)
            .add_item(app.event.id, used)
            .expect("item");
        app.floating.open_topic(Topic::Library);
        app.reload_items().expect("items");
        app.reload_summaries().expect("summaries");
        let songs = |app: &mut PatmosApp| -> Vec<i64> {
            app.listed(RunLibrary::Songs)
                .iter()
                .map(|row| row.key)
                .collect()
        };
        let recent = songs(&mut app);
        assert_eq!(recent.first(), Some(&used.0), "the one in a run order");
        app.library_panel.by_name = true;
        assert_eq!(songs(&mut app).last(), Some(&used.0), "by name");
    }

    #[test]
    fn an_idle_frame_makes_no_new_list_of_everything() {
        let mut app = app();
        add_song(&app, "Um");
        app.floating.open_topic(Topic::Library);
        app.reload_summaries().expect("summaries");
        let first = app.wall_list();
        assert!(Rc::ptr_eq(&first, &app.wall_list()), "the same list");
        app.set_library_search("u".to_owned());
        assert!(!Rc::ptr_eq(&first, &app.wall_list()), "a letter typed");
    }

    fn open_songs(app: &mut PatmosApp, target: Option<ItemId>) {
        app.library_target = target;
        app.floating.open_topic(Topic::Songs);
        app.reload_summaries().expect("summaries");
        let _ = app.library_data(&eframe::egui::Context::default());
    }

    fn click(app: &mut PatmosApp, song: SongId) {
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Click(song.0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
    }

    fn add(app: &mut PatmosApp) {
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Add],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
    }

    #[test]
    fn marking_counts_and_a_used_song_marked_again_reads_plus_one() {
        let mut app = app();
        let one = add_song(&app, "Um");
        let two = add_song(&app, "Dois");
        open_songs(&mut app, None);
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked,
            0
        );
        click(&mut app, one);
        click(&mut app, two);
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked,
            1,
            "a click chooses one song"
        );
        add(&mut app);
        assert!(
            app.library_panel.picked.is_empty(),
            "adding clears the marks"
        );
        click(&mut app, one);
        add(&mut app);
        assert_eq!(titles(&app), ["Dois", "Um"]);
        // Both are in the run order now: the quiet mark. The song still shown stays blue.
        let rows = all_rows(&mut app);
        assert!(rows.iter().all(|row| row.in_run));
        let shown = rows.iter().find(|row| row.key == one.0).unwrap();
        assert!(shown.on, "the preview still shows the song just added");
        assert!(
            rows.iter()
                .filter(|row| row.key != one.0)
                .all(|row| !row.on)
        );
        click(&mut app, one);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        let rows = all_rows(&mut app);
        let row = rows.iter().find(|row| row.key == one.0).unwrap();
        assert!(row.in_run);
        assert!(row.on);
        assert_eq!(data.marked, 1);
        add(&mut app);
        assert_eq!(titles(&app), ["Dois", "Um", "Um"]);
    }

    #[test]
    fn opening_songs_with_a_song_in_the_run_order_selects_none() {
        let mut app = app();
        let one = add_song(&app, "Um");
        let two = add_song(&app, "Dois");
        open_songs(&mut app, None);
        click(&mut app, one);
        add(&mut app);
        app.floating.close_topic();
        let _ = app.library_data(&eframe::egui::Context::default());
        open_songs(&mut app, None);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        let rows = all_rows(&mut app);
        assert!(data.preview.is_none(), "nothing is shown on the right");
        assert!(
            rows.iter().all(|row| !row.on),
            "a song in the run order is not the selected row"
        );
        let used = rows.iter().find(|row| row.key == one.0).unwrap();
        let other = rows.iter().find(|row| row.key == two.0).unwrap();
        assert!(used.in_run);
        assert!(!other.in_run);
    }

    #[test]
    fn a_remembered_selection_opens_its_preview_on_the_first_frame() {
        let mut app = app();
        let song = add_song(&app, "Um");
        let version = lock_library(&app.library).versions(song).expect("versions")[0].id;
        app.reload_summaries().expect("summaries");
        app.open_songs_on(song, version);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        let rows = all_rows(&mut app);
        assert!(
            data.preview.is_some(),
            "the remembered song is shown at once"
        );
        let row = rows.iter().find(|row| row.key == song.0).unwrap();
        assert!(row.on);
        assert_eq!(
            rows.iter().filter(|row| row.on).count(),
            1,
            "exactly one selected row"
        );
    }

    #[test]
    fn a_song_click_shows_it_and_a_second_click_keeps_it_chosen() {
        let mut app = app();
        let one = add_song(&app, "Um");
        open_songs(&mut app, None);
        click(&mut app, one);
        assert!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .preview
                .is_some()
        );
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked,
            1
        );
        click(&mut app, one);
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .marked,
            1
        );
    }

    #[test]
    fn the_add_goes_to_the_chosen_section_in_order_and_stays_chosen() {
        let mut app = app();
        let first = lock_library(&app.library)
            .add_section(app.event.id, "Louvor", None)
            .unwrap();
        lock_library(&app.library)
            .add_section(app.event.id, "Palavra", None)
            .unwrap();
        app.reload_items().unwrap();
        let a = add_song(&app, "A");
        let b = add_song(&app, "B");
        open_songs(&mut app, Some(first));
        click(&mut app, a);
        add(&mut app);
        click(&mut app, b);
        add(&mut app);
        assert_eq!(titles(&app), ["[Louvor]", "A", "B", "[Palavra]"]);
        assert_eq!(app.library_target, Some(first), "the section stays chosen");
        // Again: after the last of the section, still before the next header.
        click(&mut app, a);
        add(&mut app);
        assert_eq!(titles(&app), ["[Louvor]", "A", "B", "A", "[Palavra]"]);
        assert!(
            app.floating.topic() == Some(Topic::Songs),
            "the panel stays open"
        );
    }

    #[test]
    fn no_target_adds_at_the_end() {
        let mut app = app();
        lock_library(&app.library)
            .add_section(app.event.id, "Louvor", None)
            .unwrap();
        app.reload_items().unwrap();
        let a = add_song(&app, "A");
        open_songs(&mut app, None);
        click(&mut app, a);
        add(&mut app);
        assert_eq!(titles(&app), ["[Louvor]", "A"]);
    }

    #[test]
    fn the_target_menu_chooses_a_section_or_the_end() {
        let mut app = app();
        let section = lock_library(&app.library)
            .add_section(app.event.id, "Louvor", None)
            .unwrap();
        app.reload_items().unwrap();
        open_songs(&mut app, None);
        let press = |app: &mut PatmosApp, target: Option<usize>| {
            let data = app.library_data(&eframe::egui::Context::default());
            app.apply_library_intents(
                vec![view::LibraryIntent::Target(target)],
                data.as_ref(),
                &eframe::egui::Context::default(),
            );
        };
        press(&mut app, Some(0));
        assert_eq!(app.library_target, Some(section));
        assert_eq!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .target,
            Some(0)
        );
        press(&mut app, Some(0));
        assert_eq!(
            app.library_target,
            Some(section),
            "choosing it again keeps it"
        );
        press(&mut app, None);
        assert_eq!(app.library_target, None);
    }

    #[test]
    fn a_locked_run_order_refuses_the_add_and_says_so() {
        let mut app = app();
        let a = add_song(&app, "A");
        open_songs(&mut app, None);
        click(&mut app, a);
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.run_locked = true;
        assert!(
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .locked,
            "the button is off"
        );
        add(&mut app);
        assert!(titles(&app).is_empty());
        assert_eq!(
            app.notice.as_deref(),
            Some(app.tr.t("run-locked-notice").as_str())
        );
    }

    #[test]
    fn a_file_chosen_in_media_is_imported_and_added_to_the_target() {
        let mut app = app();
        let section = lock_library(&app.library)
            .add_section(app.event.id, "Mídia", None)
            .unwrap();
        lock_library(&app.library)
            .add_section(app.event.id, "Depois", None)
            .unwrap();
        app.reload_items().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fundo.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        app.library_target = Some(section);
        app.floating.open_topic(Topic::Media);
        app.add_media_files(std::slice::from_ref(&path));
        app.finish_imports();
        assert_eq!(app.items.len(), 3);
        assert!(
            matches!(app.items[1], RunItem::Image(_)),
            "under its section"
        );
        assert_eq!(app.media.len(), 1);
        // The same file again is a duplicate: the library keeps one, the run order gets another.
        let stored = app.media[0].path.clone();
        app.add_media_files(&[stored]);
        app.finish_imports();
        assert_eq!(app.media.len(), 1);
        assert_eq!(app.items.len(), 4);
    }

    fn png(dir: &std::path::Path, name: &str, shade: u8) -> PathBuf {
        let path = dir.join(name);
        image::RgbImage::from_pixel(2, 2, image::Rgb([shade, 2, 3]))
            .save(&path)
            .unwrap();
        path
    }

    #[test]
    fn files_dropped_on_the_run_order_go_to_the_target_in_order_and_other_types_are_refused() {
        let mut app = app();
        let section = lock_library(&app.library)
            .add_section(app.event.id, "Mídia", None)
            .unwrap();
        lock_library(&app.library)
            .add_section(app.event.id, "Depois", None)
            .unwrap();
        app.reload_items().unwrap();
        app.library_target = Some(section);
        let dir = tempfile::tempdir().unwrap();
        let first = png(dir.path(), "um.png", 1);
        let second = png(dir.path(), "dois.png", 9);
        let text = dir.path().join("notas.txt");
        std::fs::write(&text, "x").unwrap();
        app.drop_on_run_order(&[first, text, second], Some(section));
        app.finish_imports();
        assert_eq!(app.items.len(), 3);
        assert!(
            matches!(app.items[1], RunItem::Deck(ref deck) if deck.images.len() == 2),
            "two images are one deck"
        );
        assert!(
            matches!(app.items[2], RunItem::Section(_)),
            "under its section"
        );
        assert_eq!(app.media.len(), 2, "the .txt is not imported");
        assert!(app.notice.take().is_some_and(|text| text.contains(".txt")));
        // A single image stays an image. A duplicate is one library file (K19).
        app.library_target = None;
        let again = app
            .media
            .iter()
            .find(|media| media.name == "um.png")
            .expect("the imported file")
            .path
            .clone();
        app.drop_on_run_order(&[again], None);
        app.finish_imports();
        assert_eq!(app.media.len(), 2);
        assert_eq!(app.items.len(), 4);
        assert!(matches!(app.items[3], RunItem::Image(_)));
        let clip = dir.path().join("clip.mp4");
        std::fs::write(&clip, b"not a real video").unwrap();
        app.drop_on_run_order(&[clip], None);
        app.finish_imports();
        assert!(matches!(app.items[4], RunItem::Video(_)));
    }

    #[test]
    fn a_drop_on_a_locked_run_order_or_a_busy_centre_changes_nothing_and_says_why() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let path = png(dir.path(), "um.png", 1);
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.run_locked = true;
        app.drop_on_run_order(std::slice::from_ref(&path), None);
        app.finish_imports();
        assert!(app.items.is_empty() && app.media.is_empty());
        assert_eq!(
            app.notice.as_deref(),
            Some(app.tr.t("run-locked-notice").as_str())
        );
        app.notice.clear();
        app.refuse_drop(view::RunDropRefusal::Busy);
        assert_eq!(
            app.notice.as_deref(),
            Some(app.tr.t("run-drop-busy").as_str())
        );
    }

    #[test]
    fn a_file_drop_lands_in_the_named_section_and_leaves_the_chosen_one() {
        let mut app = app();
        let first = lock_library(&app.library)
            .add_section(app.event.id, "Antes", None)
            .unwrap();
        let second = lock_library(&app.library)
            .add_section(app.event.id, "Depois", None)
            .unwrap();
        app.reload_items().unwrap();
        app.library_target = Some(second);
        let dir = tempfile::tempdir().unwrap();
        let path = png(dir.path(), "um.png", 1);
        app.drop_on_run_order(std::slice::from_ref(&path), Some(first));
        app.finish_imports();
        assert!(matches!(app.items[1], RunItem::Image(_)), "under Antes");
        assert!(matches!(app.items[2], RunItem::Section(_)));
        assert_eq!(app.library_target, Some(second));
    }

    #[test]
    fn images_dropped_on_a_deck_are_appended_and_a_video_stays_out() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let first = png(dir.path(), "a.png", 1);
        let deck = {
            let media = lock_library(&app.library).import_media(&first).unwrap();
            lock_library(&app.library)
                .add_deck_item(app.event.id, "Palavra", &[media])
                .unwrap()
        };
        app.reload_items().unwrap();
        let extra = png(dir.path(), "b.png", 4);
        let clip = dir.path().join("clip.mp4");
        std::fs::write(&clip, b"x").unwrap();
        app.append_dropped_to_deck(deck, &[extra, clip.clone()]);
        app.finish_imports();
        assert_eq!(app.deck_by_id(deck).expect("deck").images.len(), 2);
        assert_eq!(app.media.len(), 2, "the video is not imported");
        assert_eq!(
            app.notice.as_deref(),
            Some(app.tr.t("drop-deck-video").as_str())
        );
        app.notice.clear();
        app.append_dropped_to_deck(deck, &[clip]);
        assert_eq!(app.deck_by_id(deck).expect("deck").images.len(), 2);
        assert_eq!(
            app.notice.as_deref(),
            Some(app.tr.t("drop-deck-video").as_str())
        );
    }

    #[test]
    fn one_choice_brings_lyrics_images_and_says_what_it_cannot_read() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let picture = png(dir.path(), "um.png", 1);
        let text = dir.path().join("Rio Manso.txt");
        std::fs::write(&text, "Corre o rio\nSem parar\n").unwrap();
        let other = dir.path().join("planilha.xyz");
        std::fs::write(&other, b"nada").unwrap();
        let songs = app.summaries.len();
        app.apply_media_files(Some(vec![picture, text, other]));
        app.finish_imports();
        assert_eq!(app.summaries.len(), songs + 1);
        assert_eq!(app.media.len(), 1);
        let notice = app.notice.as_deref().unwrap_or_default().to_string();
        assert!(notice.contains(".xyz"), "{notice}");
    }

    #[test]
    fn a_drop_outside_the_run_order_only_joins_the_library() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let path = png(dir.path(), "um.png", 1);
        let ctx = eframe::egui::Context::default();
        let raw = eframe::egui::RawInput {
            dropped_files: vec![view::test_dropped_file(path)],
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| app.take_dropped_elsewhere(ui));
        out.textures_delta.clear();
        app.finish_imports();
        assert_eq!(app.media.len(), 1);
        assert!(app.items.is_empty(), "not added to the run order");
    }

    #[test]
    fn the_slides_list_offers_each_deck_and_adding_copies_it() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        let media = lock_library(&app.library).import_media(&path).unwrap();
        lock_library(&app.library)
            .add_deck_item(app.event.id, "Avisos", &[media])
            .unwrap();
        app.reload_items().unwrap();
        app.refresh_media().unwrap();
        app.floating.open_topic(Topic::Slides);
        let rows = all_rows(&mut app);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].in_run, "the run order has it already");
        assert!(!rows[0].on, "in the run order is not chosen");
        let before = app.items.len();
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Click(0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        add(&mut app);
        assert_eq!(app.items.len(), before + 1);
    }

    #[test]
    fn a_playlist_is_created_and_toggled_from_the_media_panel() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        let media = lock_library(&app.library).import_media(&path).unwrap();
        app.refresh_media().unwrap();
        app.floating.open_topic(Topic::Media);
        let _ = app.library_data(&eframe::egui::Context::default());
        let send = |app: &mut PatmosApp, intents: Vec<view::LibraryIntent>| {
            let data = app.library_data(&eframe::egui::Context::default());
            app.apply_library_intents(intents, data.as_ref(), &eframe::egui::Context::default());
        };
        send(
            &mut app,
            vec![view::LibraryIntent::PlaylistName("Domingo".into())],
        );
        send(&mut app, vec![view::LibraryIntent::NewPlaylist]);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        assert_eq!(data.playlists.last().map(String::as_str), Some("Domingo"));
        assert!(data.naming.is_none());
        let last = data.playlists.len() - 1;
        send(
            &mut app,
            vec![view::LibraryIntent::TogglePlaylist {
                media: media.0,
                playlist: last,
            }],
        );
        assert!(all_rows(&mut app)[0].lists[last]);
        send(
            &mut app,
            vec![view::LibraryIntent::TogglePlaylist {
                media: media.0,
                playlist: last,
            }],
        );
        assert!(!all_rows(&mut app)[0].lists[last]);
    }

    #[test]
    fn a_tile_and_a_collection_are_renamed_and_a_collection_deleted_and_back() {
        use super::super::item_rename::{NameChoice, NameFault, NamePrompt};
        let mut app = app();
        let ctx = eframe::egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("IMG_2034.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        let media = lock_library(&app.library).import_media(&path).unwrap();
        lock_library(&app.library)
            .add_image_item(app.event.id, media)
            .unwrap();
        app.reload_items().unwrap();
        app.refresh_media().unwrap();
        app.refresh_library_lists();
        app.floating.open_topic(Topic::Media);
        let send = |app: &mut PatmosApp, intent: view::LibraryIntent| {
            let data = app.library_data(&eframe::egui::Context::default());
            app.apply_library_intents(
                vec![intent],
                data.as_ref(),
                &eframe::egui::Context::default(),
            );
        };
        let name = |app: &mut PatmosApp, text: &str| {
            match app.name_prompt.as_mut() {
                Some(NamePrompt::Media { name, .. } | NamePrompt::Collection { name, .. }) => {
                    *name = text.to_owned();
                }
                other => panic!("{other:?}"),
            }
            app.apply_name_prompt(NameChoice::Confirm, &eframe::egui::Context::default());
        };
        let fault = |app: &PatmosApp| match &app.name_prompt {
            Some(NamePrompt::Collection { fault, .. }) => *fault,
            _ => None,
        };

        send(&mut app, view::LibraryIntent::Rename(media.0));
        name(&mut app, "Batismo");
        assert!(app.name_prompt.is_none());
        assert_eq!(all_rows(&mut app)[0].title, "Batismo");
        let row = app.items[0].clone();
        assert_eq!(
            super::super::sidebar::run_item_label(&app, &row).0,
            "Batismo"
        );

        for list in ["Domingo", "Jovens"] {
            lock_library(&app.library).add_playlist(list).unwrap();
        }
        app.refresh_library_lists();
        let lists = |app: &mut PatmosApp| {
            app.library_data(&eframe::egui::Context::default())
                .unwrap()
                .playlists
        };
        let at = lists(&mut app).len() - 2;
        send(
            &mut app,
            view::LibraryIntent::TogglePlaylist {
                media: media.0,
                playlist: at,
            },
        );
        send(&mut app, view::LibraryIntent::RenameCollection(at));
        name(&mut app, "  ");
        assert_eq!(fault(&app), Some(NameFault::Empty));
        name(&mut app, "Jovens");
        assert_eq!(fault(&app), Some(NameFault::Duplicate));
        name(&mut app, "Culto");
        assert!(app.name_prompt.is_none());
        assert_eq!(lists(&mut app)[at], "Culto");

        send(&mut app, view::LibraryIntent::Collection(Some(at)));
        send(&mut app, view::LibraryIntent::DeleteCollection(at));
        let data = app.library_data(&ctx).unwrap();
        assert_eq!(data.collection, None, "back to all the media");
        assert!(!data.playlists.contains(&"Culto".to_owned()));
        assert_eq!(app.media.len(), 1, "the file stays");
        app.apply_notice_action(&ctx);
        assert_eq!(lists(&mut app)[at], "Culto");
        send(&mut app, view::LibraryIntent::Collection(Some(at)));
        assert_eq!(all_rows(&mut app).len(), 1, "with its file");
    }

    #[test]
    fn the_delete_and_export_entries_ask_where_they_asked_before() {
        let mut app = app();
        let a = add_song(&app, "A");
        open_songs(&mut app, None);
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Delete(a.0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        assert_eq!(app.pending_delete, Some(a), "the same confirmation");
        app.pending_delete = None;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("b.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&path)
            .unwrap();
        let media = lock_library(&app.library).import_media(&path).unwrap();
        app.refresh_media().unwrap();
        app.floating.open_topic(Topic::Media);
        let data = app.library_data(&eframe::egui::Context::default());
        app.apply_library_intents(
            vec![view::LibraryIntent::Delete(media.0)],
            data.as_ref(),
            &eframe::egui::Context::default(),
        );
        assert_eq!(app.pending_delete_media, Some(media));
        app.apply_library_intents(
            vec![view::LibraryIntent::UseAsBackground(media.0)],
            None,
            &eframe::egui::Context::default(),
        );
        assert_eq!(app.event_background, Some(media));
    }

    #[test]
    fn editar_on_an_announcement_in_tudo_opens_its_fields() {
        let mut library = patmos_library::Library::open_in_memory().expect("library");
        let first = library.add_announcement("Um").expect("announcement");
        library.add_announcement("Dois").expect("announcement");
        let (mut app, _dir) = super::super::tests::app_on(library);
        let ctx = eframe::egui::Context::default();
        app.open_library_on(view::RunLibrary::All);
        app.apply_library_intents(
            vec![view::LibraryIntent::Of(
                view::RunLibrary::Announcements,
                Box::new(view::LibraryIntent::Edit(first)),
            )],
            None,
            &ctx,
        );
        assert_eq!(app.floating.topic(), Some(Topic::Announcements));
        assert_eq!(app.announce.selected_id(), Some(first));
    }

    #[test]
    fn editar_on_a_fundo_opens_its_editor() {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _dir) = super::super::tests::app_on(library);
        let ctx = eframe::egui::Context::default();
        app.backdrop.new_background();
        app.backdrop.save_as_new("Noite");
        let id = app.backdrop.selected().expect("saved look");
        app.backdrop.close_editor();
        app.open_library_on(view::RunLibrary::All);
        let key = i64::try_from(id).expect("key");
        app.apply_library_intents(
            vec![view::LibraryIntent::Of(
                view::RunLibrary::Looks,
                Box::new(view::LibraryIntent::EditLook(key)),
            )],
            None,
            &ctx,
        );
        assert!(app.backdrop.editing());
        assert_eq!(app.page, Some(view::Page::EditFundo));
    }

    #[test]
    fn another_tab_keeps_the_search_with_nothing_marked_and_leaving_empties_it() {
        let mut app = app();
        let a = add_song(&app, "A");
        open_songs(&mut app, None);
        click(&mut app, a);
        app.search = "x".into();
        app.floating.open_topic(Topic::Media);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        assert_eq!(data.marked, 0);
        assert_eq!(data.search, "x");
        assert_eq!(data.found, Some([0; 7]));
        app.floating.close_topic();
        let _ = app.library_data(&eframe::egui::Context::default());
        app.floating.open_topic(Topic::Media);
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        assert!(data.search.is_empty());
    }

    #[test]
    fn the_find_key_opens_songs_and_focuses_the_search() {
        let mut app = app();
        app.open_library_search();
        assert_eq!(app.floating.topic(), Some(Topic::Songs));
        assert!(app.focus_search);
        // Media stays where it is.
        app.floating.open_topic(Topic::Media);
        app.open_library_search();
        assert_eq!(app.floating.topic(), Some(Topic::Media));
    }

    #[test]
    fn no_panel_data_for_a_topic_that_is_not_a_library() {
        let mut app = app();
        app.floating.open_topic(Topic::Obs);
        assert!(
            app.library_data(&eframe::egui::Context::default())
                .is_none()
        );
    }

    #[test]
    fn media_gestures_follow_the_deck_and_leaving_the_library_clears_the_set() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let ids: Vec<_> = (0..3)
            .map(|shade| {
                let path = png(dir.path(), &format!("{shade}.png"), shade);
                lock_library(&app.library).import_media(&path).unwrap()
            })
            .collect();
        app.refresh_media().unwrap();
        app.floating.open_topic(Topic::Media);
        let _ = app.library_data(&eframe::egui::Context::default());
        let ctx = eframe::egui::Context::default();
        let send = |app: &mut PatmosApp, intent: view::LibraryIntent| {
            let data = app.library_data(&eframe::egui::Context::default());
            app.apply_library_intents(vec![intent], data.as_ref(), &ctx);
        };
        send(&mut app, view::LibraryIntent::Click(ids[0].0));
        assert_eq!(app.media_pick.ids, [ids[0]]);
        assert!(
            app.library_panel
                .picked
                .iter()
                .any(|pick| matches!(pick, Pick::Media(id) if *id == ids[0]))
        );
        send(
            &mut app,
            view::LibraryIntent::Choose(patmos_core::Gesture::Toggle(ids[2].0)),
        );
        let listed = app.listed_media();
        let in_order = |want: &[MediaId]| -> Vec<MediaId> {
            listed
                .iter()
                .copied()
                .filter(|id| want.contains(id))
                .collect()
        };
        assert_eq!(app.media_pick.ids, in_order(&[ids[0], ids[2]]));
        assert!(
            app.library_panel
                .picked
                .iter()
                .any(|pick| matches!(pick, Pick::Media(id) if *id == ids[2])),
            "Ctrl+click adds the row to what the roteiro gets"
        );
        send(
            &mut app,
            view::LibraryIntent::Choose(patmos_core::Gesture::Range(ids[1].0)),
        );
        let from = listed.iter().position(|id| *id == ids[2]).expect("anchor");
        let to = listed.iter().position(|id| *id == ids[1]).expect("range");
        let (lo, hi) = (from.min(to), from.max(to));
        assert_eq!(app.media_pick.ids, listed[lo..=hi]);
        app.floating.close_topic();
        app.release_closed_media_list();
        assert!(app.media_pick.ids.is_empty());
    }

    #[test]
    fn the_centre_bar_follows_the_selection_and_closing_the_deck_clears_it() {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let first = png(dir.path(), "a.png", 1);
        let second = png(dir.path(), "b.png", 4);
        let left = lock_library(&app.library).import_media(&first).unwrap();
        let right = lock_library(&app.library).import_media(&second).unwrap();
        let deck = lock_library(&app.library)
            .add_deck_item(app.event.id, "Palavra", &[left, right])
            .unwrap();
        app.refresh_media().unwrap();
        app.reload_items().unwrap();
        app.selection = Some(crate::session::Selection::Item(deck));
        let picked = |app: &PatmosApp| {
            let data = app.viewer_data(None, None).expect("deck");
            data.cards()
                .iter()
                .map(|card| card.selected)
                .collect::<Vec<_>>()
        };
        app.media_pick = patmos_core::Pick {
            ids: vec![left],
            anchor: Some(left),
        };
        app.media_list = Some(crate::app::MediaList::Library);
        assert_eq!(
            picked(&app),
            [false, false],
            "a file chosen in the library is not a chosen slide"
        );
        app.media_pick = patmos_core::Pick::default();
        let ctx = eframe::egui::Context::default();
        let mut actions = Vec::new();
        app.apply_viewer_intents(
            vec![view::ViewerIntent::Pick {
                index: 1,
                gesture: patmos_core::Gesture::Click(1),
            }],
            None,
            &mut actions,
            &ctx,
        );
        assert_eq!(picked(&app), [false, true]);
        app.apply_viewer_intents(
            vec![view::ViewerIntent::Pick {
                index: 0,
                gesture: patmos_core::Gesture::Toggle(0),
            }],
            None,
            &mut actions,
            &ctx,
        );
        assert_eq!(picked(&app), [true, true]);
        app.selection = None;
        app.release_closed_media_list();
        assert!(app.media_pick.ids.is_empty());
    }

    fn deck_app() -> (
        PatmosApp,
        ItemId,
        patmos_library::MediaId,
        patmos_library::MediaId,
    ) {
        let mut app = app();
        let dir = tempfile::tempdir().unwrap();
        let first = png(dir.path(), "a.png", 1);
        let second = png(dir.path(), "b.png", 4);
        let a = lock_library(&app.library).import_media(&first).unwrap();
        let b = lock_library(&app.library).import_media(&second).unwrap();
        let item = lock_library(&app.library)
            .add_deck_item(app.event.id, "Avisos", &[a, b])
            .unwrap();
        app.refresh_media().unwrap();
        app.reload_items().unwrap();
        (app, item, a, b)
    }

    #[test]
    fn removing_a_deck_image_offers_undo_and_undo_puts_it_back() {
        let (mut app, item, a, b) = deck_app();
        let ctx = eframe::egui::Context::default();
        app.remove_deck_image(item, 1, &ctx);
        assert_eq!(app.deck_by_id(item).unwrap().images, vec![a]);
        assert_eq!(app.notice.as_deref(), Some("Imagem excluída"));
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.apply_notice_action(&ctx);
        assert_eq!(app.deck_by_id(item).unwrap().images, vec![a, b]);
    }

    #[test]
    fn deleting_a_deck_offers_undo_and_undo_puts_it_back() {
        let (mut app, item, a, b) = deck_app();
        let ctx = eframe::egui::Context::default();
        app.floating.open_topic(Topic::Slides);
        app.refresh_library_lists();
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        app.apply_library_intents(vec![view::LibraryIntent::Delete(0)], Some(&data), &ctx);
        assert!(app.items.is_empty());
        assert!(lock_library(&app.library).decks().unwrap().is_empty());
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
        app.apply_notice_action(&ctx);
        assert_eq!(
            lock_library(&app.library).decks().unwrap()[0].images,
            vec![a, b]
        );
        assert_eq!(app.deck_by_id(item).unwrap().images, vec![a, b]);
    }

    #[test]
    fn editing_a_deck_used_by_another_run_order_offers_a_copy() {
        let (mut app, item, a, b) = deck_app();
        let other = lock_library(&app.library)
            .create_event("2026-12-07", "Noite")
            .unwrap();
        lock_library(&app.library)
            .add_deck_item(other, "Avisos", &[a, b])
            .unwrap();
        let ctx = eframe::egui::Context::default();
        app.remove_deck_image(item, 1, &ctx);
        assert_eq!(
            app.notice_action_label().as_deref(),
            Some("Só neste roteiro")
        );
        app.apply_notice_action(&ctx);
        assert_eq!(app.deck_by_id(item).unwrap().images, vec![a]);
        let night = lock_library(&app.library).run_order(other).unwrap();
        match &night[0] {
            RunItem::Deck(deck) => assert_eq!(deck.images, vec![a, b]),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_live_deck_keeps_its_slide_when_the_deck_is_edited() {
        let (mut app, item, a, b) = deck_app();
        let ctx = eframe::egui::Context::default();
        let deck = app.deck_by_id(item).unwrap().clone();
        app.go_live_deck(deck, 1, &ctx);
        let before = super::super::with_shared(&app.shared, |shared| match &shared.live {
            Some(super::super::live::Live::Deck(playback)) => playback.images[playback.index],
            _ => panic!("live deck"),
        });
        assert_eq!(before, b);
        app.remove_deck_image(item, 0, &ctx);
        let after = super::super::with_shared(&app.shared, |shared| match &shared.live {
            Some(super::super::live::Live::Deck(playback)) => playback.images[playback.index],
            _ => panic!("live deck"),
        });
        assert_eq!(after, b);
        let _ = a;
    }

    fn send(app: &mut PatmosApp, intent: view::LibraryIntent) {
        let ctx = eframe::egui::Context::default();
        let data = app.library_data(&ctx);
        app.apply_library_intents(vec![intent], data.as_ref(), &ctx);
    }

    fn on(app: &mut PatmosApp) -> Vec<String> {
        all_rows(app)
            .into_iter()
            .filter(|row| row.on)
            .map(|row| row.title)
            .collect()
    }

    #[test]
    fn typing_chooses_the_first_result_the_arrows_move_it_and_enter_adds_it() {
        let mut app = app();
        for title in ["Graça", "Graça maior", "Outro"] {
            add_song(&app, title);
        }
        open_songs(&mut app, None);
        send(&mut app, view::LibraryIntent::Search("gra".into()));
        assert_eq!(app.library_panel.reveal, Some(0));
        assert_eq!(on(&mut app), ["Graça"]);
        send(&mut app, view::LibraryIntent::Step { down: true });
        assert_eq!(on(&mut app), ["Graça maior"]);
        send(&mut app, view::LibraryIntent::Step { down: true });
        assert_eq!(on(&mut app), ["Graça maior"], "the last one stays chosen");
        send(&mut app, view::LibraryIntent::Step { down: false });
        assert_eq!(on(&mut app), ["Graça"]);
        send(&mut app, view::LibraryIntent::Step { down: true });
        send(&mut app, view::LibraryIntent::Add);
        assert_eq!(titles(&app), ["Graça maior"]);
        assert!(
            app.focus_search && app.library_panel.select_search,
            "the text is selected for the next song"
        );
        send(&mut app, view::LibraryIntent::Search("nada disso".into()));
        assert!(app.library_panel.picked.is_empty());
        send(&mut app, view::LibraryIntent::Add);
        assert_eq!(
            titles(&app),
            ["Graça maior"],
            "nothing found, nothing added"
        );
        send(&mut app, view::LibraryIntent::Search(String::new()));
        assert!(on(&mut app).is_empty(), "no text, nothing chosen");
    }

    #[test]
    fn a_line_of_the_lyrics_finds_the_song_and_shows_the_line() {
        let mut app = app();
        let song = patmos_core::Song::from_pasted("Hino", "Santo é o Senhor\nDigno de louvor");
        lock_library(&app.library).add_song(&song).unwrap();
        add_song(&app, "Louvor");
        open_songs(&mut app, None);
        let library = std::sync::Arc::clone(&app.library);
        app.song_search.read_now(&library);
        send(&mut app, view::LibraryIntent::Search("louvor".into()));
        let rows = all_rows(&mut app);
        assert_eq!(rows[0].title, "Louvor", "the title comes first");
        assert!(rows[0].found.is_none());
        assert_eq!(rows[1].title, "Hino");
        let found = rows[1].found.as_ref().expect("the line");
        assert_eq!(found.text, "Digno de louvor");
        assert_eq!(&found.text[found.marks[0].clone()], "louvor");
    }

    #[test]
    fn songs_are_chosen_with_ctrl_shift_and_all_and_added_in_list_order() {
        let mut app = app();
        let ids: Vec<SongId> = ["A", "B", "C", "D"]
            .iter()
            .map(|title| add_song(&app, title))
            .collect();
        open_songs(&mut app, None);
        let choose = |app: &mut PatmosApp, gesture| {
            send(app, view::LibraryIntent::Choose(gesture));
        };
        use patmos_core::Gesture;
        send(&mut app, view::LibraryIntent::Click(ids[3].0));
        choose(&mut app, Gesture::Toggle(ids[0].0));
        assert_eq!(on(&mut app), ["A", "D"]);
        choose(&mut app, Gesture::Toggle(ids[3].0));
        assert_eq!(on(&mut app), ["A"], "a second Ctrl+click takes it out");
        send(&mut app, view::LibraryIntent::Click(ids[3].0));
        choose(&mut app, Gesture::Range(ids[1].0));
        assert_eq!(on(&mut app), ["B", "C", "D"], "Shift works upwards too");
        add(&mut app);
        assert_eq!(titles(&app), ["B", "C", "D"]);
        app.select_all_media();
        assert_eq!(on(&mut app).len(), 4);
        assert_eq!(app.library_panel.picked.len(), 4);
    }

    #[test]
    fn a_list_is_filtered_once_until_something_changes() {
        let mut app = app();
        add_song(&app, "A");
        open_songs(&mut app, None);
        let library = std::sync::Arc::clone(&app.library);
        app.song_search.read_now(&library);
        let _ = all_rows(&mut app);
        let made = app.library_panel.filtered;
        for _ in 0..10 {
            let _ = all_rows(&mut app);
        }
        assert_eq!(app.library_panel.filtered, made, "the same list is kept");
        send(&mut app, view::LibraryIntent::Search("a".into()));
        let _ = all_rows(&mut app);
        let typed = app.library_panel.filtered;
        assert!(typed > made);
        let _ = all_rows(&mut app);
        assert_eq!(app.library_panel.filtered, typed);
    }

    #[test]
    fn removing_a_deck_image_offers_undo_over_an_older_notice() {
        let (mut app, item, a, _) = deck_app();
        let ctx = eframe::egui::Context::default();
        app.notice.info("Aviso anterior");
        app.remove_deck_image(item, 1, &ctx);
        assert_eq!(app.deck_by_id(item).unwrap().images, vec![a]);
        assert_eq!(app.notice.as_deref(), Some("Imagem excluída"));
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    }

    #[test]
    fn deleting_a_live_deck_from_slides_asks_first_and_then_ends_it() {
        let (mut app, item, _, _) = deck_app();
        let ctx = eframe::egui::Context::default();
        let deck = app.deck_by_id(item).unwrap().clone();
        app.go_live_deck(deck, 0, &ctx);
        app.floating.open_topic(Topic::Slides);
        app.refresh_library_lists();
        let data = app.library_data(&eframe::egui::Context::default()).unwrap();
        app.apply_library_intents(vec![view::LibraryIntent::Delete(0)], Some(&data), &ctx);
        assert!(app.run_pending.is_some(), "{:?}", app.run_pending);
        assert_eq!(app.live, Some(item));
        assert!(!lock_library(&app.library).decks().unwrap().is_empty());
        let mut actions = Vec::new();
        app.apply_run_intents(
            vec![super::super::view::RunIntent::ConfirmYes],
            &mut actions,
            &ctx,
        );
        assert!(lock_library(&app.library).decks().unwrap().is_empty());
        assert_eq!(app.live, None);
        assert_eq!(app.notice_action_label().as_deref(), Some("Desfazer"));
    }

    #[test]
    fn the_wall_lists_every_kind_and_a_future_run_order_is_not_a_use() {
        let mut app = app();
        let song = add_song(&app, "Alfa");
        let past = lock_library(&app.library)
            .create_event("2026-01-04", "Culto")
            .unwrap();
        lock_library(&app.library).add_item(past, song).unwrap();
        app.reload_summaries().expect("summaries");
        let entry = |app: &PatmosApp, today: &str| {
            app.wall_entries(today)
                .into_iter()
                .find(|entry| entry.kind == Kind::Song)
                .expect("the song")
        };
        assert_eq!(entry(&app, "2026-02-01").used.date, "2026-01-04");
        assert_eq!(entry(&app, "2025-12-01").used.date, "");
        assert!(
            app.wall_entries("2026-02-01")
                .iter()
                .all(|entry| entry.kind != Kind::Look),
            "no shipped model is on the wall"
        );
    }

    #[test]
    fn the_wall_shows_everything_and_chooses_and_adds_across_the_kinds() {
        let (mut app, _, a, b) = deck_app();
        for title in ["Ana", "Bela", "Cira", "Dora"] {
            add_song(&app, title);
        }
        let notice = lock_library(&app.library)
            .add_announcement("Almoço")
            .unwrap();
        app.reload_announcements();
        app.reload_summaries().unwrap();
        app.floating.open_topic(Topic::Library);
        let ctx = eframe::egui::Context::default();
        let data = app.library_data(&ctx).unwrap();
        assert!(data.found.is_none(), "no counts with nothing typed");
        assert_eq!(
            data.listed.len(),
            8,
            "every item, not the best of each kind"
        );

        // Nothing was in a service yet: files go by the day they came in, then the names. A song, a file and the announcement,
        // chosen in any order.
        let of = |kind, gesture| {
            view::LibraryIntent::Of(kind, Box::new(view::LibraryIntent::Choose(gesture)))
        };
        use patmos_core::Gesture;
        let song = data
            .listed
            .iter()
            .find(|row| row.kind == RunLibrary::Songs)
            .expect("a song")
            .key;
        send(
            &mut app,
            of(RunLibrary::Announcements, Gesture::Click(notice)),
        );
        send(&mut app, of(RunLibrary::Media, Gesture::Toggle(b.0)));
        send(&mut app, of(RunLibrary::Songs, Gesture::Toggle(song)));
        assert_eq!(on(&mut app), ["Almoço", "b.png", "Ana"]);
        assert_eq!(app.media_pick.ids, [b]);
        let before = app.items.len();
        send(&mut app, view::LibraryIntent::Add);
        assert!(app.items.len() >= before + 3);
        let song_at = app.items.iter().position(|item| item.as_song().is_some());
        let file_at = app
            .items
            .iter()
            .position(|item| matches!(item, RunItem::Image(image) if image.media == b));
        assert!(file_at.unwrap() < song_at.unwrap(), "in the order shown");

        // Shift takes everything between, across kinds.
        send(&mut app, of(RunLibrary::Songs, Gesture::Click(song)));
        send(&mut app, of(RunLibrary::Media, Gesture::Range(a.0)));
        assert_eq!(on(&mut app).len(), 3, "{:?}", on(&mut app));

        send(&mut app, view::LibraryIntent::ByName(true));
        let data = app.library_data(&ctx).unwrap();
        assert_eq!(
            data.listed[1].kind,
            RunLibrary::Announcements,
            "by name alone: a.png, then Almoço, and not the two files first"
        );
        send(&mut app, view::LibraryIntent::ByName(false));
        let everything = app.library_data(&ctx).unwrap().listed.len();
        send(
            &mut app,
            view::LibraryIntent::Only(Some(view::LibraryOnly::Colour(Colour::Purple))),
        );
        let data = app.library_data(&ctx).unwrap();
        assert!(data.listed.len() < everything, "only what has the colour");
        send(&mut app, view::LibraryIntent::Only(None));
        assert_eq!(app.library_data(&ctx).unwrap().listed.len(), everything);

        // Typing filters every tab, chooses the first, and a tab keeps the text.
        send(&mut app, view::LibraryIntent::Search("almoco".into()));
        let data = app.library_data(&ctx).unwrap();
        assert_eq!(data.found, Some([1, 0, 0, 0, 0, 0, 1]));
        assert_eq!(on(&mut app), ["Almoço"]);
        send(
            &mut app,
            view::LibraryIntent::Tab(RunLibrary::Announcements),
        );
        let data = app.library_data(&ctx).unwrap();
        assert_eq!((data.search.as_str(), data.listed.len()), ("almoco", 1));
        assert_eq!(app.announce.selected_id(), Some(notice));
    }
}
