//! Timing recording: the whole centre while a song's timings are being recorded.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. The session, the keys
//! (Space, Backspace, Esc) and what "Concluir" writes are the application's.

use super::purpose::{Purpose, PurposeExt};
use patmos_kit::ThemeExt;
use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use super::{FONT_SLIDE, RUN_MENU_W, SLIDE_STROKE};
use crate::i18n::Tr;
use patmos_kit::{
    self, Button, ChoiceGrid, Icon, Metrics, Size, TextRole, Variant, Width, place, space,
};

/// "Só o que falta · Tudo" in the header, right.
const REC_MODE_W: f32 = 240.0;
/// The card with the line being timed, what comes after it and the progress.
const REC_HERO_H: f32 = 136.0;
const REC_PROGRESS_H: f32 = 4.0;
const REC_ROW_MIN_H: f32 = 34.0;
const REC_ROW_GAP: f32 = 2.0;
const REC_TIME_W: f32 = 104.0;
const REC_UNDO_W: f32 = 140.0;
const REC_FINISH_W: f32 = 140.0;
const REC_CANCEL_W: f32 = 100.0;
const FONT_HERO_NEXT: f32 = 15.0;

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
    /// The song being timed, after "Gravar tempos ·" in the header.
    pub title: &'a str,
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

/// The recording page: the page header ("Voltar", "Gravar tempos · song", the modes), the hero
/// card, the mark key with Desfazer, the lines, and the foot (a hint, Cancelar, Concluir).
/// "Voltar" cancels, like Esc.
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
    let pad = metrics.space(space::LG);
    let modes_w = metrics.px(REC_MODE_W);
    let heading = tr.t("record-timings");
    let full = if state.title.is_empty() {
        heading
    } else {
        format!("{heading} · {}", state.title)
    };
    let room = rect.right() - pad - modes_w - pad - super::page::title_left(rect, metrics);
    let title = patmos_kit::ellipsize(ui, &full, metrics.strong(TextRole::Title), room.max(0.0));
    let framed = super::page::frame_with(ui, rect, metrics, tr, true, None, &title);
    if framed.back {
        out.intents.push(Intent::Cancel);
    }
    modes(ui, framed.parts.header, metrics, tr, state, &mut out);
    let body = framed.parts.body;
    if body.width() > 0.0 && body.height() > 0.0 {
        let inner = Rect::from_min_max(
            Pos2::new(body.left() + pad, body.top() + pad),
            Pos2::new(body.right() - pad, body.bottom()),
        );
        let gap = metrics.space(space::MD);
        let hero = Rect::from_min_size(inner.min, Vec2::new(inner.width(), metrics.px(REC_HERO_H)));
        paint_hero(ui, hero, metrics, tr, state);
        let keys = Rect::from_min_size(
            Pos2::new(inner.left(), hero.bottom() + gap),
            Vec2::new(inner.width(), metrics.px(Size::Lg.height())),
        );
        transport(ui, keys, metrics, tr, state, &mut out);
        let list = Rect::from_min_max(Pos2::new(inner.left(), keys.bottom() + gap), inner.max);
        if list.height() > 0.0 {
            paint_rows(ui, list, metrics, tr, state, &mut out);
        }
    }
    foot(ui, framed.parts.foot, metrics, tr, state, &mut out);
    out
}

/// "Só o que falta · Tudo" at the right of the header. In "Regravar esta ocorrência" neither is
/// chosen; the foot says which pass it is.
fn modes(
    ui: &mut egui::Ui,
    header: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let pad = metrics.space(space::LG);
    let h = metrics.px(patmos_kit::size::CONTROL);
    let modes = Rect::from_min_size(
        Pos2::new(
            header.right() - pad - metrics.px(REC_MODE_W),
            header.center().y - h / 2.0,
        ),
        Vec2::new(metrics.px(REC_MODE_W), h),
    );
    let mut child = place(ui, modes, "rec-modes");
    let missing = tr.t("record-missing");
    let all = tr.t("record-all");
    let labels = [missing.as_str(), all.as_str()];
    let picked = patmos_kit::choice_grid(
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
            item_enabled: &[],
            width: REC_MODE_W,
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
        Some(patmos_kit::ChoiceIntent::Choose(0)) => out.intents.push(Intent::MissingOnly),
        Some(patmos_kit::ChoiceIntent::Choose(_)) => out.intents.push(Intent::All),
        None => {}
    }
}

/// The blue mark key (Começar before the first line) with its Espaço cap, and Desfazer. Both
/// keep their places in every phase; when the song is done the mark key is gone.
fn transport(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let gap = metrics.space(space::MD);
    let undo_rect = Rect::from_min_max(
        Pos2::new(rect.right() - metrics.px(REC_UNDO_W), rect.top()),
        rect.max,
    );
    let mark_rect = Rect::from_min_max(rect.min, Pos2::new(undo_rect.left() - gap, rect.bottom()));
    if state.phase != Phase::Finished && mark_rect.width() > 0.0 {
        let (label, control) = if state.phase == Phase::Ready {
            (tr.t("record-start"), Control::Start)
        } else {
            (tr.t("record-mark"), Control::Mark)
        };
        let mut at = place(ui, mark_rect, "rec-mark-at");
        let response = Button::new(&label)
            .variant(Variant::Default)
            .size(Size::Lg)
            .width(Width::Fill)
            .enabled(state.phase != Phase::Skipping)
            .show(&mut at, metrics, "rec-mark");
        out.controls.push((control, mark_rect));
        space_cap(ui, mark_rect, metrics, tr, &label);
        if response.intent.is_some() {
            out.intents.push(if state.phase == Phase::Ready {
                Intent::Start(Instant::now())
            } else {
                Intent::Mark(Instant::now())
            });
        }
    }
    let label = tr.t("record-undo");
    let mut at = place(ui, undo_rect, "rec-undo-at");
    let undo = Button::new(&label)
        .size(Size::Lg)
        .width(Width::Fill)
        .show(&mut at, metrics, "rec-undo");
    out.controls.push((Control::Undo, undo_rect));
    if undo.intent.is_some() {
        out.intents.push(Intent::Undo(Instant::now()));
    }
}

/// The "Espaço" key cap, left of the centred label of the mark button, as the wireframe
/// draws it. Its place hangs on the label's width only, never on the phase.
fn space_cap(ui: &egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, label: &str) {
    let theme = ui.theme();
    let key = tr.t("record-key-space");
    let label_w = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            metrics.font(TextRole::Body),
            theme.accent.on,
        )
        .size()
        .x;
    let font = metrics.strong(TextRole::Small);
    let key_w = ui
        .painter()
        .layout_no_wrap(key.clone(), font.clone(), theme.accent.on)
        .size()
        .x
        + metrics.space(space::MD) * 2.0;
    let cap_h = metrics.px(patmos_kit::size::CONTROL) * 0.8;
    let right = rect.center().x - label_w * 0.5 - metrics.space(space::MD);
    let cap = Rect::from_min_size(
        Pos2::new(right - key_w, rect.center().y - cap_h * 0.5),
        Vec2::new(key_w, cap_h),
    );
    if cap.left() <= rect.left() {
        return;
    }
    ui.painter().rect_filled(
        cap,
        egui::CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
        theme.accent.bg,
    );
    patmos_kit::paint_text(
        ui,
        cap,
        &key,
        font,
        theme.text.primary,
        Align2::CENTER_CENTER,
    );
}

/// The foot: a muted hint on the left, Cancelar and the blue Concluir on the right.
fn foot(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let pad = metrics.space(space::LG);
    let gap = metrics.space(space::SM);
    let h = metrics.px(patmos_kit::size::CONTROL);
    let top = rect.center().y - h / 2.0;
    let finish = Rect::from_min_size(
        Pos2::new(rect.right() - pad - metrics.px(REC_FINISH_W), top),
        Vec2::new(metrics.px(REC_FINISH_W), h),
    );
    let cancel = Rect::from_min_size(
        Pos2::new(finish.left() - gap - metrics.px(REC_CANCEL_W), top),
        Vec2::new(metrics.px(REC_CANCEL_W), h),
    );
    let hint = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top()),
        Pos2::new((cancel.left() - pad).max(rect.left() + pad), rect.bottom()),
    );
    let text = if state.mode == Mode::Occurrence {
        tr.t("record-occurrence")
    } else {
        tr.t("record-hint")
    };
    let font = metrics.font(TextRole::Small);
    let line = patmos_kit::ellipsize(ui, &text, font.clone(), hint.width());
    let ink = if state.mode == Mode::Occurrence {
        ui.theme().accent.light
    } else {
        ui.theme().text.muted
    };
    patmos_kit::paint_text(ui, hint, &line, font, ink, Align2::LEFT_CENTER);
    let label = tr.t("cancel");
    let mut at = place(ui, cancel, "rec-cancel-at");
    if Button::new(&label)
        .purpose(Purpose::Plain)
        .width(Width::Fill)
        .show(&mut at, metrics, "rec-cancel")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Cancel);
    }
    out.controls.push((Control::Cancel, cancel));
    let label = tr.t("record-finish");
    let mut at = place(ui, finish, "rec-finish-at");
    if Button::new(&label)
        .variant(Variant::Default)
        .width(Width::Fill)
        .show(&mut at, metrics, "rec-finish")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Finish);
    }
    out.controls.push((Control::Finish, finish));
}

fn markup_job(
    slide: &Slide,
    size: f32,
    color: egui::Color32,
    emphasis: egui::Color32,
    width: f32,
) -> egui::text::LayoutJob {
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
                font_id: patmos_kit::semibold(size),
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
                    patmos_kit::bold(size)
                } else {
                    patmos_kit::regular(size)
                },
                color: if span.emphasis { emphasis } else { color },
                italics: span.italic,
                line_height,
                ..Default::default()
            },
        );
    }
    job
}

/// Which line is being timed and how many lines there are; and how many have a time.
fn progress(state: &State<'_>) -> (Option<usize>, usize, usize) {
    let current = state.lines.iter().position(|line| line.current);
    let done = state
        .lines
        .iter()
        .filter(|line| line.duration.is_some())
        .count();
    (current, done, state.lines.len())
}

/// The card: "AGORA · LINHA 3 DE 6" (and the countdown at the right), the line in Hero type,
/// "depois:" with the next line, and a progress bar of the lines that have a time. The border
/// is blue while a line is being marked.
fn paint_hero(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, state: &State<'_>) {
    let theme = ui.theme();
    let marking = matches!(state.phase, Phase::Marking | Phase::Skipping);
    ui.painter().rect(
        rect,
        CornerRadius::same(metrics.radius(patmos_kit::radius::LG)),
        theme.surface.card,
        Stroke::new(
            1.0,
            if marking {
                theme.accent.base
            } else {
                theme.border.subtle
            },
        ),
        StrokeKind::Inside,
    );
    let inner = rect.shrink2(Vec2::new(
        metrics.space(space::LG),
        metrics.space(space::MD),
    ));
    let painter = ui.painter().with_clip_rect(inner);
    let (current, done, total) = progress(state);
    let caption = match (state.phase, current) {
        (Phase::Ready | Phase::Finished, _) => tr.t_count("record-lines", total),
        (_, Some(at)) => tr.t_args(
            "record-now",
            &[("n", (at + 1).to_string()), ("total", total.to_string())],
        ),
        (_, None) => tr.t("record-timings"),
    };
    let small = metrics.px(TextRole::Small.size());
    let caption_h = small * 1.5;
    let caption_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), caption_h));
    patmos_kit::paint_text(
        ui,
        caption_rect,
        &caption.to_uppercase(),
        patmos_kit::bold(small),
        theme.text.step,
        Align2::LEFT_CENTER,
    );
    if let Some(countdown) = state.countdown {
        patmos_kit::paint_text(
            ui,
            caption_rect,
            countdown,
            patmos_kit::semibold(metrics.px(TextRole::Body.size())),
            theme.accent.light,
            Align2::RIGHT_CENTER,
        );
    }
    let bar_h = metrics.px(REC_PROGRESS_H);
    let bar = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - bar_h), inner.max);
    let next_h = metrics.px(FONT_HERO_NEXT) * 1.4;
    let next_rect = Rect::from_min_max(
        Pos2::new(inner.left(), bar.top() - metrics.space(space::MD) - next_h),
        Pos2::new(inner.right(), bar.top() - metrics.space(space::MD)),
    );
    let line_rect = Rect::from_min_max(
        Pos2::new(inner.left(), caption_rect.bottom()),
        Pos2::new(inner.right(), next_rect.top()),
    );
    let emphasis = theme.emphasis;
    let galley = ui.fonts_mut(|fonts| {
        let mut job = markup_job(
            state.current,
            metrics.px(TextRole::Hero.size()),
            theme.text.primary,
            emphasis,
            line_rect.width(),
        );
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = false;
        job.wrap.overflow_character = Some('…');
        fonts.layout_job(job)
    });
    let at = Align2::LEFT_CENTER
        .anchor_size(line_rect.left_center(), galley.size())
        .min;
    painter.galley(at, galley, theme.text.primary);
    if let Some(next) = state.next {
        let label = tr.t("record-next");
        let font = patmos_kit::regular(metrics.px(FONT_HERO_NEXT));
        let label_w = painter
            .layout_no_wrap(label.clone(), font.clone(), theme.text.muted)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            next_rect,
            &label,
            font,
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        let left = next_rect.left() + label_w + metrics.space(space::SM);
        let galley = ui.fonts_mut(|fonts| {
            let mut job = markup_job(
                next,
                metrics.px(FONT_HERO_NEXT),
                theme.text.soft,
                emphasis,
                (next_rect.right() - left).max(1.0),
            );
            job.wrap.max_rows = 1;
            job.wrap.overflow_character = Some('…');
            fonts.layout_job(job)
        });
        let at = Align2::LEFT_CENTER
            .anchor_size(Pos2::new(left, next_rect.center().y), galley.size())
            .min;
        painter.galley(at, galley, theme.text.soft);
    }
    let round = CornerRadius::same((bar_h / 2.0).round() as u8);
    painter.rect_filled(bar, round, theme.border.subtle);
    if total > 0 && done > 0 {
        let fill = Rect::from_min_size(
            bar.min,
            Vec2::new(bar.width() * done as f32 / total as f32, bar.height()),
        );
        painter.rect_filled(fill, round, theme.accent.base);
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
    egui::ScrollArea::vertical()
        .id_salt("rec-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = metrics.px(REC_ROW_GAP);
            for (index, line) in state.lines.iter().enumerate() {
                if let Some(heading) = &line.heading {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(
                            ui.available_width(),
                            metrics.px(patmos_kit::size::CAPTION_H),
                        ),
                        Sense::hover(),
                    );
                    patmos_kit::paint_text(
                        ui,
                        rect.shrink2(Vec2::new(metrics.space(space::MD), 0.0)),
                        &heading.to_uppercase(),
                        patmos_kit::bold(metrics.px(TextRole::Small.size())),
                        ui.theme().text.step,
                        Align2::LEFT_BOTTOM,
                    );
                }
                let row = paint_row(ui, metrics, tr, state.phase, index, line, out);
                if line.current && follow {
                    ui.scroll_to_rect(row, Some(Align::Center));
                }
            }
        });
}

/// One line: its text, then at the right its time ("✓ 0:04"), "marcando…" on the line being
/// marked, its countdown, or a dash; then its menu. The line being marked is outlined in blue.
fn paint_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    phase: Phase,
    index: usize,
    line: &Line,
    out: &mut Out,
) -> Rect {
    let pad = metrics.space(space::MD);
    let width = ui.available_width();
    let side = metrics.px(patmos_kit::size::CONTROL_SM);
    let time_w = metrics.px(REC_TIME_W);
    let text_w = (width - pad * 4.0 - side - time_w).max(40.0);
    let theme = ui.theme();
    let emphasis = theme.emphasis;
    let ink = if line.duration.is_some() || line.current {
        theme.text.primary
    } else {
        theme.text.soft
    };
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout_job(markup_job(
            &line.slide,
            metrics.px(FONT_SLIDE),
            ink,
            emphasis,
            text_w,
        ))
    });
    let height = (galley.size().y + metrics.space(space::SM) * 2.0).max(metrics.px(REC_ROW_MIN_H));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    if line.countdown.is_some() {
        ui.painter().rect(
            rect,
            corner,
            theme.accent.bg,
            Stroke::new(metrics.px(SLIDE_STROKE), theme.accent.base),
            StrokeKind::Inside,
        );
    } else if line.current {
        ui.painter().rect_stroke(
            rect,
            corner,
            Stroke::new(metrics.px(SLIDE_STROKE), theme.accent.base),
            StrokeKind::Inside,
        );
    }
    let text_pos = Pos2::new(rect.left() + pad, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, ink);
    let menu = Rect::from_center_size(
        Pos2::new(rect.right() - pad / 2.0 - side / 2.0, rect.center().y),
        Vec2::splat(side),
    );
    let time = Rect::from_min_max(
        Pos2::new(menu.left() - pad - time_w, rect.top()),
        Pos2::new(menu.left() - pad / 2.0, rect.bottom()),
    );
    let body = metrics.px(TextRole::Body.size());
    if let Some(countdown) = &line.countdown {
        patmos_kit::paint_text(
            ui,
            time,
            countdown,
            patmos_kit::semibold(body),
            theme.accent.light,
            Align2::RIGHT_CENTER,
        );
    } else if let Some(duration) = &line.duration {
        let font = patmos_kit::regular(body);
        let duration_w = ui
            .painter()
            .layout_no_wrap(duration.clone(), font.clone(), theme.text.soft)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            time,
            duration,
            font,
            theme.text.soft,
            Align2::RIGHT_CENTER,
        );
        let edge = metrics.px(patmos_kit::size::ICON) * 0.8;
        let check = Rect::from_center_size(
            Pos2::new(
                time.right() - duration_w - metrics.space(space::SM) - edge / 2.0,
                time.center().y,
            ),
            Vec2::splat(edge),
        );
        patmos_kit::paint_icon(ui, check, Icon::Check, metrics, theme.text.soft);
    } else if line.current && matches!(phase, Phase::Marking | Phase::Skipping) {
        patmos_kit::paint_text(
            ui,
            time,
            &tr.t("record-marking"),
            patmos_kit::regular(body),
            theme.text.primary,
            Align2::RIGHT_CENTER,
        );
    } else {
        patmos_kit::paint_text(
            ui,
            time,
            "—",
            patmos_kit::regular(body),
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("rec-menu", index))
            .max_rect(menu),
    );
    let button = patmos_kit::IconButton::new(Icon::Dots, &tr.t("record-row-menu"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut child, metrics, ("rec-menu-button", index));
    out.controls.push((Control::RowMenu(index), button.rect));
    let response = ui.interact(
        button.rect,
        ui.scope_id().with(("rec-menu-hit", index)),
        Sense::click(),
    );
    // The hit is what opens the menu, over the dots that are painted.
    patmos_kit::name_button(&response, tr.t("record-row-menu"));
    let label = tr.t("record-occurrence");
    let picked = patmos_kit::Menu::new(RUN_MENU_W)
        .show(egui::Popup::menu(&response), metrics, &ui.theme(), |body| {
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
        crate::operator::apply_style(&ctx);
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
            title: "Casa aberta",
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
        crate::operator::apply_style(&ctx);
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
        crate::operator::apply_style(&ctx);
        let out = render(&ctx, &ready, Vec::new());
        assert!(out.controls.iter().any(|(c, _)| *c == Control::RowMenu(0)));
    }

    #[test]
    fn the_buttons_keep_their_place_in_every_phase() {
        let current = slide("Graça");
        let rows = lines();
        let rects = |phase| {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let shown = state(phase, Mode::MissingOnly, &current, &rows);
            render(&ctx, &shown, Vec::new()).controls
        };
        let ready = rects(Phase::Ready);
        let at = |all: &[(Control, Rect)], control| {
            all.iter().find(|(c, _)| *c == control).map(|found| found.1)
        };
        for phase in [Phase::Marking, Phase::Skipping, Phase::Finished] {
            let other = rects(phase);
            for control in [
                Control::MissingOnly,
                Control::All,
                Control::Undo,
                Control::Finish,
                Control::Cancel,
                Control::RowMenu(0),
            ] {
                assert_eq!(
                    at(&ready, control),
                    at(&other, control),
                    "{phase:?}: {control:?} moved"
                );
            }
        }
        let start = at(&ready, Control::Start);
        let mark = at(&rects(Phase::Marking), Control::Mark);
        assert_eq!(start, mark, "Começar and Marcar a linha share one place");
    }
}
