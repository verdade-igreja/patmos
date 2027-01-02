//! The library page (Biblioteca): Músicas, Slides, Mídia and Anúncios as tabs of one page in
//! the middle column.
//!
//! The header carries "Adicionando em <seção> ▾", the section new items go to, and on Músicas
//! a "•••" whose menu holds "Importar pasta…". On Anúncios the same "•••" holds "Excluir".
//! The body starts with a text tab bar. Músicas is a list on the left (search, the songs, and
//! a dashed "+ Nova música") and the song clicked on the right. Slides is the list of decks
//! with the two new-deck rows at its end. Mídia is a short search, one Tudo · Imagens · Vídeos
//! control and "Importar…" on one line, the collections as pills under it (a dashed
//! "+ Nova coleção" last) and the files as a grid of tiles. Anúncios is a list on the left
//! (the announcements and a dashed "+ Novo anúncio") and the editor on the right. The foot
//! says what is chosen, offers the one plain action of the tab and the blue
//! "Adicionar em <seção>" (Enter).
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never reads the
//! application: marking, targets and adding are the application's.

mod pane;
mod wall;

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, Size, TextInput, TextRole, Variant, Width, paint_icon,
    place, radius, size, space,
};

use super::super::fundo_search::Colour;
use super::announcements::{self, Edit as AnnounceEdit};
use super::backgrounds::colour_key;
use super::page::Parts;
use super::run_order::{Library, Swatch, paint_swatch};
use super::song_detail;
use patmos_kit::arrows;

/// The list column of Anúncios: this share of the body, at most [`LIST_MAX_W`].
const LIST_SHARE: f32 = 0.42;
const LIST_MAX_W: f32 = 400.0;
/// Title (body) and subtitle (small), with `space::SM` above and below and `space::XS` between.
const LIST_ROW_H: f32 =
    space::SM + TextRole::Body.size() + space::XS + TextRole::Small.size() + space::SM;
const ORDER_W: f32 = 176.0;
const CREATE_W: f32 = 116.0;
const CREATE_MENU_W: f32 = 312.0;
const LIST_PICTURE_W: f32 = 64.0;
const TARGET_W: f32 = 260.0;
const MAIN_W: f32 = 260.0;
const PLAIN_W: f32 = 220.0;
/// The key of the foot's plain action.
const PLAIN_KEY: &str = if cfg!(target_os = "macos") {
    "⌘↵"
} else {
    "Ctrl ↵"
};
const CHIP_MAX_W: f32 = 220.0;
const NAME_W: f32 = 200.0;
/// A small tag ("no roteiro"): small text with `space::XS` above and below.
const TAG_H: f32 = TextRole::Small.size() + space::XS + space::XS;
/// A collection pill: body text in a rounded chip.
const PILL_H: f32 = 28.0;
const DASH: f32 = 5.0;
const DASH_GAP: f32 = 4.0;
const MENU_W: f32 = 248.0;
/// "Importar pasta…" in the Músicas header menu.
const SONGS_MENU_W: f32 = 200.0;
/// A hairline, in design points.
const HAIRLINE: f32 = 1.0;
/// One row of a list, or one tile of Mídia.
pub(crate) struct Row<'a> {
    /// What the row is of. The wall of "Tudo" has every kind.
    pub kind: Library,
    /// The words on the first slide of a song or an announcement, for its picture.
    pub slide: &'a str,
    /// Opaque to the view: a song id, a media id or the index of a deck.
    pub key: i64,
    pub title: &'a str,
    /// The artist of a song, under the title; the length of a video, on its tile.
    pub detail: &'a str,
    /// Músicas: the line of the lyrics the search found, shown in place of the artist with the
    /// searched words stressed.
    pub found: Option<&'a patmos_library::FoundLine>,
    /// Small pills: "sem letra", "não enviado", a marked version. Mídia still uses "no roteiro".
    pub tags: &'a [String],
    /// Blue: the row shown on the right, or the chosen media tile.
    pub on: bool,
    /// Músicas: this song is in the run order. Drawn as a quiet mark, never as the selected fill.
    pub in_run: bool,
    /// A media row shows its thumbnail.
    pub swatch: Option<Swatch<'a>>,
    /// A song with an image of its own behind it: its words are drawn over this.
    pub behind: Option<Swatch<'a>>,
    /// Stored pixel size of a media file. Nothing is a 16:9 thumbnail.
    pub pixels: Option<[u32; 2]>,
    /// Mídia only: whether the file is in each collection of [`State::playlists`].
    pub lists: &'a [bool],
    /// The row is a file the system file manager can show.
    pub file: bool,
    /// Anúncios: this announcement is on air. The pill is painted only then; its width is
    /// reserved on every announcement row so the title does not move.
    pub live: bool,
}

/// The rows of a list. The page asks only for the ones it draws, so a library of thousands of
/// songs costs as much as one screen of them.
pub(crate) trait Rows {
    fn len(&self) -> usize;
    /// Hands row `index` to `draw`. Nothing for a row that is not there.
    fn row(&self, index: usize, draw: &mut dyn FnMut(&Row<'_>));
}

/// Rows already at hand: the tests and the design screens.
#[cfg(test)]
impl<const N: usize> Rows for [Row<'_>; N] {
    fn len(&self) -> usize {
        N
    }

    fn row(&self, index: usize, draw: &mut dyn FnMut(&Row<'_>)) {
        if let Some(row) = self.get(index) {
            draw(row);
        }
    }
}

/// Rows already at hand: the design screens.
#[cfg(any(test, feature = "design"))]
impl Rows for Vec<Row<'_>> {
    fn len(&self) -> usize {
        Vec::len(self)
    }

    fn row(&self, index: usize, draw: &mut dyn FnMut(&Row<'_>)) {
        if let Some(row) = self.get(index) {
            draw(row);
        }
    }
}

pub(crate) struct State<'a> {
    /// Músicas: the songs with a background of their own.
    pub worn: &'a [i64],
    pub kind: Library,
    /// The sections of the run order, in order.
    pub targets: &'a [String],
    /// Index in `targets`; `None` is the end of the run order.
    pub target: Option<usize>,
    pub search: &'a str,
    pub rows: &'a dyn Rows,
    /// Scroll the list to this row now.
    pub reveal: Option<usize>,
    /// With [`Self::focus_search`]: select the text, so typing replaces it.
    pub select_search: bool,
    /// How many each tab found, while something is typed.
    pub found: Option<[usize; TAB_COUNT]>,
    /// Mídia: the collections, how many files each holds, and how many files there are.
    pub playlists: &'a [String],
    pub counts: &'a [usize],
    pub total: usize,
    /// The collection the grid shows; `None` is all the media.
    pub collection: Option<usize>,
    /// Tudo (0), Imagens (1) or Vídeos (2).
    pub filter: usize,
    /// The wall of "Tudo" stands by name, not by the last use.
    pub by_name: bool,
    /// "Tudo" is a list, not a wall of tiles.
    pub as_list: bool,
    /// What "Tudo" is kept to: one collection, or one colour.
    pub only: Option<Only>,
    /// "Desfazer" beside "Voltar": only Anúncios has it, and `true` when there is something
    /// to give back.
    pub can_undo: Option<bool>,
    /// The chosen row, for the side panel.
    pub chosen: Option<usize>,
    /// The name of a new collection while it is typed.
    pub naming: Option<&'a str>,
    /// How many items "Adicionar" would add.
    pub marked: usize,
    pub locked: bool,
    /// Said in the list when it has no row.
    pub empty: &'a str,
    /// The button under [`Self::empty`]: "Criar \"texto\"", "Importar…". `None` when the page's own
    /// "new" rows are right under it.
    pub action: Option<&'a str>,
    /// Under `action`, on "Tudo" with nothing found: a fundo with the typed name.
    pub fundo_action: Option<&'a str>,
    /// Take the keyboard focus in the search field now (Ctrl/Cmd+F).
    pub focus_search: bool,
    /// Músicas: the song clicked, shown beside the list.
    pub preview: Option<song_detail::State<'a>>,
    /// The chosen fundo animado, moving, for the panel.
    pub playing: Option<&'a super::FundoPicture>,
    /// "Ligado a": what the chosen item goes with.
    pub links: &'a [String],
    /// How far the video being made for the library is.
    pub video_percent: Option<u32>,
    /// The foot's left line: what is chosen, or how the page works.
    pub hint: &'a str,
    /// The plain action of the foot can act: a song is shown ("Mostrar agora"), one file is
    /// chosen ("Usar como fundo").
    pub plain: bool,
    /// Anúncios: the editor of the chosen announcement. `None` on the other tabs.
    pub announce: Option<AnnounceEdit<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// The header's section menu: a section, or `None` for the end of the run order.
    Target(Option<usize>),
    /// A tab: another library.
    Tab(Library),
    Search(String),
    NewSong,
    /// "Modelos de letra": the Aparência da letra page.
    TextLook,
    ImportFolder,
    /// "Fundo desta música…" on a song's row.
    SongBackground(i64),
    NoSongBackground(i64),
    /// A click on a row.
    Click(i64),
    /// "Tudo": what a row of this kind asked for.
    Of(Library, Box<Intent>),
    /// Ctrl/Cmd or Shift with a click, or a right-click. A plain click stays [`Intent::Click`].
    Choose(patmos_core::Gesture<i64>),
    /// ↑ or ↓ in the search field.
    Step {
        down: bool,
    },
    Export(i64),
    /// "Editar música": the song editor on its version.
    Edit(i64),
    Delete(i64),
    /// Slides: rename the deck at this list index.
    Rename(i64),
    /// "Criar imagem" on the chosen fundo animado.
    MakeImage(i64),
    /// "Vídeo" on the chosen fundo animado.
    MakeVideo(i64),
    /// "Slides" on the chosen picture.
    MakeSlides(i64),
    /// "Cópia" of the chosen announcement.
    CopyAnnouncement(i64),
    /// A name under "Ligado a", by its place there.
    Link(usize),
    /// "Letra" on the chosen picture or video.
    MakeLyrics(i64),
    /// "Cópia" of the chosen slides, by their index.
    CopyDeck(i64),
    /// "Variação": a new fundo animado that starts as this one.
    Vary(i64),
    /// Slides: duplicate the deck at this list index.
    Duplicate(i64),
    UseAsBackground(i64),
    /// A fundo animado: marked as a favourite, or no longer.
    FavoriteLook(i64),
    /// Publicar: the file becomes the background override.
    PublishMedia(i64),
    /// Despublicar: the background override comes off.
    UnpublishMedia,
    /// Write this encaixe onto the selection, or onto this file when it is not selected.
    SetEncaixe(i64, patmos_core::Encaixe),
    /// Show this row's file in the system file manager.
    ShowFile(i64),
    /// "Editar" on a fundo animado.
    EditLook(i64),
    /// "Editar" on a picture or a video.
    EditFile(i64),
    /// "Exportar…" on a picture or a video.
    ExportFile(i64),
    Add,
    /// The foot's plain action: "Mostrar agora", or "Pôr no ar" in Anúncios.
    Plain,
    ChooseFiles,
    /// The button of an empty list.
    EmptyAction,
    EmptyFundo,
    NewDeckImages,
    NewDeckFolder,
    /// Tudo, Imagens or Vídeos.
    Filter(usize),
    /// The wall's order: by name, or by the last use.
    ByName(bool),
    /// The wall as a list, or as tiles.
    AsList(bool),
    /// Keep "Tudo" to a collection or a colour; `None` shows everything.
    Only(Option<Only>),
    /// "Desfazer" of the announcement editor.
    Undo,
    /// A collection chip; `None` is "Toda a mídia".
    Collection(Option<usize>),
    /// "+ Nova coleção": the name field opens in its place.
    StartCollection,
    PlaylistName(String),
    NewPlaylist,
    CancelCollection,
    TogglePlaylist {
        media: i64,
        playlist: usize,
    },
    /// "Renomear" of a collection, by its place in [`State::playlists`].
    RenameCollection(usize),
    DeleteCollection(usize),
    /// What the song beside the list asked for.
    Preview(song_detail::Intent),
    /// "+ Novo anúncio": creates one and chooses it.
    /// The editor on a new fundo animado, as "Novo fundo" in the Fundos strip.
    NewLook,
    NewAnnounce,
}

/// A control the page drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Target,
    Tab(usize),
    Search,
    /// The button of an empty list.
    EmptyAction,
    EmptyFundo,
    Row(usize),
    /// The "+" of a tile of the wall.
    TileAdd(usize),
    /// "Modelos de letra…", after "Nova música".
    /// "•••" on Músicas. Its menu holds [`Control::Import`].
    SongsMenu,
    Import,
    AllMedia,
    /// "Usados há pouco ▾" at the end of the kinds line, and its two entries.
    Order,
    OrderEntry(bool),
    /// "Criar", beside the search, and its entries.
    Create,
    CreateEntry(usize),
    /// "Aparência da letra…" in the "•••" of Músicas.
    TextLookEntry,
    /// "Editar" or "Renomear" beside the name in the side panel.
    Edit,
    /// "Sem fundo desta música" in the side panel.
    NoSongBackground,
    /// "Fundo desta música…" in the side panel.
    SongBackground,
    /// "Usar como fundo" in the side panel.
    UseBackground,
    /// The panel's picture of the chosen fundo animado, moving.
    PlayingLook,
    MakeImage,
    MakeVideo,
    MakeSlides,
    MakeLyrics,
    Link,
    CopyDeck,
    Vary,
    /// "Mostrar tudo" in the order menu.
    ShowEverything,
    /// The two view buttons: tiles (`false`) and list.
    View(bool),
    Chip(usize),
    /// The "⋯" of a collection.
    CollectionMenu(usize),
    NewCollection,
    CollectionName,
    Plain,
    Add,
    NewAnnounce,
    /// "•••" on Anúncios. Its menu holds [`Control::Delete`].
    AnnounceMenu,
    Delete,
    Live(usize),
    /// Músicas: the run-order mark on a song that is in the roteiro.
    InRun(usize),
    Preview,
    Name,
    Text,
    Pos(usize),
    Motion(usize),
    Secs(usize),
    Forever,
    DeleteYes,
    DeleteNo,
}

#[derive(Default)]
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub announce: Vec<announcements::Intent>,
    pub controls: Vec<(Control, Rect)>,
    /// Rows side by side in the list.
    pub across: usize,
    /// The search field has the keyboard.
    pub searching: bool,
}

/// How many tabs the page has.
pub(crate) const TAB_COUNT: usize = KIND_WORDS.len();

/// The kinds of the line: the tab each opens, its filter within Mídia, and its word.
const KIND_WORDS: [(Library, usize, &str); 7] = [
    (Library::All, 0, "lib-tab-all"),
    (Library::Songs, 0, "lib-tab-songs"),
    (Library::Media, 1, "lib-filter-images"),
    (Library::Media, 2, "lib-filter-videos"),
    // A part of "Tudo": filter 1 leaves only the fundos animados.
    (Library::All, 1, "lib-tab-looks"),
    (Library::Slides, 0, "lib-tab-slides"),
    (Library::Announcements, 0, "lib-tab-announce"),
];

/// The name of the section new items go to: the chosen one, else the end of the run order.
/// The section chosen to add in; `None` is the end of the run order.
fn target_section(state: &State<'_>) -> Option<String> {
    state
        .target
        .and_then(|index| state.targets.get(index))
        .cloned()
}

/// Draws the page in `parts`: the header's section menu, the body and the foot.
pub(super) fn show(ui: &mut egui::Ui, parts: Parts, m: Metrics, tr: &Tr, state: &State<'_>) -> Out {
    let mut out = Out::default();
    header(ui, parts.header, m, tr, state, &mut out);
    if state.kind == Library::Announcements {
        foot(ui, parts.foot, m, tr, state, &mut out);
    }
    let rest = parts.body.shrink(m.space(space::LG));
    if rest.width() > 0.0 && rest.height() > 0.0 {
        body(ui, rest, m, tr, state, &mut out);
    }
    if state.kind == Library::Announcements {
        let name = state.announce.as_ref().map(|edit| edit.name).unwrap_or("");
        let mut asked = announcements::Out {
            intents: Vec::new(),
            controls: Vec::new(),
        };
        announcements::confirm_delete(ui, m, tr, name, &mut asked);
        out.announce.extend(asked.intents);
        for (control, rect) in asked.controls {
            out.controls.push((map_announce_control(control), rect));
        }
    }
    let free = state.naming.is_none()
        && state
            .preview
            .as_ref()
            .is_none_or(|preview| preview.rename.is_none())
        && !ui.ctx().any_popup_open();
    let plain = state.plain;
    // Ctrl/Cmd+Enter first: a plain Enter also matches with a modifier held.
    if free
        && plain
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter))
    {
        out.intents.push(Intent::Plain);
    } else if free
        && state.marked > 0
        && !state.locked
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
    {
        out.intents.push(Intent::Add);
    }
    out
}

/// At the right of the header: the "•••" of Músicas, and on Anúncios also the section.
fn header(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let control = m.px(size::CONTROL);
    let right = rect.right() - m.space(space::LG);
    let top = rect.center().y - control / 2.0;
    if state.kind == Library::Songs {
        let dots = Rect::from_min_size(Pos2::new(right - control, top), Vec2::splat(control));
        songs_menu(ui, dots, m, tr, out);
    }
    if state.kind == Library::Announcements {
        let at = Rect::from_min_size(
            Pos2::new(right - m.px(TARGET_W), top),
            Vec2::new(m.px(TARGET_W), control),
        );
        target_menu(ui, at, m, tr, state, out);
        let dots = Rect::from_min_size(
            Pos2::new(at.left() - m.space(space::SM) - control, at.top()),
            Vec2::splat(control),
        );
        announce_menu(ui, dots, m, tr, state, out);
    }
}

/// The sections "Adicionar" can go to, and the menu that chooses one. A narrow `at` is the
/// caret joined to the "Adicionar" button.
fn target_menu(ui: &mut egui::Ui, at: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let theme = ui.theme();
    let label = match target_section(state) {
        Some(section) => tr.t_args("new-song-adding", &[("section", section)]),
        None => tr.t("new-song-adding-end"),
    };
    let mut child = place(ui, at, "library-target");
    let clicked = if at.width() < m.px(TARGET_W) * 0.5 {
        IconButton::new(Icon::CaretDown, &label)
            .variant(Variant::Outline)
            .show(&mut child, m, "library-target")
            .intent
            .is_some()
    } else {
        Button::new(&label)
            .variant(Variant::Outline)
            .icon(Icon::CaretDown)
            .width(Width::Fixed(TARGET_W))
            .show(&mut child, m, "library-target")
            .intent
            .is_some()
    };
    out.controls.push((Control::Target, at));
    let popup = egui::Popup::new(
        ui.scope_id().with("library-target-menu"),
        ui.ctx().clone(),
        at,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    let end = tr.t("new-song-end");
    let _ = patmos_kit::Menu::new(TARGET_W).show(popup, m, &theme, |body| {
        for (index, name) in state.targets.iter().enumerate() {
            if body.item(name).show().intent.is_some() {
                picked = Some(Intent::Target(Some(index)));
                body.close();
            }
        }
        if body.item(&end).show().intent.is_some() {
            picked = Some(Intent::Target(None));
            body.close();
        }
    });
    out.intents.extend(picked);
}

/// "Adicionar em <seção>", with how many when several are chosen.
fn add_label(tr: &Tr, state: &State<'_>) -> String {
    let count = ("count", state.marked.to_string());
    match target_section(state) {
        Some(section) if state.marked > 1 => {
            tr.t_args("lib-add-n-in", &[count, ("section", section)])
        }
        Some(section) => tr.t_args("lib-add-in", &[("section", section)]),
        None if state.marked > 1 => tr.t_args("lib-add-n-end", &[count]),
        None => tr.t("lib-add-end"),
    }
}

/// "•••" left of the section menu, on Músicas only. "Importar pasta…" lives here.
fn songs_menu(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, out: &mut Out) {
    let theme = ui.theme();
    let tip = tr.t("preview-more");
    let mut at = place(ui, rect, "library-songs-menu");
    let clicked = IconButton::new(Icon::Dots, &tip)
        .variant(Variant::Ghost)
        .show(&mut at, m, "library-songs-menu")
        .intent
        .is_some();
    out.controls.push((Control::SongsMenu, rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("library-songs-menu-popup"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let raw = tr.t("lib-import-row");
    let label = raw.trim_start_matches('+').trim();
    let mut picked = None;
    let _ = patmos_kit::Menu::new(SONGS_MENU_W).show(popup, m, &theme, |body| {
        let look = body.item(&tr.t("lib-text-look-row")).show();
        out.controls.push((Control::TextLookEntry, look.rect));
        if look.intent.is_some() {
            picked = Some(Intent::TextLook);
            body.close();
        }
        let shown = body.item(label).show();
        out.controls.push((Control::Import, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::ImportFolder);
            body.close();
        }
    });
    out.intents.extend(picked);
}

/// "•••" left of the section menu, on Anúncios. "Excluir" lives here and asks first.
fn announce_menu(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let theme = ui.theme();
    let tip = tr.t("preview-more");
    let mut at = place(ui, rect, "library-announce-menu");
    let clicked = IconButton::new(Icon::Dots, &tip)
        .variant(Variant::Ghost)
        .show(&mut at, m, "library-announce-menu")
        .intent
        .is_some();
    out.controls.push((Control::AnnounceMenu, rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("library-announce-menu-popup"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let label = tr.t("an-delete");
    let enabled = state.announce.as_ref().is_some_and(|edit| edit.chosen);
    let _ = patmos_kit::Menu::new(SONGS_MENU_W).show(popup, m, &theme, |body| {
        let copy = body.item(&tr.t("lib-make-copy")).enabled(enabled).show();
        out.controls.push((Control::CopyDeck, copy.rect));
        if copy.intent.is_some() {
            out.announce.push(announcements::Intent::Copy);
            body.close();
        }
        let shown = body.item(&label).enabled(enabled).danger(true).show();
        out.controls.push((Control::Delete, shown.rect));
        if shown.intent.is_some() {
            announcements::set_asking_delete(ui.ctx(), true);
            body.close();
        }
    });
}

/// The hint, the plain action of the tab and the blue "Adicionar em <seção>".
fn foot(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let pad = m.space(space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let control = m.px(size::CONTROL);
    let main = Rect::from_min_size(
        Pos2::new(
            inner.right() - m.px(MAIN_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(MAIN_W), control),
    );
    let on_air = state.announce.as_ref().is_some_and(|edit| edit.on_air);
    let plain_key = Some(match state.kind {
        Library::Announcements if on_air => "an-take-off",
        Library::Announcements => "an-put-on-air",
        _ => "lib-show-now",
    });
    let plain = Rect::from_min_size(
        Pos2::new(main.left() - m.space(space::MD) - m.px(PLAIN_W), main.top()),
        Vec2::new(m.px(PLAIN_W), control),
    );
    let note_right = plain.left();
    let note = Rect::from_min_max(
        inner.min,
        Pos2::new((note_right - pad).max(inner.left()), inner.bottom()),
    );
    let font = m.font(TextRole::Small);
    let line = patmos_kit::ellipsize(ui, state.hint, font.clone(), note.width());
    patmos_kit::paint_text(ui, note, &line, font, theme.text.muted, Align2::LEFT_CENTER);
    if let Some(key) = plain_key {
        let label = tr.t(key);
        let mut at = place(ui, plain, "library-plain");
        let why = tr.t(choose_reason(state.kind));
        if Button::new(&label)
            .why(&why)
            .key(PLAIN_KEY)
            .enabled(state.plain)
            .width(Width::Fixed(PLAIN_W))
            .show(&mut at, m, "library-plain")
            .intent
            .is_some()
        {
            out.intents.push(Intent::Plain);
        }
        out.controls.push((Control::Plain, plain));
    }
    let label = add_label(tr, state);
    let mut at = place(ui, main, "library-add");
    let why = tr.t(if state.locked {
        "run-locked"
    } else {
        choose_reason(state.kind)
    });
    if Button::new(&label)
        .why(&why)
        .variant(Variant::Default)
        .key("↵")
        .enabled(state.marked > 0 && !state.locked)
        .width(Width::Fixed(MAIN_W))
        .show(&mut at, m, "library-add")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Add);
    }
    out.controls.push((Control::Add, main));
}

/// What to do before the foot's buttons can act.
fn choose_reason(kind: Library) -> &'static str {
    match kind {
        Library::Songs => "why-choose-song",
        Library::Media => "why-choose-media",
        Library::Slides => "why-choose-deck",
        Library::Announcements => "why-choose-announcement",
        Library::All => "why-choose-item",
        Library::Looks => "why-look",
    }
}

/// The search, the tabs that filter what it finds, then the tab's own layout.
fn body(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let field = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(size::CONTROL)));
    let new = Rect::from_min_size(
        Pos2::new(field.right() - m.px(CREATE_W), field.top()),
        Vec2::new(m.px(CREATE_W), field.height()),
    );
    create_menu(ui, new, m, tr, out);
    search(
        ui,
        field.with_max_x(new.left() - m.space(space::SM)),
        m,
        tr,
        state,
        out,
    );
    let rect = Rect::from_min_max(
        Pos2::new(
            rect.left(),
            (field.bottom() + m.space(space::SM)).min(rect.bottom()),
        ),
        rect.max,
    );
    let line = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(size::CONTROL)));
    // Anúncios is its list and editor, with no order to choose.
    let words = if state.kind != Library::Announcements {
        let side = Vec2::splat(line.height());
        let list = Rect::from_min_size(Pos2::new(line.right() - side.x, line.top()), side);
        let tiles = list.translate(Vec2::new(-side.x - m.space(space::XS), 0.0));
        view_button(ui, tiles, m, tr, state, false, out);
        view_button(ui, list, m, tr, state, true, out);
        // With no room for every word of the line, the order is its arrow alone.
        let words = tiles.left() - m.space(space::SM) * 2.0 - m.px(ORDER_W) - line.left();
        let labels = kind_labels(tr);
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let narrow = patmos_kit::kinds_width(ui, m, &labels, words / m.scale) > words;
        let order_w = if narrow { side.x } else { m.px(ORDER_W) };
        let order = Rect::from_min_size(
            Pos2::new(tiles.left() - m.space(space::SM) - order_w, line.top()),
            Vec2::new(order_w, line.height()),
        );
        order_menu(ui, order, m, tr, state, narrow, out);
        line.with_max_x(order.left() - m.space(space::SM))
    } else {
        line
    };
    kinds(ui, words, m, tr, state, out);
    let bar_h = line.height();
    let mut rest = Rect::from_min_max(
        Pos2::new(
            rect.left(),
            (rect.top() + bar_h + m.space(space::MD)).min(rect.bottom()),
        ),
        rect.max,
    );
    if rest.height() <= 0.0 {
        return;
    }
    // The side panel stands under the search and the kinds, which keep the whole width.
    if state.kind != Library::Announcements {
        let side = pane::width(rect.width() + 2.0 * m.space(space::LG), m);
        let at = Rect::from_min_max(Pos2::new(rest.right() - side, rest.top()), rest.max);
        pane::pane(ui, at, m, tr, state, out);
        rest.max.x = (at.left() - m.space(space::LG)).max(rest.left());
        if rest.width() <= 0.0 {
            return;
        }
    }
    match state.kind {
        Library::All if state.rows.len() == 0 || state.as_list => {
            rows(ui, rest, m, tr, state, &[], out)
        }
        Library::All => wall::wall(ui, rest, m, tr, state, out),
        Library::Songs | Library::Slides | Library::Looks => items(ui, rest, m, tr, state, out),
        Library::Media => media(ui, rest, m, tr, state, out),
        Library::Announcements => announcements_body(ui, rest, m, tr, state, out),
    }
}

/// One of the two view buttons, lit when it is the view shown.
fn view_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    as_list: bool,
    out: &mut Out,
) {
    let (icon, key) = if as_list {
        (Icon::Rows, "lib-view-list")
    } else {
        (Icon::SquaresFour, "lib-view-tiles")
    };
    let tip = tr.t(key);
    let salt = ("library-view", as_list);
    let mut child = place(ui, rect, salt);
    if IconButton::new(icon, &tip)
        .variant(Variant::Ghost)
        .on(state.as_list == as_list)
        .show(&mut child, m, salt)
        .intent
        .is_some()
        && state.as_list != as_list
    {
        out.intents.push(Intent::AsList(as_list));
    }
    out.controls.push((Control::View(as_list), rect));
}

/// What "Tudo" can be kept to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Only {
    /// The collection at this place among `playlists`.
    Collection(usize),
    Colour(Colour),
    /// Only fundos animados can be favourites.
    Favourites,
}

/// "Usados há pouco ▾" or "Por nome ▾", or what is shown alone, and its menu.
fn order_menu(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    narrow: bool,
    out: &mut Out,
) {
    let theme = ui.theme();
    let entries = [
        (false, tr.t("lib-order-recent")),
        (true, tr.t("lib-order-name")),
    ];
    // With a filter on, the button says it.
    let everything = state.kind == Library::All;
    let filter = match state.only.filter(|_| everything) {
        Some(Only::Collection(at)) => state.playlists.get(at).cloned(),
        Some(Only::Colour(colour)) => Some(tr.t(colour_key(colour))),
        Some(Only::Favourites) => Some(tr.t("fundo-only-favorites")),
        None => None,
    };
    let label = filter
        .as_ref()
        .unwrap_or(&entries[usize::from(state.by_name)].1);
    let mut child = place(ui, rect, "library-order");
    let clicked = if narrow {
        IconButton::new(Icon::CaretDown, label)
            .variant(Variant::Ghost)
            .show(&mut child, m, "library-order")
            .intent
            .is_some()
    } else {
        Button::new(label)
            .variant(Variant::Ghost)
            .icon(Icon::CaretDown)
            .width(Width::Fixed(ORDER_W))
            .show(&mut child, m, "library-order")
            .intent
            .is_some()
    };
    out.controls.push((Control::Order, rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("library-order-menu"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    let _ = patmos_kit::Menu::new(ORDER_W).show(popup, m, &theme, |body| {
        body.heading(&tr.t("lib-order-title"));
        for (by_name, name) in &entries {
            let shown = body
                .item(name)
                .check(Some(*by_name == state.by_name))
                .show();
            out.controls
                .push((Control::OrderEntry(*by_name), shown.rect));
            if shown.intent.is_some() {
                picked = Some(Intent::ByName(*by_name));
                body.close();
            }
        }
        // Only "Tudo" is narrowed here: the other tabs have their own ways.
        if !everything {
            return;
        }
        body.separator();
        body.heading(&tr.t("lib-only-title"));
        if !state.playlists.is_empty() {
            body.submenu(&tr.t("lib-only-collection"), None, |body| {
                for (at, name) in state.playlists.iter().enumerate() {
                    let on = state.only == Some(Only::Collection(at));
                    if body.item(name).check(Some(on)).show().intent.is_some() {
                        picked = Some(Intent::Only(Some(Only::Collection(at))));
                        body.close();
                    }
                }
            });
        }
        body.submenu(&tr.t("lib-only-colour"), None, |body| {
            for colour in Colour::SEARCH {
                let on = state.only == Some(Only::Colour(colour));
                let name = tr.t(colour_key(colour));
                if body.item(&name).check(Some(on)).show().intent.is_some() {
                    picked = Some(Intent::Only(Some(Only::Colour(colour))));
                    body.close();
                }
            }
            let on = state.only == Some(Only::Favourites);
            let name = tr.t("fundo-only-favorites");
            if body.item(&name).check(Some(on)).show().intent.is_some() {
                picked = Some(Intent::Only(Some(Only::Favourites)));
                body.close();
            }
        });
        if state.only.is_some() {
            let shown = body.item(&tr.t("lib-only-all")).show();
            out.controls.push((Control::ShowEverything, shown.rect));
            if shown.intent.is_some() {
                picked = Some(Intent::Only(None));
                body.close();
            }
        }
    });
    out.intents.extend(picked);
}

/// "Criar": everything that makes a new item, or brings one from the computer.
fn create_menu(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, out: &mut Out) {
    let theme = ui.theme();
    let label = tr.t("lib-create");
    let mut child = place(ui, rect, "library-create");
    let clicked = Button::new(&label)
        .variant(Variant::Outline)
        .icon(Icon::Plus)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut child, m, "library-create")
        .intent
        .is_some();
    out.controls.push((Control::Create, rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("library-create-menu"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = Vec::new();
    let _ = patmos_kit::Menu::new(CREATE_MENU_W).show(popup, m, &theme, |body| {
        for (index, (icon, key, hint, intents)) in creations().into_iter().enumerate() {
            let shown = body.detail_item(icon, &tr.t(key), &tr.t(hint));
            out.controls.push((Control::CreateEntry(index), shown.rect));
            if shown.intent.is_some() {
                picked = intents;
                body.close();
            }
        }
    });
    out.intents.extend(picked);
}

/// The entries of "Criar", in the order of the menu.
fn creations() -> [(Icon, &'static str, &'static str, Vec<Intent>); 7] {
    [
        (
            Icon::MusicNote,
            "lib-make-song",
            "lib-make-song-hint",
            vec![Intent::NewSong],
        ),
        (
            Icon::Waves,
            "lib-make-look",
            "lib-make-look-hint",
            vec![Intent::NewLook],
        ),
        (
            Icon::SquaresFour,
            "lib-make-slides",
            "lib-make-slides-hint",
            vec![Intent::NewDeckImages],
        ),
        (
            Icon::FolderOpen,
            "lib-make-slides-folder",
            "lib-make-slides-folder-hint",
            vec![Intent::NewDeckFolder],
        ),
        (
            Icon::Megaphone,
            "lib-make-announcement",
            "lib-make-announcement-hint",
            vec![Intent::Tab(Library::Announcements), Intent::NewAnnounce],
        ),
        (
            Icon::FolderPlus,
            "lib-make-files",
            "lib-make-files-hint",
            vec![Intent::ChooseFiles],
        ),
        (
            Icon::List,
            "lib-make-lyrics",
            "lib-make-lyrics-hint",
            vec![Intent::ImportFolder],
        ),
    ]
}

fn kind_labels(tr: &Tr) -> Vec<String> {
    KIND_WORDS.iter().map(|(_, _, key)| tr.t(key)).collect()
}

/// Tudo · Letras · Imagens · Vídeos · Slides · Anúncios, in one line under the search. While
/// something is typed a kind with nothing found is dim.
fn kinds(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let labels = kind_labels(tr);
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    // Mídia opened on both images and videos lights neither.
    let selected = KIND_WORDS
        .iter()
        .position(|(kind, filter, _)| {
            *kind == state.kind
                && (!matches!(kind, Library::All | Library::Media) || *filter == state.filter)
        })
        .unwrap_or(usize::MAX);
    let empty: Vec<bool> = state
        .found
        .map(|found| found.iter().map(|count| *count == 0).collect())
        .unwrap_or_default();
    let mut child = place(ui, rect, "library-kinds");
    let (response, places) = patmos_kit::kinds(
        &mut child,
        m,
        "library-kinds",
        patmos_kit::Kinds {
            labels: &labels,
            selected,
            empty: &empty,
            width: rect.width() / m.scale,
        },
    );
    out.controls.extend(
        places
            .into_iter()
            .enumerate()
            .map(|(index, at)| (Control::Tab(index), at)),
    );
    if let Some(patmos_kit::KindsIntent::Choose(index)) = response.intent
        && index != selected
        && let Some((kind, filter, _)) = KIND_WORDS.get(index)
    {
        if *kind != state.kind {
            out.intents.push(Intent::Tab(*kind));
        }
        if matches!(kind, Library::All | Library::Media) {
            out.intents.push(Intent::Filter(*filter));
        }
    }
}

/// A clickable rectangle: pointer, Tab, Space and Enter, with its accessibility label.
fn clickable(ui: &egui::Ui, rect: Rect, id: egui::Id, label: &str) -> egui::Response {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    response
}

/// The focus ring, painted inside `rect` so the control's rectangle stays put.
fn focus_ring(ui: &egui::Ui, rect: Rect, m: Metrics, radius: u8, response: &egui::Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(radius),
            Stroke::new(m.px(size::FOCUS_RING), ui.theme().border.focus),
            egui::StrokeKind::Inside,
        );
    }
}

/// The search field. It reports every edit.
fn search(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let hint = tr.t("library-search");
    let mut text = state.search.to_owned();
    // ↑ and ↓ choose a row while the field keeps the keyboard. Taken before the field is drawn:
    // it would move its cursor with them.
    let known = egui::Id::unique("library-search-field");
    let had = ui
        .ctx()
        .data(|data| data.get_temp::<egui::Id>(known))
        .is_some_and(|id| ui.memory(|memory| memory.has_focus(id)));
    if had && !ui.ctx().any_popup_open() {
        for (key, down) in [(egui::Key::ArrowUp, false), (egui::Key::ArrowDown, true)] {
            let times =
                ui.input_mut(|input| input.count_and_consume_key(egui::Modifiers::NONE, key));
            out.intents
                .extend(std::iter::repeat_n(Intent::Step { down }, times));
        }
    }
    let mut child = place(ui, rect, "library-search");
    let (response, edit) = patmos_kit::edit_raw(
        &mut child,
        m,
        rect,
        TextInput {
            text: &mut text,
            hint: &hint,
            enabled: true,
            on: false,
            width: rect.width() / m.scale,
            password: false,
            number: false,
            focus: state.focus_search,
            select_all: state.select_search,
            invalid: false,
        },
    );
    ui.ctx().data_mut(|data| data.insert_temp(known, edit.id));
    out.searching = edit.has_focus();
    out.controls.push((Control::Search, rect));
    if response.intent == Some(patmos_kit::TextIntent::Changed) {
        out.intents.push(Intent::Search(text));
    }
}

/// Músicas and Slides: the list on the left, the song on the right.
/// The wall of one kind, or its list. With nothing to show, the list says so.
fn items(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if state.as_list || state.rows.len() == 0 {
        rows(ui, rect, m, tr, state, &[], out);
    } else if rect.height() > 0.0 {
        wall::wall(ui, rect, m, tr, state, out);
    }
}

/// Anúncios: the list on the left, the editor on the right. No search.
fn announcements_body(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let list_w = (rect.width() * LIST_SHARE).min(m.px(LIST_MAX_W));
    let left = Rect::from_min_size(rect.min, Vec2::new(list_w, rect.height()));
    let news = [(Control::NewAnnounce, "an-new-row", Intent::NewAnnounce)];
    rows(ui, left, m, tr, state, &news, out);
    let right = Rect::from_min_max(
        Pos2::new(left.right() + m.space(space::XL), rect.top()),
        rect.max,
    );
    if right.width() <= 0.0 {
        return;
    }
    let empty = AnnounceEdit {
        chosen: false,
        name: "",
        text: "",
        pos: patmos_core::announce::AnnouncePos::Top,
        motion: patmos_core::announce::AnnounceMotion::Still,
        secs: Some(30),
        on_air: false,
        focus_text: false,
        output_aspect: 16.0 / 9.0,
    };
    let edit = state.announce.as_ref().unwrap_or(&empty);
    let shown = announcements::editor(ui, right, m, tr, edit);
    out.announce.extend(shown.intents);
    for (control, rect) in shown.controls {
        out.controls.push((map_announce_control(control), rect));
    }
}

fn map_announce_control(control: announcements::Control) -> Control {
    match control {
        announcements::Control::Preview => Control::Preview,
        announcements::Control::Name => Control::Name,
        announcements::Control::Text => Control::Text,
        announcements::Control::Pos(index) => Control::Pos(index),
        announcements::Control::Motion(index) => Control::Motion(index),
        announcements::Control::Secs(index) => Control::Secs(index),
        announcements::Control::Forever => Control::Forever,
        announcements::Control::DeleteYes => Control::DeleteYes,
        announcements::Control::DeleteNo => Control::DeleteNo,
    }
}

/// Width of the button of an empty list, at scale 1.
const EMPTY_W: f32 = 280.0;

/// The one thing to do in an empty list.
/// The sign of the first offer of an empty page: a song, or files from the computer.
fn offer_icon(kind: Library) -> Icon {
    match kind {
        Library::All | Library::Songs => Icon::MusicNote,
        _ => Icon::Plus,
    }
}

fn empty_button(ui: &mut egui::Ui, rect: Rect, m: Metrics, icon: Icon, label: &str) -> bool {
    let room = rect.width() - patmos_kit::icon_size(m) - m.space(space::MD) * 3.0;
    let label = patmos_kit::ellipsize(ui, label, m.font(TextRole::Body), room);
    let salt = ("library-empty-action", icon as u8);
    let mut child = place(ui, rect, salt);
    Button::new(&label)
        .icon(icon)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut child, m, salt)
        .intent
        .is_some()
}

/// The rows in a scroll area of their own, the two dashed "new" rows at the end. Rows sit in
/// columns when the list is wide.
fn rows(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    news: &[(Control, &str, Intent)],
    out: &mut Out,
) {
    if rect.height() <= 0.0 {
        return;
    }
    let mut child = place(ui, rect, "library-list");
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let mut shown: Vec<(Control, Rect)> = Vec::new();
    let mut intents: Vec<Intent> = Vec::new();
    let mut across = 1;
    patmos_kit::scroll_y(
        &mut child,
        ("library-list-scroll", state.kind as u8),
        |ui| {
            let gap = m.space(space::SM);
            let width = ui.available_width();
            // The list of "Tudo" is one column: it mixes every kind.
            let columns = if state.kind == Library::All {
                1
            } else {
                list_columns(width, m)
            };
            let column_w = (width - gap * (columns as f32 - 1.0)) / columns as f32;
            let row_h = m.px(LIST_ROW_H);
            across = columns;
            let total = state.rows.len();
            let offers =
                usize::from(state.action.is_some()) + usize::from(state.fundo_action.is_some());
            let blank = usize::from(total == 0) * (1 + offers);
            let count = total + news.len() + blank;
            let lines = count.div_ceil(columns);
            let full = lines as f32 * (row_h + gap);
            let (content, _) = ui.allocate_exact_size(Vec2::new(width, full), Sense::hover());
            let cell = |slot: usize| {
                Rect::from_min_size(
                    Pos2::new(
                        content.left() + (slot % columns) as f32 * (column_w + gap),
                        content.top() + (slot / columns) as f32 * (row_h + gap),
                    ),
                    Vec2::new(column_w, row_h),
                )
            };
            let mut slot = total;
            if total == 0 {
                patmos_kit::paint_text(
                    ui,
                    cell(0).shrink2(Vec2::new(m.space(space::SM), 0.0)),
                    state.empty,
                    m.font(TextRole::Body),
                    ui.theme().text.muted,
                    Align2::LEFT_CENTER,
                );
                slot = 1;
                if let Some(action) = state.action {
                    let at = Rect::from_min_size(
                        cell(1).min,
                        Vec2::new(column_w.min(m.px(EMPTY_W)), row_h),
                    );
                    if empty_button(ui, at, m, offer_icon(state.kind), action) {
                        intents.push(Intent::EmptyAction);
                    }
                    shown.push((Control::EmptyAction, at));
                    slot = 2;
                }
                if let Some(action) = state.fundo_action {
                    let at = Rect::from_min_size(
                        cell(slot).min,
                        Vec2::new(column_w.min(m.px(EMPTY_W)), row_h),
                    );
                    if empty_button(ui, at, m, Icon::Waves, action) {
                        intents.push(Intent::EmptyFundo);
                    }
                    shown.push((Control::EmptyFundo, at));
                    slot += 1;
                }
            }
            if let Some(index) = state.reveal.filter(|index| *index < total) {
                ui.scroll_to_rect(cell(index), None);
            }
            let list = arrows_id(state.kind);
            step(ui, list, state, columns, "library-row", cell, &mut intents);
            let seen = visible(ui.clip_rect(), content.top(), row_h + gap, columns, total);
            for index in with_keyboard(ui, list, seen, total) {
                let rect = cell(index);
                state.rows.row(index, &mut |row| {
                    paint_row(
                        ui,
                        rect,
                        m,
                        tr,
                        state,
                        if state.kind == Library::All {
                            row.kind
                        } else {
                            state.kind
                        },
                        (index, columns),
                        row,
                        &mut intents,
                        &mut shown,
                    );
                });
                shown.push((Control::Row(index), rect));
            }
            for (control, key, intent) in news {
                let rect = cell(slot);
                slot += 1;
                if dashed_button(
                    ui,
                    rect,
                    m,
                    &tr.t(key),
                    ui.scope_id().with(("library-new", *control)),
                ) {
                    intents.push(intent.clone());
                }
                shown.push((*control, rect));
            }
        },
    );
    out.across = across;
    out.controls.extend(shown);
    out.intents.extend(intents);
}

fn kind_icon(kind: Library) -> Icon {
    match kind {
        Library::All | Library::Songs => Icon::MusicNote,
        Library::Slides => Icon::Copy,
        Library::Media => Icon::Image,
        Library::Announcements => Icon::Info,
        Library::Looks => Icon::Waves,
    }
}

/// The rows that touch `clip`, for a list whose lines are `line` tall and start at `top`.
fn visible(
    clip: Rect,
    top: f32,
    line: f32,
    columns: usize,
    total: usize,
) -> std::ops::Range<usize> {
    if line <= 0.0 || !clip.is_positive() {
        return 0..0;
    }
    let first = ((clip.top() - top) / line).floor().max(0.0) as usize * columns;
    let last = ((clip.bottom() - top) / line).ceil().max(0.0) as usize * columns;
    first.min(total)..last.min(total)
}

/// How many columns of rows fit in `width`, at least one and at most three.
fn list_columns(width: f32, m: Metrics) -> usize {
    let gap = m.space(space::XS);
    (((width + gap) / (m.px(LIST_MAX_W) * 0.75 + gap)).floor() as usize).clamp(1, 3)
}

/// A dashed outline with an accent label: a "new" row or chip. Returns whether it was clicked.
fn dashed_button(ui: &mut egui::Ui, rect: Rect, m: Metrics, label: &str, id: egui::Id) -> bool {
    let response = clickable(ui, rect, id, label);
    let theme = ui.theme();
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(m.radius(patmos_kit::radius::MD)),
            theme.surface.hover,
        );
    }
    let edge = rect.shrink(0.5);
    let points = [
        edge.left_top(),
        edge.right_top(),
        edge.right_bottom(),
        edge.left_bottom(),
        edge.left_top(),
    ];
    ui.painter().extend(Shape::dashed_line(
        &points,
        Stroke::new(1.0, theme.border.control),
        m.px(DASH),
        m.px(DASH_GAP),
    ));
    let font = m.strong(TextRole::Small);
    let text = patmos_kit::ellipsize(
        ui,
        label,
        font.clone(),
        rect.width() - 2.0 * m.space(space::SM),
    );
    patmos_kit::paint_text(
        ui,
        rect,
        &text,
        font,
        theme.accent.light,
        Align2::CENTER_CENTER,
    );
    focus_ring(ui, rect, m, m.radius(radius::MD), &response);
    response.clicked()
}

/// Fill and ink of a small tag pill.
struct PillPaint {
    fill: egui::Color32,
    ink: egui::Color32,
}

/// A small pill. `right` is its right edge; returns its left. Nothing when `room` is empty.
fn pill(
    ui: &egui::Ui,
    m: Metrics,
    text: &str,
    right: f32,
    middle: f32,
    room: f32,
    paint: PillPaint,
) -> f32 {
    let font = m.font(TextRole::Small);
    let pad = m.space(space::SM);
    let wide = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), paint.ink)
        .size()
        .x
        + 2.0 * pad;
    let wide = wide.min(room).max(0.0);
    if wide < 1.0 {
        return right;
    }
    let h = m.px(TAG_H);
    let rect = Rect::from_min_size(
        Pos2::new(right - wide, middle - h * 0.5),
        Vec2::new(wide, h),
    );
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same(m.radius(radius::FULL)),
        paint.fill,
    );
    let shown = patmos_kit::ellipsize(ui, text, font.clone(), (wide - 2.0 * pad).max(0.0));
    patmos_kit::paint_text(ui, rect, &shown, font, paint.ink, Align2::CENTER_CENTER);
    rect.left()
}

/// Width of a body-text pill, measured on the strong face so choosing it does not resize it.
fn pill_width(ui: &egui::Ui, m: Metrics, text: &str) -> f32 {
    let font = m.strong(TextRole::Body);
    let wide = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
        .size()
        .x
        + 2.0 * m.space(space::LG);
    wide.min(m.px(CHIP_MAX_W)).max(0.0)
}

/// A collection pill. The chosen one has the soft accent fill and a hairline outline.
fn choice_pill(
    ui: &mut egui::Ui,
    m: Metrics,
    rect: Rect,
    label: &str,
    on: bool,
    id: egui::Id,
) -> egui::Response {
    let response = clickable(ui, rect, id, label);
    let theme = ui.theme();
    let corner = egui::CornerRadius::same(m.radius(radius::FULL));
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered() && !on);
    let fill = if on {
        theme.accent.bg
    } else {
        theme
            .surface
            .control
            .lerp_to_gamma(theme.surface.hover, hover)
    };
    ui.painter().rect_filled(rect, corner, fill);
    if on {
        ui.painter().rect_stroke(
            rect,
            corner,
            Stroke::new(m.px(HAIRLINE), theme.accent.base),
            egui::StrokeKind::Inside,
        );
    }
    focus_ring(ui, rect, m, m.radius(radius::FULL), &response);
    let font = if on {
        m.strong(TextRole::Body)
    } else {
        m.font(TextRole::Body)
    };
    let text = patmos_kit::ellipsize(
        ui,
        label,
        font.clone(),
        (rect.width() - 2.0 * m.space(space::MD)).max(0.0),
    );
    patmos_kit::paint_text(
        ui,
        rect,
        &text,
        font,
        theme.text.primary,
        Align2::CENTER_CENTER,
    );
    response
}

/// One row of Músicas or Slides: title, artist, tags; its right-click menu.
#[allow(clippy::too_many_arguments)]
fn paint_row(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    kind: Library,
    (index, columns): (usize, usize),
    row: &Row<'_>,
    intents: &mut Vec<Intent>,
    shown: &mut Vec<(Control, Rect)>,
) {
    let response = clickable(
        ui,
        rect,
        ui.scope_id().with(("library-row", index)),
        row.title,
    );
    arrows::row(arrows_id(state.kind), index, columns, &response);
    let theme = ui.theme();
    let corner = egui::CornerRadius::same(m.radius(radius::MD));
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered() && !row.on);
    let fill = if row.on {
        theme.accent.bg
    } else {
        egui::Color32::TRANSPARENT.lerp_to_gamma(theme.surface.hover, hover)
    };
    if fill != egui::Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, corner, fill);
    }
    // In "Tudo" the fill alone says which is chosen.
    if row.on && state.kind != Library::All {
        ui.painter().rect_stroke(
            rect,
            corner,
            Stroke::new(m.px(HAIRLINE), theme.accent.base),
            egui::StrokeKind::Inside,
        );
    }
    focus_ring(ui, rect, m, m.radius(radius::MD), &response);
    let pad = m.space(space::MD);
    let mut left = rect.left() + pad;
    if state.kind == Library::All || state.kind == Library::Songs {
        // One width for every kind, so the names line up: the file, or the sign of its kind.
        // A song is what is behind its words, or black.
        let w = m.px(LIST_PICTURE_W);
        let h = rect.height() - 2.0 * m.space(space::XS);
        let at = Rect::from_min_size(Pos2::new(left, rect.center().y - h * 0.5), Vec2::new(w, h));
        ui.painter().rect_filled(at, corner, egui::Color32::BLACK);
        if let Some(swatch) = row.swatch {
            let (w, h) = patmos_core::thumbnail_size(h, row.pixels, w);
            paint_swatch(
                ui,
                Rect::from_center_size(at.center(), Vec2::new(w, h)),
                swatch,
                m,
            );
        } else if kind == Library::Songs {
            wall::paint_behind(ui, at, row);
        } else {
            let icon = Rect::from_center_size(at.center(), Vec2::splat(m.px(size::ICON)));
            paint_icon(ui, icon, wall::sign(row), m, theme.text.soft);
        }
        left = at.right() + pad;
    } else if let Some(swatch) = row.swatch {
        let h = rect.height() - 2.0 * m.space(space::SM);
        let (w, h) = patmos_core::thumbnail_size(h, row.pixels, h * 2.0);
        let thumb =
            Rect::from_min_size(Pos2::new(left, rect.center().y - h * 0.5), Vec2::new(w, h));
        paint_swatch(ui, thumb, swatch, m);
        left = thumb.right() + pad;
    }
    let mut right = rect.right() - pad;
    if kind == Library::Announcements {
        let label = tr.t("an-on-air-pill");
        let font = m.font(TextRole::Small);
        let pill_pad = m.space(space::SM);
        let wide = ui
            .painter()
            .layout_no_wrap(label.clone(), font, egui::Color32::WHITE)
            .size()
            .x
            + 2.0 * pill_pad;
        let reserved = wide.min((right - left).max(0.0));
        if row.live && reserved >= 1.0 {
            let theme = ui.theme();
            let left_edge = pill(
                ui,
                m,
                &label,
                right,
                rect.center().y,
                reserved,
                PillPaint {
                    fill: theme.emphasis,
                    ink: theme.tones.emphasis.text,
                },
            );
            let h = m.px(TAG_H);
            shown.push((
                Control::Live(index),
                Rect::from_min_size(
                    Pos2::new(left_edge, rect.center().y - h * 0.5),
                    Vec2::new((right - left_edge).max(0.0), h),
                ),
            ));
        }
        right = (right - reserved - m.space(space::XS)).max(left);
    }
    for tag in row.tags.iter().rev() {
        right = pill(
            ui,
            m,
            tag,
            right,
            rect.center().y,
            (right - left) * 0.5,
            PillPaint {
                fill: theme.surface.card,
                ink: theme.text.soft,
            },
        ) - m.space(space::XS);
    }
    let words = Rect::from_min_max(
        Pos2::new(left, rect.top()),
        Pos2::new(right.max(left), rect.bottom()),
    );
    let strong = m.strong(TextRole::Body);
    let title = patmos_kit::ellipsize(ui, row.title, strong.clone(), words.width());
    let pad_y = m.space(space::SM);
    let title_box = Rect::from_min_size(
        Pos2::new(words.left(), rect.top() + pad_y),
        Vec2::new(words.width(), m.px(TextRole::Body.size())),
    );
    patmos_kit::paint_text(
        ui,
        // The box is as tall as the capitals: "g" and "j" hang under it.
        title_box.expand2(Vec2::new(0.0, m.space(space::XS))),
        &title,
        strong,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let sub = Rect::from_min_size(
        Pos2::new(words.left(), title_box.bottom() + m.space(space::XS)),
        Vec2::new(words.width(), m.px(TextRole::Small.size())),
    );
    if kind == Library::Songs && row.found.is_none() {
        // Where it already is, or who wrote it and how it starts.
        let small = m.font(TextRole::Small);
        let (line, ink) = if row.in_run {
            (tr.t("lib-in-run"), theme.accent.base)
        } else {
            let words = if row.slide == row.title {
                String::new()
            } else {
                row.slide.replace('\n', " / ")
            };
            let line = [row.detail, words.as_str()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            (line, theme.text.soft)
        };
        let line = patmos_kit::ellipsize(ui, &line, small.clone(), words.width());
        patmos_kit::paint_text(ui, sub, &line, small, ink, Align2::LEFT_CENTER);
        if row.in_run {
            shown.push((Control::InRun(index), sub));
        }
    } else if let Some(found) = row.found {
        let mut job = egui::text::LayoutJob::default();
        let mut at = 0;
        let quiet = egui::TextFormat::simple(m.font(TextRole::Small), theme.text.soft);
        let loud = egui::TextFormat::simple(m.strong(TextRole::Small), theme.text.primary);
        for mark in &found.marks {
            job.append(&found.text[at..mark.start], 0.0, quiet.clone());
            job.append(&found.text[mark.clone()], 0.0, loud.clone());
            at = mark.end;
        }
        job.append(&found.text[at..], 0.0, quiet);
        job.wrap = egui::text::TextWrapping::truncate_at_width(words.width());
        let galley = ui.painter().layout_job(job);
        let at = Align2::LEFT_CENTER
            .anchor_size(sub.left_center(), galley.size())
            .min;
        ui.painter().galley(at, galley, theme.text.soft);
    } else if !row.detail.is_empty() {
        let small = m.font(TextRole::Small);
        let detail = patmos_kit::ellipsize(ui, row.detail, small.clone(), words.width());
        patmos_kit::paint_text(
            ui,
            sub,
            &detail,
            small,
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    }
    if state.kind == Library::All {
        // A row of "Tudo" says its kind.
        let mut asked = Vec::new();
        press(&response, kind, (row.key, row.on), &mut asked);
        menu(&response, m, tr, state, kind, row, &mut asked);
        intents.extend(asked.into_iter().map(|intent| wall::of(kind, intent)));
    } else {
        press(&response, state.kind, (row.key, row.on), intents);
        menu(&response, m, tr, state, kind, row, intents);
    }
}

/// Mídia: the collection chips and the grid of tiles.
fn media(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let chips = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(PILL_H)));
    collections(ui, chips, m, tr, state, out);
    let grid = Rect::from_min_max(
        Pos2::new(
            rect.left(),
            (chips.bottom() + m.space(space::MD)).min(rect.bottom()),
        ),
        rect.max,
    );
    items(ui, grid, m, tr, state, out);
}

/// A collection's "⋯" and right click: "Renomear" and "Excluir".
fn collection_menu(
    ui: &mut egui::Ui,
    m: Metrics,
    tr: &Tr,
    index: usize,
    pill: &egui::Response,
    dots: Rect,
    out: &mut Out,
) {
    let theme = ui.theme();
    let tip = tr.t("preview-more");
    let salt = ("library-collection-dots", index);
    let mut at = place(ui, dots, salt);
    let clicked = IconButton::new(Icon::Dots, &tip)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut at, m, salt)
        .intent
        .is_some();
    out.controls.push((Control::CollectionMenu(index), dots));
    let popup = egui::Popup::new(
        ui.scope_id().with(("library-collection-menu", index)),
        ui.ctx().clone(),
        dots,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_START)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    for popup in [popup, egui::Popup::context_menu(pill)] {
        let _ = patmos_kit::Menu::new(SONGS_MENU_W).show(popup, m, &theme, |body| {
            if body.item(&tr.t("run-rename")).show().intent.is_some() {
                picked = Some(Intent::RenameCollection(index));
                body.close();
            }
            if body
                .item(&tr.t("media-delete"))
                .danger(true)
                .show()
                .intent
                .is_some()
            {
                picked = Some(Intent::DeleteCollection(index));
                body.close();
            }
        });
    }
    out.intents.extend(picked);
}

/// "Toda a mídia · n", a chip per collection and the dashed "+ Nova coleção" (or its name
/// field), on one line. A chip that would pass the right edge is left out.
fn collections(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let gap = m.space(space::SM);
    let side = m.px(size::CONTROL_SM);
    let mut x = rect.left();
    let mut chip = |ui: &mut egui::Ui,
                    x: &mut f32,
                    label: &str,
                    on: bool,
                    control: Control,
                    dots: bool|
     -> Option<(egui::Response, Rect)> {
        let w = pill_width(ui, m, label);
        let at = Rect::from_min_size(Pos2::new(*x, rect.top()), Vec2::new(w, rect.height()));
        let end = at.right() + if dots { m.space(space::XS) + side } else { 0.0 };
        *x = end + gap;
        if end > rect.right() + 0.5 {
            return None;
        }
        let pressed = choice_pill(
            ui,
            m,
            at,
            label,
            on,
            ui.scope_id().with(("library-chip", control)),
        );
        out.controls.push((control, at));
        let dots = Rect::from_center_size(
            Pos2::new(end - side / 2.0, rect.center().y),
            Vec2::splat(side),
        );
        Some((pressed, dots))
    };
    let all = format!("{} · {}", tr.t("lib-all-media"), state.total);
    let on = state.collection.is_none();
    if chip(ui, &mut x, &all, on, Control::AllMedia, false)
        .is_some_and(|(pressed, _)| pressed.clicked())
    {
        out.intents.push(Intent::Collection(None));
    }
    let mut menus = Vec::new();
    for (index, name) in state.playlists.iter().enumerate() {
        let count = state.counts.get(index).copied().unwrap_or(0);
        let label = format!("{name} · {count}");
        let on = state.collection == Some(index);
        // The first is "Fundos", which is neither renamed nor deleted.
        let own = index > 0;
        if let Some((pressed, dots)) = chip(ui, &mut x, &label, on, Control::Chip(index), own) {
            if pressed.clicked() {
                out.intents.push(Intent::Collection(Some(index)));
            }
            if own {
                menus.push((index, pressed, dots));
            }
        }
    }
    for (index, pressed, dots) in menus {
        collection_menu(ui, m, tr, index, &pressed, dots, out);
    }
    match state.naming {
        Some(name) => {
            let at = Rect::from_min_size(
                Pos2::new(x, rect.top()),
                Vec2::new(m.px(NAME_W).min((rect.right() - x).max(0.0)), rect.height()),
            );
            let mut text = name.to_owned();
            let hint = tr.t("lib-collection-name");
            let mut child = place(ui, at, "library-collection-name");
            let response = patmos_kit::edit_in(
                &mut child,
                m,
                at,
                TextInput {
                    text: &mut text,
                    hint: &hint,
                    enabled: true,
                    on: true,
                    width: at.width() / m.scale,
                    password: false,
                    number: false,
                    focus: name.is_empty(),
                    select_all: false,
                    invalid: false,
                },
            );
            out.controls.push((Control::CollectionName, at));
            match response.intent {
                Some(patmos_kit::TextIntent::Changed) => {
                    out.intents.push(Intent::PlaylistName(text))
                }
                Some(patmos_kit::TextIntent::Committed) => {
                    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                    out.intents.push(if enter && !text.trim().is_empty() {
                        Intent::NewPlaylist
                    } else {
                        Intent::CancelCollection
                    });
                }
                _ => {}
            }
        }
        None => {
            let label = tr.t("lib-new-collection");
            let w = pill_width(ui, m, &label);
            let at = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(w, rect.height()));
            if at.right() <= rect.right() + 0.5 {
                if dashed_button(
                    ui,
                    at,
                    m,
                    &label,
                    ui.scope_id().with("library-new-collection"),
                ) {
                    out.intents.push(Intent::StartCollection);
                }
                out.controls.push((Control::NewCollection, at));
            }
        }
    }
}

fn arrows_id(kind: Library) -> egui::Id {
    egui::Id::unique(("library-arrows", kind as u8))
}

/// The rows to draw: those in sight, and the one with the keyboard, which would lose it otherwise.
fn with_keyboard(
    ui: &egui::Ui,
    list: egui::Id,
    seen: std::ops::Range<usize>,
    total: usize,
) -> impl Iterator<Item = usize> + use<> {
    let away = arrows::at(ui.ctx(), list, total).filter(|index| !seen.contains(index));
    seen.chain(away)
}

/// ↑ and ↓ in a list (← and → too in one that they entered): the keyboard goes to the row and
/// chooses it, or with Shift all up to it.
fn step(
    ui: &egui::Ui,
    list: egui::Id,
    state: &State<'_>,
    columns: usize,
    salt: &str,
    cell: impl Fn(usize) -> Rect,
    intents: &mut Vec<Intent>,
) {
    let scope = ui.scope_id();
    let moved = arrows::moved(ui, list, state.rows.len(), columns, |index| {
        scope.with((salt, index))
    });
    if let Some(moved) = moved {
        arrows::reveal(ui, cell(moved.to));
        choose_moved(state, moved, intents);
    }
}

fn choose_moved(state: &State<'_>, moved: arrows::Moved, intents: &mut Vec<Intent>) {
    let mut asked = Vec::new();
    state.rows.row(moved.to, &mut |row| {
        asked.push(if moved.extend && state.kind != Library::Announcements {
            Intent::Choose(patmos_core::Gesture::Range(row.key))
        } else {
            Intent::Click(row.key)
        });
    });
    // In "Tudo" a key is one of its kind's.
    let mut kind = None;
    if state.kind == Library::All {
        state.rows.row(moved.to, &mut |row| kind = Some(row.kind));
    }
    intents.extend(asked.into_iter().map(|intent| match kind {
        Some(kind) => Intent::Of(kind, Box::new(intent)),
        None => intent,
    }));
}

/// What a press on a row or tile asks for: a click chooses it alone, Ctrl/Cmd adds or takes it
/// out, Shift chooses through it, a double click adds.
fn press(
    response: &egui::Response,
    kind: Library,
    (key, on): (i64, bool),
    intents: &mut Vec<Intent>,
) {
    use patmos_core::Gesture;
    let mods = response.ctx.input(|input| input.modifiers);
    // One announcement is edited at a time, so there is nothing to choose together.
    let several = kind != Library::Announcements;
    if arrows::enter_pressed(response) {
        // The row may have the keyboard by Tab, and then it is not chosen yet.
        if !on {
            intents.push(Intent::Click(key));
        }
        intents.push(Intent::Add);
    } else if response.secondary_clicked() {
        if several {
            intents.push(Intent::Choose(Gesture::Right(key)));
        }
    } else if response.clicked() && several && mods.command {
        intents.push(Intent::Choose(Gesture::Toggle(key)));
    } else if response.clicked() && several && mods.shift {
        intents.push(Intent::Choose(Gesture::Range(key)));
    } else if response.double_clicked() {
        intents.push(Intent::Add);
    } else if response.clicked() {
        intents.push(Intent::Click(key));
    }
}

/// The right-click menu of a row or tile.
fn menu(
    response: &egui::Response,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    kind: Library,
    row: &Row<'_>,
    intents: &mut Vec<Intent>,
) {
    let key = row.key;
    let mut entries: Vec<(String, Intent)> = match kind {
        Library::All => Vec::new(),
        // The strip's own words. `lists` holds one answer here: is it a favourite.
        Library::Looks => {
            let favorite = tr.t(if row.lists.first().copied().unwrap_or(false) {
                "fundo-menu-unfavorite"
            } else {
                "fundo-menu-favorite"
            });
            let mut entries = vec![(favorite, Intent::FavoriteLook(key))];
            // A ready look keeps its own name.
            if row.lists.get(2).copied().unwrap_or(false) {
                entries.insert(0, (tr.t("run-rename"), Intent::Rename(key)));
            }
            // The one on the wall, or the one it comes back to, cannot be deleted.
            if row.lists.get(1).copied().unwrap_or(false) {
                entries.push((tr.t("fundo-menu-delete"), Intent::Delete(key)));
            }
            entries.insert(0, (tr.t("deck-edit"), Intent::EditLook(key)));
            entries
        }
        Library::Songs => vec![
            (tr.t("edit-song"), Intent::Edit(key)),
            (tr.t("export-song"), Intent::Export(key)),
            (tr.t("lib-song-background"), Intent::SongBackground(key)),
            (tr.t("delete-song"), Intent::Delete(key)),
        ],
        Library::Media => {
            let mut entries = vec![
                (tr.t("run-rename"), Intent::Rename(key)),
                (tr.t("run-announce-publish"), Intent::PublishMedia(key)),
                (tr.t("viewer-image-remove"), Intent::UnpublishMedia),
                (
                    tr.t("encaixe-fill"),
                    Intent::SetEncaixe(key, patmos_core::Encaixe::Fill),
                ),
                (
                    tr.t("encaixe-fit"),
                    Intent::SetEncaixe(key, patmos_core::Encaixe::Fit),
                ),
                (
                    tr.t("encaixe-stretch"),
                    Intent::SetEncaixe(key, patmos_core::Encaixe::Stretch),
                ),
                (
                    tr.t("encaixe-original"),
                    Intent::SetEncaixe(key, patmos_core::Encaixe::Original),
                ),
                (tr.t("lib-use-background"), Intent::UseAsBackground(key)),
                (tr.t("lib-export-file"), Intent::ExportFile(key)),
            ];
            for (playlist, name) in state.playlists.iter().enumerate() {
                let inside = row.lists.get(playlist).copied().unwrap_or(false);
                let label = tr.t_args(
                    if inside {
                        "lib-collection-out"
                    } else {
                        "lib-collection-in"
                    },
                    &[("name", name.clone())],
                );
                entries.push((
                    label,
                    Intent::TogglePlaylist {
                        media: key,
                        playlist,
                    },
                ));
            }
            entries.push((tr.t("media-delete"), Intent::Delete(key)));
            entries
        }
        Library::Slides => vec![
            (tr.t("deck-edit"), Intent::Edit(key)),
            (tr.t("deck-rename"), Intent::Rename(key)),
            (tr.t("deck-duplicate"), Intent::Duplicate(key)),
            (tr.t("deck-delete"), Intent::Delete(key)),
        ],
        Library::Announcements => Vec::new(),
    };
    if kind == Library::Songs && state.worn.contains(&key) {
        entries.insert(
            entries.len() - 1,
            (
                tr.t("lib-song-no-background"),
                Intent::NoSongBackground(key),
            ),
        );
    }
    if row.file {
        entries.push((tr.t("show-in-folder"), Intent::ShowFile(key)));
    }
    if entries.is_empty() {
        return;
    }
    let mut picked = Vec::new();
    patmos_kit::Menu::new(MENU_W).show(
        egui::Popup::context_menu(response),
        m,
        &response.theme(),
        |body| {
            for (label, intent) in entries {
                let danger = matches!(intent, Intent::Delete(_));
                if body.item(&label).danger(danger).show().intent.is_some() {
                    picked.push(intent);
                    body.close();
                }
            }
        },
    );
    intents.extend(picked);
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Vec2};

    use super::*;

    const SCREEN: Vec2 = Vec2::new(1920.0, 1080.0);

    fn area() -> Rect {
        Rect::from_min_size(Pos2::new(320.0, 36.0), Vec2::new(1216.0, 1010.0))
    }

    /// One frame on `ctx`, so a menu opened on a previous frame stays open.
    fn frame(ctx: &egui::Context, lang: &str, state: &State<'_>, events: Vec<egui::Event>) -> Out {
        frame_at(ctx, lang, state, events, SCREEN, area())
    }

    fn frame_at(
        ctx: &egui::Context,
        lang: &str,
        state: &State<'_>,
        events: Vec<egui::Event>,
        screen: Vec2,
        page: Rect,
    ) -> Out {
        let tr = Tr::new(lang);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                events,
                ..Default::default()
            },
            |ui| {
                arrows::take(ui.ctx());
                let metrics = super::super::window_metrics(screen, super::super::SizeChoice::Auto);
                let parts = super::super::page::parts(page, metrics, true);
                out = Some(show(ui, parts, metrics, &tr, state));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    /// Two frames in `lang`; the second gets `events`.
    fn run_in(lang: &str, state: &State<'_>, events: Vec<egui::Event>) -> Out {
        let ctx = egui::Context::default();
        let _ = frame(&ctx, lang, state, Vec::new());
        frame(&ctx, lang, state, events)
    }

    /// The page, its shapes and the selected fill, for a paint check.
    fn painted(state: &State<'_>) -> (Out, Vec<egui::epaint::ClippedShape>, egui::Color32) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let mut out = None;
        let mut accent_bg = egui::Color32::TRANSPARENT;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                accent_bg = ui.theme().accent.bg;
                let metrics = super::super::window_metrics(SCREEN, super::super::SizeChoice::Auto);
                let parts = super::super::page::parts(area(), metrics, true);
                out = Some(show(ui, parts, metrics, &tr, state));
            },
        );
        let shapes = output.shapes.clone();
        output.textures_delta.clear();
        (out.expect("a frame"), shapes, accent_bg)
    }

    fn fill_at(shapes: &[egui::epaint::ClippedShape], target: Rect, fill: egui::Color32) -> bool {
        fn walk(shape: &egui::Shape, target: Rect, fill: egui::Color32, found: &mut bool) {
            match shape {
                egui::Shape::Rect(rect) => {
                    let same = (rect.rect.left() - target.left()).abs() < 1.5
                        && (rect.rect.top() - target.top()).abs() < 1.5
                        && (rect.rect.width() - target.width()).abs() < 1.5
                        && (rect.rect.height() - target.height()).abs() < 1.5;
                    if same && rect.fill == fill {
                        *found = true;
                    }
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, target, fill, found);
                    }
                }
                _ => {}
            }
        }
        let mut found = false;
        for clipped in shapes {
            walk(&clipped.shape, target, fill, &mut found);
        }
        found
    }

    fn center(out: &Out, control: Control) -> Pos2 {
        out.controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} drawn"))
            .1
            .center()
    }

    /// Open the Músicas menu and choose "Importar pasta…".
    fn import_folder(state: &State<'_>) -> Vec<Intent> {
        from_menu(state, Control::SongsMenu, Control::Import)
    }

    fn from_menu(state: &State<'_>, button: Control, entry: Control) -> Vec<Intent> {
        let ctx = egui::Context::default();
        let laid = frame(&ctx, "pt-BR", state, Vec::new());
        let _ = frame(&ctx, "pt-BR", state, click_at(center(&laid, button)));
        // The menu opens on the click's frame and lays out on the next one.
        let opened = frame(&ctx, "pt-BR", state, Vec::new());
        let at = center(&opened, entry);
        let _ = frame(&ctx, "pt-BR", state, vec![egui::Event::PointerMoved(at)]);
        frame(&ctx, "pt-BR", state, click_at(at)).intents
    }

    fn render(state: &State<'_>) -> Vec<(Control, Rect)> {
        run_in("pt-BR", state, Vec::new()).controls
    }

    fn rect_of(state: &State<'_>, control: Control) -> Rect {
        render(state)
            .into_iter()
            .find(|(c, _)| *c == control)
            .unwrap_or_else(|| panic!("{control:?} drawn"))
            .1
    }

    fn click_at(at: Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(at), button(true), button(false)]
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let at = rect_of(state, control).center();
        run_in("pt-BR", state, click_at(at)).intents
    }

    fn enter() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn row<'a>(key: i64, title: &'a str, on: bool) -> Row<'a> {
        Row {
            kind: Library::Songs,
            slide: "",
            found: None,
            key,
            title,
            detail: "Banda do Pátio",
            tags: &[],
            on,
            in_run: false,
            swatch: None,
            behind: None,
            pixels: None,
            lists: &[],
            file: false,
            live: false,
        }
    }

    fn state<'a>(kind: Library, rows: &'a dyn Rows, targets: &'a [String]) -> State<'a> {
        State {
            worn: &[],
            reveal: None,
            select_search: false,
            found: None,
            kind,
            targets,
            target: None,
            search: "",
            rows,
            playlists: &[],
            counts: &[],
            total: rows.len(),
            collection: None,
            filter: 0,
            by_name: false,
            as_list: false,
            only: None,
            chosen: None,
            can_undo: None,
            naming: None,
            marked: 0,
            locked: false,
            empty: "Nada aqui",
            action: None,
            fundo_action: None,
            playing: None,
            video_percent: None,
            links: &[],
            focus_search: false,
            preview: None,
            hint: "Clique numa música para ver",
            plain: false,
            announce: None,
        }
    }

    #[test]
    fn every_control_stays_inside_the_page_in_both_languages() {
        let targets = ["Louvor".to_owned(), "Palavra".to_owned()];
        let rows = [
            row(1, "Casa aberta", true),
            row(2, "Mesa do meio-dia", false),
        ];
        let playlists = ["Culto".to_owned(), "Infantil".to_owned()];
        let counts = [1, 0];
        let slides = [super::super::song_page::Slide {
            caption: "1 · Verso".to_owned(),
            text: "O vento abre a porta".to_owned(),
            row: 0,
        }];
        let versions = ["Original".to_owned(), "Acústica".to_owned()];
        for kind in [
            Library::Songs,
            Library::Slides,
            Library::Media,
            Library::Announcements,
        ] {
            let mut page = state(kind, &rows, &targets);
            page.playlists = &playlists;
            page.counts = &counts;
            page.marked = 1;
            page.plain = true;
            if kind == Library::Songs {
                page.preview = Some(song_detail::State {
                    look: super::super::song_page::SlideLook::sample(),
                    title: "Casa aberta",
                    line: "Banda do Pátio · 1 slide",
                    versions: &versions,
                    looking: 0,
                    arrangement: "Verso",
                    slides: &slides,
                    found: None,
                    rename: None,
                });
            }
            if kind == Library::Announcements {
                page.announce = Some(announcements::Edit {
                    chosen: true,
                    name: "Casa aberta",
                    text: "Abertas",
                    pos: patmos_core::announce::AnnouncePos::Bottom,
                    motion: patmos_core::announce::AnnounceMotion::Still,
                    secs: Some(30),
                    on_air: false,
                    focus_text: false,
                    output_aspect: 16.0 / 9.0,
                });
                page.plain = false;
            }
            for lang in ["pt-BR", "en"] {
                let controls = run_in(lang, &page, Vec::new()).controls;
                assert!(controls.iter().any(|(c, _)| *c == Control::Add));
                assert!(controls.iter().any(|(c, _)| *c == Control::Tab(6)));
                for (control, rect) in controls {
                    assert!(
                        area().contains_rect(rect),
                        "{kind:?} {lang}: {control:?} at {rect:?} leaves the page"
                    );
                }
            }
        }
    }

    /// The room the window gives a page at `size`.
    fn page_area(size: Vec2) -> Rect {
        use super::super::shell::{Busy, Centre, OpenItem, Visibility};
        let metrics = super::super::window_metrics(size, super::super::SizeChoice::Auto);
        super::super::shell::regions(
            Rect::from_min_size(Pos2::ZERO, size),
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: true,
            },
        )
        .editor
    }

    #[test]
    fn every_kind_fits_the_small_windows_in_both_languages() {
        let targets = ["Louvor".to_owned()];
        let rows = [
            row(1, "Casa aberta", true),
            row(2, "Mesa do meio-dia", false),
        ];
        for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let page = page_area(size);
            for kind in [
                Library::All,
                Library::Songs,
                Library::Media,
                Library::Slides,
            ] {
                for as_list in [false, true] {
                    let mut shown = state(kind, &rows, &targets);
                    shown.as_list = as_list;
                    shown.marked = 1;
                    shown.chosen = Some(0);
                    shown.plain = true;
                    for lang in ["pt-BR", "en"] {
                        let ctx = egui::Context::default();
                        let _ = frame_at(&ctx, lang, &shown, Vec::new(), size, page);
                        let out = frame_at(&ctx, lang, &shown, Vec::new(), size, page);
                        assert!(out.controls.iter().any(|(c, _)| *c == Control::Add));
                        for (control, rect) in out.controls {
                            assert!(
                                page.expand(0.5).contains_rect(rect),
                                "{size:?} {kind:?} list {as_list} {lang}: {control:?} at {rect:?} leaves {page:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_controls_keep_their_place_whatever_is_chosen() {
        let targets = ["Louvor".to_owned()];
        let off = [
            row(1, "Casa aberta", false),
            row(2, "Mesa do meio-dia", false),
        ];
        let on = [
            row(1, "Casa aberta", true),
            row(2, "Mesa do meio-dia", false),
        ];
        for kind in [Library::Songs, Library::Media] {
            let quiet = state(kind, &off, &targets);
            let mut busy = state(kind, &on, &targets);
            busy.marked = 1;
            busy.target = Some(0);
            busy.plain = true;
            busy.locked = true;
            let a = render(&quiet);
            let b = render(&busy);
            for control in [
                Control::Add,
                Control::Target,
                Control::Row(0),
                Control::Row(1),
            ] {
                let find =
                    |all: &[(Control, Rect)]| all.iter().find(|(c, _)| *c == control).map(|x| x.1);
                assert_eq!(find(&a), find(&b), "{kind:?}: {control:?} moved");
            }
        }
    }

    #[test]
    fn clicks_become_intents() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Casa aberta", false)];
        let songs = state(Library::Songs, &rows, &targets);
        assert_eq!(click(&songs, Control::Row(0)), [Intent::Click(7)]);
        for (index, (_, _, _, asked)) in creations().into_iter().enumerate() {
            let chosen = from_menu(&songs, Control::Create, Control::CreateEntry(index));
            assert_eq!(chosen, asked, "entry {index}");
        }
        assert_eq!(
            from_menu(&songs, Control::SongsMenu, Control::TextLookEntry),
            [Intent::TextLook]
        );
        assert_eq!(import_folder(&songs), [Intent::ImportFolder]);
        assert!(
            render(&songs).iter().any(|(c, _)| *c == Control::SongsMenu),
            "Músicas keeps the header menu"
        );
        assert_eq!(
            click(&songs, Control::Tab(3)),
            [Intent::Tab(Library::Media), Intent::Filter(2)]
        );
        let playlists = ["Culto".to_owned()];
        let counts = [0];
        let mut media = state(Library::Media, &rows, &targets);
        media.playlists = &playlists;
        media.counts = &counts;
        assert_eq!(
            click(&media, Control::Chip(0)),
            [Intent::Collection(Some(0))]
        );
        assert_eq!(
            click(&media, Control::NewCollection),
            [Intent::StartCollection]
        );
        media.collection = Some(0);
        assert_eq!(click(&media, Control::AllMedia), [Intent::Collection(None)]);
    }

    #[test]
    fn add_and_the_plain_action_act_only_when_they_can() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(1, "Casa aberta", true)];
        let mut page = state(Library::Songs, &rows, &targets);
        assert!(click(&page, Control::Add).is_empty(), "nothing marked");
        assert!(click(&page, Control::Plain).is_empty(), "nothing shown");
        assert!(run_in("pt-BR", &page, vec![enter()]).intents.is_empty());
        page.marked = 1;
        page.plain = true;
        assert_eq!(click(&page, Control::Add), [Intent::Add]);
        assert_eq!(click(&page, Control::Plain), [Intent::Plain]);
        assert_eq!(run_in("pt-BR", &page, vec![enter()]).intents, [Intent::Add]);
        page.locked = true;
        assert!(
            click(&page, Control::Add).is_empty(),
            "the run order is locked"
        );
        assert!(run_in("pt-BR", &page, vec![enter()]).intents.is_empty());
    }

    fn arrow(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
        // Pressed and let go: a key still down would count as held.
        [true, false]
            .map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            })
            .to_vec()
    }

    #[test]
    fn the_four_arrows_move_over_the_tiles_of_the_wall() {
        use egui::{Key, Modifiers};
        let rows: Vec<Row<'_>> = (0..40).map(|key| row(100 + key, "Hino", false)).collect();
        let state = state(Library::All, &rows, &[]);
        let ctx = egui::Context::default();
        let first = frame(&ctx, "pt-BR", &state, Vec::new());
        let across = first.across;
        assert!(across > 1, "a wall has more than one tile across");
        let at = center(&first, Control::Row(0));
        let _ = frame(&ctx, "pt-BR", &state, click_at(at));
        let go = |key| frame(&ctx, "pt-BR", &state, arrow(key, Modifiers::NONE)).intents;
        let across = across as i64;
        assert_eq!(
            go(Key::ArrowDown),
            [Intent::Of(
                Library::Songs,
                Box::new(Intent::Click(100 + across))
            )]
        );
        assert_eq!(
            go(Key::ArrowRight),
            [Intent::Of(
                Library::Songs,
                Box::new(Intent::Click(101 + across))
            )]
        );
        assert_eq!(
            go(Key::ArrowUp),
            [Intent::Of(Library::Songs, Box::new(Intent::Click(101)))]
        );
        assert_eq!(
            go(Key::ArrowLeft),
            [Intent::Of(Library::Songs, Box::new(Intent::Click(100)))]
        );
    }

    #[test]
    fn the_arrows_choose_the_next_row_and_enter_adds_it() {
        use egui::{Key, Modifiers};
        use patmos_core::Gesture;
        for kind in [Library::Songs, Library::Media] {
            let rows: Vec<Row<'_>> = (0..40).map(|key| row(100 + key, "Hino", false)).collect();
            let state = state(kind, &rows, &[]);
            let ctx = egui::Context::default();
            let first = frame(&ctx, "pt-BR", &state, Vec::new());
            let across = first.across;
            let at = center(&first, Control::Row(0));
            let _ = frame(&ctx, "pt-BR", &state, click_at(at));
            let go = |key, modifiers| frame(&ctx, "pt-BR", &state, arrow(key, modifiers)).intents;
            assert_eq!(
                go(Key::ArrowUp, Modifiers::NONE),
                [],
                "{kind:?}: the first stays"
            );
            let below = across as i64;
            assert_eq!(
                go(Key::ArrowDown, Modifiers::NONE),
                [Intent::Click(100 + below)]
            );
            assert_eq!(
                go(Key::ArrowDown, Modifiers::SHIFT),
                [Intent::Choose(Gesture::Range(100 + 2 * below))]
            );
            let added = go(Key::Enter, Modifiers::NONE);
            assert_eq!(added, [Intent::Click(100 + 2 * below), Intent::Add]);
            for _ in 0..40 {
                go(Key::ArrowDown, Modifiers::NONE);
            }
            assert_eq!(go(Key::ArrowDown, Modifiers::NONE), [], "the last stays");
            let last = 100 + (39 / across * across) as i64;
            assert_eq!(
                go(Key::Enter, Modifiers::NONE),
                [Intent::Click(last), Intent::Add]
            );
        }
    }

    #[test]
    fn slides_offer_show_now() {
        let targets = [];
        let rows = [row(0, "Fotos", true)];
        let mut page = state(Library::Slides, &rows, &targets);
        page.marked = 1;
        page.plain = true;
        assert_eq!(click(&page, Control::Plain), [Intent::Plain]);
    }

    #[test]
    fn naming_a_collection_shows_the_field_and_enter_does_not_add() {
        let targets = [];
        let rows = [row(1, "Fundo.png", true)];
        let playlists = ["Culto".to_owned()];
        let counts = [0];
        let mut page = state(Library::Media, &rows, &targets);
        page.playlists = &playlists;
        page.counts = &counts;
        page.marked = 1;
        page.naming = Some("Ceia");
        let controls = render(&page);
        assert!(controls.iter().any(|(c, _)| *c == Control::CollectionName));
        assert!(controls.iter().all(|(c, _)| *c != Control::NewCollection));
        let pressed = run_in("pt-BR", &page, vec![enter()]).intents;
        assert!(!pressed.contains(&Intent::Add), "{pressed:?}");
    }

    fn announce_page<'a>(
        rows: &'a dyn Rows,
        targets: &'a [String],
        edit: Option<announcements::Edit<'a>>,
    ) -> State<'a> {
        let mut page = state(Library::Announcements, rows, targets);
        page.hint = "Vai ao ar pelo roteiro. F6 tira todos.";
        page.marked = usize::from(edit.as_ref().is_some_and(|edit| edit.chosen));
        page.announce = edit;
        page
    }

    #[test]
    fn the_tabs_include_announcements_and_enter_adds() {
        let targets = ["Avisos".to_owned()];
        let rows = [row(1, "Portas da frente abertas", true)];
        let edit = announcements::Edit {
            chosen: true,
            name: "Portas da frente abertas",
            text: "Abertas",
            pos: patmos_core::announce::AnnouncePos::Bottom,
            motion: patmos_core::announce::AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        let songs = state(Library::Songs, &rows, &targets);
        assert_eq!(
            click(&songs, Control::Tab(6)),
            [Intent::Tab(Library::Announcements)]
        );
        let page = announce_page(&rows, &targets, Some(edit));
        assert!(
            render(&page)
                .iter()
                .any(|(control, _)| *control == Control::Tab(6)),
            "Anúncios is the last tab"
        );
        assert_eq!(click(&page, Control::NewAnnounce), [Intent::NewAnnounce]);
        assert_eq!(click(&page, Control::Add), [Intent::Add]);
        assert_eq!(run_in("pt-BR", &page, vec![enter()]).intents, [Intent::Add]);
        let at = rect_of(&page, Control::Pos(0)).center();
        assert_eq!(
            run_in("pt-BR", &page, click_at(at)).announce,
            [announcements::Intent::Pos(
                patmos_core::announce::AnnouncePos::Top
            )]
        );
    }

    #[test]
    fn a_pick_one_on_the_editor_asks_for_its_intent() {
        let targets = ["Avisos".to_owned()];
        let rows = [row(1, "Portas", true)];
        let edit = announcements::Edit {
            chosen: true,
            name: "Portas",
            text: "Abertas",
            pos: patmos_core::announce::AnnouncePos::Bottom,
            motion: patmos_core::announce::AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        let page = announce_page(&rows, &targets, Some(edit));
        let at = rect_of(&page, Control::Motion(1)).center();
        let intents = run_in("pt-BR", &page, click_at(at)).announce;
        assert_eq!(
            intents,
            [announcements::Intent::Motion(
                patmos_core::announce::AnnounceMotion::Scrolling
            )]
        );
    }

    #[test]
    fn a_song_in_the_run_order_is_not_painted_as_selected() {
        let targets = ["Louvor".to_owned()];
        let mut used = row(1, "Casa aberta", false);
        used.in_run = true;
        let other = row(2, "Mesa do meio-dia", false);
        let rows = [used, other];
        let mut page = state(Library::Songs, &rows, &targets);
        page.as_list = true;
        let (out, shapes, accent_bg) = painted(&page);
        assert!(
            out.controls
                .iter()
                .all(|(control, _)| !matches!(control, Control::InRun(1))),
            "the other song has no run-order mark"
        );
        assert!(
            out.controls
                .iter()
                .any(|(control, _)| *control == Control::InRun(0))
        );
        let used_row = rect_of(&page, Control::Row(0));
        let other_row = rect_of(&page, Control::Row(1));
        assert!(
            !fill_at(&shapes, used_row, accent_bg),
            "in the run order is not the selected fill"
        );
        assert!(!fill_at(&shapes, other_row, accent_bg));
        let mut chosen = row(1, "Casa aberta", true);
        chosen.in_run = true;
        let rows = [chosen, row(2, "Mesa do meio-dia", false)];
        let mut page = state(Library::Songs, &rows, &targets);
        page.as_list = true;
        page.preview = Some(song_detail::State {
            look: super::super::song_page::SlideLook::sample(),
            title: "Casa aberta",
            line: "Banda do Pátio · 1 slide",
            versions: &[],
            looking: 0,
            arrangement: "Verso",
            slides: &[],
            found: None,
            rename: None,
        });
        let (_, shapes, accent_bg) = painted(&page);
        assert!(fill_at(&shapes, rect_of(&page, Control::Row(0)), accent_bg));
        assert!(!fill_at(
            &shapes,
            rect_of(&page, Control::Row(1)),
            accent_bg
        ));
        assert_eq!(
            rect_of(&page, Control::Row(0)),
            used_row,
            "the selected look does not move the row"
        );
        assert_eq!(rect_of(&page, Control::Row(1)), other_row);
    }

    #[test]
    fn the_run_order_mark_is_drawn_only_for_songs_in_the_run_order() {
        let targets = ["Louvor".to_owned()];
        let quiet = [
            row(1, "Casa aberta", false),
            row(2, "Mesa do meio-dia", false),
        ];
        let mut marked = [
            row(1, "Casa aberta", false),
            row(2, "Mesa do meio-dia", false),
        ];
        marked[0].in_run = true;
        let mut off = state(Library::Songs, &quiet, &targets);
        let mut on = state(Library::Songs, &marked, &targets);
        (off.as_list, on.as_list) = (true, true);
        let a = render(&off);
        let b = render(&on);
        assert!(a.iter().all(|(c, _)| !matches!(c, Control::InRun(_))));
        assert!(b.iter().any(|(c, _)| *c == Control::InRun(0)));
        assert!(b.iter().all(|(c, _)| *c != Control::InRun(1)));
        for control in [Control::Row(0), Control::Row(1), Control::Add] {
            let find =
                |all: &[(Control, Rect)]| all.iter().find(|(c, _)| *c == control).map(|x| x.1);
            assert_eq!(find(&a), find(&b), "{control:?} moved");
        }
    }

    #[test]
    fn the_on_air_pill_is_drawn_only_for_an_on_air_row() {
        let targets = ["Avisos".to_owned()];
        let quiet = [row(1, "Portas", true), row(2, "Berçário", false)];
        let mut live = [row(1, "Portas", true), row(2, "Berçário", false)];
        live[1].live = true;
        let edit = announcements::Edit {
            chosen: true,
            name: "Portas",
            text: "Abertas",
            pos: patmos_core::announce::AnnouncePos::Bottom,
            motion: patmos_core::announce::AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        let off = announce_page(&quiet, &targets, Some(edit));
        let mut scrolling = announcements::Edit {
            chosen: true,
            name: "Portas",
            text: "Abertas",
            pos: patmos_core::announce::AnnouncePos::Bottom,
            motion: patmos_core::announce::AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        scrolling.motion = patmos_core::announce::AnnounceMotion::Scrolling;
        scrolling.secs = None;
        let on = announce_page(&live, &targets, Some(scrolling));
        let a = render(&off);
        let b = render(&on);
        assert!(a.iter().all(|(c, _)| !matches!(c, Control::Live(_))));
        assert!(b.iter().any(|(c, _)| *c == Control::Live(1)));
        assert!(b.iter().all(|(c, _)| *c != Control::Live(0)));
        for control in [
            Control::Row(0),
            Control::Row(1),
            Control::Preview,
            Control::Name,
            Control::Text,
            Control::Pos(2),
            Control::Add,
        ] {
            let find =
                |all: &[(Control, Rect)]| all.iter().find(|(c, _)| *c == control).map(|x| x.1);
            assert_eq!(find(&a), find(&b), "{control:?} moved");
        }
    }

    #[test]
    fn excluir_in_the_header_asks_before_it_deletes() {
        let targets = ["Avisos".to_owned()];
        let rows = [row(1, "Portas", true)];
        let edit = announcements::Edit {
            chosen: true,
            name: "Portas",
            text: "Abertas",
            pos: patmos_core::announce::AnnouncePos::Bottom,
            motion: patmos_core::announce::AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        let page = announce_page(&rows, &targets, Some(edit));
        let ctx = egui::Context::default();
        let laid = frame(&ctx, "pt-BR", &page, Vec::new());
        let _ = frame(
            &ctx,
            "pt-BR",
            &page,
            click_at(center(&laid, Control::AnnounceMenu)),
        );
        let opened = frame(&ctx, "pt-BR", &page, Vec::new());
        let at = center(&opened, Control::Delete);
        let asked = frame(&ctx, "pt-BR", &page, click_at(at));
        assert!(asked.announce.is_empty(), "the menu only asks");
        let open = frame(&ctx, "pt-BR", &page, Vec::new());
        assert!(open.controls.iter().any(|(c, _)| *c == Control::DeleteYes));
        let yes = center(&open, Control::DeleteYes);
        let deleted = frame(&ctx, "pt-BR", &page, click_at(yes));
        assert_eq!(deleted.announce, [announcements::Intent::Delete]);
    }

    #[test]
    fn a_tile_says_its_kind_and_its_plus_adds_it() {
        let targets = ["Louvor".to_owned()];
        let mut media = row(3, "ceia-mesa.jpg", false);
        media.kind = Library::Media;
        let rows = [row(7, "Ceia do Rei", true), media];
        let page = state(Library::All, &rows, &targets);
        assert_eq!(
            click(&page, Control::Row(1)),
            [Intent::Of(Library::Media, Box::new(Intent::Click(3)))]
        );
        // "+" comes with the pointer: the chosen tile only adds.
        let ctx = egui::Context::default();
        let laid = frame(&ctx, "pt-BR", &page, Vec::new());
        let at = center(&laid, Control::Row(0));
        let over = frame(&ctx, "pt-BR", &page, vec![egui::Event::PointerMoved(at)]);
        let plus = center(&over, Control::TileAdd(0));
        let _ = frame(&ctx, "pt-BR", &page, vec![egui::Event::PointerMoved(plus)]);
        assert_eq!(
            frame(&ctx, "pt-BR", &page, click_at(plus)).intents,
            [Intent::Add]
        );
        // No rectangle follows the pointer or the choice.
        let other = [row(7, "Ceia do Rei", false), row(8, "Santa ceia", true)];
        let quiet = state(Library::All, &other, &targets);
        for control in [Control::Row(0), Control::Row(1)] {
            assert_eq!(rect_of(&page, control), rect_of(&quiet, control));
        }
    }

    #[test]
    fn the_view_buttons_ask_for_the_list_and_a_row_of_it_says_its_kind() {
        let targets = ["Louvor".to_owned()];
        let mut media = row(3, "ceia-mesa.jpg", false);
        media.kind = Library::Media;
        let rows = [row(7, "Ceia do Rei", true), media];
        let mut page = state(Library::All, &rows, &targets);
        assert_eq!(click(&page, Control::View(true)), [Intent::AsList(true)]);
        assert_eq!(click(&page, Control::View(false)), [], "already tiles");
        page.as_list = true;
        assert_eq!(
            click(&page, Control::Row(1)),
            [Intent::Of(Library::Media, Box::new(Intent::Click(3)))]
        );
        let first = rect_of(&page, Control::Row(0));
        let second = rect_of(&page, Control::Row(1));
        assert!(second.top() > first.bottom(), "one column");
    }

    #[test]
    fn the_wall_of_one_kind_asks_without_the_kind() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Casa aberta", false)];
        let songs = state(Library::Songs, &rows, &targets);
        assert_eq!(click(&songs, Control::Row(0)), [Intent::Click(7)]);
    }

    #[test]
    fn the_actions_stand_in_the_panel_beside_the_wall() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Casa aberta", true)];
        let mut page = state(Library::Songs, &rows, &targets);
        page.marked = 1;
        let tile = rect_of(&page, Control::Row(0));
        for control in [Control::Plain, Control::Add, Control::Target] {
            let at = rect_of(&page, control);
            assert!(at.left() > tile.right(), "{control:?} beside the wall");
        }
        let add = rect_of(&page, Control::Add);
        let caret = rect_of(&page, Control::Target);
        assert!(rect_of(&page, Control::Plain).bottom() <= add.top());
        assert!(caret.left() >= add.right(), "the sections are its caret");
    }

    #[test]
    fn the_panel_offers_a_background_for_a_file_alone() {
        let targets = ["Louvor".to_owned()];
        let mut media = row(3, "ceia-mesa.jpg", true);
        media.kind = Library::Media;
        let rows = [media];
        let mut page = state(Library::Media, &rows, &targets);
        (page.marked, page.chosen) = (1, Some(0));
        assert_eq!(
            click(&page, Control::UseBackground),
            [Intent::UseAsBackground(3)]
        );
        page.kind = Library::All;
        assert_eq!(
            click(&page, Control::UseBackground),
            [Intent::Of(
                Library::Media,
                Box::new(Intent::UseAsBackground(3))
            )]
        );
        page.marked = 2;
        assert!(
            !render(&page)
                .iter()
                .any(|(control, _)| *control == Control::UseBackground)
        );
    }

    #[test]
    fn the_name_in_the_panel_has_what_changes_it() {
        let targets = ["Louvor".to_owned()];
        let mut media = row(3, "ceia-mesa.jpg", true);
        media.kind = Library::Media;
        let rows = [media];
        let mut page = state(Library::Media, &rows, &targets);
        (page.marked, page.chosen) = (1, Some(0));
        assert_eq!(click(&page, Control::Edit), [Intent::EditFile(3)]);
        page.kind = Library::Slides;
        assert_eq!(click(&page, Control::Edit), [Intent::Edit(3)]);
        page.kind = Library::All;
        assert_eq!(
            click(&page, Control::Edit),
            [Intent::Of(Library::Media, Box::new(Intent::EditFile(3)))]
        );
        let mut look = row(9, "Aurora", true);
        look.kind = Library::Looks;
        let rows = [look];
        let mut page = state(Library::Looks, &rows, &targets);
        (page.marked, page.chosen) = (1, Some(0));
        assert_eq!(click(&page, Control::Edit), [Intent::EditLook(9)]);
    }

    #[test]
    fn the_panel_gives_a_song_a_background_of_its_own() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Casa aberta", true)];
        let mut page = state(Library::Songs, &rows, &targets);
        (page.marked, page.chosen) = (1, Some(0));
        assert_eq!(
            click(&page, Control::SongBackground),
            [Intent::SongBackground(7)]
        );
        page.kind = Library::All;
        assert_eq!(
            click(&page, Control::SongBackground),
            [Intent::Of(
                Library::Songs,
                Box::new(Intent::SongBackground(7))
            )]
        );
    }

    #[test]
    fn a_song_with_its_own_background_can_give_it_up_in_the_panel() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Casa aberta", true)];
        let mut page = state(Library::Songs, &rows, &targets);
        (page.marked, page.chosen) = (1, Some(0));
        let offered = |page: &State<'_>| {
            render(page)
                .iter()
                .any(|(control, _)| *control == Control::NoSongBackground)
        };
        assert!(!offered(&page), "it has none");
        page.worn = &[7];
        assert_eq!(
            click(&page, Control::NoSongBackground),
            [Intent::NoSongBackground(7)]
        );
        page.kind = Library::All;
        assert_eq!(
            click(&page, Control::NoSongBackground),
            [Intent::Of(
                Library::Songs,
                Box::new(Intent::NoSongBackground(7))
            )]
        );
    }

    #[test]
    fn only_the_tiles_in_sight_are_built() {
        let targets = [String::new()];
        let many: Vec<Row<'_>> = (0..5000).map(|key| row(key, "Música", false)).collect();
        let page = state(Library::All, &many, &targets);
        let built = render(&page)
            .iter()
            .filter(|(control, _)| matches!(control, Control::Row(_)))
            .count();
        assert!(built > 0 && built < 80, "{built}");
    }

    #[test]
    fn the_tabs_and_the_search_keep_their_place_with_and_without_counts() {
        let targets = ["Louvor".to_owned()];
        let rows = [row(7, "Ceia do Rei", true)];
        let quiet = state(Library::Songs, &rows, &targets);
        let mut typed = state(Library::Slides, &rows, &targets);
        typed.search = "ceia";
        typed.found = Some([4000, 3999, 1, 0, 0, 0, 0]);
        for control in (0..7).map(Control::Tab).chain([Control::Search]) {
            assert_eq!(rect_of(&quiet, control), rect_of(&typed, control));
        }
    }
}
