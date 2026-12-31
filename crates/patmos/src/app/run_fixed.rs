//! Sections that are in every roteiro: fixing one, taking it out, bringing it back, and
//! saying when a locked roteiro changed with it.

use chrono::Local;
use patmos_library::{ItemId, Library, LibraryError, RunItem};

use super::undo::UndoStep;
use super::{PatmosApp, library_notice, lock_library};
use crate::session;

/// Whether `items` holds nothing but fixed sections, so an item added without a chosen section
/// has no section of this roteiro's own to go to.
pub(in crate::app) fn only_fixed(items: &[RunItem]) -> bool {
    matches!(items.first(), Some(RunItem::Section(section)) if section.fixed)
        && items
            .iter()
            .all(|item| !matches!(item, RunItem::Section(section) if !section.fixed))
}

/// Where the fixed sections that close `items` start, when it ends with any.
pub(in crate::app) fn closing(items: &[RunItem]) -> Option<usize> {
    let mut start = None;
    for (index, item) in items.iter().enumerate().rev() {
        if let RunItem::Section(section) = item {
            if !section.fixed {
                break;
            }
            start = Some(index);
        }
    }
    start
}

/// The fixed section `id` is, or is in.
pub(in crate::app) fn fixed_of(items: &[RunItem], id: ItemId) -> Option<ItemId> {
    let at = items.iter().position(|item| item.id() == id)?;
    items[..=at].iter().rev().find_map(|item| match item {
        RunItem::Section(section) => Some(section.fixed.then_some(section.id)),
        _ => None,
    })?
}

impl PatmosApp {
    /// Reads which fixed sections the open roteiro lacks, and tells the library which roteiro
    /// is open.
    pub(in crate::app) fn reload_fixed(&mut self) {
        let library = lock_library(&self.library);
        if let Err(err) = library.set_open_run(self.event.id) {
            log::warn!("open run order: {err}");
        }
        self.run_missing_fixed = library
            .missing_fixed(self.event.id)
            .unwrap_or_else(|err| {
                log::warn!("fixed sections: {err}");
                Vec::new()
            })
            .into_iter()
            .map(|section| (section.id.0, section.name))
            .collect();
    }

    /// The section a new item goes to when none was chosen: with only fixed sections, a new one
    /// of this roteiro's own, so nothing lands in every roteiro by itself.
    pub(in crate::app) fn open_section(
        &mut self,
        target: Option<ItemId>,
        items: &[RunItem],
    ) -> Option<ItemId> {
        if target.is_some() || !only_fixed(items) {
            return target;
        }
        let name = super::run_column::default_section_title(&self.tr, items);
        let added = lock_library(&self.library).add_section(self.event.id, &name, None);
        match added {
            Ok(id) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                Some(id)
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                None
            }
        }
    }

    /// A change that reaches other roteiros, as one step for "Desfazer". Returns whether it was
    /// done.
    fn change_runs(
        &mut self,
        change: impl FnOnce(&mut Library) -> Result<(), LibraryError>,
    ) -> bool {
        let done = {
            let mut library = lock_library(&self.library);
            library.capture_runs(self.event.id).and_then(|mut before| {
                change(&mut library)?;
                library.keep_changed_runs(&mut before)?;
                Ok(before)
            })
        };
        match done {
            Ok(before) => {
                self.push_run_before(before);
                // The notice for it is written here, not found by comparing.
                self.fixed_check = false;
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                true
            }
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                false
            }
        }
    }

    /// "Fixar em todos os roteiros".
    pub(in crate::app) fn pin_section(&mut self, id: ItemId) {
        let name = self.run_item_name(id);
        let event = self.event.id;
        let today = session::iso_date(Local::now().date_naive());
        if self.change_runs(|library| library.fix_section(event, id, &today)) {
            let done = self.tr.t_args("run-fixed-done", &[("name", name)]);
            self.offer_run_undo(done);
        }
    }

    /// "Deixar de fixar".
    pub(in crate::app) fn unpin_section(&mut self, id: ItemId) {
        let name = self.run_item_name(id);
        let locked = self.locked_holding(id);
        let event = self.event.id;
        if self.change_runs(|library| library.unfix_section(event, id)) {
            let done = self.tr.t_args("run-unfixed-done", &[("name", name)]);
            let done = self.with_locked(done, &locked);
            self.offer_run_undo(done);
        }
    }

    /// "De todos os roteiros": the section and its items are gone from all of them.
    pub(in crate::app) fn delete_fixed(&mut self, id: ItemId, ctx: &eframe::egui::Context) {
        let name = self.run_item_name(id);
        let locked = self.locked_holding(id);
        let event = self.event.id;
        if self.change_runs(|library| library.delete_fixed_section(event, id)) {
            self.left_the_run_order(ctx);
            let done = self.tr.t_args("run-removed-everywhere", &[("name", name)]);
            let done = self.with_locked(done, &locked);
            self.offer_run_undo(done);
        }
    }

    /// A fixed section chosen in "Adicionar" comes back to the open roteiro.
    pub(in crate::app) fn place_fixed(&mut self, id: ItemId) {
        self.remember_run();
        let placed = lock_library(&self.library).place_fixed_section(self.event.id, id);
        match placed {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.run_reveal = Some(id);
            }
            Err(err) => {
                self.forget_run();
                self.notice.problem(library_notice(&self.tr, &err));
            }
        }
    }

    /// The locked roteiros, other than the open one, that hold the section.
    fn locked_holding(&self, section: ItemId) -> Vec<String> {
        lock_library(&self.library)
            .locked_holding(section, self.event.id)
            .unwrap_or_else(|err| {
                log::warn!("locked run orders: {err}");
                Vec::new()
            })
    }

    /// `notice`, with the locked roteiros that changed too.
    fn with_locked(&self, notice: String, locked: &[String]) -> String {
        if locked.is_empty() {
            return notice;
        }
        let also = self
            .tr
            .t_args("run-fixed-locked", &[("name", locked.join(", "))]);
        if notice.is_empty() {
            also
        } else {
            format!("{notice} · {also}")
        }
    }

    /// After a frame's changes: an edit of a fixed section also changes what a locked roteiro
    /// shows, and the notice says so.
    pub(in crate::app) fn tell_locked_fixed(&mut self) {
        if !std::mem::take(&mut self.fixed_check) {
            return;
        }
        let Some(UndoStep::Run(step)) = self.undo.last() else {
            return;
        };
        let changed = lock_library(&self.library)
            .changed_fixed(step.before())
            .unwrap_or_else(|err| {
                log::warn!("changed fixed sections: {err}");
                Vec::new()
            });
        let mut locked: Vec<String> = changed
            .into_iter()
            .flat_map(|section| self.locked_holding(section))
            .collect();
        locked.sort();
        locked.dedup();
        if locked.is_empty() {
            return;
        }
        // The step's own notice keeps its "Desfazer".
        let offered = self.undo_offer.is_some() && self.notice == self.undo_notice;
        let offer = offered.then(|| self.undo_notice.clone()).flatten();
        let said = self.with_locked(offer.clone().unwrap_or_default(), &locked);
        if let Some(old) = offer {
            self.notice.retract(&old);
            self.undo_notice = Some(said.clone());
        }
        self.notice.info(said);
    }
}

#[cfg(test)]
mod tests;
