//! The backgrounds panel, drawn in the fundos strip.
//!
//! A playlist drop-down, the tabs Imagens and Vídeos, then the thumbnails of that kind in the
//! picked playlist, two to a row. The chosen one is solid blue. A video carries a ↻ mark and a
//! "Pré-visualizar" button.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. What a pick does to the
//! output is the application's.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, Segmented};

use super::run_order::{Swatch, paint_swatch};

const BG_COLUMNS: usize = 2;
const BG_FOOTER_H: f32 = 70.0;
const BG_BUTTON_W: f32 = 112.0;
const BG_PREVIEW_H: f32 = 22.0;
const BG_LOOP_MARK: f32 = 16.0;

/// Which kind of file the grid lists.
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
    /// Stored pixel size. Nothing keeps the 16:9 tile.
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
    pub enabled: bool,
    /// The selected files' encaixe, when they all share one.
    pub encaixe: Option<patmos_core::Encaixe>,
    pub can_publish: bool,
    pub can_unpublish: bool,
    /// The file Publicar would send: the selection, when there is one.
    pub open: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Playlist(usize),
    Tab(Tab),
    /// A click on a thumbnail selects it. It does not put it on the output.
    Select {
        key: i64,
        gesture: patmos_core::Gesture<i64>,
    },
    /// Publicar: that file becomes the background.
    Publish(i64),
    /// Despublicar: the background override comes off.
    Unpublish,
    /// The four modes, written onto the selection.
    SetEncaixe(patmos_core::Encaixe),
    /// "Pré-visualizar" on an image or a video.
    Preview(i64),
}

/// A control the panel drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Playlist,
    Tab(Tab),
    Tile(usize),
    Preview(usize),
    /// One of the four encaixe modes in the footer, left to right.
    Mode(usize),
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
    /// The tile a library drop would append. Empty when the panel has no area.
    pub drop_slot: Rect,
}

/// The height of one tile of `width`: the 16:9 thumbnail, the name and the preview button. The
/// same for an image and a video (Still).
pub(crate) fn tile_height(width: f32, metrics: Metrics) -> f32 {
    width * 9.0 / 16.0
        + metrics.px(patmos_kit::size::CAPTION_H)
        + metrics.px(patmos_kit::space::MD) * 0.5
        + metrics.px(BG_PREVIEW_H)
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
    ui.painter().rect_filled(rect, 0, ui.theme().surface.panel);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("backgrounds-panel")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    let pad = metrics.px(patmos_kit::space::MD);
    let gap = metrics.px(patmos_kit::space::SM);
    let inner = rect.shrink(pad);
    let field = Rect::from_min_size(
        inner.min,
        Vec2::new(inner.width(), metrics.px(patmos_kit::size::CONTROL)),
    );
    playlist_box(&mut child, field, metrics, state, &mut out);
    let tabs = Rect::from_min_size(
        Pos2::new(inner.left(), field.bottom() + gap),
        Vec2::new(inner.width(), metrics.px(patmos_kit::size::CONTROL)),
    );
    tab_bar(&mut child, tabs, metrics, tr, state, &mut out);
    let footer_h = metrics.px(BG_FOOTER_H);
    let list = Rect::from_min_max(
        Pos2::new(inner.left(), tabs.bottom() + gap),
        Pos2::new(
            inner.right(),
            (inner.bottom() - footer_h - gap).max(tabs.bottom() + gap),
        ),
    );
    grid(&mut child, list, metrics, tr, state, &mut out);
    let footer = Rect::from_min_max(Pos2::new(inner.left(), list.bottom() + gap), inner.max);
    footer_bar(&mut child, footer, metrics, tr, state, &mut out);
    out
}

fn background_menu(
    _ui: &mut egui::Ui,
    response: &egui::Response,
    metrics: Metrics,
    tr: &Tr,
    mode: Option<patmos_core::Encaixe>,
    key: i64,
    out: &mut Out,
) {
    let publish = tr.t("run-announce-publish");
    let unpublish = tr.t("viewer-image-remove");
    let fill = tr.t("encaixe-fill");
    let fit = tr.t("encaixe-fit");
    let stretch = tr.t("encaixe-stretch");
    let original = tr.t("encaixe-original");
    let modes = [
        (fill.as_str(), patmos_core::Encaixe::Fill),
        (fit.as_str(), patmos_core::Encaixe::Fit),
        (stretch.as_str(), patmos_core::Encaixe::Stretch),
        (original.as_str(), patmos_core::Encaixe::Original),
    ];
    let mut picked = Vec::new();
    patmos_kit::Menu::new(180.0).show(
        egui::Popup::context_menu(response),
        metrics,
        &response.theme(),
        |body| {
            if body.item(&publish).show().intent.is_some() {
                picked.push(Intent::Publish(key));
                body.close();
            }
            if body.item(&unpublish).show().intent.is_some() {
                picked.push(Intent::Unpublish);
                body.close();
            }
            for (index, (label, value)) in modes.iter().enumerate() {
                if body
                    .item(label)
                    .separator(index == 0)
                    .check(Some(mode == Some(*value)))
                    .show()
                    .intent
                    .is_some()
                {
                    picked.push(Intent::SetEncaixe(*value));
                    body.close();
                }
            }
        },
    );
    out.intents.extend(picked);
}

fn footer_bar(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let publish = tr.t("run-announce-publish");
    let unpublish = tr.t("viewer-image-remove");
    let height = metrics.px(patmos_kit::size::CONTROL);
    let gap = metrics.px(patmos_kit::space::SM);
    let modes = Rect::from_min_size(area.min, Vec2::new(area.width(), height));
    let cell = modes.width() / 4.0;
    for index in 0..4 {
        out.controls.push((
            Control::Mode(index),
            Rect::from_min_size(
                Pos2::new(modes.left() + index as f32 * cell, modes.top()),
                Vec2::new(cell, height),
            ),
        ));
    }
    let fill = tr.t("encaixe-fill");
    let fit = tr.t("encaixe-fit");
    let stretch = tr.t("encaixe-stretch");
    let original = tr.t("encaixe-original");
    let labels: [&str; 4] = [&fill, &fit, &stretch, &original];
    let choices = [
        patmos_core::Encaixe::Fill,
        patmos_core::Encaixe::Fit,
        patmos_core::Encaixe::Stretch,
        patmos_core::Encaixe::Original,
    ];
    let selected = state
        .encaixe
        .and_then(|mode| choices.iter().position(|stored| *stored == mode));
    let mut choice = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("bg-encaixe")
            .max_rect(modes)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    choice.set_clip_rect(modes);
    let picked = patmos_kit::choice_grid(
        &mut choice,
        metrics,
        "bg-encaixe",
        patmos_kit::ChoiceGrid {
            labels: &labels,
            selected,
            columns: 4,
            enabled: state.enabled,
            width: modes.width() / metrics.scale,
        },
    );
    if let Some(patmos_kit::ChoiceIntent::Choose(index)) = picked.intent
        && let Some(mode) = choices.get(index)
    {
        out.intents.push(Intent::SetEncaixe(*mode));
    }
    let y = modes.bottom() + gap;
    let button_w = metrics.px(BG_BUTTON_W);
    let unpublish_rect = Rect::from_min_size(
        Pos2::new(area.right() - button_w, y),
        Vec2::new(button_w, height),
    );
    let publish_rect = Rect::from_min_size(
        Pos2::new(unpublish_rect.left() - gap - button_w, y),
        Vec2::new(button_w, height),
    );
    let press = |ui: &mut egui::Ui, rect: Rect, label: &str, enabled: bool, salt: &str| {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        patmos_kit::Button::new(label)
            .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
            .enabled(enabled)
            .show(&mut child, metrics, salt)
            .intent
            .is_some()
    };
    let key = state.open;
    if press(ui, publish_rect, &publish, state.can_publish, "bg-publish")
        && let Some(key) = key
    {
        out.intents.push(Intent::Publish(key));
    }
    if press(
        ui,
        unpublish_rect,
        &unpublish,
        state.can_unpublish,
        "bg-unpublish",
    ) {
        out.intents.push(Intent::Unpublish);
    }
}

fn playlist_box(ui: &mut egui::Ui, area: Rect, metrics: Metrics, state: &State<'_>, out: &mut Out) {
    out.controls.push((Control::Playlist, area));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("backgrounds-playlist")
            .max_rect(area)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let current = state
        .playlists
        .get(state.playlist)
        .map(String::as_str)
        .unwrap_or_default();
    let picked = patmos_kit::select(
        &mut child,
        metrics,
        "backgrounds-playlist-box",
        patmos_kit::Select::new(current, state.playlists)
            .selected(Some(state.playlist))
            .enabled(state.enabled),
    )
    .intent;
    if let Some(patmos_kit::SelectIntent::Pick(index)) = picked {
        out.intents.push(Intent::Playlist(index));
    }
}

fn tab_bar(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let images = tr.t("bg-tab-images");
    let videos = tr.t("bg-tab-videos");
    let labels = [images.as_str(), videos.as_str()];
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("backgrounds-tabs")
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let response = patmos_kit::segmented(
        &mut child,
        metrics,
        "backgrounds-tab-bar",
        Segmented {
            labels: &labels,
            selected: state.tab.index(),
            enabled: state.enabled,
            width: area.width() / metrics.scale,
        },
    );
    let slice = area.width() / Tab::ALL.len() as f32;
    for (index, tab) in Tab::ALL.into_iter().enumerate() {
        out.controls.push((
            Control::Tab(tab),
            Rect::from_min_size(
                Pos2::new(area.left() + slice * index as f32, area.top()),
                Vec2::new(slice, area.height()),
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

fn grid(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let gap = metrics.px(patmos_kit::space::XS);
    let columns = BG_COLUMNS;
    let scrollbar = metrics.px(patmos_kit::space::MD);
    let width = ((area.width() - scrollbar - gap * (columns - 1) as f32) / columns as f32).max(1.0);
    let tile = Vec2::new(width, tile_height(width, metrics));
    if state.tiles.is_empty() {
        out.drop_slot = super::drop_slot::landing_rect(super::drop_slot::Slot::FundosTile {
            origin: area.min,
            columns,
            tile,
            gap,
            count: 0,
        });
        let id = match state.tab {
            Tab::Images => "bg-empty-images",
            Tab::Videos => "bg-empty-videos",
        };
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(
                area.min,
                Vec2::new(area.width(), metrics.px(patmos_kit::size::CONTROL)),
            ),
            &tr.t(id),
            patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        return;
    }
    let mut list = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("backgrounds-list")
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    list.set_clip_rect(area);
    let mut slot = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
    egui::ScrollArea::vertical()
        .id_salt("backgrounds-scroll")
        .auto_shrink([false, false])
        .show(&mut list, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let inset = metrics.px(patmos_kit::space::XS);
            let row_h = (width - inset * 2.0).max(1.0) * 9.0 / 16.0;
            let max_w = row_h * 2.0;
            let chrome = tile_height(width, metrics) - width * 9.0 / 16.0;
            let tile_size = |pixels: Option<[u32; 2]>| {
                let (picture_w, picture_h) = patmos_core::thumbnail_size(row_h, pixels, max_w);
                let tile_w = picture_w + inset * 2.0;
                let tile_h = if pixels.is_none() {
                    tile_height(width, metrics)
                } else {
                    picture_h + chrome
                };
                (tile_w, tile_h)
            };
            let mut sizes: Vec<(f32, f32)> = state
                .tiles
                .iter()
                .map(|tile| tile_size(tile.pixels))
                .collect();
            sizes.push(tile_size(None));
            let limit = area.width() - scrollbar;
            let mut x = 0.0f32;
            let mut y = 0.0f32;
            let mut line_h = 0.0f32;
            let mut placed = Vec::new();
            for (tile_w, tile_h) in &sizes {
                if x > 0.0 && x + tile_w > limit + 0.5 {
                    x = 0.0;
                    y += line_h + gap;
                    line_h = 0.0;
                }
                placed.push((x, y, *tile_w, *tile_h));
                x += tile_w + gap;
                line_h = line_h.max(*tile_h);
            }
            let shown = placed.len() - 1;
            let total = placed[..shown]
                .iter()
                .map(|(_, tile_y, _, tile_h)| tile_y + tile_h)
                .fold(0.0, f32::max);
            let (band, _) = ui.allocate_exact_size(Vec2::new(limit, total), Sense::hover());
            let (slot_x, slot_y, slot_w, slot_h) = placed[shown];
            slot = Rect::from_min_size(
                Pos2::new(band.left() + slot_x, band.top() + slot_y),
                Vec2::new(slot_w, slot_h),
            );
            for (index, tile) in state.tiles.iter().enumerate() {
                let (tile_x, tile_y, tile_w, tile_h) = placed[index];
                let at = Rect::from_min_size(
                    Pos2::new(band.left() + tile_x, band.top() + tile_y),
                    Vec2::new(tile_w, tile_h),
                );
                paint_tile(ui, at, metrics, tr, state, index, tile, out);
            }
        });
    out.drop_slot = slot;
}

#[allow(clippy::too_many_arguments)]
fn paint_tile(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    index: usize,
    tile: &Tile<'_>,
    out: &mut Out,
) {
    let chosen = state.chosen == Some(tile.key);
    let response = ui.interact(
        rect,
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
    let (fill, border, text) = if chosen {
        (
            ui.theme().tones.accent.fill,
            ui.theme().tones.accent.border(),
            ui.theme().tones.accent.text,
        )
    } else if response.hovered() && state.enabled {
        (
            ui.theme().surface.hover,
            ui.theme().border.control,
            ui.theme().text.primary,
        )
    } else {
        (
            ui.theme().surface.control,
            ui.theme().border.control,
            ui.theme().text.primary,
        )
    };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let inset = metrics.px(patmos_kit::space::XS);
    let picture_w = rect.width() - inset * 2.0;
    let aspect = match tile.pixels {
        Some([w, h]) if w > 0 && h > 0 => w as f32 / h as f32,
        _ => 16.0 / 9.0,
    };
    let picture = Rect::from_min_size(
        Pos2::new(rect.left() + inset, rect.top() + inset),
        Vec2::new(picture_w, picture_w / aspect),
    );
    paint_swatch(ui, picture, tile.swatch, metrics);
    if tile.video {
        if matches!(tile.swatch, Swatch::Image(_)) {
            patmos_kit::play_mark(
                ui.painter(),
                picture.center(),
                metrics.px(BG_LOOP_MARK),
                egui::Color32::WHITE,
            );
        }
        let mark = Rect::from_min_size(
            Pos2::new(
                picture.right() - metrics.px(BG_LOOP_MARK) - inset,
                picture.top() + inset,
            ),
            Vec2::splat(metrics.px(BG_LOOP_MARK)),
        );
        ui.painter()
            .circle_filled(mark.center(), mark.width() * 0.5, ui.theme().surface.scrim);
        patmos_kit::paint_text(
            ui,
            mark,
            "\u{21BB}",
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            ui.theme().tones.accent.text,
            Align2::CENTER_CENTER,
        );
    }
    let name = Rect::from_min_size(
        Pos2::new(picture.left(), picture.bottom()),
        Vec2::new(picture.width(), metrics.px(patmos_kit::size::CAPTION_H)),
    );
    let name_text = patmos_kit::ellipsize(
        ui,
        tile.name,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
        name.width(),
    );
    patmos_kit::paint_text(
        ui,
        name,
        &name_text,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
        text,
        Align2::LEFT_CENTER,
    );
    out.controls.push((Control::Tile(index), rect));
    if response.secondary_clicked() {
        out.intents.push(Intent::Select {
            key: tile.key,
            gesture: patmos_core::Gesture::Right(tile.key),
        });
    }
    background_menu(ui, &response, metrics, tr, state.encaixe, tile.key, out);
    // The second click of a double click must not undo the first (a click toggles the choice).
    if response.double_clicked() {
        out.intents.push(Intent::Publish(tile.key));
    } else if response.clicked() {
        let mods = response.ctx.input(|input| input.modifiers);
        let gesture = if mods.command {
            patmos_core::Gesture::Toggle(tile.key)
        } else if mods.shift {
            patmos_core::Gesture::Range(tile.key)
        } else {
            patmos_core::Gesture::Click(tile.key)
        };
        out.intents.push(Intent::Select {
            key: tile.key,
            gesture,
        });
    }
    {
        let button = Rect::from_min_size(
            Pos2::new(picture.left(), name.bottom()),
            Vec2::new(picture.width(), metrics.px(BG_PREVIEW_H)),
        );
        out.controls.push((Control::Preview(index), button));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("background-preview", tile.key))
                .max_rect(button)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let label = tr.t("bg-preview");
        let pressed = patmos_kit::Button::new(&label)
            .size(patmos_kit::Size::Sm)
            .width(patmos_kit::Width::Fixed(button.width() / metrics.scale))
            .enabled(state.enabled)
            .show(&mut child, metrics, ("background-preview-button", tile.key));
        if pressed.intent.is_some() {
            out.intents.push(Intent::Preview(tile.key));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Vec2 = Vec2::new(304.0, 461.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        render_with(ctx, tr, state, events, egui::Modifiers::NONE)
    }

    fn render_with(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(976.0, 219.0), AREA);
        let mut out = None;
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(show(ui, rect, Metrics::new(1.0), tr, state));
            },
        )
        .drop_without_applying_deltas();
        (out.expect("a frame"), rect)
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

    /// All the intents the panel emitted over `times` clicks in a row.
    fn click_times(state: &State<'_>, control: Control, times: usize) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let (first, _) = render(&ctx, &tr, state, Vec::new());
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
            intents.extend(render(&ctx, &tr, state, vec![button(pos, true)]).0.intents);
            intents.extend(render(&ctx, &tr, state, vec![button(pos, false)]).0.intents);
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
        let (first, _) = render(&ctx, &tr, state, Vec::new());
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
        let mut intents = render_with(&ctx, &tr, state, vec![press(true)], modifiers)
            .0
            .intents;
        intents.extend(
            render_with(&ctx, &tr, state, vec![press(false)], modifiers)
                .0
                .intents,
        );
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
            enabled: true,
            encaixe: Some(patmos_core::Encaixe::Fit),
            can_publish: false,
            can_unpublish: false,
            open: None,
        })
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
    fn a_click_on_a_thumbnail_chooses_it_and_every_tile_has_its_preview_button() {
        let images = tiles(3, false);
        with_state(Tab::Images, &images, Some(11), |state| {
            assert_eq!(
                click(state, Control::Tile(0)),
                [Intent::Select {
                    key: 10,
                    gesture: patmos_core::Gesture::Click(10),
                }]
            );
            assert_eq!(
                click(state, Control::Tile(1)),
                [Intent::Select {
                    key: 11,
                    gesture: patmos_core::Gesture::Click(11),
                }]
            );
        });
        let videos = tiles(2, true);
        with_state(Tab::Videos, &videos, None, |state| {
            assert_eq!(click(state, Control::Preview(1)), [Intent::Preview(11)]);
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let _ = render(&ctx, &tr, state, Vec::new());
            let (out, _) = render(&ctx, &tr, state, Vec::new());
            let previews = out
                .controls
                .iter()
                .filter(|(control, _)| matches!(control, Control::Preview(_)))
                .count();
            assert_eq!(previews, 2);
        });
        with_state(Tab::Images, &images, None, |state| {
            assert_eq!(click(state, Control::Preview(2)), [Intent::Preview(12)]);
            let ctx = fresh();
            let tr = Tr::new("pt-BR");
            let _ = render(&ctx, &tr, state, Vec::new());
            let (out, _) = render(&ctx, &tr, state, Vec::new());
            let previews = out
                .controls
                .iter()
                .filter(|(control, _)| matches!(control, Control::Preview(_)))
                .count();
            assert_eq!(previews, 3, "an image tile has the button too");
        });
    }

    #[test]
    fn a_double_click_chooses_once_and_does_not_toggle_back() {
        let images = tiles(3, false);
        with_state(Tab::Images, &images, None, |state| {
            assert_eq!(
                click_times(state, Control::Tile(0), 2),
                [
                    Intent::Select {
                        key: 10,
                        gesture: patmos_core::Gesture::Click(10),
                    },
                    Intent::Publish(10)
                ]
            );
        });
    }

    #[test]
    fn the_footer_offers_the_four_modes_and_a_modified_click_names_its_gesture() {
        let images = tiles(2, false);
        with_state(Tab::Images, &images, None, |state| {
            assert_eq!(
                click(state, Control::Mode(0)),
                [Intent::SetEncaixe(patmos_core::Encaixe::Fill)]
            );
            assert_eq!(
                click(state, Control::Mode(3)),
                [Intent::SetEncaixe(patmos_core::Encaixe::Original)]
            );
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
                let (out, _) = render(&ctx, &tr, state, Vec::new());
                out.controls
                    .iter()
                    .find(|(control, _)| *control == Control::Tile(0))
                    .expect("tile")
                    .1
                    .height()
            })
        };
        assert_eq!(height(Tab::Images, false), height(Tab::Videos, true));
    }

    #[test]
    fn thumbnails_are_16_9_and_stay_inside_the_panel_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let videos = tiles(4, true);
            with_state(Tab::Videos, &videos, Some(10), |state| {
                let ctx = fresh();
                let _ = render(&ctx, &tr, state, Vec::new());
                let (out, rect) = render(&ctx, &tr, state, Vec::new());
                for (control, placed) in &out.controls {
                    if let Control::Tile(index) = control {
                        if *index >= 2 {
                            continue;
                        }
                        assert!(rect.expand(0.5).contains_rect(*placed), "{placed:?}");
                        let picture_w = placed.width() - 8.0;
                        let want = tile_height(placed.width(), Metrics::new(1.0));
                        assert!((placed.height() - want).abs() < 0.5);
                        assert!(picture_w > 0.0);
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
            let (out, _) = render(&ctx, &tr, state, Vec::new());
            assert!(
                !out.controls
                    .iter()
                    .any(|(control, _)| matches!(control, Control::Tile(_)))
            );
        });
    }
}
