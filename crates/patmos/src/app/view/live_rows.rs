//! The live item under Programa, as text rows (05-song/05). It replaces the Próximo picture in
//! every state: the live song's title and "n / total", then one row per slide with its section
//! name and lines. The slide on the wall is amber; a click puts any row on the wall. The list
//! scrolls to keep the live row in view.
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
    /// The row that Próximo shows, with its tag ("Próximo →").
    pub next: Option<(usize, String)>,
    /// A line under the last row, on the last slide of a song ("Fim da música").
    pub end: Option<String>,
    /// Rows can be clicked to go live (a song or a deck, not a video).
    pub clickable: bool,
    /// The live video, drawn in place of the rows.
    pub video: Option<VideoNow>,
}

/// How the live video stands, already worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VideoNow {
    pub paused: bool,
    /// The player is there to take a press.
    pub ready: bool,
    /// Thousandths played; 0 while the length is unknown.
    pub played: u16,
    /// "faltam 2:47", or the time played while the length is unknown.
    pub time: String,
    /// The last ten seconds of a video that stops.
    pub closing: bool,
    /// "Ao terminar: volta ao fundo".
    pub end: String,
    pub play_label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// Put this row on the wall.
    GoTo(usize),
    /// Pause or play the live video.
    PlayPause,
}

/// A row's height for `lines` lines.
pub(crate) fn row_height(metrics: Metrics, lines: usize) -> f32 {
    metrics.px(LIVE_ROW_PAD) * 2.0
        + metrics.px(size::CAPTION_H)
        + metrics.px(LIVE_LINE_H) * lines as f32
}

/// Draws `state` in `rect` (the column under Programa). Fills the rect with the column ground.
pub(crate) fn show(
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
    if let Some(video) = &state.video {
        show_video(ui, cut.rest(), metrics, video, &mut intents);
        return intents;
    }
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
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut on_air: Option<Rect> = None;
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
                    state
                        .next
                        .as_ref()
                        .filter(|(next, _)| *next == index)
                        .map(|(_, tag)| tag.as_str()),
                    response.hovered() && state.clickable,
                );
                if state.clickable {
                    let name = format!("{} {}", row.heading, row.lines.join(" "));
                    patmos_kit::name_button(&response, name);
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() && !live {
                        intents.push(Intent::GoTo(index));
                    }
                }
                if live {
                    on_air = Some(rect);
                } else if let Some(before) = on_air
                    && state.live.map(|live| live + 1) == Some(index)
                    && state.next.as_ref().is_some_and(|(next, _)| *next == index)
                    && rect.bottom() - before.top() <= list.height()
                {
                    // The next press is seen too, when both fit.
                    on_air = Some(before.union(rect));
                }
                ui.add_space(gap);
            }
            if let Some(end) = &state.end {
                let size = Vec2::new(width, metrics.px(size::CONTROL));
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                patmos_kit::paint_text(
                    ui,
                    rect,
                    end,
                    metrics.font(TextRole::Small),
                    ui.theme().text.muted,
                    Align2::CENTER_CENTER,
                );
                on_air = on_air.map(|live| live.union(rect));
            }
            if let Some(on_air) = on_air.filter(|_| follow) {
                ui.scroll_to_rect(on_air, Some(Align::Center));
            }
        });
    intents
}

/// The progress line, pause or play beside the time left, and what happens at the end. Every
/// place is fixed: neither the time nor the state moves anything.
fn show_video(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    video: &VideoNow,
    intents: &mut Vec<Intent>,
) {
    let theme = ui.theme();
    let mut cut = Cut::new(area);
    let _ = cut.top(metrics.space(space::SM));
    let track = cut.top(metrics.px(PROGRESS_H));
    ui.painter().rect_filled(track, 0, theme.surface.control);
    let done = egui::Rect::from_min_size(
        track.min,
        Vec2::new(
            track.width() * f32::from(video.played.min(1000)) / 1000.0,
            track.height(),
        ),
    );
    ui.painter().rect_filled(done, 0, theme.emphasis);
    let _ = cut.top(metrics.space(space::SM));
    let side = metrics.px(size::CONTROL);
    let row = cut.top(side);
    let button = Rect::from_min_size(row.min, Vec2::splat(side));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("live-video")
            .max_rect(button),
    );
    let icon = if video.paused {
        patmos_kit::Icon::Play
    } else {
        patmos_kit::Icon::Pause
    };
    if patmos_kit::IconButton::new(icon, &video.play_label)
        .variant(patmos_kit::Variant::Secondary)
        .enabled(video.ready)
        .show(&mut child, metrics, "live-video-play")
        .intent
        .is_some()
    {
        intents.push(Intent::PlayPause);
    }
    let words = Rect::from_min_max(
        egui::pos2(button.right() + metrics.space(space::MD), row.top()),
        row.max,
    );
    let (font, color) = if video.closing {
        (metrics.strong(TextRole::Title), theme.emphasis)
    } else {
        (metrics.font(TextRole::Body), theme.text.primary)
    };
    patmos_kit::paint_text(ui, words, &video.time, font, color, Align2::LEFT_CENTER);
    let _ = cut.top(metrics.space(space::SM));
    patmos_kit::paint_text(
        ui,
        cut.top(metrics.px(size::CAPTION_H)),
        &video.end,
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
}

/// The live video's progress line, at scale 1.
const PROGRESS_H: f32 = 4.0;

/// "Próximo →", its top right corner at `corner`: grey, since amber is for what is live. Returns
/// its rectangle.
pub(super) fn next_tag(ui: &egui::Ui, corner: egui::Pos2, metrics: Metrics, text: &str) -> Rect {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Caption);
    let width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), theme.text.primary)
        .size()
        .x
        + metrics.space(space::MD) * 2.0;
    let rect = Rect::from_min_size(
        egui::Pos2::new(corner.x - width, corner.y),
        Vec2::new(width, metrics.px(size::CAPTION_H)),
    );
    ui.painter().rect(
        rect,
        metrics.radius(radius::SM),
        theme.surface.bg,
        Stroke::new(1.0, theme.text.muted),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        font,
        theme.text.primary,
        Align2::CENTER_CENTER,
    );
    rect
}

fn paint_row(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    row: &Row,
    live: bool,
    next: Option<&str>,
    hovered: bool,
) {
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
    let mut heading = cut.top(metrics.px(size::CAPTION_H));
    if let Some(tag) = next {
        let tag = next_tag(ui, heading.right_top(), metrics, tag);
        heading.max.x = (tag.left() - metrics.space(space::XS)).max(heading.left());
    }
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
            next: None,
            end: None,
            clickable: true,
            video: None,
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
    fn the_live_row_and_the_next_one_are_scrolled_into_a_short_list() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let metrics =
            super::super::window_metrics(Vec2::new(1280.0, 680.0), super::super::SizeChoice::Auto);
        // The rows under Programa at 1280×680 with Fundos open.
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(304.0, 164.0));
        let mut long = state(Some(5));
        long.rows = (0..12)
            .map(|index| Row {
                heading: format!("Verso {index}"),
                lines: vec!["um".to_owned(), "dois".to_owned()],
            })
            .collect();
        long.next = Some((6, "Próximo →".to_owned()));
        let mut rows = Vec::new();
        for _ in 0..60 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1280.0, 680.0),
                )),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                let _ = show(ui, rect, metrics, Some(&long));
            });
            rows = rows_of(&output.shapes, metrics);
            output.drop_without_applying_deltas();
        }
        rows.retain(|row| row.width() > 100.0);
        assert_eq!(rows.len(), 12);
        for row in &rows[5..7] {
            assert!(row.top() >= 0.0 && row.bottom() <= rect.bottom(), "{row:?}");
        }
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
