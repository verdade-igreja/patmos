use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::floating::{Floating, Topic};
use super::super::shell;
use super::super::{SizeChoice, window_metrics};
use super::*;

const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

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

/// The body of the topic panel, as the floating panel gives it.
fn topic_body(size: Vec2) -> Rect {
    let window = Rect::from_min_size(Pos2::ZERO, size);
    let mut floating = Floating::default();
    floating.open_topic(Topic::Songs);
    let laid = shell::layout(
        window,
        shell::Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: true,
        },
        metrics(size),
        shell::Centre {
            open: shell::OpenItem::Nothing,
            busy: shell::Busy::None,
            page: false,
            fundos_expanded: false,
        },
        floating.flags(),
    );
    inner(laid.topic, size)
}

/// The body of the sheet.
fn sheet_body(size: Vec2) -> Rect {
    let window = Rect::from_min_size(Pos2::ZERO, size);
    inner(shell::sheet_rect(window, metrics(size)), size)
}

fn inner(panel: Rect, size: Vec2) -> Rect {
    let metrics = metrics(size);
    let pad = metrics.px(patmos_kit::space::MD);
    Rect::from_min_max(
        Pos2::new(
            panel.left() + pad,
            panel.top() + metrics.px(patmos_kit::TITLE_H) + pad,
        ),
        Pos2::new(panel.right() - pad, panel.bottom() - pad),
    )
}

fn frame<I>(
    ctx: &egui::Context,
    size: Vec2,
    events: Vec<egui::Event>,
    draw: &mut dyn FnMut(&mut egui::Ui, Metrics) -> Out<I>,
) -> Out<I> {
    let mut out = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| out = Some(draw(ui, metrics(size))),
    )
    .drop_without_applying_deltas();
    out.expect("a frame")
}

/// The page in the middle column: the window less nothing, as the tests need no more.
fn page_rect(size: Vec2) -> Rect {
    Rect::from_min_size(Pos2::ZERO, size)
}

fn orders_parts(size: Vec2) -> super::super::page::Parts {
    super::super::page::parts(page_rect(size), metrics(size), true)
}

fn render_page(
    ctx: &egui::Context,
    size: Vec2,
    page: &Page,
    events: Vec<egui::Event>,
) -> Out<Intent> {
    render_in(ctx, size, page, events, &tr())
}

fn render_in(
    ctx: &egui::Context,
    size: Vec2,
    page: &Page,
    events: Vec<egui::Event>,
    tr: &Tr,
) -> Out<Intent> {
    frame(ctx, size, events, &mut |ui, metrics| match page {
        Page::Orders(state) => orders_page(ui, orders_parts(size), metrics, tr, state),
        Page::Templates(state) => templates_body(ui, topic_body(size), metrics, tr, state),
    })
}

fn render_editor(
    ctx: &egui::Context,
    size: Vec2,
    editor: &Editor,
    events: Vec<egui::Event>,
) -> Out<EditorIntent> {
    let rect = sheet_body(size);
    frame(ctx, size, events, &mut |ui, metrics| {
        editor_body(ui, rect, metrics, &tr(), editor)
    })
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

fn click_page(page: &Page, at: Control) -> Vec<Intent> {
    let ctx = fresh();
    let _ = render_page(&ctx, WINDOW, page, Vec::new());
    let first = render_page(&ctx, WINDOW, page, Vec::new());
    let pos = first
        .controls
        .iter()
        .find(|(control, _)| *control == at)
        .unwrap_or_else(|| panic!("{at:?} was not drawn"))
        .1
        .center();
    render_page(&ctx, WINDOW, page, click_events(pos)).intents
}

fn click_editor(editor: &Editor, at: Control) -> Vec<EditorIntent> {
    let ctx = fresh();
    let _ = render_editor(&ctx, WINDOW, editor, Vec::new());
    let first = render_editor(&ctx, WINDOW, editor, Vec::new());
    let pos = first
        .controls
        .iter()
        .find(|(control, _)| *control == at)
        .unwrap_or_else(|| panic!("{at:?} was not drawn"))
        .1
        .center();
    render_editor(&ctx, WINDOW, editor, click_events(pos)).intents
}

fn drawn<I>(out: &Out<I>) -> Vec<Control> {
    out.controls.iter().map(|(control, _)| *control).collect()
}

fn templates() -> Vec<TemplateEntry> {
    vec![
        TemplateEntry {
            id: 1,
            name: "Culto de domingo".into(),
            times: vec!["09:00".into(), "18:00".into()],
            sections: vec!["Louvor".into(), "Palavra".into()],
        },
        TemplateEntry {
            id: 2,
            name: "Culto de oração".into(),
            times: vec!["19:30".into()],
            sections: vec![],
        },
        TemplateEntry {
            id: 3,
            name: "Sem horário".into(),
            times: vec![],
            sections: vec!["Louvor".into()],
        },
    ]
}

fn runs() -> Vec<RunEntry> {
    vec![
        RunEntry {
            id: 10,
            name: "Domingo, 29/11".into(),
            when: "29/11/2026".into(),
            current: true,
            can_delete: false,
        },
        RunEntry {
            id: 11,
            name: "Domingo, 22/11".into(),
            when: "22/11/2026".into(),
            current: false,
            can_delete: true,
        },
    ]
}

fn orders() -> OrdersIn {
    OrdersIn {
        upcoming: runs()[..1].to_vec(),
        past: runs()[1..].to_vec(),
        templates: templates(),
        start: Start::Template(1),
        last: None,
        copy_of: None,
        editing: None,
        focus_name: false,
        day: "hoje · dom 29 nov".into(),
        times: vec!["09:00".into(), "18:00".into()],
        time: Some(0),
        other: String::new(),
        other_bad: false,
        name: "Culto de domingo".into(),
        ready: true,
        confirm: None,
    }
}

fn editor() -> Editor {
    Editor {
        name: "Culto".into(),
        sections: vec!["Louvor".into(), "Palavra".into(), "Avisos".into()],
        times: vec!["09:00".into(), "9h".into()],
        checks: vec!["Ligar o projetor".into()],
        bad_times: vec![false, true],
        can_save: true,
        error: None,
    }
}

fn rect_of<I>(out: &Out<I>, control: Control) -> Rect {
    out.controls
        .iter()
        .find(|(c, _)| *c == control)
        .unwrap_or_else(|| panic!("{control:?} was not drawn"))
        .1
}

fn shown(state: &OrdersIn) -> Out<Intent> {
    let ctx = fresh();
    let page = Page::Orders(Box::new(state.clone()));
    let _ = render_page(&ctx, WINDOW, &page, Vec::new());
    render_page(&ctx, WINDOW, &page, Vec::new())
}

#[test]
fn a_click_on_a_run_order_opens_it() {
    let page = Page::Orders(Box::new(orders()));
    assert_eq!(click_page(&page, Control::Run(0)), [Intent::Open(10)]);
    assert_eq!(click_page(&page, Control::Run(1)), [Intent::Open(11)]);
}

#[test]
fn each_card_starts_from_its_template_or_blank_and_a_copy_shows_once_chosen() {
    let page = Page::Orders(Box::new(orders()));
    assert_eq!(
        click_page(&page, Control::Card(1)),
        [Intent::Start(Start::Template(2))]
    );
    assert_eq!(
        click_page(&page, Control::Card(3)),
        [Intent::Start(Start::Blank)]
    );
    assert_eq!(
        click_page(&page, Control::Card(4)),
        Vec::<Intent>::new(),
        "nothing to copy on this weekday"
    );
    let mut last = orders();
    last.last = Some(runs()[1].clone());
    assert_eq!(
        click_page(&Page::Orders(Box::new(last)), Control::Card(4)),
        [Intent::Start(Start::Copy(11))]
    );
    let mut copy = orders();
    copy.start = Start::Copy(11);
    copy.copy_of = Some(("Domingo, 22/11".into(), "22/11/2026".into()));
    assert_eq!(
        click_page(&Page::Orders(Box::new(copy)), Control::Card(4)),
        [Intent::Start(Start::Copy(11))]
    );
}

#[test]
fn the_dots_of_a_run_order_do_not_open_it_and_editing_saves_or_cancels() {
    let page = Page::Orders(Box::new(orders()));
    assert_eq!(click_page(&page, Control::Menu(1)), Vec::<Intent>::new());
    let mut state = orders();
    state.editing = Some(11);
    let page = Page::Orders(Box::new(state));
    assert_eq!(click_page(&page, Control::Create), [Intent::SaveRun]);
    assert_eq!(click_page(&page, Control::Cancel), [Intent::CancelRun]);
}

#[test]
fn the_day_steps_the_times_choose_and_the_links_ask() {
    let page = Page::Orders(Box::new(orders()));
    assert_eq!(click_page(&page, Control::DayBack), [Intent::Day(-1)]);
    assert_eq!(click_page(&page, Control::DayOn), [Intent::Day(1)]);
    assert_eq!(
        click_page(&page, Control::Time(1)),
        [Intent::Time("18:00".into())]
    );
    assert_eq!(
        click_page(&page, Control::Other),
        [Intent::Other(String::new())]
    );
    assert_eq!(
        click_page(&page, Control::EditTemplates),
        [Intent::EditTemplates]
    );
    assert_eq!(click_page(&page, Control::Create), [Intent::Create]);
}

#[test]
fn nothing_moves_when_the_start_the_time_or_the_question_changes() {
    let base = shown(&orders());
    let mut other = orders();
    other.start = Start::Copy(11);
    other.copy_of = Some((
        "Um nome bem mais comprido que o outro".into(),
        "ontem".into(),
    ));
    other.time = None;
    other.other = "19:45".into();
    other.other_bad = true;
    other.name = String::new();
    other.ready = false;
    let moved = shown(&other);
    for (control, rect) in &base.controls {
        assert_eq!(*rect, rect_of(&moved, *control), "{control:?} moved");
    }
}

#[test]
fn create_and_enter_wait_until_the_run_order_is_ready() {
    let mut state = orders();
    state.ready = false;
    let page = Page::Orders(Box::new(state.clone()));
    assert_eq!(click_page(&page, Control::Create), Vec::<Intent>::new());
    let enter = || {
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let ctx = fresh();
    assert!(render_page(&ctx, WINDOW, &page, enter()).intents.is_empty());
    state.ready = true;
    let page = Page::Orders(Box::new(state));
    assert_eq!(
        render_page(&ctx, WINDOW, &page, enter()).intents,
        [Intent::Create]
    );
}

#[test]
fn a_question_answers_alone() {
    for which in [Confirm::Create, Confirm::Open] {
        let mut state = orders();
        state.confirm = Some(which);
        let page = Page::Orders(Box::new(state));
        let out = render_page(&fresh(), WINDOW, &page, Vec::new());
        assert!(drawn(&out).contains(&Control::Yes));
        assert_eq!(click_page(&page, Control::Yes), [Intent::ConfirmYes]);
        assert_eq!(click_page(&page, Control::No), [Intent::ConfirmNo]);
    }
}

#[test]
fn the_roteiros_page_keeps_its_controls_inside_in_both_languages_and_sizes() {
    for size in [WINDOW, Vec2::new(960.0, 510.0), Vec2::new(1920.0, 1010.0)] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let ctx = fresh();
            let page = Page::Orders(Box::new(orders()));
            let _ = render_in(&ctx, size, &page, Vec::new(), &tr);
            let out = render_in(&ctx, size, &page, Vec::new(), &tr);
            let parts = orders_parts(size);
            let create = rect_of(&out, Control::Create);
            assert!(parts.foot.contains_rect(create), "{language} {size:?}");
            assert!((create.height() - metrics(size).px(patmos_kit::size::CONTROL)).abs() < 0.5);
            for control in [
                Control::Card(0),
                Control::DayOn,
                Control::Other,
                Control::Name,
            ] {
                let rect = rect_of(&out, control);
                assert!(
                    rect.right() <= parts.body.right() + 0.5,
                    "{language} {size:?}: {control:?} {rect:?} past {:?}",
                    parts.body
                );
            }
        }
    }
}

#[test]
fn the_templates_page_edits_one_or_makes_a_new_one() {
    let page = Page::Templates(TemplatesIn {
        templates: templates(),
    });
    assert_eq!(click_page(&page, Control::Edit(1)), [Intent::Edit(2)]);
    assert_eq!(
        click_page(&page, Control::NewTemplate),
        [Intent::NewTemplate]
    );
}

#[test]
fn a_template_is_listed_with_its_times() {
    let list = templates();
    assert_eq!(template_label(&list[0]), "Culto de domingo · 09:00 · 18:00");
    assert_eq!(template_label(&list[2]), "Sem horário");
}

#[test]
fn the_editor_asks_for_each_change() {
    let state = editor();
    assert_eq!(
        click_editor(&state, Control::AddSection),
        [EditorIntent::AddSection]
    );
    assert_eq!(
        click_editor(&state, Control::AddTime),
        [EditorIntent::AddTime]
    );
    assert_eq!(
        click_editor(&state, Control::AddCheck),
        [EditorIntent::AddCheck]
    );
    assert_eq!(
        click_editor(&state, Control::RemoveSection(1)),
        [EditorIntent::RemoveSection(1)]
    );
    assert_eq!(
        click_editor(&state, Control::RemoveTime(0)),
        [EditorIntent::RemoveTime(0)]
    );
    assert_eq!(
        click_editor(&state, Control::RemoveCheck(0)),
        [EditorIntent::RemoveCheck(0)]
    );
    assert_eq!(
        click_editor(&state, Control::MoveSection(1, Direction::Down)),
        [EditorIntent::MoveSection(1, Direction::Down)]
    );
    assert_eq!(click_editor(&state, Control::Save), [EditorIntent::Save]);
}

#[test]
fn the_first_section_cannot_go_up_and_the_last_cannot_go_down() {
    let state = editor();
    assert_eq!(
        click_editor(&state, Control::MoveSection(0, Direction::Up)),
        Vec::<EditorIntent>::new()
    );
    assert_eq!(
        click_editor(&state, Control::MoveSection(2, Direction::Down)),
        Vec::<EditorIntent>::new()
    );
}

#[test]
fn save_is_off_without_a_name_or_with_a_bad_time() {
    let mut state = editor();
    state.can_save = false;
    assert_eq!(
        click_editor(&state, Control::Save),
        Vec::<EditorIntent>::new()
    );
}

#[test]
fn the_editor_keeps_its_buttons_inside_the_sheet_in_both_sizes() {
    for size in [WINDOW, Vec2::new(960.0, 510.0), Vec2::new(1920.0, 1010.0)] {
        let mut state = editor();
        state.sections = (0..12).map(|n| format!("Seção {n}")).collect();
        state.error = Some("Já existe um modelo com este nome.".into());
        let ctx = fresh();
        let _ = render_editor(&ctx, size, &state, Vec::new());
        let out = render_editor(&ctx, size, &state, Vec::new());
        let body = sheet_body(size);
        let save = out
            .controls
            .iter()
            .find(|(c, _)| *c == Control::Save)
            .unwrap()
            .1;
        assert!(
            body.expand(1.0).contains_rect(save),
            "{size:?}: {save:?} outside {body:?}"
        );
        let add = out.controls.iter().find(|(c, _)| *c == Control::AddSection);
        if let Some((_, rect)) = add {
            assert!(
                rect.bottom() <= save.top() || rect.top() >= body.top(),
                "{size:?}: the list scrolls under the footer"
            );
        }
    }
}

/// The scroll overflow of one frame of `draw` in a window of `size`.
fn overflow_of(size: Vec2, draw: &mut dyn FnMut(&mut egui::Ui, Metrics)) -> f32 {
    let ctx = fresh();
    let mut over = f32::MIN;
    for _ in 0..2 {
        patmos_kit::scroll_probe_reset(&ctx);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            },
            |ui| draw(ui, metrics(size)),
        )
        .drop_without_applying_deltas();
        over = patmos_kit::scroll_overflow(&ctx);
    }
    over
}

#[test]
fn no_run_setup_page_or_the_template_editor_scrolls_at_1280_by_680_in_both_languages() {
    for size in [WINDOW, Vec2::new(960.0, 510.0)] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let topic = topic_body(size);
            let templates = TemplatesIn {
                templates: templates(),
            };
            let over = overflow_of(size, &mut |ui, metrics| {
                let _ = templates_body(ui, topic, metrics, &tr, &templates);
            });
            assert!(
                over <= 0.5,
                "templates {language} {size:?}: overflows by {over}"
            );
            if size == WINDOW {
                let state = orders();
                let over = overflow_of(size, &mut |ui, metrics| {
                    let _ = orders_page(ui, orders_parts(size), metrics, &tr, &state);
                });
                assert!(
                    over <= 0.5,
                    "roteiros {language} {size:?}: overflows by {over}"
                );
            }
            let sheet = sheet_body(size);
            let over = overflow_of(size, &mut |ui, metrics| {
                let _ = editor_body(ui, sheet, metrics, &tr, &editor());
            });
            assert!(
                over <= 0.5,
                "editor {language} {size:?}: overflows by {over}"
            );
        }
    }
}
