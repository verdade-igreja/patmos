//! The backgrounds panel, under the live monitor.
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Playlist(usize),
    Tab(Tab),
    /// A click on a thumbnail.
    Choose(i64),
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
    let list = Rect::from_min_max(
        Pos2::new(inner.left(), tabs.bottom() + gap),
        Pos2::new(inner.right(), inner.bottom().max(tabs.bottom() + gap)),
    );
    grid(&mut child, list, metrics, tr, state, &mut out);
    out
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
            let origin = ui.cursor().min;
            slot = super::drop_slot::landing_rect(super::drop_slot::Slot::FundosTile {
                origin,
                columns,
                tile,
                gap,
                count: state.tiles.len(),
            });
            for (row, chunk) in state.tiles.chunks(columns).enumerate() {
                let height = chunk
                    .iter()
                    .map(|_| tile_height(width, metrics))
                    .fold(0.0, f32::max);
                let (band, _) = ui.allocate_exact_size(
                    Vec2::new(area.width() - scrollbar, height),
                    Sense::hover(),
                );
                for (offset, tile) in chunk.iter().enumerate() {
                    let index = row * columns + offset;
                    let at = Rect::from_min_size(
                        Pos2::new(band.left() + offset as f32 * (width + gap), band.top()),
                        Vec2::new(width, tile_height(width, metrics)),
                    );
                    paint_tile(ui, at, metrics, tr, state, index, tile, out);
                }
                ui.add_space(gap);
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
    let picture = Rect::from_min_size(
        Pos2::new(rect.left() + inset, rect.top() + inset),
        Vec2::new(picture_w, picture_w * 9.0 / 16.0),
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
    // The second click of a double click must not undo the first (a click toggles the choice).
    if response.clicked() && !response.double_clicked() {
        out.intents.push(Intent::Choose(tile.key));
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
        let rect = Rect::from_min_size(Pos2::new(976.0, 219.0), AREA);
        let mut out = None;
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

    fn tiles(count: usize, video: bool) -> Vec<Tile<'static>> {
        (0..count)
            .map(|index| Tile {
                key: 10 + index as i64,
                name: "Nuvens",
                swatch: if video { Swatch::Film } else { Swatch::Pending },
                video,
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
            assert_eq!(click(state, Control::Tile(0)), [Intent::Choose(10)]);
            assert_eq!(click(state, Control::Tile(1)), [Intent::Choose(11)]);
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
                [Intent::Choose(10)]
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
