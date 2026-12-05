//! Headless widget tests. No GPU: egui lays the widgets out in memory.

use std::path::Path;

use eframe::egui::{self, Pos2};

use super::button::MenuIntent;
use super::{
    ADD_FILL, ADD_FILL_HOVER, ADD_TEXT, BUTTON_W, CHIP_H, CHOICE_BORDER, CHOICE_FILL, CHOICE_GAP,
    CHOICE_TEXT, CLOSE_FILL, CLOSE_FILL_HOVER, CLOSE_TEXT, COMMAND_H, CONTROL, CONTROL_BORDER,
    DIALOG_H, DIALOG_W, DIM, FIELD_H, MENU_SIDE, NOTICE_H, SAVE_BORDER, SAVE_FILL, SAVE_FILL_HOVER,
    SAVE_TEXT, SLIDER_H, SWITCH_H, TEXT,
};
use super::{
    ButtonRole, Chip, ChoiceGrid, ChoiceIntent, CommandButton, CommandIntent, MenuButton, Metrics,
    Notice, NoticeIntent, NoticeTone, RoleButton, RoleIntent, SegmentIntent, Segmented, Slider,
    SliderIntent, Switch, SwitchIntent, TextField, TextIntent, ToggleIntent, ViewToggle,
    apply_style, chip, choice_grid, command_button, menu_button, notice, role_button, segmented,
    slider, switch, text_field, view_toggle,
};
use crate::kit::Response;

const LONG: &str = "Uma frase longa demais para caber neste controle sem reticências";

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    label: &'static str,
    on: bool,
    enabled: bool,
}

const IDLE: Case = Case {
    name: "idle",
    label: "Ok",
    on: false,
    enabled: true,
};
const LIT: Case = Case {
    name: "on",
    label: "Ok",
    on: true,
    enabled: true,
};
const DISABLED: Case = Case {
    name: "disabled",
    label: "Ok",
    on: false,
    enabled: false,
};
const LONG_CASE: Case = Case {
    name: "long",
    label: LONG,
    on: false,
    enabled: true,
};
const CASES: [Case; 4] = [IDLE, LIT, DISABLED, LONG_CASE];

/// The app style with the hover fade off, so a state change paints its final colour at once.
fn styled(ctx: &egui::Context) {
    apply_style(ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.0);
}

fn screen() -> egui::Vec2 {
    egui::vec2(1280.0, 680.0)
}

fn assert_close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() <= 1.0, "{actual} vs {expected}");
}

fn run<T>(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    paint: impl FnOnce(&mut egui::Ui) -> T,
) -> T {
    let mut paint = Some(paint);
    let mut result = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            events,
            ..Default::default()
        },
        |ui| {
            if let Some(paint) = paint.take() {
                result = Some(paint(ui));
            }
        },
    )
    .drop_without_applying_deltas();
    result.expect("the test ui ran")
}

fn show<T>(paint: impl FnOnce(&mut egui::Ui) -> T) -> T {
    let ctx = egui::Context::default();
    styled(&ctx);
    run(&ctx, Vec::new(), paint)
}

fn run_mut<T>(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    paint: &mut impl FnMut(&mut egui::Ui) -> T,
) -> T {
    let mut result = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            events,
            ..Default::default()
        },
        |ui| {
            result = Some(paint(ui));
        },
    )
    .drop_without_applying_deltas();
    result.expect("the test ui ran")
}

fn pointer_click(pos: Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn show_shapes<T>(paint: impl FnOnce(&mut egui::Ui) -> T) -> (T, Vec<egui::epaint::ClippedShape>) {
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut paint = Some(paint);
    let mut result = None;
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            ..Default::default()
        },
        |ui| {
            if let Some(paint) = paint.take() {
                result = Some(paint(ui));
            }
        },
    );
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    (result.expect("the test ui ran"), shapes)
}

fn hover_shapes<T>(
    mut paint: impl FnMut(&mut egui::Ui) -> T,
    aim: impl Fn(&T) -> Pos2,
) -> (T, Vec<egui::epaint::ClippedShape>) {
    let ctx = egui::Context::default();
    styled(&ctx);
    let first = run_mut(&ctx, Vec::new(), &mut paint);
    let pos = aim(&first);
    let mut result = None;
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            events: vec![egui::Event::PointerMoved(pos)],
            ..Default::default()
        },
        |ui| {
            result = Some(paint(ui));
        },
    );
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    (result.expect("the test ui ran"), shapes)
}

fn body_colors(
    shapes: &[egui::epaint::ClippedShape],
    rect: egui::Rect,
) -> (egui::Color32, egui::Color32) {
    for clipped in shapes {
        let egui::Shape::Rect(shape) = &clipped.shape else {
            continue;
        };
        let center = (shape.rect.center() - rect.center()).length() < 1.0;
        let size = (shape.rect.width() - rect.width()).abs() < 1.0
            && (shape.rect.height() - rect.height()).abs() < 1.0;
        if center && size {
            return (shape.fill, shape.stroke.color);
        }
    }
    panic!("no button body at {rect:?}");
}

fn label_paint(
    shapes: &[egui::epaint::ClippedShape],
    rect: egui::Rect,
) -> (egui::Color32, egui::FontId) {
    for clipped in shapes {
        let egui::Shape::Text(text) = &clipped.shape else {
            continue;
        };
        if !rect.contains(text.pos) {
            continue;
        }
        let section = text
            .galley
            .job
            .sections
            .first()
            .expect("the label has a section");
        return (section.format.color, section.format.font_id.clone());
    }
    panic!("no label in {rect:?}");
}

fn grid_bodies(shapes: &[egui::epaint::ClippedShape], height: f32) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    for clipped in shapes {
        let egui::Shape::Rect(shape) = &clipped.shape else {
            continue;
        };
        if (shape.rect.height() - height).abs() < 1.0 {
            rects.push(shape.rect);
        }
    }
    rects.sort_by(|a, b| {
        a.top()
            .total_cmp(&b.top())
            .then(a.left().total_cmp(&b.left()))
    });
    rects
}

fn poke<T>(mut paint: impl FnMut(&mut egui::Ui) -> T, aim: impl Fn(&T) -> Pos2) -> T {
    let ctx = egui::Context::default();
    styled(&ctx);
    let first = run_mut(&ctx, Vec::new(), &mut paint);
    let pos = aim(&first);
    run_mut(&ctx, pointer_click(pos), &mut paint)
}

fn stable<T: PartialEq + std::fmt::Debug>(mut paint: impl FnMut(&mut egui::Ui, &Case) -> T) -> T {
    let mut first = None;
    for case in CASES {
        let got = show(|ui| paint(ui, &case));
        match &first {
            None => first = Some(got),
            Some(expected) => assert_eq!(&got, expected, "state {}", case.name),
        }
    }
    first.expect("a state")
}

fn labels(case: &Case) -> Vec<&str> {
    if case.name == "long" {
        vec![case.label, case.label, case.label]
    } else {
        vec!["Voltar ao fundo", "Repetir", "Manter"]
    }
}

#[test]
fn scale_follows_the_operator_window() {
    let scale = |w, h| Metrics::from_window(egui::vec2(w, h)).scale;
    assert_eq!(scale(1280.0, 680.0), 1.0);
    assert_eq!(scale(1920.0, 1010.0), 1.0);
    assert_eq!(scale(960.0, 510.0), 0.75);
    assert_eq!(scale(100.0, 100.0), 0.75);
    let laptop = (1093.0_f32 / 1280.0).min(545.0 / 680.0);
    assert!((scale(1093.0, 545.0) - laptop).abs() < 1.0e-5);
    assert_eq!(Metrics::new(2.0).scale, 1.0);
    assert_eq!(Metrics::new(0.1).scale, 0.75);
    assert_eq!(Metrics::new(f32::NAN).scale, 1.0);
    assert_eq!(Metrics::new(0.75).px(32.0), 24.0);
}

#[test]
fn keyboard_zoom_is_off() {
    let ctx = egui::Context::default();
    styled(&ctx);
    assert!(!ctx.options(|options| options.zoom_with_keyboard));
}

#[test]
fn kit_does_not_name_the_app() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let app_type = concat!("Patmos", "App");
    let app_mod = concat!("crate::", "app");
    let mut files = Vec::new();
    collect_rust(&root.join("kit"), &mut files);
    let view = root.join("app").join("view");
    if view.is_dir() {
        collect_rust(&view, &mut files);
    }
    assert!(
        files.len() >= 8,
        "expected the kit sources, found {files:?}"
    );
    for path in files {
        let text = std::fs::read_to_string(&path).expect("read source");
        assert!(
            !text.contains(app_type) && !text.contains(app_mod),
            "{} names the app",
            path.display()
        );
    }
}

fn collect_rust(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("read dir");
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rust(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn command_button_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> CommandButton<'_> {
        CommandButton {
            label: case.label,
            key: Some("B"),
            on: case.on,
            enabled: case.enabled,
            warm: case.on,
            toggle: true,
            width: 112.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| command_button(ui, metrics, "command", data(case)));
        assert_close(got.rect.width(), metrics.px(112.0));
        assert_close(got.rect.height(), metrics.px(COMMAND_H));
        let silent = poke(
            |ui| command_button(ui, metrics, "command", data(&DISABLED)),
            |response| response.rect.center(),
        );
        assert!(silent.intent.is_none());
        let fired = poke(
            |ui| command_button(ui, metrics, "command", data(&IDLE)),
            |response| response.rect.center(),
        );
        assert_eq!(fired.intent, Some(CommandIntent::Press));
    }
}

#[test]
fn view_toggle_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> ViewToggle<'_> {
        ViewToggle {
            label: case.label,
            on: case.on,
            enabled: case.enabled,
            width: 100.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| view_toggle(ui, metrics, "toggle", data(case)));
        assert_close(got.rect.width(), metrics.px(100.0));
        assert_close(got.rect.height(), metrics.px(COMMAND_H));
        assert!(
            poke(
                |ui| view_toggle(ui, metrics, "toggle", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| view_toggle(ui, metrics, "toggle", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(ToggleIntent::Press)
        );
    }
}

#[test]
fn segmented_rectangle_is_independent_of_state() {
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let owned = labels(case);
            segmented(
                ui,
                metrics,
                "segments",
                Segmented {
                    labels: &owned,
                    selected: if case.on { 1 } else { 0 },
                    enabled: case.enabled,
                    width: 360.0,
                },
            )
        });
        assert_close(got.rect.width(), metrics.px(360.0));
        assert_close(got.rect.height(), metrics.px(COMMAND_H));
        let aim = |response: &Response<SegmentIntent>| {
            Pos2::new(response.rect.right() - 4.0, response.rect.center().y)
        };
        assert!(
            poke(
                |ui| {
                    let owned = labels(&DISABLED);
                    segmented(
                        ui,
                        metrics,
                        "segments",
                        Segmented {
                            labels: &owned,
                            selected: 0,
                            enabled: false,
                            width: 360.0,
                        },
                    )
                },
                aim,
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| {
                    let owned = labels(&IDLE);
                    segmented(
                        ui,
                        metrics,
                        "segments",
                        Segmented {
                            labels: &owned,
                            selected: 0,
                            enabled: true,
                            width: 360.0,
                        },
                    )
                },
                aim,
            )
            .intent,
            Some(SegmentIntent::Select(2))
        );
    }
}

#[test]
fn text_field_rectangle_is_independent_of_state() {
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let mut text = case.label.to_owned();
            text_field(
                ui,
                metrics,
                "field",
                TextField {
                    text: &mut text,
                    hint: "hint",
                    enabled: case.enabled,
                    on: case.on,
                    width: 220.0,
                    password: false,
                },
            )
        });
        assert_close(got.rect.width(), metrics.px(220.0));
        assert_close(got.rect.height(), metrics.px(FIELD_H));
    }
    let metrics = Metrics::new(1.0);
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut text = "Ok".to_owned();
    let paint = |ui: &mut egui::Ui, text: &mut String, enabled: bool| {
        text_field(
            ui,
            metrics,
            "field",
            TextField {
                text,
                hint: "hint",
                enabled,
                on: false,
                width: 220.0,
                password: false,
            },
        )
    };
    let first = run_mut(&ctx, Vec::new(), &mut |ui| paint(ui, &mut text, false));
    let second = run_mut(&ctx, pointer_click(first.rect.center()), &mut |ui| {
        paint(ui, &mut text, false)
    });
    let third = run_mut(&ctx, vec![egui::Event::Text("Z".into())], &mut |ui| {
        paint(ui, &mut text, false)
    });
    assert!(second.intent.is_none());
    assert!(third.intent.is_none());
    assert_eq!(text, "Ok");

    let ctx = egui::Context::default();
    styled(&ctx);
    let mut typed = "Ok".to_owned();
    let _ = run_mut(&ctx, Vec::new(), &mut |ui| paint(ui, &mut typed, true));
    let shown = run_mut(&ctx, Vec::new(), &mut |ui| paint(ui, &mut typed, true));
    let _ = run_mut(&ctx, pointer_click(shown.rect.center()), &mut |ui| {
        paint(ui, &mut typed, true)
    });
    let changed = run_mut(&ctx, vec![egui::Event::Text("Z".into())], &mut |ui| {
        paint(ui, &mut typed, true)
    });
    assert_eq!(changed.intent, Some(TextIntent::Changed));
    assert!(typed.contains('Z'), "{typed}");
    let enter = |pressed| egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: Some(egui::Key::Enter),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let committed = run_mut(&ctx, vec![enter(true), enter(false)], &mut |ui| {
        paint(ui, &mut typed, true)
    });
    assert_eq!(committed.intent, Some(TextIntent::Committed));
}

#[test]
fn notice_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Notice<'_> {
        Notice {
            text: case.label,
            close_label: "Close",
            enabled: case.enabled,
            tone: if case.on {
                NoticeTone::Warning
            } else {
                NoticeTone::Info
            },
            action: None,
        }
    }
    let mut widths = Vec::new();
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| notice(ui, metrics, "notice", data(case)));
        assert_close(got.rect.height(), metrics.px(NOTICE_H));
        widths.push(got.rect.width());
        assert!(
            poke(
                |ui| notice(ui, metrics, "notice", data(&DISABLED)),
                |response| response.close.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| notice(ui, metrics, "notice", data(&IDLE)),
                |response| response.close.center(),
            )
            .intent,
            Some(NoticeIntent::Close)
        );
    }
    assert_close(widths[0], widths[1]);
}

#[test]
fn slider_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Slider<'_> {
        Slider {
            label: "Level",
            value: if case.on { 0.66 } else { 0.0 },
            enabled: case.enabled,
            width: 180.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| slider(ui, metrics, "slider", data(case)));
        assert_close(got.rect.width(), metrics.px(180.0));
        assert_close(got.rect.height(), metrics.px(SLIDER_H));
        assert!(
            poke(
                |ui| slider(ui, metrics, "slider", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert!(matches!(
            poke(
                |ui| slider(ui, metrics, "slider", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(SliderIntent::Set(_))
        ));
    }
}

#[test]
fn switch_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Switch<'_> {
        Switch {
            label: case.label,
            on: case.on,
            enabled: case.enabled,
            width: 180.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| switch(ui, metrics, "switch", data(case)));
        assert_close(got.rect.width(), metrics.px(180.0));
        assert_close(got.rect.height(), metrics.px(SWITCH_H));
        assert!(
            poke(
                |ui| switch(ui, metrics, "switch", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| switch(ui, metrics, "switch", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(SwitchIntent::Toggle)
        );
    }
}

#[test]
fn chip_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Chip<'_> {
        Chip {
            label: case.label,
            on: case.on,
            enabled: case.enabled,
            width: 96.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| chip(ui, metrics, "chip", data(case)));
        assert_close(got.rect.width(), metrics.px(96.0));
        assert_close(got.rect.height(), metrics.px(CHIP_H));
        assert!(
            poke(
                |ui| chip(ui, metrics, "chip", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| chip(ui, metrics, "chip", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(super::ChipIntent::Press)
        );
    }
}

#[test]
fn menu_button_rectangle_is_independent_of_state() {
    // The mark is three dots, so there is no label for the long-text state to grow.
    fn data(case: &Case) -> MenuButton<'_> {
        MenuButton {
            label: "Menu",
            enabled: case.enabled,
            on: case.on,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| menu_button(ui, metrics, "menu", data(case)));
        assert_close(got.rect.width(), metrics.px(MENU_SIDE));
        assert_close(got.rect.height(), metrics.px(MENU_SIDE));
        assert!(
            poke(
                |ui| menu_button(ui, metrics, "menu", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| menu_button(ui, metrics, "menu", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(MenuIntent::Press)
        );
    }
}

#[test]
fn role_buttons_paint_their_tokens_and_line_up() {
    let roles = [
        (
            ButtonRole::Close,
            CLOSE_FILL,
            CLOSE_FILL,
            CLOSE_TEXT,
            CLOSE_FILL_HOVER,
            false,
        ),
        (
            ButtonRole::Choice { on: false },
            CONTROL,
            CONTROL_BORDER,
            TEXT,
            super::HOVER,
            false,
        ),
        (
            ButtonRole::Choice { on: true },
            CHOICE_FILL,
            CHOICE_BORDER,
            CHOICE_TEXT,
            CHOICE_FILL,
            false,
        ),
        (
            ButtonRole::Save,
            SAVE_FILL,
            SAVE_BORDER,
            SAVE_TEXT,
            SAVE_FILL_HOVER,
            false,
        ),
        (
            ButtonRole::Add,
            ADD_FILL,
            ADD_FILL,
            ADD_TEXT,
            ADD_FILL_HOVER,
            true,
        ),
    ];
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let mut height = None;
        for (role, fill, border, text, hover_fill, semibold) in roles {
            let button = RoleButton {
                label: "Salvar",
                role,
                enabled: true,
                width: 96.0,
            };
            let (idle, shapes) = show_shapes(|ui| role_button(ui, metrics, "role", button));
            assert_close(idle.rect.width(), metrics.px(96.0));
            assert_close(idle.rect.height(), metrics.px(COMMAND_H));
            match height {
                None => height = Some(idle.rect.height()),
                Some(expected) => assert_close(idle.rect.height(), expected),
            }
            let (got_fill, got_border) = body_colors(&shapes, idle.rect);
            assert_eq!(got_fill, fill, "{role:?}");
            assert_eq!(got_border, border, "{role:?}");
            let (got_text, font) = label_paint(&shapes, idle.rect);
            assert_eq!(got_text, text, "{role:?}");
            let family = if semibold {
                egui::FontFamily::Name("inter-semibold".into())
            } else {
                egui::FontFamily::Name("inter".into())
            };
            assert_eq!(font.family, family, "{role:?}");

            let (hovered, hover_shapes) = hover_shapes(
                |ui| role_button(ui, metrics, "role", button),
                |r| r.rect.center(),
            );
            assert_close(hovered.rect.height(), idle.rect.height());
            let (hover_body, _) = body_colors(&hover_shapes, hovered.rect);
            assert_eq!(hover_body, hover_fill, "{role:?} hover");

            let disabled = RoleButton {
                enabled: false,
                label: LONG,
                ..button
            };
            let (silent, disabled_shapes) =
                show_shapes(|ui| role_button(ui, metrics, "role", disabled));
            assert_close(silent.rect.width(), idle.rect.width());
            assert_close(silent.rect.height(), idle.rect.height());
            let (disabled_fill, disabled_border) = body_colors(&disabled_shapes, silent.rect);
            assert_eq!(disabled_fill, CONTROL);
            assert_eq!(disabled_border, CONTROL_BORDER);
            let (disabled_text, _) = label_paint(&disabled_shapes, silent.rect);
            assert_eq!(disabled_text, DIM);
            assert!(
                poke(
                    |ui| role_button(ui, metrics, "role", disabled),
                    |response| response.rect.center(),
                )
                .intent
                .is_none()
            );
            assert_eq!(
                poke(
                    |ui| role_button(ui, metrics, "role", button),
                    |response| response.rect.center(),
                )
                .intent,
                Some(RoleIntent::Press)
            );
        }
        let command = show(|ui| {
            command_button(
                ui,
                metrics,
                "command",
                CommandButton {
                    label: "Ok",
                    key: None,
                    on: false,
                    enabled: true,
                    warm: false,
                    toggle: false,
                    width: 96.0,
                },
            )
        });
        assert_close(command.rect.height(), height.expect("a role height"));
    }
}

#[test]
fn choice_grid_lays_out_equal_buttons_and_reports_the_click() {
    let labels = ["A", "B", "C", "D", "E"];
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let grid = |selected, columns, enabled| ChoiceGrid {
            labels: &labels,
            selected,
            columns,
            enabled,
            width: 220.0,
        };
        let (laid, shapes) =
            show_shapes(|ui| choice_grid(ui, metrics, "grid", grid(Some(2), 2, true)));
        let bodies = grid_bodies(&shapes, metrics.px(COMMAND_H));
        assert_eq!(bodies.len(), 5);
        let width = bodies[0].width();
        let height = bodies[0].height();
        for body in &bodies {
            assert_close(body.width(), width);
            assert_close(body.height(), height);
        }
        let columns_x = [bodies[0].left(), bodies[1].left()];
        assert!(columns_x[1] - columns_x[0] > width);
        assert_close(bodies[2].left(), columns_x[0]);
        assert_close(bodies[3].left(), columns_x[1]);
        assert_close(bodies[4].left(), columns_x[0]);
        assert_close(bodies[1].left() - bodies[0].right(), metrics.px(CHOICE_GAP));
        assert_close(bodies[2].top() - bodies[0].bottom(), metrics.px(CHOICE_GAP));
        assert!(bodies[4].right() < laid.rect.right() - width * 0.5);
        let (chosen_fill, chosen_border) = body_colors(&shapes, bodies[2]);
        assert_eq!(chosen_fill, CHOICE_FILL);
        assert_eq!(chosen_border, CHOICE_BORDER);
        let (off_fill, _) = body_colors(&shapes, bodies[0]);
        assert_eq!(off_fill, CONTROL);
        assert_eq!(
            poke(
                |ui| choice_grid(ui, metrics, "grid", grid(Some(2), 2, true)),
                |_| bodies[3].center(),
            )
            .intent,
            Some(ChoiceIntent::Choose(3))
        );
        assert_eq!(
            poke(
                |ui| choice_grid(ui, metrics, "grid", grid(Some(3), 2, true)),
                |_| bodies[3].center(),
            )
            .intent,
            Some(ChoiceIntent::Choose(3)),
            "clicking the chosen button still reports its index"
        );
        assert!(
            poke(
                |ui| choice_grid(ui, metrics, "grid", grid(None, 2, false)),
                |_| bodies[3].center(),
            )
            .intent
            .is_none()
        );

        let (none, none_shapes) =
            show_shapes(|ui| choice_grid(ui, metrics, "grid", grid(None, 2, true)));
        for body in grid_bodies(&none_shapes, metrics.px(COMMAND_H)) {
            assert_eq!(body_colors(&none_shapes, body).0, CONTROL);
        }
        assert_close(none.rect.width(), laid.rect.width());
        assert_close(none.rect.height(), laid.rect.height());

        let wide = ChoiceGrid {
            labels: &["Um", "Dois"],
            selected: None,
            columns: 4,
            enabled: true,
            width: 200.0,
        };
        let (_, wide_shapes) = show_shapes(|ui| choice_grid(ui, metrics, "wide", wide));
        let wide_bodies = grid_bodies(&wide_shapes, metrics.px(COMMAND_H));
        assert_eq!(wide_bodies.len(), 2);
        let expected = (metrics.px(200.0) - metrics.px(CHOICE_GAP) * 3.0) / 4.0;
        assert_close(wide_bodies[0].width(), expected);
        assert_close(wide_bodies[1].width(), expected);
        assert_close(wide_bodies[0].top(), wide_bodies[1].top());

        let stacked = ChoiceGrid {
            labels: &["Um", "Dois"],
            selected: None,
            columns: 0,
            enabled: true,
            width: 80.0,
        };
        let (_, stacked_shapes) = show_shapes(|ui| choice_grid(ui, metrics, "stack", stacked));
        let stacked_bodies = grid_bodies(&stacked_shapes, metrics.px(COMMAND_H));
        assert_eq!(stacked_bodies.len(), 2);
        assert_close(stacked_bodies[0].left(), stacked_bodies[1].left());
        assert!(stacked_bodies[1].top() > stacked_bodies[0].bottom());
    }
}

/// Tab to the control, then check that it reports its label and draws the 2 px focus ring.
fn assert_focus_ring_and_label(
    name: &str,
    label: &str,
    mut paint: impl FnMut(&mut egui::Ui) -> egui::Rect,
) {
    let ctx = egui::Context::default();
    styled(&ctx);
    let tab = || {
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let mut reported = Vec::new();
    let mut rect = egui::Rect::NOTHING;
    let mut ring = false;
    for frame in 0..4 {
        let events = if frame == 1 { tab() } else { Vec::new() };
        let mut found = egui::Rect::NOTHING;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
                events,
                ..Default::default()
            },
            |ui| found = paint(ui),
        );
        rect = found;
        for event in &output.platform_output.events {
            if let egui::output::OutputEvent::FocusGained(info) = event {
                reported.push(info.label.clone());
            }
        }
        ring = output.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => {
                (shape.stroke.width - super::size::FOCUS_RING).abs() < 0.01
                    && shape.stroke.color == super::border::FOCUS
                    && shape.rect.contains_rect(rect.shrink(1.0))
                    || (shape.stroke.width - super::size::FOCUS_RING).abs() < 0.01
                        && shape.stroke.color == super::border::FOCUS
                        && rect.contains_rect(shape.rect.shrink(0.5))
            }
            _ => false,
        });
        output.drop_without_applying_deltas();
    }
    assert!(!rect.is_negative(), "{name} has a rectangle");
    assert_eq!(reported, vec![Some(label.to_owned())], "{name} label");
    assert!(ring, "{name} draws a focus ring");
}

#[test]
fn every_control_draws_a_focus_ring_and_reports_its_label() {
    let m = Metrics::new(1.0);
    assert_focus_ring_and_label("command", "Go", |ui| {
        command_button(
            ui,
            m,
            "c",
            CommandButton {
                label: "Go",
                key: None,
                on: false,
                enabled: true,
                warm: false,
                toggle: false,
                width: 112.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("view toggle", "View", |ui| {
        view_toggle(
            ui,
            m,
            "v",
            ViewToggle {
                label: "View",
                on: false,
                enabled: true,
                width: 112.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("chip", "Tag", |ui| {
        chip(
            ui,
            m,
            "chip",
            Chip {
                label: "Tag",
                on: false,
                enabled: true,
                width: 80.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("menu button", "Menu", |ui| {
        menu_button(
            ui,
            m,
            "mb",
            MenuButton {
                label: "Menu",
                enabled: true,
                on: false,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("menu root", "Root", |ui| {
        super::menu_root(
            ui,
            m,
            "mr",
            super::MenuRoot {
                label: "Root",
                open: false,
                on: false,
                width: 80.0,
                height: 32.0,
                radius: 6,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("menu item", "Item", |ui| {
        super::menu_item(
            ui,
            m,
            "mi",
            super::MenuItem {
                label: "Item",
                key: None,
                check: None,
                enabled: true,
                width: 160.0,
                separator: false,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("shortcut", "F1 Help", |ui| {
        super::shortcut_button(
            ui,
            m,
            "sc",
            super::ShortcutButton {
                key: "F1",
                label: "Help",
                on: false,
                enabled: true,
                warm: false,
                width: 80.0,
                strong: false,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("role button", "Save", |ui| {
        role_button(
            ui,
            m,
            "rb",
            RoleButton {
                label: "Save",
                role: ButtonRole::Save,
                enabled: true,
                width: 96.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("choice grid", "One", |ui| {
        choice_grid(
            ui,
            m,
            "cg",
            ChoiceGrid {
                labels: &["One", "Two"],
                selected: None,
                columns: 2,
                enabled: true,
                width: 200.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("segmented", "A", |ui| {
        segmented(
            ui,
            m,
            "sg",
            Segmented {
                labels: &["A", "B"],
                selected: 1,
                enabled: true,
                width: 200.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("switch", "Mute", |ui| {
        switch(
            ui,
            m,
            "sw",
            Switch {
                label: "Mute",
                on: false,
                enabled: true,
                width: 160.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("slider", "Level", |ui| {
        slider(
            ui,
            m,
            "sl",
            Slider {
                label: "Level",
                value: 0.5,
                enabled: true,
                width: 180.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("notice close", "Close", |ui| {
        notice(
            ui,
            m,
            "n",
            Notice {
                text: "Hello",
                close_label: "Close",
                enabled: true,
                tone: NoticeTone::Info,
                action: None,
            },
        )
        .close
    });
}

#[test]
fn space_presses_a_focused_control() {
    let ctx = egui::Context::default();
    styled(&ctx);
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let mut paint = |ui: &mut egui::Ui| {
        command_button(
            ui,
            Metrics::new(1.0),
            "c",
            CommandButton {
                label: "Go",
                key: None,
                on: false,
                enabled: true,
                warm: false,
                toggle: false,
                width: 112.0,
            },
        )
    };
    run_mut(&ctx, Vec::new(), &mut paint);
    run_mut(&ctx, vec![key(egui::Key::Tab, true)], &mut paint);
    run_mut(&ctx, Vec::new(), &mut paint);
    let mut fired = false;
    for events in [
        vec![key(egui::Key::Space, true)],
        vec![key(egui::Key::Space, false)],
    ] {
        fired |= run_mut(&ctx, events, &mut paint).intent == Some(CommandIntent::Press);
    }
    assert!(fired, "Space presses the focused button");
}

#[test]
fn button_rectangle_is_independent_of_tone_and_state() {
    use super::{Button, Icon, Size, Tone, Width};
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        for size in [Size::Sm, Size::Md] {
            for tone in Tone::ALL {
                let got = stable(|ui, case| {
                    Button::new(case.label)
                        .tone(tone)
                        .size(size)
                        .width(Width::Fixed(112.0))
                        .icon(Icon::Check)
                        .key("B")
                        .on(case.on)
                        .enabled(case.enabled)
                        .show(ui, metrics, "button")
                        .rect
                });
                assert_close(got.width(), metrics.px(112.0));
                assert_close(got.height(), metrics.px(size.height()));
            }
        }
        // Tone alone never moves a fitted button either.
        let fit = |tone| {
            show(|ui| {
                Button::new("Ok")
                    .tone(tone)
                    .show(ui, metrics, "button")
                    .rect
            })
        };
        assert_eq!(fit(Tone::Neutral), fit(Tone::Danger));
    }
}

#[test]
fn button_clicks_only_when_enabled() {
    use super::buttons::ButtonIntent;
    use super::{Button, Icon, IconButton, Tone, close_button};
    let metrics = Metrics::new(1.0);
    let at = |response: &Response<ButtonIntent>| response.rect.center();
    let fired = poke(|ui| Button::new("Ok").show(ui, metrics, "b"), at);
    assert_eq!(fired.intent, Some(ButtonIntent::Press));
    let silent = poke(
        |ui| Button::new("Ok").enabled(false).show(ui, metrics, "b"),
        at,
    );
    assert!(silent.intent.is_none());
    let icon = poke(
        |ui| {
            IconButton::new(Icon::Trash, "Apagar")
                .tone(Tone::Danger)
                .show(ui, metrics, "i")
        },
        at,
    );
    assert_eq!(icon.intent, Some(ButtonIntent::Press));
    assert_close(icon.rect.width(), icon.rect.height());
    let close = poke(|ui| close_button(ui, metrics, "c", "Fechar"), at);
    assert_eq!(close.intent, Some(ButtonIntent::Press));
    assert_close(close.rect.width(), super::CLOSE_W);
}

#[test]
fn only_close_and_danger_are_red() {
    use super::Tone;
    let red = |tone| super::buttons_face(tone).fill;
    for tone in Tone::ALL {
        let is_red = red(tone) == CLOSE_FILL;
        assert_eq!(
            is_red,
            matches!(tone, Tone::Close | Tone::Danger),
            "{tone:?}"
        );
    }
}

/// The `CLOSE_` colours belong to the Close tone and the legacy role button alone.
#[test]
fn close_tokens_stay_in_the_close_tone() {
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/kit");
    let mut files = Vec::new();
    collect_rust(&kit, &mut files);
    for path in files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(name, "tokens.rs" | "buttons.rs" | "tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a kit source");
        assert!(
            !text.contains("CLOSE_FILL"),
            "{} uses CLOSE_FILL",
            path.display()
        );
    }
}

mod modal_tests {
    use eframe::egui::{self, Pos2, Rect};

    use super::super::modal::ConfirmResponse;
    use super::super::modal::{Confirm, Prompt, confirm, confirm_dialog, prompt};
    use super::super::{ConfirmDialog, ConfirmIntent};
    use super::{
        BUTTON_W, DIALOG_H, DIALOG_W, LONG, Metrics, assert_close, pointer_click, run_mut, styled,
    };

    fn key(key: egui::Key) -> Vec<egui::Event> {
        [true, false]
            .map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec()
    }

    /// Opens the dialog, lets it settle for three frames, then plays `events` and returns the
    /// settled response and everything the event frames answered.
    fn play(
        mut paint: impl FnMut(&mut egui::Ui) -> ConfirmResponse,
        events: impl Fn(&ConfirmResponse) -> Vec<Vec<egui::Event>>,
    ) -> (ConfirmResponse, Vec<ConfirmResponse>) {
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut settled = run_mut(&ctx, Vec::new(), &mut paint);
        for _ in 0..3 {
            settled = run_mut(&ctx, Vec::new(), &mut paint);
        }
        let answers = events(&settled)
            .into_iter()
            .map(|frame| run_mut(&ctx, frame, &mut paint))
            .collect();
        (settled, answers)
    }

    fn ask(ui: &mut egui::Ui, title: &str, body: &str, danger: bool) -> ConfirmResponse {
        confirm(
            &ui.ctx().clone(),
            Metrics::new(1.0),
            "q",
            Confirm {
                title,
                body,
                confirm_label: "Yes",
                cancel_label: "No",
                danger,
            },
        )
    }

    fn intents(answers: &[ConfirmResponse]) -> Vec<ConfirmIntent> {
        answers.iter().filter_map(|answer| answer.intent).collect()
    }

    #[test]
    fn dialog_rectangles_are_stable_across_title_and_body_length() {
        for scale in [1.0, 0.75] {
            let metrics = Metrics::new(scale);
            let mut seen: Vec<ConfirmResponse> = Vec::new();
            for (title, body) in [("Ok", "Ok"), (LONG, LONG), ("Ok", &LONG.repeat(8))] {
                let (settled, _) = play(
                    |ui| {
                        confirm(
                            &ui.ctx().clone(),
                            metrics,
                            "q",
                            Confirm {
                                title,
                                body,
                                confirm_label: "Yes",
                                cancel_label: "No",
                                danger: true,
                            },
                        )
                    },
                    |_| Vec::new(),
                );
                seen.push(settled);
            }
            let first = seen[0];
            assert!(seen.iter().all(|shown| *shown == first), "{seen:?}");
            assert_close(first.rect.width(), metrics.px(DIALOG_W));
            assert_close(first.rect.height(), metrics.px(DIALOG_H));
            assert_close(first.confirm.width(), metrics.px(BUTTON_W));
            assert_close(first.cancel.width(), metrics.px(BUTTON_W));
            assert_close(first.cancel.top(), first.confirm.top());
            assert!(first.cancel.right() < first.confirm.left());
            assert!(
                Rect::from_min_max(first.rect.min, first.rect.max).contains_rect(first.confirm)
            );
        }
    }

    #[test]
    fn esc_cancels() {
        for danger in [false, true] {
            let (_, answers) = play(
                |ui| ask(ui, "T", "B", danger),
                |_| vec![key(egui::Key::Escape)],
            );
            assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        }
    }

    #[test]
    fn enter_confirms_and_a_danger_dialog_starts_on_the_safe_button() {
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", false),
            |_| vec![key(egui::Key::Enter)],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", true),
            |_| vec![key(egui::Key::Enter)],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
    }

    #[test]
    fn buttons_answer_a_click_and_a_disabled_dialog_does_not() {
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", true),
            |settled| vec![pointer_click(settled.confirm.center())],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let dialog = |ui: &mut egui::Ui, enabled| {
            confirm_dialog(
                ui,
                Metrics::new(1.0),
                "q",
                ConfirmDialog {
                    title: "T",
                    body: "B",
                    confirm_label: "Yes",
                    cancel_label: "No",
                    enabled,
                    confirm_on: false,
                },
            )
        };
        let (_, answers) = play(
            |ui| dialog(ui, true),
            |settled| vec![pointer_click(settled.cancel.center())],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        let (_, answers) = play(
            |ui| dialog(ui, false),
            |settled| {
                vec![
                    pointer_click(settled.confirm.center()),
                    key(egui::Key::Escape),
                ]
            },
        );
        assert!(intents(&answers).is_empty());
    }

    #[test]
    fn prompt_confirm_waits_for_a_valid_text() {
        let run_prompt =
            |error: Option<&'static str>, events: fn(&ConfirmResponse) -> Vec<Vec<egui::Event>>| {
                let mut text = String::from("name");
                play(
                    |ui| {
                        prompt(
                            &ui.ctx().clone(),
                            Metrics::new(1.0),
                            "p",
                            &mut text,
                            Prompt {
                                title: "T",
                                label: "Name",
                                hint: "",
                                confirm_label: "Ok",
                                cancel_label: "No",
                                error,
                            },
                        )
                    },
                    events,
                )
            };
        let click = |settled: &ConfirmResponse| vec![pointer_click(settled.confirm.center())];
        let (_, answers) = run_prompt(None, click);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = run_prompt(Some("Taken"), click);
        assert!(intents(&answers).is_empty());
        let (_, answers) = run_prompt(Some("Taken"), |_| vec![key(egui::Key::Enter)]);
        assert!(intents(&answers).is_empty());
        let (_, answers) = run_prompt(Some("Taken"), |_| vec![key(egui::Key::Escape)]);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        let _ = Pos2::ZERO;
    }
}

#[test]
fn select_rectangle_is_independent_of_option_and_state() {
    use super::{Select, Width, select};
    let options: Vec<String> = ["Curto", LONG, "Outro"].map(String::from).into();
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let shown = if case.on { LONG } else { "Curto" };
            select(
                ui,
                metrics,
                "select",
                Select::new(shown, &options)
                    .selected(case.on.then_some(1))
                    .enabled(case.enabled)
                    .width(Width::Fixed(200.0)),
            )
            .rect
        });
        assert_close(got.width(), metrics.px(200.0));
        assert_close(got.height(), metrics.px(super::size::CONTROL));
    }
}

#[test]
fn menu_item_rectangle_is_independent_of_key_check_and_state() {
    use super::{MenuItem, menu_item};
    let metrics = Metrics::new(1.0);
    let got = stable(|ui, case| {
        menu_item(
            ui,
            metrics,
            "item",
            MenuItem {
                label: case.label,
                key: case.on.then_some("Ctrl+Shift+N"),
                check: case.on.then_some(true),
                enabled: case.enabled,
                width: 160.0,
                separator: false,
            },
        )
        .rect
    });
    assert_close(got.width(), 160.0);
    assert_close(got.height(), super::MENU_ITEM_H);
}

#[test]
fn field_rectangle_is_the_same_with_no_help_help_or_error() {
    use super::field::{Field, TextInput, edit_in};
    for scale in [1.0, 0.75] {
        for inline in [false, true] {
            let metrics = Metrics::new(scale);
            let rects: Vec<_> = [
                (None, None),
                (Some("Ajuda"), None),
                (Some("Ajuda"), Some("Erro")),
                (None, Some("Erro")),
            ]
            .into_iter()
            .map(|(help, error)| {
                show(|ui| {
                    let mut text = String::from("x");
                    let shown = Field {
                        label: "Nome",
                        help,
                        error,
                        inline,
                    }
                    .show(
                        ui,
                        metrics,
                        "f",
                        300.0,
                        FIELD_H,
                        |ui, control, invalid| {
                            edit_in(
                                ui,
                                metrics,
                                control,
                                TextInput {
                                    text: &mut text,
                                    hint: "",
                                    enabled: true,
                                    on: false,
                                    width: 0.0,
                                    password: false,
                                    number: false,
                                    focus: false,
                                    invalid,
                                },
                            )
                            .rect
                        },
                    );
                    (shown.rect, shown.control, shown.inner)
                })
            })
            .collect();
            assert!(rects.windows(2).all(|pair| pair[0] == pair[1]), "{rects:?}");
            let height = Field {
                label: "",
                help: None,
                error: None,
                inline,
            }
            .height(FIELD_H);
            assert_close(rects[0].0.height(), metrics.px(height));
        }
    }
}

#[test]
fn text_input_number_refuses_letters_and_disabled_sends_nothing() {
    use super::field::{TextInput, text_input};
    let metrics = Metrics::new(1.0);
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut text = String::new();
    let paint = |ui: &mut egui::Ui, text: &mut String, enabled: bool, number: bool| {
        text_input(
            ui,
            metrics,
            "n",
            TextInput {
                text,
                hint: "",
                enabled,
                on: false,
                width: 200.0,
                password: false,
                number,
                focus: true,
                invalid: false,
            },
        )
    };
    run_mut(&ctx, Vec::new(), &mut |ui| paint(ui, &mut text, true, true));
    let typed = |ctx: &egui::Context, text: &mut String, key: &str, enabled: bool| {
        run_mut(ctx, vec![egui::Event::Text(key.into())], &mut |ui| {
            paint(ui, text, enabled, enabled)
        })
    };
    typed(&ctx, &mut text, "a", true);
    typed(&ctx, &mut text, "1", true);
    typed(&ctx, &mut text, "b", true);
    assert_eq!(text, "1");

    let ctx = egui::Context::default();
    styled(&ctx);
    let mut text = String::from("Ok");
    run_mut(&ctx, Vec::new(), &mut |ui| {
        paint(ui, &mut text, false, false)
    });
    let got = typed(&ctx, &mut text, "Z", false);
    assert!(got.intent.is_none());
    assert_eq!(text, "Ok");
}

#[test]
fn text_area_height_is_set_by_rows_not_text() {
    use super::field::{TextArea, text_area};
    let metrics = Metrics::new(1.0);
    let heights: Vec<_> = ["", "uma\nlinha\nmuito\nmais\nlonga\nque\nas\nlinhas"]
        .into_iter()
        .map(|content| {
            show(|ui| {
                let mut text = content.to_owned();
                text_area(
                    ui,
                    metrics,
                    "a",
                    TextArea {
                        text: &mut text,
                        hint: "",
                        enabled: true,
                        width: 240.0,
                        min_rows: 3,
                        focus: false,
                        invalid: false,
                    },
                )
                .rect
            })
        })
        .collect();
    assert_eq!(heights[0], heights[1]);
    assert_close(heights[0].height(), TextArea::height(3));
}

#[test]
fn sheet_body_and_close_are_independent_of_title_and_state() {
    use super::{Cut, SheetSpec, sheet};
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let rect = egui::Rect::from_min_size(Pos2::new(20.0, 10.0), egui::vec2(560.0, 400.0));
        let mut seen = Vec::new();
        for case in CASES {
            let got = show(|ui| {
                sheet(
                    ui,
                    metrics,
                    rect,
                    "sheet",
                    SheetSpec {
                        title: case.label,
                        close_label: "Close",
                        fill: super::PANEL,
                    },
                    |_, _| (),
                )
                .0
            });
            seen.push((got.rect, got.body, got.close));
        }
        assert!(seen.windows(2).all(|pair| pair[0] == pair[1]));
        let (_, body, close) = seen[0];
        assert_close(close.right(), rect.right() - metrics.px(super::PAD));
        assert_close(close.width(), metrics.px(super::CLOSE_W));
        assert!(!body.intersects(close));
        assert!(rect.contains_rect(body));
    }
    let mut cut = Cut::new(egui::Rect::from_min_size(
        Pos2::ZERO,
        egui::vec2(100.0, 80.0),
    ));
    let top = cut.top(30.0);
    let right = cut.right(40.0);
    assert_eq!(top.height(), 30.0);
    assert_eq!(right.width(), 40.0);
    assert_eq!(cut.rest().size(), egui::vec2(60.0, 50.0));
    assert_eq!(cut.bottom(500.0).height(), 50.0);
    assert_eq!(cut.rest().height(), 0.0);
}

#[test]
fn notice_with_action_keeps_its_rectangle_and_reports_both_buttons() {
    let metrics = Metrics::new(1.0);
    let data = |action| Notice {
        text: "Hello",
        close_label: "Close",
        enabled: true,
        tone: NoticeTone::Success,
        action,
    };
    let plain = show(|ui| notice(ui, metrics, "n", data(None)));
    let with = show(|ui| notice(ui, metrics, "n", data(Some("Undo"))));
    assert_eq!(plain.rect, with.rect);
    assert_eq!(plain.close, with.close);
    let action = with.action.expect("action rect");
    assert!(action.right() < with.close.left());
    assert_eq!(
        poke(
            |ui| notice(ui, metrics, "n", data(Some("Undo"))),
            |response| response.action.expect("action").center(),
        )
        .intent,
        Some(NoticeIntent::Action)
    );
}
