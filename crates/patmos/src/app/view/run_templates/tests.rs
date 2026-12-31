use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::page;
use super::super::{SizeChoice, window_metrics};
use super::*;

const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);
const SMALL: Vec2 = Vec2::new(960.0, 510.0);

/// The middle column, roughly: the window without the side columns and the two bars.
fn middle(size: Vec2) -> Rect {
    let metrics = window_metrics(size, SizeChoice::Auto);
    let side = metrics.px(252.0) + metrics.px(300.0);
    Rect::from_min_size(
        Pos2::new(metrics.px(252.0), metrics.px(36.0)),
        Vec2::new(size.x - side, size.y - metrics.px(36.0 + 48.0)),
    )
}

fn state(lines: usize) -> TemplatesIn {
    let named = |what: &str| (0..lines).map(|n| format!("{what} {n}")).collect();
    TemplatesIn {
        templates: vec![
            TemplateEntry {
                id: 1,
                name: "Culto de domingo".into(),
                times: vec!["09:00".into(), "18:00".into()],
                sections: Vec::new(),
            },
            TemplateEntry {
                id: 2,
                name: "Culto de oração".into(),
                times: Vec::new(),
                sections: Vec::new(),
            },
        ],
        shown: Some(ShownTemplate {
            id: 1,
            name: "Culto de domingo".into(),
            sections: named("Seção"),
            times: vec!["09:00".into(), "18:00".into()],
            checks: named("Item"),
            bad_times: vec![false, false],
            focus: None,
        }),
        status: "Salvo".into(),
        problem: false,
        can_undo: false,
    }
}

fn frame(
    ctx: &egui::Context,
    size: Vec2,
    state: &TemplatesIn,
    tr: &Tr,
    events: Vec<egui::Event>,
) -> Out {
    let metrics = window_metrics(size, SizeChoice::Auto);
    let mut out = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| {
            let parts = page::parts(middle(size), metrics, true);
            out = Some(show(ui, parts, metrics, tr, state));
        },
    )
    .drop_without_applying_deltas();
    out.expect("a frame")
}

fn fresh() -> egui::Context {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    ctx
}

fn click(state: &TemplatesIn, at: Control) -> Vec<Intent> {
    let ctx = fresh();
    let tr = Tr::new("pt-BR");
    let _ = frame(&ctx, WINDOW, state, &tr, Vec::new());
    let first = frame(&ctx, WINDOW, state, &tr, Vec::new());
    let pos = first
        .controls
        .iter()
        .find(|(control, _)| *control == at)
        .unwrap_or_else(|| panic!("{at:?} was not drawn"))
        .1
        .center();
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let events = vec![egui::Event::PointerMoved(pos), button(true), button(false)];
    frame(&ctx, WINDOW, state, &tr, events).intents
}

#[test]
fn each_control_asks_for_its_change() {
    let state = state(3);
    for (control, intent) in [
        (Control::Template(1), Intent::Choose(2)),
        (Control::New, Intent::New),
        (Control::AddTime, Intent::AddTime),
        (Control::Add(List::Sections), Intent::Add(List::Sections)),
        (Control::Add(List::Checks), Intent::Add(List::Checks)),
        (
            Control::Remove(Line::Time(1)),
            Intent::Remove(Line::Time(1)),
        ),
        (
            Control::Remove(Line::Item(List::Sections, 2)),
            Intent::Remove(Line::Item(List::Sections, 2)),
        ),
        (Control::Done, Intent::Done),
    ] {
        assert_eq!(click(&state, control), [intent], "{control:?}");
    }
}

#[test]
fn eight_sections_and_eight_checklist_lines_fit_in_both_sizes_and_languages() {
    let state = state(8);
    for size in [WINDOW, SMALL] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let ctx = fresh();
            let _ = frame(&ctx, size, &state, &tr, Vec::new());
            let out = frame(&ctx, size, &state, &tr, Vec::new());
            let area = middle(size).expand(0.5);
            for (control, rect) in out.controls {
                assert!(
                    area.contains_rect(rect),
                    "{language} {size:?}: {control:?} at {rect:?} leaves {area:?}"
                );
            }
        }
    }
}
