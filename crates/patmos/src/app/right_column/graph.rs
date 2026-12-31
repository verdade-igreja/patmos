//! Activating a graph node or an arrangement chip, and the detour preview.

use eframe::egui;
use patmos_core::Command;

use crate::session::{
    NodeTarget, PointerEffect, chip_row, node_target, pointer_effect, preview_of_detour,
};

use super::super::keys::apply_command;

impl super::super::PatmosApp {
    pub(in crate::app) fn activate_node(
        &mut self,
        section: usize,
        double: bool,
        ctx: &egui::Context,
    ) {
        if !super::super::recording::pointer_allowed(
            self.recording.is_some(),
            self.preview_mode,
            double,
        ) {
            return;
        }
        let Some(rows) = self.shown.as_ref().map(|shown| shown.rows.clone()) else {
            return;
        };
        match node_target(&rows, self.live_anchor(), section) {
            NodeTarget::Row(row) => self.activate_row(row, double, ctx),
            NodeTarget::Detour(section) => match pointer_effect(self.preview_mode, double) {
                PointerEffect::Preview => self.preview_detour(section),
                PointerEffect::Live => {
                    apply_command(
                        &self.shared,
                        Command::GoToSection(section),
                        ctx,
                        self.output_id,
                    );
                }
            },
            NodeTarget::Missing => {
                self.notice.problem(self.tr.t("notice-no-slides"));
            }
        }
    }
    pub(in crate::app) fn activate_chip(&mut self, step: usize, double: bool, ctx: &egui::Context) {
        if !super::super::recording::pointer_allowed(
            self.recording.is_some(),
            self.preview_mode,
            double,
        ) {
            return;
        }
        let Some(rows) = self.shown.as_ref().map(|shown| shown.rows.clone()) else {
            return;
        };
        let Some(row) = chip_row(&rows, step) else {
            self.notice.problem(self.tr.t("notice-no-slides"));
            return;
        };
        self.activate_row(row, double, ctx);
    }
    /// A detour is not a slide-list row, so the preview shows the section's first
    /// slide and outlines nothing.
    fn preview_detour(&mut self, section: usize) {
        let max_lines = self.selection_max_lines();
        let Some(shown) = &self.shown else {
            return;
        };
        if let Some(slide) = preview_of_detour(&shown.song, section, max_lines) {
            self.preview = Some(slide);
        }
    }
}
