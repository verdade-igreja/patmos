//! The run-order column of the new interface: what the view is given, and what its intents do.
//!
//! The view (`view::run_order`) takes plain data and returns intents. Everything that reads
//! the library or changes the application happens here.

use patmos_core::Encaixe;
use patmos_library::{ItemId, LibraryError, RunItem, RunTemplateId, VideoEnd};

use super::section_autoplay::{Patch, Transition};
use super::sidebar::run_item_label;
use super::view::{
    Floating, RunAutoMenu, RunAutoTransition, RunCheck, RunConfirm, RunDeckMenu, RunFileSpot,
    RunIntent, RunKind, RunLibrary, RunMenu, RunRow, RunState, RunSwatch, Topic,
};
use super::{Action, Swatch, library_notice, lock_library};
use crate::session;

/// Seconds per image offered in a deck's menu, in milliseconds.
const DECK_PRESETS_MS: [u32; 4] = [5_000, 8_000, 10_000, 15_000];

/// A question waiting for the operator's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum RunPending {
    Overwrite,
    RemoveLive(ItemId),
    /// Remove the chosen rows, one of them on air.
    RemoveMany,
    /// Remove a section that has items: only its header, or the items too.
    RemoveSection(ItemId),
    /// Remove a fixed section: from this run order, or from all of them.
    RemoveFixed(ItemId),
    /// Close the run order while something is on air.
    Close,
    /// Slides asked to delete a deck that is on air.
    DeleteLiveDeck(patmos_library::DeckId),
}

/// The run order, copied out of the application so the view can borrow it.
pub(in crate::app) struct RunData {
    ids: Vec<i64>,
    kinds: Vec<RunKind>,
    titles: Vec<String>,
    live: Vec<bool>,
    selected: Vec<bool>,
    swatches: Vec<Option<Swatch>>,
    template_labels: Vec<Option<String>>,
    assigned: Vec<Option<i64>>,
    records: Vec<bool>,
    decks: Vec<Option<(Option<u32>, bool)>>,
    own_background: Vec<bool>,
    files: Vec<bool>,
    encaixes: Vec<Option<Encaixe>>,
    video_ends: Vec<Option<VideoEnd>>,
    air: Vec<Option<u64>>,
    special: Vec<bool>,
    fixed: Vec<bool>,
    pub(in crate::app) missing: Vec<(i64, String)>,
    autos: Vec<Option<RunAutoMenu>>,
    options: Vec<(i64, String)>,
    presets: Vec<(u32, String)>,
    template: Option<String>,
    heading: String,
    date: String,
    count: String,
    locked: bool,
    can_close: bool,
    pub(in crate::app) confirm: Option<RunConfirm>,
    pick: patmos_core::Pick<i64>,
    checks: Vec<(String, bool)>,
    projection: bool,
    one_open: bool,
}

impl RunData {
    pub(in crate::app) fn rows(&self) -> Vec<RunRow<'_>> {
        (0..self.ids.len())
            .map(|index| RunRow {
                id: self.ids[index],
                kind: self.kinds[index],
                title: &self.titles[index],
                live: self.live[index],
                selected: self.selected[index],
                swatch: self.swatches[index].as_ref().map(|swatch| match swatch {
                    Swatch::Image(texture) => RunSwatch::Image(texture),
                    Swatch::Film => RunSwatch::Film,
                    Swatch::Pending => RunSwatch::Pending,
                }),
                menu: RunMenu {
                    template_label: self.template_labels[index].as_deref(),
                    options: &self.options,
                    assigned: self.assigned[index],
                    record: self.records[index],
                    deck: self.decks[index].map(|(interval_ms, looping)| RunDeckMenu {
                        interval_ms,
                        looping,
                        presets: &self.presets,
                    }),
                    own_background: self.own_background[index],
                    show_file: self.files[index],
                    encaixe: self.encaixes[index],
                    video_end: self.video_ends[index],
                },
                air: self.air[index],
                special: self.special[index],
                fixed: self.fixed[index],
                auto: self.autos[index],
            })
            .collect()
    }

    pub(in crate::app) fn checks(&self) -> Vec<RunCheck<'_>> {
        self.checks
            .iter()
            .map(|(label, done)| RunCheck { label, done: *done })
            .collect()
    }

    pub(in crate::app) fn state<'a>(
        &'a self,
        rows: &'a [RunRow<'a>],
        checks: &'a [RunCheck<'a>],
        name_edit: Option<i64>,
        ready: super::view::Ready<'a>,
    ) -> RunState<'a> {
        RunState {
            ready,
            checks,
            rows,
            heading: &self.heading,
            date: &self.date,
            count: &self.count,
            template: self.template.as_deref(),
            locked: self.locked,
            can_close: self.can_close,
            confirm: self.confirm,
            name_edit,
            projection: self.projection,
            pick: &self.pick,
            one_open: self.one_open,
            missing: &self.missing,
        }
    }
}

fn kind_of(item: &RunItem) -> RunKind {
    match item {
        RunItem::Song(_) => RunKind::Song,
        RunItem::Video(_) => RunKind::Video,
        RunItem::Deck(_) => RunKind::Deck,
        RunItem::Image(_) => RunKind::Image,
        RunItem::Section(_) => RunKind::Section,
        RunItem::Announcement(_) => RunKind::Announcement,
    }
}

impl super::PatmosApp {
    /// What the column shows now.
    pub(in crate::app) fn run_data(&self) -> RunData {
        let options: Vec<(i64, String)> = self
            .templates
            .list()
            .into_iter()
            .map(|(id, name)| (id.0, name))
            .collect();
        let presets = DECK_PRESETS_MS
            .iter()
            .map(|ms| (*ms, super::auto_mode::format_slide_duration(&self.tr, *ms)))
            .collect();
        let mut data = RunData {
            ids: Vec::new(),
            kinds: Vec::new(),
            titles: Vec::new(),
            live: Vec::new(),
            selected: Vec::new(),
            swatches: Vec::new(),
            template_labels: Vec::new(),
            assigned: Vec::new(),
            records: Vec::new(),
            decks: Vec::new(),
            own_background: Vec::new(),
            files: Vec::new(),
            encaixes: Vec::new(),
            video_ends: Vec::new(),
            air: Vec::new(),
            special: Vec::new(),
            fixed: Vec::new(),
            missing: self.run_missing_fixed.clone(),
            autos: Vec::new(),
            options,
            presets,
            template: self.run_template.clone(),
            heading: self.event.name.clone(),
            // "Dom, 7 dez" is more than the library stores.
            date: crate::session::format_event_date(&self.tr, &self.event.date),
            count: self.tr.t_args(
                "run-meta-count",
                &[(
                    "count",
                    self.items
                        .iter()
                        .filter(|item| !matches!(item, RunItem::Section(_)))
                        .count()
                        .to_string(),
                )],
            ),
            locked: self.run_locked,
            can_close: !super::run_setup::is_free(&self.event),
            confirm: self.run_pending.map(|pending| match pending {
                RunPending::Overwrite => RunConfirm::Overwrite,
                RunPending::Close => RunConfirm::Close,
                RunPending::RemoveLive(_) | RunPending::DeleteLiveDeck(_) => RunConfirm::RemoveLive,
                RunPending::RemoveMany => RunConfirm::RemoveManyLive(self.run_pick.ids.len()),
                RunPending::RemoveFixed(id) => {
                    let items = self.section_items(id);
                    RunConfirm::RemoveFixed {
                        id: id.0,
                        items: items.len(),
                        live: self.live.is_some_and(|live| items.contains(&live)),
                    }
                }
                RunPending::RemoveSection(id) => {
                    let items = self.section_items(id);
                    RunConfirm::RemoveSection {
                        id: id.0,
                        items: items.len(),
                        live: self.live.is_some_and(|live| items.contains(&live)),
                    }
                }
            }),
            checks: self
                .run_checks
                .iter()
                .map(|check| (check.label.clone(), check.done))
                .collect(),
            projection: self.church_sees_output(),
            one_open: self.ui.state.one_section,
            pick: {
                // A chosen row that left the run order is not chosen any more.
                let here = |id: &i64| self.items.iter().any(|item| item.id().0 == *id);
                patmos_core::Pick {
                    ids: self.run_pick.ids.iter().copied().filter(here).collect(),
                    anchor: self.run_pick.anchor.filter(here),
                }
            },
        };
        let on_air = self.on_air_keys();
        for item in &self.items {
            let id = item.id();
            let (title, _) = run_item_label(self, item);
            let song = matches!(item, RunItem::Song(_));
            let own = self.item_backgrounds.get(&id).copied();
            data.ids.push(id.0);
            data.kinds.push(kind_of(item));
            data.titles.push(title);
            data.live.push(self.live == Some(id));
            data.selected
                .push(self.selection == Some(session::Selection::Item(id)));
            data.swatches.push(own.map(|media| self.swatch_for(media)));
            data.template_labels
                .push(song.then(|| self.templates.resolve(Some(id)).template.name));
            data.assigned.push(
                self.templates
                    .item_assignment(id)
                    .map(|template| template.0),
            );
            data.records.push(song);
            data.decks.push(match item {
                RunItem::Deck(deck) => Some((deck.interval_ms, deck.looping)),
                _ => None,
            });
            data.own_background
                .push(own.is_some() || self.item_looks.contains_key(&id));
            data.encaixes.push(self.item_encaixe(item));
            data.video_ends.push(match item {
                RunItem::Video(video) => Some(video.end),
                _ => None,
            });
            data.files.push(match item {
                RunItem::Image(_) | RunItem::Video(_) => true,
                RunItem::Deck(deck) => !deck.images.is_empty(),
                RunItem::Song(_) | RunItem::Announcement(_) | RunItem::Section(_) => false,
            });
            data.air.push(match item {
                RunItem::Announcement(row) => on_air
                    .iter()
                    .find(|(announcement, _)| *announcement == row.announcement)
                    .map(|(_, key)| *key),
                _ => None,
            });
            data.special
                .push(matches!(item, RunItem::Section(section) if section.special));
            data.fixed
                .push(matches!(item, RunItem::Section(section) if section.fixed));
            data.autos.push(match item {
                RunItem::Section(section) if !section.special => {
                    let settings = self.section_settings(id);
                    Some(RunAutoMenu {
                        secs: settings.secs,
                        looping: settings.looping,
                        transition: match settings.transition {
                            Transition::Cut => RunAutoTransition::Cut,
                            Transition::Fade => RunAutoTransition::Fade,
                        },
                        running: self.section_autoplay_on(id),
                        steps: self.section_autoplay_steps(id),
                    })
                }
                _ => None,
            });
        }
        data
    }

    /// Reads the lock and the template of the open run order.
    pub(in crate::app) fn reload_run_meta(&mut self) {
        let library = lock_library(&self.library);
        self.run_locked = library.event_locked(self.event.id).unwrap_or_else(|err| {
            log::warn!("event lock: {err}");
            false
        });
        self.run_template = match library.event_run_template(self.event.id) {
            Ok(Some(id)) => library.run_template(RunTemplateId(id)).ok().map(|t| t.name),
            Ok(None) => None,
            Err(err) => {
                log::warn!("event template: {err}");
                None
            }
        };
        self.run_checks = library.event_checks(self.event.id).unwrap_or_else(|err| {
            log::warn!("event checklist: {err}");
            Vec::new()
        });
        drop(library);
        self.reload_fixed();
    }

    /// Ticks, removes or adds a checklist item, then reads the list again. Not a run-order row,
    /// so a locked run order takes it.
    fn change_checklist(&mut self, intent: RunIntent) {
        let event = self.event.id;
        self.remember_run();
        let result = {
            let mut library = lock_library(&self.library);
            match intent {
                RunIntent::CheckToggle(index) => {
                    library.toggle_event_check(event, index).map(|_| ())
                }
                RunIntent::CheckRemove(index) => library.remove_event_check(event, index),
                RunIntent::CheckAdd(label) => library.add_event_check(event, &label).map(|_| ()),
                _ => Ok(()),
            }
        };
        if result.is_err() {
            self.forget_run();
        }
        match result {
            // An empty label is ignored: Enter on a blank field does nothing.
            Ok(()) | Err(LibraryError::EmptyLabel) => {}
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
        self.reload_run_meta();
    }

    /// Applies what the column asked for. Item actions go through [`Action`], so the old
    /// paths (selection, text model, timings, deck settings) are the same ones.
    pub(in crate::app) fn apply_run_intents(
        &mut self,
        intents: Vec<RunIntent>,
        actions: &mut Vec<Action>,
        ctx: &eframe::egui::Context,
    ) {
        for intent in intents {
            match intent {
                RunIntent::Select { id, double } => {
                    self.run_pick = patmos_core::Pick {
                        ids: vec![id],
                        anchor: Some(id),
                    };
                    // A row shows in the middle column: it replaces whatever topic or page
                    // was there.
                    self.take_middle_column();
                    actions.push(Action::SelectItem {
                        id: ItemId(id),
                        double,
                    });
                    // A double click on an announcement opens Biblioteca on the Anúncios tab.
                    // A single click only selects the row: it never publishes.
                    if double && let Some(announcement) = self.announcement_of_item(ItemId(id)) {
                        self.open_announcements(Some(announcement));
                    }
                }
                RunIntent::AutoSecs { id, secs } => {
                    self.patch_section_auto(ItemId(id), Patch::Secs(secs));
                }
                RunIntent::AutoLoop { id, looping } => {
                    self.patch_section_auto(ItemId(id), Patch::Looping(looping));
                }
                RunIntent::AutoTransition { id, transition } => {
                    let transition = match transition {
                        RunAutoTransition::Cut => Transition::Cut,
                        RunAutoTransition::Fade => Transition::Fade,
                    };
                    self.patch_section_auto(ItemId(id), Patch::Transition(transition));
                }
                RunIntent::AutoStart(id) => self.start_section_autoplay(ItemId(id), ctx),
                RunIntent::AutoStop => self.stop_section_autoplay(ctx),
                RunIntent::ToggleLock => self.toggle_run_lock(),
                RunIntent::Ready(intent) => self.apply_ready_intent(intent),
                RunIntent::Minimize => self.toggle_flag(super::Flag::Panel),
                intent @ (RunIntent::CheckToggle(_)
                | RunIntent::CheckRemove(_)
                | RunIntent::CheckAdd(_)) => self.change_checklist(intent),
                RunIntent::NewSection { after } => self.add_run_section(after.map(ItemId)),
                RunIntent::OneOpen => self.ui.state.one_section = !self.ui.state.one_section,
                RunIntent::CancelSection(id) => self.cancel_run_section(ItemId(id), ctx),
                RunIntent::SaveAsTemplate => self.open_template_from_run(),
                RunIntent::OverwriteTemplate => self.run_pending = Some(RunPending::Overwrite),
                RunIntent::Close => {
                    if self.wall_on_air() {
                        self.run_pending = Some(RunPending::Close);
                    } else {
                        self.close_run_order(ctx);
                    }
                }
                RunIntent::RenameSection { id, name } => {
                    self.rename_run_section(ItemId(id), &name);
                }
                RunIntent::RenameEvent(name) => self.rename_open_run(&name),
                RunIntent::Rename(id) => self.begin_item_rename(ItemId(id)),
                RunIntent::MoveTo { id, to } => self.move_item(ItemId(id), to),
                RunIntent::ShowFile(id) => self.reveal_run_file(ItemId(id)),
                RunIntent::Choose(pick) => self.run_pick = pick,
                RunIntent::Order(ids) => self.reorder_run(&ids),
                RunIntent::RemoveMany(ids) => {
                    self.run_pick.ids = ids;
                    if self.run_locked {
                        self.notice.info(self.tr.t("run-locked-notice"));
                    } else if self
                        .live
                        .is_some_and(|live| self.run_pick.ids.contains(&live.0))
                    {
                        self.run_pending = Some(RunPending::RemoveMany);
                    } else {
                        self.remove_chosen(ctx);
                    }
                }
                RunIntent::Remove(id) => {
                    let id = ItemId(id);
                    if self.live == Some(id) {
                        self.run_pending = Some(RunPending::RemoveLive(id));
                    } else if self.run_locked {
                        self.notice.info(self.tr.t("run-locked-notice"));
                    } else if super::run_fixed::fixed_of(&self.items, id) == Some(id) {
                        self.run_pending = Some(RunPending::RemoveFixed(id));
                    } else if !self.section_items(id).is_empty() {
                        self.run_pending = Some(RunPending::RemoveSection(id));
                    } else {
                        actions.push(Action::RemoveItem(id));
                    }
                }
                RunIntent::OpenAnnouncements => self.open_announcements(None),
                RunIntent::Add { section, library } => {
                    self.library_target = section.map(ItemId);
                    open_library(&mut self.floating, library);
                }
                RunIntent::SetTemplate { id, template } => {
                    actions.push(Action::SetItemTemplate {
                        item: ItemId(id),
                        template: template.map(patmos_library::TemplateId),
                    });
                    // The open song's "Modelo de letra" is also the song's own model. The centre
                    // "⋯" only opens for the selected row, so this is that song.
                    if self.selection_item() == Some(ItemId(id)) {
                        self.apply_song_intents(
                            vec![super::view::SongIntent::Model(template)],
                            actions,
                        );
                    }
                }
                RunIntent::SetEncaixe { id, mode } => {
                    self.write_item_encaixe(ItemId(id), mode, ctx)
                }
                RunIntent::SetVideoEnd { id, end } => {
                    self.set_item_video_end(ItemId(id), end, ctx);
                }
                RunIntent::EditSong(id) => self.edit_run_song(ItemId(id)),
                RunIntent::EditArrangement(id) => {
                    actions.push(Action::SelectItem {
                        id: ItemId(id),
                        double: false,
                    });
                    actions.push(Action::EditArrangement);
                }
                RunIntent::Record(id) => actions.push(Action::RecordItem(ItemId(id))),
                RunIntent::RenameDeck(id) => actions.push(Action::RenameDeck(ItemId(id))),
                RunIntent::SetDeckInterval { id, interval_ms } => {
                    actions.push(Action::SetDeckInterval {
                        item: ItemId(id),
                        interval_ms,
                    });
                }
                RunIntent::PromptDeckInterval(id) => {
                    actions.push(Action::PromptDeckInterval(ItemId(id)));
                }
                RunIntent::ToggleDeckLoop(id) => actions.push(Action::ToggleDeckLoop(ItemId(id))),
                RunIntent::ChooseBackground(id) => self.choose_song_background(ItemId(id), ctx),
                RunIntent::UseRunOrderBackground(id) => {
                    self.set_song_background(ItemId(id), None, ctx);
                }
                RunIntent::DropFiles { paths, into } => {
                    let into = match into {
                        RunFileSpot::Section(id) => Some(ItemId(id)),
                        RunFileSpot::Root => None,
                    };
                    // Minimized, it opens to show where the files went.
                    self.ui.state.visibility.panel = true;
                    self.drop_on_run_order(&paths, into);
                }
                RunIntent::DropRefused(why) => self.refuse_drop(why),
                RunIntent::ConfirmYes => match self.run_pending.take() {
                    Some(RunPending::Overwrite) => self.overwrite_run_template(),
                    Some(RunPending::RemoveLive(id) | RunPending::RemoveSection(id)) => {
                        self.remove_item(id, ctx);
                    }
                    Some(RunPending::RemoveMany) => self.remove_chosen(ctx),
                    Some(RunPending::RemoveFixed(id)) => {
                        let name = self.run_item_name(id);
                        let left = self.tr.t_args("run-removed-here", &[("name", name)]);
                        self.remove_items(&[id], left, ctx);
                    }
                    Some(RunPending::Close) => self.close_run_order(ctx),
                    Some(RunPending::DeleteLiveDeck(id)) => {
                        self.finish_delete_library_deck(id, ctx);
                        let gone = lock_library(&self.library)
                            .decks()
                            .map(|decks| decks.iter().all(|deck| deck.id != id))
                            .unwrap_or(false);
                        if gone {
                            self.end_live(ctx);
                        }
                    }
                    None => {}
                },
                RunIntent::ConfirmItemsToo => match self.run_pending.take() {
                    Some(RunPending::RemoveSection(id)) => {
                        let mut ids = vec![id];
                        ids.extend(self.section_items(id));
                        let left = self.run_left(self.run_item_name(id));
                        self.remove_items(&ids, left, ctx);
                    }
                    Some(RunPending::RemoveFixed(id)) => self.delete_fixed(id, ctx),
                    _ => {}
                },
                RunIntent::Pin(id) => {
                    if self.run_locked {
                        self.notice.info(self.tr.t("run-locked-notice"));
                    } else {
                        self.pin_section(ItemId(id));
                    }
                }
                RunIntent::Unpin(id) => {
                    if self.run_locked {
                        self.notice.info(self.tr.t("run-locked-notice"));
                    } else {
                        self.unpin_section(ItemId(id));
                    }
                }
                RunIntent::PlaceFixed(id) => self.place_fixed(ItemId(id)),
                RunIntent::ConfirmNo => self.run_pending = None,
            }
        }
    }

    /// Takes the chosen rows out in one step.
    fn remove_chosen(&mut self, ctx: &eframe::egui::Context) {
        let ids: Vec<ItemId> = self
            .items
            .iter()
            .map(RunItem::id)
            .filter(|id| self.run_pick.ids.contains(&id.0))
            .collect();
        let left = self.tr.t_count("run-removed-many", ids.len());
        self.remove_items(&ids, left, ctx);
        self.run_pick = patmos_core::Pick::default();
    }

    /// Writes the run order in this order, as one step for "Desfazer".
    fn reorder_run(&mut self, ids: &[i64]) {
        self.remember_run();
        let ids: Vec<ItemId> = ids.iter().copied().map(ItemId).collect();
        let written = lock_library(&self.library).reorder_items(self.event.id, &ids);
        let shown = match written {
            Ok(()) => self.reload_items(),
            Err(err) => {
                self.forget_run();
                Err(err)
            }
        };
        if let Err(err) = shown {
            self.notice.problem(library_notice(&self.tr, &err));
        }
    }

    /// The rows of a section, down to the next header. Empty for anything but a section.
    fn section_items(&self, header: ItemId) -> Vec<ItemId> {
        let mut rows = self.items.iter().skip_while(|item| item.id() != header);
        if !matches!(rows.next(), Some(RunItem::Section(_))) {
            return Vec::new();
        }
        rows.take_while(|item| !matches!(item, RunItem::Section(_)))
            .map(RunItem::id)
            .collect()
    }

    /// Opens the song page on the version this run-order item uses. A missing item, song or
    /// version does nothing.
    fn edit_run_song(&mut self, id: ItemId) {
        let Some(item) = self
            .items
            .iter()
            .find_map(|row| row.as_song().filter(|song| song.id == id).cloned())
        else {
            return;
        };
        let version = {
            let library = lock_library(&self.library);
            match item.version {
                Some(version) => {
                    if library.song_of_version(version).ok() != Some(item.song) {
                        return;
                    }
                    version
                }
                None => {
                    let Ok(versions) = library.versions(item.song) else {
                        return;
                    };
                    let Some(first) = versions.first() else {
                        return;
                    };
                    first.id
                }
            }
        };
        self.ask_editor(super::song_detail::EditorRequest::Edit(version));
    }

    /// Opens the system file manager on this item's media file. A deck uses its first image.
    fn reveal_run_file(&mut self, id: ItemId) {
        let media = self
            .items
            .iter()
            .find(|item| item.id() == id)
            .and_then(|item| match item {
                RunItem::Image(image) => Some(image.media),
                RunItem::Video(video) => Some(video.media),
                RunItem::Deck(deck) => deck.images.first().copied(),
                RunItem::Song(_) | RunItem::Announcement(_) | RunItem::Section(_) => None,
            });
        let Some(media) = media else {
            return;
        };
        let path = self
            .media
            .iter()
            .find(|row| row.id == media)
            .map(|row| row.path.clone());
        let Some(path) = path else {
            return;
        };
        if let Err(err) = crate::reveal::show_in_folder(&path) {
            self.notice.problem({
                log::warn!("show in folder: {err}");
                self.tr.t("show-in-folder-failed")
            });
        }
    }

    fn toggle_run_lock(&mut self) {
        let locked = !self.run_locked;
        let set = lock_library(&self.library).set_event_locked(self.event.id, locked);
        match set {
            Ok(()) => self.run_locked = locked,
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// A new section after `after` and its items; with `None`, at the end.
    fn add_run_section(&mut self, after: Option<ItemId>) {
        let name = default_section_title(&self.tr, &self.items);
        let at = match after {
            Some(section) => Some(super::library_panel::insert_index(
                &self.items,
                Some(section),
            )),
            // Before the fixed sections that close the run order, when something else comes
            // before them.
            None => (!super::run_fixed::only_fixed(&self.items))
                .then(|| super::run_fixed::closing(&self.items))
                .flatten(),
        };
        self.remember_run();
        let added = lock_library(&self.library).add_section(self.event.id, &name, at);
        match added {
            Ok(id) => {
                self.run_name_edit = Some(id);
                self.run_new_section = Some(id);
                self.library_target = Some(id);
                self.after_run_change(Ok(()));
            }
            Err(err) => {
                self.forget_run();
                self.after_run_change(Err(err));
            }
        }
    }

    /// Esc in the name of the section just made: the run order is as it was before it.
    fn cancel_run_section(&mut self, item: ItemId, ctx: &eframe::egui::Context) {
        if self.run_new_section.take() == Some(item) {
            self.undo_run(ctx);
        }
    }

    fn rename_run_section(&mut self, item: ItemId, name: &str) {
        // Making a section and naming it is one step for "Desfazer".
        let new = self.run_new_section.take() == Some(item);
        if !new {
            self.remember_run();
        }
        let renamed = lock_library(&self.library).rename_section(item, name);
        if renamed.is_err() && !new {
            self.forget_run();
        }
        self.after_run_change(renamed);
    }

    fn overwrite_run_template(&mut self) {
        let done = lock_library(&self.library).overwrite_run_template(self.event.id);
        if let Err(err) = done {
            self.notice.problem(library_notice(&self.tr, &err));
        }
    }

    /// Gives an item a background of its own, or the run order's with `None`. The wall changes
    /// only when that item is on air.
    pub(in crate::app) fn set_song_background(
        &mut self,
        item: ItemId,
        media: Option<patmos_library::MediaId>,
        ctx: &eframe::egui::Context,
    ) {
        let had_look = self.item_looks.remove(&item).is_some();
        if had_look {
            self.wear_item_looks();
        }
        if self.item_backgrounds.get(&item).copied() == media {
            if had_look && self.live == Some(item) {
                self.sync_background(ctx);
            }
            return;
        }
        self.remember_run();
        let written = lock_library(&self.library).set_item_background(item, media);
        if let Err(err) = written {
            self.forget_run();
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        match media {
            Some(media) => self.item_backgrounds.insert(item, media),
            None => self.item_backgrounds.remove(&item),
        };
        if self.live == Some(item) {
            self.sync_background(ctx);
        }
    }

    /// Gives an item a fundo animado look of its own. The wall changes only when that item is
    /// on air.
    pub(in crate::app) fn set_song_look(
        &mut self,
        item: ItemId,
        look: u64,
        ctx: &eframe::egui::Context,
    ) {
        if self.item_looks.get(&item) == Some(&look) || !self.backdrop.has_look(look) {
            return;
        }
        self.set_song_background(item, None, ctx);
        self.item_looks.insert(item, look);
        self.wear_item_looks();
        if self.live == Some(item) {
            self.sync_background(ctx);
        }
    }

    pub(in crate::app) fn wear_item_looks(&mut self) {
        let songs = self
            .song_backgrounds
            .values()
            .filter_map(|background| match background {
                patmos_library::SongBackground::Look(look) => Some(*look),
                patmos_library::SongBackground::Media(_) => None,
            });
        let worn = self.item_looks.values().copied().chain(songs).collect();
        self.backdrop.wear(worn);
    }

    /// A deleted look leaves the songs that wore it with the run order's background.
    pub(in crate::app) fn drop_deleted_looks(&mut self, ctx: &eframe::egui::Context) {
        let gone: Vec<_> = self
            .song_backgrounds
            .iter()
            .filter(|(_, background)| {
                matches!(background, patmos_library::SongBackground::Look(look)
                    if !self.backdrop.has_look(*look))
            })
            .map(|(song, _)| *song)
            .collect();
        for song in &gone {
            self.set_library_song_background(*song, None, ctx);
        }
        let before = self.item_looks.len();
        let backdrop = &self.backdrop;
        self.item_looks.retain(|_, look| backdrop.has_look(*look));
        if self.item_looks.len() != before {
            self.wear_item_looks();
            self.sync_background(ctx);
        }
    }

    fn after_run_change(&mut self, result: Result<(), LibraryError>) {
        match result {
            Ok(()) => {
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Back to the free run order (see `run_setup`).
    fn close_run_order(&mut self, ctx: &eframe::egui::Context) {
        self.go_free(ctx);
    }
}

/// "Seção N" / "Section N" for the smallest free N in this roteiro.
pub(in crate::app) fn default_section_title(tr: &crate::i18n::Tr, items: &[RunItem]) -> String {
    let n = next_section_number(
        items.iter().filter_map(|item| match item {
            RunItem::Section(section) => Some((section.name.as_str(), section.special)),
            _ => None,
        }),
        |n| tr.t_args("section-default-name", &[("n", n.to_string())]),
    );
    tr.t_args("section-default-name", &[("n", n.to_string())])
}

/// Smallest positive integer whose default title is not already the exact title of a section.
/// `special` sections (Anúncios) are skipped. `name_of` is the Fluent default for that number.
pub(crate) fn next_section_number<'a>(
    sections: impl IntoIterator<Item = (&'a str, bool)>,
    name_of: impl Fn(u32) -> String,
) -> u32 {
    let used: Vec<&str> = sections
        .into_iter()
        .filter(|(_, special)| !special)
        .map(|(title, _)| title)
        .collect();
    let mut n = 1;
    loop {
        let name = name_of(n);
        if !used.contains(&name.as_str()) {
            return n;
        }
        n += 1;
    }
}

fn open_library(floating: &mut Floating, library: RunLibrary) {
    floating.open_topic(match library {
        RunLibrary::All | RunLibrary::Looks => Topic::Library,
        RunLibrary::Songs => Topic::Songs,
        RunLibrary::Media => Topic::Media,
        RunLibrary::Slides => Topic::Slides,
        RunLibrary::Announcements => Topic::Announcements,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_section_number_is_the_smallest_free_default() {
        let pt = crate::i18n::Tr::new("pt-BR");
        let en = crate::i18n::Tr::new("en");
        let number = |tr: &crate::i18n::Tr, sections: &[(&str, bool)]| {
            next_section_number(sections.iter().copied(), |n| {
                tr.t_args("section-default-name", &[("n", n.to_string())])
            })
        };
        assert_eq!(number(&pt, &[]), 1, "an empty roteiro starts at 1");
        assert_eq!(number(&pt, &[("Seção 1", false)]), 2);
        assert_eq!(
            number(&pt, &[("Louvor", false)]),
            1,
            "a renamed default frees 1"
        );
        assert_eq!(
            number(&pt, &[("Seção 1", false), ("Seção 3", false)]),
            2,
            "a gap is filled before a higher number"
        );
        assert_eq!(
            number(&pt, &[("Seção 1", true)]),
            1,
            "Anúncios does not consume a number"
        );
        assert_eq!(number(&en, &[("Section 1", false)]), 2);
        assert_eq!(number(&en, &[("Section 1", true)]), 1);
    }

    #[test]
    fn each_library_button_opens_its_own_panel() {
        let mut floating = Floating::default();
        for (library, topic) in [
            (RunLibrary::All, Topic::Library),
            (RunLibrary::Songs, Topic::Songs),
            (RunLibrary::Media, Topic::Media),
            (RunLibrary::Slides, Topic::Slides),
            (RunLibrary::Announcements, Topic::Announcements),
        ] {
            open_library(&mut floating, library);
            assert_eq!(floating.topic(), Some(topic));
        }
    }

    fn checklist_app() -> (super::super::PatmosApp, eframe::egui::Context) {
        let (app, _) = super::super::tests::app_on(
            patmos_library::Library::open_in_memory().expect("library"),
        );
        (app, eframe::egui::Context::default())
    }

    fn texts(app: &super::super::PatmosApp) -> Vec<(String, bool)> {
        app.run_data().checks
    }

    #[test]
    fn the_checklist_intents_add_tick_and_remove_even_when_locked() {
        let (mut app, ctx) = checklist_app();
        let mut actions = Vec::new();
        let mut run = |app: &mut super::super::PatmosApp, intents| {
            app.apply_run_intents(intents, &mut actions, &ctx);
        };
        run(
            &mut app,
            vec![
                RunIntent::CheckAdd("  Ligar o projetor ".into()),
                RunIntent::CheckAdd("Testar o som".into()),
                RunIntent::CheckAdd("   ".into()),
            ],
        );
        assert_eq!(
            texts(&app),
            [
                ("Ligar o projetor".to_owned(), false),
                ("Testar o som".to_owned(), false)
            ],
            "trimmed, and a blank one is dropped without a notice"
        );
        assert!(app.notice.is_none());
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.run_locked = true;
        run(&mut app, vec![RunIntent::CheckToggle(1)]);
        assert_eq!(texts(&app)[1], ("Testar o som".to_owned(), true));
        run(&mut app, vec![RunIntent::CheckAdd("Chave".into())]);
        run(&mut app, vec![RunIntent::CheckRemove(0)]);
        assert_eq!(
            texts(&app),
            [
                ("Testar o som".to_owned(), true),
                ("Chave".to_owned(), false)
            ]
        );
        run(&mut app, vec![RunIntent::CheckToggle(1)]);
        run(&mut app, vec![RunIntent::CheckToggle(1)]);
        assert!(!texts(&app)[1].1, "a second click unticks");
    }

    #[test]
    fn kinds_follow_the_run_item() {
        use patmos_library::SectionItem;
        let section = RunItem::Section(SectionItem {
            id: ItemId(1),
            name: "Louvor".into(),
            auto: None,
            special: false,
            fixed: false,
        });
        assert_eq!(kind_of(&section), RunKind::Section);
    }
}
