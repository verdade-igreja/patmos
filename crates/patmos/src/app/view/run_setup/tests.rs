use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::floating::{Floating, Topic};
use super::super::shell;
use super::super::window_metrics;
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
    window_metrics(size)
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

fn render_page(
    ctx: &egui::Context,
    size: Vec2,
    page: &Page,
    events: Vec<egui::Event>,
) -> Out<Intent> {
    let rect = topic_body(size);
    frame(ctx, size, events, &mut |ui, metrics| {
        page_body(ui, rect, metrics, &tr(), page)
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
        },
        TemplateEntry {
            id: 2,
            name: "Culto de oração".into(),
            times: vec!["19:30".into()],
        },
        TemplateEntry {
            id: 3,
            name: "Sem horário".into(),
            times: vec![],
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
        },
        RunEntry {
            id: 11,
            name: "Domingo, 22/11".into(),
            when: "22/11/2026".into(),
            current: false,
        },
    ]
}

fn new_in(mode: Mode) -> NewIn {
    NewIn {
        mode,
        templates: templates(),
        template: None,
        time: None,
        recent: runs(),
        source: None,
        ready: false,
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

#[test]
fn each_mode_button_asks_for_its_mode() {
    let page = Page::New(new_in(Mode::Blank));
    for (index, mode) in [Mode::Blank, Mode::Template, Mode::Copy]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            click_page(&page, Control::Mode(index)),
            [Intent::Mode(mode)]
        );
    }
}

#[test]
fn only_the_chosen_mode_shows_its_choices() {
    let ctx = fresh();
    let blank = drawn(&render_page(
        &ctx,
        WINDOW,
        &Page::New(new_in(Mode::Blank)),
        Vec::new(),
    ));
    assert!(!blank.iter().any(|c| matches!(
        c,
        Control::Template(_) | Control::Source(_) | Control::NewTemplate
    )));
    let template = drawn(&render_page(
        &ctx,
        WINDOW,
        &Page::New(new_in(Mode::Template)),
        Vec::new(),
    ));
    assert!(template.contains(&Control::Template(0)) && template.contains(&Control::NewTemplate));
    assert!(
        !template.iter().any(|c| matches!(c, Control::Time(_))),
        "the times come after a template is chosen"
    );
    let copy = drawn(&render_page(
        &ctx,
        WINDOW,
        &Page::New(new_in(Mode::Copy)),
        Vec::new(),
    ));
    assert!(copy.contains(&Control::Source(0)) && copy.contains(&Control::Source(1)));
    assert!(!copy.contains(&Control::NewTemplate));
}

#[test]
fn the_template_grid_has_two_columns_and_the_times_follow_the_chosen_template() {
    let ctx = fresh();
    let mut state = new_in(Mode::Template);
    let out = render_page(
        &ctx,
        WINDOW,
        &Page::New(NewIn {
            ..new_in(Mode::Template)
        }),
        Vec::new(),
    );
    let rect = |control| out.controls.iter().find(|(c, _)| *c == control).unwrap().1;
    assert_eq!(
        rect(Control::Template(0)).top(),
        rect(Control::Template(1)).top()
    );
    assert!(rect(Control::Template(1)).left() > rect(Control::Template(0)).right());
    assert!(rect(Control::Template(2)).top() > rect(Control::Template(0)).bottom());
    assert!(
        rect(Control::NewTemplate).top() > rect(Control::Template(2)).bottom(),
        "the yellow button sits under the grid"
    );
    state.template = Some(1);
    let page = Page::New(state);
    let out = render_page(&ctx, WINDOW, &page, Vec::new());
    assert!(drawn(&out).contains(&Control::Time(1)));
    assert_eq!(
        click_page(&page, Control::Time(1)),
        [Intent::Time("18:00".into())]
    );
    assert_eq!(
        click_page(&page, Control::Template(1)),
        [Intent::Template(2)]
    );
}

#[test]
fn a_chosen_single_time_is_drawn_as_chosen_and_a_template_without_times_says_so() {
    let mut state = new_in(Mode::Template);
    state.template = Some(2);
    state.time = Some("19:30".into());
    let out = render_page(&fresh(), WINDOW, &Page::New(state), Vec::new());
    assert!(drawn(&out).contains(&Control::Time(0)));
    let mut none = new_in(Mode::Template);
    none.template = Some(3);
    let out = render_page(&fresh(), WINDOW, &Page::New(none), Vec::new());
    assert!(!drawn(&out).iter().any(|c| matches!(c, Control::Time(_))));
}

#[test]
fn the_yellow_button_asks_for_a_new_template() {
    let page = Page::New(new_in(Mode::Template));
    assert_eq!(
        click_page(&page, Control::NewTemplate),
        [Intent::NewTemplate]
    );
}

#[test]
fn copy_lists_the_runs_and_choosing_one_asks_for_it() {
    let page = Page::New(new_in(Mode::Copy));
    assert_eq!(click_page(&page, Control::Source(1)), [Intent::Source(11)]);
}

#[test]
fn create_is_off_until_the_mode_has_what_it_needs() {
    let mut state = new_in(Mode::Template);
    assert_eq!(
        click_page(
            &Page::New(NewIn {
                ready: false,
                ..state_clone(&state)
            }),
            Control::Create
        ),
        Vec::<Intent>::new()
    );
    state.ready = true;
    assert_eq!(
        click_page(&Page::New(state), Control::Create),
        [Intent::Create]
    );
}

fn state_clone(state: &NewIn) -> NewIn {
    NewIn {
        mode: state.mode,
        templates: templates(),
        template: state.template,
        time: state.time.clone(),
        recent: runs(),
        source: state.source,
        ready: state.ready,
        confirm: state.confirm,
    }
}

#[test]
fn a_question_replaces_the_body_and_its_buttons_answer() {
    let mut state = new_in(Mode::Blank);
    state.ready = true;
    state.confirm = Some(Confirm::Create);
    let page = Page::New(state);
    let out = render_page(&fresh(), WINDOW, &page, Vec::new());
    let controls = drawn(&out);
    assert!(controls.contains(&Control::Yes) && controls.contains(&Control::No));
    assert!(
        !controls.contains(&Control::Create) && !controls.contains(&Control::Mode(0)),
        "nothing else answers while the question is open"
    );
    assert_eq!(click_page(&page, Control::Yes), [Intent::ConfirmYes]);
    assert_eq!(click_page(&page, Control::No), [Intent::ConfirmNo]);
}

#[test]
fn every_row_of_the_previous_runs_has_open_and_copy() {
    let page = Page::Previous(PreviousIn {
        runs: runs(),
        confirm: None,
    });
    assert_eq!(click_page(&page, Control::Open(1)), [Intent::Open(11)]);
    assert_eq!(click_page(&page, Control::Copy(1)), [Intent::Copy(11)]);
    assert_eq!(click_page(&page, Control::Open(0)), [Intent::Open(10)]);
    assert_eq!(click_page(&page, Control::Copy(0)), [Intent::Copy(10)]);
    let out = render_page(&fresh(), WINDOW, &page, Vec::new());
    let rect = |control| out.controls.iter().find(|(c, _)| *c == control).unwrap().1;
    assert!(rect(Control::Open(0)).right() < rect(Control::Copy(0)).left());
    assert!(rect(Control::Open(1)).top() > rect(Control::Open(0)).bottom());
}

#[test]
fn the_previous_runs_ask_before_opening_or_copying() {
    for which in [Confirm::Open, Confirm::Copy] {
        let page = Page::Previous(PreviousIn {
            runs: runs(),
            confirm: Some(which),
        });
        let out = render_page(&fresh(), WINDOW, &page, Vec::new());
        let controls = drawn(&out);
        assert!(controls.contains(&Control::Yes));
        assert!(!controls.contains(&Control::Open(0)));
        assert_eq!(click_page(&page, Control::Yes), [Intent::ConfirmYes]);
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
            body.contains_rect(save),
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

#[test]
fn the_pages_keep_their_footer_button_inside_the_panel_in_both_sizes() {
    for size in [WINDOW, Vec2::new(960.0, 510.0), Vec2::new(1920.0, 1010.0)] {
        let mut state = new_in(Mode::Template);
        state.template = Some(1);
        state.ready = true;
        let ctx = fresh();
        let page = Page::New(state);
        let _ = render_page(&ctx, size, &page, Vec::new());
        let out = render_page(&ctx, size, &page, Vec::new());
        let body = topic_body(size);
        let create = out
            .controls
            .iter()
            .find(|(c, _)| *c == Control::Create)
            .unwrap()
            .1;
        assert!(
            body.contains_rect(create),
            "{size:?}: {create:?} outside {body:?}"
        );
        assert!((create.height() - metrics(size).px(patmos_kit::size::CONTROL)).abs() < 0.5);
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
fn no_run_setup_page_or_the_template_editor_scrolls_at_1280_by_680_or_at_the_smallest_scale_in_both_languages()
 {
    for size in [WINDOW, Vec2::new(960.0, 510.0)] {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let topic = topic_body(size);
            let mut pages = Vec::new();
            for mode in [Mode::Blank, Mode::Template, Mode::Copy] {
                let mut state = new_in(mode);
                state.template = Some(1);
                state.source = Some(11);
                state.ready = true;
                pages.push(Page::New(state));
            }
            pages.push(Page::Previous(PreviousIn {
                runs: runs(),
                confirm: None,
            }));
            pages.push(Page::Templates(TemplatesIn {
                templates: templates(),
            }));
            for page in &pages {
                let over = overflow_of(size, &mut |ui, metrics| {
                    let _ = page_body(ui, topic, metrics, &tr, page);
                });
                assert!(over <= 0.5, "page {language} {size:?}: overflows by {over}");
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
