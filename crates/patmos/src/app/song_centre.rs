//! The song open in the centre of the new interface: what the view is given, what its intents
//! do, and the pictures of the preview.

use eframe::egui;
use patmos_core::{Position, Song, Step};

use super::{Action, PatmosApp, auto_mode::format_slide_duration, view};
use crate::operator;
use crate::session::{PreviewSlide, preview_of_row};

/// Gravar tempos opens the recording view in the centre.
const RECORDING_VIEW_WIRED: bool = true;

/// Everything the song view shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct SongCentreData {
    title: String,
    cards: Vec<view::SongCard>,
    chosen: Option<usize>,
    edit: Option<(usize, String, bool)>,
    search: String,
    quick: bool,
    can_record: bool,
    song: Song,
    arrangement: Vec<Step>,
    current: Option<usize>,
    current_step: Option<usize>,
    detour: bool,
    chips: Vec<view::SongChip>,
    models: Vec<view::SongModel>,
    model: Option<i64>,
    output_aspect: f32,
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
            quick: self.quick,
            record_wired: RECORDING_VIEW_WIRED,
            can_record: self.can_record,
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
            output_aspect: self.output_aspect,
        }
    }
}

/// The row Próximo shows: the one after the chosen row, if there is one.
pub(in crate::app) fn next_row(chosen: Option<usize>, rows: usize) -> Option<usize> {
    chosen.map(|row| row + 1).filter(|row| *row < rows)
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
                    live: live_row == Some(index),
                }
            })
            .collect();
        let chosen = if self.preview_mode {
            self.preview.as_ref().and_then(|slide| slide.row)
        } else {
            live_row
        };
        let (current, detour) = match position {
            Some(Position::Row(index)) if on_air => {
                (shown.rows.get(index).and_then(|row| row.section), false)
            }
            Some(Position::Detour { section, .. }) if on_air => (Some(section), true),
            _ => (None, false),
        };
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
            quick: !self.preview_mode,
            can_record: self.recording.is_none() && !shown.rows.is_empty(),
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
            output_aspect: self.output_aspect(),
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
                    actions.push(Action::Row { index, double });
                }
                view::SongIntent::GoLive(index) => actions.push(Action::Row {
                    index,
                    double: true,
                }),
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
                view::SongIntent::Quick(quick) => {
                    // Rápido is preview mode off.
                    if self.preview_mode == quick {
                        self.toggle_preview();
                    }
                }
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

    /// The slide Próximo paints: the row after `chosen`, or none on the last row.
    fn next_slide(&self, chosen: Option<usize>) -> Option<PreviewSlide> {
        let rows = self
            .shown
            .as_ref()
            .map(|shown| shown.rows.len())
            .unwrap_or(0);
        self.song_picture_slide(next_row(chosen, rows))
    }

    /// Próximo. No slide paints the empty picture in `rect`; the rectangle is not skipped.
    pub(in crate::app) fn paint_next_picture(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        chosen: Option<usize>,
    ) {
        let slide = self.next_slide(chosen);
        self.paint_slide_at(ui, rect, slide.as_ref(), None);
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
    fn next_row_is_the_one_after_the_chosen_row() {
        assert_eq!(super::next_row(Some(0), 4), Some(1));
        assert_eq!(super::next_row(Some(3), 4), None);
        assert_eq!(super::next_row(None, 4), None);
        assert_eq!(super::next_row(Some(0), 0), None);
    }

    #[test]
    fn the_next_slide_follows_the_chosen_row_and_is_empty_on_the_last() {
        let app = app_with_song();
        assert_eq!(app.next_slide(Some(1)), app.song_picture_slide(Some(2)));
        assert_eq!(app.next_slide(Some(3)), None);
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

    #[test]
    fn rapido_is_preview_mode_off_and_chooses_the_slide_on_air() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        apply(&mut app, &ctx, vec![view::SongIntent::Quick(false)]);
        assert!(app.preview_mode, "Normal is preview mode on");
        assert!(!app.song_centre_data(None).expect("song").state().quick);
        apply(&mut app, &ctx, vec![view::SongIntent::Quick(false)]);
        assert!(app.preview_mode, "choosing it again keeps it");
        apply(&mut app, &ctx, vec![view::SongIntent::Quick(true)]);
        assert!(!app.preview_mode);
        assert!(app.song_centre_data(None).expect("song").state().quick);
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
            vec![
                view::SongIntent::EditArrangement,
                view::SongIntent::Record,
                view::SongIntent::GoLive(2),
            ],
            &mut actions,
        );
        assert!(matches!(actions[0], Action::EditArrangement));
        assert!(matches!(actions[1], Action::OpenRecording));
        assert!(matches!(
            actions[2],
            Action::Row {
                index: 2,
                double: true
            }
        ));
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
        // Rapido: the click goes live at the part's row, then to its next occurrence.
        apply(&mut app, &ctx, vec![view::SongIntent::Quick(true)]);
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
