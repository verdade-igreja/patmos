use eframe::egui;
use patmos_core::Song;
use patmos_library::{EventId, Library, RunItem};

use super::super::tests::app_on;
use super::super::view::{EventTab, SetupEditorIntent, SetupIntent, SetupMode, Sheet, Topic};
use super::*;

fn event(id: i64, date: &str, name: &str) -> Event {
    Event {
        id: EventId(id),
        date: date.into(),
        name: name.into(),
    }
}

fn lines(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn a_time_is_two_digits_a_colon_and_two_digits() {
    for good in ["00:00", "09:00", "23:59", "12:30"] {
        assert!(valid_time(good), "{good}");
    }
    for bad in [
        "",
        "9:00",
        "09:0",
        "24:00",
        "12:60",
        "0900",
        "09-00",
        "ab:cd",
        "09:000",
        "٠٩:٠٠",
        " 9:00",
    ] {
        assert!(!valid_time(bad), "{bad:?}");
    }
}

#[test]
fn the_draft_needs_a_name_and_times_in_hh_mm_and_drops_empty_lines() {
    let mut draft = Draft {
        name: "  ".into(),
        ..Draft::default()
    };
    assert_eq!(draft.parts(), Err(DraftError::Name));
    draft.name = " Culto ".into();
    draft.sections = lines(&["Louvor", "  ", " Palavra "]);
    draft.checks = lines(&["", "Ligar"]);
    draft.times = lines(&["09:00", "9h"]);
    assert_eq!(draft.parts(), Err(DraftError::Time));
    draft.times = lines(&[" 18:00 ", "09:00"]);
    assert_eq!(
        draft.parts(),
        Ok(Parts {
            name: "Culto".into(),
            sections: lines(&["Louvor", "Palavra"]),
            times: lines(&["18:00", "09:00"]),
            checks: lines(&["Ligar"]),
        })
    );
    draft.times = lines(&[""]);
    assert_eq!(
        draft.parts(),
        Err(DraftError::Time),
        "an empty time row is not a time"
    );
}

#[test]
fn editing_a_draft_adds_moves_and_removes_lines() {
    let mut draft = Draft::default();
    edit_draft(&mut draft, SetupEditorIntent::Name("Culto".into()));
    for _ in 0..3 {
        edit_draft(&mut draft, SetupEditorIntent::AddSection);
    }
    for (index, name) in ["A", "B", "C"].into_iter().enumerate() {
        edit_draft(&mut draft, SetupEditorIntent::Section(index, name.into()));
    }
    use crate::app::view::SetupDirection::{Down, Up};
    edit_draft(&mut draft, SetupEditorIntent::MoveSection(0, Down));
    assert_eq!(draft.sections, lines(&["B", "A", "C"]));
    edit_draft(&mut draft, SetupEditorIntent::MoveSection(0, Up));
    edit_draft(&mut draft, SetupEditorIntent::MoveSection(2, Down));
    assert_eq!(draft.sections, lines(&["B", "A", "C"]), "the ends stay");
    edit_draft(&mut draft, SetupEditorIntent::RemoveSection(1));
    assert_eq!(draft.sections, lines(&["B", "C"]));
    edit_draft(&mut draft, SetupEditorIntent::RemoveSection(9));
    edit_draft(&mut draft, SetupEditorIntent::AddTime);
    assert_eq!(draft.times, lines(&["09:00"]));
    edit_draft(&mut draft, SetupEditorIntent::Time(0, "18:30".into()));
    edit_draft(&mut draft, SetupEditorIntent::AddCheck);
    edit_draft(&mut draft, SetupEditorIntent::Check(0, "Ligar".into()));
    assert_eq!(
        (draft.times.clone(), draft.checks.clone()),
        (lines(&["18:30"]), lines(&["Ligar"]))
    );
    edit_draft(&mut draft, SetupEditorIntent::RemoveTime(0));
    edit_draft(&mut draft, SetupEditorIntent::RemoveCheck(0));
    assert!(draft.times.is_empty() && draft.checks.is_empty());
}

#[test]
fn the_free_run_order_is_the_newest_one_with_no_name_and_is_not_history() {
    let events = vec![
        event(1, "2026-11-29", "Domingo, 29/11"),
        event(2, "2026-11-01", ""),
        event(3, "2026-11-20", "  "),
        event(4, "2026-11-22", "Domingo, 22/11"),
        event(5, "2026-11-29", "Culto da noite"),
    ];
    assert!(is_free(&events[1]) && is_free(&events[2]) && !is_free(&events[0]));
    assert_eq!(free_run_order(&events), Some(EventId(3)));
    assert_eq!(free_run_order(&events[..1]), None);
    let names: Vec<&str> = history(&events).iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        ["Culto da noite", "Domingo, 29/11", "Domingo, 22/11"],
        "newest first; same day, the later one first; free ones skipped"
    );
}

#[test]
fn a_mode_is_ready_only_with_what_it_needs() {
    let mut setup = RunSetup::default();
    assert!(setup.ready(), "blank needs nothing");
    setup.mode = SetupMode::Template;
    assert!(!setup.ready());
    setup.template = Some(RunTemplateId(1));
    assert!(!setup.ready(), "a template needs a time too");
    setup.time = Some("09:00".into());
    assert!(setup.ready());
    setup.mode = SetupMode::Copy;
    assert!(!setup.ready());
    setup.source = Some(EventId(1));
    assert!(setup.ready());
}

#[test]
fn choosing_a_template_with_one_time_chooses_the_time_and_one_with_two_asks() {
    let one = RunTemplate {
        id: RunTemplateId(1),
        name: "Oração".into(),
        sections: vec![],
        times: lines(&["19:30"]),
        checks: vec![],
    };
    let two = RunTemplate {
        id: RunTemplateId(2),
        times: lines(&["09:00", "18:00"]),
        name: "Domingo".into(),
        ..one.clone()
    };
    let list = [one, two];
    let mut setup = RunSetup::default();
    setup.choose(&SetupIntent::Template(1), &list);
    assert_eq!(setup.time(), Some("19:30"));
    setup.choose(&SetupIntent::Template(2), &list);
    assert_eq!(
        (setup.template(), setup.time()),
        (Some(RunTemplateId(2)), None)
    );
}

// ----- the application -----

fn fixture() -> (
    super::super::PatmosApp,
    egui::Context,
    patmos_library::ItemId,
) {
    let mut library = Library::open_in_memory().expect("library");
    let song = library
        .add_song(&Song::from_pasted("Graça", "Graça que me alcançou"))
        .expect("song");
    let event = library
        .create_event("2026-11-29", "Domingo, 29/11")
        .expect("event");
    let item = library.add_item(event, song).expect("item");
    library
        .add_event_check(event, "Ligar o projetor")
        .expect("check");
    let (app, _) = app_on(library);
    (app, egui::Context::default(), item)
}

fn template(app: &mut super::super::PatmosApp) -> RunTemplateId {
    lock_library(&app.library)
        .add_run_template(
            "Culto de domingo",
            &lines(&["Louvor", "Palavra"]),
            &lines(&["09:00", "18:00"]),
            &lines(&["Ligar o projetor", "Abrir a igreja"]),
        )
        .expect("template")
}

fn apply(app: &mut super::super::PatmosApp, ctx: &egui::Context, intents: Vec<SetupIntent>) {
    app.apply_setup_intents(intents, ctx);
}

fn event_count(app: &super::super::PatmosApp) -> usize {
    lock_library(&app.library).events().expect("events").len()
}

fn section_names(app: &super::super::PatmosApp) -> Vec<String> {
    app.items
        .iter()
        .filter_map(|item| match item {
            RunItem::Section(section) => Some(section.name.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn blank_makes_a_named_run_order_for_today_with_no_rows() {
    let (mut app, ctx, _) = fixture();
    app.floating.open_topic(Topic::Event(EventTab::New));
    let before = app.event.id;
    apply(
        &mut app,
        &ctx,
        vec![SetupIntent::Mode(SetupMode::Blank), SetupIntent::Create],
    );
    assert_ne!(app.event.id, before);
    assert!(
        !is_free(&app.event),
        "a made run order is never the free one"
    );
    assert_eq!(app.event.date, session::iso_date(Local::now().date_naive()));
    assert!(app.items.is_empty());
    assert_eq!(event_count(&app), 2);
    assert!(
        app.floating.topic().is_none(),
        "the panel closes on the new run order"
    );
}

#[test]
fn template_mode_makes_its_sections_checklist_name_and_link() {
    let (mut app, ctx, _) = fixture();
    let id = template(&mut app);
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Mode(SetupMode::Template),
            SetupIntent::Template(id.0),
        ],
    );
    assert!(!app.run_setup.ready(), "two times: one must be chosen");
    apply(&mut app, &ctx, vec![SetupIntent::Time("18:00".into())]);
    assert!(app.run_setup.ready());
    apply(&mut app, &ctx, vec![SetupIntent::Create]);
    assert_eq!(app.event.name, "Culto de domingo");
    assert_eq!(section_names(&app), ["Louvor", "Palavra"]);
    assert_eq!(app.run_template.as_deref(), Some("Culto de domingo"));
    let checks = lock_library(&app.library)
        .event_checks(app.event.id)
        .expect("checks");
    assert_eq!(
        checks
            .iter()
            .map(|c| (c.label.as_str(), c.done))
            .collect::<Vec<_>>(),
        [("Ligar o projetor", false), ("Abrir a igreja", false)]
    );
}

#[test]
fn copy_mode_and_the_previous_list_copy_rows_with_todays_date() {
    let (mut app, ctx, _) = fixture();
    let source = app.event.id;
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Mode(SetupMode::Copy),
            SetupIntent::Source(source.0),
            SetupIntent::Create,
        ],
    );
    assert_ne!(app.event.id, source);
    assert_eq!(app.event.name, "Domingo, 29/11");
    assert_eq!(app.event.date, session::iso_date(Local::now().date_naive()));
    assert_eq!(app.items.len(), 1, "the song row came along");
    let checks = lock_library(&app.library)
        .event_checks(app.event.id)
        .expect("checks");
    assert!(checks.iter().all(|check| !check.done));

    app.floating.open_topic(Topic::Event(EventTab::Open));
    let copied_from = app.event.id;
    apply(&mut app, &ctx, vec![SetupIntent::Copy(source.0)]);
    assert_ne!(app.event.id, copied_from);
    assert_eq!(app.items.len(), 1);
    assert_eq!(event_count(&app), 3);
}

#[test]
fn open_shows_a_past_run_order_as_it_is_without_copying() {
    let (mut app, ctx, _) = fixture();
    let old = lock_library(&app.library)
        .create_event("2026-01-04", "Janeiro")
        .expect("old");
    app.floating.open_topic(Topic::Event(EventTab::Open));
    apply(&mut app, &ctx, vec![SetupIntent::Open(old.0)]);
    assert_eq!(app.event.id, old);
    assert_eq!(event_count(&app), 2, "opening makes nothing");
    assert!(app.floating.topic().is_none());
}

#[test]
fn creating_opening_or_copying_while_live_asks_first_and_ends_it_on_yes() {
    type Make = fn(i64) -> SetupIntent;
    let cases: [(EventTab, Make); 3] = [
        (EventTab::New, |_| SetupIntent::Create),
        (EventTab::Open, SetupIntent::Open),
        (EventTab::Open, SetupIntent::Copy),
    ];
    for (tab, make) in cases {
        let (mut app, ctx, item) = fixture();
        let old = lock_library(&app.library)
            .create_event("2026-01-04", "Janeiro")
            .expect("old");
        app.live = Some(item);
        let here = app.event.id;
        let events = event_count(&app);
        app.floating.open_topic(Topic::Event(tab));
        apply(&mut app, &ctx, vec![make(old.0)]);
        assert!(app.run_setup.pending().is_some(), "{tab:?} asks");
        assert_eq!(app.event.id, here, "nothing changed yet");
        assert_eq!(event_count(&app), events);
        assert_eq!(app.live, Some(item), "still live");

        apply(&mut app, &ctx, vec![SetupIntent::ConfirmNo]);
        assert!(app.run_setup.pending().is_none());
        assert_eq!(
            (app.event.id, app.live),
            (here, Some(item)),
            "No keeps everything"
        );

        apply(&mut app, &ctx, vec![make(old.0), SetupIntent::ConfirmYes]);
        assert_ne!(app.event.id, here, "{tab:?} went ahead");
        assert_eq!(app.live, None, "what was live ended");
        assert!(app.run_setup.pending().is_none());
    }
}

#[test]
fn a_question_is_dropped_when_its_panel_closes() {
    let (mut app, ctx, item) = fixture();
    app.live = Some(item);
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(&mut app, &ctx, vec![SetupIntent::Create]);
    assert!(app.run_setup.pending().is_some());
    app.floating.close_top();
    app.sync_run_setup();
    assert!(app.run_setup.pending().is_none());
}

#[test]
fn save_as_template_fills_the_sheet_from_the_run_order_and_saving_links_it() {
    let (mut app, ctx, _) = fixture();
    {
        let mut library = lock_library(&app.library);
        library
            .add_section(app.event.id, "Louvor", None)
            .expect("section");
        library
            .add_section(app.event.id, "Palavra", None)
            .expect("section");
    }
    app.reload_items().expect("items");
    app.open_template_from_run();
    assert_eq!(app.floating.sheet(), Some(Sheet::RunTemplate));
    let editor = app.setup_editor().expect("the sheet has a draft");
    assert_eq!(editor.name, "Domingo, 29/11");
    assert_eq!(editor.sections, ["Louvor", "Palavra"]);
    assert_eq!(editor.checks, ["Ligar o projetor"]);
    assert!(editor.times.is_empty());
    assert!(editor.can_save);
    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Culto de domingo".into()),
            SetupEditorIntent::Save,
        ],
    );
    assert!(app.floating.sheet().is_none(), "saved: the sheet closes");
    assert!(app.run_setup.draft.is_none());
    assert_eq!(
        app.run_template.as_deref(),
        Some("Culto de domingo"),
        "the run order is linked"
    );
    let stored = lock_library(&app.library)
        .run_templates()
        .expect("templates");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].sections, ["Louvor", "Palavra"]);
    let _ = ctx;
}

fn apply_editor(app: &mut super::super::PatmosApp, intents: Vec<SetupEditorIntent>) {
    app.apply_editor_intents(intents);
}

#[test]
fn abandoning_the_sheet_keeps_nothing() {
    let (mut app, ctx, _) = fixture();
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Mode(SetupMode::Template),
            SetupIntent::NewTemplate,
        ],
    );
    assert_eq!(app.floating.sheet(), Some(Sheet::RunTemplate));
    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Rascunho".into()),
            SetupEditorIntent::AddSection,
            SetupEditorIntent::Section(0, "Louvor".into()),
        ],
    );
    assert!(app.run_setup.draft.is_some());
    // The red close, Esc and a click on the dimmed area all end in `close_top`.
    assert!(app.floating.close_top());
    app.sync_run_setup();
    assert!(app.run_setup.draft.is_none());
    assert!(
        lock_library(&app.library)
            .run_templates()
            .expect("templates")
            .is_empty()
    );
    assert_eq!(
        app.run_setup.template(),
        None,
        "nothing was chosen in the grid"
    );
    assert_eq!(
        app.floating.topic(),
        Some(Topic::Event(EventTab::New)),
        "the panel stays"
    );

    // Opening it again starts from a fresh draft.
    apply(&mut app, &ctx, vec![SetupIntent::NewTemplate]);
    assert_eq!(
        app.run_setup.draft.as_ref().map(|d| d.sections.len()),
        Some(0)
    );
}

#[test]
fn a_sheet_restored_without_a_draft_closes() {
    let (mut app, _, _) = fixture();
    app.floating.open_sheet(Sheet::RunTemplate);
    app.sync_run_setup();
    assert!(app.floating.sheet().is_none());
}

#[test]
fn a_template_saved_from_the_new_panel_is_chosen_there() {
    let (mut app, ctx, _) = fixture();
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Mode(SetupMode::Template),
            SetupIntent::NewTemplate,
        ],
    );
    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Culto de jovens".into()),
            SetupEditorIntent::AddTime,
            SetupEditorIntent::Time(0, "20:00".into()),
            SetupEditorIntent::Save,
        ],
    );
    assert!(app.floating.sheet().is_none());
    let stored = lock_library(&app.library)
        .run_templates()
        .expect("templates");
    assert_eq!(app.run_setup.template(), Some(stored[0].id));
    assert_eq!(
        app.run_setup.time(),
        Some("20:00"),
        "a single time is already chosen"
    );
    assert!(app.run_setup.ready());
}

#[test]
fn the_editor_refuses_a_missing_name_a_bad_time_and_a_taken_name() {
    let (mut app, ctx, _) = fixture();
    template(&mut app);
    app.floating.open_topic(Topic::Event(EventTab::Types));
    apply(&mut app, &ctx, vec![SetupIntent::NewTemplate]);

    apply_editor(&mut app, vec![SetupEditorIntent::Name("  ".into())]);
    assert!(!app.setup_editor().expect("editor").can_save);
    apply_editor(&mut app, vec![SetupEditorIntent::Save]);
    assert_eq!(
        app.setup_editor().expect("still open").error.as_deref(),
        Some("Dê um nome ao modelo.")
    );

    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Outro".into()),
            SetupEditorIntent::AddTime,
            SetupEditorIntent::Time(0, "9h".into()),
        ],
    );
    let editor = app.setup_editor().expect("editor");
    assert_eq!(editor.bad_times, [true]);
    assert!(!editor.can_save);
    apply_editor(&mut app, vec![SetupEditorIntent::Save]);
    assert!(app.setup_editor().expect("still open").error.is_some());
    assert_eq!(
        lock_library(&app.library).run_templates().expect("t").len(),
        1
    );

    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Time(0, "10:00".into()),
            SetupEditorIntent::Name("Culto de domingo".into()),
            SetupEditorIntent::Save,
        ],
    );
    assert_eq!(
        app.setup_editor().expect("still open").error.as_deref(),
        Some("Já existe um modelo com este nome."),
        "the draft stays so the name can change"
    );
    assert_eq!(
        lock_library(&app.library).run_templates().expect("t").len(),
        1
    );

    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Outro".into()),
            SetupEditorIntent::Save,
        ],
    );
    assert!(app.floating.sheet().is_none());
    assert_eq!(
        lock_library(&app.library).run_templates().expect("t").len(),
        2
    );
}

#[test]
fn editing_a_template_replaces_it_and_leaves_made_run_orders_alone() {
    let (mut app, ctx, _) = fixture();
    let id = template(&mut app);
    app.floating.open_topic(Topic::Event(EventTab::Types));
    apply(&mut app, &ctx, vec![SetupIntent::Edit(id.0)]);
    let editor = app.setup_editor().expect("editor");
    assert_eq!(editor.name, "Culto de domingo");
    assert_eq!(editor.times, ["09:00", "18:00"]);
    apply_editor(
        &mut app,
        vec![
            SetupEditorIntent::Name("Culto da manhã".into()),
            SetupEditorIntent::RemoveTime(1),
            SetupEditorIntent::Save,
        ],
    );
    let stored = lock_library(&app.library)
        .run_template(id)
        .expect("template");
    assert_eq!(
        (stored.name.as_str(), stored.times.clone()),
        ("Culto da manhã", lines(&["09:00"]))
    );
    assert_eq!(
        lock_library(&app.library).run_templates().expect("t").len(),
        1,
        "edited, not added"
    );
}

#[test]
fn closing_goes_to_the_newest_free_run_order_and_makes_one_when_there_is_none() {
    let (mut app, ctx, _) = fixture();
    assert!(!is_free(&app.event));
    let before = event_count(&app);
    app.go_free(&ctx);
    assert!(is_free(&app.event));
    assert_eq!(event_count(&app), before + 1);
    let free = app.event.id;
    // From a named one, the same free run order again: none is piled up.
    let named = lock_library(&app.library)
        .create_event("2026-12-01", "Culto")
        .expect("named");
    app.reload_events().expect("events");
    app.switch_event(named, &ctx);
    app.go_free(&ctx);
    assert_eq!(app.event.id, free);
    assert_eq!(event_count(&app), before + 2);
}
