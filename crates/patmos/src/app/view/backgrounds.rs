//! The fundos strip: a header and one row of background tiles.
//!
//! The header is a fold button, the "Fundos" label, the playlist and Imagens / Vídeos. The tiles
//! are one horizontal row; what does not fit scrolls sideways. A plain click or double click is
//! [`Intent::Press`]: the application runs it through the centre's on-air rule. Ctrl/Cmd- and
//! Shift-click only change the selection. A right click selects the tile and opens its menu:
//! publish, take the background off, the selection's encaixe, preview.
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
    self, Button, Icon, IconButton, Metrics, Segmented, Size, TextRole, ThemeExt, Variant, Width,
};

use crate::i18n::Tr;

use super::run_order::{
    ITEM_MENU_W, MenuAction, Swatch, encaixe_menu, entry_label, paint_swatch, show_entries,
};

/// Below this strip width (design points) the header uses its compact widths.
const FUNDOS_WIDE: f32 = 1000.0;

/// Which kind of file the row lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tab {
    Images,
    Videos,
}

impl Tab {
    const ALL: [Self; 2] = [Self::Images, Self::Videos];

    fn index(self) -> usize {
        match self {
            Self::Images => 0,
            Self::Videos => 1,
        }
    }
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

#[derive(Clone, Copy)]
pub(crate) struct State<'a> {
    pub playlists: &'a [String],
    /// Index in `playlists`.
    pub playlist: usize,
    pub tab: Tab,
    /// The files of that kind in that playlist.
    pub tiles: &'a [Tile<'a>],
    /// The media chosen as the background, when it is among the tiles.
    pub chosen: Option<i64>,
    /// The output is black or its background is hidden (F3, F4): the chosen tile is not seen.
    pub hidden: bool,
    /// The selected files, when the selection is this strip's.
    pub selected: &'a [i64],
    pub enabled: bool,
    /// The selected files' encaixe, when they all share one.
    pub encaixe: Option<patmos_core::Encaixe>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// Fold or open the strip. The shell stores it and changes this rectangle.
    ToggleFold,
    Playlist(usize),
    Tab(Tab),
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
    /// The tile menu's encaixe, written onto the selection.
    SetEncaixe(patmos_core::Encaixe),
    /// "Visualizar" in the tile menu, on an image or a video.
    Preview(i64),
}

/// A control the strip drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Fold,
    Playlist,
    Tab(Tab),
    Tile(usize),
    /// An entry of the open tile menu.
    Menu(MenuEntry),
}

/// The entries of a tile's menu, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MenuEntry {
    Use,
    Remove,
    /// The "Encaixe do arquivo" row that opens the modes.
    Fit,
    /// A mode inside that submenu.
    Mode(EncaixeMode),
    Preview,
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

/// Label, playlist and kind widths at scale 1. The wide set starts at [`FUNDOS_WIDE`].
fn header_widths(strip_width: f32, metrics: Metrics) -> (f32, f32, f32) {
    if strip_width / metrics.scale >= FUNDOS_WIDE {
        (120.0, 160.0, 200.0)
    } else {
        (104.0, 96.0, 136.0)
    }
}

struct Row {
    rect: Rect,
    picture_h: f32,
    width: f32,
    caption: f32,
    gap: f32,
}

/// The tile row under the header. `None` when the strip is folded down to the header.
fn tile_row(strip: Rect, metrics: Metrics) -> Option<Row> {
    let pad = metrics.space(patmos_kit::space::MD);
    let gap = metrics.space(patmos_kit::space::SM);
    let inner = strip.shrink(pad);
    let top = inner.top() + metrics.px(patmos_kit::size::CONTROL) + gap;
    let rect = Rect::from_min_max(Pos2::new(inner.left(), top), inner.max);
    let caption = metrics.px(patmos_kit::size::CAPTION_H);
    let picture_h = rect.height() - caption;
    if picture_h <= 1.0 || rect.width() <= 1.0 {
        return None;
    }
    Some(Row {
        rect,
        picture_h,
        width: picture_h * 16.0 / 9.0,
        caption,
        gap,
    })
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
    header(ui, rect, metrics, tr, state, &mut out);
    if let Some(row) = tile_row(rect, metrics) {
        tiles(ui, row, metrics, tr, state, &mut out);
    }
    out
}

fn header(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let pad = metrics.space(patmos_kit::space::MD);
    let gap = metrics.space(patmos_kit::space::SM);
    let inner = rect.shrink(pad);
    let head = Rect::from_min_size(
        inner.min,
        Vec2::new(inner.width(), metrics.px(patmos_kit::size::CONTROL)),
    );
    let mut row = at(ui, head, "fundos-head");
    let (label_w, playlist_w, kind_w) = header_widths(rect.width(), metrics);
    let heading = tr.t("bg-heading");
    // Down while the row is open, right while the strip is only the header.
    let caret = if tile_row(rect, metrics).is_some() {
        Icon::CaretDown
    } else {
        Icon::CaretRight
    };
    let fold = IconButton::new(caret, &heading)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(state.enabled)
        .show(&mut row, metrics, "fundos-fold");
    out.controls.push((Control::Fold, fold.rect));
    if fold.intent.is_some() {
        out.intents.push(Intent::ToggleFold);
    }
    row.add_space(gap);
    let theme = ui.theme();
    patmos_kit::paint_text(
        &row,
        Rect::from_min_size(
            row.cursor().min,
            Vec2::new(metrics.px(label_w), head.height()),
        ),
        &heading,
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    row.add_space(metrics.px(label_w));
    playlist_button(&mut row, metrics, state, playlist_w, out);
    row.add_space(gap);
    kind_bar(&mut row, metrics, tr, state, kind_w, out);
}

fn kind_bar(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    width: f32,
    out: &mut Out,
) {
    let images = tr.t("bg-tab-images");
    let videos = tr.t("bg-tab-videos");
    let labels = [images.as_str(), videos.as_str()];
    let response = patmos_kit::segmented(
        ui,
        metrics,
        "fundos-kind",
        Segmented {
            labels: &labels,
            selected: state.tab.index(),
            enabled: state.enabled,
            width,
        },
    );
    let slice = response.rect.width() / Tab::ALL.len() as f32;
    for (index, tab) in Tab::ALL.into_iter().enumerate() {
        out.controls.push((
            Control::Tab(tab),
            Rect::from_min_size(
                Pos2::new(
                    response.rect.left() + slice * index as f32,
                    response.rect.top(),
                ),
                Vec2::new(slice, response.rect.height()),
            ),
        ));
    }
    if let Some(patmos_kit::SegmentIntent::Select(index)) = response.intent
        && let Some(tab) = Tab::ALL.get(index)
        && *tab != state.tab
    {
        out.intents.push(Intent::Tab(*tab));
    }
}

fn playlist_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    state: &State<'_>,
    playlist_w: f32,
    out: &mut Out,
) {
    let id = egui::Id::unique("fundos-playlist-menu");
    let current = state
        .playlists
        .get(state.playlist)
        .map(String::as_str)
        .unwrap_or("");
    let text_w = (metrics.px(playlist_w)
        - metrics.space(patmos_kit::space::MD) * 2.0
        - patmos_kit::icon_size(metrics)
        - metrics.space(patmos_kit::space::SM))
    .max(0.0);
    let fitted = patmos_kit::ellipsize(ui, current, metrics.font(TextRole::Small), text_w);
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let button = Button::new(&fitted)
        .size(Size::Sm)
        .width(Width::Fixed(playlist_w))
        .icon(Icon::CaretDown)
        .on(open)
        .enabled(state.enabled)
        .show(ui, metrics, "fundos-playlist");
    out.controls.push((Control::Playlist, button.rect));
    if button.intent.is_some() {
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    if !state.enabled {
        egui::Popup::close_id(ui.ctx(), id);
        return;
    }
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        return;
    }
    let theme = ui.theme();
    let font = metrics.font(TextRole::Body);
    let widest = state
        .playlists
        .iter()
        .map(|name| {
            ui.painter()
                .layout_no_wrap(name.clone(), font.clone(), theme.text.primary)
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);
    let menu_w = (widest / metrics.scale
        + patmos_kit::space::MD * 2.0
        + patmos_kit::size::ICON
        + patmos_kit::space::SM)
        .max(playlist_w);
    let popup = egui::Popup::new(id, ui.ctx().clone(), button.rect, ui.layer_id())
        .gap(metrics.space(patmos_kit::space::XXS))
        .align(egui::RectAlign::BOTTOM_START)
        .open_memory(None);
    let mut picked = None;
    let _ = patmos_kit::Menu::new(menu_w).show(popup, metrics, &theme, |body| {
        for (index, name) in state.playlists.iter().enumerate() {
            if body
                .item(name)
                .check(Some(index == state.playlist))
                .show()
                .intent
                .is_some()
            {
                picked = Some(index);
                body.close();
            }
        }
    });
    if let Some(index) = picked {
        out.intents.push(Intent::Playlist(index));
    }
}

fn tiles(ui: &mut egui::Ui, row: Row, metrics: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if state.tiles.is_empty() {
        out.drop_slot = Rect::from_min_size(
            row.rect.min,
            Vec2::new(row.width, row.picture_h + row.caption),
        );
        let id = match state.tab {
            Tab::Images => "bg-empty-images",
            Tab::Videos => "bg-empty-videos",
        };
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(
                row.rect.min,
                Vec2::new(row.rect.width(), metrics.px(patmos_kit::size::CONTROL)),
            ),
            &tr.t(id),
            metrics.font(TextRole::Small),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        return;
    }
    let mut list = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("fundos-tiles")
            .max_rect(row.rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    list.set_clip_rect(row.rect);
    // A vertical wheel scrolls this horizontal row. The bar stays hidden so it cannot
    // shrink the row or the strip.
    list.style_mut().always_scroll_the_only_direction = true;
    let count = state.tiles.len();
    let content_w = count as f32 * row.width + (count - 1) as f32 * row.gap;
    let content_w = content_w.max(row.rect.width());
    egui::ScrollArea::horizontal()
        .id_salt("fundos-scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut list, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let (band, _) =
                ui.allocate_exact_size(Vec2::new(content_w, row.rect.height()), Sense::hover());
            out.drop_slot = super::drop_slot::landing_rect(super::drop_slot::Slot::FundosTile {
                origin: band.left_top(),
                tile: Vec2::new(row.width, row.picture_h + row.caption),
                gap: row.gap,
                count,
            });
            for (index, tile) in state.tiles.iter().enumerate() {
                let x = band.left() + index as f32 * (row.width + row.gap);
                let picture = Rect::from_min_size(
                    Pos2::new(x, band.top()),
                    Vec2::new(row.width, row.picture_h),
                );
                paint_tile(
                    ui,
                    picture,
                    row.caption,
                    metrics,
                    tr,
                    state,
                    index,
                    tile,
                    out,
                );
            }
        });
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
    index: usize,
    tile: &Tile<'_>,
    out: &mut Out,
) {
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
    out.controls.push((Control::Tile(index), tile_rect));
    if response.secondary_clicked() {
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
                double: response.double_clicked(),
            }
        });
    }
    tile_menu(ui, &response, picture, metrics, tr, state, tile.key, out);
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
    picture: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    key: i64,
    out: &mut Out,
) {
    let open = if !state.enabled {
        Some(egui::SetOpenCommand::Bool(false))
    } else if response.secondary_clicked() {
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
    let remove = tr.t("bg-menu-remove");
    let preview = tr.t("bg-preview");
    let fit = encaixe_menu(state.encaixe);
    let fit_label = entry_label(tr, fit.text);
    let fit_value = fit.value.map(|text| entry_label(tr, text));
    let row_w = metrics.px(ITEM_MENU_W);
    let mut picked = None;
    let mut placed = Vec::new();
    let _ = patmos_kit::Menu::new(ITEM_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        let shown = body.item(&use_label).show();
        placed.push((MenuEntry::Use, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::Publish(key));
            body.close();
        }
        let shown = body.item(&remove).key(Some("F4")).show();
        placed.push((MenuEntry::Remove, shown.rect));
        if shown.intent.is_some() {
            picked = Some(Intent::Unpublish);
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
            preview: false,
        }
    }

    fn strip_rect(w: f32, h: f32) -> Rect {
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
        super::super::shell::regions(
            window,
            open_visibility(),
            super::super::window_metrics(window.size(), super::super::SizeChoice::Auto),
            super::super::shell::Centre {
                open: super::super::shell::OpenItem::Song,
                busy: super::super::shell::Busy::None,
                page: false,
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
        tab: Tab,
        tiles: &[Tile<'_>],
        chosen: Option<i64>,
        f: impl FnOnce(&State<'_>) -> R,
    ) -> R {
        let playlists = vec!["Fundos".to_owned(), "Domingo".to_owned()];
        f(&State {
            playlists: &playlists,
            playlist: 0,
            tab,
            tiles,
            chosen,
            hidden: false,
            selected: &[],
            enabled: true,
            encaixe: Some(patmos_core::Encaixe::Fit),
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
    fn header_widths_switch_at_1000_and_the_widgets_use_them() {
        let metrics = Metrics::new(1.0);
        assert_eq!(header_widths(1000.0, metrics), (120.0, 160.0, 200.0));
        assert_eq!(header_widths(999.0, metrics), (104.0, 96.0, 136.0));

        let images = tiles(1, false);
        let screen = Vec2::new(1280.0, 680.0);
        for (width, label_w, playlist_w, kind_w) in
            [(1000.0, 120.0, 160.0, 200.0), (999.0, 104.0, 96.0, 136.0)]
        {
            let rect = Rect::from_min_size(Pos2::new(40.0, 40.0), Vec2::new(width, 176.0));
            with_state(Tab::Images, &images, None, |state| {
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
                let fold = control(&out, Control::Fold);
                let playlist = control(&out, Control::Playlist);
                let kind = control(&out, Control::Tab(Tab::Images)).width()
                    + control(&out, Control::Tab(Tab::Videos)).width();
                assert!(
                    (playlist.width() - playlist_w).abs() < 0.5,
                    "playlist {width}: {}",
                    playlist.width()
                );
                assert!(
                    (kind - kind_w).abs() < 0.5,
                    "kind {width}: {kind} vs {kind_w}"
                );
                let gap = metrics.space(patmos_kit::space::SM);
                assert!(
                    (playlist.left() - fold.right() - gap - label_w).abs() < 1.0,
                    "label slot {width}"
                );
            });
        }
    }

    #[test]
    fn the_row_fits_three_tiles_at_1280_and_at_1920() {
        let metrics = Metrics::new(1.0);
        let images = tiles(8, false);
        // 1920×1080 draws the 1280 design at 1.5, so the strip holds the same three tiles.
        for (screen, expect) in [
            (Vec2::new(1920.0, 1080.0), 3),
            (Vec2::new(1280.0, 680.0), 3),
        ] {
            let rect = strip_rect(screen.x, screen.y);
            with_state(Tab::Images, &images, None, |state| {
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
            with_state(Tab::Videos, &images, chosen, |state| {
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
        assert_eq!(plain.controls, hovered.controls);
        assert_eq!(rect, strip_rect(1280.0, 680.0));
    }

    #[test]
    fn the_header_fits_without_the_encaixe_at_1280_and_960_in_both_languages() {
        let images = tiles(1, false);
        for screen in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let rect = strip_rect(screen.x, screen.y);
            let metrics = super::super::window_metrics(screen, super::super::SizeChoice::Auto);
            for (language, heading, kinds) in [
                ("pt-BR", "Fundos", ["Imagens", "Vídeos"]),
                ("en", "Backgrounds", ["Images", "Videos"]),
            ] {
                with_state(Tab::Images, &images, None, |state| {
                    let ctx = fresh();
                    let tr = Tr::new(language);
                    let mut measured = None;
                    for _ in 0..2 {
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                                ..Default::default()
                            },
                            |ui| {
                                let out = show(ui, rect, metrics, &tr, state);
                                let width = |text: &str, font| {
                                    ui.painter()
                                        .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
                                        .size()
                                        .x
                                };
                                let (label_w, _, kind_w) = header_widths(rect.width(), metrics);
                                let kind_inner =
                                    metrics.px(kind_w) / 2.0 - metrics.space(patmos_kit::space::MD);
                                let small = metrics.font(TextRole::Small);
                                measured = Some((
                                    width(heading, metrics.strong(TextRole::Body))
                                        <= metrics.px(label_w),
                                    kinds
                                        .iter()
                                        .all(|kind| width(kind, small.clone()) <= kind_inner),
                                    control(&out, Control::Tab(Tab::Videos)).right()
                                        <= rect.right() - metrics.space(patmos_kit::space::MD)
                                            + 0.5,
                                ));
                            },
                        )
                        .drop_without_applying_deltas();
                    }
                    let (label, kinds, inside) = measured.expect("measured");
                    assert!(label, "{heading} at {screen:?}");
                    assert!(kinds, "{kinds:?} at {screen:?}");
                    assert!(inside, "{language} header at {screen:?}");
                });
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
    fn each_tile_menu_entry_pushes_its_intent() {
        let images = tiles(3, false);
        with_state(Tab::Images, &images, None, |state| {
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
                with_state(Tab::Images, &images, Some(10), |state| {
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
                        assert_eq!(menu.len(), 8, "{language} {screen:?} tile {index}");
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
        with_state(Tab::Images, &images, None, |state| {
            assert_eq!(click(state, Control::Fold), [Intent::ToggleFold]);
        });
    }

    #[test]
    fn tabs_become_intents_and_the_open_tab_is_not_one() {
        let images = tiles(3, false);
        with_state(Tab::Images, &images, None, |state| {
            assert_eq!(
                click(state, Control::Tab(Tab::Videos)),
                [Intent::Tab(Tab::Videos)]
            );
            assert!(click(state, Control::Tab(Tab::Images)).is_empty());
        });
    }

    #[test]
    fn a_click_on_a_thumbnail_is_a_press_for_the_on_air_rule() {
        let images = tiles(3, false);
        with_state(Tab::Images, &images, Some(11), |state| {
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
        with_state(Tab::Images, &images, None, |state| {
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
                    tab: Tab::Images,
                    tiles: &[],
                    chosen,
                    hidden,
                    selected,
                    enabled: true,
                    encaixe: None,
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
                        let row = tile_row(rect, metrics).expect("a row");
                        let font = metrics.font(TextRole::Small);
                        let shown = patmos_kit::ellipsize(ui, &full, font.clone(), row.width);
                        let width = ui
                            .painter()
                            .layout_no_wrap(shown.clone(), font, egui::Color32::WHITE)
                            .size()
                            .x;
                        fits = Some((shown != full, width <= row.width + 0.5));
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
        with_state(Tab::Images, &images, None, |state| {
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
        assert_eq!(height(Tab::Images, false), height(Tab::Videos, true));
    }

    #[test]
    fn tiles_are_16_9_and_stay_inside_the_strip_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let videos = tiles(4, true);
            with_state(Tab::Videos, &videos, Some(10), |state| {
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
        with_state(Tab::Images, &[], None, |state| {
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
}
