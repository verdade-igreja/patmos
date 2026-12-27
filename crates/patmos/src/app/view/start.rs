//! The first steps of a new install, in the centre while nothing is open: the church's screen, the
//! songs, the first run order. Each step has one button and a tick when it is done. Nothing is
//! locked behind another step: a volunteer at home with no projector does the songs first.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    self, Button, Cut, Icon, Metrics, Size, TextRole, ThemeExt, Variant, Width, place, radius,
    size, space,
};

use crate::i18n::Tr;

const HEAD_H: f32 = 46.0;
const STEP_H: f32 = 112.0;
const LINE_H: f32 = 20.0;
const WIDE: f32 = 620.0;
const MAIN_W: f32 = 160.0;
const OTHER_W: f32 = 140.0;
const SKIP_W: f32 = 72.0;

pub(crate) struct State<'a> {
    /// The church's screen that was found: "Projetor (1920 × 1080)".
    pub screen: Option<&'a str>,
    /// The test picture is on that screen.
    pub testing: bool,
    pub screen_done: bool,
    pub songs_done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Intent {
    /// "Mostrar teste".
    Test,
    /// "Apareceu": the test picture was seen on the wall.
    Seen,
    /// "Outra tela…": the Telas page.
    Screens,
    /// "Colar uma letra": the Nova música page.
    Paste,
    ImportFolder,
    /// "Montar o roteiro": the songs of the library.
    MakeRun,
    Emet,
    Skip,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    /// Every button drawn, and whether it can be pressed.
    pub buttons: Vec<(Intent, bool, Rect)>,
}

struct Step {
    name: String,
    lines: [String; 2],
    done: bool,
    buttons: Vec<(Intent, String, bool)>,
}

fn steps(tr: &Tr, state: &State<'_>) -> [Step; 3] {
    let found = state.screen.is_some();
    let main = if state.testing {
        (Intent::Seen, tr.t("start-screen-seen"), true)
    } else {
        (Intent::Test, tr.t("start-screen-test"), found)
    };
    [
        Step {
            name: tr.t("start-screen"),
            lines: match state.screen {
                Some(name) => [
                    tr.t_args("start-screen-found", &[("name", name.to_owned())]),
                    tr.t(if state.testing {
                        "start-screen-look"
                    } else {
                        "start-screen-how"
                    }),
                ],
                None => [tr.t("start-screen-none"), tr.t("start-screen-later")],
            },
            done: state.screen_done,
            buttons: vec![main, (Intent::Screens, tr.t("start-screen-other"), true)],
        },
        Step {
            name: tr.t("start-songs"),
            lines: [tr.t("start-songs-1"), tr.t("start-songs-2")],
            done: state.songs_done,
            buttons: vec![
                (Intent::Paste, tr.t("start-songs-paste"), true),
                (Intent::ImportFolder, tr.t("start-songs-folder"), true),
            ],
        },
        Step {
            name: tr.t("start-run"),
            lines: [tr.t("start-run-1"), tr.t("start-run-2")],
            done: false,
            buttons: vec![(Intent::MakeRun, tr.t("start-run-make"), state.songs_done)],
        },
    ]
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        buttons: Vec::new(),
    };
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return out;
    }
    ui.painter().rect_filled(rect, 0, ui.theme().surface.bg);
    let gap = m.space(space::MD);
    let total = m.px(HEAD_H) + (m.px(STEP_H) + gap) * 3.0 + m.px(size::CONTROL);
    let width = m
        .px(WIDE)
        .min(rect.width() - m.space(space::LG) * 2.0)
        .max(1.0);
    let mut child = place(ui, rect, "start");
    // A low window with Fundos open has less room than the three steps need.
    patmos_kit::scroll_y(&mut child, "start-scroll", |ui| {
        let (area, _) = ui.allocate_exact_size(
            Vec2::new(rect.width(), total.max(rect.height())),
            egui::Sense::hover(),
        );
        let body = Rect::from_center_size(
            Pos2::new(rect.center().x, area.center().y),
            Vec2::new(width, total),
        );
        draw(ui, body, m, enabled, tr, state, &mut out);
    });
    out
}

fn draw(
    ui: &mut egui::Ui,
    body: Rect,
    m: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let theme = ui.theme();
    let mut cut = Cut::new(body);
    let head = cut.top(m.px(HEAD_H));
    patmos_kit::paint_text(
        ui,
        head,
        &tr.t("start-title"),
        m.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let skip = Rect::from_min_size(
        Pos2::new(
            head.right() - m.px(SKIP_W),
            head.center().y - m.px(size::CONTROL_SM) * 0.5,
        ),
        Vec2::new(m.px(SKIP_W), m.px(size::CONTROL_SM)),
    );
    let label = tr.t("start-skip");
    button(
        ui,
        skip,
        SKIP_W,
        m,
        (Intent::Skip, &label, enabled),
        Variant::Ghost,
        out,
    );

    let steps = steps(tr, state);
    // With no projector the first step has to wait: the blue one is the first that can be done.
    let now = steps
        .iter()
        .position(|step| !step.done && step.buttons.iter().take(1).any(|(_, _, can)| *can));
    for (index, step) in steps.iter().enumerate() {
        let card = cut.top(m.px(STEP_H));
        cut.top(m.space(space::MD));
        draw_step(ui, card, m, enabled, index, step, now == Some(index), out);
    }

    let foot = cut.top(m.px(size::CONTROL));
    let label = tr.t("start-emet");
    let width = foot.width() / m.scale;
    let foot = Rect::from_center_size(
        foot.center(),
        Vec2::new(foot.width(), m.px(size::CONTROL_SM)),
    );
    button(
        ui,
        foot,
        width,
        m,
        (Intent::Emet, &label, enabled),
        Variant::Ghost,
        out,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_step(
    ui: &mut egui::Ui,
    card: Rect,
    m: Metrics,
    enabled: bool,
    index: usize,
    step: &Step,
    now: bool,
    out: &mut Out,
) {
    let theme = ui.theme();
    let border = if now {
        theme.accent.base
    } else {
        theme.border.subtle
    };
    let round = m.radius(radius::LG);
    ui.painter().rect_filled(card, round, theme.surface.card);
    ui.painter()
        .rect_stroke(card, round, Stroke::new(1.0, border), StrokeKind::Inside);
    let inner = card.shrink(m.space(space::LG));
    let circle = Rect::from_min_size(inner.min, Vec2::splat(m.px(size::CONTROL)));
    let fill = if step.done {
        theme.status.good
    } else if now {
        theme.accent.base
    } else {
        theme.surface.control
    };
    ui.painter()
        .circle_filled(circle.center(), circle.width() * 0.5, fill);
    if step.done {
        let side = patmos_kit::icon_size(m);
        patmos_kit::paint_icon(
            ui,
            Rect::from_center_size(circle.center(), Vec2::splat(side)),
            Icon::Check,
            m,
            theme.surface.bg,
        );
    } else {
        patmos_kit::paint_text(
            ui,
            circle,
            &(index + 1).to_string(),
            m.strong(TextRole::Title),
            if now {
                theme.accent.on
            } else {
                theme.text.soft
            },
            Align2::CENTER_CENTER,
        );
    }
    let mut text = Cut::new(Rect::from_min_max(
        Pos2::new(circle.right() + m.space(space::LG), inner.top()),
        inner.max,
    ));
    let title = text.top(m.px(LINE_H));
    patmos_kit::paint_text(
        ui,
        title,
        &step.name,
        m.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    for line in &step.lines {
        let at = text.top(m.px(LINE_H));
        let font = m.font(TextRole::Body);
        let shown = patmos_kit::ellipsize(ui, line, font.clone(), at.width());
        patmos_kit::paint_text(ui, at, &shown, font, theme.text.muted, Align2::LEFT_CENTER);
    }
    let foot = text.bottom(m.px(size::CONTROL_SM));
    let mut left = foot.left();
    for (nth, (intent, label, can)) in step.buttons.iter().enumerate() {
        let (width, variant) = match (nth, now) {
            (0, true) => (MAIN_W, Variant::Default),
            (0, false) => (MAIN_W, Variant::Secondary),
            _ => (OTHER_W, Variant::Ghost),
        };
        let at = Rect::from_min_size(
            Pos2::new(left, foot.top()),
            Vec2::new(m.px(width), foot.height()),
        );
        left = at.right() + m.space(space::MD);
        button(
            ui,
            at,
            width,
            m,
            (*intent, label, enabled && *can),
            variant,
            out,
        );
    }
}

fn button(
    ui: &mut egui::Ui,
    rect: Rect,
    width: f32,
    m: Metrics,
    (intent, label, can): (Intent, &str, bool),
    variant: Variant,
    out: &mut Out,
) {
    let mut child = place(ui, rect, ("start-button", intent));
    let pressed = Button::new(label)
        .size(Size::Sm)
        .variant(variant)
        .width(Width::Fixed(width))
        .enabled(can)
        .show(&mut child, m, ("start-button", intent))
        .intent
        .is_some();
    out.buttons.push((intent, can, rect));
    if pressed {
        out.intents.push(intent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text painted and the buttons, on a centre of this size.
    fn paint(lang: &str, size: Vec2, state: &State<'_>) -> (Vec<String>, Out) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new(lang);
        let mut out = None;
        let mut texts = Vec::new();
        for _ in 0..2 {
            let mut full = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    let rect = Rect::from_min_size(Pos2::ZERO, size);
                    out = Some(show(ui, rect, Metrics::new(1.0), true, &tr, state));
                },
            );
            texts = std::mem::take(&mut full.shapes)
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                    _ => None,
                })
                .collect();
            full.drop_without_applying_deltas();
        }
        (texts, out.expect("drawn"))
    }

    fn state(screen: Option<&str>, testing: bool, screen_done: bool, songs: bool) -> State<'_> {
        State {
            screen,
            testing,
            screen_done,
            songs_done: songs,
        }
    }

    #[test]
    fn no_line_is_cut_in_the_centre_of_a_1280_window() {
        for lang in ["pt-BR", "en"] {
            for case in [
                state(Some("Projetor (1920 × 1080)"), false, false, false),
                state(Some("Projetor (1920 × 1080)"), true, false, false),
                state(None, false, false, false),
                state(None, false, true, true),
            ] {
                let (texts, _) = paint(lang, Vec2::new(620.0, 600.0), &case);
                assert!(texts.len() > 10);
                // A label that ends in "…" is written so; a cut line is not one of the texts.
                let written =
                    ["start-screen-other", "start-songs-folder"].map(|key| Tr::new(lang).t(key));
                let cut = texts
                    .iter()
                    .find(|text| text.contains('…') && !written.contains(text));
                assert_eq!(cut, None, "{lang}");
            }
        }
    }

    #[test]
    fn nothing_moves_from_one_step_to_the_next() {
        let size = Vec2::new(620.0, 600.0);
        let rects = |state: &State<'_>| -> Vec<Rect> {
            let (_, out) = paint("pt-BR", size, state);
            out.buttons.iter().map(|(_, _, rect)| *rect).collect()
        };
        let first = rects(&state(Some("Projetor"), false, false, false));
        assert_eq!(first, rects(&state(Some("Projetor"), true, false, false)));
        assert_eq!(first, rects(&state(None, false, true, true)));
    }

    #[test]
    fn songs_can_be_added_with_no_projector() {
        let (_, out) = paint(
            "pt-BR",
            Vec2::new(620.0, 600.0),
            &state(None, false, false, false),
        );
        let can = |wanted: Intent| {
            out.buttons
                .iter()
                .find(|(intent, ..)| *intent == wanted)
                .is_some_and(|(_, can, _)| *can)
        };
        assert!(!can(Intent::Test), "there is no screen to test");
        assert!(can(Intent::Screens) && can(Intent::Paste) && can(Intent::ImportFolder));
        assert!(!can(Intent::MakeRun), "there is no song yet");
        assert!(can(Intent::Emet) && can(Intent::Skip));
    }
}
