use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::{SizeChoice, window_metrics};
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
    window_metrics(size, SizeChoice::Auto)
}

/// The middle column of a window of `size`: the page's whole rectangle.
fn column(size: Vec2) -> Rect {
    let side = size.x * 0.2;
    Rect::from_min_max(
        Pos2::new(side, size.y * 0.05),
        Pos2::new(size.x - side * 1.3, size.y * 0.96),
    )
}

fn models() -> Vec<ModelEntry> {
    ["Padrão", "Rodapé", "Grande"]
        .iter()
        .enumerate()
        .map(|(index, name)| ModelEntry {
            id: index as i64 + 1,
            name: (*name).to_owned(),
            songs: index * 3,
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
    status: String,
}

impl Fixture {
    fn new() -> Self {
        Self {
            models: models(),
            media: media(),
            draft: Template::standard(),
            status: "Alterações salvas".to_owned(),
        }
    }

    fn state(&self) -> State<'_> {
        State {
            can_undo: true,
            models: &self.models,
            chosen: Some(2),
            new_name: None,
            draft: &self.draft,
            outline: (1.0 / 24.0, Rgba([0, 0, 0, 255])),
            shadow: ([0.04, 0.06], 0.12, Rgba([0, 0, 0, 180])),
            locked: false,
            can_delete: true,
            group: Some(Group::Text),
            status: &self.status,
            status_problem: false,
            on_air: false,
            hold: false,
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

fn frame_in(
    ctx: &egui::Context,
    size: Vec2,
    tr: &Tr,
    state: &State<'_>,
    events: Vec<egui::Event>,
) -> Out {
    let rect = column(size);
    let mut out = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| out = Some(page(ui, rect, metrics(size), tr, state)),
    )
    .drop_without_applying_deltas();
    out.expect("a frame")
}

fn frame(ctx: &egui::Context, size: Vec2, state: &State<'_>, events: Vec<egui::Event>) -> Out {
    frame_in(ctx, size, &tr(), state, events)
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

fn rect_of(out: &Out, which: Control) -> Rect {
    out.controls
        .iter()
        .find(|(control, _)| *control == which)
        .unwrap_or_else(|| panic!("{which:?} was not drawn"))
        .1
}

/// The inspector scrolls between the caption and the foot: wheel it until `at` is in view, then
/// click it.
fn click(state: &State<'_>, at: Control) -> Vec<Intent> {
    let ctx = fresh();
    let _ = frame(&ctx, WINDOW, state, Vec::new());
    let mut out = frame(&ctx, WINDOW, state, Vec::new());
    let fixed = matches!(
        at,
        Control::Model(_)
            | Control::Create
            | Control::Dots
            | Control::Done
            | Control::Short
            | Control::Long
            | Control::Yes
            | Control::No
    );
    let top = rect_of(&out, Control::Caption).bottom();
    let bottom = rect_of(&out, Control::Done).top();
    let over = Pos2::new(
        rect_of(&out, Control::Group(Group::Text)).center().x,
        (top + bottom) / 2.0,
    );
    for _ in 0..400 {
        let rect = rect_of(&out, at);
        if fixed || (rect.top() >= top && rect.bottom() <= bottom) {
            break;
        }
        out = frame(
            &ctx,
            WINDOW,
            state,
            vec![
                egui::Event::PointerMoved(over),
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
    let pos = rect_of(&first, at).center();
    frame(&ctx, WINDOW, state, click_events(pos)).intents
}

/// The controls each group shows when it is open.
fn controls_of(group: Group) -> Vec<Control> {
    match group {
        Group::Text => {
            let mut all = vec![
                Control::Name,
                Control::Bold,
                Control::Uppercase,
                Control::Size,
                Control::Wrap,
                Control::Lines,
                Control::LineHeight,
            ];
            all.extend((0..3).map(Control::Font));
            all
        }
        Group::Colors => vec![Control::Color, Control::Emphasis],
        Group::Outline => vec![
            Control::Outline,
            Control::OutlineWidth,
            Control::OutlineColor,
            Control::Shadow,
            Control::ShadowX,
            Control::ShadowY,
            Control::ShadowBlur,
            Control::ShadowColor,
        ],
        Group::Position => {
            let mut all: Vec<Control> = (0..3).map(Control::Position).collect();
            all.extend((0..3).map(Control::Align));
            all.extend((0..4).map(Control::Margin));
            all
        }
        Group::Background => vec![Control::Background, Control::Dim],
    }
}

#[test]
fn every_control_is_drawn_inside_the_page_in_each_group_and_language() {
    for size in [WINDOW, BIG] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for group in Group::ALL {
                let ctx = fresh();
                let fixture = Fixture::new();
                let mut state = fixture.state();
                state.group = Some(group);
                let _ = frame_in(&ctx, size, &tr, &state, Vec::new());
                let out = frame_in(&ctx, size, &tr, &state, Vec::new());
                let area = column(size);
                let mut expected = controls_of(group);
                expected.extend([
                    Control::Model(0),
                    Control::Model(2),
                    Control::Create,
                    Control::Caption,
                    Control::Dots,
                    Control::Status,
                    Control::Done,
                    Control::Short,
                    Control::Long,
                ]);
                expected.extend(Group::ALL.map(Control::Group));
                for control in expected {
                    let rect = rect_of(&out, control);
                    assert!(
                        rect.width() > 0.0 && rect.height() > 0.0,
                        "{control:?} is empty"
                    );
                    assert!(
                        rect.left() >= area.left() - 0.5 && rect.right() <= area.right() + 0.5,
                        "{language} {group:?}: {control:?} leaves the page at {size:?}"
                    );
                }
                // Only the open group's controls are drawn.
                for other in Group::ALL.into_iter().filter(|other| *other != group) {
                    for control in controls_of(other) {
                        assert!(
                            !out.controls.iter().any(|(drawn, _)| *drawn == control),
                            "{control:?} drawn while {group:?} is open"
                        );
                    }
                }
                let slide = out.slide.expect("the slide is painted");
                assert!(slide.width() > 0.0 && area.contains_rect(slide));
            }
        }
    }
}

/// The Still rule: the chips, the preview and the foot keep their place whatever is chosen or
/// open. (The inspector scrolls; a locked model's note sits at its top.)
#[test]
fn the_page_keeps_its_places_whatever_is_chosen_or_open() {
    let fixture = Fixture::new();
    let places = |state: &State<'_>| {
        let ctx = fresh();
        let _ = frame(&ctx, WINDOW, state, Vec::new());
        let out = frame(&ctx, WINDOW, state, Vec::new());
        [
            Control::Model(0),
            Control::Model(2),
            Control::Create,
            Control::Dots,
            Control::Done,
            Control::Short,
            Control::Long,
        ]
        .map(|control| rect_of(&out, control))
    };
    let first = places(&fixture.state());
    let mut other = fixture.state();
    other.chosen = Some(1);
    other.long_sample = true;
    other.locked = true;
    assert_eq!(places(&other), first);
    let mut closed = fixture.state();
    closed.group = Some(Group::Background);
    assert_eq!(places(&closed), first);
}

#[test]
fn the_chips_the_groups_and_the_foot_send_their_intents() {
    let fixture = Fixture::new();
    let state = fixture.state();
    assert_eq!(click(&state, Control::Create), vec![Intent::Create]);
    assert_eq!(click(&state, Control::Model(2)), vec![Intent::Choose(3)]);
    assert_eq!(click(&state, Control::Long), vec![Intent::LongSample(true)]);
    assert_eq!(
        click(&state, Control::Group(Group::Colors)),
        vec![Intent::Group(Some(Group::Colors))]
    );
    assert_eq!(
        click(&state, Control::Group(Group::Text)),
        vec![Intent::Group(None)],
        "the open group closes"
    );
    assert_eq!(click(&state, Control::Done), vec![Intent::Done]);
}

#[test]
fn ctrl_s_writes_now_unless_the_model_is_locked() {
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

    let mut locked = fixture.state();
    locked.locked = true;
    let out = frame(&fresh(), WINDOW, &locked, vec![key]);
    assert!(!out.intents.contains(&Intent::Save), "Padrão does not save");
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
        click(&state, Control::Font(1)),
        vec![Intent::Edit(Edit::Font(FontFamily::Serif))]
    );
    let mut position = fixture.state();
    position.group = Some(Group::Position);
    assert_eq!(
        click(&position, Control::Position(2)),
        vec![Intent::Edit(Edit::Position(VerticalPosition::Bottom))]
    );
    assert_eq!(
        click(&position, Control::Align(0)),
        vec![Intent::Edit(Edit::Align(Align::Left))]
    );
    let mut outline = fixture.state();
    outline.group = Some(Group::Outline);
    assert_eq!(
        click(&outline, Control::Shadow),
        vec![Intent::Edit(Edit::Shadow(!fixture.draft.shadow.is_some()))]
    );
}

#[test]
fn the_locked_model_changes_nothing() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    state.locked = true;
    for control in [Control::Bold, Control::Uppercase, Control::Font(2)] {
        assert!(click(&state, control).is_empty(), "{control:?} acted");
    }
    state.group = Some(Group::Outline);
    for control in [Control::Outline, Control::Shadow] {
        assert!(click(&state, control).is_empty(), "{control:?} acted");
    }
    state.group = Some(Group::Position);
    for control in [Control::Position(0), Control::Align(2)] {
        assert!(click(&state, control).is_empty(), "{control:?} acted");
    }
}

#[test]
fn a_question_answers_with_yes_or_no() {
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
fn closed_groups_show_a_summary_of_their_values() {
    let tr = tr();
    let fixture = Fixture::new();
    let state = fixture.state();
    for group in Group::ALL {
        assert!(
            !summary(&tr, &state, group).is_empty(),
            "{group:?} has no summary"
        );
    }
    assert!(summary(&tr, &state, Group::Colors).contains(&tr.t("text-look-colour-white")));
}

#[test]
fn on_air_the_switch_stands_beside_pronto_and_asks_to_hold() {
    let fixture = Fixture::new();
    let state = State {
        on_air: true,
        ..fixture.state()
    };
    assert_eq!(click(&state, Control::Hold), [Intent::Hold(true)]);
    for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
        let ctx = fresh();
        let out = frame(&ctx, size, &state, Vec::new());
        let (hold, done) = (rect_of(&out, Control::Hold), rect_of(&out, Control::Done));
        assert!(hold.right() <= done.left(), "{size:?}");
        assert!(
            rect_of(&out, Control::Status).width() > 150.0,
            "{size:?}: the tag fits"
        );
    }
}
