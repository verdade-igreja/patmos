//! The fundos strip: a header and a grid of whole background tiles.
//!
//! The header ([`header`]) is the fold button, "Fundos", the search, the filters Imagens /
//! Vídeos / Criados (one at a time, or none), the collection, the colour, the sort, where a click
//! goes, "Novo fundo", the rows and expand. Expanded, it is two lines and the rows go. The grid
//! mixes files and fundos animados in the order the application gives ([`Place`]). Tiles sit in
//! whole rows; arrows, the wheel and the position bar move one shared first row. A plain click or
//! double click is [`Intent::Press`]: the application runs it through the centre's on-air rule.
//! Ctrl/Cmd- and Shift-click only change the selection. A right click, or the "⋯" a tile shows
//! under the pointer, opens its menu: publish, take the background off, the selection's encaixe,
//! preview.
//!
//! The outline (inside, first match): the background on the output and seen, 2 px emphasis;
//! selected, 1 px accent; chosen but hidden (black, F3, F4), 1 px control border and
//! "<name> · escondido"; any other, 1 px subtle border.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. What a pick does to the
//! output is the application's. The strip's fold is [`Intent::ToggleFold`]; the shell stores it
//! as `ui_fundos` and shortens this rectangle.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, PositionBar, PositionBarIntent, Size, TextInput,
    TextRole, ThemeExt, Variant, Width, position_bar,
};

use crate::i18n::Tr;

use super::purpose::{Purpose, PurposeExt};
use super::run_order::{
    ITEM_MENU_W, MenuAction, Swatch, encaixe_menu, entry_label, paint_swatch, show_entries,
};
use patmos_kit::arrows;

mod header;
pub(crate) use header::colour_key;

use super::super::fundo_search::Colour;
pub(crate) use super::super::ui_state::{BackgroundFilter as Filter, BackgroundSort as Sort};
use header::header;

/// Picture height of a default 16:9 tile. Same as the design.
const PIC_H: f32 = super::shell::FUNDOS_PIC_H;
/// Up and down arrows, a column on the right of the grid.
const ARROW_W: f32 = patmos_kit::size::CONTROL_SM;
/// Trackpad points that add up to one row step.
const WHEEL_NOTCH: f32 = PIC_H + patmos_kit::size::CAPTION_H + patmos_kit::space::SM;
/// Menu bar height, same as the shell.
const TOP_H: f32 = 36.0;
/// "Importar…" in an empty playlist.
const IMPORT_W: f32 = 132.0;
/// Where a click on a tile goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Goes {
    #[default]
    RunOrder,
    /// The open song has a background of its own.
    Song,
    /// "Fundo desta música…" of the run order: the next tile clicked is the open song's own,
    /// in this run order only.
    Choosing,
    /// The same from the library: the next tile clicked is the song's, in every run order.
    ChoosingSong,
}

/// The run order's background, and the open song's own.
#[derive(Clone, Copy, Default)]
pub(crate) struct Scope<'a> {
    /// The song open in the centre, when it is in the run order.
    pub song: Option<&'a str>,
    pub goes: Goes,
    /// The open song's own background.
    pub own: Option<i64>,
    /// The background chosen for the whole run order.
    pub run: Option<i64>,
    /// The song on air shows its own background, so no fundo animado is on the wall.
    pub own_on_air: bool,
    /// The fundo animado look the open song has of its own.
    pub own_look: Option<u64>,
    /// The look of its own that the song on air wears.
    pub look_on_air: Option<u64>,
    /// A video can be exported now.
    pub can_export: bool,
}

/// One thumbnail with its name.
#[derive(Clone, Copy)]
pub(crate) struct Tile<'a> {
    /// Opaque to the view: the media id.
    pub key: i64,
    pub name: &'a str,
    pub swatch: Swatch<'a>,
    pub video: bool,
    /// Stored pixel size. The slot stays 16:9; the picture is fitted inside it.
    pub pixels: Option<[u32; 2]>,
}

/// What a cell of the grid shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// An index in [`State::tiles`].
    File(usize),
    /// An index in [`State::looks`].
    Look(usize),
}

#[derive(Clone, Copy)]
pub(crate) struct State<'a> {
    pub playlists: &'a [String],
    /// Index in `playlists`.
    pub playlist: usize,
    /// `None` lists every background.
    pub filter: Option<Filter>,
    pub sort: Sort,
    /// The files the playlist, the filter and the search leave.
    pub tiles: &'a [Tile<'a>],
    /// The media chosen as the background, when it is among the tiles.
    pub chosen: Option<i64>,
    /// Whose background is whose: the run order's, and the open song's own.
    pub scope: Scope<'a>,
    /// The output is black or its background is hidden (F3, F4): the chosen tile is not seen.
    pub hidden: bool,
    /// The selected files, when the selection is this strip's.
    pub selected: &'a [i64],
    pub enabled: bool,
    /// The selected files' encaixe, when they all share one.
    pub encaixe: Option<patmos_core::Encaixe>,
    /// The fundo animado looks they leave.
    pub looks: &'a [super::fundo::TileIn],
    /// The grid's order over both. Empty: the files, then the looks.
    pub order: &'a [Place],
    /// Saved rows choice, 1 to 4. The strip shows the lower of this and what fits.
    pub rows: u8,
    /// The search field. Empty matches every name. The application filters the tiles.
    pub search: &'a str,
    /// A colour is chosen from the header button. The rectangle stays the same either way.
    pub colour_on: bool,
    /// The panel fills the middle column. The rows button is not drawn; its slot stays.
    pub expanded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// Fold or open the strip. The shell stores it and changes this rectangle.
    ToggleFold,
    /// The rows menu: 1 to 4. The shell stores it as `ui_fundos_rows`.
    Rows(u8),
    Playlist(usize),
    /// A filter turned on, or `None` when the one that was on turned off.
    Filter(Option<Filter>),
    Sort(Sort),
    /// A plain click (`double` false) or double click on a tile. The application decides,
    /// through `view::on_air` and the centre's switch, whether it selects or goes on air.
    Press {
        key: i64,
        double: bool,
    },
    /// Ctrl/Cmd-click, Shift-click or a right click: the selection changes, nothing goes on air.
    Select {
        key: i64,
        gesture: patmos_core::Gesture<i64>,
    },
    /// "Usar como fundo" in the tile menu: that file becomes the background.
    Publish(i64),
    /// Despublicar: the background override comes off.
    Unpublish,
    /// "Usar só em <música>".
    UseForSong(i64),
    /// "Usar o do roteiro": the open song has no background of its own any more.
    UseRunOrder,
    /// Esc on the field: no song is choosing.
    StopChoosing,
    /// The tile menu's encaixe, written onto the selection.
    SetEncaixe(patmos_core::Encaixe),
    /// "Visualizar" in the tile menu, on an image or a video.
    Preview(i64),
    /// "Visualizar" on a fundo animado look. The projector is not touched.
    PreviewLook(u64),
    /// "Novo fundo": the editor opens on the default recipe.
    NewLook,
    /// A plain click or double click on a look, for the on-air rule.
    PressLook {
        id: u64,
        double: bool,
    },
    /// "Usar como fundo" on a look.
    UseLook(u64),
    /// "Usar só em <música>" on a look.
    UseLookForSong(u64),
    /// "Tirar fundo" on a look: the generated layer goes off.
    LookOff,
    /// "Editar…": the editor opens on that look.
    EditLook(u64),
    FavoriteLook(u64),
    /// "Exportar vídeo…".
    ExportLook(u64),
    /// "Apagar": the application asks first.
    DeleteLook(u64),
    /// "Importar…" in an empty playlist: the files join it.
    Import,
    /// The search field. The application keeps the text and filters the list.
    Search(String),
    /// A colour from the header menu. The same search as typing that colour's word.
    Colour(Colour),
    /// Fill the middle column, or return to the docked strip.
    ToggleExpand,
    /// "Renomear" of a file.
    Rename(i64),
}

/// A control the strip drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    Fold,
    Playlist,
    Filter(Filter),
    /// A file, by its place in [`State::tiles`].
    Tile(usize),
    /// The "⋯" a tile shows under the pointer.
    TileMenu(Place),
    /// "Novo fundo".
    NewLook,
    /// Where a click goes. While choosing, a click on it stops.
    Goes,
    /// "Usar o do roteiro".
    Reset,
    /// The search field.
    Search,
    /// "Cor" / "Colour" and its menu.
    Colour,
    /// A colour in the open colour menu.
    ColourChoice(Colour),
    /// "Por nome" / "Por cor" and its menu.
    Sort,
    SortChoice(Sort),
    /// "⋯": what a narrow header has no room for.
    More,
    /// "1 linha ▾" and its menu. Not drawn while expanded.
    Rows,
    /// Expand or collapse the panel.
    Expand,
    /// "Importar…", in an empty playlist.
    Import,
    RowsChoice(u8),
    ArrowUp,
    ArrowDown,
    Bar,
    /// A look, by its place in [`State::looks`].
    Look(usize),
    /// An entry of the open tile menu.
    Menu(MenuEntry),
}

/// The entries of a tile's menu, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MenuEntry {
    Use,
    /// "Usar só em <música>".
    UseForSong,
    /// "Tirar fundo", or "Usar o do roteiro" while the open song has its own.
    Remove,
    /// The "Encaixe do arquivo" row that opens the modes.
    Fit,
    /// A mode inside that submenu.
    Mode(EncaixeMode),
    Preview,
    /// A look's "Editar…".
    Edit,
    /// A look's "Favorito".
    Favorite,
    /// A look's "Apagar".
    Delete,
    /// A look's "Exportar vídeo…".
    Export,
    Rename,
}

/// [`patmos_core::Encaixe`], hashable for [`Control`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum EncaixeMode {
    Fill,
    Fit,
    Stretch,
    Original,
}

impl From<patmos_core::Encaixe> for EncaixeMode {
    fn from(mode: patmos_core::Encaixe) -> Self {
        match mode {
            patmos_core::Encaixe::Fill => Self::Fill,
            patmos_core::Encaixe::Fit => Self::Fit,
            patmos_core::Encaixe::Stretch => Self::Stretch,
            patmos_core::Encaixe::Original => Self::Original,
        }
    }
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
    /// The tile a library drop would append. Empty when the strip has no row.
    pub drop_slot: Rect,
}

/// Visible tiles of the grid, and the last first row the bar can sit on.
#[derive(Clone, Debug)]
pub(crate) struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub first_row: usize,
    pub last_first: usize,
    /// `(index, picture+caption rect)` for each visible tile.
    pub tiles: Vec<(usize, Rect)>,
}

/// Area, tile count, rows shown and first row in; visible tiles and the last first row out.
pub(crate) fn grid(
    area: Rect,
    count: usize,
    rows_shown: usize,
    first_row: usize,
    tile: Vec2,
    gap: f32,
) -> Grid {
    let stride_x = (tile.x + gap).max(1.0);
    let stride_y = (tile.y + gap).max(1.0);
    let cols = (((area.width() + gap) / stride_x).floor() as usize).max(1);
    let rows = rows_shown.max(1);
    let total_rows = if count == 0 { 1 } else { count.div_ceil(cols) };
    let last_first = total_rows.saturating_sub(rows);
    let first_row = first_row.min(last_first);
    let start = first_row * cols;
    let end = (start + cols * rows).min(count);
    let mut tiles = Vec::new();
    for index in start..end {
        let vis = index - start;
        let col = vis % cols;
        let row = vis / cols;
        let rect = Rect::from_min_size(
            Pos2::new(
                area.left() + col as f32 * stride_x,
                area.top() + row as f32 * stride_y,
            ),
            tile,
        );
        tiles.push((index, rect));
    }
    Grid {
        cols,
        rows,
        first_row,
        last_first,
        tiles,
    }
}

struct StripParts {
    tiles: Rect,
    arrows: Rect,
    bar: Rect,
    picture_h: f32,
    caption: f32,
    gap: f32,
    tile: Vec2,
}

fn header_block(metrics: Metrics, expanded: bool) -> f32 {
    let line = metrics.px(patmos_kit::size::CONTROL);
    if expanded {
        line * 2.0 + metrics.space(patmos_kit::space::SM)
    } else {
        line
    }
}

/// The grid, arrows and bar under the header. `None` when the strip is folded.
fn strip_parts(strip: Rect, metrics: Metrics, expanded: bool) -> Option<StripParts> {
    let pad = metrics.space(patmos_kit::space::MD);
    let gap = metrics.space(patmos_kit::space::SM);
    let inner = strip.shrink(pad);
    let header = header_block(metrics, expanded);
    if inner.height() <= header + gap + 1.0 {
        return None;
    }
    let grid = Rect::from_min_max(
        Pos2::new(inner.left(), inner.top() + header + gap),
        inner.max,
    );
    let arrows = Rect::from_min_size(
        Pos2::new(grid.right() - metrics.px(ARROW_W), grid.top()),
        Vec2::new(metrics.px(ARROW_W), grid.height()),
    );
    // Beside the rows it moves, between the two arrows.
    let between =
        arrows.height() - 2.0 * (metrics.px(ARROW_W) + metrics.space(patmos_kit::space::XS));
    let bar = Rect::from_center_size(
        arrows.center(),
        Vec2::new(metrics.px(patmos_kit::BAR_W), between.max(0.0)),
    );
    let tiles = Rect::from_min_max(grid.min, Pos2::new(arrows.left() - gap, grid.bottom()));
    let caption = metrics.px(patmos_kit::size::CAPTION_H);
    let picture_h = metrics.px(PIC_H);
    if tiles.width() <= 1.0 || tiles.height() <= 1.0 {
        return None;
    }
    Some(StripParts {
        tiles,
        arrows,
        bar,
        picture_h,
        caption,
        gap,
        tile: Vec2::new(picture_h * 16.0 / 9.0, picture_h + caption),
    })
}

#[derive(Clone)]
struct Browse {
    filter: Option<Filter>,
    sort: Sort,
    playlist: usize,
    folded: bool,
    first_tile: usize,
    wheel: f32,
    search: String,
}

/// Where the search field keeps its own id while it has the keyboard, for the strip to take it
/// back when it folds.
fn arrows_id() -> egui::Id {
    egui::Id::unique("fundos-arrows")
}

fn search_focus_id() -> egui::Id {
    egui::Id::unique("fundos-search-focus")
}

/// Whether the search of the strip has the keyboard.
pub(crate) fn search_focused(ctx: &egui::Context) -> bool {
    let field = ctx.data(|data| data.get_temp::<egui::Id>(search_focus_id()));
    field.is_some() && field == ctx.memory(|memory| memory.focused())
}

fn browse_id() -> egui::Id {
    egui::Id::unique("fundos-browse")
}

fn load_browse(ui: &egui::Ui, state: &State<'_>, folded: bool) -> Browse {
    let stored = ui.ctx().data(|data| data.get_temp::<Browse>(browse_id()));
    let mut browse = stored.unwrap_or(Browse {
        filter: state.filter,
        sort: state.sort,
        playlist: state.playlist,
        folded,
        first_tile: 0,
        wheel: 0.0,
        search: String::new(),
    });
    if browse.filter != state.filter
        || browse.sort != state.sort
        || browse.playlist != state.playlist
        || folded
    {
        browse.first_tile = 0;
        browse.wheel = 0.0;
    }
    if browse.folded && !folded {
        browse.first_tile = 0;
        browse.wheel = 0.0;
    }
    if browse.search != state.search {
        browse.first_tile = 0;
        browse.wheel = 0.0;
    }
    browse.filter = state.filter;
    browse.sort = state.sort;
    browse.playlist = state.playlist;
    browse.folded = folded;
    browse.search = state.search.to_owned();
    browse
}

fn save_browse(ui: &egui::Ui, browse: Browse) {
    ui.ctx()
        .data_mut(|data| data.insert_temp(browse_id(), browse));
}

fn tile_count(state: &State<'_>) -> usize {
    state.tiles.len() + state.looks.len()
}

fn place_at(state: &State<'_>, index: usize) -> Place {
    match state.order.get(index) {
        Some(place) => *place,
        None if index < state.tiles.len() => Place::File(index),
        None => Place::Look(index - state.tiles.len()),
    }
}

/// Shown rows: the saved choice, capped by what the strip rectangle holds.
/// Expanded, every row that fits is shown.
fn shown_rows(parts: &StripParts, state: &State<'_>) -> usize {
    let stride = (parts.tile.y + parts.gap).max(1.0);
    let held = (((parts.tiles.height() + parts.gap) / stride).floor() as usize).max(1);
    if state.expanded {
        return held;
    }
    let asked = state.rows.clamp(1, 4) as usize;
    asked.min(held)
}

fn rows_that_fit(ui: &egui::Ui, metrics: Metrics) -> usize {
    let window = ui.ctx().content_rect();
    let visibility = super::shell::Visibility {
        panel: true,
        live_monitor: true,
        strip: true,
        graph: false,
        fundos: true,
        fundos_rows: 4,
        preview: false,
    };
    let body_h =
        (window.height() - metrics.px(TOP_H) - metrics.px(super::shell::BOTTOM_H)).max(0.0);
    super::shell::fundos_rows_that_fit(window, body_h, visibility, metrics)
}

fn at(ui: &mut egui::Ui, rect: Rect, salt: &str) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    child
}

pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
        drop_slot: Rect::from_min_size(Pos2::ZERO, Vec2::ZERO),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.panel);
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let parts = strip_parts(rect, metrics, state.expanded);
    if parts.is_none() {
        folded_bar(ui, rect, tr, state, &mut out);
    }
    header(ui, rect, metrics, tr, state, parts.is_none(), &mut out);
    if let Some(parts) = parts {
        grid_body(ui, parts, metrics, tr, state, &mut out);
    } else {
        let mut browse = load_browse(ui, state, true);
        browse.folded = true;
        save_browse(ui, browse);
    }
    out
}

/// The folded strip, under its three controls: a click anywhere on it opens it. What acts on the
/// tiles is not drawn, so its menus close and the search leaves the keyboard.
fn folded_bar(ui: &mut egui::Ui, rect: Rect, tr: &Tr, state: &State<'_>, out: &mut Out) {
    for menu in header::MENUS {
        egui::Popup::close_id(ui.ctx(), egui::Id::unique(menu));
    }
    let focus = search_focus_id();
    if let Some(search) = ui.data(|data| data.get_temp::<egui::Id>(focus)) {
        ui.data_mut(|data| data.remove::<egui::Id>(focus));
        ui.memory_mut(|memory| memory.surrender_focus(search));
    }
    if !state.enabled {
        return;
    }
    let bar = ui.interact(rect, egui::Id::unique("fundos-folded"), Sense::CLICK);
    let heading = tr.t("bg-heading");
    bar.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, heading.clone()));
    if bar
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        out.intents.push(Intent::ToggleFold);
    }
}

fn grid_body(
    ui: &mut egui::Ui,
    parts: StripParts,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let mut browse = load_browse(ui, state, false);
    let rows = shown_rows(&parts, state);
    let count = tile_count(state);
    let probe = grid(parts.tiles, count, rows, 0, parts.tile, parts.gap);
    let first_row = (browse.first_tile / probe.cols.max(1)).min(probe.last_first);
    let laid = grid(parts.tiles, count, rows, first_row, parts.tile, parts.gap);

    let wheel_area = parts.tiles.union(parts.arrows);
    let step = wheel_step(ui, wheel_area, &mut browse);
    let mut first = (laid.first_row as i32 + step).clamp(0, laid.last_first as i32) as usize;

    let arrow = draw_arrows(
        ui,
        parts.arrows,
        metrics,
        tr,
        state,
        first,
        laid.last_first,
        out,
    );
    first = (first as i32 + arrow).clamp(0, laid.last_first as i32) as usize;

    let laid = grid(parts.tiles, count, rows, first, parts.tile, parts.gap);

    let bar_h = parts.bar.height() / metrics.scale;
    let total_rows = if count == 0 {
        0
    } else {
        count.div_ceil(laid.cols)
    };
    let mut bar_ui = at(ui, parts.bar, "fundos-bar");
    let bar = position_bar(
        &mut bar_ui,
        metrics,
        "fundos-position",
        PositionBar {
            label: &tr.t("bg-position"),
            total: total_rows,
            visible: rows,
            first: laid.first_row,
            height: bar_h,
            enabled: state.enabled,
        },
    );
    out.controls.push((Control::Bar, bar.rect));
    let first = match bar.intent {
        Some(PositionBarIntent::Set(step)) => step.min(laid.last_first),
        None => laid.first_row,
    };
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("fundos-grid")
            .max_rect(parts.tiles)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    body.set_clip_rect(parts.tiles);
    let total = tile_count(state);
    let scope = body.scope_id();
    let widget = |index: usize| match place_at(state, index) {
        Place::Look(at) => scope.with(("fundos-look", state.looks[at].id)),
        Place::File(at) => scope.with(("background-tile", state.tiles[at].key)),
    };
    // The arrows only move the keyboard: Enter is what uses the fundo.
    let moved = state
        .enabled
        .then(|| arrows::moved(ui, arrows_id(), total, laid.cols, widget))
        .flatten();
    let first = moved.map_or(first, |moved| {
        let row = moved.to / laid.cols.max(1);
        first.clamp((row + 1).saturating_sub(rows.max(1)), row)
    });
    let laid = grid(parts.tiles, count, rows, first, parts.tile, parts.gap);
    // The tile with the keyboard was scrolled away: it keeps it.
    if state.enabled
        && let Some(index) = arrows::at(ui.ctx(), arrows_id(), total)
        && laid.tiles.iter().all(|(shown, _)| *shown != index)
    {
        let spot = Rect::from_min_size(parts.tiles.min, Vec2::ZERO);
        let response = body.interact(spot, widget(index), Sense::click());
        patmos_kit::name_button(
            &response,
            match place_at(state, index) {
                Place::Look(at) => state.looks[at].name.to_string(),
                Place::File(at) => state.tiles[at].name.to_string(),
            },
        );
        arrows::row(arrows_id(), index, laid.cols, &response);
    }
    // Keep the tile that was first in view when the column count changes (expand, collapse,
    // resize). Snap to the row start only after the operator moves the grid.
    if step != 0 || arrow != 0 || bar.intent.is_some() || moved.is_some() {
        browse.first_tile = laid.first_row * laid.cols;
    } else {
        let start = laid.first_row * laid.cols;
        let visible = laid.cols.saturating_mul(laid.rows).max(1);
        if browse.first_tile < start || browse.first_tile >= start + visible {
            browse.first_tile = start;
        }
    }
    save_browse(ui, browse);

    out.drop_slot = super::drop_slot::landing_rect(super::drop_slot::Slot::FundosTile {
        origin: parts.tiles.left_top(),
        tile: parts.tile,
        gap: parts.gap,
        count,
        cols: laid.cols,
        rows: laid.rows,
        first_row: laid.first_row,
    });

    if tile_count(state) == 0 {
        let message = tr.t(match state.filter {
            _ if !state.search.is_empty() => "bg-search-none",
            None => "bg-empty",
            Some(Filter::Images) => "bg-empty-images",
            Some(Filter::Videos) => "bg-empty-videos",
            Some(Filter::Made) => "bg-empty-made",
        });
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(
                parts.tiles.min,
                Vec2::new(parts.tiles.width(), metrics.px(patmos_kit::size::CONTROL)),
            ),
            &message,
            metrics.font(TextRole::Small),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        if state.search.is_empty() && state.filter != Some(Filter::Made) {
            let control = metrics.px(patmos_kit::size::CONTROL);
            let at = Rect::from_min_size(
                Pos2::new(parts.tiles.left(), parts.tiles.top() + control),
                Vec2::new(metrics.px(IMPORT_W), control),
            );
            let mut slot = self::at(ui, at, "fundos-import");
            let button = Button::new(&tr.t("lib-import-media"))
                .variant(Variant::Secondary)
                .icon(Icon::FolderOpen)
                .width(Width::Fixed(IMPORT_W))
                .enabled(state.enabled)
                .show(&mut slot, metrics, "fundos-import");
            out.controls.push((Control::Import, button.rect));
            if button.intent.is_some() {
                out.intents.push(Intent::Import);
            }
        }
        header::note_over_look(ui, false);
        leave_search_on_tile(ui, out);
        return;
    }

    let mut over_look = false;
    for (index, rect) in &laid.tiles {
        let picture = Rect::from_min_size(rect.min, Vec2::new(rect.width(), parts.picture_h));
        let cell = (*index, laid.cols);
        match place_at(state, *index) {
            Place::File(at) => {
                let caption = parts.caption;
                paint_tile(
                    &mut body, picture, caption, metrics, tr, state, cell, at, out,
                );
            }
            Place::Look(at) => {
                over_look |= body.rect_contains_pointer(*rect);
                let caption = parts.caption;
                paint_look(
                    &mut body, picture, caption, metrics, tr, state, cell, at, out,
                );
            }
        }
    }
    header::note_over_look(ui, over_look);
    leave_search_on_tile(ui, out);
}

/// A click on a tile leaves the search field, so F3 works again.
fn leave_search_on_tile(ui: &egui::Ui, out: &Out) {
    let clicked = out.intents.iter().any(|intent| {
        matches!(
            intent,
            Intent::Press { .. } | Intent::Select { .. } | Intent::PressLook { .. }
        )
    });
    if clicked {
        let field = ui.data(|data| data.get_temp::<egui::Id>(search_focus_id()));
        if let Some(field) = field {
            ui.memory_mut(|memory| memory.surrender_focus(field));
        }
    }
}

fn wheel_step(ui: &mut egui::Ui, area: Rect, browse: &mut Browse) -> i32 {
    let over = ui.input(|input| {
        input
            .pointer
            .latest_pos()
            .is_some_and(|pos| area.contains(pos))
    });
    if !over {
        return 0;
    }
    let mut add = 0.0;
    ui.input_mut(|input| {
        for event in &input.events {
            if let egui::Event::MouseWheel { unit, delta, .. } = event {
                add += match unit {
                    egui::MouseWheelUnit::Line | egui::MouseWheelUnit::Page => -delta.y,
                    egui::MouseWheelUnit::Point => -delta.y / WHEEL_NOTCH,
                };
            }
        }
        if add != 0.0 {
            input.smooth_scroll_delta = Vec2::ZERO;
        }
    });
    browse.wheel += add;
    let step = browse.wheel.trunc() as i32;
    browse.wheel -= step as f32;
    step
}

#[allow(clippy::too_many_arguments)]
fn draw_arrows(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    first_row: usize,
    last_first: usize,
    out: &mut Out,
) -> i32 {
    let sm = metrics.px(ARROW_W);
    let up = Rect::from_min_size(rect.min, Vec2::splat(sm));
    let down = Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - sm), Vec2::splat(sm));
    if last_first == 0 {
        // Everything is in view: like the bar, the arrows keep their room and paint nothing.
        out.controls
            .extend([(Control::ArrowUp, up), (Control::ArrowDown, down)]);
        return 0;
    }
    let mut up_ui = at(ui, up, "fundos-up");
    let up_btn = IconButton::new(Icon::ArrowUp, &tr.t("bg-rows-up"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(state.enabled && first_row > 0)
        .show(&mut up_ui, metrics, "fundos-up-btn");
    out.controls.push((Control::ArrowUp, up_btn.rect));
    let mut down_ui = at(ui, down, "fundos-down");
    let down_btn = IconButton::new(Icon::ArrowDown, &tr.t("bg-rows-down"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(state.enabled && first_row < last_first)
        .show(&mut down_ui, metrics, "fundos-down-btn");
    out.controls.push((Control::ArrowDown, down_btn.rect));
    let mut step = 0;
    if up_btn.intent.is_some() && first_row > 0 {
        step -= 1;
    }
    if down_btn.intent.is_some() && first_row < last_first {
        step += 1;
    }
    step
}

/// A look: its still, the live or selected outline, its name (a star when it is a favourite).
#[allow(clippy::too_many_arguments)]
fn paint_look(
    ui: &mut egui::Ui,
    picture: Rect,
    caption: f32,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    (index, columns): (usize, usize),
    at: usize,
    out: &mut Out,
) {
    let look = &state.looks[at];
    let name = Rect::from_min_size(picture.left_bottom(), Vec2::new(picture.width(), caption));
    let tile_rect = Rect::from_min_max(picture.min, name.max);
    let response = ui.interact(
        tile_rect,
        ui.scope_id().with(("fundos-look", look.id)),
        if state.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let response = if state.enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &look.name));
    arrows::row(arrows_id(), index, columns, &response);
    let theme = ui.theme();
    super::fundo::paint_picture(ui, picture, metrics, &look.picture);
    // The song on air shows its own background: the look waits, it is not on the wall.
    let live = if state.scope.own_on_air {
        state.scope.look_on_air == Some(look.id)
    } else {
        look.live
    };
    let (width, color) = if live {
        (super::monitors::LIVE_STROKE, theme.emphasis)
    } else if look.selected {
        (1.0, theme.accent.base)
    } else {
        (1.0, theme.border.subtle)
    };
    ui.painter().rect_stroke(
        picture,
        metrics.radius(patmos_kit::radius::SM),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
    if !live && state.scope.own_look == Some(look.id) {
        tile_tag(ui, picture, metrics, &tr.t("bg-tile-own"));
    }
    let mut text = name;
    if look.favorite {
        let side = metrics.px(patmos_kit::size::ICON_SM);
        patmos_kit::paint_icon(
            ui,
            Rect::from_min_size(
                Pos2::new(name.left(), name.center().y - side * 0.5),
                Vec2::splat(side),
            ),
            Icon::Star,
            metrics,
            theme.text.soft,
        );
        text.min.x += side + metrics.space(patmos_kit::space::XS);
    }
    let label = patmos_kit::ellipsize(ui, &look.name, metrics.font(TextRole::Small), text.width());
    patmos_kit::paint_text(
        ui,
        text,
        &label,
        metrics.font(TextRole::Small),
        if live {
            theme.emphasis
        } else {
            theme.text.soft
        },
        Align2::LEFT_CENTER,
    );
    arrows::ring(
        ui,
        picture,
        metrics,
        metrics.radius(patmos_kit::radius::SM),
        &response,
    );
    out.controls.push((Control::Look(at), tile_rect));
    if response.clicked() || response.double_clicked() {
        out.intents.push(Intent::PressLook {
            id: look.id,
            double: response.double_clicked() || arrows::enter_pressed(&response),
        });
    }
    let menu = look_menu_id(look.id);
    let place = Place::Look(at);
    let dots = tile_dots(ui, &response, picture, metrics, tr, state, menu, place, out);
    look_menu(ui, &response, dots, picture, metrics, tr, state, look, out);
}

/// A look's right-click menu: Usar como fundo, Tirar fundo, Editar…, Favorito, Apagar.
#[allow(clippy::too_many_arguments)]
fn look_menu(
    ui: &mut egui::Ui,
    response: &egui::Response,
    dots: bool,
    picture: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    look: &super::fundo::TileIn,
    out: &mut Out,
) {
    let open = if !state.enabled {
        Some(egui::SetOpenCommand::Bool(false))
    } else if response.secondary_clicked() || dots {
        Some(egui::SetOpenCommand::Bool(true))
    } else {
        None
    };
    let popup = egui::Popup::new(
        look_menu_id(look.id),
        ui.ctx().clone(),
        Rect::from_min_size(picture.center(), Vec2::ZERO),
        ui.layer_id(),
    )
    .align(egui::RectAlign::TOP_START)
    .gap(0.0)
    .open_memory(open)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let use_label = tr.t("bg-menu-use");
    let own = state.scope.goes == Goes::Song;
    let remove = tr.t(if own { "bg-use-run" } else { "bg-menu-remove" });
    let only = state.scope.song.map(|name| {
        let label = tr.t_args("bg-menu-use-song", &[("name", name.to_owned())]);
        let room = metrics.px(ITEM_MENU_W) - metrics.space(patmos_kit::space::LG) * 2.0;
        patmos_kit::ellipsize(ui, &label, metrics.font(TextRole::Body), room)
    });
    let edit = tr.t("fundo-menu-edit");
    let favorite = tr.t(if look.favorite {
        "fundo-menu-unfavorite"
    } else {
        "fundo-menu-favorite"
    });
    let delete = tr.t("fundo-menu-delete");
    let id = look.id;
    let mut picked = None;
    let mut placed = Vec::new();
    let _ = patmos_kit::Menu::new(ITEM_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        let mut entries = vec![(MenuEntry::Use, &use_label, Intent::UseLook(id), true)];
        if let Some(only) = &only {
            let intent = Intent::UseLookForSong(id);
            entries.push((MenuEntry::UseForSong, only, intent, true));
        }
        entries.push(if own {
            (MenuEntry::Remove, &remove, Intent::UseRunOrder, true)
        } else {
            (MenuEntry::Remove, &remove, Intent::LookOff, look.live)
        });
        for (entry, label, intent, enabled) in entries {
            let shown = body.item(label).enabled(enabled).show();
            placed.push((entry, shown.rect));
            if shown.intent.is_some() {
                picked = Some(intent);
                body.close();
            }
        }
        body.separator();
        let preview = tr.t("bg-preview");
        let shown = body.item(&preview).show();
        placed.push((MenuEntry::Preview, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::PreviewLook(id));
            body.close();
        }
        let shown = body.item(&edit).show();
        placed.push((MenuEntry::Edit, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::EditLook(id));
            body.close();
        }
        let shown = body.item(&favorite).show();
        placed.push((MenuEntry::Favorite, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::FavoriteLook(id));
            body.close();
        }
        let export = tr.t("fundo-menu-export");
        let shown = body.item(&export).enabled(state.scope.can_export).show();
        placed.push((MenuEntry::Export, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::ExportLook(id));
            body.close();
        }
        body.separator();
        // The look on the projector cannot be deleted.
        let shown = body.item(&delete).danger(true).enabled(!look.live).show();
        placed.push((MenuEntry::Delete, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::DeleteLook(id));
            body.close();
        }
    });
    out.controls.extend(
        placed
            .into_iter()
            .map(|(entry, rect)| (Control::Menu(entry), rect)),
    );
    out.intents.extend(picked);
}

/// The popup of a look's menu.
pub(crate) fn look_menu_id(id: u64) -> egui::Id {
    egui::Id::unique(("fundos-look-menu", id))
}

/// The 16:9 slot with the picture fitted inside when its pixels are not 16:9.
fn fitted(cell: Rect, pixels: Option<[u32; 2]>) -> Rect {
    let Some([w, h]) = pixels.filter(|[w, h]| *w > 0 && *h > 0) else {
        return cell;
    };
    let aspect = w as f32 / h as f32;
    let target = 16.0 / 9.0;
    if (aspect - target).abs() < 0.01 {
        return cell;
    }
    if aspect > target {
        let height = cell.width() / aspect;
        Rect::from_center_size(cell.center(), Vec2::new(cell.width(), height))
    } else {
        let width = cell.height() * aspect;
        Rect::from_center_size(cell.center(), Vec2::new(width, cell.height()))
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_tile(
    ui: &mut egui::Ui,
    picture: Rect,
    caption: f32,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    (index, columns): (usize, usize),
    at: usize,
    out: &mut Out,
) {
    let tile = &state.tiles[at];
    let name = Rect::from_min_size(picture.left_bottom(), Vec2::new(picture.width(), caption));
    let tile_rect = Rect::from_min_max(picture.min, name.max);
    let response = ui.interact(
        tile_rect,
        ui.scope_id().with(("background-tile", tile.key)),
        if state.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let response = if state.enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    patmos_kit::name_button(&response, tile.name.to_string());
    arrows::row(arrows_id(), index, columns, &response);
    let theme = ui.theme();
    let look = tile_look(state, tile.key);
    // A video with no picture yet is the plain stand-in: its "▶" chip already says video.
    let swatch = match tile.swatch {
        Swatch::Film => Swatch::Pending,
        other => other,
    };
    paint_swatch(ui, fitted(picture, tile.pixels), swatch, metrics);
    let (width, color) = match look {
        Look::Live => (super::monitors::LIVE_STROKE, theme.emphasis),
        Look::Selected => (1.0, theme.accent.base),
        Look::Hidden => (1.0, theme.border.control),
        Look::Rest => (1.0, theme.border.subtle),
    };
    ui.painter().rect_stroke(
        picture,
        metrics.radius(patmos_kit::radius::SM),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
    if tile.video {
        let pill = metrics.px(super::monitors::PILL_H);
        let inset = metrics.space(patmos_kit::space::XS);
        let chip = Rect::from_min_size(
            picture.min + Vec2::splat(inset),
            Vec2::new(pill * 1.2, pill),
        );
        ui.painter().rect_filled(
            chip,
            metrics.radius(patmos_kit::radius::SM),
            theme.surface.scrim,
        );
        patmos_kit::play_mark(
            ui.painter(),
            chip.center(),
            metrics.px(TextRole::Small.size()) * 0.8,
            theme.text.primary,
        );
    }
    if state.chosen != Some(tile.key) {
        let word = if state.scope.own == Some(tile.key) {
            Some("bg-tile-own")
        } else if state.scope.run == Some(tile.key) {
            Some("bg-tile-run")
        } else {
            None
        };
        if let Some(word) = word {
            tile_tag(ui, picture, metrics, &tr.t(word));
        }
    }
    let label = if look == Look::Hidden {
        tr.t_args("bg-tile-hidden", &[("name", tile.name.to_owned())])
    } else {
        tile.name.to_owned()
    };
    let name_text = patmos_kit::ellipsize(ui, &label, metrics.font(TextRole::Small), name.width());
    patmos_kit::paint_text(
        ui,
        name,
        &name_text,
        metrics.font(TextRole::Small),
        if look == Look::Live {
            theme.emphasis
        } else {
            theme.text.soft
        },
        Align2::LEFT_CENTER,
    );
    arrows::ring(
        ui,
        picture,
        metrics,
        metrics.radius(patmos_kit::radius::SM),
        &response,
    );
    out.controls.push((Control::Tile(at), tile_rect));
    let menu = tile_menu_id(tile.key);
    let place = Place::File(at);
    let dots = tile_dots(ui, &response, picture, metrics, tr, state, menu, place, out);
    if response.secondary_clicked() || dots {
        out.intents.push(Intent::Select {
            key: tile.key,
            gesture: patmos_core::Gesture::Right(tile.key),
        });
    }
    if response.clicked() || response.double_clicked() {
        let mods = response.ctx.input(|input| input.modifiers);
        let key = tile.key;
        out.intents.push(if mods.command {
            Intent::Select {
                key,
                gesture: patmos_core::Gesture::Toggle(key),
            }
        } else if mods.shift {
            Intent::Select {
                key,
                gesture: patmos_core::Gesture::Range(key),
            }
        } else {
            Intent::Press {
                key,
                double: response.double_clicked() || arrows::enter_pressed(&response),
            }
        });
    }
    tile_menu(
        ui, &response, dots, picture, metrics, tr, state, tile.key, out,
    );
}

/// The side of a tile's "⋯" at scale 1.
const DOTS_W: f32 = patmos_kit::size::CONTROL_SM;

/// The tile's "⋯", under the pointer or with its menu open. `true` when it was pressed: it opens
/// the right-click menu. Its corner is kept free, so nothing makes room for it.
#[allow(clippy::too_many_arguments)]
fn tile_dots(
    ui: &mut egui::Ui,
    response: &egui::Response,
    picture: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    menu: egui::Id,
    place: Place,
    out: &mut Out,
) -> bool {
    let open = egui::Popup::is_id_open(ui.ctx(), menu);
    if !state.enabled || !(open || ui.rect_contains_pointer(response.rect)) {
        return false;
    }
    let inset = metrics.space(patmos_kit::space::XS);
    let side = metrics.px(DOTS_W);
    let rect = Rect::from_min_size(
        Pos2::new(picture.right() - inset - side, picture.top() + inset),
        Vec2::splat(side),
    );
    let mut slot = at(ui, rect, "fundos-tile-dots");
    let button = IconButton::new(Icon::Dots, &tr.t("bg-tile-menu"))
        .variant(Variant::Secondary)
        .size(Size::Sm)
        .on(open)
        .show(&mut slot, metrics, menu.with("dots"));
    out.controls.push((Control::TileMenu(place), button.rect));
    button.intent.is_some()
}

/// The small word in a tile's top right corner, left of its "⋯": whose background it is, when it is not on air.
fn tile_tag(ui: &egui::Ui, picture: Rect, metrics: Metrics, word: &str) {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Caption);
    let text_w = ui
        .painter()
        .layout_no_wrap(word.to_owned(), font.clone(), theme.text.soft)
        .size()
        .x;
    let inset = metrics.space(patmos_kit::space::XS);
    let size = Vec2::new(
        text_w + metrics.space(patmos_kit::space::SM) * 2.0,
        metrics.px(super::monitors::PILL_H),
    );
    let rect = Rect::from_min_size(
        Pos2::new(
            picture.right() - inset * 2.0 - metrics.px(DOTS_W) - size.x,
            picture.top() + inset,
        ),
        size,
    );
    let radius = metrics.radius(patmos_kit::radius::SM);
    ui.painter().rect_filled(rect, radius, theme.surface.card);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(ui, rect, word, font, theme.text.soft, Align2::CENTER_CENTER);
}

/// How a tile is outlined, first match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Its background is on the output and seen.
    Live,
    Selected,
    /// Chosen, but the output is black or the background hidden.
    Hidden,
    Rest,
}

fn tile_look(state: &State<'_>, key: i64) -> Look {
    let chosen = state.chosen == Some(key);
    if chosen && !state.hidden {
        Look::Live
    } else if state.selected.contains(&key) {
        Look::Selected
    } else if chosen {
        Look::Hidden
    } else {
        Look::Rest
    }
}

/// The popup of a tile's menu. The design screens open it to draw the menu.
pub(crate) fn tile_menu_id(key: i64) -> egui::Id {
    egui::Id::unique(("fundos-tile-menu", key))
}

/// The tile's right-click menu. The strip sits at the foot of the window, so the menu opens
/// upward from the picture's centre. Its encaixe is the run order item menu's own submenu, and
/// it writes onto the selection, which the right click has just made include this tile.
#[allow(clippy::too_many_arguments)]
fn tile_menu(
    ui: &mut egui::Ui,
    response: &egui::Response,
    dots: bool,
    picture: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    key: i64,
    out: &mut Out,
) {
    let open = if !state.enabled {
        Some(egui::SetOpenCommand::Bool(false))
    } else if response.secondary_clicked() || dots {
        Some(egui::SetOpenCommand::Bool(true))
    } else {
        None
    };
    let popup = egui::Popup::new(
        tile_menu_id(key),
        ui.ctx().clone(),
        Rect::from_min_size(picture.center(), Vec2::ZERO),
        ui.layer_id(),
    )
    .align(egui::RectAlign::TOP_START)
    .gap(0.0)
    .open_memory(open)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let use_label = tr.t("bg-menu-use");
    let row_w = metrics.px(ITEM_MENU_W);
    let own = state.scope.goes == Goes::Song;
    let remove = tr.t(if own { "bg-use-run" } else { "bg-menu-remove" });
    let only = state.scope.song.map(|name| {
        let label = tr.t_args("bg-menu-use-song", &[("name", name.to_owned())]);
        let room = row_w - metrics.space(patmos_kit::space::LG) * 2.0;
        patmos_kit::ellipsize(ui, &label, metrics.font(TextRole::Body), room)
    });
    let preview = tr.t("bg-preview");
    let rename = tr.t("run-rename");
    let fit = encaixe_menu(state.encaixe);
    let fit_label = entry_label(tr, fit.text);
    let fit_value = fit.value.map(|text| entry_label(tr, text));
    let mut picked = None;
    let mut placed = Vec::new();
    let _ = patmos_kit::Menu::new(ITEM_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        let shown = body.item(&use_label).show();
        placed.push((MenuEntry::Use, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::Publish(key));
            body.close();
        }
        if let Some(only) = &only {
            let shown = body.item(only).show();
            placed.push((MenuEntry::UseForSong, shown.rect));
            if shown.intent.is_some() {
                picked = Some(Intent::UseForSong(key));
                body.close();
            }
        }
        let shown = body.item(&remove).key((!own).then_some("F4")).show();
        placed.push((MenuEntry::Remove, shown.rect));
        if shown.intent.is_some() {
            picked = Some(if own {
                Intent::UseRunOrder
            } else {
                Intent::Unpublish
            });
            body.close();
        }
        body.separator();
        let top = body.custom(|ui| ui.cursor().min);
        let mut modes = Vec::new();
        let nested = body.submenu(&fit_label, fit_value.as_deref(), |body| {
            show_entries(body, tr, &fit.children, &mut modes)
        });
        let bottom = body.custom(|ui| ui.cursor().min.y);
        placed.push((
            MenuEntry::Fit,
            Rect::from_min_max(top, Pos2::new(top.x + row_w, bottom)),
        ));
        for (action, rect) in modes {
            if let MenuAction::SetEncaixe(mode) = action {
                placed.push((MenuEntry::Mode(mode.into()), rect));
            }
        }
        if let Some(Some(MenuAction::SetEncaixe(mode))) = nested {
            picked = Some(Intent::SetEncaixe(mode));
            body.close();
        }
        let shown = body.item(&preview).show();
        placed.push((MenuEntry::Preview, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::Preview(key));
            body.close();
        }
        let shown = body.item(&rename).show();
        placed.push((MenuEntry::Rename, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::Rename(key));
            body.close();
        }
    });
    out.controls.extend(
        placed
            .into_iter()
            .map(|(entry, rect)| (Control::Menu(entry), rect)),
    );
    out.intents.extend(picked);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn open_visibility() -> super::super::shell::Visibility {
        super::super::shell::Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        }
    }

    fn expanded_rect(w: f32, h: f32) -> Rect {
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
        super::super::shell::regions(
            window,
            open_visibility(),
            super::super::window_metrics(window.size(), super::super::SizeChoice::Auto),
            super::super::shell::Centre {
                open: super::super::shell::OpenItem::Song,
                busy: super::super::shell::Busy::None,
                page: false,
                fundos_expanded: true,
            },
        )
        .fundos
    }

    fn strip_rect(w: f32, h: f32) -> Rect {
        strip_rect_rows(w, h, 1)
    }

    fn strip_rect_rows(w: f32, h: f32, rows: u8) -> Rect {
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
        let mut visibility = open_visibility();
        visibility.fundos_rows = rows;
        super::super::shell::regions(
            window,
            visibility,
            super::super::window_metrics(window.size(), super::super::SizeChoice::Auto),
            super::super::shell::Centre {
                open: super::super::shell::OpenItem::Song,
                busy: super::super::shell::Busy::None,
                page: false,
                fundos_expanded: false,
            },
        )
        .fundos
    }

    fn render_rect(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
        rect: Rect,
        screen: Vec2,
    ) -> Out {
        let mut out = None;
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                events,
                ..Default::default()
            },
            |ui| {
                arrows::take(ui.ctx());
                out = Some(show(
                    ui,
                    rect,
                    super::super::window_metrics(screen, super::super::SizeChoice::Auto),
                    tr,
                    state,
                ));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    fn render(ctx: &egui::Context, tr: &Tr, state: &State<'_>, events: Vec<egui::Event>) -> Out {
        render_with(ctx, tr, state, events, egui::Modifiers::NONE)
    }

    fn render_with(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> Out {
        let screen = Vec2::new(1280.0, 680.0);
        render_rect(
            ctx,
            tr,
            state,
            events,
            modifiers,
            strip_rect(screen.x, screen.y),
            screen,
        )
    }

    fn button(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        click_times(state, control, 1)
    }

    /// All the intents the strip emitted over `times` clicks in a row.
    fn click_times(state: &State<'_>, control: Control, times: usize) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let first = render(&ctx, &tr, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let _ = render(&ctx, &tr, state, vec![egui::Event::PointerMoved(pos)]);
        let mut intents = Vec::new();
        for _ in 0..times {
            intents.extend(render(&ctx, &tr, state, vec![button(pos, true)]).intents);
            intents.extend(render(&ctx, &tr, state, vec![button(pos, false)]).intents);
        }
        intents
    }

    fn click_pointer(
        state: &State<'_>,
        control: Control,
        button: egui::PointerButton,
        modifiers: egui::Modifiers,
    ) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let first = render(&ctx, &tr, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        let _ = render_with(
            &ctx,
            &tr,
            state,
            vec![egui::Event::PointerMoved(pos)],
            modifiers,
        );
        let mut intents = render_with(&ctx, &tr, state, vec![press(true)], modifiers).intents;
        intents.extend(render_with(&ctx, &tr, state, vec![press(false)], modifiers).intents);
        intents
    }

    fn tiles(count: usize, video: bool) -> Vec<Tile<'static>> {
        (0..count)
            .map(|index| Tile {
                key: 10 + index as i64,
                name: "Nuvens",
                swatch: if video { Swatch::Film } else { Swatch::Pending },
                video,
                pixels: None,
            })
            .collect()
    }

    fn with_state<R>(
        filter: Option<Filter>,
        tiles: &[Tile<'_>],
        chosen: Option<i64>,
        f: impl FnOnce(&State<'_>) -> R,
    ) -> R {
        let playlists = vec!["Fundos".to_owned(), "Domingo".to_owned()];
        f(&State {
            playlists: &playlists,
            playlist: 0,
            filter,
            sort: Sort::Name,
            tiles,
            chosen,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: Some(patmos_core::Encaixe::Fit),
            looks: &[],
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        })
    }

    fn control(out: &Out, control: Control) -> Rect {
        out.controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
    }

    #[test]
    fn no_two_controls_of_the_header_overlap_at_any_width() {
        for expanded in [false, true] {
            let mut width = 700.0;
            while width <= 1700.0 {
                let strip = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 202.0));
                let plan = header::plan(strip, Metrics::new(1.0), expanded);
                let mut all = vec![plan.fold, plan.search, plan.playlist, plan.new, plan.expand];
                all.extend(plan.filters);
                let maybe = [
                    plan.label,
                    plan.colour,
                    plan.sort,
                    plan.goes,
                    plan.rows,
                    plan.more,
                ];
                all.extend(maybe.into_iter().flatten());
                for (index, rect) in all.iter().enumerate() {
                    assert!(
                        rect.width() > 23.9,
                        "{width} {expanded}: {rect:?} in {plan:?}"
                    );
                    assert!(strip.contains_rect(*rect), "{width} {expanded}: {rect:?}");
                    for other in &all[index + 1..] {
                        assert!(
                            !rect.shrink(0.1).intersects(*other),
                            "{width} {expanded}: {rect:?} over {other:?}"
                        );
                    }
                }
                assert!(plan.search.width() > 95.0, "{width} {expanded}");
                assert!(plan.goes.is_some() || plan.cover.width() > 131.0, "{width}");
                width += 4.0;
            }
        }
    }

    #[test]
    fn the_search_is_twice_as_wide_as_it_was_and_the_wide_header_folds_nothing() {
        let plan = |width: f32| {
            let strip = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 202.0));
            header::plan(strip, Metrics::new(1.0), false)
        };
        let wide = plan(1600.0);
        assert_eq!(wide.search.width(), 296.0);
        assert!(wide.colour.is_some() && wide.sort.is_some() && wide.rows.is_some());
        assert!(wide.goes.is_some() && wide.more.is_none());
        let narrow = plan(1028.0);
        assert_eq!(narrow.search.width(), 192.0);
        assert!(narrow.colour.is_none() && narrow.rows.is_none() && narrow.more.is_some());
        assert!(narrow.sort.is_some());
    }

    #[test]
    fn the_grid_fits_five_tiles_at_1280_and_eight_at_1920() {
        let metrics = Metrics::new(1.0);
        let images = tiles(8, false);
        // Whole tiles a row, after the arrow column: 5 at 1280 and 8 at 1920.
        for (screen, expect) in [
            (Vec2::new(1920.0, 1080.0), 8),
            (Vec2::new(1280.0, 680.0), 5),
        ] {
            let rect = strip_rect(screen.x, screen.y);
            with_state(Some(Filter::Images), &images, None, |state| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let _ = render_rect(
                    &ctx,
                    &tr,
                    state,
                    Vec::new(),
                    egui::Modifiers::NONE,
                    rect,
                    screen,
                );
                let out = render_rect(
                    &ctx,
                    &tr,
                    state,
                    Vec::new(),
                    egui::Modifiers::NONE,
                    rect,
                    screen,
                );
                let inner = rect.shrink(metrics.space(patmos_kit::space::MD));
                let visible = out
                    .controls
                    .iter()
                    .filter(|(found, placed)| {
                        matches!(found, Control::Tile(_))
                            && placed.left() >= inner.left() - 0.5
                            && placed.right() <= inner.right() + 0.5
                    })
                    .count();
                assert_eq!(visible, expect, "{screen:?}");
            });
        }
    }

    #[test]
    fn the_strip_rectangle_does_not_depend_on_the_chosen_tile_or_a_hover() {
        let images = tiles(4, true);
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect(screen.x, screen.y);
        let draw = |chosen, hover: Option<Pos2>| {
            with_state(Some(Filter::Videos), &images, chosen, |state| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let events = |at: Option<Pos2>| {
                    at.map(|pos| vec![egui::Event::PointerMoved(pos)])
                        .unwrap_or_default()
                };
                let _ = render_rect(
                    &ctx,
                    &tr,
                    state,
                    events(hover),
                    egui::Modifiers::NONE,
                    rect,
                    screen,
                );
                render_rect(
                    &ctx,
                    &tr,
                    state,
                    events(hover),
                    egui::Modifiers::NONE,
                    rect,
                    screen,
                )
            })
        };
        let plain = draw(None, None);
        let chosen = draw(Some(10), None);
        let tile = control(&plain, Control::Tile(0));
        let hovered = draw(None, Some(tile.center()));
        assert_eq!(plain.controls, chosen.controls);
        let mut hovered = hovered.controls;
        hovered.retain(|(found, _)| !matches!(found, Control::TileMenu(_)));
        assert_eq!(plain.controls, hovered, "the dots add no room");
        assert_eq!(rect, strip_rect(1280.0, 680.0));
    }

    #[test]
    fn every_label_of_the_header_fits_its_control_in_both_languages() {
        let metrics = Metrics::new(1.0);
        for width in [1600.0, 1028.0, 800.0] {
            let strip = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 202.0));
            let plan = header::plan(strip, metrics, false);
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                fresh()
                    .run_ui(egui::RawInput::default(), |ui| {
                        let room = |key: &str, rect: Rect, icon: bool, font| {
                            let text = ui
                                .painter()
                                .layout_no_wrap(tr.t(key), font, egui::Color32::WHITE)
                                .size()
                                .x;
                            let icon = if icon {
                                patmos_kit::icon_size(metrics)
                                    + metrics.space(patmos_kit::space::SM)
                            } else {
                                0.0
                            };
                            assert!(
                                text + icon + metrics.space(patmos_kit::space::MD) <= rect.width(),
                                "{key} {language} {width}: {text} in {rect:?}"
                            );
                        };
                        let small = metrics.font(TextRole::Small);
                        let strong = metrics.strong(TextRole::Small);
                        let keys = ["bg-filter-images", "bg-filter-videos", "bg-filter-made"];
                        for (key, rect) in keys.into_iter().zip(plan.filters) {
                            room(key, rect, false, small.clone());
                        }
                        room("bg-new-look", plan.new, true, strong);
                        for key in ["bg-sort-name", "bg-sort-colour"] {
                            if let Some(rect) = plan.sort {
                                room(key, rect, true, small.clone());
                            }
                        }
                        if let Some(rect) = plan.colour {
                            room("bg-colour", rect, true, small.clone());
                        }
                        let heading = metrics.strong(TextRole::Body);
                        room("bg-heading", plan.label.expect("heading"), false, heading);
                        for key in ["bg-goes-run-short", "bg-goes-song-short"] {
                            let font = metrics.font(TextRole::Caption);
                            room(key, plan.label.expect("heading"), false, font);
                        }
                    })
                    .drop_without_applying_deltas();
            }
        }
    }

    fn press(pos: Pos2, button: egui::PointerButton, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Opens tile `index`'s menu with a right click, and with the encaixe submenu too when
    /// `fit`. Returns the frame that shows them and the frame function to go on with.
    fn open_menu<'s>(
        ctx: &'s egui::Context,
        tr: &'s Tr,
        state: &'s State<'s>,
        screen: Vec2,
        index: usize,
        fit: bool,
    ) -> (Out, impl Fn(Vec<egui::Event>) -> Out + 's) {
        let rect = strip_rect(screen.x, screen.y);
        let frame =
            move |events| render_rect(ctx, tr, state, events, egui::Modifiers::NONE, rect, screen);
        let _ = frame(Vec::new());
        let pos = control(&frame(Vec::new()), Control::Tile(index)).center();
        let _ = frame(vec![egui::Event::PointerMoved(pos)]);
        let _ = frame(vec![press(pos, egui::PointerButton::Secondary, true)]);
        let _ = frame(vec![press(pos, egui::PointerButton::Secondary, false)]);
        let _ = frame(Vec::new());
        let mut out = frame(Vec::new());
        if fit {
            let row = control(&out, Control::Menu(MenuEntry::Fit)).center();
            let _ = frame(vec![egui::Event::PointerMoved(row)]);
            let _ = frame(Vec::new());
            out = frame(Vec::new());
        }
        (out, frame)
    }

    /// The intents of a left click on `entry` in tile 1's menu.
    fn pick(state: &State<'_>, entry: MenuEntry) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let fit = matches!(entry, MenuEntry::Mode(_));
        let (out, frame) = open_menu(&ctx, &tr, state, Vec2::new(1280.0, 680.0), 1, fit);
        let pos = control(&out, Control::Menu(entry)).center();
        let _ = frame(vec![egui::Event::PointerMoved(pos)]);
        let mut intents = frame(vec![press(pos, egui::PointerButton::Primary, true)]).intents;
        intents.extend(frame(vec![press(pos, egui::PointerButton::Primary, false)]).intents);
        intents
    }

    #[test]
    fn the_header_says_where_a_click_goes_and_nothing_moves_with_it() {
        let images = tiles(8, false);
        for screen in [
            Vec2::new(1920.0, 1080.0),
            Vec2::new(1280.0, 680.0),
            Vec2::new(960.0, 510.0),
        ] {
            for expanded in [false, true] {
                let rect = if expanded {
                    expanded_rect(screen.x, screen.y)
                } else {
                    strip_rect(screen.x, screen.y)
                };
                with_state(Some(Filter::Images), &images, Some(10), |state| {
                    let tr = Tr::new("pt-BR");
                    let draw = |goes: Goes| {
                        let mut state = *state;
                        state.expanded = expanded;
                        state.scope = Scope {
                            song: Some("Uma canção de nome muito comprido mesmo"),
                            goes,
                            own: Some(12),
                            run: Some(11),
                            own_on_air: false,
                            own_look: None,
                            look_on_air: None,
                            can_export: true,
                        };
                        settle(&fresh(), &tr, &state, rect, screen)
                    };
                    let run = draw(Goes::RunOrder);
                    let song = draw(Goes::Song);
                    let choosing = draw(Goes::Choosing);
                    for other in [&song, &choosing] {
                        for (found, at) in &run.controls {
                            if let Some((_, there)) =
                                other.controls.iter().find(|(it, _)| it == found)
                            {
                                assert_eq!(at, there, "{found:?} moved at {screen:?}");
                            }
                        }
                    }
                    // Whatever the width, the choice and its way out are drawn.
                    let field = control(&choosing, Control::Goes);
                    assert!(rect.contains_rect(field), "{field:?} at {screen:?}");
                    for (found, at) in &choosing.controls {
                        if *found != Control::Goes && at.intersects(field.shrink(1.0)) {
                            panic!("{found:?} under the field at {screen:?}");
                        }
                    }
                });
            }
        }
    }

    #[test]
    fn a_click_on_the_choice_stops_it_and_the_reset_button_clears_the_songs_own() {
        let images = tiles(4, false);
        let screen = Vec2::new(1920.0, 1080.0);
        let rect = strip_rect(screen.x, screen.y);
        for (goes, hit, wanted) in [
            (Goes::Choosing, Control::Goes, Some(Intent::StopChoosing)),
            (Goes::Song, Control::Reset, Some(Intent::UseRunOrder)),
            (Goes::Song, Control::Goes, None),
        ] {
            with_state(Some(Filter::Images), &images, None, |state| {
                let mut state = *state;
                state.scope.goes = goes;
                state.scope.song = Some("Manhã no monte");
                let out = click_on(&fresh(), &Tr::new("en"), &state, rect, screen, hit);
                assert_eq!(out.intents.first(), wanted.as_ref(), "{hit:?}");
            });
        }
    }

    #[test]
    fn the_tile_menu_offers_the_open_song() {
        let images = tiles(3, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let mut state = *state;
            state.scope.song = Some("Uma canção de nome muito comprido mesmo");
            assert_eq!(
                pick(&state, MenuEntry::UseForSong),
                [Intent::UseForSong(11)]
            );
            state.scope.goes = Goes::Song;
            assert_eq!(pick(&state, MenuEntry::Remove), [Intent::UseRunOrder]);
        });
    }

    #[test]
    fn each_tile_menu_entry_pushes_its_intent() {
        let images = tiles(3, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            assert_eq!(pick(state, MenuEntry::Use), [Intent::Publish(11)]);
            assert_eq!(pick(state, MenuEntry::Remove), [Intent::Unpublish]);
            assert_eq!(pick(state, MenuEntry::Preview), [Intent::Preview(11)]);
            assert_eq!(
                pick(state, MenuEntry::Mode(EncaixeMode::Original)),
                [Intent::SetEncaixe(patmos_core::Encaixe::Original)]
            );
            assert_eq!(
                pick(state, MenuEntry::Mode(EncaixeMode::Fill)),
                [Intent::SetEncaixe(patmos_core::Encaixe::Fill)]
            );
        });
    }

    #[test]
    fn the_tile_menu_stays_inside_the_window_for_the_first_and_the_last_visible_tile() {
        let images = tiles(8, false);
        for screen in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let window = Rect::from_min_size(Pos2::ZERO, screen);
            let rect = strip_rect(screen.x, screen.y);
            let inner = rect.shrink(
                super::super::window_metrics(screen, super::super::SizeChoice::Auto)
                    .space(patmos_kit::space::MD),
            );
            for language in ["pt-BR", "en"] {
                with_state(Some(Filter::Images), &images, Some(10), |state| {
                    let ctx = fresh();
                    let tr = Tr::new(language);
                    let first = render_rect(
                        &ctx,
                        &tr,
                        state,
                        Vec::new(),
                        egui::Modifiers::NONE,
                        rect,
                        screen,
                    );
                    let last = first
                        .controls
                        .iter()
                        .filter_map(|(found, placed)| match found {
                            Control::Tile(index) if placed.right() <= inner.right() + 0.5 => {
                                Some(*index)
                            }
                            _ => None,
                        })
                        .max()
                        .expect("a visible tile");
                    for index in [0, last] {
                        let ctx = fresh();
                        let (out, _) = open_menu(&ctx, &tr, state, screen, index, true);
                        let menu: Vec<_> = out
                            .controls
                            .iter()
                            .filter(|(found, _)| matches!(found, Control::Menu(_)))
                            .collect();
                        assert_eq!(menu.len(), 9, "{language} {screen:?} tile {index}");
                        for (found, placed) in menu {
                            assert!(
                                window.contains_rect(*placed),
                                "{found:?} {placed:?} {language} {screen:?} tile {index}"
                            );
                        }
                    }
                });
            }
        }
    }

    #[test]
    fn the_caret_asks_to_fold_the_strip() {
        let images = tiles(1, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            assert_eq!(click(state, Control::Fold), [Intent::ToggleFold]);
        });
    }

    #[test]
    fn folded_only_the_caret_and_expand_are_left_in_their_places() {
        let images = tiles(20, false);
        for screen in [Vec2::new(1280.0, 680.0), Vec2::new(1920.0, 1080.0)] {
            for lang in ["pt-BR", "en"] {
                with_state(Some(Filter::Images), &images, None, |state| {
                    let (ctx, tr) = (fresh(), Tr::new(lang));
                    let open = strip_rect(screen.x, screen.y);
                    let bar = Rect::from_min_size(open.min, Vec2::new(open.width(), 48.0));
                    let before = settle(&ctx, &tr, state, open, screen);
                    let folded = settle(&ctx, &tr, state, bar, screen);
                    let names: Vec<Control> = folded
                        .controls
                        .iter()
                        .map(|(control, _)| *control)
                        .collect();
                    assert_eq!(names, [Control::Fold, Control::Expand], "{lang} {screen:?}");
                    for name in names {
                        assert_eq!(control(&folded, name), control(&before, name));
                    }
                });
            }
        }
    }

    #[test]
    fn a_click_on_the_folded_bar_opens_the_strip_and_expand_keeps_its_own() {
        let images = tiles(20, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let (ctx, tr) = (fresh(), Tr::new("pt-BR"));
            let screen = Vec2::new(1280.0, 680.0);
            let open = strip_rect(screen.x, screen.y);
            let bar = Rect::from_min_size(open.min, Vec2::new(open.width(), 48.0));
            let folded = settle(&ctx, &tr, state, bar, screen);
            for (pos, wanted) in [
                (bar.center(), Intent::ToggleFold),
                (control(&folded, Control::Fold).center(), Intent::ToggleFold),
                (
                    control(&folded, Control::Expand).center(),
                    Intent::ToggleExpand,
                ),
            ] {
                assert_eq!(
                    click_at(&ctx, &tr, state, bar, screen, pos).intents,
                    [wanted],
                    "{pos:?}"
                );
            }
        });
    }

    #[test]
    fn folding_closes_an_open_menu_and_takes_the_keyboard_from_the_search() {
        let images = tiles(20, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let (ctx, tr) = (fresh(), Tr::new("pt-BR"));
            let screen = Vec2::new(1280.0, 680.0);
            let open = strip_rect(screen.x, screen.y);
            let bar = Rect::from_min_size(open.min, Vec2::new(open.width(), 48.0));
            let shown = settle(&ctx, &tr, state, open, screen);
            let search = control(&shown, Control::Search).center();
            let _ = click_at(&ctx, &tr, state, open, screen, search);
            assert!(ctx.text_edit_focused());
            let _ = settle(&ctx, &tr, state, bar, screen);
            assert!(!ctx.text_edit_focused());
            assert!(ctx.memory(|memory| memory.focused()).is_none());

            let shown = settle(&ctx, &tr, state, open, screen);
            let playlist = control(&shown, Control::Playlist).center();
            let _ = click_at(&ctx, &tr, state, open, screen, playlist);
            let _ = settle(&ctx, &tr, state, open, screen);
            assert!(egui::Popup::is_any_open(&ctx));
            let _ = settle(&ctx, &tr, state, bar, screen);
            assert!(!egui::Popup::is_any_open(&ctx));
        });
    }

    #[test]
    fn a_filter_turns_on_and_the_one_that_is_on_turns_off() {
        let images = tiles(3, false);
        with_state(None, &images, None, |state| {
            for filter in [Filter::Images, Filter::Videos, Filter::Made] {
                let asked = [Intent::Filter(Some(filter))];
                assert_eq!(click(state, Control::Filter(filter)), asked);
            }
        });
        with_state(Some(Filter::Images), &images, None, |state| {
            let off = [Intent::Filter(None)];
            assert_eq!(click(state, Control::Filter(Filter::Images)), off);
            let other = [Intent::Filter(Some(Filter::Videos))];
            assert_eq!(click(state, Control::Filter(Filter::Videos)), other);
        });
    }

    /// Clicks each control in turn, in one window: the intents of the last click.
    fn click_through(state: &State<'_>, rect: Rect, screen: Vec2, path: &[Control]) -> Vec<Intent> {
        let (ctx, tr) = (fresh(), Tr::new("pt-BR"));
        let mut last = Vec::new();
        for control in path {
            last = click_on(&ctx, &tr, state, rect, screen, *control).intents;
            let _ = settle(&ctx, &tr, state, rect, screen);
        }
        last
    }

    #[test]
    fn the_sort_the_colour_and_the_rows_are_reached_in_a_wide_and_a_narrow_header() {
        let images = tiles(3, false);
        let blue = super::Colour::Blue;
        for (screen, more) in [
            (Vec2::new(1920.0, 1080.0), false),
            (Vec2::new(1280.0, 680.0), true),
        ] {
            let rect = strip_rect(screen.x, screen.y);
            with_state(None, &images, None, |state| {
                let sort = [Control::Sort, Control::SortChoice(Sort::Colour)];
                assert_eq!(
                    click_through(state, rect, screen, &sort),
                    [Intent::Sort(Sort::Colour)]
                );
                let same = [Control::Sort, Control::SortChoice(Sort::Name)];
                assert!(click_through(state, rect, screen, &same).is_empty());
                let mut colour = vec![Control::Colour, Control::ColourChoice(blue)];
                if more {
                    colour.insert(0, Control::More);
                }
                assert_eq!(
                    click_through(state, rect, screen, &colour),
                    [Intent::Colour(blue)],
                    "{screen:?}"
                );
            });
        }
    }

    #[test]
    fn files_and_looks_mix_in_the_order_given() {
        let images = tiles(2, false);
        let list = looks(2);
        let order = [
            Place::Look(1),
            Place::File(0),
            Place::Look(0),
            Place::File(1),
        ];
        with_state(None, &images, None, |state| {
            let state = State {
                looks: &list,
                order: &order,
                ..*state
            };
            let out = settle(
                &fresh(),
                &Tr::new("pt-BR"),
                &state,
                strip_rect(1280.0, 680.0),
                Vec2::new(1280.0, 680.0),
            );
            let left = |found| control(&out, found).left();
            assert!(left(Control::Look(1)) < left(Control::Tile(0)));
            assert!(left(Control::Tile(0)) < left(Control::Look(0)));
            assert!(left(Control::Look(0)) < left(Control::Tile(1)));
            let press = [Intent::Press {
                key: 11,
                double: false,
            }];
            assert_eq!(click(&state, Control::Tile(1)), press);
            let look = [Intent::PressLook {
                id: 2,
                double: false,
            }];
            assert_eq!(click(&state, Control::Look(1)), look);
        });
    }

    #[test]
    fn the_dots_of_a_tile_show_under_the_pointer_and_open_its_menu() {
        let images = tiles(2, false);
        let list = looks(1);
        with_state(None, &images, None, |state| {
            let state = State {
                looks: &list,
                ..*state
            };
            let (tr, screen) = (Tr::new("pt-BR"), Vec2::new(1280.0, 680.0));
            let rect = strip_rect(screen.x, screen.y);
            for (tile, place, wanted) in [
                (Control::Tile(1), Place::File(1), MenuEntry::Fit),
                (Control::Look(0), Place::Look(0), MenuEntry::Edit),
            ] {
                let ctx = fresh();
                let rest = settle(&ctx, &tr, &state, rect, screen);
                let dots = Control::TileMenu(place);
                assert!(rest.controls.iter().all(|(found, _)| *found != dots));
                let over = control(&rest, tile).center();
                let hover = |pos| {
                    let events = vec![egui::Event::PointerMoved(pos)];
                    render_with(&ctx, &tr, &state, events, egui::Modifiers::NONE)
                };
                let _ = hover(over);
                let shown = hover(over);
                assert_eq!(control(&shown, tile), control(&rest, tile));
                let pos = control(&shown, dots).center();
                assert!(control(&shown, tile).contains(pos));
                let pressed = click_at(&ctx, &tr, &state, rect, screen, pos).intents;
                let asked = pressed.iter().all(|it| matches!(it, Intent::Select { .. }));
                assert!(asked, "nothing goes on air: {pressed:?}");
                let menu = settle(&ctx, &tr, &state, rect, screen);
                let _ = control(&menu, Control::Menu(wanted));
            }
        });
    }

    #[test]
    fn over_a_look_the_header_says_the_whole_run_order() {
        let list = looks(1);
        let screen = Vec2::new(1920.0, 1080.0);
        let rect = strip_rect(screen.x, screen.y);
        with_state(None, &tiles(1, false), None, |state| {
            let mut state = State {
                looks: &list,
                ..*state
            };
            state.scope.goes = Goes::Song;
            state.scope.song = Some("Manhã");
            let (ctx, tr) = (fresh(), Tr::new("pt-BR"));
            let out = settle(&ctx, &tr, &state, rect, screen);
            let says = |pos: Pos2| {
                let input = || egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                    events: vec![egui::Event::PointerMoved(pos)],
                    ..Default::default()
                };
                let mut said = false;
                for _ in 0..3 {
                    let full = ctx.run_ui(input(), |ui| {
                        let _ = show(ui, rect, Metrics::new(1.0), &tr, &state);
                    });
                    said = full.shapes.iter().any(|clipped| {
                        matches!(&clipped.shape, egui::Shape::Text(text)
                            if text.galley.text() == tr.t("bg-goes-run"))
                    });
                    full.drop_without_applying_deltas();
                }
                said
            };
            assert!(says(control(&out, Control::Look(0)).center()));
            assert!(!says(control(&out, Control::Tile(0)).center()));
        });
    }

    #[test]
    fn a_click_on_a_thumbnail_is_a_press_for_the_on_air_rule() {
        let images = tiles(3, false);
        with_state(Some(Filter::Images), &images, Some(11), |state| {
            assert_eq!(
                click(state, Control::Tile(0)),
                [Intent::Press {
                    key: 10,
                    double: false,
                }]
            );
            assert_eq!(
                click(state, Control::Tile(1)),
                [Intent::Press {
                    key: 11,
                    double: false,
                }]
            );
        });
    }

    #[test]
    fn a_double_click_is_a_press_then_a_double_press() {
        let images = tiles(3, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            assert_eq!(
                click_times(state, Control::Tile(0), 2),
                [
                    Intent::Press {
                        key: 10,
                        double: false,
                    },
                    Intent::Press {
                        key: 10,
                        double: true,
                    }
                ]
            );
        });
    }

    #[test]
    fn the_outline_follows_the_table_first_match() {
        let playlists = Vec::new();
        let look = |chosen: Option<i64>, hidden: bool, selected: &[i64]| {
            tile_look(
                &State {
                    playlists: &playlists,
                    playlist: 0,
                    sort: Sort::Name,
                    filter: Some(Filter::Images),
                    tiles: &[],
                    chosen,
                    scope: Scope::default(),
                    hidden,
                    selected,
                    enabled: true,
                    encaixe: None,
                    looks: &[],
                    order: &[],
                    rows: 1,
                    search: "",
                    colour_on: false,
                    expanded: false,
                },
                10,
            )
        };
        assert_eq!(
            look(Some(10), false, &[10]),
            Look::Live,
            "seen beats selected"
        );
        assert_eq!(look(Some(10), true, &[10]), Look::Selected);
        assert_eq!(look(Some(10), true, &[]), Look::Hidden);
        assert_eq!(look(Some(11), false, &[10, 11]), Look::Selected);
        assert_eq!(look(Some(11), true, &[]), Look::Rest);
        assert_eq!(look(None, false, &[]), Look::Rest);
    }

    #[test]
    fn a_long_hidden_name_ellipsizes_inside_its_tile() {
        let long = "Montanhas ao amanhecer sobre o vale do rio";
        for screen in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let metrics = super::super::window_metrics(screen, super::super::SizeChoice::Auto);
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                let full = tr.t_args("bg-tile-hidden", &[("name", long.to_owned())]);
                let ctx = fresh();
                let mut fits = None;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                        ..Default::default()
                    },
                    |ui| {
                        let rect = strip_rect(screen.x, screen.y);
                        let parts = strip_parts(rect, metrics, false).expect("a grid");
                        let font = metrics.font(TextRole::Small);
                        let shown = patmos_kit::ellipsize(ui, &full, font.clone(), parts.tile.x);
                        let width = ui
                            .painter()
                            .layout_no_wrap(shown.clone(), font, egui::Color32::WHITE)
                            .size()
                            .x;
                        fits = Some((shown != full, width <= parts.tile.x + 0.5));
                    },
                )
                .drop_without_applying_deltas();
                let (cut, inside) = fits.expect("measured");
                assert!(cut, "{language} {screen:?}: the long name is cut");
                assert!(inside, "{language} {screen:?}");
            }
        }
    }

    #[test]
    fn a_modified_click_names_its_gesture_and_a_right_click_selects_first() {
        let images = tiles(2, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let command = egui::Modifiers {
                command: true,
                ..Default::default()
            };
            assert_eq!(
                click_pointer(
                    state,
                    Control::Tile(1),
                    egui::PointerButton::Primary,
                    command
                ),
                [Intent::Select {
                    key: 11,
                    gesture: patmos_core::Gesture::Toggle(11),
                }]
            );
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            assert_eq!(
                click_pointer(state, Control::Tile(0), egui::PointerButton::Primary, shift),
                [Intent::Select {
                    key: 10,
                    gesture: patmos_core::Gesture::Range(10),
                }]
            );
            let right = click_pointer(
                state,
                Control::Tile(1),
                egui::PointerButton::Secondary,
                egui::Modifiers::NONE,
            );
            assert_eq!(
                right.first(),
                Some(&Intent::Select {
                    key: 11,
                    gesture: patmos_core::Gesture::Right(11),
                })
            );
        });
    }

    #[test]
    fn image_and_video_tiles_have_the_same_height() {
        let tr = Tr::new("pt-BR");
        let height = |tab, video| {
            let list = tiles(2, video);
            with_state(tab, &list, None, |state| {
                let ctx = fresh();
                let _ = render(&ctx, &tr, state, Vec::new());
                let out = render(&ctx, &tr, state, Vec::new());
                control(&out, Control::Tile(0)).height()
            })
        };
        assert_eq!(
            height(Some(Filter::Images), false),
            height(Some(Filter::Videos), true)
        );
    }

    #[test]
    fn tiles_are_16_9_and_stay_inside_the_strip_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let videos = tiles(4, true);
            with_state(Some(Filter::Videos), &videos, Some(10), |state| {
                let ctx = fresh();
                let _ = render(&ctx, &tr, state, Vec::new());
                let out = render(&ctx, &tr, state, Vec::new());
                let rect = strip_rect(1280.0, 680.0);
                let caption = patmos_kit::size::CAPTION_H;
                for (found, placed) in &out.controls {
                    if let Control::Tile(index) = found {
                        if *index >= 3 {
                            continue;
                        }
                        assert!(rect.expand(0.5).contains_rect(*placed), "{placed:?}");
                        let picture_h = placed.height() - caption;
                        assert!(
                            (placed.width() / picture_h - 16.0 / 9.0).abs() < 0.02,
                            "{placed:?}"
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn an_empty_playlist_draws_no_tile() {
        with_state(Some(Filter::Images), &[], None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let _ = render(&ctx, &tr, state, Vec::new());
            let out = render(&ctx, &tr, state, Vec::new());
            assert!(
                !out.controls
                    .iter()
                    .any(|(control, _)| matches!(control, Control::Tile(_)))
            );
        });
    }

    fn looks(count: usize) -> Vec<super::super::fundo::TileIn> {
        (0..count)
            .map(|index| super::super::fundo::TileIn {
                id: 1 + index as u64,
                name: format!("Fundo {index}"),
                favorite: index == 2,
                live: false,
                selected: false,
                picture: super::super::fundo::Picture::Stand {
                    field: egui::Color32::from_rgb(20, 10, 40),
                    light: egui::Color32::from_rgb(140, 80, 255),
                },
            })
            .collect()
    }

    fn with_looks<R>(looks: &[super::super::fundo::TileIn], f: impl FnOnce(&State<'_>) -> R) -> R {
        let playlists = vec!["Fundos".to_owned()];
        f(&State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Made),
            tiles: &[],
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks,
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        })
    }

    #[test]
    fn a_look_starts_with_the_first_look_the_size_of_a_file_tile() {
        let list = looks(3);
        let images = tiles(2, false);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let file = with_state(Some(Filter::Images), &images, None, |state| {
            render(&ctx, &tr, state, Vec::new());
            control(&render(&ctx, &tr, state, Vec::new()), Control::Tile(0))
        });
        with_looks(&list, |state| {
            let _ = render(&ctx, &tr, state, Vec::new());
            let out = render(&ctx, &tr, state, Vec::new());
            let first = control(&out, Control::Look(0));
            let same = |a: egui::Vec2, b: egui::Vec2| (a - b).length() < 0.01;
            assert!(same(first.size(), file.size()), "{first:?} {file:?}");
            assert!((first.left() - file.left()).abs() < 0.01);
            for index in 1..3 {
                let look = control(&out, Control::Look(index));
                assert!(same(look.size(), file.size()), "look {index}: {look:?}");
                assert!(look.left() > first.left());
            }
            let new = control(&out, Control::NewLook);
            assert!(
                new.height() < file.height() * 0.5,
                "Novo fundo is the header button, not a tile: {new:?}"
            );
            assert!(
                !out.controls
                    .iter()
                    .any(|(found, _)| matches!(found, Control::Tile(_)))
            );
            assert_eq!(click(state, Control::NewLook), [Intent::NewLook]);
            assert_eq!(
                click(state, Control::Look(1)),
                [Intent::PressLook {
                    id: 2,
                    double: false
                }]
            );
            assert_eq!(
                click_times(state, Control::Look(0), 2),
                [
                    Intent::PressLook {
                        id: 1,
                        double: false
                    },
                    Intent::PressLook {
                        id: 1,
                        double: true
                    },
                ]
            );
        });
    }

    #[test]
    fn novo_fundo_is_the_header_button_under_every_filter() {
        let images = tiles(2, false);
        for filter in [
            None,
            Some(Filter::Images),
            Some(Filter::Videos),
            Some(Filter::Made),
        ] {
            let new = with_state(filter, &images, None, |state| {
                click(state, Control::NewLook)
            });
            assert_eq!(new, [Intent::NewLook], "{filter:?}");
        }
    }

    #[test]
    fn the_header_rects_do_not_depend_on_the_filter_the_sort_or_what_is_typed() {
        let images = tiles(2, false);
        let list = looks(2);
        for screen in [
            Vec2::new(1920.0, 1080.0),
            Vec2::new(1366.0, 768.0),
            Vec2::new(1280.0, 680.0),
            Vec2::new(960.0, 510.0),
        ] {
            let rect = strip_rect(screen.x, screen.y);
            let header = |state: &State<'_>| {
                let out = settle(&fresh(), &Tr::new("pt-BR"), state, rect, screen);
                out.controls
                    .into_iter()
                    .filter(|(found, _)| {
                        !matches!(found, Control::Tile(_) | Control::Look(_) | Control::Import)
                    })
                    .collect::<Vec<_>>()
            };
            with_state(None, &images, None, |plain| {
                let rest = header(plain);
                assert!(rest.len() >= 10, "{rest:?}");
                for filter in [Filter::Images, Filter::Videos, Filter::Made] {
                    let filter = Some(filter);
                    assert_eq!(rest, header(&State { filter, ..*plain }), "{screen:?}");
                }
                let mixed = State {
                    looks: &list,
                    sort: Sort::Colour,
                    search: "azul",
                    colour_on: true,
                    ..*plain
                };
                assert_eq!(rest, header(&mixed), "{screen:?}");
                let none = State {
                    tiles: &[],
                    search: "xyzzy",
                    ..*plain
                };
                assert_eq!(rest, header(&none), "{screen:?}");
            });
        }
    }

    #[test]
    fn a_look_tile_rect_does_not_depend_on_live_or_selected() {
        let plain = looks(3);
        let mut marked = looks(3);
        marked[0].live = true;
        marked[1].selected = true;
        let draw = |list: &[super::super::fundo::TileIn]| {
            with_looks(list, |state| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let _ = render(&ctx, &tr, state, Vec::new());
                render(&ctx, &tr, state, Vec::new()).controls
            })
        };
        assert_eq!(draw(&plain), draw(&marked));
    }

    /// The intents of a left click on `entry` in look `index`'s menu.
    fn pick_look(state: &State<'_>, index: usize, entry: MenuEntry) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let frame = |events| render(&ctx, &tr, state, events);
        let _ = frame(Vec::new());
        let pos = control(&frame(Vec::new()), Control::Look(index)).center();
        let _ = frame(vec![egui::Event::PointerMoved(pos)]);
        let _ = frame(vec![press(pos, egui::PointerButton::Secondary, true)]);
        let _ = frame(vec![press(pos, egui::PointerButton::Secondary, false)]);
        let _ = frame(Vec::new());
        let out = frame(Vec::new());
        let row = control(&out, Control::Menu(entry)).center();
        let _ = frame(vec![egui::Event::PointerMoved(row)]);
        let mut intents = frame(vec![press(row, egui::PointerButton::Primary, true)]).intents;
        intents.extend(frame(vec![press(row, egui::PointerButton::Primary, false)]).intents);
        intents
    }

    #[test]
    fn each_look_menu_entry_pushes_its_intent_and_the_live_look_cannot_be_deleted() {
        let mut list = looks(2);
        list[0].live = true;
        with_looks(&list, |state| {
            assert_eq!(pick_look(state, 1, MenuEntry::Use), [Intent::UseLook(2)]);
            assert_eq!(
                pick_look(state, 1, MenuEntry::Preview),
                [Intent::PreviewLook(2)]
            );
            assert_eq!(pick_look(state, 1, MenuEntry::Edit), [Intent::EditLook(2)]);
            assert_eq!(
                pick_look(state, 1, MenuEntry::Favorite),
                [Intent::FavoriteLook(2)]
            );
            assert_eq!(
                pick_look(state, 1, MenuEntry::Delete),
                [Intent::DeleteLook(2)]
            );
            assert_eq!(pick_look(state, 0, MenuEntry::Remove), [Intent::LookOff]);
            assert!(pick_look(state, 0, MenuEntry::Delete).is_empty());
        });
    }

    fn visible_tiles(out: &Out) -> Vec<usize> {
        let mut found: Vec<usize> = out
            .controls
            .iter()
            .filter_map(|(control, _)| match control {
                Control::Tile(index) | Control::Look(index) => Some(*index),
                _ => None,
            })
            .collect();
        found.sort_unstable();
        found
    }

    fn settle(ctx: &egui::Context, tr: &Tr, state: &State<'_>, rect: Rect, screen: Vec2) -> Out {
        let _ = render_rect(
            ctx,
            tr,
            state,
            Vec::new(),
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        render_rect(
            ctx,
            tr,
            state,
            Vec::new(),
            egui::Modifiers::NONE,
            rect,
            screen,
        )
    }

    fn click_on(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        rect: Rect,
        screen: Vec2,
        control: Control,
    ) -> Out {
        let first = settle(ctx, tr, state, rect, screen);
        let pos = control_rect(&first, control).center();
        click_at(ctx, tr, state, rect, screen, pos)
    }

    fn click_at(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        rect: Rect,
        screen: Vec2,
        pos: Pos2,
    ) -> Out {
        let _ = render_rect(
            ctx,
            tr,
            state,
            vec![egui::Event::PointerMoved(pos)],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        let _ = render_rect(
            ctx,
            tr,
            state,
            vec![button(pos, true)],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        render_rect(
            ctx,
            tr,
            state,
            vec![button(pos, false)],
            egui::Modifiers::NONE,
            rect,
            screen,
        )
    }

    fn control_rect(out: &Out, control: Control) -> Rect {
        out.controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
    }

    #[test]
    fn the_grid_places_whole_tiles_and_reports_the_last_first_row() {
        let area = Rect::from_min_size(Pos2::new(8.0, 40.0), Vec2::new(900.0, 250.0));
        let tile = Vec2::new(184.0, 122.0);
        let laid = grid(area, 12, 2, 0, tile, 6.0);
        assert_eq!(laid.cols, 4);
        assert_eq!(laid.rows, 2);
        assert_eq!(laid.last_first, 1);
        assert_eq!(laid.tiles.len(), 8);
        assert_eq!(laid.tiles[0].0, 0);
        assert_eq!(laid.tiles[7].0, 7);
        let later = grid(area, 12, 2, 9, tile, 6.0);
        assert_eq!(later.first_row, 1);
        assert_eq!(later.tiles[0].0, 4);
    }

    #[test]
    fn an_arrow_moves_one_row_and_is_disabled_at_the_ends() {
        let images = tiles(12, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let screen = Vec2::new(1280.0, 680.0);
            let rect = strip_rect(screen.x, screen.y);
            let start = settle(&ctx, &tr, state, rect, screen);
            assert_eq!(visible_tiles(&start), [0, 1, 2, 3, 4]);
            let up = control_rect(&start, Control::ArrowUp);
            let down = control_rect(&start, Control::ArrowDown);
            let still_start = click_on(&ctx, &tr, state, rect, screen, Control::ArrowUp);
            assert_eq!(visible_tiles(&still_start), [0, 1, 2, 3, 4]);
            assert_eq!(control_rect(&still_start, Control::ArrowUp), up);
            assert_eq!(control_rect(&still_start, Control::ArrowDown), down);

            let row1 = click_on(&ctx, &tr, state, rect, screen, Control::ArrowDown);
            assert_eq!(visible_tiles(&row1), [5, 6, 7, 8, 9]);
            let row2 = click_on(&ctx, &tr, state, rect, screen, Control::ArrowDown);
            assert_eq!(visible_tiles(&row2), [10, 11]);
            let still_end = click_on(&ctx, &tr, state, rect, screen, Control::ArrowDown);
            assert_eq!(visible_tiles(&still_end), [10, 11]);
            assert_eq!(control_rect(&still_end, Control::ArrowUp), up);
            assert_eq!(control_rect(&still_end, Control::ArrowDown), down);
            let back = click_on(&ctx, &tr, state, rect, screen, Control::ArrowUp);
            assert_eq!(visible_tiles(&back), [5, 6, 7, 8, 9]);
        });
    }

    #[test]
    fn the_bar_stands_between_the_arrows_whatever_is_listed() {
        let mut places = Vec::new();
        for count in [0, 3, 60] {
            let images = tiles(count, false);
            with_state(Some(Filter::Images), &images, None, |state| {
                let screen = Vec2::new(1280.0, 680.0);
                let rect = strip_rect(screen.x, screen.y);
                let out = settle(&fresh(), &Tr::new("pt-BR"), state, rect, screen);
                let bar = control_rect(&out, Control::Bar);
                let up = control_rect(&out, Control::ArrowUp);
                let down = control_rect(&out, Control::ArrowDown);
                assert!(bar.height() > bar.width(), "it goes the way the rows go");
                assert!(bar.top() >= up.bottom() && bar.bottom() <= down.top());
                assert!((bar.center().x - up.center().x).abs() < 0.5);
                places.push(bar);
            });
        }
        assert!(places.windows(2).all(|pair| pair[0] == pair[1]));
    }

    #[test]
    fn bar_wheel_and_arrows_share_the_first_row() {
        let images = tiles(12, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let screen = Vec2::new(1280.0, 680.0);
            let rect = strip_rect(screen.x, screen.y);
            let _ = click_on(&ctx, &tr, state, rect, screen, Control::ArrowDown);
            let after_arrow = settle(&ctx, &tr, state, rect, screen);
            assert_eq!(visible_tiles(&after_arrow), [5, 6, 7, 8, 9]);

            let tile = control_rect(&after_arrow, Control::Tile(5)).center();
            let wheel = |delta: f32| {
                vec![
                    egui::Event::PointerMoved(tile),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Line,
                        delta: Vec2::new(0.0, delta),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]
            };
            let _ = render_rect(
                &ctx,
                &tr,
                state,
                wheel(-1.0),
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            let after_wheel = settle(&ctx, &tr, state, rect, screen);
            assert_eq!(visible_tiles(&after_wheel), [10, 11]);

            let bar = control_rect(&after_wheel, Control::Bar);
            let top = Pos2::new(bar.center().x, bar.top() + 4.0);
            let _ = render_rect(
                &ctx,
                &tr,
                state,
                vec![egui::Event::PointerMoved(top)],
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            let _ = render_rect(
                &ctx,
                &tr,
                state,
                vec![button(top, true)],
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            let after_bar = render_rect(
                &ctx,
                &tr,
                state,
                vec![button(top, false)],
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            assert_eq!(visible_tiles(&after_bar), [0, 1, 2, 3, 4]);
        });
    }

    #[test]
    fn a_trackpad_adds_small_wheel_steps_into_one_row() {
        let images = tiles(12, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let screen = Vec2::new(1280.0, 680.0);
            let rect = strip_rect(screen.x, screen.y);
            let start = settle(&ctx, &tr, state, rect, screen);
            let tile = control_rect(&start, Control::Tile(0)).center();
            let half = -(PIC_H + patmos_kit::size::CAPTION_H + patmos_kit::space::SM) / 2.0;
            let point = |delta: f32| {
                vec![
                    egui::Event::PointerMoved(tile),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0.0, delta),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]
            };
            let _ = render_rect(
                &ctx,
                &tr,
                state,
                point(half),
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            let mid = settle(&ctx, &tr, state, rect, screen);
            assert_eq!(visible_tiles(&mid), [0, 1, 2, 3, 4]);
            let _ = render_rect(
                &ctx,
                &tr,
                state,
                point(half),
                egui::Modifiers::NONE,
                rect,
                screen,
            );
            let moved = settle(&ctx, &tr, state, rect, screen);
            assert_eq!(visible_tiles(&moved), [5, 6, 7, 8, 9]);
        });
    }

    #[test]
    fn a_resize_keeps_the_first_visible_tile_in_view() {
        let images = tiles(16, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let small = Vec2::new(1280.0, 680.0);
            let small_rect = strip_rect(small.x, small.y);
            let _ = click_on(&ctx, &tr, state, small_rect, small, Control::ArrowDown);
            let before = settle(&ctx, &tr, state, small_rect, small);
            assert_eq!(visible_tiles(&before)[0], 5);

            let wide = Vec2::new(1920.0, 1080.0);
            let wide_rect = strip_rect(wide.x, wide.y);
            let after = settle(&ctx, &tr, state, wide_rect, wide);
            assert!(
                visible_tiles(&after).contains(&5),
                "{:?}",
                visible_tiles(&after)
            );
        });
    }

    #[test]
    fn changing_filter_playlist_or_folding_goes_back_to_the_first_row() {
        let images = tiles(12, false);
        let playlists = vec!["Fundos".to_owned(), "Domingo".to_owned()];
        let mut state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect(screen.x, screen.y);
        let _ = click_on(&ctx, &tr, &state, rect, screen, Control::ArrowDown);
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen))[0],
            5
        );

        state.filter = Some(Filter::Videos);
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen)),
            [0, 1, 2, 3, 4]
        );

        let _ = click_on(&ctx, &tr, &state, rect, screen, Control::ArrowDown);
        state.playlist = 1;
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen))[0],
            0
        );

        let _ = click_on(&ctx, &tr, &state, rect, screen, Control::ArrowDown);
        let folded = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 48.0));
        let _ = settle(&ctx, &tr, &state, folded, screen);
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen))[0],
            0
        );
    }

    #[test]
    fn the_drop_slot_stays_on_a_visible_cell() {
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect(screen.x, screen.y);
        let cases = [(1, 1), (5, 1), (10, 2)];
        for (count, rows) in cases {
            let images = tiles(count, false);
            let playlists = vec!["Fundos".to_owned()];
            let state = State {
                playlists: &playlists,
                playlist: 0,
                sort: Sort::Name,
                filter: Some(Filter::Images),
                tiles: &images,
                chosen: None,
                scope: Scope::default(),
                hidden: false,
                selected: &[],
                enabled: true,
                encaixe: None,
                looks: &[],
                order: &[],
                rows,
                search: "",
                colour_on: false,
                expanded: false,
            };
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let strip = strip_rect_rows(screen.x, screen.y, rows);
            let out = settle(&ctx, &tr, &state, strip, screen);
            assert!(
                strip.expand(0.5).contains_rect(out.drop_slot),
                "count {count} rows {rows}: {:?}",
                out.drop_slot
            );
            assert!(out.drop_slot.width() > 1.0);
            let _ = rect;
        }
    }

    #[test]
    fn the_tile_and_look_menus_stay_inside_the_window_for_the_four_corner_tiles() {
        let screen = Vec2::new(1280.0, 680.0);
        let window = Rect::from_min_size(Pos2::ZERO, screen);
        let images = tiles(10, false);
        let playlists = vec!["Fundos".to_owned(), "Domingo".to_owned()];
        let state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: Some(10),
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: Some(patmos_core::Encaixe::Fit),
            looks: &[],
            order: &[],
            rows: 2,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let rect = strip_rect_rows(screen.x, screen.y, 2);
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for index in [0, 4, 5, 9] {
                let ctx = fresh();
                let frame = |events| {
                    render_rect(
                        &ctx,
                        &tr,
                        &state,
                        events,
                        egui::Modifiers::NONE,
                        rect,
                        screen,
                    )
                };
                let _ = frame(Vec::new());
                let pos = control_rect(&frame(Vec::new()), Control::Tile(index)).center();
                let _ = frame(vec![egui::Event::PointerMoved(pos)]);
                let _ = frame(vec![press(pos, egui::PointerButton::Secondary, true)]);
                let _ = frame(vec![press(pos, egui::PointerButton::Secondary, false)]);
                let _ = frame(Vec::new());
                let out = frame(Vec::new());
                let menu: Vec<_> = out
                    .controls
                    .iter()
                    .filter(|(found, _)| matches!(found, Control::Menu(_)))
                    .collect();
                assert!(!menu.is_empty(), "{language} tile {index}");
                for (found, placed) in menu {
                    assert!(
                        window.contains_rect(*placed),
                        "{found:?} {placed:?} {language} tile {index}"
                    );
                }
            }
        }

        let list = looks(10);
        let playlists = vec!["Fundos".to_owned()];
        let state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Made),
            tiles: &[],
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &list,
            order: &[],
            rows: 2,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let rect = strip_rect_rows(screen.x, screen.y, 2);
        let tr = Tr::new("pt-BR");
        for index in [0, 4, 5, 9] {
            let ctx = fresh();
            let frame = |events| {
                render_rect(
                    &ctx,
                    &tr,
                    &state,
                    events,
                    egui::Modifiers::NONE,
                    rect,
                    screen,
                )
            };
            let _ = frame(Vec::new());
            let pos = control_rect(&frame(Vec::new()), Control::Look(index)).center();
            let _ = frame(vec![egui::Event::PointerMoved(pos)]);
            let _ = frame(vec![press(pos, egui::PointerButton::Secondary, true)]);
            let _ = frame(vec![press(pos, egui::PointerButton::Secondary, false)]);
            let _ = frame(Vec::new());
            let out = frame(Vec::new());
            let menu: Vec<_> = out
                .controls
                .iter()
                .filter(|(found, _)| matches!(found, Control::Menu(_)))
                .collect();
            assert!(!menu.is_empty(), "look {index}");
            for (found, placed) in menu {
                assert!(
                    window.contains_rect(*placed),
                    "{found:?} {placed:?} look {index}"
                );
            }
        }
    }

    #[test]
    fn a_shift_click_on_another_row_still_names_a_range() {
        let images = tiles(10, false);
        let playlists = vec!["Fundos".to_owned()];
        let state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 2,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect_rows(screen.x, screen.y, 2);
        let first = settle(&ctx, &tr, &state, rect, screen);
        assert!(visible_tiles(&first).contains(&7));
        let pos = control_rect(&first, Control::Tile(7)).center();
        let shift = egui::Modifiers {
            shift: true,
            ..Default::default()
        };
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: shift,
        };
        let _ = render_rect(
            &ctx,
            &tr,
            &state,
            vec![egui::Event::PointerMoved(pos)],
            shift,
            rect,
            screen,
        );
        let mut intents =
            render_rect(&ctx, &tr, &state, vec![press(true)], shift, rect, screen).intents;
        intents.extend(
            render_rect(&ctx, &tr, &state, vec![press(false)], shift, rect, screen).intents,
        );
        assert_eq!(
            intents,
            [Intent::Select {
                key: 17,
                gesture: patmos_core::Gesture::Range(17),
            }]
        );
    }

    #[test]
    fn the_rows_menu_asks_for_a_choice_and_greys_what_does_not_fit() {
        let images = tiles(4, false);
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect(screen.x, screen.y);
        with_state(Some(Filter::Images), &images, None, |state| {
            let pick = |rows| {
                let path = [Control::More, Control::Rows, Control::RowsChoice(rows)];
                click_through(state, rect, screen, &path)
            };
            assert_eq!(pick(2), [Intent::Rows(2)]);
            assert_eq!(pick(4), [], "four do not fit here");
        });
        let screen = Vec2::new(1920.0, 1080.0);
        let rect = strip_rect(screen.x, screen.y);
        with_state(None, &images, None, |state| {
            let path = [Control::Rows, Control::RowsChoice(2)];
            assert_eq!(click_through(state, rect, screen, &path), [Intent::Rows(2)]);
        });
    }

    #[test]
    fn two_rows_show_ten_tiles_at_1280() {
        let images = tiles(12, false);
        let playlists = vec!["Fundos".to_owned()];
        let state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 2,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect_rows(screen.x, screen.y, 2);
        let out = settle(&ctx, &tr, &state, rect, screen);
        assert_eq!(visible_tiles(&out), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!((rect.height() - 308.0).abs() < 0.5);
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn the_arrows_move_the_keyboard_and_only_enter_uses_a_fundo() {
        use egui::Key;
        let tr = Tr::new("pt-BR");
        let images = tiles(60, false);
        with_state(Some(Filter::Images), &images, Some(10), |state| {
            let ctx = fresh();
            let first = render(&ctx, &tr, state, Vec::new());
            let pos = control_rect(&first, Control::Tile(0)).center();
            for pressed in [true, false] {
                let _ = render(
                    &ctx,
                    &tr,
                    state,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            let now = || arrows::at(&ctx, arrows_id(), 60);
            assert_eq!(now(), Some(0), "a click puts the keyboard on the tile");
            let go = |code| render(&ctx, &tr, state, vec![key(code)]).intents;
            let mut was = 0;
            for _ in 0..40 {
                assert_eq!(go(Key::ArrowDown), []);
                let at = now().expect("a tile has the keyboard");
                assert!(at >= was);
                was = at;
                // It is in sight, whatever the strip shows.
                let out = render(&ctx, &tr, state, Vec::new());
                assert!(control_rect(&out, Control::Tile(at)).width() > 1.0);
            }
            assert!(was >= 50, "it reached the last line: {was}");
            assert_eq!(go(Key::ArrowRight), []);
            assert_eq!(now(), Some(was + 1), "← and → are the grid's by now");
            assert_eq!(
                go(Key::Enter),
                [Intent::Press {
                    key: 10 + was as i64 + 1,
                    double: true
                }]
            );
        });
    }

    #[test]
    fn down_in_the_search_goes_to_the_first_tile() {
        let tr = Tr::new("pt-BR");
        let images = tiles(20, false);
        with_state(Some(Filter::Images), &images, None, |state| {
            let ctx = fresh();
            let screen = Vec2::new(1280.0, 680.0);
            let rect = strip_rect(screen.x, screen.y);
            let _ = click_on(&ctx, &tr, state, rect, screen, Control::Search);
            assert!(ctx.text_edit_focused());
            let out = render(&ctx, &tr, state, vec![key(egui::Key::ArrowDown)]);
            assert_eq!(out.intents, []);
            assert_eq!(arrows::at(&ctx, arrows_id(), 20), Some(0));
        });
    }

    fn header_of(out: &Out) -> Vec<(Control, Rect)> {
        out.controls
            .iter()
            .filter(|(found, _)| {
                matches!(
                    found,
                    Control::Fold
                        | Control::Filter(_)
                        | Control::Search
                        | Control::Colour
                        | Control::NewLook
                        | Control::Rows
                )
            })
            .copied()
            .collect()
    }

    #[test]
    fn no_match_shows_the_message_and_the_header_does_not_move() {
        let images = tiles(2, false);
        for (language, query) in [("pt-BR", "xyzzy"), ("en", "xyzzy")] {
            with_state(Some(Filter::Images), &images, None, |open| {
                let ctx = fresh();
                let tr = Tr::new(language);
                let screen = Vec2::new(1280.0, 680.0);
                let rect = strip_rect(screen.x, screen.y);
                let shown = settle(&ctx, &tr, open, rect, screen);
                let empty_tiles: [Tile<'static>; 0] = [];
                let empty = State {
                    tiles: &empty_tiles,
                    search: query,
                    ..*open
                };
                let none = settle(&ctx, &tr, &empty, rect, screen);
                assert_eq!(header_of(&shown), header_of(&none), "{language}");
                let expect = if language == "en" {
                    "No backgrounds found."
                } else {
                    "Nenhum fundo encontrado."
                };
                let mut painted = false;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                        ..Default::default()
                    },
                    |ui| {
                        let _ = show(
                            ui,
                            rect,
                            super::super::window_metrics(screen, super::super::SizeChoice::Auto),
                            &tr,
                            &empty,
                        );
                    },
                )
                .shapes
                .iter()
                .for_each(|clipped| {
                    if let egui::Shape::Text(text) = &clipped.shape
                        && text.galley.text() == expect
                    {
                        painted = true;
                    }
                });
                assert!(painted, "{language} shows {expect}");
                assert!(
                    !none
                        .controls
                        .iter()
                        .any(|(found, _)| matches!(found, Control::Tile(_))),
                    "{language}"
                );
            });
        }
    }

    #[test]
    fn a_new_query_goes_back_to_the_first_row() {
        let images = tiles(12, false);
        let playlists = vec!["Fundos".to_owned()];
        let mut state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let rect = strip_rect(screen.x, screen.y);
        let _ = click_on(&ctx, &tr, &state, rect, screen, Control::ArrowDown);
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen))[0],
            5
        );
        state.search = "Nuvens";
        assert_eq!(
            visible_tiles(&settle(&ctx, &tr, &state, rect, screen))[0],
            0
        );
    }

    #[test]
    fn typing_in_the_search_field_reports_the_word() {
        with_state(Some(Filter::Images), &tiles(2, false), None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let first = settle(
                &ctx,
                &tr,
                state,
                strip_rect(1280.0, 680.0),
                Vec2::new(1280.0, 680.0),
            );
            let pos = control(&first, Control::Search).center();
            let _ = render(&ctx, &tr, state, vec![egui::Event::PointerMoved(pos)]);
            let _ = render(&ctx, &tr, state, vec![button(pos, true)]);
            let _ = render(&ctx, &tr, state, vec![button(pos, false)]);
            let typed = render(&ctx, &tr, state, vec![egui::Event::Text("azul".to_owned())]);
            assert!(
                typed.intents.contains(&Intent::Search("azul".to_owned())),
                "{:?}",
                typed.intents
            );
        });
    }

    #[test]
    fn space_in_the_search_field_types_a_space() {
        with_state(Some(Filter::Images), &tiles(2, false), None, |state| {
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let first = settle(
                &ctx,
                &tr,
                state,
                strip_rect(1280.0, 680.0),
                Vec2::new(1280.0, 680.0),
            );
            let pos = control(&first, Control::Search).center();
            let _ = render(&ctx, &tr, state, vec![egui::Event::PointerMoved(pos)]);
            let _ = render(&ctx, &tr, state, vec![button(pos, true)]);
            let _ = render(&ctx, &tr, state, vec![button(pos, false)]);
            let typed = render(
                &ctx,
                &tr,
                state,
                vec![key(egui::Key::Space), egui::Event::Text(" ".to_owned())],
            );
            assert!(
                typed.intents.contains(&Intent::Search(" ".to_owned())),
                "{:?}",
                typed.intents
            );
            assert!(
                !typed
                    .intents
                    .iter()
                    .any(|intent| matches!(intent, Intent::Press { .. })),
                "{:?}",
                typed.intents
            );
        });
    }

    #[test]
    fn enter_esc_and_a_tile_click_leave_the_search_field() {
        with_state(Some(Filter::Images), &tiles(2, false), None, |state| {
            let leave = |how: &str| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let screen = Vec2::new(1280.0, 680.0);
                let rect = strip_rect(screen.x, screen.y);
                let first = settle(&ctx, &tr, state, rect, screen);
                let search = control(&first, Control::Search).center();
                let tile = control(&first, Control::Tile(0)).center();
                let _ = render(&ctx, &tr, state, vec![egui::Event::PointerMoved(search)]);
                let _ = render(&ctx, &tr, state, vec![button(search, true)]);
                let _ = render(&ctx, &tr, state, vec![button(search, false)]);
                assert!(ctx.text_edit_focused(), "the field starts focused ({how})");
                let out = match how {
                    "enter" => render(&ctx, &tr, state, vec![key(egui::Key::Enter)]),
                    "esc" => render(&ctx, &tr, state, vec![key(egui::Key::Escape)]),
                    _ => {
                        let _ = render(&ctx, &tr, state, vec![egui::Event::PointerMoved(tile)]);
                        let _ = render(&ctx, &tr, state, vec![button(tile, true)]);
                        render(&ctx, &tr, state, vec![button(tile, false)])
                    }
                };
                let _ = render(&ctx, &tr, state, Vec::new());
                assert!(!ctx.text_edit_focused(), "{how} leaves the field");
                if how != "tile" {
                    assert!(
                        !out.intents.iter().any(|intent| matches!(
                            intent,
                            Intent::Press { .. } | Intent::Publish(_)
                        )),
                        "{how} puts nothing on air: {:?}",
                        out.intents
                    );
                }
            };
            leave("enter");
            leave("esc");
            leave("tile");
        });
    }

    #[test]
    fn the_expanded_header_fits_at_1280_and_960_in_both_languages() {
        let images = tiles(16, false);
        for screen in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let rect = expanded_rect(screen.x, screen.y);
            for language in ["pt-BR", "en"] {
                let playlists = vec!["Fundos".to_owned(), "Domingo".to_owned()];
                let state = State {
                    playlists: &playlists,
                    playlist: 0,
                    sort: Sort::Name,
                    filter: Some(Filter::Images),
                    tiles: &images,
                    chosen: None,
                    scope: Scope::default(),
                    hidden: false,
                    selected: &[],
                    enabled: true,
                    encaixe: None,
                    looks: &[],
                    order: &[],
                    rows: 1,
                    search: "",
                    colour_on: false,
                    expanded: true,
                };
                let ctx = fresh();
                let tr = Tr::new(language);
                let out = settle(&ctx, &tr, &state, rect, screen);
                for (control, found) in &out.controls {
                    if matches!(control, Control::Rows | Control::RowsChoice(_)) {
                        panic!("{language} {screen:?}: rows is drawn while expanded");
                    }
                    assert!(
                        rect.contains_rect(found.shrink(0.5)),
                        "{language} {screen:?} {control:?} {found:?} not in {rect:?}"
                    );
                }
                let fold = control(&out, Control::Fold);
                let search = control(&out, Control::Search);
                let expand = control(&out, Control::Expand);
                assert!(
                    search.top() >= fold.bottom() - 0.5,
                    "{language} {screen:?}: search is on the second line"
                );
                assert!(
                    expand.bottom() <= search.top() + 0.5,
                    "{language} {screen:?}: expand stays on the first line"
                );
                assert!(
                    visible_tiles(&out).len() > 5,
                    "{language} {screen:?}: {:?}",
                    visible_tiles(&out)
                );
            }
        }
    }

    #[test]
    fn expanding_and_collapsing_keeps_the_first_visible_tile_in_view() {
        let images = tiles(24, false);
        let playlists = vec!["Fundos".to_owned()];
        let mut state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: false,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let docked = strip_rect(screen.x, screen.y);
        let _ = click_on(&ctx, &tr, &state, docked, screen, Control::ArrowDown);
        let before = settle(&ctx, &tr, &state, docked, screen);
        let first = visible_tiles(&before)[0];
        assert_eq!(first, 5);

        state.expanded = true;
        let expanded = expanded_rect(screen.x, screen.y);
        let open = settle(&ctx, &tr, &state, expanded, screen);
        assert!(
            visible_tiles(&open).contains(&first),
            "{:?}",
            visible_tiles(&open)
        );

        state.expanded = false;
        let back = settle(&ctx, &tr, &state, docked, screen);
        assert!(
            visible_tiles(&back).contains(&first),
            "{:?}",
            visible_tiles(&back)
        );
    }

    #[test]
    fn escape_in_the_expanded_search_leaves_the_field() {
        let images = tiles(4, false);
        let playlists = vec!["Fundos".to_owned()];
        let state = State {
            playlists: &playlists,
            playlist: 0,
            sort: Sort::Name,
            filter: Some(Filter::Images),
            tiles: &images,
            chosen: None,
            scope: Scope::default(),
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: None,
            looks: &[],
            order: &[],
            rows: 1,
            search: "",
            colour_on: false,
            expanded: true,
        };
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1280.0, 680.0);
        let rect = expanded_rect(screen.x, screen.y);
        let drawn = settle(&ctx, &tr, &state, rect, screen);
        let search = control(&drawn, Control::Search).center();
        let _ = render_rect(
            &ctx,
            &tr,
            &state,
            vec![egui::Event::PointerMoved(search)],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        let press = |pressed| egui::Event::PointerButton {
            pos: search,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render_rect(
            &ctx,
            &tr,
            &state,
            vec![press(true)],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        let _ = render_rect(
            &ctx,
            &tr,
            &state,
            vec![press(false)],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        assert!(ctx.text_edit_focused(), "the search field takes the click");
        let _ = render_rect(
            &ctx,
            &tr,
            &state,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: Some(egui::Key::Escape),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            egui::Modifiers::NONE,
            rect,
            screen,
        );
        assert!(!ctx.text_edit_focused(), "Esc leaves the search field");
    }
}
