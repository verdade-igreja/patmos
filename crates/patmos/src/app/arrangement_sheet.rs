//! The arrangement editor in the wide sheet of the new interface: what its view is
//! given and what its intents do. The draft, its validation and what a save writes are the old
//! modal's (`modals.rs`), so a song and a run-order item save the way they always did. The
//! drawing is `view/arrangement.rs`.

use super::modals::song_problem_text;
use super::view::{self, Sheet};
use super::{DraftTarget, PatmosApp};
use crate::arrangement::{ChipMove, chip_text, display_name, menu_label};
use eframe::egui;

/// Everything the sheet shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct ArrangementData {
    chips: Vec<String>,
    selected: Option<usize>,
    can_earlier: bool,
    can_later: bool,
    can_remove: bool,
    sections: Vec<view::ArrangementSection>,
    adding: bool,
    problem: Option<String>,
    is_item: bool,
}

impl ArrangementData {
    pub(in crate::app) fn state(&self) -> view::ArrangementState<'_> {
        view::ArrangementState {
            chips: &self.chips,
            selected: self.selected,
            can_earlier: self.can_earlier,
            can_later: self.can_later,
            can_remove: self.can_remove,
            sections: &self.sections,
            adding: self.adding,
            problem: self.problem.as_deref(),
            can_save: self.problem.is_none(),
            is_item: self.is_item,
        }
    }
}

impl PatmosApp {
    /// Keeps the draft and the sheet together: a draft only lives while its sheet is open, and a
    /// sheet restored at start-up without a draft closes.
    pub(in crate::app) fn sync_arrangement_sheet(&mut self) {
        if self.floating.sheet() == Some(Sheet::Arrangement) {
            if self.arrangement.is_none() {
                self.floating.close_sheet();
            }
        } else {
            self.arrangement = None;
        }
    }

    /// What the sheet shows, when it is open.
    pub(in crate::app) fn arrangement_data(&self) -> Option<ArrangementData> {
        if self.floating.sheet() != Some(Sheet::Arrangement) {
            return None;
        }
        let draft = self.arrangement.as_ref()?;
        let edit = &draft.edit;
        let song = edit.to_song(
            &draft.base.title,
            &draft.base.artist,
            &draft.base.key,
            &draft.base.extra,
        );
        Some(ArrangementData {
            chips: edit
                .steps
                .iter()
                .map(|step| chip_text(edit, *step))
                .collect(),
            selected: edit.selected,
            can_earlier: edit.selected.is_some_and(|index| index > 0),
            can_later: edit
                .selected
                .is_some_and(|index| index + 1 < edit.steps.len()),
            can_remove: edit.selected.is_some_and(|index| index < edit.steps.len()),
            sections: edit
                .sections
                .iter()
                .enumerate()
                .map(|(index, section)| view::ArrangementSection {
                    label: section.label.clone(),
                    name: section.name.clone(),
                    name_hint: display_name(&self.tr, index, ""),
                    first_line: section
                        .lines
                        .first()
                        .map(|line| patmos_core::plain(line))
                        .unwrap_or_default(),
                    menu: menu_label(&self.tr, index, section),
                })
                .collect(),
            adding: draft.adding,
            problem: song
                .validate()
                .err()
                .map(|error| song_problem_text(&self.tr, &error)),
            is_item: matches!(draft.target, DraftTarget::Item { .. }),
        })
    }

    /// Applies what the sheet asked for. "Salvar" and "Restaurar" write like the old modal; the
    /// sheet closes when the draft is gone, which is when the write went through.
    pub(in crate::app) fn apply_arrangement_intents(
        &mut self,
        intents: Vec<view::ArrangementIntent>,
        ctx: &egui::Context,
    ) {
        use view::ArrangementIntent as Intent;
        for intent in intents {
            match intent {
                Intent::Save => {
                    self.save_arrangement(ctx);
                    self.close_arrangement_if_done();
                }
                Intent::Restore => {
                    self.restore_arrangement(ctx);
                    self.close_arrangement_if_done();
                }
                other => {
                    let Some(draft) = self.arrangement.as_mut() else {
                        return;
                    };
                    match other {
                        Intent::Select(index) if index < draft.edit.steps.len() => {
                            draft.edit.selected = Some(index);
                        }
                        Intent::Earlier => {
                            draft.edit.move_selected(ChipMove::Earlier);
                        }
                        Intent::Later => {
                            draft.edit.move_selected(ChipMove::Later);
                        }
                        Intent::Remove => {
                            draft.edit.remove_selected();
                        }
                        Intent::ToggleAdd => draft.adding = !draft.adding,
                        Intent::InsertSection(index) => {
                            draft.edit.insert_section(index);
                            draft.adding = false;
                        }
                        Intent::AddInstrumental => {
                            draft.edit.insert_instrumental();
                            draft.adding = false;
                        }
                        Intent::Label(index, text) => {
                            if let Some(section) = draft.edit.sections.get_mut(index) {
                                section.label = text;
                            }
                        }
                        Intent::Name(index, text) => {
                            if let Some(section) = draft.edit.sections.get_mut(index) {
                                section.name = text;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn close_arrangement_if_done(&mut self) {
        if self.arrangement.is_none() {
            self.floating.close_sheet();
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::{Song, Step};
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::view::{ArrangementIntent as Intent, Topic};
    use super::super::{Action, lock_library};
    use super::*;
    use crate::session::Selection;

    fn app() -> (PatmosApp, egui::Context) {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        (app, egui::Context::default())
    }

    /// A song with sections 1, 2, 3 in a run order, open in the centre.
    fn open_song(
        app: &mut PatmosApp,
        ctx: &egui::Context,
    ) -> (patmos_library::SongId, patmos_library::ItemId) {
        let song = Song::from_pasted("Grande", "um\n\ndois\n\ntres");
        let id = lock_library(&app.library).add_song(&song).expect("song");
        let item = lock_library(&app.library)
            .add_item_version(app.event.id, id, None)
            .expect("item");
        app.reload_lists().expect("lists");
        app.select_item(item);
        let _ = ctx;
        (id, item)
    }

    fn data(app: &PatmosApp) -> ArrangementData {
        app.arrangement_data().expect("the sheet is open")
    }

    fn open(app: &mut PatmosApp, ctx: &egui::Context) {
        app.apply_actions(vec![Action::EditArrangement], ctx);
        app.sync_arrangement_sheet();
    }

    #[test]
    fn editar_arranjo_opens_the_wide_sheet_with_every_control() {
        let (mut app, ctx) = app();
        let (_, _) = open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        assert_eq!(app.floating.sheet(), Some(Sheet::Arrangement));
        assert!(
            !app.modal_open(),
            "no old modal is drawn in the new interface"
        );
        let shown = data(&app);
        let state = shown.state();
        assert_eq!(state.chips, ["1", "2", "3"]);
        assert_eq!(state.selected, Some(0));
        assert_eq!(state.sections.len(), 3);
        assert_eq!(state.sections[1].first_line, "dois");
        assert!(state.is_item, "a run-order item can be restored");
        assert!(state.can_save && state.problem.is_none());
    }

    #[test]
    fn the_chips_move_remove_and_add_like_the_old_editor() {
        let (mut app, ctx) = app();
        open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        let send = |app: &mut PatmosApp, intents: Vec<Intent>| {
            app.apply_arrangement_intents(intents, &ctx);
        };
        send(&mut app, vec![Intent::Later]);
        assert_eq!(data(&app).chips, ["2", "1", "3"]);
        assert_eq!(data(&app).selected, Some(1));
        send(&mut app, vec![Intent::Select(2), Intent::Remove]);
        assert_eq!(data(&app).chips, ["2", "1"]);
        send(&mut app, vec![Intent::ToggleAdd]);
        assert!(data(&app).adding);
        send(&mut app, vec![Intent::InsertSection(2)]);
        assert!(!data(&app).adding);
        assert_eq!(data(&app).chips, ["2", "1", "3"]);
        send(&mut app, vec![Intent::AddInstrumental]);
        assert_eq!(data(&app).chips.len(), 4);
        assert_eq!(data(&app).chips[3], crate::operator::INSTRUMENTAL_CHIP);
        send(&mut app, vec![Intent::Select(0), Intent::Earlier]);
        assert_eq!(
            data(&app).selected,
            Some(0),
            "nothing earlier than the first"
        );
    }

    #[test]
    fn labels_and_names_edit_and_a_bad_label_stops_the_save() {
        let (mut app, ctx) = app();
        open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        app.apply_arrangement_intents(
            vec![
                Intent::Label(1, "1".into()),
                Intent::Name(0, "Verso".into()),
            ],
            &ctx,
        );
        let shown = data(&app);
        assert_eq!(
            shown.problem,
            Some(
                app.tr
                    .t_args("song-error-duplicate-label", &[("label", "1".into())])
            )
        );
        assert!(!shown.state().can_save);
        app.apply_arrangement_intents(vec![Intent::Save], &ctx);
        assert!(app.arrangement.is_some(), "an invalid draft is not saved");
        assert_eq!(app.floating.sheet(), Some(Sheet::Arrangement));
        app.apply_arrangement_intents(vec![Intent::Label(1, "B".into())], &ctx);
        assert!(data(&app).problem.is_none());
    }

    #[test]
    fn saving_an_item_arrangement_keeps_the_song_and_closes_the_sheet() {
        let (mut app, ctx) = app();
        let (song, item) = open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        app.apply_arrangement_intents(vec![Intent::Select(0), Intent::Later, Intent::Save], &ctx);
        assert_eq!(app.floating.sheet(), None);
        assert!(app.arrangement.is_none());
        let shown = app.shown.as_ref().expect("song shown");
        assert_eq!(
            shown.arrangement,
            vec![Step::Section(1), Step::Section(0), Step::Section(2)]
        );
        let stored = lock_library(&app.library).get_song(song).expect("song");
        assert_eq!(
            stored.arrangement,
            stored.default_arrangement(),
            "the song is untouched"
        );
        assert!(matches!(app.selection, Some(Selection::Item(id)) if id == item));
    }

    #[test]
    fn restaurar_drops_the_items_own_arrangement() {
        let (mut app, ctx) = app();
        let (_, item) = open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        app.apply_arrangement_intents(vec![Intent::Remove, Intent::Save], &ctx);
        assert_eq!(app.shown.as_ref().expect("shown").arrangement.len(), 2);
        open(&mut app, &ctx);
        app.apply_arrangement_intents(vec![Intent::Restore], &ctx);
        assert_eq!(app.floating.sheet(), None);
        assert_eq!(app.shown.as_ref().expect("shown").arrangement.len(), 3);
        let _ = item;
    }

    #[test]
    fn closing_the_sheet_drops_the_draft_and_writes_nothing() {
        let (mut app, ctx) = app();
        let (song, _) = open_song(&mut app, &ctx);
        open(&mut app, &ctx);
        app.apply_arrangement_intents(vec![Intent::Remove], &ctx);
        app.floating.close_sheet();
        app.sync_arrangement_sheet();
        assert!(app.arrangement.is_none());
        let stored = lock_library(&app.library).get_song(song).expect("song");
        assert_eq!(stored.arrangement.len(), 3);
        assert_eq!(app.floating.topic(), None::<Topic>);
    }

    #[test]
    fn a_renamed_label_of_the_live_song_rebuilds_it_in_place() {
        let (mut app, ctx) = app();
        let (_, item) = open_song(&mut app, &ctx);
        app.go_live(item, 0, &ctx);
        assert_eq!(app.live, Some(item));
        open(&mut app, &ctx);
        app.apply_arrangement_intents(vec![Intent::Name(0, "Verso".into()), Intent::Save], &ctx);
        let live = app.live_song.as_ref().expect("live song");
        assert_eq!(live.sections[0].name, "Verso");
        assert_eq!(app.live, Some(item), "still live");
    }
}
