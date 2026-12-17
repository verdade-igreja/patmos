//! The announcements of the new interface: the sheet's data and what its intents do, publishing
//! from the sheet or a run-order row, and stopping (the sheet, the F6 button, the F6 key).
//!
//! The view (`view::announcements`) takes plain data and returns intents. Everything that reads
//! the library or the on-air state happens here. What is on air lives in `Shared::on_air`, so the
//! output window and the live monitor draw it.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{AnnounceMotion, AnnouncePos, DEFAULT_DURATION_SECS};
use patmos_library::{Announcement, ItemId, LibraryError, RunItem};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::shared::{Shared, with_shared};
use super::view::{
    AnnounceAir, AnnounceEntry, AnnounceIntent, AnnounceLeft, AnnounceState, Sheet, parse_secs,
};
use super::{library_notice, lock_library};

/// Name and text typed for one announcement and not saved yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Draft {
    id: i64,
    name: String,
    text: String,
}

/// What the sheet remembers across a restart (`ui_draft_announcement`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Saved {
    selected: Option<i64>,
    pos: String,
    motion: String,
    secs: Option<u32>,
    draft: Option<Draft>,
}

/// The sheet: the library (cached), the one chosen, its draft, and how the next one shows.
#[derive(Clone, Debug)]
pub(in crate::app) struct AnnounceSheet {
    items: Vec<Announcement>,
    selected: Option<i64>,
    draft: Option<Draft>,
    pos: AnnouncePos,
    motion: AnnounceMotion,
    /// `None`: until stopped.
    secs: Option<u32>,
    secs_text: String,
}

fn pos_name(pos: AnnouncePos) -> &'static str {
    match pos {
        AnnouncePos::Top => "top",
        AnnouncePos::Centre => "centre",
        AnnouncePos::Bottom => "bottom",
    }
}

fn pos_from(name: &str) -> Option<AnnouncePos> {
    AnnouncePos::ALL
        .into_iter()
        .find(|pos| pos_name(*pos) == name)
}

fn motion_name(motion: AnnounceMotion) -> &'static str {
    match motion {
        AnnounceMotion::Still => "still",
        AnnounceMotion::Scrolling => "scrolling",
    }
}

fn motion_from(name: &str) -> Option<AnnounceMotion> {
    [AnnounceMotion::Still, AnnounceMotion::Scrolling]
        .into_iter()
        .find(|motion| motion_name(*motion) == name)
}

fn secs_text(secs: Option<u32>) -> String {
    secs.map(|n| n.to_string()).unwrap_or_default()
}

impl AnnounceSheet {
    /// The library and what was saved last. A saved choice that no longer fits (an announcement
    /// that is gone, an unknown name) falls back to the default.
    pub(in crate::app) fn load(items: Vec<Announcement>, saved: Option<&Value>) -> Self {
        let saved: Option<Saved> =
            saved.and_then(|value| match serde_json::from_value(value.clone()) {
                Ok(saved) => Some(saved),
                Err(err) => {
                    log::warn!("announcement sheet state: {err}");
                    None
                }
            });
        let exists = |id: i64| items.iter().any(|item| item.id == id);
        let secs = saved
            .as_ref()
            .map_or(Some(DEFAULT_DURATION_SECS), |saved| saved.secs);
        let selected = saved
            .as_ref()
            .and_then(|saved| saved.selected)
            .filter(|id| exists(*id));
        let draft = saved
            .as_ref()
            .and_then(|saved| saved.draft.clone())
            .filter(|draft| Some(draft.id) == selected);
        let mut sheet = Self {
            pos: saved
                .as_ref()
                .and_then(|saved| pos_from(&saved.pos))
                .unwrap_or(AnnouncePos::Top),
            motion: saved
                .as_ref()
                .and_then(|saved| motion_from(&saved.motion))
                .unwrap_or(AnnounceMotion::Scrolling),
            secs,
            secs_text: secs_text(secs),
            items,
            selected,
            draft,
        };
        sheet.settle();
        sheet
    }

    pub(in crate::app) fn to_value(&self) -> Value {
        let saved = Saved {
            selected: self.selected,
            pos: pos_name(self.pos).to_owned(),
            motion: motion_name(self.motion).to_owned(),
            secs: self.secs,
            draft: self.draft.clone(),
        };
        // Strings and numbers only: serialising cannot fail.
        serde_json::to_value(saved).unwrap_or(Value::Null)
    }

    /// The saved text of a library announcement.
    pub(in crate::app) fn text_of(&self, id: i64) -> Option<&str> {
        self.items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.text.as_str())
    }

    /// The name the run order shows for an announcement.
    pub(in crate::app) fn name_of(&self, id: i64) -> Option<&str> {
        self.items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.name.as_str())
    }

    /// Chooses the first announcement when the chosen one is gone or none was chosen.
    fn settle(&mut self) {
        if !self
            .selected
            .is_some_and(|id| self.items.iter().any(|item| item.id == id))
        {
            self.selected = self.items.first().map(|item| item.id);
            self.draft = None;
        }
    }

    fn current(&self) -> Option<&Announcement> {
        let id = self.selected?;
        self.items.iter().find(|item| item.id == id)
    }

    pub(in crate::app) fn name(&self) -> &str {
        match (&self.draft, self.current()) {
            (Some(draft), _) => &draft.name,
            (None, Some(item)) => &item.name,
            (None, None) => "",
        }
    }

    fn text(&self) -> &str {
        match (&self.draft, self.current()) {
            (Some(draft), _) => &draft.text,
            (None, Some(item)) => &item.text,
            (None, None) => "",
        }
    }

    pub(in crate::app) fn dirty(&self) -> bool {
        self.current()
            .is_some_and(|item| self.name() != item.name || self.text() != item.text)
    }

    /// The draft of the chosen announcement, made from what is saved when there is none.
    fn draft_mut(&mut self) -> Option<&mut Draft> {
        let item = self.current()?.clone();
        Some(self.draft.get_or_insert(Draft {
            id: item.id,
            name: item.name,
            text: item.text,
        }))
    }

    fn select(&mut self, id: i64) {
        if self.selected != Some(id) {
            self.selected = Some(id);
            self.draft = None;
        }
    }

    fn set_secs(&mut self, secs: Option<u32>) {
        self.secs = secs;
        self.secs_text = secs_text(secs);
    }
}

/// What the sheet shows now, copied out of the application so the view can borrow it.
pub(in crate::app) struct AnnounceData {
    items: Vec<(i64, String)>,
    air: Vec<(u64, String, AnnouncePos, AnnounceLeft)>,
    selected: Option<i64>,
    name: String,
    text: String,
    dirty: bool,
    pos: AnnouncePos,
    motion: AnnounceMotion,
    secs: Option<u32>,
    secs_text: String,
    locked: bool,
}

impl AnnounceData {
    pub(in crate::app) fn entries(&self) -> Vec<AnnounceEntry<'_>> {
        self.items
            .iter()
            .map(|(id, name)| AnnounceEntry { id: *id, name })
            .collect()
    }

    pub(in crate::app) fn air(&self) -> Vec<AnnounceAir<'_>> {
        self.air
            .iter()
            .map(|(key, title, pos, left)| AnnounceAir {
                key: *key,
                title,
                pos: *pos,
                left: *left,
            })
            .collect()
    }

    pub(in crate::app) fn state<'a>(
        &'a self,
        entries: &'a [AnnounceEntry<'a>],
        air: &'a [AnnounceAir<'a>],
    ) -> AnnounceState<'a> {
        AnnounceState {
            items: entries,
            selected: self.selected,
            name: &self.name,
            text: &self.text,
            dirty: self.dirty,
            pos: self.pos,
            motion: self.motion,
            secs: self.secs,
            secs_text: &self.secs_text,
            air,
            locked: self.locked,
        }
    }
}

/// Stops every announcement on air and asks both windows to redraw. True when any was on air.
/// The operator window, the output window and the F6 button all come here.
pub(in crate::app) fn stop_all(
    shared: &Mutex<Shared>,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) -> bool {
    let stopped = with_shared(shared, |shared| shared.on_air.stop_all());
    if stopped {
        ctx.request_repaint();
        ctx.request_repaint_of(output_id);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    stopped
}

impl super::PatmosApp {
    /// The library of announcements, read again after a change.
    pub(in crate::app) fn reload_announcements(&mut self) {
        match lock_library(&self.library).announcements() {
            Ok(items) => {
                self.announce.items = items;
                self.announce.settle();
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// What the sheet shows, when it is open.
    pub(in crate::app) fn announce_data(&mut self) -> Option<AnnounceData> {
        if self.floating.sheet() != Some(Sheet::Announcements) {
            return None;
        }
        self.announce.settle();
        let now = Instant::now();
        let on_air = with_shared(&self.shared, |shared| {
            shared.on_air.expire(now);
            shared.on_air.entries().to_vec()
        });
        let air = on_air
            .into_iter()
            .map(|entry| {
                let left = match entry.ends_at {
                    None => AnnounceLeft::Forever,
                    Some(end) => AnnounceLeft::Secs(
                        end.saturating_duration_since(now).as_secs_f64().ceil() as u64,
                    ),
                };
                (entry.key, entry.name, entry.pos, left)
            })
            .collect();
        let sheet = &self.announce;
        Some(AnnounceData {
            items: sheet
                .items
                .iter()
                .map(|item| (item.id, item.name.clone()))
                .collect(),
            air,
            selected: sheet.selected,
            name: sheet.name().to_owned(),
            text: sheet.text().to_owned(),
            dirty: sheet.dirty(),
            pos: sheet.pos,
            motion: sheet.motion,
            secs: sheet.secs,
            secs_text: sheet.secs_text.clone(),
            locked: self.run_locked,
        })
    }

    /// Keeps the countdown of an entry on air moving while the sheet is open.
    pub(in crate::app) fn announce_repaint(&self, ctx: &egui::Context, open: bool) {
        if open && with_shared(&self.shared, |shared| !shared.on_air.is_empty()) {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// The key of the entry on air for each announcement, to turn a row's button into "Parar".
    pub(in crate::app) fn on_air_keys(&self) -> Vec<(i64, u64)> {
        with_shared(&self.shared, |shared| {
            shared
                .on_air
                .entries()
                .iter()
                .map(|entry| (entry.announcement, entry.key))
                .collect()
        })
    }

    /// Opens the sheet on one announcement (a double click on its row).
    pub(in crate::app) fn open_announcements(&mut self, id: Option<i64>) {
        if let Some(id) = id
            && self.announce.items.iter().any(|item| item.id == id)
        {
            self.announce.select(id);
        }
        self.floating.open_sheet(Sheet::Announcements);
    }

    /// The announcement a run-order row refers to.
    pub(in crate::app) fn announcement_of_item(&self, item: ItemId) -> Option<i64> {
        self.items.iter().find_map(|row| match row {
            RunItem::Announcement(row) if row.id == item => Some(row.announcement),
            _ => None,
        })
    }

    /// Puts the library announcement on air with the sheet's position, style and time. A blank
    /// text is not published.
    pub(in crate::app) fn publish_announcement(&mut self, id: i64, ctx: &egui::Context) {
        let Some(item) = self
            .announce
            .items
            .iter()
            .find(|item| item.id == id)
            .cloned()
        else {
            return;
        };
        let duration = self
            .announce
            .secs
            .map(|secs| Duration::from_secs(u64::from(secs)));
        let (pos, motion) = (self.announce.pos, self.announce.motion);
        let published = with_shared(&self.shared, |shared| {
            shared
                .on_air
                .publish(
                    item.id,
                    &item.name,
                    &item.text,
                    pos,
                    motion,
                    duration,
                    Instant::now(),
                )
                .is_some()
        });
        if !published {
            return;
        }
        let marked = lock_library(&self.library).mark_announcement_used(id);
        if let Err(err) = marked {
            self.notice = Some(library_notice(&self.tr, &err));
        }
        self.reload_announcements();
        ctx.request_repaint();
        ctx.request_repaint_of(self.output_id);
    }

    /// Stops one entry on air.
    pub(in crate::app) fn stop_announcement(&mut self, key: u64, ctx: &egui::Context) {
        let stopped = with_shared(&self.shared, |shared| shared.on_air.stop(key));
        if stopped {
            ctx.request_repaint();
            ctx.request_repaint_of(self.output_id);
        }
    }

    /// F6 and the bar button.
    pub(in crate::app) fn stop_announcements(&mut self, ctx: &egui::Context) {
        stop_all(&self.shared, ctx, self.output_id);
    }

    /// Writes the draft. False when it could not be saved (the notice says why).
    fn save_announcement(&mut self) -> bool {
        if !self.announce.dirty() {
            return true;
        }
        let (Some(id), name, text) = (
            self.announce.selected,
            self.announce.name().to_owned(),
            self.announce.text().to_owned(),
        ) else {
            return false;
        };
        let saved = lock_library(&self.library).update_announcement(id, &name, &text);
        match saved {
            Ok(()) => {
                self.announce.draft = None;
                self.reload_announcements();
                true
            }
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                false
            }
        }
    }

    /// Adds the chosen announcement to the "Anúncios" section of the open run order. A locked
    /// run order says so in the notice unless `quiet`.
    fn add_announcement_to_run(&mut self, id: i64, quiet: bool) -> bool {
        let section = self.tr.t("run-announce-section");
        let added =
            lock_library(&self.library).add_announcement_to_run(self.event.id, id, &section);
        let result = match added {
            Ok(_) => self.reload_items(),
            Err(err) => Err(err),
        };
        self.reload_announcements();
        match result {
            Ok(()) => true,
            Err(LibraryError::EventLocked) if quiet => false,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                false
            }
        }
    }

    fn new_announcement(&mut self) {
        let base = self.tr.t("an-new-name");
        let mut name = base.clone();
        let mut n = 1;
        let added = loop {
            let added = lock_library(&self.library).add_announcement(&name);
            match added {
                Err(LibraryError::Duplicate(_)) => {
                    n += 1;
                    name = format!("{base} {n}");
                }
                other => break other,
            }
        };
        match added {
            Ok(id) => {
                self.reload_announcements();
                self.announce.selected = Some(id);
                self.announce.draft = None;
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    fn delete_announcement(&mut self) {
        let Some(id) = self.announce.selected else {
            return;
        };
        let deleted = lock_library(&self.library).delete_announcement(id);
        match deleted {
            Ok(()) => {
                self.announce.selected = None;
                self.announce.draft = None;
                self.reload_announcements();
                if let Err(err) = self.reload_items() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.notice = Some(library_notice(&self.tr, &err)),
        }
    }

    /// Applies what the sheet asked for.
    pub(in crate::app) fn apply_announce_intents(
        &mut self,
        intents: Vec<AnnounceIntent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            match intent {
                AnnounceIntent::Select(id) => self.announce.select(id),
                AnnounceIntent::New => self.new_announcement(),
                AnnounceIntent::Delete => self.delete_announcement(),
                AnnounceIntent::Name(name) => {
                    if let Some(draft) = self.announce.draft_mut() {
                        draft.name = name;
                    }
                }
                AnnounceIntent::Text(text) => {
                    if let Some(draft) = self.announce.draft_mut() {
                        draft.text = text;
                    }
                }
                AnnounceIntent::Save => {
                    self.save_announcement();
                }
                AnnounceIntent::Pos(pos) => self.announce.pos = pos,
                AnnounceIntent::Motion(motion) => self.announce.motion = motion,
                AnnounceIntent::Secs(secs) => self.announce.set_secs(secs),
                AnnounceIntent::SecsText(text) => self.announce.secs_text = text,
                AnnounceIntent::SecsCommit => match parse_secs(&self.announce.secs_text) {
                    Some(secs) => self.announce.set_secs(Some(secs)),
                    None => {
                        let secs = self.announce.secs;
                        self.announce.secs_text = secs_text(secs);
                    }
                },
                AnnounceIntent::Add => {
                    if self.save_announcement()
                        && let Some(id) = self.announce.selected
                    {
                        self.add_announcement_to_run(id, false);
                    }
                }
                AnnounceIntent::Publish => {
                    if self.save_announcement()
                        && let Some(id) = self.announce.selected
                    {
                        // A locked run order does not stop the announcement from going out.
                        self.add_announcement_to_run(id, true);
                        self.publish_announcement(id, ctx);
                    }
                }
                AnnounceIntent::Stop(key) => self.stop_announcement(key, ctx),
                AnnounceIntent::StopAll => self.stop_announcements(ctx),
            }
        }
    }

    /// Loads the library of announcements and the saved sheet state at start.
    pub(in crate::app) fn load_announce_sheet(
        library: &patmos_library::Library,
        saved: Option<&Value>,
    ) -> (AnnounceSheet, bool) {
        let items = library.announcements().unwrap_or_else(|err| {
            log::warn!("announcements: {err}");
            Vec::new()
        });
        let sheet = AnnounceSheet::load(items, saved);
        let lost = saved.is_some_and(|value| {
            value.get("draft").is_some_and(|draft| !draft.is_null()) && sheet.draft.is_none()
        });
        (sheet, lost)
    }
}

#[cfg(test)]
mod tests {
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::view::{RunIntent, Sheet, ViewerIntent};
    use super::*;

    fn app() -> (super::super::PatmosApp, egui::Context) {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        (app, egui::Context::default())
    }

    fn add(app: &mut super::super::PatmosApp, name: &str, text: &str) -> i64 {
        let id = {
            let mut library = lock_library(&app.library);
            let id = library.add_announcement(name).expect("announcement");
            library.update_announcement(id, name, text).expect("text");
            id
        };
        app.reload_announcements();
        id
    }

    fn items_named(app: &super::super::PatmosApp) -> Vec<String> {
        app.items
            .iter()
            .map(|item| super::super::sidebar::run_item_label(app, item).0)
            .collect()
    }

    fn type_into(app: &mut super::super::PatmosApp, ctx: &egui::Context, name: &str, text: &str) {
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Name(name.to_owned()),
                AnnounceIntent::Text(text.to_owned()),
            ],
            ctx,
        );
    }

    #[test]
    fn name_and_text_are_a_draft_until_saved_and_a_save_renames_the_run_order() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol aceso");
        app.apply_announce_intents(vec![AnnounceIntent::Add], &ctx);
        assert_eq!(items_named(&app), ["Anúncios", "Carro"]);

        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        assert!(!app.announce.dirty());
        type_into(&mut app, &ctx, "Carro azul", "Farol aceso");
        assert!(app.announce.dirty(), "a different name is a draft");
        assert_eq!(app.announce.name(), "Carro azul");
        assert_eq!(app.announce.items[0].name, "Carro", "nothing is saved yet");
        assert_eq!(items_named(&app)[1], "Carro");

        // Choosing another announcement drops the draft.
        let other = add(&mut app, "Porta", "Fechar a porta");
        app.apply_announce_intents(vec![AnnounceIntent::Select(other)], &ctx);
        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        assert!(!app.announce.dirty());
        assert_eq!(app.announce.name(), "Carro");

        type_into(&mut app, &ctx, "Carro azul", "Farol aceso");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert!(!app.announce.dirty());
        assert_eq!(app.announce.name(), "Carro azul");
        assert_eq!(
            items_named(&app)[1],
            "Carro azul",
            "renamed in the run order"
        );
    }

    #[test]
    fn a_save_that_the_library_refuses_keeps_the_draft_and_says_why() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        add(&mut app, "Porta", "Porta");
        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        type_into(&mut app, &ctx, "Porta", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert!(app.announce.dirty(), "the draft stays");
        assert!(app.notice.is_some());
        app.notice = None;
        type_into(&mut app, &ctx, "  ", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert!(app.notice.is_some(), "an empty name is refused");
        assert_eq!(
            app.announce.items.iter().find(|i| i.id == id).unwrap().name,
            "Carro"
        );
    }

    #[test]
    fn a_new_announcement_gets_a_free_name_and_is_chosen() {
        let (mut app, ctx) = app();
        app.apply_announce_intents(vec![AnnounceIntent::New, AnnounceIntent::New], &ctx);
        let names: Vec<&str> = app.announce.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Novo anúncio 2", "Novo anúncio"]);
        assert_eq!(app.announce.selected, Some(app.announce.items[0].id));
    }

    #[test]
    fn adding_goes_into_the_special_section_made_once_and_made_again_after_a_removal() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        let b = add(&mut app, "Porta", "Porta");
        app.apply_announce_intents(vec![AnnounceIntent::Select(a), AnnounceIntent::Add], &ctx);
        app.apply_announce_intents(vec![AnnounceIntent::Select(b), AnnounceIntent::Add], &ctx);
        assert_eq!(items_named(&app), ["Anúncios", "Carro", "Porta"]);
        let special = |app: &super::super::PatmosApp| {
            app.items
                .iter()
                .filter(|item| matches!(item, RunItem::Section(s) if s.special))
                .count()
        };
        assert_eq!(special(&app), 1);
        // The data of the row: yellow edge on the header, nothing else is special.
        let data = app.run_data();
        let rows = data.rows();
        assert!(rows[0].special && !rows[1].special && !rows[2].special);

        let head = app.items[0].id();
        lock_library(&app.library).remove_item(head).unwrap();
        app.reload_items().unwrap();
        app.apply_announce_intents(vec![AnnounceIntent::Add], &ctx);
        assert_eq!(special(&app), 1, "the next announcement makes it again");
        assert_eq!(app.items.len(), 4);
    }

    #[test]
    fn a_locked_run_order_refuses_adding_but_still_publishes() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.run_locked = true;
        app.apply_announce_intents(vec![AnnounceIntent::Add], &ctx);
        assert!(app.items.is_empty());
        assert!(
            app.notice.is_some(),
            "the notice says the run order is locked"
        );
        app.notice = None;
        app.apply_announce_intents(vec![AnnounceIntent::Publish], &ctx);
        assert!(app.items.is_empty(), "not added");
        assert!(app.notice.is_none());
        assert!(with_shared(&app.shared, |s| s
            .on_air
            .contains_announcement(id)));
    }

    #[test]
    fn publishing_from_the_sheet_also_adds_it_and_uses_the_sheets_choices() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Pos(AnnouncePos::Bottom),
                AnnounceIntent::Motion(AnnounceMotion::Still),
                AnnounceIntent::Secs(Some(10)),
                AnnounceIntent::Publish,
            ],
            &ctx,
        );
        assert_eq!(items_named(&app), ["Anúncios", "Carro"]);
        let entries = with_shared(&app.shared, |s| s.on_air.entries().to_vec());
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert_eq!(entry.announcement, id);
        assert_eq!(entry.pos, AnnouncePos::Bottom);
        assert_eq!(entry.motion, AnnounceMotion::Still);
        assert_eq!(
            entry.ends_at.map(|end| end - entry.started),
            Some(Duration::from_secs(10))
        );
        assert_eq!(entry.text, "Farol");
    }

    #[test]
    fn publishing_saves_a_draft_first_and_copies_the_text() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        type_into(&mut app, &ctx, "Carro", "Farol e lanterna");
        app.apply_announce_intents(vec![AnnounceIntent::Publish], &ctx);
        assert!(!app.announce.dirty());
        let text = |app: &super::super::PatmosApp| {
            with_shared(&app.shared, |s| s.on_air.entries()[0].text.clone())
        };
        assert_eq!(text(&app), "Farol e lanterna", "the draft was saved first");
        type_into(&mut app, &ctx, "Carro", "Outro texto");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert_eq!(
            text(&app),
            "Farol e lanterna",
            "editing later does not change the screen"
        );
    }

    #[test]
    fn a_blank_text_is_not_published() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Vazio", "  ");
        app.publish_announcement(id, &ctx);
        assert!(with_shared(&app.shared, |s| s.on_air.is_empty()));
    }

    #[test]
    fn a_selected_row_publishes_and_stops_from_the_centre() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Select(id), AnnounceIntent::Add], &ctx);
        let row = app.items[1].id();
        assert_eq!(app.announcement_of_item(row), Some(id));
        let mut actions = Vec::new();

        // A single click only selects the row.
        app.apply_run_intents(
            vec![RunIntent::Select {
                id: row.0,
                double: false,
            }],
            &mut actions,
            &ctx,
        );
        assert!(
            with_shared(&app.shared, |s| s.on_air.is_empty()),
            "a click never publishes"
        );
        assert_eq!(app.floating.sheet(), None);
        app.apply_actions(std::mem::take(&mut actions), &ctx);

        // The centre shows it. A click with the switch off selects; the card puts it on air.
        let centre = app
            .viewer_data(None, None)
            .expect("the centre shows the row");
        assert_eq!(centre.announcement(), Some((row.0, None)));
        app.preview_mode = true;
        app.apply_viewer_intents(
            vec![ViewerIntent::Slide {
                index: 0,
                double: false,
            }],
            None,
            &mut actions,
            &ctx,
        );
        assert!(
            with_shared(&app.shared, |s| s.on_air.is_empty()),
            "a click with the switch off does not publish"
        );
        assert_eq!(app.preview.as_ref().and_then(|slide| slide.row), Some(0));
        app.apply_viewer_intents(
            vec![ViewerIntent::Slide {
                index: 0,
                double: true,
            }],
            None,
            &mut actions,
            &ctx,
        );
        assert!(with_shared(&app.shared, |s| s
            .on_air
            .contains_announcement(id)));
        assert!(app.run_data().rows()[1].air.is_some());
        app.stop_announcements(&ctx);
        assert!(with_shared(&app.shared, |s| s.on_air.is_empty()));
        assert_eq!(app.run_data().rows()[1].air, None);
    }

    #[test]
    fn a_double_click_on_an_announcement_row_opens_the_sheet_on_it() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        let b = add(&mut app, "Porta", "Porta");
        app.apply_announce_intents(vec![AnnounceIntent::Select(a), AnnounceIntent::Add], &ctx);
        app.apply_announce_intents(vec![AnnounceIntent::Select(b)], &ctx);
        let row = app.items[1].id();
        let mut actions = Vec::new();
        app.apply_run_intents(
            vec![RunIntent::Select {
                id: row.0,
                double: true,
            }],
            &mut actions,
            &ctx,
        );
        assert_eq!(app.floating.sheet(), Some(Sheet::Announcements));
        assert_eq!(app.announce.selected, Some(a));
        assert!(with_shared(&app.shared, |s| s.on_air.is_empty()));
    }

    #[test]
    fn f6_and_the_bar_button_stop_everything_on_air_even_with_nothing_live() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        let b = add(&mut app, "Porta", "Porta");
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Pos(AnnouncePos::Top),
                AnnounceIntent::Select(a),
                AnnounceIntent::Publish,
                AnnounceIntent::Pos(AnnouncePos::Centre),
                AnnounceIntent::Select(b),
                AnnounceIntent::Publish,
            ],
            &ctx,
        );
        assert_eq!(with_shared(&app.shared, |s| s.on_air.entries().len()), 2);
        assert!(app.live.is_none());
        assert!(stop_all(&app.shared, &ctx, app.output_id));
        assert!(with_shared(&app.shared, |s| s.on_air.is_empty()));
        assert!(!stop_all(&app.shared, &ctx, app.output_id), "nothing left");
    }

    #[test]
    fn the_sheet_state_comes_back_after_a_restart() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let id;
        {
            let library = Library::open(&path).expect("library");
            let (mut app, _) = app_on(library);
            let ctx = egui::Context::default();
            id = add(&mut app, "Carro", "Farol");
            app.apply_announce_intents(
                vec![
                    AnnounceIntent::Select(id),
                    AnnounceIntent::Pos(AnnouncePos::Centre),
                    AnnounceIntent::Motion(AnnounceMotion::Still),
                    AnnounceIntent::Secs(None),
                ],
                &ctx,
            );
            type_into(&mut app, &ctx, "Carro azul", "Farol aceso");
            app.persist_ui();
        }
        let library = Library::open(&path).expect("reopen");
        let (app, _) = app_on(library);
        assert_eq!(app.announce.selected, Some(id));
        assert_eq!(app.announce.pos, AnnouncePos::Centre);
        assert_eq!(app.announce.motion, AnnounceMotion::Still);
        assert_eq!(app.announce.secs, None);
        assert_eq!(app.announce.name(), "Carro azul", "the draft is kept");
        assert!(app.announce.dirty());
    }

    #[test]
    fn the_number_field_commits_a_valid_number_and_restores_an_invalid_one() {
        let (mut app, ctx) = app();
        let go = |app: &mut super::super::PatmosApp, text: &str| {
            app.apply_announce_intents(
                vec![
                    AnnounceIntent::SecsText(text.to_owned()),
                    AnnounceIntent::SecsCommit,
                ],
                &ctx,
            );
        };
        go(&mut app, "45");
        assert_eq!(app.announce.secs, Some(45));
        go(&mut app, "0");
        assert_eq!(app.announce.secs, Some(45));
        assert_eq!(app.announce.secs_text, "45");
        go(&mut app, "3601");
        assert_eq!(app.announce.secs, Some(45));
        app.apply_announce_intents(vec![AnnounceIntent::Secs(None)], &ctx);
        assert_eq!(app.announce.secs_text, "");
        assert_eq!(app.announce.secs, None);
    }

    #[test]
    fn deleting_removes_the_rows_that_use_it() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Select(a), AnnounceIntent::Add], &ctx);
        assert_eq!(app.items.len(), 2);
        app.apply_announce_intents(vec![AnnounceIntent::Delete], &ctx);
        assert!(app.announce.items.is_empty());
        assert_eq!(items_named(&app), ["Anúncios"]);
    }
}
