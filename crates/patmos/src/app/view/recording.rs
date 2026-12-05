//! Timing recording: the whole centre while a song's timings are being recorded.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. The session, the keys
//! (Space, Backspace, Esc) and what "Concluir" writes are the application's.

use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::i18n::Tr;
use crate::kit::{self, ButtonRole, ChoiceGrid, Metrics, RoleButton};

/// Which pass the session is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    MissingOnly,
    All,
    /// "Regravar esta ocorrência": no radio is chosen.
    Occurrence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Ready,
    Marking,
    Skipping,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Slide {
    pub text: String,
    /// The text carries bold, italic and emphasis markup.
    pub markup: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    pub step: usize,
    pub heading: Option<String>,
    pub slide: Slide,
    pub duration: Option<String>,
    pub countdown: Option<String>,
    pub current: bool,
}

pub(crate) struct State<'a> {
    pub mode: Mode,
    /// The radios work only while no row is open.
    pub modes_enabled: bool,
    pub phase: Phase,
    pub current: &'a Slide,
    pub next: Option<&'a Slide>,
    pub countdown: Option<&'a str>,
    pub lines: &'a [Line],
    /// Row kept in view.
    pub scroll_to: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Start(Instant),
    Mark(Instant),
    Undo(Instant),
    Finish,
    Cancel,
    MissingOnly,
    All,
    Occurrence(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    MissingOnly,
    All,
    Start,
    Mark,
    Undo,
    Finish,
    Cancel,
    RowMenu(usize),
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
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
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    ui.painter().rect_filled(rect, CornerRadius::ZERO, kit::BG);
    let pad = metrics.px(kit::PAD) * 2.0;
    let rect = rect.shrink(pad);
    let gap = metrics.px(kit::GAP);
    let h = metrics.px(kit::COMMAND_H);
    let mut top = rect.top();

    // Title row: heading left, Cancelar and Concluir right.
    let title = Rect::from_min_size(rect.min, Vec2::new(rect.width(), metrics.px(kit::TITLE_H)));
    kit::paint_text(
        ui,
        title,
        &tr.t("record-timings"),
        kit::bold(metrics.px(kit::FONT_TITLE)),
        kit::TEXT,
        Align2::LEFT_CENTER,
    );
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("rec-bar")
            .max_rect(title)
            .layout(egui::Layout::right_to_left(Align::Center)),
    );
    bar.spacing_mut().item_spacing.x = gap;
    let finish = kit::role_button(
        &mut bar,
        metrics,
        "rec-finish",
        RoleButton {
            label: &tr.t("record-finish"),
            role: ButtonRole::Save,
            enabled: true,
            width: kit::BUTTON_W,
        },
    );
    out.controls.push((Control::Finish, finish.rect));
    if finish.intent.is_some() {
        out.intents.push(Intent::Finish);
    }
    let cancel = kit::role_button(
        &mut bar,
        metrics,
        "rec-cancel",
        RoleButton {
            label: &tr.t("cancel"),
            role: ButtonRole::Close,
            enabled: true,
            width: kit::CLOSE_W,
        },
    );
    out.controls.push((Control::Cancel, cancel.rect));
    if cancel.intent.is_some() {
        out.intents.push(Intent::Cancel);
    }
    top += title.height() + gap;

    // Modes.
    let modes = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(metrics.px(kit::REC_MODE_W), h),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("rec-modes").max_rect(modes));
    let missing = tr.t("record-missing");
    let all = tr.t("record-all");
    let labels = [missing.as_str(), all.as_str()];
    let picked = kit::choice_grid(
        &mut child,
        metrics,
        "rec-mode",
        ChoiceGrid {
            labels: &labels,
            selected: match state.mode {
                Mode::MissingOnly => Some(0),
                Mode::All => Some(1),
                Mode::Occurrence => None,
            },
            columns: 2,
            enabled: state.modes_enabled,
            width: kit::REC_MODE_W,
        },
    );
    let half = Vec2::new(modes.width() / 2.0, h);
    out.controls
        .push((Control::MissingOnly, Rect::from_min_size(modes.min, half)));
    out.controls.push((
        Control::All,
        Rect::from_min_size(modes.min + Vec2::new(half.x, 0.0), half),
    ));
    match picked.intent {
        Some(kit::ChoiceIntent::Choose(0)) => out.intents.push(Intent::MissingOnly),
        Some(kit::ChoiceIntent::Choose(_)) => out.intents.push(Intent::All),
        None => {}
    }
    if state.mode == Mode::Occurrence && state.modes_enabled {
        let label = Rect::from_min_max(
            Pos2::new(modes.right() + gap, top),
            Pos2::new(rect.right(), top + h),
        );
        kit::paint_text(
            ui,
            label,
            &tr.t("record-occurrence"),
            kit::semibold(metrics.px(kit::FONT_BODY)),
            kit::ACCENT_LIGHT,
            Align2::LEFT_CENTER,
        );
    }
    top += h + gap;

    // The slide being timed, its countdown and the next one.
    let hero = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(rect.width(), metrics.px(kit::REC_HERO_H)),
    );
    paint_hero(ui, hero, metrics, tr, state);
    top += hero.height() + gap;

    // Start or Mark, and Undo.
    let mark_h = metrics.px(kit::REC_MARK_H);
    let bar_rect =
        Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), mark_h));
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("rec-transport")
            .max_rect(bar_rect)
            .layout(egui::Layout::left_to_right(Align::Center)),
    );
    row.spacing_mut().item_spacing.x = gap;
    let undo_w = kit::BUTTON_W * 1.6;
    if state.phase != Phase::Finished {
        let width = (bar_rect.width() - metrics.px(undo_w) - gap) / metrics.scale;
        let (label, control) = if state.phase == Phase::Ready {
            (tr.t("record-start"), Control::Start)
        } else {
            (tr.t("record-mark"), Control::Mark)
        };
        let response = kit::role_button_h(
            &mut row,
            metrics,
            "rec-mark",
            RoleButton {
                label: &label,
                role: ButtonRole::Save,
                enabled: state.phase != Phase::Skipping,
                width: width.max(1.0),
            },
            kit::REC_MARK_H,
        );
        out.controls.push((control, response.rect));
        if response.intent.is_some() {
            out.intents.push(if state.phase == Phase::Ready {
                Intent::Start(Instant::now())
            } else {
                Intent::Mark(Instant::now())
            });
        }
    }
    let undo = kit::role_button_h(
        &mut row,
        metrics,
        "rec-undo",
        RoleButton {
            label: &tr.t("record-undo"),
            role: ButtonRole::Choice { on: false },
            enabled: true,
            width: undo_w,
        },
        kit::REC_MARK_H,
    );
    out.controls.push((Control::Undo, undo.rect));
    if undo.intent.is_some() {
        out.intents.push(Intent::Undo(Instant::now()));
    }
    top += mark_h + gap;

    // The rows.
    let list = Rect::from_min_max(Pos2::new(rect.left(), top), rect.max);
    if list.height() > 0.0 {
        paint_rows(ui, list, metrics, tr, state, &mut out);
    }
    out
}

fn markup_job(slide: &Slide, size: f32, color: egui::Color32, width: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width.max(1.0);
    let line_height = Some(size * 1.3);
    let runs = if slide.markup {
        patmos_core::spans(&slide.text)
    } else {
        Vec::new()
    };
    if runs.is_empty() {
        job.append(
            &slide.text,
            0.0,
            egui::text::TextFormat {
                font_id: kit::semibold(size),
                color,
                line_height,
                ..Default::default()
            },
        );
        return job;
    }
    for span in runs {
        job.append(
            &span.text,
            0.0,
            egui::text::TextFormat {
                font_id: if span.bold {
                    kit::bold(size)
                } else {
                    kit::regular(size)
                },
                color: if span.emphasis { kit::EMPHASIS } else { color },
                italics: span.italic,
                line_height,
                ..Default::default()
            },
        );
    }
    job
}

fn paint_hero(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, state: &State<'_>) {
    let radius = metrics.radius(kit::RADIUS_LG);
    ui.painter().rect(
        rect,
        CornerRadius::same(radius),
        kit::CARD,
        Stroke::new(1.0, kit::BORDER),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(metrics.px(kit::PAD) * 1.5);
    let painter = ui.painter().with_clip_rect(inner);
    let mut y = inner.top();
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout_job(markup_job(
            state.current,
            metrics.px(kit::FONT_HERO),
            kit::TEXT,
            inner.width(),
        ))
    });
    let used = galley.size().y;
    painter.galley(Pos2::new(inner.left(), y), galley, kit::TEXT);
    y += used + metrics.px(kit::GAP);
    if let Some(countdown) = state.countdown {
        painter.text(
            Pos2::new(inner.left(), y),
            Align2::LEFT_TOP,
            countdown,
            kit::semibold(metrics.px(kit::FONT_TITLE)),
            kit::ACCENT_LIGHT,
        );
        y += metrics.px(kit::FONT_TITLE) * 1.4;
    }
    if let Some(next) = state.next {
        painter.text(
            Pos2::new(inner.left(), y),
            Align2::LEFT_TOP,
            tr.t("record-next"),
            kit::bold(metrics.px(kit::FONT_SMALL)),
            kit::STEP,
        );
        y += metrics.px(kit::FONT_SMALL) * 1.5;
        let galley = ui.fonts_mut(|fonts| {
            fonts.layout_job(markup_job(
                next,
                metrics.px(kit::FONT_HERO_NEXT),
                kit::TEXT_SOFT,
                inner.width(),
            ))
        });
        painter.galley(Pos2::new(inner.left(), y), galley, kit::TEXT_SOFT);
    }
}

fn paint_rows(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("rec-list")
            .max_rect(rect)
            .layout(egui::Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect);
    let last_id = child.scope_id().with("rec-last-scroll");
    let last: Option<Option<usize>> = child.data(|data| data.get_temp(last_id));
    let follow = last != Some(state.scroll_to);
    child.data_mut(|data| data.insert_temp(last_id, state.scroll_to));
    let gap = metrics.px(kit::GAP);
    egui::ScrollArea::vertical()
        .id_salt("rec-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = gap;
            for (index, line) in state.lines.iter().enumerate() {
                if let Some(heading) = &line.heading {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), metrics.px(kit::REC_HEAD_H)),
                        Sense::hover(),
                    );
                    kit::paint_text(
                        ui,
                        rect,
                        heading,
                        kit::bold(metrics.px(kit::FONT_SMALL)),
                        kit::STEP,
                        Align2::LEFT_BOTTOM,
                    );
                }
                let row = paint_row(ui, metrics, tr, index, line, out);
                if line.current && follow {
                    ui.scroll_to_rect(row, Some(Align::Center));
                }
            }
        });
}

fn paint_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    line: &Line,
    out: &mut Out,
) -> Rect {
    let pad = metrics.px(kit::PAD);
    let width = ui.available_width();
    let side = metrics.px(kit::MENU_SIDE);
    let time_w = metrics.px(kit::REC_TIME_W);
    let text_w = (width - pad * 4.0 - side - time_w).max(40.0);
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout_job(markup_job(
            &line.slide,
            metrics.px(kit::FONT_SLIDE),
            kit::TEXT,
            text_w,
        ))
    });
    let height = (galley.size().y + pad * 2.0).max(metrics.px(kit::REC_ROW_MIN_H));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let (fill, border) = if line.countdown.is_some() {
        (kit::ACCENT_BG, kit::ACCENT)
    } else if line.current {
        (kit::CARD, kit::ACCENT)
    } else {
        (kit::CARD, kit::BORDER)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(metrics.radius(kit::RADIUS_LG)),
        fill,
        Stroke::new(metrics.px(kit::SLIDE_STROKE), border),
        StrokeKind::Inside,
    );
    let text_pos = Pos2::new(
        rect.left() + pad * 1.5,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(text_pos, galley, kit::TEXT);
    let menu = Rect::from_center_size(
        Pos2::new(rect.right() - pad - side / 2.0, rect.center().y),
        Vec2::splat(side),
    );
    let time = Rect::from_min_max(
        Pos2::new(menu.left() - pad - time_w, rect.top()),
        Pos2::new(menu.left() - pad, rect.bottom()),
    );
    if let Some(countdown) = &line.countdown {
        kit::paint_text(
            ui,
            time,
            countdown,
            kit::semibold(metrics.px(kit::FONT_BODY)),
            kit::ACCENT_LIGHT,
            Align2::RIGHT_CENTER,
        );
    } else if let Some(duration) = &line.duration {
        kit::paint_text(
            ui,
            time,
            duration,
            kit::regular(metrics.px(kit::FONT_BODY)),
            kit::TEXT_SOFT,
            Align2::RIGHT_CENTER,
        );
    } else {
        ui.painter().circle_filled(
            Pos2::new(time.right() - metrics.px(kit::MARK_DOT), time.center().y),
            metrics.px(kit::MARK_DOT),
            kit::MUTED,
        );
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("rec-menu", index))
            .max_rect(menu),
    );
    let button = kit::menu_button(
        &mut child,
        metrics,
        ("rec-menu-button", index),
        kit::MenuButton {
            label: &tr.t("record-row-menu"),
            enabled: true,
            on: false,
        },
    );
    out.controls.push((Control::RowMenu(index), button.rect));
    let response = ui.interact(
        button.rect,
        ui.scope_id().with(("rec-menu-hit", index)),
        Sense::click(),
    );
    let label = tr.t("record-occurrence");
    let picked = kit::Menu::new(kit::RUN_MENU_W)
        .show(egui::Popup::menu(&response), metrics, |body| {
            let hit = body.item(&label).show().intent.is_some();
            if hit {
                body.close();
            }
            hit
        })
        .is_some_and(|menu| menu.inner);
    if picked {
        out.intents.push(Intent::Occurrence(line.step));
    }
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    fn slide(text: &str) -> Slide {
        Slide {
            text: text.to_owned(),
            markup: true,
        }
    }

    fn lines() -> Vec<Line> {
        (0..3)
            .map(|n| Line {
                step: n,
                heading: (n == 0).then(|| "Verso".to_owned()),
                slide: slide("Graça que me alcançou"),
                duration: (n == 1).then(|| "0:12".to_owned()),
                countdown: None,
                current: n == 0,
            })
            .collect()
    }

    fn render(ctx: &egui::Context, state: &State<'_>, events: Vec<egui::Event>) -> Out {
        let tr = Tr::new("pt-BR");
        let rect = Rect::from_min_size(Pos2::new(200.0, 40.0), Vec2::new(800.0, 600.0));
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(show(ui, rect, Metrics::new(1.0), &tr, state));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = egui::Context::default();
        kit::apply_style(&ctx);
        let _ = render(&ctx, state, Vec::new());
        let first = render(&ctx, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let event = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render(&ctx, state, vec![egui::Event::PointerMoved(pos)]);
        let _ = render(&ctx, state, vec![event(true)]);
        render(&ctx, state, vec![event(false)]).intents
    }

    fn state<'a>(phase: Phase, mode: Mode, current: &'a Slide, rows: &'a [Line]) -> State<'a> {
        State {
            mode,
            modes_enabled: phase == Phase::Ready,
            phase,
            current,
            next: None,
            countdown: None,
            lines: rows,
            scroll_to: Some(0),
        }
    }

    #[test]
    fn every_button_gives_its_intent() {
        let current = slide("Graça");
        let rows = lines();
        let ready = state(Phase::Ready, Mode::MissingOnly, &current, &rows);
        assert!(matches!(
            click(&ready, Control::Start)[..],
            [Intent::Start(_)]
        ));
        assert!(matches!(
            click(&ready, Control::Undo)[..],
            [Intent::Undo(_)]
        ));
        assert_eq!(click(&ready, Control::Finish), vec![Intent::Finish]);
        assert_eq!(click(&ready, Control::Cancel), vec![Intent::Cancel]);
        assert_eq!(click(&ready, Control::All), vec![Intent::All]);
        let all = state(Phase::Ready, Mode::All, &current, &rows);
        assert_eq!(click(&all, Control::MissingOnly), vec![Intent::MissingOnly]);
        let marking = state(Phase::Marking, Mode::MissingOnly, &current, &rows);
        assert!(matches!(
            click(&marking, Control::Mark)[..],
            [Intent::Mark(_)]
        ));
    }

    #[test]
    fn the_modes_are_off_while_a_row_is_open_and_mark_waits_for_a_skip() {
        let current = slide("Graça");
        let rows = lines();
        let marking = state(Phase::Marking, Mode::MissingOnly, &current, &rows);
        assert!(click(&marking, Control::All).is_empty());
        let skipping = state(Phase::Skipping, Mode::MissingOnly, &current, &rows);
        assert!(click(&skipping, Control::Mark).is_empty());
    }

    #[test]
    fn finished_hides_the_mark_button() {
        let current = slide("Tempos gravados");
        let rows = lines();
        let finished = state(Phase::Finished, Mode::MissingOnly, &current, &rows);
        let ctx = egui::Context::default();
        kit::apply_style(&ctx);
        let out = render(&ctx, &finished, Vec::new());
        assert!(
            out.controls
                .iter()
                .all(|(control, _)| !matches!(control, Control::Start | Control::Mark))
        );
        assert!(out.controls.iter().any(|(c, _)| *c == Control::Undo));
    }

    #[test]
    fn a_row_has_a_menu_button() {
        let current = slide("Graça");
        let rows = lines();
        let ready = state(Phase::Ready, Mode::Occurrence, &current, &rows);
        let ctx = egui::Context::default();
        kit::apply_style(&ctx);
        let out = render(&ctx, &ready, Vec::new());
        assert!(out.controls.iter().any(|(c, _)| *c == Control::RowMenu(0)));
    }
}
