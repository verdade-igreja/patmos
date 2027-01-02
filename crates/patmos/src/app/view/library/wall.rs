//! The wall: items as a 16:9 picture of what the projector would show,
//! with its name and one line under it (ticket 16-02).

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use patmos_kit::{
    self, Icon, IconButton, Metrics, Size, TextRole, ThemeExt, Variant, arrows, paint_icon, place,
    radius, size, space,
};

use super::super::run_order::{Library, Swatch, paint_swatch};
use super::{Control, Intent, Out, Row, State, arrows_id, kind_icon, menu, press, step};
use super::{HAIRLINE, visible, with_keyboard};
use crate::i18n::Tr;

const TILE_MIN_W: f32 = 176.0;
const TILE_SMALL_MIN_W: f32 = 132.0;
/// Under this width of the page, at scale 1, the tiles are the small ones.
const WIDE: f32 = 1000.0;
/// The name and the line under it.
const TILE_TEXT_H: f32 = 36.0;
/// The ring of the chosen tile, outside its picture.
const RING: f32 = 2.0;
const RING_GAP: f32 = 1.0;

/// The tiles in `rect`, in a scroll area of their own. Only the ones in sight are built.
pub(super) fn wall(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let total = state.rows.len();
    let mut child = place(ui, rect, "library-wall");
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let min_w = m.px(if rect.width() / m.scale < WIDE {
        TILE_SMALL_MIN_W
    } else {
        TILE_MIN_W
    });
    let mut shown = Vec::new();
    let mut intents = Vec::new();
    let mut across = 1;
    patmos_kit::scroll_y(&mut child, "library-wall-scroll", |ui| {
        // The ring of a tile at the edge has its own room.
        let room = m.px(RING + RING_GAP);
        let gap = Vec2::new(m.space(space::LG), m.space(space::XL));
        let width = ui.available_width() - room * 2.0;
        let columns = (((width + gap.x) / (min_w + gap.x)).floor() as usize).max(1);
        across = columns;
        let w = (width - gap.x * (columns as f32 - 1.0)) / columns as f32;
        let h = w * 9.0 / 16.0 + m.space(space::XS) + m.px(TILE_TEXT_H);
        let lines = total.div_ceil(columns);
        let full = room * 2.0 + lines as f32 * (h + gap.y);
        let (content, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), full), Sense::hover());
        let cell = |index: usize| {
            Rect::from_min_size(
                Pos2::new(
                    content.left() + room + (index % columns) as f32 * (w + gap.x),
                    content.top() + room + (index / columns) as f32 * (h + gap.y),
                ),
                Vec2::new(w, h),
            )
        };
        if let Some(index) = state.reveal.filter(|index| *index < total) {
            ui.scroll_to_rect(cell(index), None);
        }
        let list = arrows_id(state.kind);
        step(ui, list, state, columns, "library-tile", cell, &mut intents);
        let seen = visible(
            ui.clip_rect(),
            content.top() + room,
            h + gap.y,
            columns,
            total,
        );
        for index in with_keyboard(ui, list, seen, total) {
            let at = cell(index);
            state.rows.row(index, &mut |row| {
                tile(
                    ui,
                    at,
                    m,
                    tr,
                    state,
                    (index, columns),
                    row,
                    &mut intents,
                    &mut shown,
                );
            });
            shown.push((Control::Row(index), at));
        }
    });
    out.across = across;
    out.controls.extend(shown);
    out.intents.extend(intents);
}

#[allow(clippy::too_many_arguments)]
fn tile(
    ui: &mut egui::Ui,
    at: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    (index, columns): (usize, usize),
    row: &Row<'_>,
    intents: &mut Vec<Intent>,
    shown: &mut Vec<(Control, Rect)>,
) {
    let response = ui
        .interact(
            at,
            ui.scope_id().with(("library-tile", index)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, row.title));
    arrows::row(arrows_id(state.kind), index, columns, &response);
    let theme = ui.theme();
    let corner = CornerRadius::same(m.radius(radius::MD));
    let picture = Rect::from_min_size(at.min, Vec2::new(at.width(), at.width() * 9.0 / 16.0));
    paint_picture(ui, picture, m, tr, row);
    let over = ui.rect_contains_pointer(picture) || response.has_focus();
    let edge = if over {
        theme.border.control
    } else {
        theme.border.subtle
    };
    ui.painter().rect_stroke(
        picture,
        corner,
        Stroke::new(m.px(HAIRLINE), edge),
        egui::StrokeKind::Inside,
    );
    if row.on || response.has_focus() {
        let colour = if response.has_focus() {
            theme.border.focus
        } else {
            theme.accent.base
        };
        ui.painter().rect_stroke(
            picture.expand(m.px(RING_GAP)),
            corner,
            Stroke::new(m.px(RING), colour),
            egui::StrokeKind::Outside,
        );
    }
    caption(
        ui,
        Rect::from_min_max(
            Pos2::new(at.left(), picture.bottom() + m.space(space::XS)),
            at.max,
        ),
        m,
        tr,
        row,
    );
    // A row of "Tudo" says its kind.
    let all = state.kind == Library::All;
    let mut asked = Vec::new();
    press(&response, row.kind, (row.key, row.on), &mut asked);
    menu(&response, m, tr, state, row.kind, row, &mut asked);
    let said = |intent| {
        if all { of(row.kind, intent) } else { intent }
    };
    intents.extend(asked.into_iter().map(said));
    // "+" over the corner: under the pointer or the keyboard only.
    // A fundo animado is not added to the run order: no "+".
    if over && !state.locked && row.kind != Library::Looks {
        let side = m.px(size::CONTROL_SM);
        let add = Rect::from_min_size(
            Pos2::new(
                picture.right() - m.space(space::XS) - side,
                picture.top() + m.space(space::XS),
            ),
            Vec2::splat(side),
        );
        let tip = tr.t("lib-add-end");
        let salt = ("library-tile-add", index);
        let mut child = place(ui, add, salt);
        if IconButton::new(Icon::Plus, &tip)
            .variant(Variant::Outline)
            .size(Size::Sm)
            .show(&mut child, m, salt)
            .intent
            .is_some()
        {
            if !row.on {
                intents.push(said(Intent::Click(row.key)));
            }
            intents.push(Intent::Add);
        }
        shown.push((Control::TileAdd(index), add));
    }
}

/// A row of "Tudo" says its kind; "Adicionar" is of what is chosen.
pub(super) fn of(kind: Library, intent: Intent) -> Intent {
    match intent {
        Intent::Add => Intent::Add,
        intent => Intent::Of(kind, Box::new(intent)),
    }
}

/// A song's own picture, cut to the shape of `at`, never stretched.
pub(super) fn paint_behind(ui: &egui::Ui, at: Rect, row: &Row<'_>) {
    if let Some(Swatch::Image(texture)) = row.behind {
        let [width, height] = texture.resolution().map(|side| side.max(1) as f32);
        let ratio = (at.aspect_ratio() * height / width).max(f32::EPSILON);
        let cut = Vec2::new(ratio.min(1.0), (1.0 / ratio).min(1.0));
        ui.painter().image(
            texture.id(),
            at,
            Rect::from_center_size(Pos2::new(0.5, 0.5), cut),
            Color32::WHITE,
        );
    }
}

/// What the projector would show: the file, or the first words on black.
pub(super) fn paint_picture(ui: &mut egui::Ui, at: Rect, m: Metrics, tr: &Tr, row: &Row<'_>) {
    let corner = CornerRadius::same(m.radius(radius::MD));
    ui.painter().rect_filled(at, corner, Color32::BLACK);
    paint_behind(ui, at, row);
    let mark = match row.kind {
        // A video's length; a deck's images.
        Library::Media => row.detail,
        Library::Slides => row.detail,
        // "Sem letra", "Não sincronizada", the version chosen.
        // A fundo animado: how far its video is.
        Library::Songs | Library::Looks => row.tags.first().map_or("", String::as_str),
        _ => "",
    };
    if let Some(Swatch::Film) = row.swatch {
        // A video with no frame yet: a small film mark, not a big one.
        let side = Vec2::splat(at.height() * 0.3);
        paint_swatch(
            ui,
            Rect::from_center_size(at.center(), side),
            Swatch::Film,
            m,
        );
    } else if let Some(swatch) = row.swatch {
        let (w, h) = patmos_core::thumbnail_size(at.height(), row.pixels, at.width());
        paint_swatch(
            ui,
            Rect::from_center_size(at.center(), Vec2::new(w, h)),
            swatch,
            m,
        );
    } else if !row.slide.is_empty() {
        let mut job = egui::text::LayoutJob::simple(
            row.slide.to_owned(),
            m.font(TextRole::Small),
            Color32::WHITE,
            at.width() - m.space(space::MD) * 2.0,
        );
        job.halign = egui::Align::Center;
        job.wrap.max_rows = 3;
        let galley = ui.painter().layout_job(job);
        let top = at.center().y - galley.size().y * 0.5;
        ui.painter()
            .with_clip_rect(at.intersect(ui.clip_rect()))
            .galley(Pos2::new(at.center().x, top), galley, Color32::WHITE);
    }
    if !mark.is_empty() {
        let font = m.font(TextRole::Small);
        let galley = ui
            .painter()
            .layout_no_wrap(mark.to_owned(), font, Color32::WHITE);
        let pad = Vec2::new(m.space(space::XS), m.space(space::XXS));
        let plate = Rect::from_min_size(
            at.right_bottom() - galley.size() - pad * 2.0 - Vec2::splat(m.space(space::XS)),
            galley.size() + pad * 2.0,
        );
        ui.painter().rect_filled(
            plate,
            CornerRadius::same(m.radius(radius::SM)),
            ui.theme().surface.card,
        );
        ui.painter().galley(plate.min + pad, galley, Color32::WHITE);
    }
    if row.live {
        // Over the top left corner, in words: a dot alone says nothing to a volunteer.
        let theme = ui.theme();
        let font = m.strong(TextRole::Small);
        let galley = ui
            .painter()
            .layout_no_wrap(tr.t("fundo-live-pill"), font, theme.text.primary);
        let pad = Vec2::new(m.space(space::XS), m.space(space::XXS));
        let plate = Rect::from_min_size(
            at.min + Vec2::splat(m.space(space::XS)),
            galley.size() + pad * 2.0,
        );
        let corner = CornerRadius::same(m.radius(radius::SM));
        ui.painter().rect_filled(plate, corner, theme.surface.card);
        ui.painter().rect_stroke(
            plate,
            corner,
            Stroke::new(m.px(HAIRLINE), theme.emphasis),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .galley(plate.min + pad, galley, theme.text.primary);
    }
}

/// The name, and under it where it already is, the line the search found, or what it is.
fn caption(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, row: &Row<'_>) {
    let theme = ui.theme();
    let half = rect.height() * 0.5;
    let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), half));
    let strong = m.strong(TextRole::Body);
    let name = patmos_kit::ellipsize(ui, row.title, strong.clone(), top.width());
    patmos_kit::paint_text(
        ui,
        top,
        &name,
        strong,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let mark = m.px(size::ICON) * 0.75;
    let icon = Rect::from_center_size(
        Pos2::new(rect.left() + mark * 0.5, top.bottom() + half * 0.5),
        Vec2::splat(mark),
    );
    let under = Rect::from_min_max(
        Pos2::new(icon.right() + m.space(space::XS), top.bottom()),
        rect.max,
    );
    let in_run = row.in_run && row.found.is_none();
    let text = if let Some(found) = row.found {
        found.text.clone()
    } else if row.in_run {
        tr.t("lib-in-run")
    } else if row.kind == Library::Songs && !row.detail.is_empty() {
        row.detail.to_owned()
    } else {
        tr.t(match row.kind {
            Library::Songs => "lib-kind-song",
            Library::Slides => "lib-kind-slides",
            Library::Announcements => "lib-kind-announcement",
            Library::Looks => "lib-look",
            _ if row.detail.is_empty() => "find-any-image",
            _ => "find-any-video",
        })
    };
    let ink = if in_run {
        theme.accent.base
    } else {
        theme.text.soft
    };
    // On the wall only a video says anything under its name: how long it is, or that it is one.
    let what = sign(row);
    paint_icon(ui, icon, what, m, ink);
    let small = m.font(TextRole::Small);
    let text = patmos_kit::ellipsize(ui, &text, small.clone(), under.width());
    patmos_kit::paint_text(ui, under, &text, small, ink, Align2::LEFT_CENTER);
}

/// The sign of what a row of "Tudo" is, on the wall and in the list.
pub(super) fn sign(row: &Row<'_>) -> Icon {
    match row.kind {
        // Only a video says anything under its name, so it alone has a detail.
        Library::Media if !row.detail.is_empty() => Icon::FilmStrip,
        Library::Announcements => Icon::Megaphone,
        kind => kind_icon(kind),
    }
}
