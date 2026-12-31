//! The run-order column: an event header and the rows, grouped by section headers.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never names the application
//! type or the library. The rules a drag or an arrow follows are pure functions
//! ([`step_index`], [`step_visible`], [`drop_index`], [`shapes`], [`place`]), so they are tested
//! without a window.
//!
//! A section folds: its caret hides the rows under it, and nothing else. A missing fold key is a
//! folded section. Adding into a folded section is the plus on that header; an open one has its
//! "Adicionar" row. The fold is view-local memory keyed by the section's id; the run order never
//! hears of it. Hidden rows are not placed, but every placed row keeps its index in the whole
//! list, so the indices in [`Intent::MoveTo`] and [`DropAt`] stay those of the whole list.
//!
//! Nothing here moves the column's own rectangles: [`parts`] and [`place`] depend only on the
//! column, the row kinds and the folds, never on the selection or what is live. A folded header
//! is as tall as an open one.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};
use patmos_core::{Encaixe, Gesture, Pick};
use patmos_kit::ThemeExt;
use patmos_kit::arrows;
use patmos_library::VideoEnd;

use super::RUN_KIND_W;
use crate::i18n::Tr;
use patmos_kit::{self, Button, Icon, Metrics, TooltipExt, Variant, Width, size, space};

const RUN_TOOLBAR_H: f32 = 46.0;
/// One line. The height does not depend on the title.
const RUN_ROW_H: f32 = 32.0;
const RUN_SECTION_H: f32 = 28.0;
/// The small header above the first section: "Seções" and "+ Seção".
const RUN_HEAD_H: f32 = 28.0;
/// Room for "+ Seção" in both languages, so the label never moves the word beside it.
const RUN_HEAD_ADD_W: f32 = 88.0;
const RUN_ADD_H: f32 = 26.0;
const RUN_ROW_GAP: f32 = 3.0;
const RUN_INDENT: f32 = 14.0;
/// The coloured type tile. The same square for every item.
const RUN_TILE: f32 = 22.0;
/// Room kept on the right of the checklist bar for "99 de 99".
const CHECK_COUNT_W: f32 = 56.0;
const CHECK_TRACK_H: f32 = 4.0;
const RUN_AUTO_MENU_W: f32 = 264.0;
/// The item menu, wide enough for a value and a caret. The recording menu stays narrower.
pub(super) const ITEM_MENU_W: f32 = 264.0;
/// The three add choices that open from an "Adicionar" row.
const RUN_ADD_MENU_W: f32 = 168.0;
const RUN_AUTO_NUMBER_W: f32 = 64.0;
/// The live item's outline, in the warm `emphasis`. It carries "live" without a tag.
const LIVE_STROKE: f32 = 2.0;
/// The dot on a folded header that holds the live item.
const LIVE_DOT: f32 = 3.0;
const RUN_KIND_STROKE: f32 = 1.2;
const RUN_DASH: f32 = 3.0;
const RUN_DRAG_SCROLL_SPEED: f32 = 12.0;
const RUN_DRAG_SCROLL_EDGE: f32 = 24.0;
/// The salt of the column's own `Ui`, under the one [`show`] is given.
const COLUMN_SALT: &str = "run-order";

/// What a row holds. Decides the icon and which menu entries it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Song,
    Video,
    Deck,
    Image,
    Announcement,
    Section,
}

/// The row's own background, as a small swatch.
#[derive(Clone, Copy)]
pub(crate) enum Swatch<'a> {
    Image(&'a egui::TextureHandle),
    Film,
    Pending,
}

/// A deck's entries in the right-click menu.
pub(crate) struct DeckMenu<'a> {
    pub interval_ms: Option<u32>,
    pub looping: bool,
    /// Seconds per image presets, each with its label.
    pub presets: &'a [(u32, String)],
}

/// What the right-click menu of a row offers.
#[derive(Default)]
pub(crate) struct Menu<'a> {
    /// A song: the text model of this item. Empty when the row has no text model.
    pub template_label: Option<&'a str>,
    /// The text models to choose from, by id.
    pub options: &'a [(i64, String)],
    /// The model chosen for this item. `None` follows the run order's.
    pub assigned: Option<i64>,
    /// A song can have its timings recorded.
    pub record: bool,
    pub deck: Option<DeckMenu<'a>>,
    /// The item has a background of its own, so "Usar fundo do roteiro" clears it.
    pub own_background: bool,
    /// The item is a file (an image, a video, or a deck of images).
    pub show_file: bool,
    /// The shared encaixe of this item's files. `None` when they differ, or the item has none.
    pub encaixe: Option<Encaixe>,
    /// What a video does when it ends. `None` reads as back to the background.
    pub video_end: Option<VideoEnd>,
}

pub(crate) struct Row<'a> {
    pub id: i64,
    pub kind: Kind,
    pub title: &'a str,
    pub live: bool,
    pub selected: bool,
    /// Kept for the row's menu data. The column draws a type tile, not this thumbnail.
    #[allow(dead_code)]
    pub swatch: Option<Swatch<'a>>,
    pub menu: Menu<'a>,
    /// The key of the entry on air, for an announcement that is on air: its button reads "Parar".
    pub air: Option<u64>,
    /// The special "Anúncios" section: a yellow edge, no autoplay.
    pub special: bool,
    /// A section that is in every run order: a pin beside its name.
    pub fixed: bool,
    /// A section's autoplay, in its "⋯". `None` on every other row.
    pub auto: Option<AutoMenu>,
}

/// Seconds per item offered as buttons in the autoplay menu.
pub(crate) const AUTO_SECS_PRESETS: [u32; 3] = [5, 10, 30];

/// How an autoplay moves from one item to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AutoTransition {
    Cut,
    Fade,
}

/// What a section's autoplay menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AutoMenu {
    pub secs: u32,
    pub looping: bool,
    pub transition: AutoTransition,
    /// This section's autoplay is on: its "⋯" is lit warm (it no longer turns: only colours animate).
    pub running: bool,
    /// Images, videos and deck pages it would go through. None: it cannot start.
    pub steps: usize,
}

/// One item of the run order's checklist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Check<'a> {
    pub label: &'a str,
    pub done: bool,
}

/// No row chosen.
#[cfg(any(test, feature = "design"))]
pub(crate) static NO_PICK: Pick<i64> = Pick {
    ids: Vec::new(),
    anchor: None,
};

/// A question the column asks before it acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    /// Overwrite the run order's template with this run order.
    Overwrite,
    /// Remove the item that is on the output.
    RemoveLive,
    /// Remove a section that has items. `live`: one of them is on air.
    RemoveSection { id: i64, items: usize, live: bool },
    /// Remove a fixed section: from this run order, or from all of them.
    RemoveFixed { id: i64, items: usize, live: bool },
    /// Remove several rows, one of them on air.
    RemoveManyLive(usize),
    /// Close the run order while something is on air.
    Close,
}

pub(crate) struct State<'a> {
    pub rows: &'a [Row<'a>],
    /// The occasion's name, drawn at the top of the column.
    pub heading: &'a str,
    /// The event's date and how many items the run order holds: the event menu's header.
    pub date: &'a str,
    pub count: &'a str,
    /// The template this run order came from. Nothing for a blank one.
    pub template: Option<&'a str>,
    pub locked: bool,
    /// False on the free run order.
    pub can_close: bool,
    pub confirm: Option<Confirm>,
    /// The checklist, in order. Empty: the run order has none.
    pub checks: &'a [Check<'a>],
    /// The section just created. This frame only: its name takes focus with the whole name
    /// selected. A later frame leaves this empty, so a redraw does not take focus again.
    pub name_edit: Option<i64>,
    /// The church can see the output. Off keeps the live outline and drops the amber tile.
    pub projection: bool,
    /// The rows chosen with Ctrl/Cmd or Shift. With two or more, Remover, Subir, Descer and a
    /// drag of one of them act on all. The open item is [`Row::selected`].
    pub pick: &'a Pick<i64>,
    /// What the check before the service found.
    pub ready: ready::Ready<'a>,
    /// "Manter só uma seção aberta": opening one folds the others. On until the operator turns
    /// it off. The choice is a library setting, not view memory.
    pub one_open: bool,
    /// The fixed sections this run order does not hold, with their names: "Adicionar" lists
    /// them.
    pub missing: &'a [(i64, String)],
}

/// A library the "+" buttons open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Library {
    /// The library page's "Tudo". No "+" button opens it.
    All,
    Songs,
    Media,
    Slides,
    Announcements,
    /// The saved fundos animados, on the library page.
    Looks,
}

/// Where a file from the computer lands in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileSpot {
    /// The end of this section.
    Section(i64),
    /// The end of the list, when it has no ordinary section.
    Root,
}

/// One highlighted place in the list, already clipped to the list rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FileRegion {
    pub spot: FileSpot,
    pub rect: Rect,
}

/// Why a drop on the column is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropRefusal {
    /// The run order is locked.
    Locked,
    /// The centre is busy with an editor or a recording.
    Busy,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A click on an item row. `double` is the second click of a double click.
    Select {
        id: i64,
        double: bool,
    },
    ToggleLock,
    /// The "Tudo pronto" line and its list.
    Ready(ready::Intent),
    /// The header's last button: the panel becomes a bar at the window's edge.
    Minimize,
    /// Files from the computer were dropped on this part of the list, in order.
    DropFiles {
        paths: Vec<std::path::PathBuf>,
        into: FileSpot,
    },
    /// A drop the column cannot take. The files are not imported.
    DropRefused(DropRefusal),
    /// A new section after this one and its items (`None`: at the end), its name ready to type.
    NewSection {
        after: Option<i64>,
    },
    /// Esc in the name of the section just made: it goes away again.
    CancelSection(i64),
    /// Put this section in every run order.
    Pin(i64),
    /// Make this fixed section an ordinary one of the open run order only.
    Unpin(i64),
    /// Put back a fixed section the open run order does not hold.
    PlaceFixed(i64),
    SaveAsTemplate,
    /// Asks first ([`Confirm::Overwrite`]).
    OverwriteTemplate,
    Close,
    /// The "⋯" option "Manter só uma seção aberta". The app stores it.
    OneOpen,
    /// The run order's name, typed over its title.
    RenameEvent(String),
    /// The section header's name, committed when its editor loses focus.
    RenameSection {
        id: i64,
        name: String,
    },
    /// Open the rename prompt for this song, video, image or announcement.
    Rename(i64),
    /// Move the row to this index of the whole list (the index it ends up at).
    MoveTo {
        id: i64,
        to: usize,
    },
    Remove(i64),
    /// The rows now chosen. It opens nothing and never changes the output.
    Choose(Pick<i64>),
    /// Every row of the run order, in its new order.
    Order(Vec<i64>),
    RemoveMany(Vec<i64>),
    /// Show this item's file in the system file manager.
    ShowFile(i64),
    /// Open Biblioteca on the Anúncios tab: the "Adicionar" of the announcements section.
    OpenAnnouncements,
    /// Open the library panel with this section as the target (`None`: loose).
    Add {
        section: Option<i64>,
        library: Library,
    },
    SetTemplate {
        id: i64,
        template: Option<i64>,
    },
    Record(i64),
    RenameDeck(i64),
    SetDeckInterval {
        id: i64,
        interval_ms: Option<u32>,
    },
    PromptDeckInterval(i64),
    ToggleDeckLoop(i64),
    /// How this item's files meet the frame. A selection of them, or every file when none is.
    SetEncaixe {
        id: i64,
        mode: Encaixe,
    },
    /// What this video does when it ends.
    SetVideoEnd {
        id: i64,
        end: VideoEnd,
    },
    /// Open the song page on the version this song item uses.
    EditSong(i64),
    /// Open the arrangement of this song item.
    EditArrangement(i64),
    /// "Fundo desta música…": the next tile clicked in Fundos is this song's own background.
    ChooseBackground(i64),
    /// Clear the item's own background, so the run order's applies.
    UseRunOrderBackground(i64),
    /// Seconds per item of a section's autoplay.
    AutoSecs {
        id: i64,
        secs: u32,
    },
    /// What a section's autoplay does at the end: start again (`true`) or stop.
    AutoLoop {
        id: i64,
        looping: bool,
    },
    AutoTransition {
        id: i64,
        transition: AutoTransition,
    },
    /// The green "Iniciar autoplay" of a section (the section's id).
    AutoStart(i64),
    /// The red "Parar autoplay".
    AutoStop,
    /// Tick or untick the checklist item at this index.
    CheckToggle(usize),
    CheckRemove(usize),
    /// A new item, as typed (the app trims it and drops an empty one).
    CheckAdd(String),
    ConfirmYes,
    /// "Remover também os itens", in the question about a section.
    ConfirmItemsToo,
    ConfirmNo,
}

// Rules ------------------------------------------------------------------------------------

/// Where an arrow sends a row: the index it ends up at, or `None` at an end of the list. A row
/// that steps over a header changes section.
pub(crate) fn step_index(len: usize, from: usize, up: bool) -> Option<usize> {
    if from >= len {
        return None;
    }
    if up {
        from.checked_sub(1)
    } else {
        (from + 1 < len).then_some(from + 1)
    }
}

/// Like [`step_index`], but over the rows that show: `visible[i]` says whether row `i` does. The
/// index is still the one in the whole list, so the row ends up past the hidden rows it skips.
pub(crate) fn step_visible(visible: &[bool], from: usize, up: bool) -> Option<usize> {
    let mut at = from;
    while let Some(next) = step_index(visible.len(), at, up) {
        if visible[next] {
            return Some(next);
        }
        at = next;
    }
    None
}

/// Where a dragged row is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropAt {
    /// On a section's header (or its add buttons): first inside it.
    Into(usize),
    /// Between rows: before this row.
    Before(usize),
    End,
}

/// The index the dragged row ends up at, or `None` when it would not move. `sections[i]` says
/// whether row `i` is a header. A section dropped on a header goes before it: sections do not
/// nest.
pub(crate) fn drop_index(sections: &[bool], from: usize, at: DropAt) -> Option<usize> {
    if from >= sections.len() {
        return None;
    }
    let after_removal = |index: usize| if index > from { index - 1 } else { index };
    let to = match at {
        DropAt::End => sections.len() - 1,
        DropAt::Before(index) => after_removal(index.min(sections.len())),
        DropAt::Into(header) if sections.get(header).copied().unwrap_or(false) => {
            if sections[from] {
                after_removal(header)
            } else if header == from {
                return None;
            } else {
                after_removal(header) + 1
            }
        }
        DropAt::Into(header) => after_removal(header.min(sections.len())),
    };
    (to != from).then_some(to)
}

/// Where the pointer would drop a row, given the rectangle of each row that shows and, for a
/// section, the rectangle of its add buttons when they show. A folded header takes the drop like
/// an open one; the rows it hides are never a target.
pub(crate) fn drop_at(
    rows: &[Placed],
    sections: &[bool],
    dragged_is_section: bool,
    pointer: Pos2,
) -> DropAt {
    for (position, placed) in rows.iter().enumerate() {
        let index = placed.index;
        let on_header = sections[index]
            && !dragged_is_section
            && (placed.row.y_range().contains(pointer.y)
                || placed
                    .add
                    .is_some_and(|add| add.y_range().contains(pointer.y)));
        if on_header {
            return DropAt::Into(index);
        }
        if pointer.y < placed.row.top() {
            return DropAt::Before(index);
        }
        if pointer.y <= placed.row.bottom() {
            return if pointer.y < placed.row.center().y {
                DropAt::Before(index)
            } else if let Some(next) = rows.get(position + 1) {
                DropAt::Before(next.index)
            } else {
                DropAt::End
            };
        }
    }
    DropAt::End
}

/// What the layout needs to know about one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowShape {
    pub section: bool,
    /// A row after the first header is indented.
    pub indented: bool,
    /// The section's "Adicionar" row follows this row: the last item of an open section in
    /// Montar, or its header when it has no item.
    pub add: bool,
    /// The row shows. False for an item under a folded section.
    pub visible: bool,
}

/// The shape of each row. `folded[i]` says whether the section at `i` is folded; an item is
/// hidden while the nearest section before it is, and a header always shows. In Montar (not
/// `locked`) each open section ends with its "Adicionar" row; a folded one has none.
pub(crate) fn shapes(sections: &[bool], locked: bool, folded: &[bool]) -> Vec<RowShape> {
    let mut seen_section = false;
    let mut hidden = false;
    let mut shapes: Vec<RowShape> = sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let fold = *section && folded.get(index).copied().unwrap_or(false);
            let shape = RowShape {
                section: *section,
                indented: !*section && seen_section,
                add: false,
                visible: *section || !hidden,
            };
            if *section {
                hidden = fold;
            }
            seen_section |= *section;
            shape
        })
        .collect();
    if locked {
        return shapes;
    }
    for (index, section) in sections.iter().enumerate() {
        if !*section || folded.get(index).copied().unwrap_or(false) {
            continue;
        }
        let last = sections[index + 1..]
            .iter()
            .take_while(|next| !**next)
            .count();
        shapes[index + last].add = true;
    }
    shapes
}

/// The "Adicionar" row after the rows shows, in Montar, when the run order has no section: the
/// free run order and an empty event.
pub(crate) fn loose_visible(sections: &[bool], locked: bool) -> bool {
    !locked && !sections.iter().any(|section| *section)
}

/// What a menu entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuAction {
    UseRunTemplate,
    Template(i64),
    Record,
    RenameDeck,
    /// Rename the song, video, image or announcement this row shows.
    Rename,
    DeckInterval(Option<u32>),
    DeckOther,
    DeckLoop,
    SetEncaixe(Encaixe),
    SetVideoEnd(VideoEnd),
    EditSong,
    /// Hidden from the menu; the arrangement sheet still opens from [`Intent::EditArrangement`].
    #[allow(dead_code)]
    EditArrangement,
    ChooseBackground,
    UseRunBackground,
    /// Open the item's file in the system file manager.
    ShowFile,
    /// Montar only: move the row to this index of the whole list.
    MoveTo(usize),
    /// Montar only: take the row out of the run order.
    Remove,
    /// Montar only: open the section's name for editing, in place.
    RenameSection,
    /// Open the section's autoplay menu, in both modes.
    Autoplay,
    /// Montar only: every chosen row one step up (`true`) or down.
    StepMany(bool),
    /// Montar only: every chosen row out of the run order.
    RemoveMany,
    /// Montar only: the section goes into every run order.
    Pin,
    /// Montar only: the fixed section stays in this run order alone.
    Unpin,
}

impl MenuAction {
    /// The intent this entry pushes. `None` for what the view opens itself: the section's name
    /// ([`Self::RenameSection`]) and its autoplay menu ([`Self::Autoplay`]), and for what acts on
    /// several rows.
    pub(super) fn intent(self, id: i64) -> Option<Intent> {
        Some(match self {
            Self::UseRunTemplate => Intent::SetTemplate { id, template: None },
            Self::Template(template) => Intent::SetTemplate {
                id,
                template: Some(template),
            },
            Self::Record => Intent::Record(id),
            Self::RenameDeck => Intent::RenameDeck(id),
            Self::Rename => Intent::Rename(id),
            Self::DeckInterval(interval_ms) => Intent::SetDeckInterval { id, interval_ms },
            Self::DeckOther => Intent::PromptDeckInterval(id),
            Self::DeckLoop => Intent::ToggleDeckLoop(id),
            Self::SetEncaixe(mode) => Intent::SetEncaixe { id, mode },
            Self::SetVideoEnd(end) => Intent::SetVideoEnd { id, end },
            Self::EditSong => Intent::EditSong(id),
            Self::EditArrangement => Intent::EditArrangement(id),
            Self::ChooseBackground => Intent::ChooseBackground(id),
            Self::UseRunBackground => Intent::UseRunOrderBackground(id),
            Self::ShowFile => Intent::ShowFile(id),
            Self::MoveTo(to) => Intent::MoveTo { id, to },
            Self::Remove => Intent::Remove(id),
            Self::Pin => Intent::Pin(id),
            Self::Unpin => Intent::Unpin(id),
            Self::RenameSection | Self::Autoplay | Self::StepMany(_) | Self::RemoveMany => {
                return None;
            }
        })
    }
}

/// The text of an entry: a catalog id, or the text as given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Text<'a> {
    Id(&'static str),
    Raw(&'a str),
}

/// Shortcut hint beside Subir and Descer. Ctrl on Linux and Windows, Cmd on a Mac.
#[cfg(target_os = "macos")]
const MOVE_UP_KEY: &str = "⌘ ↑";
#[cfg(not(target_os = "macos"))]
const MOVE_UP_KEY: &str = "Ctrl ↑";
#[cfg(target_os = "macos")]
const MOVE_DOWN_KEY: &str = "⌘ ↓";
#[cfg(not(target_os = "macos"))]
const MOVE_DOWN_KEY: &str = "Ctrl ↓";

/// One line of a row's menu. A line with no action and no children is a heading.
/// A caret opens `children` beside the row; `value` is the current choice, muted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry<'a> {
    pub text: Text<'a>,
    pub value: Option<Text<'a>>,
    /// A shortcut hint on the right, such as "Ctrl ↑". `None` draws none.
    pub key: Option<&'static str>,
    pub check: Option<bool>,
    pub action: Option<MenuAction>,
    /// A disabled entry keeps its line and does nothing.
    pub enabled: bool,
    /// A hairline above it starts a new group.
    pub separator: bool,
    /// Red: it takes something away.
    pub danger: bool,
    /// A caret: the row opens [`Self::children`].
    pub caret: bool,
    pub children: Vec<Entry<'a>>,
}

/// Where Subir and Descer send a row in Montar: the index it ends up at, `None` at an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Moves {
    pub up: Option<usize>,
    pub down: Option<usize>,
}

/// A row's menu, the same from its "⋯" and from a right click. A song, video, image or
/// announcement starts with rename. A song then offers its text model, record timings and
/// editing the song. A video offers what it does at the end. A deck, a video and an image offer how
/// the file meets the frame. A deck also offers its time per image, the repeat and rename.
/// An item with its own background offers "use the run order's background".
///
/// `moves` is `Some` in Montar: the items then end with Subir, Descer and Remover after a
/// hairline. A section header has [`section_entries`].
pub(crate) fn entries<'a>(kind: Kind, menu: &'a Menu<'a>, moves: Option<Moves>) -> Vec<Entry<'a>> {
    let mut out = Vec::new();
    if matches!(
        kind,
        Kind::Song | Kind::Video | Kind::Image | Kind::Announcement
    ) {
        out.push(leaf(Text::Id("run-rename"), None, MenuAction::Rename));
    }
    if kind == Kind::Song {
        if let Some(name) = menu.template_label {
            out.push(model_menu(menu, name));
        }
        if menu.record {
            out.push(leaf(Text::Id("record-timings"), None, MenuAction::Record));
        }
        out.push(leaf(Text::Id("edit-song"), None, MenuAction::EditSong));
    }
    if kind == Kind::Video {
        out.push(video_end_menu(menu.video_end));
    }
    if matches!(kind, Kind::Deck | Kind::Video | Kind::Image) {
        // A deck's row always means the whole deck.
        out.push(if kind == Kind::Deck {
            deck_fit_menu(menu.encaixe)
        } else {
            encaixe_menu(menu.encaixe)
        });
    }
    if kind == Kind::Deck
        && let Some(deck) = &menu.deck
    {
        out.push(interval_menu(deck));
        out.push(leaf(
            Text::Id("deck-loop"),
            Some(deck.looping),
            MenuAction::DeckLoop,
        ));
        out.push(Entry {
            separator: true,
            ..leaf(Text::Id("item-rename"), None, MenuAction::RenameDeck)
        });
    }
    if kind == Kind::Song {
        out.push(leaf(
            Text::Id("run-choose-background"),
            None,
            MenuAction::ChooseBackground,
        ));
    }
    if menu.own_background {
        out.push(leaf(
            Text::Id("run-use-background"),
            None,
            MenuAction::UseRunBackground,
        ));
    }
    if menu.show_file {
        out.push(leaf(Text::Id("show-in-folder"), None, MenuAction::ShowFile));
    }
    if let Some(moves) = moves {
        let separator = !out.is_empty();
        push_moves(&mut out, moves, separator);
    }
    out
}

/// A section header's menu, the same from its "⋯" and from a right click: its autoplay (`auto`;
/// the announcements have none), then Renomear, the pin (`fixed`: taking it off), Subir, Descer
/// and Remover. In Rodar (`moves` is `None`) only the autoplay acts: the service itself uses it.
pub(crate) fn section_entries(
    auto: bool,
    fixed: bool,
    moves: Option<Moves>,
) -> Vec<Entry<'static>> {
    let mut out = Vec::new();
    if auto {
        out.push(leaf(Text::Id("auto-open"), None, MenuAction::Autoplay));
    } else if moves.is_none() {
        return out;
    }
    let rest = out.len();
    out.push(Entry {
        separator: auto,
        ..leaf(Text::Id("run-rename"), None, MenuAction::RenameSection)
    });
    out.push(if fixed {
        leaf(Text::Id("run-section-unpin"), None, MenuAction::Unpin)
    } else {
        leaf(Text::Id("run-section-pin"), None, MenuAction::Pin)
    });
    let open = moves.is_some();
    let still = Moves {
        up: None,
        down: None,
    };
    push_moves(&mut out, moves.unwrap_or(still), false);
    if !open {
        for entry in &mut out[rest..] {
            entry.enabled = false;
        }
    }
    out
}

/// The menu of several chosen rows: only what works on all of them. `remove` says how many.
fn many_entries(up: bool, down: bool, remove: &str) -> Vec<Entry<'_>> {
    vec![
        Entry {
            enabled: up,
            key: Some(MOVE_UP_KEY),
            ..leaf(Text::Id("run-row-up"), None, MenuAction::StepMany(true))
        },
        Entry {
            enabled: down,
            key: Some(MOVE_DOWN_KEY),
            ..leaf(Text::Id("run-row-down"), None, MenuAction::StepMany(false))
        },
        Entry {
            danger: true,
            ..leaf(Text::Raw(remove), None, MenuAction::RemoveMany)
        },
    ]
}

fn leaf<'a>(text: Text<'a>, check: Option<bool>, action: MenuAction) -> Entry<'a> {
    Entry {
        text,
        value: None,
        key: None,
        check,
        action: Some(action),
        enabled: true,
        separator: false,
        danger: false,
        caret: false,
        children: Vec::new(),
    }
}

fn branch<'a>(text: Text<'a>, value: Option<Text<'a>>, children: Vec<Entry<'a>>) -> Entry<'a> {
    Entry {
        text,
        value,
        key: None,
        check: None,
        action: None,
        enabled: true,
        separator: false,
        danger: false,
        caret: true,
        children,
    }
}

/// Subir and Descer at an end of the list keep their line, disabled (their index is unused).
fn push_moves(out: &mut Vec<Entry<'_>>, moves: Moves, separator: bool) {
    out.push(Entry {
        enabled: moves.up.is_some(),
        separator,
        key: Some(MOVE_UP_KEY),
        ..leaf(
            Text::Id("run-row-up"),
            None,
            MenuAction::MoveTo(moves.up.unwrap_or_default()),
        )
    });
    out.push(Entry {
        enabled: moves.down.is_some(),
        key: Some(MOVE_DOWN_KEY),
        ..leaf(
            Text::Id("run-row-down"),
            None,
            MenuAction::MoveTo(moves.down.unwrap_or_default()),
        )
    });
    out.push(Entry {
        danger: true,
        ..leaf(Text::Id("run-row-remove"), None, MenuAction::Remove)
    });
}

fn model_menu<'a>(menu: &'a Menu<'a>, name: &'a str) -> Entry<'a> {
    let mut children = vec![leaf(
        Text::Id("run-template-run"),
        Some(menu.assigned.is_none()),
        MenuAction::UseRunTemplate,
    )];
    for (id, label) in menu.options {
        children.push(leaf(
            Text::Raw(label),
            Some(menu.assigned == Some(*id)),
            MenuAction::Template(*id),
        ));
    }
    branch(Text::Id("item-model"), Some(Text::Raw(name)), children)
}

fn deck_fit_menu(mode: Option<Encaixe>) -> Entry<'static> {
    let menu = encaixe_menu(mode);
    Entry {
        text: Text::Id("deck-fit-run"),
        value: menu.value.or(Some(Text::Id("deck-fit-mixed"))),
        ..menu
    }
}

pub(super) fn encaixe_menu(mode: Option<Encaixe>) -> Entry<'static> {
    let children = [
        Encaixe::Fill,
        Encaixe::Fit,
        Encaixe::Stretch,
        Encaixe::Original,
    ]
    .into_iter()
    .map(|encaixe| {
        leaf(
            Text::Id(encaixe_id(encaixe)),
            Some(mode == Some(encaixe)),
            MenuAction::SetEncaixe(encaixe),
        )
    })
    .collect();
    branch(
        Text::Id("item-fit"),
        mode.map(|encaixe| Text::Id(encaixe_id(encaixe))),
        children,
    )
}

pub(super) fn encaixe_id(mode: Encaixe) -> &'static str {
    match mode {
        Encaixe::Fill => "encaixe-fill",
        Encaixe::Fit => "encaixe-fit",
        Encaixe::Stretch => "encaixe-stretch",
        Encaixe::Original => "encaixe-original",
    }
}

fn video_end_menu(end: Option<VideoEnd>) -> Entry<'static> {
    let shown = end.unwrap_or(VideoEnd::Background);
    let children = [VideoEnd::Background, VideoEnd::Loop, VideoEnd::Hold]
        .into_iter()
        .map(|choice| {
            leaf(
                Text::Id(video_end_id(choice)),
                Some(shown == choice),
                MenuAction::SetVideoEnd(choice),
            )
        })
        .collect();
    branch(
        Text::Id("video-end"),
        Some(Text::Id(video_end_id(shown))),
        children,
    )
}

fn video_end_id(end: VideoEnd) -> &'static str {
    match end {
        VideoEnd::Background => "video-end-background",
        VideoEnd::Loop => "video-end-loop",
        VideoEnd::Hold => "video-end-hold",
    }
}

fn interval_menu<'a>(deck: &'a DeckMenu<'a>) -> Entry<'a> {
    let mut on_preset = false;
    let mut children = vec![leaf(
        Text::Id("deck-interval-off"),
        Some(deck.interval_ms.is_none()),
        MenuAction::DeckInterval(None),
    )];
    for (ms, label) in deck.presets {
        let on = deck.interval_ms == Some(*ms);
        on_preset |= on;
        children.push(leaf(
            Text::Raw(label),
            Some(on),
            MenuAction::DeckInterval(Some(*ms)),
        ));
    }
    children.push(leaf(
        Text::Id("deck-interval-other"),
        Some(deck.interval_ms.is_some() && !on_preset),
        MenuAction::DeckOther,
    ));
    let value = match deck.interval_ms {
        None => Text::Id("deck-interval-off"),
        Some(ms) => deck
            .presets
            .iter()
            .find(|(preset, _)| *preset == ms)
            .map(|(_, label)| Text::Raw(label.as_str()))
            .unwrap_or(Text::Id("deck-interval-other")),
    };
    branch(Text::Id("deck-interval-title"), Some(value), children)
}

/// The label a menu row shows for `text`.
pub(super) fn entry_label(tr: &Tr, text: Text<'_>) -> String {
    match text {
        Text::Id(key) => tr.t(key),
        Text::Raw(raw) => raw.to_owned(),
    }
}

/// Draws `entries` and returns the one that was picked. `placed` receives each top-level action
/// and its rectangle, for the headless tests.
pub(super) fn show_entries(
    body: &mut patmos_kit::MenuBody<'_>,
    tr: &Tr,
    entries: &[Entry<'_>],
    placed: &mut Vec<(MenuAction, Rect)>,
) -> Option<MenuAction> {
    let mut picked = None;
    for entry in entries {
        let label = entry_label(tr, entry.text);
        if entry.caret {
            let value = entry.value.map(|text| entry_label(tr, text));
            let mut nested_placed = Vec::new();
            let nested = body.submenu(&label, value.as_deref(), |body| {
                show_entries(body, tr, &entry.children, &mut nested_placed)
            });
            if let Some(action) = nested.flatten()
                && picked.is_none()
            {
                picked = Some(action);
                body.close();
            }
            continue;
        }
        let Some(action) = entry.action else {
            body.heading(&label);
            continue;
        };
        let response = body
            .item(&label)
            .key(entry.key)
            .check(entry.check)
            .enabled(entry.enabled)
            .separator(entry.separator)
            .danger(entry.danger)
            .show();
        placed.push((action, response.rect));
        if response.intent.is_some() && picked.is_none() {
            picked = Some(action);
            body.close();
        }
    }
    picked
}

/// The open item, when one row is selected. Its menu is [`entries`], the same list the row's
/// "⋯" builds, including Subir and Descer while the run order is in Montar.
pub(super) struct OpenRow<'a> {
    pub id: i64,
    pub kind: Kind,
    pub entries: Vec<Entry<'a>>,
}

pub(super) fn open_row<'a>(ui: &mut egui::Ui, state: &'a State<'_>) -> Option<OpenRow<'a>> {
    let index = state
        .rows
        .iter()
        .position(|row| row.selected && row.kind != Kind::Section)?;
    let row = &state.rows[index];
    let moves = moves_of(ui, state, index);
    Some(OpenRow {
        id: row.id,
        kind: row.kind,
        entries: entries(row.kind, &row.menu, moves),
    })
}

/// Subir and Descer, as the row's "⋯" computes them. `None` in Rodar.
fn moves_of(ui: &mut egui::Ui, state: &State<'_>, index: usize) -> Option<Moves> {
    if state.locked {
        return None;
    }
    let sections: Vec<bool> = state
        .rows
        .iter()
        .map(|row| row.kind == Kind::Section)
        .collect();
    let base = list_scope(column_scope(ui.scope_id()));
    let folded: Vec<bool> = state
        .rows
        .iter()
        .map(|row| {
            row.kind == Kind::Section
                && ui
                    .data_mut(|data| data.get_persisted::<bool>(fold_key(base, row.id)))
                    .unwrap_or(true)
        })
        .collect();
    let shapes = shapes(&sections, state.locked, &folded);
    let visible: Vec<bool> = shapes.iter().map(|shape| shape.visible).collect();
    Some(Moves {
        up: step_visible(&visible, index, true),
        down: step_visible(&visible, index, false),
    })
}

// Geometry ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Parts {
    pub toolbar: Rect,
    /// The rows, down to [`Self::ready`].
    pub list: Rect,
    /// The "Tudo pronto" line, always there. The checklist lives in the bottom bar.
    pub ready: Rect,
}

/// The two stacked regions of the column. They depend on the column alone.
pub(crate) fn parts(column: Rect, metrics: Metrics) -> Parts {
    let toolbar_h = metrics.px(RUN_TOOLBAR_H).min(column.height());
    let ready_h = metrics.px(ready::LINE_H).min(column.height() - toolbar_h);
    let foot = column.bottom() - ready_h;
    Parts {
        toolbar: Rect::from_min_size(column.min, Vec2::new(column.width(), toolbar_h)),
        list: Rect::from_min_max(
            column.left_top() + Vec2::new(0.0, toolbar_h),
            Pos2::new(column.right(), foot),
        ),
        ready: Rect::from_min_max(Pos2::new(column.left(), foot), column.right_bottom()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    /// The row's index in the whole list, hidden rows included.
    pub index: usize,
    pub row: Rect,
    /// The section's "Adicionar" row after this row, indented like the section's items.
    pub add: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placement {
    pub rows: Vec<Placed>,
    /// The hint of an empty run order.
    pub hint: Option<Rect>,
    /// "Adicionar música" under it, while the run order can be edited.
    pub first: Option<Rect>,
    /// The "Adicionar" row after the rows of a run order with no section.
    pub loose: Option<Rect>,
    /// The small header above the first section.
    pub sections: Rect,
    pub height: f32,
}

impl Placement {
    /// The placed row at this index of the whole list. `None` while it is hidden.
    pub(crate) fn get(&self, index: usize) -> Option<&Placed> {
        self.rows
            .binary_search_by_key(&index, |placed| placed.index)
            .ok()
            .map(|position| &self.rows[position])
    }
}

/// Stacks the rows that show from `origin` (top left of the content) in `width`.
pub(crate) fn place(
    shapes: &[RowShape],
    loose: bool,
    origin: Pos2,
    width: f32,
    metrics: Metrics,
) -> Placement {
    let gap = metrics.px(RUN_ROW_GAP);
    let indent = metrics.px(RUN_INDENT);
    let mut y = origin.y;
    let sections = Rect::from_min_size(
        Pos2::new(origin.x, y),
        Vec2::new(width, metrics.px(RUN_HEAD_H)),
    );
    y = sections.bottom() + gap;
    let hint = shapes.is_empty().then(|| {
        let rect = Rect::from_min_size(
            Pos2::new(origin.x, y),
            Vec2::new(width, metrics.px(RUN_ROW_H)),
        );
        y = rect.bottom() + gap;
        rect
    });
    let first = (hint.is_some() && loose).then(|| {
        let rect = Rect::from_min_size(
            Pos2::new(origin.x, y),
            Vec2::new(width, metrics.px(size::CONTROL)),
        );
        y = rect.bottom() + gap * 2.0;
        rect
    });
    let mut rows = Vec::with_capacity(shapes.len());
    for (index, shape) in shapes.iter().enumerate() {
        if !shape.visible {
            continue;
        }
        let x = origin.x + if shape.indented { indent } else { 0.0 };
        let h = if shape.section {
            metrics.px(RUN_SECTION_H)
        } else {
            metrics.px(RUN_ROW_H)
        };
        let row = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width - (x - origin.x), h));
        y = row.bottom() + gap;
        let add = shape.add.then(|| {
            // After an empty header the row takes the items' indent.
            let x = if shape.section { x + indent } else { x };
            let rect = Rect::from_min_size(
                Pos2::new(x, y),
                Vec2::new(width - (x - origin.x), metrics.px(RUN_ADD_H)),
            );
            y = rect.bottom() + gap;
            rect
        });
        rows.push(Placed { index, row, add });
    }
    let loose = loose.then(|| {
        let rect = Rect::from_min_size(
            Pos2::new(origin.x, y),
            Vec2::new(width, metrics.px(RUN_ADD_H)),
        );
        y = rect.bottom() + gap;
        rect
    });
    Placement {
        rows,
        hint,
        first,
        loose,
        sections,
        height: y - origin.y,
    }
}

/// The fixed slot of a row. In Montar a row has a "⋯". In Rodar only an ordinary section header
/// has it, for its autoplay. It never moves. In Montar the whole row is the drag handle: there
/// is no grip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowParts {
    /// The row's menu, [`space::XXS`] in from the right.
    pub dots: Option<Rect>,
    /// The folded section's "+", left of the "⋯". The room stays when the section is open.
    pub plus: Option<Rect>,
}

/// The slots of `row`. `section` is an ordinary section header (not the announcements);
/// `montar` is an open run order. `header` is any section header, announcements included: its
/// "+" keeps its room whether the section is folded or open.
pub(crate) fn row_parts(
    row: Rect,
    section: bool,
    montar: bool,
    header: bool,
    metrics: Metrics,
) -> RowParts {
    let side = metrics.px(patmos_kit::size::CONTROL_SM).min(row.height());
    let inset = metrics.space(space::XXS);
    let top = row.top() + ((row.height() - side) * 0.5).max(0.0);
    let left = row.right() - inset - side;
    let dots =
        (montar || section).then(|| Rect::from_min_size(Pos2::new(left, top), Vec2::splat(side)));
    let plus_left = dots.map_or(left, |dots| dots.left() - side);
    RowParts {
        dots,
        plus: header.then(|| Rect::from_min_size(Pos2::new(plus_left, top), Vec2::splat(side))),
    }
}

// Drawing ----------------------------------------------------------------------------------

/// What [`show`] reports.
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    /// Read by the headless tests.
    #[cfg(test)]
    pub placement: Placement,
    #[cfg(test)]
    pub parts: Parts,
    /// The event menu's entries while it is open.
    #[cfg(test)]
    pub menu: Vec<(Intent, Rect)>,
}

/// `check_bar` is the run order's part of the bottom bar, under the column: the checklist goes
/// there while the run order is not locked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    check_bar: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let laid = parts(rect, metrics);
    let mut intents = Vec::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Out {
            intents,
            #[cfg(test)]
            placement: Placement {
                rows: Vec::new(),
                hint: None,
                first: None,
                loose: None,
                sections: Rect::NOTHING,
                height: 0.0,
            },
            #[cfg(test)]
            parts: laid,
            #[cfg(test)]
            menu: Vec::new(),
        };
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(column_scope(ui.scope_id()))
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    let _ = child.allocate_rect(rect, Sense::hover());
    child.painter().rect(
        rect,
        CornerRadius::ZERO,
        ui.theme().surface.bg,
        Stroke::new(1.0, ui.theme().border.subtle),
        StrokeKind::Inside,
    );
    let enabled = enabled && state.confirm.is_none();
    #[cfg_attr(not(test), allow(unused_variables))]
    let menu = toolbar(
        &mut child,
        laid.toolbar,
        metrics,
        enabled,
        tr,
        state,
        &mut intents,
    );
    let placed = list(
        &mut child,
        laid.list,
        metrics,
        enabled,
        tr,
        state,
        &mut intents,
    );
    // Also while locked: it is the one line to read before the service.
    if let Some(intent) = ready::show(&mut child, laid.ready, metrics, enabled, tr, &state.ready) {
        intents.push(Intent::Ready(intent));
    }
    if !state.locked {
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("check-bar")
                .max_rect(check_bar)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        bar.set_clip_rect(check_bar);
        checklist::show(
            &mut bar,
            check_bar,
            column_scope(ui.scope_id()).with("checklist"),
            metrics,
            enabled,
            tr,
            state.checks,
            &mut intents,
        );
    }
    drop_zone(
        ui,
        rect,
        metrics,
        tr,
        &ListDrop {
            rows: state.rows,
            placement: &placed,
            list: laid.list,
            enabled,
            locked: state.locked,
        },
        &mut intents,
    );
    if let Some(confirm) = state.confirm {
        dialog(ui, metrics, tr, state, confirm, &mut intents);
    }
    Out {
        intents,
        #[cfg(test)]
        placement: placed,
        #[cfg(test)]
        parts: laid,
        #[cfg(test)]
        menu,
    }
}

/// The file-drop places in the list.
///
/// Each ordinary section is the union of its visible header and the items under it, extended
/// down to the next header so the gap between them still belongs to the section above. The
/// special Anúncios section is not a place: its rectangle is returned so a hit there is a miss.
/// When the list has no ordinary section, the list itself is the root. Rectangles are clipped
/// to `list`, so a section scrolled out of view is not a place until it shows.
pub(crate) fn file_regions(
    rows: &[Row<'_>],
    placement: &Placement,
    list: Rect,
) -> (Vec<FileRegion>, Vec<Rect>) {
    struct Built {
        id: i64,
        special: bool,
        rect: Rect,
    }
    let mut built = Vec::new();
    let mut index = 0;
    while index < rows.len() {
        if rows[index].kind != Kind::Section {
            index += 1;
            continue;
        }
        let mut rects = Vec::new();
        if let Some(placed) = placement.get(index) {
            rects.push(placed.row);
            if let Some(add) = placed.add {
                rects.push(add);
            }
        }
        let mut next = index + 1;
        while next < rows.len() && rows[next].kind != Kind::Section {
            if let Some(placed) = placement.get(next) {
                rects.push(placed.row);
                if let Some(add) = placed.add {
                    rects.push(add);
                }
            }
            next += 1;
        }
        if let Some(rect) = union_rects(&rects) {
            built.push(Built {
                id: rows[index].id,
                special: rows[index].special,
                rect,
            });
        }
        index = next;
    }
    for index in 0..built.len().saturating_sub(1) {
        let next_top = built[index + 1].rect.top();
        if next_top > built[index].rect.bottom() {
            built[index].rect = Rect::from_min_max(
                built[index].rect.min,
                Pos2::new(built[index].rect.max.x, next_top),
            );
        }
    }
    let mut regions = Vec::new();
    let mut blocked = Vec::new();
    let mut ordinary = false;
    for block in built {
        let Some(rect) = clip_rect(block.rect, list) else {
            continue;
        };
        if block.special {
            blocked.push(rect);
        } else {
            ordinary = true;
            regions.push(FileRegion {
                spot: FileSpot::Section(block.id),
                rect,
            });
        }
    }
    if !ordinary && list.width() > 0.0 && list.height() > 0.0 {
        regions.push(FileRegion {
            spot: FileSpot::Root,
            rect: list,
        });
    }
    (regions, blocked)
}

/// The place under `pos`, if it is one. A section wins over the root. The Anúncios block is
/// never a place, even where it sits inside the root.
pub(crate) fn file_spot_at(
    regions: &[FileRegion],
    blocked: &[Rect],
    pos: Pos2,
) -> Option<FileSpot> {
    if let Some(region) = regions
        .iter()
        .find(|region| matches!(region.spot, FileSpot::Section(_)) && region.rect.contains(pos))
    {
        return Some(region.spot);
    }
    if blocked.iter().any(|rect| rect.contains(pos)) {
        return None;
    }
    regions
        .iter()
        .find(|region| region.rect.contains(pos))
        .map(|region| region.spot)
}

fn union_rects(rects: &[Rect]) -> Option<Rect> {
    let mut rects = rects.iter().copied();
    let mut acc = rects.next()?;
    for rect in rects {
        acc = acc.union(rect);
    }
    Some(acc)
}

fn clip_rect(rect: Rect, bounds: Rect) -> Option<Rect> {
    let hit = rect.intersect(bounds);
    (hit.width() > 0.0 && hit.height() > 0.0).then_some(hit)
}

/// The painted slot for a file-drop place. Hit-testing still uses [`file_regions`].
fn file_highlight(
    rows: &[Row<'_>],
    placement: &Placement,
    spot: FileSpot,
    metrics: Metrics,
    list: Rect,
) -> Rect {
    let gap = metrics.px(RUN_ROW_GAP);
    match spot {
        FileSpot::Section(id) => {
            let Some(start) = rows
                .iter()
                .position(|row| row.kind == Kind::Section && row.id == id)
            else {
                return Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
            };
            let Some(header) = placement.get(start) else {
                return Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
            };
            let mut last_item = None;
            let mut below = None;
            for (index, row) in rows.iter().enumerate().skip(start + 1) {
                if row.kind == Kind::Section {
                    below = placement.get(index).map(|placed| placed.row);
                    break;
                }
                if let Some(placed) = placement.get(index) {
                    last_item = Some(placed.row);
                }
            }
            super::drop_slot::landing_rect(super::drop_slot::Slot::SectionAppend {
                header: header.row,
                last_item,
                below,
                indent: metrics.px(RUN_INDENT),
                row_h: metrics.px(RUN_ROW_H),
                gap,
                list,
            })
        }
        FileSpot::Root => {
            let before = rows
                .iter()
                .position(|row| row.kind == Kind::Section && row.special)
                .and_then(|index| placement.get(index).map(|placed| placed.row));
            let after = placement
                .rows
                .last()
                .map(|placed| placed.add.unwrap_or(placed.row));
            let origin = placement.hint.map(|hint| hint.min).unwrap_or(list.min);
            let width = placement
                .hint
                .map(|hint| hint.width())
                .or_else(|| after.map(|rect| rect.width()))
                .unwrap_or(list.width());
            super::drop_slot::landing_rect(super::drop_slot::Slot::Root {
                before,
                after,
                origin,
                width,
                gap,
                list,
            })
        }
    }
}

/// Files dragged from the computer. Each landing slot is outlined while they hover, and the
/// one under the pointer is filled. A section paints the new item row, or the insertion line
/// in the gap when the next header leaves no room for that row. With no ordinary section the
/// root paints its insertion line. The rows stay put. A drop there is reported. A locked
/// column or a busy centre refuses a drop on the column and does not highlight it. A drop on
/// the column that
/// misses every place is taken and ignored, so it is not imported as library media. A drop
/// outside the column is left for the centre or the library. The pointer is the last one egui
/// saw: if the platform sends no pointer position while a file is dragged, the drop counts as
/// elsewhere.
struct ListDrop<'a> {
    rows: &'a [Row<'a>],
    placement: &'a Placement,
    list: Rect,
    enabled: bool,
    locked: bool,
}

fn drop_zone(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    list: &ListDrop<'_>,
    intents: &mut Vec<Intent>,
) {
    let refusal = if !list.enabled {
        Some(DropRefusal::Busy)
    } else if list.locked {
        Some(DropRefusal::Locked)
    } else {
        None
    };
    let (regions, blocked) = file_regions(list.rows, list.placement, list.list);
    let pos = ui.input(|input| input.pointer.latest_pos());
    let hovering = ui.input(|input| !input.raw.hovered_files.is_empty());
    if hovering && refusal.is_none() {
        let spot = pos.and_then(|pos| file_spot_at(&regions, &blocked, pos));
        for region in &regions {
            let hot = spot == Some(region.spot);
            let label = match region.spot {
                FileSpot::Root if hot => Some(tr.t("drop-root")),
                _ => None,
            };
            let rect = file_highlight(list.rows, list.placement, region.spot, metrics, list.list);
            super::drop_paint::paint(ui, rect, metrics, hot, label.as_deref());
        }
    }
    let over = pos.is_some_and(|pos| rect.contains(pos));
    if !over {
        return;
    }
    let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
    if files.is_empty() {
        return;
    }
    let paths = files.iter().map(|file| file.path().to_path_buf()).collect();
    match refusal {
        Some(why) => intents.push(Intent::DropRefused(why)),
        None => {
            if let Some(into) = pos.and_then(|pos| file_spot_at(&regions, &blocked, pos)) {
                intents.push(Intent::DropFiles { paths, into });
            }
        }
    }
}

/// Files dropped on the minimized panel go to the end of the run order: its last ordinary
/// section, or the list when it has none.
pub(super) fn take_edge_drop(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    state: &State<'_>,
) -> Option<Intent> {
    let over = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| rect.contains(pos));
    let refusal = if !enabled || state.confirm.is_some() {
        Some(DropRefusal::Busy)
    } else if state.locked {
        Some(DropRefusal::Locked)
    } else {
        None
    };
    if refusal.is_none() && ui.input(|input| !input.raw.hovered_files.is_empty()) {
        let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("run-edge-drop"));
        ui.scope_builder(
            egui::UiBuilder::new().layer_id(layer).max_rect(rect),
            |ui| {
                super::drop_paint::paint(ui, rect, metrics, over, None);
            },
        );
    }
    if !over {
        return None;
    }
    let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
    if files.is_empty() {
        return None;
    }
    if let Some(why) = refusal {
        return Some(Intent::DropRefused(why));
    }
    let last = state
        .rows
        .iter()
        .rev()
        .find(|row| row.kind == Kind::Section && !row.special);
    Some(Intent::DropFiles {
        paths: files.iter().map(|file| file.path().to_path_buf()).collect(),
        into: last.map_or(FileSpot::Root, |row| FileSpot::Section(row.id)),
    })
}

/// One entry of the event menu: what it pushes, its label key, and whether it can be picked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EventEntry {
    pub intent: Intent,
    pub label: &'static str,
    pub enabled: bool,
    /// A tick beside the label, for the one-open option. `None` on every other entry.
    pub check: Option<bool>,
}

/// The event menu for this state, top to bottom: save as template, overwrite template, the
/// one-open option, and close last (only when the run order can close). The lock is its own
/// button in the header. "Nova seção" lives on the list header.
pub(crate) fn event_entries(state: &State<'_>) -> Vec<EventEntry> {
    let entry = |intent, label, enabled| EventEntry {
        intent,
        label,
        enabled,
        check: None,
    };
    let mut entries = Vec::new();
    entries.push(entry(
        Intent::SaveAsTemplate,
        "run-save-template",
        !state.rows.is_empty(),
    ));
    entries.push(entry(
        Intent::OverwriteTemplate,
        "run-overwrite-template",
        state.template.is_some(),
    ));
    entries.push(EventEntry {
        intent: Intent::OneOpen,
        label: "run-one-section",
        enabled: true,
        check: Some(state.one_open),
    });
    if state.can_close {
        entries.push(entry(Intent::Close, "run-close", true));
    }
    entries
}

/// The header's three parts, left to right.
pub(crate) struct HeaderParts {
    /// The event's name is elided to it.
    pub title: Rect,
    /// The lock: open in Montar, shut and lit in Rodar. [`space::XXS`] left of the dots.
    pub lock: Rect,
    /// The "⋯" of the event menu.
    pub dots: Rect,
    /// Minimizes the panel. [`space::XS`] in from the right.
    pub minimize: Rect,
}

/// Where the header's parts go. The lock and the dots are [`patmos_kit::size::CONTROL`]
/// squares; the title stops [`space::XXS`] before the lock, whatever the name.
pub(crate) fn header_parts(bar: Rect, metrics: Metrics) -> HeaderParts {
    let side = metrics.px(patmos_kit::size::CONTROL);
    let pad = metrics.space(space::LG);
    let minimize = Rect::from_min_size(
        Pos2::new(
            bar.right() - metrics.space(space::XS) - side,
            bar.center().y - side * 0.5,
        ),
        Vec2::splat(side),
    );
    let dots = minimize.translate(Vec2::new(-side, 0.0));
    let lock = dots.translate(Vec2::new(-side, 0.0));
    let title = Rect::from_min_max(
        Pos2::new(bar.left() + pad, bar.top()),
        Pos2::new(
            (lock.left() - metrics.space(space::XXS)).max(bar.left() + pad),
            bar.bottom(),
        ),
    );
    HeaderParts {
        title,
        lock,
        dots,
        minimize,
    }
}

fn event_menu_id() -> Id {
    Id::unique("run-event-menu")
}

/// Opens or closes the event menu. Design screens use it to draw the menu open.
#[cfg(feature = "design")]
pub(crate) fn set_event_menu(ctx: &egui::Context, open: bool) {
    if open {
        egui::Popup::open_id(ctx, event_menu_id());
    } else {
        egui::Popup::close_id(ctx, event_menu_id());
    }
}

/// A menu a design screen draws open: the "⋯" of a row, or the "Adicionar" of a section.
#[cfg(feature = "design")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShownMenu {
    Row(i64),
    Add(i64),
}

#[cfg(feature = "design")]
pub(crate) fn set_shown_menu(ctx: &egui::Context, menu: Option<ShownMenu>) {
    ctx.data_mut(|data| data.insert_temp(shown_menu_id(), menu));
}

#[cfg(feature = "design")]
fn shown_menu_id() -> Id {
    Id::unique("run-shown-menu")
}

#[cfg(feature = "design")]
fn shown_menu(ctx: &egui::Context) -> Option<ShownMenu> {
    ctx.data(|data| data.get_temp::<Option<ShownMenu>>(shown_menu_id()))?
}

/// The column's own scope, under the scope of the `Ui` [`show`] is given. Explicit, so a design
/// screen can reach the folds kept under it.
fn column_scope(parent: Id) -> Id {
    parent.with(COLUMN_SALT)
}

/// The scope the list keeps its drag and its folds under, from the column's own scope.
fn list_scope(column: Id) -> Id {
    column.with("list")
}

/// Where the fold of the section `id` is kept. The stored bool means folded. A missing key is a
/// folded section.
fn fold_key(list: Id, id: i64) -> Id {
    list.with(("folded", id))
}

/// Whether the section `id` is folded. A missing key is folded.
fn folded_now(ui: &egui::Ui, list: Id, id: i64) -> bool {
    ui.data_mut(|data| data.get_persisted::<bool>(fold_key(list, id)))
        .unwrap_or(true)
}

/// Folds or opens the section `id` of the column [`show`] draws next in `ui`. Design screens and
/// tests use it to draw an open or folded section.
#[cfg(any(test, feature = "design"))]
pub(crate) fn set_folded(ui: &egui::Ui, id: i64, folded: bool) {
    let key = fold_key(list_scope(column_scope(ui.scope_id())), id);
    ui.data_mut(|data| data.insert_persisted(key, folded));
}

/// Opens `id` and, when `one_open`, folds every other section.
fn open_section(ui: &egui::Ui, list: Id, rows: &[Row<'_>], id: i64, one_open: bool) {
    ui.data_mut(|data| {
        data.insert_persisted(fold_key(list, id), false);
        if one_open {
            for row in rows {
                if row.kind == Kind::Section && row.id != id {
                    data.insert_persisted(fold_key(list, row.id), true);
                }
            }
        }
    });
}

/// The section that holds the live item, when that item sits under a header.
fn live_section(rows: &[Row<'_>]) -> Option<i64> {
    let mut current = None;
    for row in rows {
        if row.kind == Kind::Section {
            current = Some(row.id);
        } else if shows_live(row) {
            return current;
        }
    }
    None
}

/// The section header above the row `id`, if it sits under one.
fn section_of(rows: &[Row<'_>], id: i64) -> Option<i64> {
    let mut current = None;
    for row in rows {
        if row.kind == Kind::Section {
            current = Some(row.id);
        }
        if row.id == id {
            return if row.kind == Kind::Section {
                Some(row.id)
            } else {
                current
            };
        }
    }
    None
}

fn live_seen_id(list: Id) -> Id {
    list.with("live-seen")
}

fn live_last_id(list: Id) -> Id {
    list.with("live-last")
}

fn live_wait_id(list: Id) -> Id {
    list.with("live-wait")
}

/// A name is being typed in a section header.
fn naming(ui: &egui::Ui, rows: &[Row<'_>]) -> bool {
    rows.iter().any(|row| {
        if row.kind != Kind::Section {
            return false;
        }
        let id = ui.scope_id().with(("run-row", row.id));
        ui.data(|data| data.get_temp::<bool>(id.with("editing")))
            .unwrap_or(false)
    })
}

/// The run order's name. A double click turns it into a field; Enter or leaving it renames,
/// Escape keeps the old name.
fn event_title(
    ui: &mut egui::Ui,
    title: Rect,
    metrics: Metrics,
    editable: bool,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) {
    let key = Id::unique("run-event-title");
    let mut draft: Option<String> = ui.data(|data| data.get_temp(key));
    let response = ui.interact(title, key.with("click"), Sense::click());
    patmos_kit::name_button(&response, state.heading);
    let opening = editable && draft.is_none() && response.double_clicked();
    if opening {
        draft = Some(state.heading.to_owned());
    }
    let Some(mut text) = draft.filter(|_| editable) else {
        ui.data_mut(|data| data.remove::<String>(key));
        patmos_kit::paint_text(
            ui,
            title,
            state.heading,
            metrics.strong(patmos_kit::TextRole::Title),
            ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
        return;
    };
    let height = metrics.px(patmos_kit::size::CONTROL);
    let rect = Rect::from_min_size(
        Pos2::new(title.left(), title.center().y - height * 0.5),
        Vec2::new(title.width(), height),
    );
    let mut child = patmos_kit::place(ui, rect, "run-event-title-edit");
    let (_, edit) = patmos_kit::edit_raw(
        &mut child,
        metrics,
        rect,
        patmos_kit::TextInput {
            text: &mut text,
            hint: &tr.t("run-heading-name"),
            enabled: true,
            on: true,
            width: rect.width() / metrics.scale,
            password: false,
            number: false,
            focus: opening,
            select_all: opening,
            invalid: false,
        },
    );
    if ui.input(|input| input.key_pressed(Key::Escape)) && (edit.has_focus() || edit.lost_focus()) {
        edit.surrender_focus();
        ui.data_mut(|data| data.remove::<String>(key));
    } else if edit.lost_focus() {
        let name = text.trim();
        if !name.is_empty() && name != state.heading {
            intents.push(Intent::RenameEvent(name.to_owned()));
        }
        ui.data_mut(|data| data.remove::<String>(key));
    } else {
        ui.data_mut(|data| data.insert_temp(key, text));
    }
}

/// The event header: the event's name and a "⋯" menu with the run order's actions. Returns the
/// rectangles of the menu's entries while it is open (read by the tests).
fn toolbar(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) -> Vec<(Intent, Rect)> {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(bar, CornerRadius::ZERO, theme.surface.bg);
    let rule = Rect::from_min_size(
        Pos2::new(bar.left(), bar.bottom() - 1.0),
        Vec2::new(bar.width(), 1.0),
    );
    ui.painter()
        .rect_filled(rule, CornerRadius::ZERO, theme.border.subtle);

    let HeaderParts {
        title,
        lock,
        dots,
        minimize,
    } = header_parts(bar, metrics);
    event_title(
        ui,
        title,
        metrics,
        !state.locked && enabled,
        tr,
        state,
        intents,
    );

    // The lock says the mode: open is Montar, shut and lit is Rodar.
    let (icon, tip) = if state.locked {
        (patmos_kit::Icon::Lock, tr.t("run-unlock"))
    } else {
        (patmos_kit::Icon::LockOpen, tr.t("run-lock"))
    };
    let button = patmos_kit::IconButton::new(icon, &tip)
        .variant(patmos_kit::Variant::Ghost)
        .on(state.locked)
        .enabled(enabled);
    let busy = tr.t("why-busy");
    let button = button.why(&busy);
    if tool(ui, metrics, lock, "run-lock", button) {
        intents.push(Intent::ToggleLock);
    }

    let tip = tr.t("panel-minimize");
    let button = patmos_kit::IconButton::new(patmos_kit::Icon::CaretLeft, &tip)
        .variant(patmos_kit::Variant::Ghost);
    if tool(ui, metrics, minimize, "run-minimize", button) {
        intents.push(Intent::Minimize);
    }

    let id = event_menu_id();
    let tip = tr.t("run-event");
    let button = patmos_kit::IconButton::new(patmos_kit::Icon::Dots, &tip)
        .variant(patmos_kit::Variant::Ghost)
        .on(egui::Popup::is_id_open(ui.ctx(), id))
        .enabled(enabled)
        .why(&busy);
    if tool(ui, metrics, dots, "run-event", button) {
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    if !enabled {
        egui::Popup::close_id(ui.ctx(), id);
    }
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        return Vec::new();
    }

    let entries = event_entries(state);
    let labels: Vec<String> = entries.iter().map(|entry| tr.t(entry.label)).collect();
    let width_of = |text: &str, font: egui::FontId| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, theme.text.primary)
            .size()
            .x
    };
    let font = patmos_kit::regular(patmos_kit::TextRole::Body.size());
    let widest = labels
        .iter()
        .map(|label| width_of(label, font.clone()))
        .chain([
            width_of(
                state.date,
                patmos_kit::semibold(patmos_kit::TextRole::Small.size()),
            ),
            width_of(
                state.count,
                patmos_kit::regular(patmos_kit::TextRole::Small.size()),
            ),
        ])
        .fold(0.0_f32, f32::max);
    // One design pixel of slack keeps a label that just fits from being cut by rounding.
    let width = widest + space::MD * 2.0 + 1.0;
    let popup = egui::Popup::new(id, ui.ctx().clone(), dots, ui.layer_id())
        .gap(metrics.space(space::XXS))
        .align(egui::RectAlign::BOTTOM_END)
        .open_memory(None);
    let mut placed = Vec::new();
    let _ = patmos_kit::Menu::new(width).show(popup, metrics, &theme, |body| {
        body.header(state.date, state.count);
        for (entry, label) in entries.iter().zip(&labels) {
            let close = entry.intent == Intent::Close;
            let purpose = if close {
                Purpose::Close
            } else {
                Purpose::Plain
            };
            let response = body
                .item(label)
                .enabled(entry.enabled)
                .separator(close)
                .purpose(purpose)
                .check(entry.check)
                .show();
            placed.push((entry.intent.clone(), response.rect));
            if response.intent.is_some() {
                intents.push(entry.intent.clone());
            }
        }
    });
    placed
}

/// Puts a kit icon button in `rect`. Returns whether it was pressed, and whether the pointer
/// or the keyboard focus is on it.
fn place_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug + Copy,
    button: patmos_kit::IconButton<'_>,
) -> (bool, bool) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let (shown, focused) = button.show_focus(&mut child, metrics, id);
    (shown.intent.is_some(), focused)
}

fn tool(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    id: &str,
    button: patmos_kit::IconButton<'_>,
) -> bool {
    place_button(ui, metrics, rect, id, button).0
}

/// Where the headless tests read the entries of the row menu drawn last, with their rectangles.
#[cfg(test)]
pub(crate) fn row_menu_probe() -> Id {
    Id::unique("run-row-menu-probe")
}

/// Where the tests find the popup of a section's autoplay menu.
#[cfg(test)]
pub(crate) fn auto_menu_probe(section: i64) -> Id {
    Id::unique(("run-auto-menu-probe", section))
}

/// Whether a row reads as live: the live item, or an announcement on air.
fn shows_live(row: &Row<'_>) -> bool {
    row.live || row.air.is_some()
}

/// Whether an item under the section at `index` is live or on air, up to the next section.
/// A folded header shows a dot when it does. `false` for a row that is not a section.
pub(crate) fn holds_live(rows: &[Row<'_>], index: usize) -> bool {
    rows.get(index).is_some_and(|row| row.kind == Kind::Section)
        && rows
            .iter()
            .skip(index + 1)
            .take_while(|row| row.kind != Kind::Section)
            .any(shows_live)
}

pub(super) fn kind_icon(
    painter: &egui::Painter,
    rect: Rect,
    kind: Kind,
    color: Color32,
    metrics: Metrics,
) {
    let stroke = Stroke::new(metrics.px(RUN_KIND_STROKE).max(1.0), color);
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.38;
    match kind {
        Kind::Song => {
            painter.circle_filled(c + Vec2::new(-r * 0.35, r * 0.65), r * 0.45, color);
            painter.line_segment(
                [
                    c + Vec2::new(r * 0.1, r * 0.55),
                    c + Vec2::new(r * 0.1, -r * 0.9),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(r * 0.1, -r * 0.9),
                    c + Vec2::new(r * 0.75, -r * 0.4),
                ],
                stroke,
            );
        }
        Kind::Video => {
            painter.add(Shape::convex_polygon(
                vec![
                    c + Vec2::new(-r * 0.6, -r),
                    c + Vec2::new(-r * 0.6, r),
                    c + Vec2::new(r * 0.9, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Kind::Deck => {
            let back =
                Rect::from_center_size(c + Vec2::new(r * 0.25, -r * 0.25), Vec2::splat(r * 1.5));
            let front =
                Rect::from_center_size(c + Vec2::new(-r * 0.2, r * 0.2), Vec2::splat(r * 1.5));
            painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::same(1), painter.theme().surface.panel);
            painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Kind::Image => {
            let frame = Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.6));
            painter.rect_stroke(frame, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.add(Shape::line(
                vec![
                    frame.left_bottom() + Vec2::new(r * 0.2, -r * 0.2),
                    c + Vec2::new(-r * 0.1, -r * 0.1),
                    c + Vec2::new(r * 0.3, r * 0.3),
                    c + Vec2::new(r * 0.5, 0.0),
                    frame.right_bottom() + Vec2::new(-r * 0.2, -r * 0.2),
                ],
                stroke,
            ));
        }
        Kind::Announcement => {
            let body = Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.4));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.4), c + Vec2::new(0.0, r * 0.1)],
                stroke,
            );
            painter.circle_filled(c + Vec2::new(0.0, r * 0.4), stroke.width * 0.7, color);
        }
        Kind::Section => {}
    }
}

pub(super) fn paint_swatch(ui: &egui::Ui, rect: Rect, swatch: Swatch<'_>, metrics: Metrics) {
    let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
    match swatch {
        Swatch::Pending => {
            ui.painter()
                .rect_filled(rect, radius, ui.theme().surface.control);
        }
        Swatch::Film => {
            ui.painter().rect_filled(rect, radius, Color32::BLACK);
            kind_icon(
                ui.painter(),
                rect,
                Kind::Video,
                ui.theme().text.soft,
                metrics,
            );
        }
        Swatch::Image(texture) => {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, ui.theme().border.control),
        StrokeKind::Inside,
    );
}

fn list(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) -> Placement {
    let sections: Vec<bool> = state
        .rows
        .iter()
        .map(|row| row.kind == Kind::Section)
        .collect();
    let base = list_scope(ui.scope_id());
    let drag_key = base.with("dragging");
    let dragging: Option<i64> = ui.data(|data| data.get_temp(drag_key)).flatten();
    let fold_key = |id: i64| fold_key(base, id);
    let pad = metrics.space(space::XS);
    let inner = area.shrink2(Vec2::new(pad, pad));
    let mut list_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("run-order-list")
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    list_ui.set_clip_rect(area);
    let mut toggled = None;
    let mut next_drag = dragging;
    let scroll = egui::ScrollArea::vertical()
        .id_salt("run-order-scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(&mut list_ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            apply_opens(ui, base, state, dragging);
            // A missing key is a folded section. The fold outlives the frame and the run order's rows.
            let folded: Vec<bool> = state
                .rows
                .iter()
                .map(|row| row.kind == Kind::Section && folded_now(ui, base, row.id))
                .collect();
            let shapes = shapes(&sections, state.locked, &folded);
            let visible: Vec<bool> = shapes.iter().map(|shape| shape.visible).collect();
            // Content coordinates follow the scroll offset: place relative to the content's top.
            let origin = ui.max_rect().min + Vec2::splat(pad);
            let moved = place(
                &shapes,
                loose_visible(&sections, state.locked),
                origin,
                inner.width(),
                metrics,
            );
            let (content, _) = ui.allocate_exact_size(
                Vec2::new(inner.width() + 2.0 * pad, moved.height + 2.0 * pad),
                Sense::hover(),
            );
            // Under the rows: a click on nothing leaves no row chosen.
            let ground = ui.interact(
                content.union(area),
                ui.scope_id().with("run-ground"),
                Sense::CLICK,
            );
            patmos_kit::not_a_control(&ground);
            if enabled && ground.clicked() && !state.pick.ids.is_empty() {
                intents.push(Intent::Choose(Pick::default()));
            }
            let mut cx = Cx {
                ui,
                metrics,
                enabled,
                tr,
                state,
                sections: &sections,
                visible: &visible,
                folded: &folded,
                intents,
                toggled: &mut toggled,
                next_drag: &mut next_drag,
                dragging,
                placement: &moved,
            };
            if enabled && dragging.is_none() {
                cx.arrows();
            }
            cx.draw();
            let added = ui.data_mut(|data| {
                let id = data.get_temp::<i64>(reveal_id());
                data.remove::<i64>(reveal_id());
                id
            });
            let added = added.and_then(|id| state.rows.iter().position(|row| row.id == id));
            // Under a folded section the row does not show: its header does.
            let place = added.and_then(|at| moved.rows.iter().rfind(|placed| placed.index <= at));
            if let Some(place) = place {
                ui.scroll_to_rect(place.row, None);
            }
            moved
        });
    // A later pass of this frame still sees the click. The stamp stops that pass from toggling again.
    let frame = list_ui.ctx().cumulative_frame_nr();
    list_ui.data_mut(|data| {
        data.insert_temp(drag_key, next_drag);
        if let Some(id) = toggled {
            let key = fold_key(id);
            let stamp = key.with("frame");
            if data.get_temp::<u64>(stamp) != Some(frame) {
                data.insert_temp(stamp, frame);
                // The stored bool means folded. A missing key is a folded section.
                let folded = data.get_persisted::<bool>(key).unwrap_or(true);
                let now = !folded;
                data.insert_persisted(key, now);
                if !now && state.one_open {
                    for row in state.rows {
                        if row.kind == Kind::Section && row.id != id {
                            data.insert_persisted(fold_key(row.id), true);
                        }
                    }
                }
            }
        }
    });
    scroll.inner
}

fn arrows_id() -> Id {
    Id::unique("run-order-arrows")
}

fn reveal_id() -> Id {
    Id::unique("run-reveal")
}

/// The next frame scrolls the run order so that this row shows.
pub(crate) fn reveal_run_row(ctx: &egui::Context, id: i64) {
    ctx.data_mut(|data| data.insert_temp(reveal_id(), id));
}

/// Opens what this frame must show: a new section, a revealed row, the live section once.
/// A name being typed or a drag holds the live open until that ends.
fn apply_opens(ui: &egui::Ui, list: Id, state: &State<'_>, dragging: Option<i64>) {
    if let Some(id) = state.name_edit {
        open_section(ui, list, state.rows, id, state.one_open);
    }
    if let Some(id) = ui.data(|data| data.get_temp::<i64>(reveal_id()))
        && let Some(section) = section_of(state.rows, id)
    {
        open_section(ui, list, state.rows, section, state.one_open);
    }
    let current = live_section(state.rows);
    let seen = ui
        .data(|data| data.get_temp::<bool>(live_seen_id(list)))
        .unwrap_or(false);
    let last = ui.data(|data| data.get_temp::<Option<i64>>(live_last_id(list)));
    let waiting = naming(ui, state.rows) || dragging.is_some() || state.name_edit.is_some();
    if !seen {
        ui.data_mut(|data| {
            data.insert_temp(live_seen_id(list), true);
            data.insert_temp(live_last_id(list), current);
        });
        if let Some(id) = current {
            let stored = ui.data_mut(|data| data.get_persisted::<bool>(fold_key(list, id)));
            if stored.is_none() {
                if waiting {
                    ui.data_mut(|data| data.insert_temp(live_wait_id(list), id));
                } else {
                    open_section(ui, list, state.rows, id, state.one_open);
                }
            }
        }
        return;
    }
    if current != last.flatten() {
        if waiting {
            if let Some(id) = current {
                ui.data_mut(|data| data.insert_temp(live_wait_id(list), id));
            } else {
                ui.data_mut(|data| {
                    data.remove::<i64>(live_wait_id(list));
                    data.insert_temp(live_last_id(list), current);
                });
            }
            return;
        }
        ui.data_mut(|data| data.insert_temp(live_last_id(list), current));
        if let Some(id) = current {
            open_section(ui, list, state.rows, id, state.one_open);
        }
        return;
    }
    if !waiting && let Some(id) = ui.data_mut(|data| data.remove_temp::<i64>(live_wait_id(list))) {
        ui.data_mut(|data| data.insert_temp(live_last_id(list), Some(id)));
        open_section(ui, list, state.rows, id, state.one_open);
    }
}

/// Everything one pass over the rows needs.
struct Cx<'a, 'b> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    enabled: bool,
    tr: &'a Tr,
    state: &'a State<'b>,
    sections: &'a [bool],
    /// Whether each row shows, and whether each section is folded.
    visible: &'a [bool],
    folded: &'a [bool],
    intents: &'a mut Vec<Intent>,
    /// The section whose caret was pressed this frame.
    toggled: &'a mut Option<i64>,
    next_drag: &'a mut Option<i64>,
    dragging: Option<i64>,
    placement: &'a Placement,
}

impl Cx<'_, '_> {
    /// The chosen rows, when `id` is one of two or more. Nothing while locked: none of what acts
    /// on several rows is offered.
    fn many(&self, id: i64) -> Option<&[i64]> {
        let ids = &self.state.pick.ids;
        (!self.state.locked && ids.len() > 1 && ids.contains(&id)).then_some(ids.as_slice())
    }

    fn ids(&self) -> Vec<i64> {
        self.state.rows.iter().map(|row| row.id).collect()
    }

    fn stepped(&self, chosen: &[i64], up: bool) -> Option<Vec<i64>> {
        many::stepped(
            &self.ids(),
            self.visible,
            &many::whole(self.state.rows, chosen),
            up,
        )
    }

    /// ↑ and ↓: the keyboard goes to the next row that shows. It chooses the row, or with Shift
    /// the rows up to it, and opens nothing: what is on air stays.
    fn arrows(&mut self) {
        let shown: Vec<usize> = (0..self.state.rows.len())
            .filter(|index| self.visible[*index])
            .collect();
        let rows = self.state.rows;
        let scope = self.ui.scope_id();
        let moved = arrows::moved(self.ui, arrows_id(), shown.len(), 1, |at| {
            scope.with(("run-row", rows[shown[at]].id))
        });
        let Some(moved) = moved else {
            return;
        };
        let index = shown[moved.to];
        if let Some(placed) = self.placement.get(index) {
            arrows::reveal(self.ui, placed.row);
        }
        if self.state.locked {
            return;
        }
        let id = rows[index].id;
        self.choose(if moved.extend {
            Gesture::Range(id)
        } else {
            Gesture::Click(id)
        });
    }

    /// One gesture on the rows that show. With nothing chosen yet it starts from the open item.
    fn choose(&mut self, gesture: Gesture<i64>) {
        let rows = self.state.rows;
        let list: Vec<i64> = rows
            .iter()
            .zip(self.visible)
            .filter_map(|(row, shown)| shown.then_some(row.id))
            .collect();
        let mut from = self.state.pick.clone();
        if from.ids.is_empty()
            && let Some(open) = rows.iter().find(|row| row.selected)
        {
            from = patmos_core::pick(&list, &from, Gesture::Click(open.id));
        }
        let pick = patmos_core::pick(&list, &from, gesture);
        // A row let go of does not keep the keyboard: Delete would take that very row.
        if let Gesture::Toggle(id) = gesture
            && !pick.ids.contains(&id)
        {
            let row = |id: i64| self.ui.scope_id().with(("run-row", id));
            let (left, next) = (row(id), pick.ids.last().copied().map(row));
            self.ui.memory_mut(|memory| match next {
                Some(next) => memory.request_focus(next),
                None => memory.surrender_focus(left),
            });
        }
        self.intents.push(Intent::Choose(pick));
    }

    fn draw(&mut self) {
        let pointer = self.ui.input(|input| input.pointer.hover_pos());
        let locked = self.state.locked;
        if let Some(hint) = self.placement.hint {
            patmos_kit::paint_text(
                self.ui,
                hint,
                &self.tr.t("run-empty"),
                self.metrics.font(patmos_kit::TextRole::Body),
                self.ui.theme().text.muted,
                Align2::CENTER_CENTER,
            );
        }
        if let Some(first) = self.placement.first {
            self.first_song(first);
        }
        self.sections_head();
        for index in 0..self.state.rows.len() {
            self.row(index, pointer);
        }
        let mut section = None;
        for (index, row) in self.state.rows.iter().enumerate() {
            if row.kind == Kind::Section {
                section = Some(row);
            }
            if let (Some(add), Some(owner)) = (
                self.placement.get(index).and_then(|placed| placed.add),
                section,
            ) {
                self.add_row(add, Some(owner.id), owner.special);
            }
        }
        if let Some(loose) = self.placement.loose {
            self.add_row(loose, None, false);
        }
        if let Some(from) = self.dragging {
            self.drag_feedback(from, pointer);
        }
        if locked {
            *self.next_drag = None;
        }
    }

    fn row(&mut self, index: usize, pointer: Option<Pos2>) {
        let state = self.state;
        let row = &state.rows[index];
        let Some(&placed) = self.placement.get(index) else {
            return;
        };
        let section = row.kind == Kind::Section;
        let metrics = self.metrics;
        let editable = self.enabled && !self.state.locked;
        let id = self.ui.scope_id().with(("run-row", row.id));
        // An item is pressed and focused. A header only takes the right click that opens its
        // menu, and in Montar the drag; its caret and its name are their own widgets.
        // In Montar the whole row is dragged to move it; a press without a move is a click.
        let sense = if editable && !section {
            Sense::click_and_drag()
        } else if self.enabled && !section {
            Sense::click()
        } else if editable {
            // Ctrl/Cmd and Shift choose a header too, and the keys then act on it.
            Sense::click_and_drag()
        } else if self.enabled {
            // The arrows pass through it, and Enter folds it.
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = self.ui.interact(placed.row, id, sense);
        if self.enabled {
            let at = self.visible[..index].iter().filter(|shown| **shown).count();
            arrows::row(arrows_id(), at, 1, &response);
        }
        let enter = self.enabled && arrows::enter_pressed(&response);
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, self.enabled, row.title));
        let inside = |rect: Rect| {
            self.enabled
                && self.dragging.is_none()
                && pointer
                    .is_some_and(|pos| self.ui.clip_rect().contains(pos) && rect.contains(pos))
        };
        let hovered = inside(placed.row);
        let montar = !self.state.locked;
        let parts = row_parts(
            placed.row,
            section && !row.special,
            montar,
            section,
            metrics,
        );
        let moves = montar.then(|| Moves {
            up: step_visible(self.visible, index, true),
            down: step_visible(self.visible, index, false),
        });

        // Face. A row is flat on the column. Only the live item, the selection and a hover
        // take a fill, and only the live item and the selection take a stroke. Live wins over
        // the selection: a thicker warm outline. The rectangle is the one `place` gave this row.
        let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
        let theme = self.ui.theme();
        let live = !section && shows_live(row);
        // Several chosen: only those are blue, so what Remover takes is plain to see.
        let several = !self.state.locked && self.state.pick.ids.len() > 1;
        let chosen = several && self.state.pick.ids.contains(&row.id);
        let blue = chosen || (!several && row.selected);
        let (fill, border) = if live {
            (
                Some(theme.surface.card),
                Some(Stroke::new(metrics.px(LIVE_STROKE), theme.emphasis)),
            )
        } else if blue {
            (
                Some(theme.surface.card),
                Some(Stroke::new(1.0, theme.accent.base)),
            )
        } else if hovered {
            (Some(theme.surface.hover), None)
        } else {
            (None, None)
        };
        let faded = self.dragging == Some(row.id)
            || (chosen && self.dragging.is_some_and(|id| self.many(id).is_some()));
        let painter = self.ui.painter();
        if fill.is_some() || border.is_some() {
            painter.rect(
                placed.row,
                radius,
                fill.unwrap_or(Color32::TRANSPARENT),
                border.unwrap_or(Stroke::NONE),
                StrokeKind::Inside,
            );
        }
        if live && chosen {
            // Inside the amber outline, which stays.
            painter.rect_stroke(
                placed.row.shrink(metrics.px(LIVE_STROKE)),
                radius,
                Stroke::new(1.0, theme.accent.base),
                StrokeKind::Inside,
            );
        }
        if response.has_focus() {
            painter.rect_stroke(
                placed.row,
                radius,
                Stroke::new(
                    metrics.px(patmos_kit::size::FOCUS_RING),
                    self.ui.theme().accent.base,
                ),
                StrokeKind::Inside,
            );
        }
        let ink = if faded {
            self.ui.theme().text.disabled
        } else {
            self.ui.theme().text.primary
        };

        // The caret or the tile starts the row, in both modes.
        let mut left = placed.row.left() + metrics.space(space::SM);
        if section {
            let caret = self.caret(index, row, placed.row, left, id);
            left = caret.right() + metrics.space(space::XXS);
        } else {
            let side = metrics
                .px(RUN_TILE)
                .min(placed.row.height() - metrics.space(space::XS));
            let tile = Rect::from_min_size(
                Pos2::new(left, placed.row.center().y - side * 0.5),
                Vec2::splat(side),
            );
            // Every kind shares one grey tile. The live item's tile is filled warm.
            let theme = self.ui.theme();
            let (well, icon) = if live && self.state.projection {
                (theme.emphasis, theme.surface.bg)
            } else {
                (theme.surface.control, theme.text.soft)
            };
            self.ui.painter().rect_filled(
                tile,
                CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
                well,
            );
            kind_icon(
                self.ui.painter(),
                Rect::from_center_size(tile.center(), Vec2::splat(metrics.px(RUN_KIND_W))),
                row.kind,
                icon,
                metrics,
            );
            left = tile.right() + metrics.space(space::SM);
        }

        // Right edge of the title. The autoplay mark, the live dot, the "+" and the "⋯"
        // keep their own slots, shown or not.
        let mut right = parts
            .plus
            .or(parts.dots)
            .map_or(placed.row.right(), |slot| slot.left())
            - metrics.space(space::XS);
        if let Some(auto) = row.auto {
            let font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size()));
            let mark = self.tr.t("run-auto-mark");
            let width = self
                .ui
                .painter()
                .layout_no_wrap(mark.clone(), font.clone(), theme.emphasis)
                .size()
                .x;
            let slot = Rect::from_min_max(
                Pos2::new(right - width, placed.row.top()),
                Pos2::new(right, placed.row.bottom()),
            );
            if auto.running {
                patmos_kit::paint_text(
                    self.ui,
                    slot,
                    &mark,
                    font,
                    theme.emphasis,
                    Align2::RIGHT_CENTER,
                );
            }
            right = slot.left() - metrics.space(space::XS);
        }
        if section {
            let dot_r = metrics.px(LIVE_DOT);
            let dot = Pos2::new(right - dot_r, placed.row.center().y);
            if self.folded[index] && holds_live(self.state.rows, index) {
                self.ui.painter().circle_filled(dot, dot_r, theme.emphasis);
            }
            right = dot.x - dot_r - metrics.space(space::XS);
        }
        if let Some(reason) = self.state.ready.reason(row.id) {
            let slot = Rect::from_min_max(
                Pos2::new(right - patmos_kit::icon_size(metrics), placed.row.top()),
                Pos2::new(right, placed.row.bottom()),
            );
            patmos_kit::paint_icon(self.ui, slot, Icon::Warning, metrics, theme.black_text);
            // Only hovers, so the click still reaches the row.
            let _ = self
                .ui
                .interact(slot, id.with("problem"), Sense::hover())
                .tooltip(reason);
            right = slot.left() - metrics.space(space::XS);
        }
        let title = Rect::from_min_max(
            Pos2::new(left, placed.row.top()),
            Pos2::new(right.max(left), placed.row.bottom()),
        );
        let mut on_name = false;
        if section {
            on_name = self.section_name(index, title, id, editable);
        } else {
            patmos_kit::paint_text(
                self.ui,
                title,
                row.title,
                metrics.font(patmos_kit::TextRole::Body),
                ink,
                Align2::LEFT_CENTER,
            );
        }

        // Select. With Ctrl/Cmd or Shift a click chooses rows and opens nothing.
        let modifiers = self.ui.input(|input| input.modifiers);
        let choosing = modifiers.command || modifiers.shift;
        if enter && section {
            *self.toggled = Some(row.id);
            self.ui.ctx().request_repaint();
        } else if self.enabled && (choosing || section) && response.clicked() {
            if editable && choosing {
                response.request_focus();
                self.choose(if modifiers.shift {
                    Gesture::Range(row.id)
                } else {
                    Gesture::Toggle(row.id)
                });
            } else if several {
                self.choose(Gesture::Click(row.id));
            } else if section && !choosing {
                // A plain click on the whole header folds it. "+" and "⋯" keep their own clicks.
                let on_plus = parts.plus.is_some_and(|plus| {
                    response
                        .interact_pointer_pos()
                        .is_some_and(|pos| plus.contains(pos))
                });
                let on_dots = parts.dots.is_some_and(|dots| {
                    response
                        .interact_pointer_pos()
                        .is_some_and(|pos| dots.contains(pos))
                });
                if !on_plus && !on_dots {
                    *self.toggled = Some(row.id);
                    self.ui.ctx().request_repaint();
                }
            }
        } else if self.enabled && !section && response.clicked() {
            // A click leaves the keyboard on the row: Delete and Ctrl/Cmd with an arrow act on it.
            response.request_focus();
            self.intents.push(Intent::Select {
                id: row.id,
                double: enter || response.double_clicked(),
            });
        }
        let mut autoplay = false;
        if self.enabled {
            self.keyboard(index, &response);
            autoplay = self.menu(index, &response, on_name, None, moves);
        }

        // The "+" of a folded section, beside the "⋯". Open: not drawn, the room stays.
        // Locked: not offered. The announcements section opens its tab, as its "Adicionar" does.
        if let Some(plus) = parts.plus
            && self.folded[index]
            && montar
        {
            let tip = self.tr.t("run-section-add");
            let usable = self.enabled;
            let button = patmos_kit::IconButton::new(patmos_kit::Icon::Plus, &tip)
                .variant(patmos_kit::Variant::Ghost)
                .size(patmos_kit::Size::Sm)
                .enabled(usable);
            let (pressed, _) = place_button(self.ui, metrics, plus, id.with("plus"), button);
            if usable && pressed {
                if row.special {
                    self.intents.push(Intent::OpenAnnouncements);
                } else {
                    egui::Popup::toggle_id(self.ui.ctx(), id.with("plus-menu"));
                }
            }
            if usable && !row.special {
                self.plus_menu(plus, id, row.id);
            }
        }

        // The "⋯" is drawn last, so it wins the pointer.
        if let Some(dots) = parts.dots {
            let running = row.auto.is_some_and(|auto| auto.running);
            let usable = self.enabled && (montar || row.auto.is_some());
            let tip = self.tr.t(if running {
                "run-section-menu-auto"
            } else if section {
                "run-section-menu"
            } else {
                "run-row-menu"
            });
            let open = egui::Popup::is_id_open(self.ui.ctx(), id.with("row-menu"));
            let button = patmos_kit::IconButton::new(patmos_kit::Icon::Dots, &tip)
                .variant(patmos_kit::Variant::Ghost)
                .size(patmos_kit::Size::Sm)
                .on(open)
                .warm(running)
                .enabled(usable);
            let busy = self.tr.t("why-busy");
            let button = button.why(&busy);
            let (pressed, _) = place_button(self.ui, metrics, dots, id.with("dots"), button);
            if usable {
                autoplay |= self.menu(index, &response, false, Some((dots, pressed)), moves);
                if let Some(auto) = row.auto {
                    self.auto_popup(row.id, auto, dots, id, autoplay);
                }
            }
        }
        if editable {
            if response.drag_started() {
                *self.next_drag = Some(row.id);
            }
            if self.dragging == Some(row.id) {
                self.ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if response.drag_stopped() && self.dragging == Some(row.id) {
                if let Some(pos) = self.ui.input(|input| input.pointer.interact_pos()) {
                    let at = drop_at(
                        &self.placement.rows,
                        self.sections,
                        self.drags_header(index),
                        pos,
                    );
                    if let Some(chosen) = self.many(row.id) {
                        let chosen = many::whole(self.state.rows, chosen);
                        let order = many::dropped(&self.ids(), self.sections, &chosen, at);
                        self.intents.extend(order.map(Intent::Order));
                    } else if let Some(to) = drop_index(self.sections, index, at) {
                        self.intents.push(Intent::MoveTo { id: row.id, to });
                    }
                }
                *self.next_drag = None;
            }
        }
    }

    /// Whether what a drag of this row moves has a section header in it.
    fn drags_header(&self, index: usize) -> bool {
        let rows = self.state.rows;
        match self.many(rows[index].id) {
            Some(chosen) => rows
                .iter()
                .any(|row| row.kind == Kind::Section && chosen.contains(&row.id)),
            None => self.sections[index],
        }
    }

    /// The caret at the left of a section's header, in a fixed square: it reads open or folded by
    /// its glyph and colour alone. Pressing it folds the section. Returns its rectangle.
    fn caret(&mut self, index: usize, row: &Row<'_>, face: Rect, left: f32, id: Id) -> Rect {
        let metrics = self.metrics;
        let side = metrics.px(patmos_kit::size::CONTROL_SM).min(face.height());
        let rect = Rect::from_min_size(
            Pos2::new(left, face.center().y - side * 0.5),
            Vec2::splat(side),
        );
        let response = self.ui.interact(
            rect,
            id.with("caret"),
            if self.enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, self.enabled, row.title));
        let hot = self.enabled && (response.hovered() || response.has_focus());
        let (icon, ink) = (
            if self.folded[index] {
                patmos_kit::Icon::CaretRight
            } else {
                patmos_kit::Icon::CaretDown
            },
            if hot {
                self.ui.theme().text.primary
            } else {
                self.ui.theme().text.soft
            },
        );
        patmos_kit::paint_icon(self.ui, rect, icon, metrics, ink);
        if response.has_focus() {
            self.ui.painter().rect_stroke(
                rect,
                CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
                Stroke::new(
                    metrics.px(patmos_kit::size::FOCUS_RING),
                    self.ui.theme().accent.base,
                ),
                StrokeKind::Inside,
            );
        }
        if self.enabled && response.clicked() {
            *self.toggled = Some(row.id);
            // The rows move on the next pass: ask for it now.
            self.ui.ctx().request_repaint();
        }
        rect
    }

    /// The section's autoplay menu, in the place of the "⋯" it was picked from.
    fn auto_popup(&mut self, rid: i64, auto: AutoMenu, rect: Rect, id: Id, open: bool) {
        let metrics = self.metrics;
        let tr = self.tr;
        let popup_id = id.with("auto-menu");
        #[cfg(test)]
        self.ui
            .data_mut(|data| data.insert_temp(auto_menu_probe(rid), popup_id));
        let mut picked: Vec<Intent> = Vec::new();
        patmos_kit::Menu::new(RUN_AUTO_MENU_W).show(
            egui::Popup::new(popup_id, self.ui.ctx().clone(), rect, self.ui.layer_id())
                .open_memory(open.then_some(egui::SetOpenCommand::Bool(true)))
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            metrics,
            &self.ui.theme(),
            |body| {
                picked = auto_menu(body, metrics, tr, rid, auto);
            },
        );
        self.intents.extend(picked);
    }

    /// Draws the name, or its editor. `true` when the name took a right click, which the row's
    /// menu answers: the name lies over the row.
    fn section_name(&mut self, index: usize, rect: Rect, id: Id, editable: bool) -> bool {
        let state = self.state;
        let row = &state.rows[index];
        let metrics = self.metrics;
        let label_font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size()));
        let edit_key = id.with("editing");
        let mut editing: bool = self
            .ui
            .data(|data| data.get_temp(edit_key))
            .unwrap_or(false);
        // The section just created opens its name on this frame, with the whole name selected,
        // and so does Renomear in its menu. A double click does nothing more than two clicks.
        // A later frame does not take focus again.
        let menu_arm = self
            .ui
            .data_mut(|data| data.remove_temp::<bool>(id.with("name-arm")))
            .unwrap_or(false);
        let arm = state.name_edit == Some(row.id) || (editable && menu_arm);
        // The section just made: Esc takes it away again.
        let new_key = id.with("name-new");
        if state.name_edit == Some(row.id) {
            self.ui.data_mut(|data| data.insert_temp(new_key, true));
        }
        let take_focus = arm;
        if arm {
            editing = true;
        }
        if !editable || !editing {
            let name = row.title.to_uppercase();
            let mut room = rect;
            if row.fixed {
                let gap = metrics.space(space::XS);
                let pin = patmos_kit::icon_size(metrics);
                room.max.x = (rect.right() - pin - gap).max(rect.left());
                let written = self
                    .ui
                    .painter()
                    .layout_no_wrap(name.clone(), label_font.clone(), self.ui.theme().text.step)
                    .size()
                    .x;
                let left = rect.left() + written.min(room.width()) + gap;
                let slot =
                    Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(pin, rect.height()));
                patmos_kit::paint_icon(
                    self.ui,
                    slot,
                    Icon::PushPin,
                    metrics,
                    self.ui.theme().text.soft,
                );
                // Only hovers, so the click still reaches the row.
                let tip = self.tr.t("run-section-fixed");
                let _ = self
                    .ui
                    .interact(slot, id.with("pin"), Sense::hover())
                    .tooltip(tip);
            }
            patmos_kit::paint_text(
                self.ui,
                room,
                &name,
                label_font,
                self.ui.theme().text.step,
                Align2::LEFT_CENTER,
            );
            if !editable || self.dragging.is_some() {
                return false;
            }
            let hit = self.ui.interact(rect, id.with("name-hit"), Sense::click());
            patmos_kit::name_button(&hit, name.as_str());
            let modifiers = self.ui.input(|input| input.modifiers);
            if hit.clicked() && (modifiers.command || modifiers.shift) {
                self.ui.memory_mut(|memory| memory.request_focus(id));
                self.choose(if modifiers.shift {
                    Gesture::Range(row.id)
                } else {
                    Gesture::Toggle(row.id)
                });
                return false;
            }
            if hit.clicked() {
                *self.toggled = Some(row.id);
                self.ui.ctx().request_repaint();
            }
            return hit.secondary_clicked();
        }
        let key = id.with("name");
        let mut draft: String = self
            .ui
            .data(|data| data.get_temp::<String>(key))
            .unwrap_or_else(|| row.title.to_owned());
        let edit_rect = rect.shrink2(Vec2::new(0.0, metrics.space(space::XXS)));
        let (_, response) = self
            .ui
            .push_id(id.with("name-edit"), |ui| {
                patmos_kit::edit_raw(
                    ui,
                    metrics,
                    edit_rect,
                    patmos_kit::TextInput {
                        text: &mut draft,
                        hint: "",
                        enabled: true,
                        on: false,
                        width: edit_rect.width() / metrics.scale,
                        password: false,
                        number: false,
                        focus: take_focus,
                        select_all: arm,
                        invalid: false,
                    },
                )
            })
            .inner;
        response.widget_info(|| {
            egui::WidgetInfo::text_edit(
                true,
                row.title,
                draft.clone(),
                self.tr.t("run-section-name"),
            )
        });
        // egui takes the focus away on Escape before this runs, so both are looked at.
        if (response.has_focus() || response.lost_focus())
            && self.ui.input(|input| input.key_pressed(Key::Escape))
        {
            self.ui.data_mut(|data| {
                data.remove::<String>(key);
                data.insert_temp(edit_key, false);
            });
            response.surrender_focus();
            if self
                .ui
                .data_mut(|data| data.remove_temp::<bool>(new_key))
                .is_some()
            {
                self.intents.push(Intent::CancelSection(row.id));
            }
            return false;
        }
        if response.lost_focus() {
            self.ui.data_mut(|data| data.remove_temp::<bool>(new_key));
            let name = draft.trim().to_owned();
            if !name.is_empty() && name != row.title {
                self.intents
                    .push(Intent::RenameSection { id: row.id, name });
            }
            self.ui.data_mut(|data| {
                data.remove::<String>(key);
                data.insert_temp(edit_key, false);
            });
        } else if response.has_focus() || draft != row.title {
            let focused = response.has_focus();
            self.ui.data_mut(|data| data.insert_temp(edit_key, focused));
            self.ui.data_mut(|data| data.insert_temp(key, draft));
        } else {
            self.ui.data_mut(|data| {
                data.remove::<String>(key);
                data.insert_temp(edit_key, false);
            });
        }
        false
    }

    /// The row has the focus: Delete removes it and Ctrl/Cmd with an arrow moves it, or all the
    /// chosen rows when it is one of several. Ctrl/Cmd+A chooses every row that shows.
    fn keyboard(&mut self, index: usize, response: &egui::Response) {
        if !response.has_focus() || self.state.locked {
            return;
        }
        let state = self.state;
        let row = &state.rows[index];
        let (delete, up, down) = self.ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Delete),
                input.consume_key(Modifiers::COMMAND, Key::ArrowUp),
                input.consume_key(Modifiers::COMMAND, Key::ArrowDown),
            )
        });
        if self
            .ui
            .input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::A))
        {
            self.choose(Gesture::All);
            return;
        }
        // Several chosen: the keys take what is blue, whichever row has the focus.
        if state.pick.ids.len() > 1 {
            let chosen = state.pick.ids.clone();
            for (pressed, up) in [(up, true), (down, false)] {
                if pressed {
                    let order = self.stepped(&chosen, up);
                    self.intents.extend(order.map(Intent::Order));
                }
            }
            if delete {
                self.intents.push(Intent::RemoveMany(chosen));
            }
            return;
        }
        if delete {
            self.intents.push(Intent::Remove(row.id));
        }
        if up && let Some(to) = step_visible(self.visible, index, true) {
            self.intents.push(Intent::MoveTo { id: row.id, to });
        }
        if down && let Some(to) = step_visible(self.visible, index, false) {
            self.intents.push(Intent::MoveTo { id: row.id, to });
        }
    }

    /// The row's menu. With `dots` it is the menu of the "⋯" at that rectangle (pressed this
    /// frame or not); without, the right click (or the Menu key on a focused row). Both list the
    /// same entries. `true` when "Autoplay da seção" was picked.
    fn menu(
        &mut self,
        index: usize,
        response: &egui::Response,
        on_name: bool,
        dots: Option<(Rect, bool)>,
        moves: Option<Moves>,
    ) -> bool {
        let state = self.state;
        let row = &state.rows[index];
        if self.enabled
            && dots.is_none()
            && (on_name || response.secondary_clicked())
            && self.state.pick.ids.len() > 1
            && self.many(row.id).is_none()
        {
            // The menu is this row's alone, so the others are let go.
            self.intents.push(Intent::Choose(Pick::default()));
        }
        let chosen: Option<Vec<i64>> = self.many(row.id).map(<[i64]>::to_vec);
        let steps = chosen.as_ref().map(|chosen| {
            let steps = [true, false].map(|up| self.stepped(chosen, up));
            let remove = self.tr.t_count("run-row-remove-many", chosen.len());
            (steps, remove)
        });
        let list = if let Some(([up, down], remove)) = &steps {
            many_entries(up.is_some(), down.is_some(), remove)
        } else if row.kind == Kind::Section {
            section_entries(row.auto.is_some(), row.fixed, moves)
        } else {
            entries(row.kind, &row.menu, moves)
        };
        if list.is_empty() {
            return false;
        }
        let popup = match dots {
            Some((rect, pressed)) => egui::Popup::new(
                response.id.with("row-menu"),
                self.ui.ctx().clone(),
                rect,
                self.ui.layer_id(),
            )
            .open_memory(pressed.then_some(egui::SetOpenCommand::Toggle))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            None => {
                let open = if on_name
                    || response.secondary_clicked()
                    || (response.has_focus() && self.ui.input(|input| input.key_pressed(Key::Menu)))
                {
                    Some(egui::SetOpenCommand::Bool(true))
                } else if response.clicked() {
                    Some(egui::SetOpenCommand::Bool(false))
                } else {
                    None
                };
                egui::Popup::context_menu(response).open_memory(open)
            }
        };
        #[cfg(feature = "design")]
        let popup = if shown_menu(self.ui.ctx()) == Some(ShownMenu::Row(row.id)) {
            popup.open_memory(Some(egui::SetOpenCommand::Bool(true)))
        } else {
            popup
        };
        let metrics = self.metrics;
        let tr = self.tr;
        let mut picked: Option<MenuAction> = None;
        let mut placed: Vec<(MenuAction, Rect)> = Vec::new();
        patmos_kit::Menu::new(ITEM_MENU_W).show(popup, metrics, &self.ui.theme(), |body| {
            picked = show_entries(body, tr, &list, &mut placed);
        });
        #[cfg(test)]
        if !placed.is_empty() {
            self.ui
                .data_mut(|data| data.insert_temp(row_menu_probe(), placed));
        }
        match picked.map(|action| (action, action.intent(row.id))) {
            Some((_, Some(intent))) => self.intents.push(intent),
            Some((MenuAction::StepMany(up), None)) => {
                let order = steps.and_then(|([above, below], _)| if up { above } else { below });
                self.intents.extend(order.map(Intent::Order));
            }
            Some((MenuAction::RemoveMany, None)) => {
                self.intents.extend(chosen.map(Intent::RemoveMany));
            }
            Some((MenuAction::RenameSection, None)) => {
                // The name opens on the next pass, focused with the whole name selected.
                let name = response.id.with("name-arm");
                self.ui.data_mut(|data| data.insert_temp(name, true));
                self.ui.ctx().request_repaint();
            }
            _ => {}
        }
        picked == Some(MenuAction::Autoplay)
    }

    /// The dashed "Adicionar" row of a section (`section`), or of a run order with no section
    /// (`None`). It opens Música, Mídia, Slide and Seção under it; in the announcements section
    /// (`special`) it opens Biblioteca on the Anúncios tab instead.
    /// The small header above the first section: "Seções" and "+ Seção". Locked: the word stays
    /// and the button is not offered.
    fn sections_head(&mut self) {
        let rect = self.placement.sections;
        let metrics = self.metrics;
        let add_w = metrics.px(RUN_HEAD_ADD_W).min(rect.width());
        let add = Rect::from_min_size(
            Pos2::new(rect.right() - add_w, rect.top()),
            Vec2::new(add_w, rect.height()),
        );
        let title = Rect::from_min_max(
            Pos2::new(rect.left() + metrics.space(space::SM), rect.top()),
            Pos2::new(
                (add.left() - metrics.space(space::XS)).max(rect.left()),
                rect.bottom(),
            ),
        );
        patmos_kit::paint_text(
            self.ui,
            title,
            &self.tr.t("run-sections"),
            metrics.strong(patmos_kit::TextRole::Small),
            self.ui.theme().text.soft,
            Align2::LEFT_CENTER,
        );
        if self.state.locked {
            return;
        }
        let label = self.tr.t("run-sections-add");
        let mut child = patmos_kit::place(self.ui, add, "run-sections-add");
        let pressed = Button::new(&label)
            .variant(Variant::Secondary)
            .size(patmos_kit::Size::Sm)
            .icon(Icon::Plus)
            .width(Width::Fixed(add_w / metrics.scale))
            .enabled(self.enabled)
            .show(&mut child, metrics, "run-sections-add")
            .intent
            .is_some();
        if pressed {
            self.intents.push(Intent::NewSection { after: None });
        }
    }

    /// The same entries as "Adicionar", opened from the "+" of a folded section.
    fn plus_menu(&mut self, rect: Rect, id: Id, section: i64) {
        let menu_id = id.with("plus-menu");
        if !egui::Popup::is_id_open(self.ui.ctx(), menu_id) {
            return;
        }
        let metrics = self.metrics;
        let tr = self.tr;
        let missing = self.state.missing;
        let theme = self.ui.theme();
        let mut picked = None;
        patmos_kit::Menu::new(RUN_ADD_MENU_W).show(
            egui::Popup::new(menu_id, self.ui.ctx().clone(), rect, self.ui.layer_id())
                .open_memory(None)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            metrics,
            &theme,
            |body| {
                for (library, key) in [
                    (Library::Songs, "run-add-song"),
                    (Library::Media, "run-add-media"),
                    (Library::Slides, "run-add-slide"),
                ] {
                    if body.item(&tr.t(key)).show().intent.is_some() {
                        picked = Some(Intent::Add {
                            section: Some(section),
                            library,
                        });
                        body.close();
                    }
                }
                let new = body.item(&tr.t("run-add-section")).separator(true).show();
                if new.intent.is_some() {
                    picked = Some(Intent::NewSection {
                        after: Some(section),
                    });
                    body.close();
                }
                missing_entries(body, tr, missing, &mut picked);
            },
        );
        self.intents.extend(picked);
    }

    /// "Adicionar música", while the run order is empty: the songs of the library.
    fn first_song(&mut self, rect: Rect) {
        let mut child = patmos_kit::place(self.ui, rect, "run-first-song");
        let busy = self.tr.t("why-busy");
        let pressed = Button::new(&self.tr.t("run-first-song"))
            .variant(Variant::Secondary)
            .icon(Icon::Plus)
            .width(Width::Fixed(rect.width() / self.metrics.scale))
            .enabled(self.enabled)
            .why(&busy)
            .show(&mut child, self.metrics, "run-first-song")
            .intent
            .is_some();
        if pressed {
            self.intents.push(Intent::Add {
                section: None,
                library: Library::Songs,
            });
        }
    }

    fn add_row(&mut self, rect: Rect, section: Option<i64>, special: bool) {
        let metrics = self.metrics;
        let label = self.tr.t("run-add");
        let id = self.ui.scope_id().with(("run-add-row", section));
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = self.ui.interact(rect, id, sense);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, self.enabled, label.clone())
        });
        let response = if self.enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        let theme = self.ui.theme();
        let menu_id = id.with("menu");
        #[cfg(feature = "design")]
        if section.is_some_and(|id| shown_menu(self.ui.ctx()) == Some(ShownMenu::Add(id))) {
            egui::Popup::open_id(self.ui.ctx(), menu_id);
        }
        let open = egui::Popup::is_id_open(self.ui.ctx(), menu_id);
        let hot = self.enabled && (response.hovered() || response.has_focus() || open);
        let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
        let painter = self.ui.painter();
        if hot {
            painter.rect_filled(rect, radius, theme.surface.hover);
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(metrics.px(patmos_kit::size::FOCUS_RING), theme.accent.base),
                StrokeKind::Inside,
            );
        } else {
            let stroke = Stroke::new(1.0, theme.border.control);
            let edge = rect.shrink(0.5);
            for side in [
                [edge.left_top(), edge.right_top()],
                [edge.right_top(), edge.right_bottom()],
                [edge.right_bottom(), edge.left_bottom()],
                [edge.left_bottom(), edge.left_top()],
            ] {
                painter.extend(Shape::dashed_line(
                    &side,
                    stroke,
                    metrics.px(RUN_DASH),
                    metrics.space(space::XXS),
                ));
            }
        }
        let ink = if self.enabled {
            theme.text.soft
        } else {
            theme.text.disabled
        };
        let icon = Rect::from_min_size(
            Pos2::new(rect.left() + metrics.space(space::SM), rect.top()),
            Vec2::new(metrics.px(RUN_TILE), rect.height()),
        );
        patmos_kit::paint_icon(
            self.ui,
            Rect::from_center_size(icon.center(), Vec2::splat(metrics.px(RUN_KIND_W))),
            patmos_kit::Icon::Plus,
            metrics,
            ink,
        );
        let text = Rect::from_min_max(
            Pos2::new(icon.right() + metrics.space(space::SM), rect.top()),
            rect.right_bottom(),
        );
        patmos_kit::paint_text(
            self.ui,
            text,
            &label,
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            ink,
            Align2::LEFT_CENTER,
        );
        if !self.enabled {
            return;
        }
        if special {
            if response.clicked() {
                self.intents.push(Intent::OpenAnnouncements);
            }
            return;
        }
        let tr = self.tr;
        let missing = self.state.missing;
        let mut picked = None;
        patmos_kit::Menu::new(RUN_ADD_MENU_W).show(
            egui::Popup::new(menu_id, self.ui.ctx().clone(), rect, self.ui.layer_id())
                .open_memory(response.clicked().then_some(egui::SetOpenCommand::Toggle))
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            metrics,
            &theme,
            |body| {
                for (library, key) in [
                    (Library::Songs, "run-add-song"),
                    (Library::Media, "run-add-media"),
                    (Library::Slides, "run-add-slide"),
                ] {
                    if body.item(&tr.t(key)).show().intent.is_some() {
                        picked = Some(Intent::Add { section, library });
                        body.close();
                    }
                }
                let new = body.item(&tr.t("run-add-section")).separator(true).show();
                if new.intent.is_some() {
                    picked = Some(Intent::NewSection { after: section });
                    body.close();
                }
                missing_entries(body, tr, missing, &mut picked);
            },
        );
        self.intents.extend(picked);
    }

    /// While a row is dragged: a line where it would land. Entering a section draws that line
    /// under the header, indented. The list scrolls when the pointer is near its edge.
    fn drag_feedback(&mut self, from: i64, pointer: Option<Pos2>) {
        let Some(pos) = pointer else { return };
        let Some(index) = self.state.rows.iter().position(|row| row.id == from) else {
            *self.next_drag = None;
            return;
        };
        let metrics = self.metrics;
        let dragged_section = self.drags_header(index);
        let at = drop_at(&self.placement.rows, self.sections, dragged_section, pos);
        let moves = match self.many(from) {
            Some(chosen) => many::dropped(&self.ids(), self.sections, chosen, at).is_some(),
            None => drop_index(self.sections, index, at).is_some(),
        };
        let stroke = Stroke::new(
            metrics.px(patmos_kit::size::FOCUS_RING),
            if moves {
                self.ui.theme().accent.base
            } else {
                self.ui.theme().text.disabled
            },
        );
        match at {
            DropAt::Into(header) => {
                let Some(placed) = self.placement.get(header) else {
                    return;
                };
                let line = super::drop_slot::landing_rect(super::drop_slot::Slot::IntoHeader {
                    header: placed.row,
                    indent: metrics.px(RUN_INDENT),
                    gap: metrics.px(RUN_ROW_GAP),
                });
                self.ui
                    .painter()
                    .line_segment([line.left_top(), line.right_top()], stroke);
            }
            DropAt::Before(target) => {
                let Some(placed) = self.placement.get(target) else {
                    return;
                };
                let row = placed.row;
                let y = row.top() - metrics.px(RUN_ROW_GAP) * 0.5;
                self.ui.painter().line_segment(
                    [Pos2::new(row.left(), y), Pos2::new(row.right(), y)],
                    stroke,
                );
            }
            DropAt::End => {
                if let Some(last) = self.placement.rows.last() {
                    let y = last.add.unwrap_or(last.row).bottom() + metrics.px(RUN_ROW_GAP) * 0.5;
                    self.ui.painter().line_segment(
                        [
                            Pos2::new(last.row.left(), y),
                            Pos2::new(last.row.right(), y),
                        ],
                        stroke,
                    );
                }
            }
        }
        let edge = metrics.px(RUN_DRAG_SCROLL_EDGE);
        let clip = self.ui.clip_rect();
        let speed = metrics.px(RUN_DRAG_SCROLL_SPEED);
        if pos.y < clip.top() + edge {
            self.ui.scroll_with_delta(Vec2::new(0.0, speed));
        } else if pos.y > clip.bottom() - edge {
            self.ui.scroll_with_delta(Vec2::new(0.0, -speed));
        }
        self.ui.ctx().request_repaint();
    }
}

/// A small muted line of text inside the menu.
fn note(ui: &mut egui::Ui, metrics: Metrics, text: String) {
    ui.set_max_width(metrics.px(RUN_AUTO_MENU_W));
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(metrics.font(patmos_kit::TextRole::Small))
                .color(ui.theme().text.muted),
        )
        .wrap(),
    );
}

/// What the autoplay menu holds. Returns what the operator chose.
fn auto_menu(
    body: &mut patmos_kit::MenuBody<'_>,
    metrics: Metrics,
    tr: &Tr,
    id: i64,
    auto: AutoMenu,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let width = RUN_AUTO_MENU_W;
    body.heading(&tr.t("auto-title"));
    body.custom(|ui| {
        note(
            ui,
            metrics,
            tr.t_args("auto-count", &[("n", auto.steps.to_string())]),
        );
    });

    body.heading(&tr.t("auto-secs"));
    let presets = AUTO_SECS_PRESETS;
    let labels: Vec<String> = presets
        .iter()
        .map(|secs| tr.t_args("auto-secs-value", &[("seconds", secs.to_string())]))
        .collect();
    let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let chosen = presets.iter().position(|secs| *secs == auto.secs);
    let grid_w = width - RUN_AUTO_NUMBER_W - patmos_kit::space::XS;
    let mut custom_intent = None;
    body.custom(|ui| {
        ui.horizontal(|ui| {
            let grid = patmos_kit::choice_grid(
                ui,
                metrics,
                ("auto-secs", id),
                patmos_kit::ChoiceGrid {
                    labels: &label_refs,
                    selected: chosen,
                    columns: label_refs.len(),
                    enabled: true,
                    item_enabled: &[],
                    width: grid_w,
                },
            );
            if let Some(patmos_kit::ChoiceIntent::Choose(index)) = grid.intent {
                intents.push(Intent::AutoSecs {
                    id,
                    secs: presets[index],
                });
            }
            ui.add_space(metrics.px(patmos_kit::space::XS));
            let key = ui.scope_id().with(("auto-secs-text", id));
            let mut text: String = ui
                .data(|data| data.get_temp(key))
                .unwrap_or_else(|| auto.secs.to_string());
            let field = patmos_kit::captioned(ui, &tr.t("auto-secs"), |ui| {
                patmos_kit::text_input(
                    ui,
                    metrics,
                    ("auto-secs-number", id),
                    patmos_kit::TextInput {
                        text: &mut text,
                        hint: "",
                        enabled: true,
                        on: chosen.is_none(),
                        width: RUN_AUTO_NUMBER_W,
                        password: false,
                        number: false,
                        focus: false,
                        select_all: false,
                        invalid: false,
                    },
                )
            });
            match field.intent {
                Some(patmos_kit::TextIntent::Changed) => {
                    ui.data_mut(|data| data.insert_temp(key, text));
                }
                Some(patmos_kit::TextIntent::Committed) => {
                    custom_intent = super::announcements::parse_secs(&text);
                    ui.data_mut(|data| data.remove::<String>(key));
                }
                None => {}
            }
        });
    });
    if let Some(secs) = custom_intent {
        intents.push(Intent::AutoSecs { id, secs });
    }

    body.heading(&tr.t("auto-end"));
    let ends = [tr.t("auto-once"), tr.t("auto-loop")];
    let end_refs: Vec<&str> = ends.iter().map(String::as_str).collect();
    body.custom(|ui| {
        let grid = patmos_kit::choice_grid(
            ui,
            metrics,
            ("auto-end", id),
            patmos_kit::ChoiceGrid {
                labels: &end_refs,
                selected: Some(usize::from(auto.looping)),
                columns: 2,
                enabled: true,
                item_enabled: &[],
                width,
            },
        );
        if let Some(patmos_kit::ChoiceIntent::Choose(index)) = grid.intent {
            intents.push(Intent::AutoLoop {
                id,
                looping: index == 1,
            });
        }
    });

    body.heading(&tr.t("auto-transition"));
    let kinds = [AutoTransition::Cut, AutoTransition::Fade];
    let names = [tr.t("auto-tr-cut"), tr.t("auto-tr-fade")];
    let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
    body.custom(|ui| {
        let grid = patmos_kit::choice_grid(
            ui,
            metrics,
            ("auto-transition", id),
            patmos_kit::ChoiceGrid {
                labels: &name_refs,
                selected: kinds.iter().position(|kind| *kind == auto.transition),
                columns: 2,
                enabled: true,
                item_enabled: &[],
                width,
            },
        );
        if let Some(patmos_kit::ChoiceIntent::Choose(index)) = grid.intent {
            intents.push(Intent::AutoTransition {
                id,
                transition: kinds[index],
            });
        }
    });

    let (text, tone, enabled) = if auto.running {
        (tr.t("auto-stop"), Purpose::Delete, true)
    } else {
        (tr.t("auto-start"), Purpose::Save, auto.steps > 0)
    };
    body.custom(|ui| {
        ui.add_space(metrics.space(space::MD));
        let button = patmos_kit::Button::new(&text)
            .purpose(tone)
            .width(patmos_kit::Width::Fixed(width))
            .enabled(enabled)
            .show(ui, metrics, ("auto-go", id));
        if button.intent.is_some() {
            intents.push(if auto.running {
                Intent::AutoStop
            } else {
                Intent::AutoStart(id)
            });
            ui.close();
        }
        if !auto.running && auto.steps == 0 {
            ui.add_space(metrics.space(space::XXS));
            note(ui, metrics, tr.t("auto-section-empty"));
        }
    });
    intents
}

/// The fixed sections this run order lacks, as "Adicionar" lists them.
fn missing_entries(
    body: &mut patmos_kit::MenuBody<'_>,
    tr: &Tr,
    missing: &[(i64, String)],
    picked: &mut Option<Intent>,
) {
    for (id, name) in missing {
        let label = tr.t_args("run-add-fixed", &[("name", name.clone())]);
        if body.item(&label).show().intent.is_some() {
            *picked = Some(Intent::PlaceFixed(*id));
            body.close();
        }
    }
}

/// The confirmation: a modal over the window. Esc answers no.
fn dialog(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    confirm: Confirm,
    intents: &mut Vec<Intent>,
) {
    let (title, body, yes) = match confirm {
        Confirm::RemoveSection { id, items, live } => {
            let title = state.rows.iter().find(|row| row.id == id);
            let title = title.map_or("", |row| row.title).to_owned();
            let mut body = tr.t_count("run-remove-section-body", items);
            if live {
                body.push(' ');
                body.push_str(&tr.t("run-remove-section-live"));
            }
            let shown = patmos_kit::choose(
                ui.ctx(),
                metrics,
                "run-order-remove-section",
                patmos_kit::Choice {
                    title: &tr.t_args("run-remove-section-title", &[("name", title)]),
                    body: &body,
                    confirm_label: &tr.t("run-remove-section-only"),
                    cancel_label: &tr.t("run-confirm-no"),
                    aside_label: &tr.t("run-remove-section-items"),
                },
            );
            intents.extend(match (shown.intent, shown.aside) {
                (_, Some((_, true))) => Some(Intent::ConfirmItemsToo),
                (Some(patmos_kit::ConfirmIntent::Confirm), _) => Some(Intent::ConfirmYes),
                (Some(patmos_kit::ConfirmIntent::Cancel), _) => Some(Intent::ConfirmNo),
                (None, _) => None,
            });
            return;
        }
        Confirm::RemoveFixed { id, items, live } => {
            let title = state.rows.iter().find(|row| row.id == id);
            let title = title.map_or("", |row| row.title).to_owned();
            let mut body = tr.t_count("run-remove-fixed-body", items);
            if live {
                body.push(' ');
                body.push_str(&tr.t("run-remove-fixed-live"));
            }
            let shown = patmos_kit::choose(
                ui.ctx(),
                metrics,
                "run-order-remove-fixed",
                patmos_kit::Choice {
                    title: &tr.t_args("run-remove-section-title", &[("name", title)]),
                    body: &body,
                    confirm_label: &tr.t("run-remove-fixed-here"),
                    cancel_label: &tr.t("run-confirm-no"),
                    aside_label: &tr.t("run-remove-fixed-everywhere"),
                },
            );
            intents.extend(match (shown.intent, shown.aside) {
                (_, Some((_, true))) => Some(Intent::ConfirmItemsToo),
                (Some(patmos_kit::ConfirmIntent::Confirm), _) => Some(Intent::ConfirmYes),
                (Some(patmos_kit::ConfirmIntent::Cancel), _) => Some(Intent::ConfirmNo),
                (None, _) => None,
            });
            return;
        }
        Confirm::Overwrite => (
            tr.t("run-overwrite-title"),
            tr.t_args(
                "run-overwrite-body",
                &[("name", state.template.unwrap_or_default().to_owned())],
            ),
            tr.t("run-overwrite-yes"),
        ),
        Confirm::RemoveLive => (
            tr.t("run-remove-live-title"),
            tr.t("run-remove-live-body"),
            tr.t("run-remove-live-yes"),
        ),
        Confirm::RemoveManyLive(items) => (
            tr.t_count("run-remove-many-title", items),
            tr.t("run-remove-many-live"),
            tr.t("run-remove-live-yes"),
        ),
        Confirm::Close => (
            tr.t("run-close-title"),
            tr.t("run-close-body"),
            tr.t("setup-confirm-yes"),
        ),
    };
    let shown = patmos_kit::confirm(
        ui.ctx(),
        metrics,
        "run-order-confirm",
        patmos_kit::Confirm {
            title: &title,
            body: &body,
            confirm_label: &yes,
            cancel_label: &tr.t(if matches!(confirm, Confirm::Close) {
                "setup-confirm-no"
            } else {
                "run-confirm-no"
            }),
            danger: matches!(confirm, Confirm::RemoveLive | Confirm::RemoveManyLive(_)),
        },
    );
    match shown.intent {
        Some(patmos_kit::ConfirmIntent::Confirm) => intents.push(Intent::ConfirmYes),
        Some(patmos_kit::ConfirmIntent::Cancel) => intents.push(Intent::ConfirmNo),
        None => {}
    }
}

mod checklist;
mod many;
pub(crate) mod ready;
pub(crate) use checklist::{close as close_checklist, is_open as checklist_open};

#[cfg(test)]
mod tests;
