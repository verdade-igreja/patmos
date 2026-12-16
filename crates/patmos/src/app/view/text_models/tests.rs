use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::floating::{Floating, Sheet};
use super::super::shell;
use super::super::window_metrics;
use super::*;

const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);
const BIG: Vec2 = Vec2::new(1920.0, 1010.0);

fn tr() -> Tr {
    Tr::new("pt-BR")
}

fn fresh() -> egui::Context {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    ctx
}

fn metrics(size: Vec2) -> Metrics {
    window_metrics(size)
}

/// The body of the wide sheet, as the floating panel gives it.
fn sheet_body(size: Vec2) -> Rect {
    let window = Rect::from_min_size(Pos2::ZERO, size);
    let mut floating = Floating::default();
    floating.open_sheet(Sheet::TextModels);
    let laid = shell::layout(
        window,
        shell::Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            preview: true,
        },
        metrics(size),
        shell::Centre {
            open: shell::OpenItem::Nothing,
            busy: shell::Busy::None,
            page: false,
        },
        floating.flags(),
    );
    let metrics = metrics(size);
    let pad = metrics.px(patmos_kit::space::MD);
    let panel = laid.sheet_wide;
    Rect::from_min_max(
        Pos2::new(
            panel.left() + pad,
            panel.top() + metrics.px(patmos_kit::TITLE_H) + pad,
        ),
        Pos2::new(panel.right() - pad, panel.bottom() - pad),
    )
}

fn models() -> Vec<ModelEntry> {
    ["Padrão", "Rodapé", "Grande"]
        .iter()
        .enumerate()
        .map(|(index, name)| ModelEntry {
            id: index as i64 + 1,
            name: (*name).to_owned(),
        })
        .collect()
}

fn media() -> Vec<MediaEntry> {
    vec![MediaEntry {
        id: 7,
        name: "ceu.png".into(),
    }]
}

struct Fixture {
    models: Vec<ModelEntry>,
    media: Vec<MediaEntry>,
    draft: Template,
}

impl Fixture {
    fn new() -> Self {
        Self {
            models: models(),
            media: media(),
            draft: Template::standard(),
        }
    }

    fn state(&self) -> State<'_> {
        State {
            models: &self.models,
            chosen: Some(2),
            new_name: None,
            draft: &self.draft,
            outline: (1.0 / 24.0, Rgba([0, 0, 0, 255])),
            shadow: ([0.04, 0.06], 0.12, Rgba([0, 0, 0, 180])),
            locked: false,
            can_save: true,
            can_delete: true,
            problem: None,
            media: &self.media,
            long_sample: false,
            picture: None,
            picture_encaixe: patmos_core::Encaixe::Fit,
            picture_pixels: [0, 0],
            output_size: Some([1920, 1080]),
            confirm: None,
            focus_name: false,
        }
    }
}

fn frame(ctx: &egui::Context, size: Vec2, state: &State<'_>, events: Vec<egui::Event>) -> Out {
    let rect = sheet_body(size);
    let mut out = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| out = Some(body(ui, rect, metrics(size), &tr(), state)),
    )
    .drop_without_applying_deltas();
    out.expect("a frame")
}

fn click_events(pos: Pos2) -> Vec<egui::Event> {
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![egui::Event::PointerMoved(pos), button(true), button(false)]
}

/// The fields scroll under the pinned buttons: wheel the form until `at` is in view, then click.
fn click(state: &State<'_>, at: Control) -> Vec<Intent> {
    let ctx = fresh();
    let mut out = frame(&ctx, WINDOW, state, Vec::new());
    let find = |out: &Out, which: Control| {
        out.controls
            .iter()
            .find(|(control, _)| *control == which)
            .unwrap_or_else(|| panic!("{which:?} was not drawn"))
            .1
    };
    let pinned = [
        Control::Save,
        Control::Duplicate,
        Control::Delete,
        Control::Create,
        Control::Short,
        Control::Long,
    ];
    let fixed =
        pinned.contains(&at) || matches!(at, Control::Model(_) | Control::Yes | Control::No);
    let top = out
        .controls
        .iter()
        .find(|(control, _)| *control == Control::Save)
        .map_or(f32::INFINITY, |(_, rect)| rect.top());
    let area = sheet_body(WINDOW);
    for _ in 0..400 {
        let rect = find(&out, at);
        if fixed || (rect.bottom() <= top - 1.0 && rect.top() >= area.top()) {
            break;
        }
        let over_fields = Pos2::new(area.left() + area.width() * 0.5, area.top() + 100.0);
        out = frame(
            &ctx,
            WINDOW,
            state,
            vec![
                egui::Event::PointerMoved(over_fields),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -120.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    let first = frame(&ctx, WINDOW, state, Vec::new());
    let pos = find(&first, at).center();
    frame(&ctx, WINDOW, state, click_events(pos)).intents
}

/// Every control of inv 19 and the buttons of the sheet.
fn expected() -> Vec<Control> {
    let mut all = vec![
        Control::Model(0),
        Control::Model(2),
        Control::Create,
        Control::Duplicate,
        Control::Save,
        Control::Delete,
        Control::Name,
        Control::Bold,
        Control::Uppercase,
        Control::Size,
        Control::Wrap,
        Control::Lines,
        Control::LineHeight,
        Control::Color,
        Control::Emphasis,
        Control::Outline,
        Control::OutlineWidth,
        Control::OutlineColor,
        Control::Shadow,
        Control::ShadowX,
        Control::ShadowY,
        Control::ShadowBlur,
        Control::ShadowColor,
        Control::Background,
        Control::Dim,
        Control::Short,
        Control::Long,
    ];
    all.extend((0..3).map(Control::Font));
    all.extend((0..3).map(Control::Position));
    all.extend((0..3).map(Control::Align));
    all.extend((0..4).map(Control::Margin));
    all
}

#[test]
fn every_control_of_the_old_editor_is_drawn_inside_the_sheet() {
    for size in [WINDOW, BIG] {
        let ctx = fresh();
        let fixture = Fixture::new();
        let state = fixture.state();
        let _ = frame(&ctx, size, &state, Vec::new());
        let out = frame(&ctx, size, &state, Vec::new());
        let area = sheet_body(size);
        for control in expected() {
            let (_, rect) = out
                .controls
                .iter()
                .find(|(drawn, _)| *drawn == control)
                .unwrap_or_else(|| panic!("{control:?} was not drawn at {size:?}"));
            assert!(
                rect.width() > 0.0 && rect.height() > 0.0,
                "{control:?} is empty"
            );
            // Nothing is cut off at a side. The fields scroll; the rest stay in view.
            assert!(
                rect.left() >= area.left() - 0.5 && rect.right() <= area.right() + 0.5,
                "{control:?} leaves the sheet at {size:?}: {rect:?} in {area:?}"
            );
        }
        for fixed in [
            Control::Model(0),
            Control::Create,
            Control::Duplicate,
            Control::Save,
            Control::Delete,
            Control::Short,
            Control::Long,
        ] {
            let (_, rect) = out
                .controls
                .iter()
                .find(|(drawn, _)| *drawn == fixed)
                .expect("drawn");
            assert!(
                rect.top() >= area.top() - 0.5 && rect.bottom() <= area.bottom() + 0.5,
                "{fixed:?} is not reachable without scrolling at {size:?}: {rect:?} in {area:?}"
            );
        }
        let slide = out.slide.expect("the slide is painted");
        assert!(slide.width() > 0.0 && area.contains_rect(slide));
    }
}

#[test]
fn the_buttons_and_the_models_send_their_intents() {
    let fixture = Fixture::new();
    let state = fixture.state();
    assert_eq!(click(&state, Control::Create), vec![Intent::Create]);
    assert_eq!(click(&state, Control::Duplicate), vec![Intent::Duplicate]);
    assert_eq!(click(&state, Control::Save), vec![Intent::Save]);
    assert_eq!(click(&state, Control::Delete), vec![Intent::Delete]);
    assert_eq!(click(&state, Control::Model(2)), vec![Intent::Choose(3)]);
    assert_eq!(click(&state, Control::Long), vec![Intent::LongSample(true)]);
}

#[test]
fn ctrl_s_saves_only_when_the_draft_can_be_saved() {
    let key = egui::Event::Key {
        key: egui::Key::S,
        physical_key: Some(egui::Key::S),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    let fixture = Fixture::new();
    let state = fixture.state();
    let out = frame(&fresh(), WINDOW, &state, vec![key.clone()]);
    assert!(out.intents.contains(&Intent::Save), "{:?}", out.intents);

    let mut off = fixture.state();
    off.can_save = false;
    let out = frame(&fresh(), WINDOW, &off, vec![key.clone()]);
    assert!(
        !out.intents.contains(&Intent::Save),
        "a clean draft does not save"
    );

    let mut locked = fixture.state();
    locked.locked = true;
    let out = frame(&fresh(), WINDOW, &locked, vec![key]);
    assert!(!out.intents.contains(&Intent::Save), "Padrão does not save");
}

#[test]
fn save_and_delete_are_off_when_they_cannot_apply() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    state.can_save = false;
    state.can_delete = false;
    assert!(click(&state, Control::Save).is_empty());
    assert!(click(&state, Control::Delete).is_empty());
}

#[test]
fn a_field_sends_the_change_it_makes() {
    let fixture = Fixture::new();
    let state = fixture.state();
    assert_eq!(
        click(&state, Control::Bold),
        vec![Intent::Edit(Edit::Bold(!fixture.draft.bold))]
    );
    assert_eq!(
        click(&state, Control::Position(2)),
        vec![Intent::Edit(Edit::Position(VerticalPosition::Bottom))]
    );
    assert_eq!(
        click(&state, Control::Align(0)),
        vec![Intent::Edit(Edit::Align(Align::Left))]
    );
    assert_eq!(
        click(&state, Control::Font(1)),
        vec![Intent::Edit(Edit::Font(FontFamily::Serif))]
    );
    // The outline is off in Padrão: its switch turns it on, with the kept values.
    assert_eq!(
        click(&state, Control::Shadow),
        vec![Intent::Edit(Edit::Shadow(!fixture.draft.shadow.is_some()))]
    );
}

#[test]
fn the_locked_model_changes_nothing() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    state.locked = true;
    state.can_save = true;
    for control in [
        Control::Bold,
        Control::Uppercase,
        Control::Outline,
        Control::Shadow,
        Control::Position(0),
        Control::Align(2),
        Control::Font(2),
        Control::Save,
    ] {
        assert!(click(&state, control).is_empty(), "{control:?} acted");
    }
}

#[test]
fn a_question_replaces_the_body_and_answers_with_yes_or_no() {
    let fixture = Fixture::new();
    for confirm in [
        Confirm::Delete {
            name: "Rodapé".into(),
        },
        Confirm::Discard { new: false },
        Confirm::Discard { new: true },
    ] {
        let mut state = fixture.state();
        state.confirm = Some(confirm);
        let ctx = fresh();
        let _ = frame(&ctx, WINDOW, &state, Vec::new());
        let first = frame(&ctx, WINDOW, &state, Vec::new());
        let drawn: Vec<Control> = first.controls.iter().map(|(control, _)| *control).collect();
        assert_eq!(drawn, vec![Control::Yes, Control::No]);
        assert!(
            first.slide.is_none(),
            "the slide is not drawn under a question"
        );
        assert_eq!(click(&state, Control::Yes), vec![Intent::ConfirmYes]);
        assert_eq!(click(&state, Control::No), vec![Intent::ConfirmNo]);
    }
}

#[test]
fn an_unsaved_model_is_listed_first_and_chosen() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    state.chosen = None;
    state.new_name = Some("Novo modelo");
    let ctx = fresh();
    let _ = frame(&ctx, WINDOW, &state, Vec::new());
    let out = frame(&ctx, WINDOW, &state, Vec::new());
    // The saved models keep their own indexes after the unsaved one.
    assert!(out.controls.iter().any(|(c, _)| *c == Control::Model(2)));
    assert!(!out.controls.iter().any(|(c, _)| *c == Control::Model(3)));
    assert_eq!(click(&state, Control::Model(0)), vec![Intent::Choose(1)]);
}

#[test]
fn the_long_sample_fills_the_models_lines_per_slide() {
    let mut fixture = Fixture::new();
    fixture.draft.max_lines = 4;
    let mut state = fixture.state();
    state.long_sample = true;
    let ctx = fresh();
    let _ = frame(&ctx, WINDOW, &state, Vec::new());
    let out = frame(&ctx, WINDOW, &state, Vec::new());
    assert_eq!(out.sample.lines().count(), 4);
    state.long_sample = false;
    let short = frame(&ctx, WINDOW, &state, Vec::new());
    assert_eq!(short.sample, tr().t("template-sample-short"));
    assert!(short.sample.contains('*'));
}

#[test]
fn the_text_models_sheet_does_not_scroll_at_1280_by_680_or_at_the_smallest_scale_in_both_languages()
{
    for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let rect = sheet_body(size);
            let fixture = Fixture::new();
            let state = fixture.state();
            let ctx = fresh();
            let mut over = f32::MIN;
            for _ in 0..2 {
                patmos_kit::scroll_probe_reset(&ctx);
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| {
                        let _ = body(ui, rect, metrics(size), &tr, &state);
                    },
                )
                .drop_without_applying_deltas();
                over = patmos_kit::scroll_overflow(&ctx);
            }
            assert!(over <= 0.5, "{language} {size:?}: overflows by {over}");
        }
    }
}
