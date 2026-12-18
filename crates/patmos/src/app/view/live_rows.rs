//! The live item under Próximo, as text rows (05-song/05): the live song's title and
//! "n / total", then one row per slide with its section name and lines. The slide on the wall
//! is amber; a click puts any row on the wall. The list scrolls to keep the live row in view.
//!
//! A row's height depends only on its number of lines, never on which row is live.

use eframe::egui::{self, Align, Align2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{self, Cut, Metrics, TextRole, ThemeExt, radius, size, space};

/// Padding above and under a row's text, at scale 1.
pub(crate) const LIVE_ROW_PAD: f32 = 6.0;
/// One lyric line of a row, at scale 1.
pub(crate) const LIVE_LINE_H: f32 = 16.0;

/// One row: a slide of the live song, an image of a live deck, or the live video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// The section's name ("Refrão"), "Imagem 3", or what the run order calls the item.
    pub heading: String,
    /// The lines shown under the heading. May be empty.
    pub lines: Vec<String>,
}

/// What is live. No state draws an empty area.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct State {
    pub title: String,
    pub rows: Vec<Row>,
    /// The row on the wall, if any (a detour or a video has none).
    pub live: Option<usize>,
    /// Rows can be clicked to go live (a song or a deck, not a video).
    pub clickable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// Put this row on the wall.
    GoTo(usize),
}

/// A row's height for `lines` lines.
pub(crate) fn row_height(metrics: Metrics, lines: usize) -> f32 {
    metrics.px(LIVE_ROW_PAD) * 2.0
        + metrics.px(size::CAPTION_H)
        + metrics.px(LIVE_LINE_H) * lines as f32
}

/// Room for the title and about two two-line rows. Below this the slot is left out.
pub(crate) fn min_slot_height(metrics: Metrics) -> f32 {
    metrics.space(space::SM)
        + metrics.px(size::CAPTION_H)
        + metrics.space(space::XS)
        + row_height(metrics, 2)
        + metrics.space(space::XS)
        + row_height(metrics, 2)
}

/// Draws `state` in `rect` (the column under Próximo). Fills the rect with the column ground.
pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    state: Option<&State>,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return intents;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.bg);
    let Some(state) = state else {
        return intents;
    };
    let pad = metrics.space(space::MD);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let mut cut = Cut::new(inner);
    let _ = cut.top(metrics.space(space::SM));
    let head = cut.top(metrics.px(size::CAPTION_H));
    let count = state
        .live
        .map(|live| format!("{} / {}", live + 1, state.rows.len()));
    let count_w = count.as_deref().map_or(0.0, |count| {
        ui.painter()
            .layout_no_wrap(
                count.to_owned(),
                metrics.font(TextRole::Small),
                theme.text.muted,
            )
            .size()
            .x
            + metrics.space(space::SM)
    });
    let title = patmos_kit::ellipsize(
        ui,
        &state.title,
        metrics.strong(TextRole::Small),
        (head.width() - count_w).max(0.0),
    );
    patmos_kit::paint_text(
        ui,
        head,
        &title,
        metrics.strong(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    if let Some(count) = &count {
        patmos_kit::paint_text(
            ui,
            head,
            count,
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
    }
    let _ = cut.top(metrics.space(space::XS));
    let list = cut.rest();
    if list.height() <= 0.0 {
        return intents;
    }

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(list)
            .layout(egui::Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(list.intersect(ui.clip_rect()));
    // Scroll to the live row when it changes, not every frame, so the list can still be scrolled.
    let seen_id = egui::Id::unique("live-rows-seen");
    let seen: Option<(String, Option<usize>)> = ui.data(|data| data.get_temp(seen_id));
    let now = (state.title.clone(), state.live);
    let follow = seen.as_ref() != Some(&now);
    ui.data_mut(|data| data.insert_temp(seen_id, now));
    egui::ScrollArea::vertical()
        .id_salt("live-rows")
        .auto_shrink([false, false])
        .max_height(list.height())
        .show(&mut child, |ui| {
            let width = ui.available_width();
            let gap = metrics.space(space::XS);
            for (index, row) in state.rows.iter().enumerate() {
                let h = row_height(metrics, row.lines.len());
                let sense = if state.clickable {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), sense);
                let live = state.live == Some(index);
                paint_row(
                    ui,
                    rect,
                    metrics,
                    row,
                    live,
                    response.hovered() && state.clickable,
                );
                if state.clickable {
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() && !live {
                        intents.push(Intent::GoTo(index));
                    }
                }
                if live && follow {
                    ui.scroll_to_rect(rect, Some(Align::Center));
                }
                ui.add_space(gap);
            }
        });
    intents
}

fn paint_row(ui: &egui::Ui, rect: Rect, metrics: Metrics, row: &Row, live: bool, hovered: bool) {
    let theme = ui.theme();
    let (fill, border, width) = if live {
        (theme.warm_fill, theme.emphasis, 2.0)
    } else if hovered {
        (theme.surface.card, theme.border.control, 1.0)
    } else {
        (theme.surface.card, theme.border.subtle, 1.0)
    };
    ui.painter().rect(
        rect,
        metrics.radius(radius::MD),
        fill,
        Stroke::new(width, border),
        StrokeKind::Inside,
    );
    let text = rect.shrink2(Vec2::new(
        metrics.space(space::MD),
        metrics.px(LIVE_ROW_PAD),
    ));
    let mut cut = Cut::new(text);
    let heading = cut.top(metrics.px(size::CAPTION_H));
    let shown = patmos_kit::ellipsize(
        ui,
        &row.heading,
        metrics.strong(TextRole::Caption),
        heading.width(),
    );
    patmos_kit::paint_text(
        ui,
        heading,
        &shown,
        metrics.strong(TextRole::Caption),
        if live {
            theme.emphasis
        } else {
            theme.text.muted
        },
        Align2::LEFT_CENTER,
    );
    for line in &row.lines {
        let r = cut.top(metrics.px(LIVE_LINE_H));
        let shown = patmos_kit::ellipsize(ui, line, metrics.font(TextRole::Small), r.width());
        patmos_kit::paint_text(
            ui,
            r,
            &shown,
            metrics.font(TextRole::Small),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(live: Option<usize>) -> State {
        State {
            title: "Grande é o Senhor".to_owned(),
            rows: vec![
                Row {
                    heading: "Verso".to_owned(),
                    lines: vec!["um".to_owned(), "dois".to_owned()],
                },
                Row {
                    heading: "Refrão".to_owned(),
                    lines: vec!["três".to_owned()],
                },
                Row {
                    heading: "Instrumental".to_owned(),
                    lines: Vec::new(),
                },
            ],
            live,
            clickable: true,
        }
    }

    /// Runs one frame of `show` in a 300×600 column, with `click` at a point if given.
    fn run(state: &State, click: Option<egui::Pos2>) -> (Vec<Intent>, Vec<Rect>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let metrics =
            super::super::window_metrics(Vec2::new(1280.0, 680.0), super::super::SizeChoice::Auto);
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(300.0, 600.0));
        let mut out = (Vec::new(), Vec::new());
        for frame in 0..3 {
            let mut input = egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            };
            if let (Some(at), 1) = (click, frame) {
                input.events = vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
            }
            let output = ctx.run_ui(input, |ui| {
                let intents = show(ui, rect, metrics, Some(state));
                out.0.extend(intents);
            });
            out.1 = rows_of(&output.shapes, metrics);
            output.drop_without_applying_deltas();
        }
        out
    }

    /// The rectangles of the rows: the rounded card shapes.
    fn rows_of(shapes: &[egui::epaint::ClippedShape], metrics: Metrics) -> Vec<Rect> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.corner_radius == metrics.radius(radius::MD).into() =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn row_rectangles_do_not_depend_on_which_is_live() {
        let (_, none) = run(&state(None), None);
        let (_, first) = run(&state(Some(0)), None);
        let (_, last) = run(&state(Some(2)), None);
        assert_eq!(none.len(), 3);
        assert_eq!(none, first);
        assert_eq!(none, last);
        let metrics =
            super::super::window_metrics(Vec2::new(1280.0, 680.0), super::super::SizeChoice::Auto);
        assert_eq!(none[0].height(), row_height(metrics, 2));
        assert_eq!(none[2].height(), row_height(metrics, 0));
    }

    #[test]
    fn a_click_on_a_row_goes_live_on_it_and_the_live_row_does_nothing() {
        let (_, rows) = run(&state(Some(0)), None);
        let (intents, _) = run(&state(Some(0)), Some(rows[1].center()));
        assert_eq!(intents, [Intent::GoTo(1)]);
        let (intents, _) = run(&state(Some(0)), Some(rows[0].center()));
        assert!(intents.is_empty());
        let mut video = state(None);
        video.clickable = false;
        let (intents, _) = run(&video, Some(rows[1].center()));
        assert!(intents.is_empty());
    }
}
