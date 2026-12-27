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
        if pointer_effect(self.preview_mode, double) == PointerEffect::Preview {
            self.preview_row(row);
            return;
        }
        match activate(selection, row) {
            Activation::GoLive { item, row } => self.go_live(item, row, ctx),
            Activation::AppendThenLive { song, row } => {
                let version = self.library_panel.plain_version;
                let added = super::lock_library(&self.library).add_item_version(
                    self.event.id,
                    song,
                    version,
                );
                match added {
                    Ok(item) => {
                        if let Err(err) = self.reload_items() {
                            self.notice = Some(library_notice(&self.tr, &err));
                            return;
                        }
                        self.go_live(item, row, ctx);
                    }
                    Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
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
    pub(in crate::app) fn begin_slide_edit(&mut self, index: usize) {
        let opened = self.shown.as_ref().and_then(|shown| {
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
        });
        let Some((section, slide, text)) = opened else {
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
            self.notice = Some(self.tr.t("notice-song"));
            return;
        };
        let Some(song) = self.shown.as_ref().map(|shown| shown.song.clone()) else {
            self.notice = Some(self.tr.t("notice-song"));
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
            self.notice = Some(self.tr.t("notice-slide-edit"));
            return;
        };
        if let Err(err) = song.validate() {
            self.notice = Some(song_problem_text(&self.tr, &err));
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
                self.notice = Some(library_notice(&self.tr, &err));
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
