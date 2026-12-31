//! The song open in the centre of the new interface: what the view is given and what its intents
//! do.

use eframe::egui;
use patmos_core::{Command, Position, Song, Step};

use super::{Action, PatmosApp, auto_mode::format_slide_duration, view};
use crate::operator;
use crate::session::{PreviewSlide, preview_of_detour, preview_of_row};

/// The card the grid draws selected.
///
/// With the switch off, that is the preview row. With the switch on, the live row wins and a
/// preview row shows only while nothing is on air, so the next Enter can send it.
pub(in crate::app) fn chosen_row(
    preview_mode: bool,
    live: Option<usize>,
    preview: Option<usize>,
) -> Option<usize> {
    if preview_mode {
        preview
    } else {
        live.or(preview)
    }
}

/// Everything the song view shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct SongCentreData {
    title: String,
    cards: Vec<view::SongCard>,
    chosen: Option<usize>,
    edit: Option<(usize, String, bool)>,
    search: String,
    find: Option<bool>,
    found: Option<usize>,
    sections: Vec<view::SongSection>,
    quick: bool,
    song: Song,
    arrangement: Vec<Step>,
    current: Option<usize>,
    current_step: Option<usize>,
    detour: bool,
    chips: Vec<view::SongChip>,
    models: Vec<view::SongModel>,
    model: Option<i64>,
    projection: bool,
}

impl SongCentreData {
    pub(in crate::app) fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    pub(in crate::app) fn state(&self) -> view::SongIn<'_> {
        view::SongIn {
            title: &self.title,
            cards: &self.cards,
            chosen: self.chosen,
            edit: self.edit.as_ref().map(|(row, text, focus)| view::SongEdit {
                row: *row,
                text,
                focus: *focus,
            }),
            search: &self.search,
            find: self.find,
            found: self.found,
            sections: &self.sections,
            quick: self.quick,
            models: &self.models,
            model: self.model,
            graph: Some(view::SongGraph {
                song: &self.song,
                arrangement: &self.arrangement,
                current: self.current,
                current_step: self.current_step,
                detour: self.detour,
                chips: &self.chips,
            }),
            projection: self.projection,
        }
    }
}

fn chip_label(song: &Song, step: Step) -> String {
    match step {
        Step::Section(index) => song
            .sections
            .get(index)
            .map(|section| section.label.clone())
            .unwrap_or_else(|| "?".to_owned()),
        Step::Instrumental => operator::INSTRUMENTAL_CHIP.to_owned(),
    }
}

impl PatmosApp {
    /// The song in the centre, when the selection is one. `position` is the live position.
    pub(in crate::app) fn song_centre_data(
        &self,
        position: Option<Position>,
    ) -> Option<SongCentreData> {
        if !matches!(self.centre_open(), view::OpenItem::Song) {
            return None;
        }
        let shown = self.shown.as_ref()?;
        let on_air = self.selection_is_live();
        let live_row = match position {
            Some(Position::Row(index)) if on_air => Some(index),
            _ => None,
        };
        let next_row = if on_air { self.next_song_row() } else { None };
        // Frozen, the amber stays on the wall's slide and the live one waits, outlined.
        let frozen = self.frozen_mark.is_some();
        let amber = if frozen { self.held_row() } else { live_row };
        let cards = shown
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let section = row.section.and_then(|at| shown.song.sections.get(at));
                let note = section.and_then(patmos_core::Section::note_text);
                let heading = match (row.section, section) {
                    // A note without a name of its own is headed "Nota".
                    (_, Some(section)) if note.is_some() && section.name.is_empty() => {
                        self.tr.t("song-slide-note-heading")
                    }
                    (Some(at), Some(section)) => operator::section_name(&self.tr, at, section),
                    _ => self.tr.t("instrumental"),
                };
                view::SongCard {
                    heading,
                    note: note.is_some(),
                    text: note.unwrap_or_else(|| row.text.clone()),
                    timing: self
                        .shown_timing
                        .duration(row)
                        .map(|ms| format_slide_duration(&self.tr, ms)),
                    live: amber == Some(index),
                    waiting: frozen && live_row == Some(index) && amber != Some(index),
                    next: next_row == Some(index),
                }
            })
            .collect();
        let preview = self.preview.as_ref().and_then(|slide| slide.row);
        let chosen = chosen_row(self.preview_mode, live_row, preview);
        let (current, detour) = match position {
            Some(Position::Row(index)) if on_air => {
                (shown.rows.get(index).and_then(|row| row.section), false)
            }
            Some(Position::Detour { section, .. }) if on_air => (Some(section), true),
            _ => (None, false),
        };
        let max_lines = self.selection_max_lines();
        let sections = shown
            .song
            .sections
            .iter()
            .enumerate()
            .filter(|(at, _)| preview_of_detour(&shown.song, *at, max_lines).is_some())
            .map(|(at, section)| view::SongSection {
                section: at,
                name: operator::section_name(&self.tr, at, section),
                current: current == Some(at),
            })
            .collect();
        let current_step = live_row.and_then(|index| shown.rows.get(index).map(|row| row.step));
        let chips = shown
            .arrangement
            .iter()
            .enumerate()
            .map(|(step, entry)| view::SongChip {
                label: chip_label(&shown.song, *entry),
                current: current_step == Some(step),
            })
            .collect();
        Some(SongCentreData {
            title: shown.song.title.clone(),
            cards,
            chosen,
            edit: self
                .slide_edit
                .as_ref()
                .map(|edit| (edit.row, edit.text.clone(), edit.focus)),
            search: self.slide_search.clone(),
            find: self.slide_find_open().then_some(self.slide_find_focus),
            found: self.slide_found.filter(|_| self.slide_find_open()),
            sections,
            quick: !self.preview_mode,
            song: shown.song.clone(),
            arrangement: shown.arrangement.clone(),
            current,
            current_step: if detour { None } else { current_step },
            detour,
            chips,
            models: self
                .templates
                .models()
                .into_iter()
                .map(|(id, name)| view::SongModel { id: id.0, name })
                .collect(),
            model: self.song_model.map(|id| id.0).filter(|id| {
                self.templates
                    .models()
                    .iter()
                    .any(|(known, _)| known.0 == *id)
            }),
            projection: self.church_sees_output(),
        })
    }

    /// Enter on the open centre: a song card, a deck image, or an announcement card.
    pub(in crate::app) fn enter_centre(&mut self, ctx: &egui::Context) {
        if self.bg_expanded {
            return;
        }
        self.enter_on_song(ctx);
        self.enter_on_deck(ctx);
        self.enter_on_card(ctx);
    }

    /// Enter on the song grid. Nothing selected picks the card after the live one, or the
    /// first, and does not go on air. A selected card goes through [`view::on_air`].
    pub(in crate::app) fn enter_on_song(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() || self.slide_edit.is_some() {
            return;
        }
        if !matches!(self.centre_open(), view::OpenItem::Song) {
            return;
        }
        let count = self
            .shown
            .as_ref()
            .map(|shown| shown.rows.len())
            .unwrap_or(0);
        if count == 0 {
            return;
        }
        let live = self.song_live_row();
        let preview = self.preview.as_ref().and_then(|slide| slide.row);
        match chosen_row(self.preview_mode, live, preview) {
            None => {
                if let Some(index) = view::after_live(live, count) {
                    self.preview_row(index);
                }
            }
            Some(index) => match view::on_air(
                view::Gesture::Enter,
                !self.preview_mode,
                live == Some(index),
            ) {
                Some(view::Act::GoLive) => self.activate_row(index, true, ctx),
                Some(view::Act::Select) => self.preview_row(index),
                None => {}
            },
        }
    }

    /// The card Próximo shows. `None` at the end, and while a section off its turn has more slides.
    fn next_song_row(&self) -> Option<usize> {
        super::shared::with_shared(&self.shared, |shared| match shared.live.as_ref()? {
            super::live::Live::Song(playback) => match playback.next_position()? {
                Position::Row(index) => Some(index),
                Position::Detour { .. } => None,
            },
            _ => None,
        })
    }

    /// The slide search is open: it belongs to the item it was opened on.
    pub(in crate::app) fn slide_find_open(&self) -> bool {
        self.slide_find.is_some()
            && self.slide_find == self.selection
            && matches!(self.centre_open(), view::OpenItem::Song)
    }

    /// Ctrl/Cmd+F, or the button in the centre's header.
    pub(in crate::app) fn open_slide_find(&mut self) {
        if !matches!(self.centre_open(), view::OpenItem::Song) || self.recording.is_some() {
            return;
        }
        if !self.slide_find_open() {
            self.slide_search.clear();
            self.slide_found = None;
        }
        self.slide_find = self.selection;
        self.slide_find_focus = true;
    }

    /// The slide search on `line` of the open song, at its first slide. The keyboard stays with
    /// the arrows, and no slide is chosen.
    pub(in crate::app) fn find_line_in_slides(&mut self, line: &str) {
        let wanted = patmos_library::normalise(line);
        let slide = self.shown.as_ref().and_then(|shown| {
            shown
                .rows
                .iter()
                .position(|row| patmos_library::normalise(&row.text).contains(&wanted))
        });
        if slide.is_none() {
            return;
        }
        self.open_slide_find();
        self.slide_find_focus = false;
        self.slide_search = line.to_owned();
        self.slide_found = slide;
    }

    pub(in crate::app) fn close_slide_find(&mut self) {
        self.slide_find = None;
        self.slide_find_focus = false;
        self.slide_found = None;
        self.slide_search.clear();
    }

    /// The live arrangement row, when this song is on air. A detour is not a card.
    fn song_live_row(&self) -> Option<usize> {
        if !self.selection_is_live() {
            return None;
        }
        super::shared::with_shared(&self.shared, |shared| {
            let super::live::Live::Song(playback) = shared.live.as_ref()? else {
                return None;
            };
            match playback.position() {
                Position::Row(index) => Some(index),
                Position::Detour { .. } => None,
            }
        })
    }

    /// What the song view asked for. Clicks become the same [`Action`]s the old list sent.
    pub(in crate::app) fn apply_song_intents(
        &mut self,
        intents: Vec<view::SongIntent>,
        actions: &mut Vec<Action>,
    ) {
        for intent in intents {
            match intent {
                view::SongIntent::Slide { index, double } => {
                    // The search goes on from the slide that was clicked.
                    self.slide_found = None;
                    let gesture = if double {
                        view::Gesture::DoubleClick
                    } else {
                        view::Gesture::Click
                    };
                    let live = self.song_live_row() == Some(index);
                    match view::on_air(gesture, !self.preview_mode, live) {
                        Some(view::Act::GoLive) => {
                            actions.push(Action::Row {
                                index,
                                double: true,
                            });
                        }
                        Some(view::Act::Select) => {
                            actions.push(Action::Row {
                                index,
                                double: false,
                            });
                        }
                        None => {}
                    }
                }
                view::SongIntent::BeginEdit(index) => {
                    actions.push(Action::BeginSlideEdit { index });
                }
                view::SongIntent::EditText(text) => {
                    if let Some(edit) = self.slide_edit.as_mut() {
                        edit.text = text;
                    }
                }
                view::SongIntent::EditFocused => {
                    if let Some(edit) = self.slide_edit.as_mut() {
                        edit.focus = false;
                    }
                }
                view::SongIntent::Save => {
                    // An empty text changes nothing: the box just closes.
                    if self
                        .slide_edit
                        .as_ref()
                        .is_some_and(|edit| edit.text.trim().is_empty())
                    {
                        self.slide_edit = None;
                    } else {
                        actions.push(Action::SaveSlideEdit);
                    }
                }
                view::SongIntent::Cancel => actions.push(Action::CancelSlideEdit),
                view::SongIntent::Search(text) => self.slide_search = text,
                view::SongIntent::Found(slide) => self.slide_found = slide,
                view::SongIntent::Find(true) => self.open_slide_find(),
                view::SongIntent::Find(false) => self.close_slide_find(),
                view::SongIntent::FindFocused => self.slide_find_focus = false,
                // On air the button is its number key. Otherwise it goes to the section as a
                // click on its first slide would.
                view::SongIntent::Section(section) if self.selection_is_live() => {
                    actions.push(Action::Command(Command::GoToSection(section)));
                }
                view::SongIntent::Section(section) => actions.push(Action::Node {
                    section,
                    double: false,
                }),
                view::SongIntent::Node { section, double } => {
                    actions.push(Action::Node { section, double });
                }
                view::SongIntent::Chip { step, double } => {
                    actions.push(Action::Chip { step, double });
                }
                view::SongIntent::Record => actions.push(Action::OpenRecording),
                view::SongIntent::EditArrangement => actions.push(Action::EditArrangement),
                view::SongIntent::Rename => self.begin_song_rename(),
                view::SongIntent::Model(model) => {
                    if let Some(song) = self.selected_song_id() {
                        actions.push(Action::SetSongTemplate {
                            song,
                            template: model.map(patmos_library::TemplateId),
                        });
                    }
                }
            }
        }
    }

    /// The slide a preview picture shows: the previewed one in Normal, the chosen row in Rápido.
    fn song_picture_slide(&self, row: Option<usize>) -> Option<PreviewSlide> {
        match row {
            Some(row) => self
                .shown
                .as_ref()
                .and_then(|shown| preview_of_row(&shown.rows, row)),
            None => None,
        }
    }

    /// Paints the preview of the open song and its two thumbnails where the view left room.
    pub(in crate::app) fn paint_song_pictures(
        &self,
        ui: &mut egui::Ui,
        pictures: view::SongPictures,
        chosen: Option<usize>,
    ) {
        if let Some(rect) = pictures.main {
            let slide = if self.preview_mode {
                self.preview.clone()
            } else {
                self.song_picture_slide(chosen)
            };
            let empty = self.tr.t("song-preview-empty");
            self.paint_slide_at(ui, rect, slide.as_ref(), Some(&empty));
        }
        for (rect, row) in [pictures.prev, pictures.next].into_iter().flatten() {
            let slide = self.song_picture_slide(Some(row));
            self.paint_slide_at(ui, rect, slide.as_ref(), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui;
    use patmos_core::{Section, Song, Step};

    use super::super::tests::app_on;
    use super::super::{Action, PatmosApp, lock_library, view};

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|line| (*line).to_owned()).collect()
    }

    /// Verse, a note, chorus, and the verse again: rows 0 and 3 are the same part.
    fn song() -> Song {
        Song {
            title: "Graça".to_owned(),
            artist: "Israel".to_owned(),
            key: String::new(),
            extra: Vec::new(),
            slide_rule: Default::default(),
            sections: vec![
                Section {
                    label: "V".to_owned(),
                    name: "Verso".to_owned(),
                    lines: lines(&["Graça que me alcançou", "e me levantou"]),
                },
                Section {
                    label: "N".to_owned(),
                    name: String::new(),
                    lines: lines(&["// todos cantam", "// sem violão"]),
                },
                Section {
                    label: "C".to_owned(),
                    name: "Refrão".to_owned(),
                    lines: lines(&["Santo é o Senhor"]),
                },
            ],
            arrangement: vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(2),
                Step::Section(0),
            ],
        }
    }

    fn app_with_song() -> PatmosApp {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library =
            patmos_library::Library::open(&dir.path().join("patmos.db")).expect("library");
        library.add_song(&song()).expect("song");
        let (mut app, _) = app_on(library);
        let id = lock_library(&app.library).summaries().expect("songs")[0].id;
        let item = lock_library(&app.library)
            .add_item(app.event.id, id)
            .expect("item");
        app.reload_items().expect("items");
        app.select_item(item);
        // The temp directory goes with `dir`; the open library keeps its file until dropped.
        std::mem::forget(dir);
        app
    }

    fn texts(app: &PatmosApp) -> Vec<String> {
        app.song_centre_data(None)
            .expect("a song is open")
            .state()
            .cards
            .iter()
            .map(|card| card.text.clone())
            .collect()
    }

    fn apply(app: &mut PatmosApp, ctx: &egui::Context, intents: Vec<view::SongIntent>) {
        let mut actions = Vec::new();
        app.apply_song_intents(intents, &mut actions);
        for action in actions {
            app.apply_actions(vec![action], ctx);
        }
    }

    #[test]
    fn the_cards_follow_the_arrangement_with_notes_headings_and_the_chosen_slide() {
        let mut app = app_with_song();
        app.toggle_preview();
        let data = app.song_centre_data(None).expect("a song is open");
        let state = data.state();
        assert_eq!(state.cards.len(), 4, "a repeated part appears again");
        assert_eq!(state.cards[0].heading, "Verso");
        assert_eq!(state.cards[0].text, "Graça que me alcançou\ne me levantou");
        assert!(state.cards[1].note);
        assert_eq!(state.cards[1].text, "todos cantam\nsem violão");
        assert_eq!(state.cards[3].text, state.cards[0].text);
        assert_eq!(state.chosen, None);
        assert!(!state.quick, "Normal is the saved preview mode");
        assert!(state.graph.is_some());
        assert_eq!(state.graph.as_ref().map(|graph| graph.chips.len()), Some(4));
        // A click in Normal mode only previews: that slide is the chosen one.
        app.preview_row(2);
        let data = app.song_centre_data(None).expect("song");
        assert_eq!(data.state().chosen, Some(2));
        assert!(!data.state().cards[2].live);
    }

    #[test]
    fn a_note_is_never_projected() {
        let mut app = app_with_song();
        let rows = app.shown.as_ref().expect("shown").rows.clone();
        assert!(rows[1].section.is_some());
        assert!(
            rows[1].text.is_empty(),
            "the output text of a note is empty"
        );
        app.preview_row(1);
        let slide = app.preview.clone().expect("preview of the note");
        assert!(slide.text.is_empty(), "the preview carries no text either");
    }

    #[test]
    fn the_pencil_edit_saves_cancels_and_a_repeated_part_changes_everywhere() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(0)]);
        assert_eq!(
            app.slide_edit.as_ref().map(|edit| edit.text.clone()),
            Some("Graça que me alcançou\ne me levantou".to_owned())
        );
        // Nothing changes until Atualizar; Cancelar drops the draft.
        apply(
            &mut app,
            &ctx,
            vec![
                view::SongIntent::EditText("Graça maior".to_owned()),
                view::SongIntent::Cancel,
            ],
        );
        assert!(app.slide_edit.is_none());
        assert_eq!(texts(&app)[0], "Graça que me alcançou\ne me levantou");
        // Atualizar writes it, and the part sung again shows the new text.
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(0)]);
        apply(
            &mut app,
            &ctx,
            vec![
                view::SongIntent::EditText("Graça maior".to_owned()),
                view::SongIntent::Save,
            ],
        );
        assert!(app.slide_edit.is_none());
        let after = texts(&app);
        assert_eq!(after[0], "Graça maior");
        assert_eq!(after[3], "Graça maior", "the repeat changes too");
        assert_eq!(after[2], "Santo é o Senhor");
    }

    #[test]
    fn an_empty_text_changes_nothing() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        let before = texts(&app);
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(2)]);
        apply(
            &mut app,
            &ctx,
            vec![
                view::SongIntent::EditText("  \n ".to_owned()),
                view::SongIntent::Save,
            ],
        );
        assert!(app.slide_edit.is_none(), "the box closes");
        assert_eq!(texts(&app), before, "and no slide was removed");
    }

    #[test]
    fn a_note_is_edited_as_its_text_and_stays_a_note() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(1)]);
        assert_eq!(
            app.slide_edit.as_ref().map(|edit| edit.text.clone()),
            Some("todos cantam\nsem violão".to_owned())
        );
        apply(
            &mut app,
            &ctx,
            vec![
                view::SongIntent::EditText("só baixo".to_owned()),
                view::SongIntent::Save,
            ],
        );
        let data = app.song_centre_data(None).expect("song");
        let state = data.state();
        assert!(state.cards[1].note, "still a note");
        assert_eq!(state.cards[1].text, "só baixo");
        assert!(
            app.shown.as_ref().expect("shown").rows[1].text.is_empty(),
            "and still never projected"
        );
    }

    #[test]
    fn the_draft_is_dropped_when_the_song_changes_underneath() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(0)]);
        assert!(app.slide_edit.is_some());
        // Opening the same song unchanged keeps the draft.
        let item = app.selection_item().expect("selected item");
        app.select_item(item);
        assert!(app.slide_edit.is_some());
        // The library changing the open song underneath drops it.
        let id = app.selected_song_id().expect("song");
        let mut changed = song();
        changed.sections[2].lines = lines(&["Santo, Santo"]);
        lock_library(&app.library)
            .update_song_at(id, None, &changed, true)
            .expect("update");
        app.reload_after_library_write(&ctx, id);
        assert!(app.slide_edit.is_none());
    }

    fn stored(app: &PatmosApp, id: patmos_library::SongId) -> Song {
        lock_library(&app.library).get_song(id).expect("song")
    }

    /// Starts typing over the slide at `index`.
    fn type_over(app: &mut PatmosApp, ctx: &egui::Context, index: usize, text: &str) {
        apply(app, ctx, vec![view::SongIntent::BeginEdit(index)]);
        apply(app, ctx, vec![view::SongIntent::EditText(text.to_owned())]);
    }

    fn select(app: &mut PatmosApp, ctx: &egui::Context, id: patmos_library::ItemId) {
        app.apply_actions(vec![Action::SelectItem { id, double: false }], ctx);
    }

    fn second_song(app: &mut PatmosApp) -> patmos_library::ItemId {
        let mut other = song();
        other.title = "Outra".to_owned();
        let id = lock_library(&app.library).add_song(&other).expect("song");
        let item = lock_library(&app.library)
            .add_item(app.event.id, id)
            .expect("item");
        app.reload_items().expect("items");
        item
    }

    #[test]
    fn choosing_another_item_saves_the_text_being_typed() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        let first = app.selection_item().expect("selected");
        let id = app.selected_song_id().expect("song");
        let other = second_song(&mut app);
        type_over(&mut app, &ctx, 2, "Santo, Santo");
        // The same item again: the box stays as it is.
        select(&mut app, &ctx, first);
        assert_eq!(
            app.slide_edit.as_ref().map(|edit| edit.text.as_str()),
            Some("Santo, Santo")
        );
        select(&mut app, &ctx, other);
        assert!(app.slide_edit.is_none());
        assert_eq!(app.selection_item(), Some(other));
        assert_eq!(stored(&app, id).sections[2].lines, lines(&["Santo, Santo"]));
    }

    #[test]
    fn leaving_an_unchanged_edit_writes_nothing() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        let id = app.selected_song_id().expect("song");
        let before = stored(&app, id);
        let other = second_song(&mut app);
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(0)]);
        select(&mut app, &ctx, other);
        assert!(app.slide_edit.is_none());
        assert_eq!(stored(&app, id), before);
        assert!(!app.unsynced_of(id), "nothing was written");
    }

    #[test]
    fn another_pencil_saves_the_first_edit_and_the_same_pencil_keeps_it() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        // Three lines become two slides: the slides after them move down by one.
        type_over(&mut app, &ctx, 0, "um\ndois\ntrês");
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(0)]);
        assert_eq!(
            app.slide_edit.as_ref().map(|edit| edit.text.as_str()),
            Some("um\ndois\ntrês")
        );
        apply(&mut app, &ctx, vec![view::SongIntent::BeginEdit(2)]);
        let edit = app.slide_edit.as_ref().expect("the second pencil opened");
        assert_eq!(edit.text, "Santo é o Senhor", "on the slide clicked");
        let id = app.selected_song_id().expect("song");
        assert!(
            stored(&app, id).sections[0]
                .lines
                .contains(&"três".to_owned())
        );
    }

    #[test]
    fn another_slide_put_on_air_saves_the_edit_and_shows_the_slide_clicked() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        if app.preview_mode {
            app.toggle_preview();
        }
        let item = app.selection_item().expect("selected");
        app.go_live(item, 0, &ctx);
        type_over(&mut app, &ctx, 0, "um\ndois\ntrês");
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Slide {
                index: 2,
                double: true,
            }],
        );
        assert!(app.slide_edit.is_none());
        let row = app.song_live_row().expect("on air");
        assert_eq!(
            app.shown.as_ref().expect("shown").rows[row].text,
            "Santo é o Senhor"
        );
    }

    #[test]
    fn saving_on_the_way_out_changes_the_live_slide_only_when_it_is_that_text() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        let item = app.selection_item().expect("selected");
        let other = second_song(&mut app);
        let on_wall = |app: &PatmosApp| {
            super::super::shared::with_shared(&app.shared, |shared| {
                super::super::shared::current_output(shared)
            })
        };
        app.go_live(item, 0, &ctx);
        let before = on_wall(&app);
        type_over(&mut app, &ctx, 2, "Santo, Santo");
        select(&mut app, &ctx, other);
        assert_eq!(on_wall(&app), before, "another slide was edited");
        select(&mut app, &ctx, item);
        type_over(&mut app, &ctx, 0, "Graça maior");
        select(&mut app, &ctx, other);
        assert_ne!(on_wall(&app), before, "the live slide was edited");
    }

    #[test]
    fn an_edit_that_cannot_be_saved_stays_open_and_the_choice_is_not_followed() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        let item = app.selection_item().expect("selected");
        let id = app.selected_song_id().expect("song");
        let other = second_song(&mut app);
        type_over(&mut app, &ctx, 0, "Graça maior");
        lock_library(&app.library).delete_song(id).expect("deleted");
        select(&mut app, &ctx, other);
        assert_eq!(app.selection_item(), Some(item));
        assert_eq!(
            app.slide_edit.as_ref().map(|edit| edit.text.as_str()),
            Some("Graça maior")
        );
        assert!(app.notice.is_some());
    }

    #[test]
    fn a_click_selects_when_the_switch_is_off_and_goes_live_when_it_is_on() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.toggle_preview();
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Slide {
                index: 2,
                double: false,
            }],
        );
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(2));
        assert!(
            position(&app).is_none(),
            "a click with the switch off selects"
        );
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Slide {
                index: 2,
                double: true,
            }],
        );
        assert_eq!(position(&app), Some(patmos_core::Position::Row(2)));
        app.toggle_preview();
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Slide {
                index: 0,
                double: false,
            }],
        );
        assert_eq!(
            position(&app),
            Some(patmos_core::Position::Row(0)),
            "a click with the switch on goes live"
        );
        let mut again = Vec::new();
        app.apply_song_intents(
            vec![view::SongIntent::Slide {
                index: 0,
                double: true,
            }],
            &mut again,
        );
        assert!(
            again.is_empty(),
            "that card is live, so the double click does not go on air again"
        );
    }

    #[test]
    fn enter_with_nothing_selected_picks_the_card_after_the_live_one() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.toggle_preview();
        app.enter_on_song(&ctx);
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
        assert!(position(&app).is_none());
        let item = app.selection_item().expect("selected item");
        app.go_live(item, 1, &ctx);
        app.preview = None;
        app.enter_on_song(&ctx);
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(2));
        assert_eq!(position(&app), Some(patmos_core::Position::Row(1)));
        app.go_live(item, 3, &ctx);
        app.preview = None;
        app.enter_on_song(&ctx);
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
        assert_eq!(position(&app), Some(patmos_core::Position::Row(3)));
    }

    #[test]
    fn enter_on_a_selected_card_goes_live_unless_that_card_is_already_live() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.toggle_preview();
        app.preview_row(2);
        app.enter_on_song(&ctx);
        assert_eq!(position(&app), Some(patmos_core::Position::Row(2)));
        app.enter_on_song(&ctx);
        assert_eq!(position(&app), Some(patmos_core::Position::Row(2)));
    }

    #[test]
    fn enter_with_the_switch_on_selects_and_the_next_enter_goes_live() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.enter_on_song(&ctx);
        assert!(position(&app).is_none());
        assert_eq!(app.song_centre_data(None).expect("song").chosen(), Some(0));
        app.enter_on_song(&ctx);
        assert_eq!(position(&app), Some(patmos_core::Position::Row(0)));
    }

    #[test]
    fn enter_does_nothing_to_the_hidden_centre_while_fundos_is_expanded() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.toggle_preview();
        let item = app.selection_item().expect("selected item");
        app.go_live(item, 1, &ctx);
        app.preview = None;
        let live = position(&app);
        app.bg_expanded = true;
        app.enter_centre(&ctx);
        assert_eq!(
            position(&app),
            live,
            "Enter must not put a hidden slide on air"
        );
        assert!(
            app.preview.is_none(),
            "Enter must not pick a hidden card: {:?}",
            app.preview.as_ref().and_then(|slide| slide.row)
        );
    }

    #[test]
    fn the_search_word_is_kept() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Search("graca".to_owned())],
        );
        assert_eq!(
            app.song_centre_data(None).expect("song").state().search,
            "graca"
        );
    }

    #[test]
    fn the_buttons_of_the_title_area_ask_for_the_old_actions() {
        let mut app = app_with_song();
        let mut actions = Vec::new();
        app.apply_song_intents(
            vec![view::SongIntent::EditArrangement, view::SongIntent::Record],
            &mut actions,
        );
        assert!(matches!(actions[0], Action::EditArrangement));
        assert!(matches!(actions[1], Action::OpenRecording));
    }

    fn position(app: &PatmosApp) -> Option<patmos_core::Position> {
        super::super::shared::with_shared(&app.shared, |shared| {
            shared.live.as_ref().map(|live| live.position())
        })
    }

    #[test]
    fn a_node_click_previews_in_normal_and_goes_live_in_rapido_with_a_detour_at_the_end() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.toggle_preview();
        // Normal: the first click only previews the part's first row; nothing is on air.
        apply(
            &mut app,
            &ctx,
            vec![view::SongIntent::Node {
                section: 2,
                double: false,
            }],
        );
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(2));
        assert!(position(&app).is_none());
        // Switch on: the click goes live at the part's row, then to its next occurrence.
        app.toggle_preview();
        let node = |section| view::SongIntent::Node {
            section,
            double: false,
        };
        apply(&mut app, &ctx, vec![node(0)]);
        assert_eq!(position(&app), Some(patmos_core::Position::Row(0)));
        apply(&mut app, &ctx, vec![node(0)]);
        assert_eq!(position(&app), Some(patmos_core::Position::Row(3)));
        // Nothing later: a detour (K14), drawn on its node with no step on air.
        apply(&mut app, &ctx, vec![node(2)]);
        assert!(matches!(
            position(&app),
            Some(patmos_core::Position::Detour { section: 2, .. })
        ));
        let position = position(&app);
        let data = app.song_centre_data(position).expect("song");
        let graph = data.state().graph.expect("graph");
        assert!(graph.detour);
        assert_eq!(graph.current, Some(2));
        assert_eq!(graph.current_step, None);
    }
}
