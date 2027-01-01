//! "Editar" on slides (ticket 16-08): the chosen picture, the pictures in their order under it,
//! and beside them the name and how the chosen one fits. It saves by itself.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_core::Encaixe;
use patmos_kit::{
    self, Button, Metrics, TextInput, TextIntent, ThemeExt, Variant, Width, place, radius, size,
    space,
};

use super::edit_file::{FITS, caption, chips, preview};
use crate::i18n::Tr;

const PANE_W: f32 = 400.0;
const PANE_SMALL_W: f32 = 264.0;
const WIDE: f32 = 900.0;
const TILE: [f32; 2] = [112.0, 63.0];

pub(crate) struct Picture<'a> {
    pub still: Option<&'a egui::TextureHandle>,
    pub pixels: Option<[u32; 2]>,
}

pub(crate) struct State<'a> {
    pub title: &'a str,
    pub name: &'a str,
    pub pictures: &'a [Picture<'a>],
    pub chosen: usize,
    /// How the chosen picture meets the screen.
    pub encaixe: Encaixe,
    pub on_air: bool,
    /// The library's pictures, while one is being picked to add.
    pub library: Option<&'a [Picture<'a>]>,
    /// The section a new item goes to, when one is chosen.
    pub section: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Name(String),
    NameDone,
    Choose(usize),
    /// The picture at the first place goes to the second.
    Move(usize, usize),
    Remove(usize),
    AddPictures,
    /// "Da biblioteca" and "Voltar": the library's pictures in place of the slides, and back.
    Library(bool),
    /// The picture at this place in the library's joins the end.
    AddFromLibrary(usize),
    /// Files let go over the page.
    Drop(Vec<std::path::PathBuf>),
    Encaixe(Encaixe),
    Add,
}

pub(crate) struct Painted {
    pub intents: Vec<Intent>,
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    body: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Painted {
    let mut out = Vec::new();
    let area = body.shrink(m.space(space::LG));
    let wide = body.width() / m.scale >= WIDE;
    let pane_w = m.px(if wide { PANE_W } else { PANE_SMALL_W });
    let pane = Rect::from_min_max(Pos2::new(area.right() - pane_w, area.top()), area.max);
    let left = Rect::from_min_max(
        area.min,
        Pos2::new(pane.left() - m.space(space::LG), area.bottom()),
    );
    // Two rows of tiles keep their place under the preview.
    let gap = m.space(space::SM);
    let strip_h = (m.px(TILE[1]) * 2.0 + gap).min(left.height() * 0.5);
    let above = Rect::from_min_max(
        left.min,
        Pos2::new(left.right(), left.bottom() - strip_h - gap),
    );
    if let Some(library) = state.library {
        from_library(ui, left, m, tr, library, &mut out);
        tools(ui, pane, m, tr, state, &mut out);
        take_drop(ui, body, m, tr, &mut out);
        return Painted { intents: out };
    }
    if let Some(picture) = state.pictures.get(state.chosen) {
        preview(
            ui,
            above,
            m,
            tr,
            (picture.still, picture.pixels, state.encaixe),
            state.on_air,
        );
    }
    let strip = Rect::from_min_max(Pos2::new(left.left(), left.bottom() - strip_h), left.max);
    pictures(ui, strip, m, tr, state, &mut out);
    tools(ui, pane, m, tr, state, &mut out);
    take_drop(ui, body, m, tr, &mut out);
    Painted { intents: out }
}

/// Files dropped anywhere on the page join the end of the slides.
fn take_drop(ui: &mut egui::Ui, body: Rect, m: Metrics, tr: &Tr, out: &mut Vec<Intent>) {
    let over = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| body.contains(pos));
    if ui.input(|input| !input.raw.hovered_files.is_empty()) {
        let label = over.then(|| tr.t("drop-deck"));
        super::drop_paint::paint(ui, body, m, over, label.as_deref());
    }
    if !over {
        return;
    }
    let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
    if !files.is_empty() {
        out.push(Intent::Drop(
            files.iter().map(|file| file.path().to_path_buf()).collect(),
        ));
    }
}

/// The pictures in their order: a click chooses, a drag moves.
fn pictures(
    ui: &mut egui::Ui,
    area: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Vec<Intent>,
) {
    let mut child = place(ui, area, "edit-deck-strip");
    child.set_clip_rect(area);
    let ui = &mut child;
    let gap = m.space(space::SM);
    let tile = Vec2::new(m.px(TILE[0]), m.px(TILE[1]));
    let across = (((area.width() + gap) / (tile.x + gap)).floor() as usize).max(1);
    // The slides, then "+ Imagem" and "Da biblioteca".
    let rows = (state.pictures.len() + 2).div_ceil(across);
    egui::ScrollArea::vertical()
        .id_salt("edit-deck-pictures")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let height = rows as f32 * (tile.y + gap) - gap;
            let (all, _) = ui.allocate_exact_size(Vec2::new(area.width(), height), Sense::hover());
            let at = |index: usize| {
                let step = Vec2::new(
                    (index % across) as f32 * (tile.x + gap),
                    (index / across) as f32 * (tile.y + gap),
                );
                Rect::from_min_size(all.min + step, tile)
            };
            let corner = CornerRadius::same(m.radius(radius::SM));
            for (index, picture) in state.pictures.iter().enumerate() {
                let rect = at(index);
                let id = ui.scope_id().with(("edit-deck-picture", index));
                let response = ui.interact(rect, id, Sense::click_and_drag());
                ui.painter().rect_filled(rect, corner, Color32::BLACK);
                if let Some(still) = picture.still {
                    let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    ui.painter().image(still.id(), rect, whole, Color32::WHITE);
                }
                let theme = ui.theme();
                let edge = if index == state.chosen {
                    Stroke::new(2.0, theme.tones.accent.fill)
                } else {
                    Stroke::new(1.0, theme.border.subtle)
                };
                ui.painter()
                    .rect_stroke(rect, corner, edge, StrokeKind::Inside);
                if response.clicked() || response.drag_started() {
                    out.push(Intent::Choose(index));
                }
                if response.drag_stopped()
                    && let Some(pointer) = response.interact_pointer_pos()
                    && let Some(to) =
                        (0..state.pictures.len()).find(|other| at(*other).contains(pointer))
                    && to != index
                {
                    out.push(Intent::Move(index, to));
                }
            }
            let slot = at(state.pictures.len());
            let rect =
                Rect::from_center_size(slot.center(), Vec2::new(slot.width(), m.px(size::CONTROL)));
            let label = tr.t("edit-deck-add-pictures");
            let mut child = place(ui, rect, "edit-deck-more");
            if Button::new(&label)
                .variant(Variant::Outline)
                .width(Width::Fixed(rect.width() / m.scale))
                .show(&mut child, m, "edit-deck-more")
                .intent
                .is_some()
            {
                out.push(Intent::AddPictures);
            }
            let slot = at(state.pictures.len() + 1);
            let rect =
                Rect::from_center_size(slot.center(), Vec2::new(slot.width(), m.px(size::CONTROL)));
            let label = tr.t("edit-deck-from-library");
            let mut child = place(ui, rect, "edit-deck-library");
            if Button::new(&label)
                .variant(Variant::Outline)
                .width(Width::Fixed(rect.width() / m.scale))
                .show(&mut child, m, "edit-deck-library")
                .intent
                .is_some()
            {
                out.push(Intent::Library(true));
            }
        });
}

/// Every picture of the library; a click adds it and the grid stays, for the next one.
fn from_library(
    ui: &mut egui::Ui,
    area: Rect,
    m: Metrics,
    tr: &Tr,
    library: &[Picture<'_>],
    out: &mut Vec<Intent>,
) {
    let control = m.px(size::CONTROL);
    let label = tr.t("fundo-back-to-page");
    let back = Rect::from_min_size(area.min, Vec2::new(m.px(TILE[0]), control));
    let mut child = place(ui, back, "edit-deck-back");
    if Button::new(&label)
        .variant(Variant::Secondary)
        .width(Width::Fixed(back.width() / m.scale))
        .show(&mut child, m, "edit-deck-back")
        .intent
        .is_some()
    {
        out.push(Intent::Library(false));
    }
    let grid = Rect::from_min_max(
        Pos2::new(area.left(), area.top() + control + m.space(space::MD)),
        area.max,
    );
    let mut child = place(ui, grid, "edit-deck-library-grid");
    child.set_clip_rect(grid);
    let gap = m.space(space::SM);
    let tile = Vec2::new(m.px(TILE[0]), m.px(TILE[1]));
    let across = (((grid.width() + gap) / (tile.x + gap)).floor() as usize).max(1);
    let rows = library.len().div_ceil(across);
    egui::ScrollArea::vertical()
        .id_salt("edit-deck-library")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let height = (rows as f32 * (tile.y + gap) - gap).max(0.0);
            let (all, _) = ui.allocate_exact_size(Vec2::new(grid.width(), height), Sense::hover());
            let corner = CornerRadius::same(m.radius(radius::SM));
            for (index, picture) in library.iter().enumerate() {
                let step = Vec2::new(
                    (index % across) as f32 * (tile.x + gap),
                    (index / across) as f32 * (tile.y + gap),
                );
                let rect = Rect::from_min_size(all.min + step, tile);
                let id = ui.scope_id().with(("edit-deck-library-picture", index));
                let response = ui
                    .interact(rect, id, Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                ui.painter().rect_filled(rect, corner, Color32::BLACK);
                if let Some(still) = picture.still {
                    let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    ui.painter().image(still.id(), rect, whole, Color32::WHITE);
                }
                let theme = ui.theme();
                let edge = if response.hovered() {
                    Stroke::new(2.0, theme.tones.accent.fill)
                } else {
                    Stroke::new(1.0, theme.border.subtle)
                };
                ui.painter()
                    .rect_stroke(rect, corner, edge, StrokeKind::Inside);
                if response.clicked() {
                    out.push(Intent::AddFromLibrary(index));
                }
            }
        });
}

fn tools(
    ui: &mut egui::Ui,
    pane: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Vec<Intent>,
) {
    let theme = ui.theme();
    ui.painter().rect_filled(
        pane,
        CornerRadius::same(m.radius(radius::LG)),
        theme.surface.panel,
    );
    let inner = pane.shrink(m.space(space::MD));
    let control = m.px(size::CONTROL);
    let add = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - control), inner.max);
    let label = match state.section {
        Some(section) => tr.t_args("lib-add-in", &[("section", section.to_owned())]),
        None => tr.t("lib-add-end"),
    };
    let mut child = place(ui, add, "edit-deck-add");
    if Button::new(&label)
        .variant(Variant::Default)
        .width(Width::Fixed(add.width() / m.scale))
        .show(&mut child, m, "edit-deck-add")
        .intent
        .is_some()
    {
        out.push(Intent::Add);
    }
    let floor = add.top() - m.space(space::SM);

    let mut top = inner.top() - m.space(space::MD);
    caption(ui, inner, &mut top, m, &tr.t("edit-file-name"));
    let at = Rect::from_min_size(
        Pos2::new(inner.left(), top),
        Vec2::new(inner.width(), control),
    );
    let mut name = state.name.to_owned();
    let mut child = place(ui, at, "edit-deck-name");
    let typed = patmos_kit::text_input(
        &mut child,
        m,
        "edit-deck-name",
        TextInput {
            text: &mut name,
            hint: "",
            enabled: true,
            on: false,
            width: at.width() / m.scale,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    match typed.intent {
        Some(TextIntent::Changed) => out.push(Intent::Name(name)),
        Some(TextIntent::Committed) => {
            out.push(Intent::Name(name));
            out.push(Intent::NameDone);
        }
        None => {}
    }
    top = at.bottom();

    let place_in_order = format!("{} / {}", state.chosen + 1, state.pictures.len());
    let heading = format!("{} {place_in_order}", tr.t("edit-deck-picture"));
    caption(ui, inner, &mut top, m, &heading);
    let earlier = tr.t("edit-deck-earlier");
    let later = tr.t("edit-deck-later");
    let remove = tr.t("edit-deck-remove");
    let acts = [
        (earlier.as_str(), false),
        (later.as_str(), false),
        (remove.as_str(), false),
    ];
    chips(
        ui,
        inner,
        &mut top,
        m,
        "edit-deck-act",
        &acts,
        floor,
        |act| {
            let chosen = state.chosen;
            match act {
                0 if chosen > 0 => out.push(Intent::Move(chosen, chosen - 1)),
                1 if chosen + 1 < state.pictures.len() => {
                    out.push(Intent::Move(chosen, chosen + 1))
                }
                2 if state.pictures.len() > 1 => out.push(Intent::Remove(chosen)),
                _ => {}
            }
        },
    );

    caption(ui, inner, &mut top, m, &tr.t("edit-file-fit"));
    let words: Vec<String> = FITS.iter().map(|(_, id)| tr.t(id)).collect();
    let fits: Vec<(&str, bool)> = FITS
        .iter()
        .zip(&words)
        .map(|((mode, _), word)| (word.as_str(), *mode == state.encaixe))
        .collect();
    chips(
        ui,
        inner,
        &mut top,
        m,
        "edit-deck-fit",
        &fits,
        floor,
        |at| {
            out.push(Intent::Encaixe(FITS[at].0));
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_dropped_on_the_page_is_asked_for_and_outside_it_is_left() {
        let ctx = egui::Context::default();
        let body = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let tr = Tr::new("en");
        for (at, asked) in [(body.center(), true), (Pos2::new(500.0, 20.0), false)] {
            let mut out = Vec::new();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events: vec![egui::Event::PointerMoved(at)],
                    dropped_files: vec![super::super::test_dropped_file("a.png")],
                    ..Default::default()
                },
                |ui| take_drop(ui, body, Metrics::new(1.0), &tr, &mut out),
            );
            output.textures_delta.clear();
            let expected = asked.then(|| Intent::Drop(vec!["a.png".into()]));
            assert_eq!(out, expected.into_iter().collect::<Vec<_>>());
        }
    }
}
