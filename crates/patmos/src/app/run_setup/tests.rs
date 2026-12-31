use eframe::egui;
use patmos_core::Song;
use patmos_library::{EventId, Library, RunItem};

use super::super::tests::app_on;
use super::super::view::{EventTab, SetupEditorIntent, SetupIntent, SetupStart, Sheet, Topic};
use super::*;

fn event(id: i64, date: &str, name: &str) -> Event {
    Event {
        id: EventId(id),
        date: date.into(),
        time: String::new(),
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

fn at(date: &str, time: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(&format!("{date} {time}"), "%Y-%m-%d %H:%M").expect("when")
}

fn day(date: &str) -> NaiveDate {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("day")
}

fn templates() -> Vec<RunTemplate> {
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
    vec![one, two]
}

#[test]
fn the_list_splits_at_today_soonest_first_above_and_newest_first_below() {
    let mut late = event(1, "2026-12-27", "Noite");
    late.time = "18:00".into();
    let mut early = event(2, "2026-12-27", "Manhã");
    early.time = "09:00".into();
    let events = vec![
        late,
        early,
        event(3, "2026-12-31", "Virada"),
        event(4, "2026-12-20", "Passado"),
        event(5, "2026-12-13", "Antes"),
        event(6, "2026-12-30", ""),
    ];
    let (upcoming, past) = split_runs(&events, day("2026-12-27"));
    let names = |list: &[&Event]| list.iter().map(|e| e.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&upcoming), ["Manhã", "Noite", "Virada"]);
    assert_eq!(names(&past), ["Passado", "Antes"]);
}

#[test]
fn a_template_brings_its_first_time_its_next_day_and_its_name() {
    let tr = crate::i18n::Tr::new("pt-BR");
    let mut setup = RunSetup::default();
    let list = templates();
    let shown = setup.resolve(&tr, &list, &[], at("2026-12-16", "10:00"));
    assert_eq!(shown.start, SetupStart::Blank);
    assert_eq!(
        shown.times,
        ["09:00", "18:00", "19:30"],
        "every template's time"
    );
    assert_eq!((shown.chosen, shown.time()), (None, ""));
    assert_eq!(shown.day, day("2026-12-16"));
    setup.choose(&SetupIntent::Start(SetupStart::Template(1)), &shown);
    let shown = setup.resolve(&tr, &list, &[], at("2026-12-16", "20:00"));
    assert_eq!((shown.time(), shown.name.as_str()), ("19:30", "Oração"));
    assert_eq!(shown.day, day("2026-12-17"), "19:30 has passed today");
    assert!(shown.ready());
}

#[test]
fn what_the_operator_chose_stays_and_a_new_start_resets_the_day_and_time_only() {
    let tr = crate::i18n::Tr::new("pt-BR");
    let list = templates();
    let now = at("2026-12-16", "08:00");
    let mut setup = RunSetup::default();
    let shown = setup.resolve(&tr, &list, &[], now);
    setup.choose(&SetupIntent::Start(SetupStart::Template(2)), &shown);
    let shown = setup.resolve(&tr, &list, &[], now);
    setup.choose(&SetupIntent::Time("18:00".into()), &shown);
    setup.choose(&SetupIntent::Day(2), &shown);
    setup.choose(&SetupIntent::Name("Culto da família".into()), &shown);
    let shown = setup.resolve(&tr, &list, &[], now);
    assert_eq!(shown.time(), "18:00");
    assert_eq!(shown.day, day("2026-12-18"));
    assert_eq!(shown.name, "Culto da família");
    setup.choose(&SetupIntent::Start(SetupStart::Template(1)), &shown);
    let shown = setup.resolve(&tr, &list, &[], now);
    assert_eq!(shown.time(), "19:30");
    assert_eq!(shown.day, day("2026-12-16"));
    assert_eq!(shown.name, "Culto da família", "a typed name stays");
}

#[test]
fn other_takes_any_hh_mm_or_nothing_and_refuses_the_rest() {
    let tr = crate::i18n::Tr::new("pt-BR");
    let mut setup = RunSetup::default();
    let shown = setup.resolve(&tr, &[], &[], at("2026-12-16", "08:00"));
    for (text, ready, time) in [
        ("", true, ""),
        ("20:15", true, "20:15"),
        ("8h", false, "8h"),
    ] {
        setup.choose(&SetupIntent::Other(text.into()), &shown);
        let shown = setup.resolve(&tr, &[], &[], at("2026-12-16", "08:00"));
        assert_eq!((shown.ready(), shown.time()), (ready, time), "{text:?}");
    }
    setup.choose(&SetupIntent::Name("  ".into()), &shown);
    let shown = setup.resolve(&tr, &[], &[], at("2026-12-16", "08:00"));
    assert!(!shown.ready(), "a run order needs a name");
}

#[test]
fn a_copy_brings_its_source_time_and_name_and_a_gone_start_is_blank() {
    let tr = crate::i18n::Tr::new("pt-BR");
    let mut source = event(7, "2026-12-13", "Santa ceia");
    source.time = "18:00".into();
    let events = [source];
    let mut setup = RunSetup::default();
    let shown = setup.resolve(&tr, &[], &events, at("2026-12-16", "08:00"));
    setup.choose(&SetupIntent::Start(SetupStart::Copy(7)), &shown);
    let shown = setup.resolve(&tr, &[], &events, at("2026-12-16", "08:00"));
    assert_eq!(shown.start, SetupStart::Copy(7));
    assert_eq!((shown.time(), shown.name.as_str()), ("18:00", "Santa ceia"));
    let shown = setup.resolve(&tr, &[], &[], at("2026-12-16", "08:00"));
    assert_eq!(shown.start, SetupStart::Blank, "the source is gone");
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
        vec![
            SetupIntent::Start(SetupStart::Blank),
            SetupIntent::Other("20:00".into()),
            SetupIntent::Create,
        ],
    );
    assert_ne!(app.event.id, before);
    assert!(
        !is_free(&app.event),
        "a made run order is never the free one"
    );
    assert_eq!(app.event.date, session::iso_date(Local::now().date_naive()));
    assert_eq!(app.event.time, "20:00");
    assert!(app.items.is_empty());
    assert_eq!(event_count(&app), 2);
    assert!(
        app.floating.topic().is_none(),
        "the panel closes on the new run order"
    );
}

#[test]
fn a_template_makes_its_sections_checklist_name_time_and_link() {
    let (mut app, ctx, _) = fixture();
    let id = template(&mut app);
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Start(SetupStart::Template(id.0)),
            SetupIntent::Time("18:00".into()),
            SetupIntent::Day(1),
            SetupIntent::Create,
        ],
    );
    assert_eq!(app.event.name, "Culto de domingo");
    assert_eq!(app.event.time, "18:00");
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
fn a_copy_takes_the_rows_and_unticks_the_checks() {
    let (mut app, ctx, _) = fixture();
    let source = app.event.id;
    app.floating.open_topic(Topic::Event(EventTab::New));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::Start(SetupStart::Copy(source.0)),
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
    assert_eq!(event_count(&app), 2);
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
fn creating_or_opening_while_live_asks_first_and_ends_it_on_yes() {
    type Make = fn(i64) -> SetupIntent;
    let cases: [(EventTab, Make); 2] = [
        (EventTab::New, |_| SetupIntent::Create),
        (EventTab::Open, SetupIntent::Open),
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
    apply(&mut app, &ctx, vec![SetupIntent::NewTemplate]);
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
        app.run_setup.start(),
        SetupStart::Blank,
        "nothing was chosen in the cards"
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
    apply(&mut app, &ctx, vec![SetupIntent::NewTemplate]);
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
    assert_eq!(app.run_setup.start(), SetupStart::Template(stored[0].id.0));
    let shown = app.new_run();
    assert_eq!(shown.time(), "20:00", "its time is already chosen");
    assert!(shown.ready());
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

#[test]
fn a_run_order_is_renamed_and_moved_in_the_form() {
    let (mut app, ctx, _) = fixture();
    let old = lock_library(&app.library)
        .create_event("2026-01-04", "Janeiro")
        .expect("old");
    app.floating.open_topic(Topic::Event(EventTab::Open));
    apply(
        &mut app,
        &ctx,
        vec![
            SetupIntent::EditRun {
                id: old.0,
                name: true,
            },
            SetupIntent::Name("Vigília".into()),
            SetupIntent::Day(1),
            SetupIntent::Other("20:00".into()),
            SetupIntent::SaveRun,
        ],
    );
    let saved = lock_library(&app.library).event(old).expect("saved");
    assert_eq!(
        (&*saved.name, &*saved.date, &*saved.time),
        ("Vigília", "2026-01-05", "20:00")
    );
    app.rename_open_run("Domingo de manhã");
    assert_eq!(app.event.name, "Domingo de manhã");
}

#[test]
fn a_deleted_run_order_comes_back_with_its_rows_and_the_song_stays() {
    let (mut app, ctx, item) = fixture();
    let open = app.event.id;
    let before = lock_library(&app.library)
        .capture_run(open)
        .expect("before");
    let events = event_count(&app);
    apply(&mut app, &ctx, vec![SetupIntent::DeleteRun(open.0)]);
    assert_ne!(app.event.id, open, "the free run order takes its place");
    assert!(
        lock_library(&app.library)
            .events()
            .expect("events")
            .iter()
            .all(|event| event.id != open)
    );
    assert_eq!(
        lock_library(&app.library).summaries().expect("songs").len(),
        1
    );
    app.undo_latest(&ctx);
    assert_eq!(app.event.id, open);
    assert_eq!(event_count(&app), events + 1, "and the free one stays");
    assert_eq!(
        lock_library(&app.library).capture_run(open).expect("after"),
        before
    );
    assert_eq!(app.items[0].id(), item);
}

#[test]
fn the_open_run_order_cannot_be_deleted_while_live() {
    let (mut app, ctx, item) = fixture();
    let open = app.event.id;
    app.live = Some(item);
    apply(&mut app, &ctx, vec![SetupIntent::DeleteRun(open.0)]);
    assert_eq!(app.event.id, open);
    assert!(
        lock_library(&app.library)
            .events()
            .expect("events")
            .iter()
            .any(|event| event.id == open)
    );
}

#[test]
fn copy_the_last_one_takes_the_newest_of_the_weekday() {
    let held = [
        event(1, "2026-11-22", "Domingo velho"),
        event(2, "2026-11-29", "Domingo"),
        event(3, "2026-12-02", "Quarta"),
        event(4, "2026-12-13", "Domingo que vem"),
    ];
    let of = |date: &str| last_of_weekday(&held, day(date)).map(|event| event.id.0);
    assert_eq!(of("2026-12-06"), Some(2), "not the one still to come");
    assert_eq!(of("2026-12-09"), Some(3));
    assert_eq!(of("2026-11-15"), Some(4), "else the newest of that weekday");
    assert_eq!(of("2026-12-11"), None);
}
