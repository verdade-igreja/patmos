//! Slide activation, the in-place slide editor and the step headings.

use eframe::egui;
use patmos_core::{Row, Song};

use crate::i18n::Tr;
use crate::live_edit::edited_song;
use crate::operator::{self};
use crate::session::{Activation, PointerEffect, activate, pointer_effect, preview_of_row};

use super::modals::song_problem_text;
use super::{SlideEdit, library_notice};

impl super::PatmosApp {
    pub(in crate::app) fn activate_row(&mut self, row: usize, double: bool, ctx: &egui::Context) {
        if !super::recording::pointer_allowed(self.recording.is_some(), self.preview_mode, double) {
            return;
        }
        let Some(selection) = self.selection else {
            return;
        };
        let editing_this = self.slide_edit.as_ref().is_some_and(|edit| edit.row == row);
        let row = if editing_this {
            row
        } else {
            match self.leave_edit_for(row, ctx) {
                Some(row) => row,
                None => return,
            }
        };
        if pointer_effect(self.preview_mode, double) == PointerEffect::Preview {
            self.preview_row(row);
            return;
        }
        // A song already on air outside the run order moves; unlocking does not add it.
        match activate(selection, row, self.run_locked || self.selection_is_live()) {
            Activation::LiveOutside { song, row } => {
                self.go_live_outside(song, self.plain_version_of(song), row, ctx);
            }
            Activation::GoLive { item, row } => self.go_live(item, row, ctx),
            Activation::AppendThenLive { song, row } => {
                self.remember_run();
                let version = self.plain_version_of(song);
                let added = super::lock_library(&self.library).add_item_version(
                    self.event.id,
                    song,
                    version,
                );
                match added {
                    Ok(item) => {
                        if let Err(err) = self.reload_items() {
                            self.notice.problem(library_notice(&self.tr, &err));
                            return;
                        }
                        self.go_live(item, row, ctx);
                    }
                    Err(err) => {
                        self.forget_run();
                        self.notice.problem(library_notice(&self.tr, &err));
                    }
                }
            }
        }
    }
    pub(in crate::app) fn preview_row(&mut self, row: usize) {
        if let Some(deck) = self.selected_deck_or_image() {
            if row < deck.images.len() {
                self.preview = Some(crate::session::PreviewSlide {
                    row: Some(row),
                    text: String::new(),
                });
            }
            return;
        }
        if row == 0
            && matches!(
                self.centre_open(),
                super::view::OpenItem::Video | super::view::OpenItem::Announcement
            )
        {
            self.preview = Some(crate::session::PreviewSlide {
                row: Some(0),
                text: String::new(),
            });
            return;
        }
        let Some(shown) = &self.shown else {
            return;
        };
        if let Some(slide) = preview_of_row(&shown.rows, row) {
            self.preview = Some(slide);
        }
    }
    /// Section, slide and text the pencil opens for a row.
    fn editable_slide(&self, index: usize) -> Option<(usize, usize, String)> {
        let shown = self.shown.as_ref()?;
        let row = shown.rows.get(index)?;
        let section = row.section?;
        // A note's text is the note, not the (empty) slide the rows carry for it.
        let text = shown
            .song
            .sections
            .get(section)
            .and_then(patmos_core::Section::note_text)
            .unwrap_or_else(|| row.text.clone());
        Some((section, row.slide, text))
    }
    /// Closes the open edit the way "Salvar" does, before something else opens. An empty or
    /// unchanged text writes nothing. `false` when it cannot be saved: the edit stays open and
    /// the notice says why.
    pub(in crate::app) fn settle_slide_edit(&mut self, ctx: &egui::Context) -> bool {
        let Some(edit) = &self.slide_edit else {
            return true;
        };
        let unchanged = self
            .editable_slide(edit.row)
            .is_some_and(|(_, _, text)| text == edit.text);
        if unchanged || edit.text.trim().is_empty() {
            self.slide_edit = None;
            return true;
        }
        self.save_slide_edit(ctx);
        self.slide_edit.is_none()
    }
    /// Settles the open edit and returns where `row` is afterwards: a longer or shorter text can
    /// change how many slides its section has. `None` when the edit could not be saved.
    fn leave_edit_for(&mut self, row: usize, ctx: &egui::Context) -> Option<usize> {
        let Some((section, slide)) = self
            .slide_edit
            .as_ref()
            .map(|edit| (edit.section, edit.slide))
        else {
            return Some(row);
        };
        let before = self
            .shown
            .as_ref()
            .map(|shown| shown.rows.clone())
            .unwrap_or_default();
        if !self.settle_slide_edit(ctx) {
            return None;
        }
        let after = self
            .shown
            .as_ref()
            .map(|shown| shown.rows.as_slice())
            .unwrap_or_default();
        let Some(target) = before.get(row) else {
            return Some(row);
        };
        let slides = |rows: &[Row]| rows.iter().filter(|row| row.step == target.step).count();
        let wanted = if target.section == Some(section) && target.slide > slide {
            (target.slide + slides(after)).saturating_sub(slides(&before))
        } else {
            target.slide
        };
        after
            .iter()
            .position(|row| row.step == target.step && row.slide == wanted)
            .or(Some(row))
    }
    /// The pencil. An edit open on another slide is saved first; the slide being edited stays
    /// as it is.
    pub(in crate::app) fn begin_slide_edit(&mut self, index: usize, ctx: &egui::Context) {
        if self
            .slide_edit
            .as_ref()
            .is_some_and(|edit| edit.row == index)
        {
            return;
        }
        let Some(index) = self.leave_edit_for(index, ctx) else {
            return;
        };
        let Some((section, slide, text)) = self.editable_slide(index) else {
            return;
        };
        self.slide_edit = Some(SlideEdit {
            row: index,
            section,
            slide,
            text,
            focus: true,
        });
    }
    /// Writes the edited slide on the song (`unsynced`) and rebuilds when that song is live.
    pub(in crate::app) fn save_slide_edit(&mut self, ctx: &egui::Context) {
        let Some((section, slide, text)) = self
            .slide_edit
            .as_ref()
            .map(|edit| (edit.section, edit.slide, edit.text.clone()))
        else {
            return;
        };
        let Some(song_id) = self.selected_song_id() else {
            self.notice.problem(self.tr.t("notice-song"));
            return;
        };
        let Some(song) = self.shown.as_ref().map(|shown| shown.song.clone()) else {
            self.notice.problem(self.tr.t("notice-song"));
            return;
        };
        let max_lines = self.selection_max_lines();
        // A note stays a note: each line of its text gets its comment mark back.
        let text = if song
            .sections
            .get(section)
            .is_some_and(patmos_core::Section::is_note)
        {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(|line| format!("// {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            text
        };
        let Some(song) = edited_song(&song, section, slide, &text, max_lines) else {
            self.notice.problem(self.tr.t("notice-slide-edit"));
            return;
        };
        if let Err(err) = song.validate() {
            self.notice.problem(song_problem_text(&self.tr, &err));
            if let Some(edit) = self.slide_edit.as_mut() {
                edit.focus = true;
            }
            return;
        }
        let version = self.selected_version();
        let saved =
            super::lock_library(&self.library).update_song_at(song_id, version, &song, true);
        match saved {
            Ok(()) => {
                self.slide_edit = None;
                self.reload_after_library_write(ctx, song_id);
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                if let Some(edit) = self.slide_edit.as_mut() {
                    edit.focus = true;
                }
            }
        }
    }
}

pub(in crate::app) fn step_heading(tr: &Tr, song: &Song, row: &Row) -> String {
    let name = match row.section.and_then(|index| {
        song.sections
            .get(index)
            .map(|section| operator::section_name(tr, index, section))
    }) {
        Some(name) => name,
        None => tr.t("instrumental"),
    };
    tr.t_args(
        "step-heading",
        &[("n", (row.step + 1).to_string()), ("name", name)],
    )
}
