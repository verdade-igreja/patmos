//! The announcements of the new interface: the Anúncios tab's data and what its intents do,
//! publishing from a run-order row, and stopping (F6).
//!
//! The view (`view::announcements` and the library page) takes plain data and returns intents.
//! Everything that reads the library or the on-air state happens here. What is on air lives in
//! `Shared::on_air`, so the output window and the live monitor draw it.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{AnnounceMotion, AnnouncePos, DEFAULT_DURATION_SECS};
use patmos_library::{Announcement, ItemId, LibraryError, RunItem};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::shared::{Shared, with_shared};
use super::view::{AnnounceIntent, Topic};
use super::{library_notice, lock_library};

/// Name and text typed for one announcement and not saved yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Draft {
    id: i64,
    name: String,
    text: String,
}

/// Where, how and how long one announcement shows. The library row stores only name and text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct Look {
    pub pos: AnnouncePos,
    pub motion: AnnounceMotion,
    pub secs: Option<u32>,
}

/// One row's look, written under `ui_draft_announcement`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct SavedLook {
    id: i64,
    pos: String,
    motion: String,
    secs: Option<u32>,
}

/// What the Anúncios tab remembers across a restart (`ui_draft_announcement`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Saved {
    selected: Option<i64>,
    pos: String,
    motion: String,
    secs: Option<u32>,
    draft: Option<Draft>,
    #[serde(default)]
    looks: Vec<SavedLook>,
}

/// The tab: the library (cached), the one chosen, its draft, and how each one shows.
#[derive(Clone, Debug)]
pub(in crate::app) struct AnnounceSheet {
    items: Vec<Announcement>,
    selected: Option<i64>,
    draft: Option<Draft>,
    pos: AnnouncePos,
    motion: AnnounceMotion,
    /// `None`: until stopped.
    secs: Option<u32>,
    looks: Vec<(i64, Look)>,
    /// A name or text field had focus after the last edit, so a later blur can write the draft.
    field_focused: bool,
    /// A new announcement's text field takes the keyboard when it is next drawn.
    pub(in crate::app) focus_text: bool,
}

/// How much of the text names an announcement nobody named.
const NAME_WORDS: usize = 4;
const NAME_CHARS: usize = 32;

fn first_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().take(NAME_WORDS).collect();
    let name: String = words.join(" ").chars().take(NAME_CHARS).collect();
    name.trim_end().to_owned()
}

/// Whether `name` is one the app gave: the placeholder or the first words of `text`, with or
/// without the number that keeps names apart.
fn is_auto_name(name: &str, text: &str, placeholder: &str) -> bool {
    let words = first_words(text);
    let plain = name
        .rsplit_once(' ')
        .filter(|(_, tail)| tail.parse::<u32>().is_ok())
        .map_or(name, |(head, _)| head);
    [name, plain]
        .iter()
        .any(|name| *name == placeholder || (!words.is_empty() && *name == words))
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

fn look_from(saved: &SavedLook) -> Option<Look> {
    Some(Look {
        pos: pos_from(&saved.pos)?,
        motion: motion_from(&saved.motion)?,
        secs: saved.secs,
    })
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
        let looks = saved
            .as_ref()
            .map(|saved| {
                saved
                    .looks
                    .iter()
                    .filter_map(|saved| Some((saved.id, look_from(saved)?)))
                    .filter(|(id, _)| exists(*id))
                    .collect()
            })
            .unwrap_or_default();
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
            looks,
            items,
            selected,
            draft,
            field_focused: false,
            focus_text: false,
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
            looks: self
                .looks
                .iter()
                .map(|(id, look)| SavedLook {
                    id: *id,
                    pos: pos_name(look.pos).to_owned(),
                    motion: motion_name(look.motion).to_owned(),
                    secs: look.secs,
                })
                .collect(),
        };
        // Strings and numbers only: serialising cannot fail.
        serde_json::to_value(saved).unwrap_or(Value::Null)
    }

    pub(in crate::app) fn items(&self) -> &[Announcement] {
        &self.items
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
    /// A row with no stored look keeps the look it has now, so another row's edit does not
    /// rewrite its subtitle.
    fn settle(&mut self) {
        if !self
            .selected
            .is_some_and(|id| self.items.iter().any(|item| item.id == id))
        {
            self.selected = self.items.first().map(|item| item.id);
            self.draft = None;
        }
        let look = self.current_look();
        let missing: Vec<i64> = self
            .items
            .iter()
            .map(|item| item.id)
            .filter(|id| !self.looks.iter().any(|(stored, _)| stored == id))
            .collect();
        for id in missing {
            self.looks.push((id, look));
        }
        if let Some(id) = self.selected
            && let Some(stored) = self
                .looks
                .iter()
                .find(|(stored, _)| *stored == id)
                .map(|(_, look)| *look)
        {
            self.pos = stored.pos;
            self.motion = stored.motion;
            self.secs = stored.secs;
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

    pub(in crate::app) fn text(&self) -> &str {
        match (&self.draft, self.current()) {
            (Some(draft), _) => &draft.text,
            (None, Some(item)) => &item.text,
            (None, None) => "",
        }
    }

    pub(in crate::app) fn selected_id(&self) -> Option<i64> {
        self.selected
    }

    pub(in crate::app) fn editor_look(&self) -> Look {
        self.current_look()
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

    fn current_look(&self) -> Look {
        Look {
            pos: self.pos,
            motion: self.motion,
            secs: self.secs,
        }
    }

    /// Where, how and how long `id` shows. The chosen row uses the editor; another row uses
    /// the look stored for it, else the editor's current settings.
    pub(in crate::app) fn look_of(&self, id: i64) -> Look {
        if self.selected == Some(id) {
            return self.current_look();
        }
        self.looks
            .iter()
            .find(|(stored, _)| *stored == id)
            .map(|(_, look)| *look)
            .unwrap_or_else(|| self.current_look())
    }

    fn store_look(&mut self, id: i64) {
        let look = self.current_look();
        if let Some((_, stored)) = self.looks.iter_mut().find(|(stored, _)| *stored == id) {
            *stored = look;
        } else {
            self.looks.push((id, look));
        }
    }

    fn select(&mut self, id: i64) {
        if self.selected == Some(id) {
            return;
        }
        if let Some(old) = self.selected {
            self.store_look(old);
        }
        self.selected = Some(id);
        self.draft = None;
        if let Some(look) = self
            .looks
            .iter()
            .find(|(stored, _)| *stored == id)
            .map(|(_, look)| *look)
        {
            self.pos = look.pos;
            self.motion = look.motion;
            self.secs = look.secs;
        }
    }

    fn set_secs(&mut self, secs: Option<u32>) {
        self.secs = secs;
        if let Some(id) = self.selected {
            self.store_look(id);
        }
    }

    fn set_pos(&mut self, pos: AnnouncePos) {
        self.pos = pos;
        if let Some(id) = self.selected {
            self.store_look(id);
        }
    }

    fn set_motion(&mut self, motion: AnnounceMotion) {
        self.motion = motion;
        if let Some(id) = self.selected {
            self.store_look(id);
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
    let stopped = with_shared(shared, |shared| {
        let stopped = shared.on_air.stop_all();
        if stopped {
            super::shared::drop_idle_black_if_empty(shared);
        }
        stopped
    });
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
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Writes a draft that lost focus. An empty name stays a draft and says nothing.
    pub(in crate::app) fn settle_announcement_focus(&mut self, ctx: &egui::Context) {
        let focused = ctx.text_edit_focused();
        let enter = ctx.input(|input| input.key_pressed(egui::Key::Enter));
        if self.announce.field_focused && (enter || !focused) {
            // An empty name stays a draft and says nothing; choosing another row says why.
            self.save_announcement(true);
            if !focused {
                self.announce.field_focused = false;
            }
        }
    }

    /// Writes the draft without a notice when the name is empty.
    pub(in crate::app) fn save_announcement_quietly(&mut self) {
        self.save_announcement(true);
    }

    /// The key of the entry on air for each announcement.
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

    /// Opens Biblioteca on the Anúncios tab, on one announcement when `id` is one.
    /// A draft the library refuses stays, and the chosen row stays with it.
    pub(in crate::app) fn open_announcements(&mut self, id: Option<i64>) {
        if let Some(id) = id
            && self.announce.items.iter().any(|item| item.id == id)
        {
            self.choose_announcement(id);
        } else {
            self.save_announcement(true);
        }
        self.floating.open_topic(Topic::Announcements);
    }

    /// The announcement a run-order row refers to.
    pub(in crate::app) fn announcement_of_item(&self, item: ItemId) -> Option<i64> {
        self.items.iter().find_map(|row| match row {
            RunItem::Announcement(row) if row.id == item => Some(row.announcement),
            _ => None,
        })
    }

    /// Puts the library announcement on air with that row's position, style and time. A blank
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
        let look = self.announce.look_of(id);
        let duration = look.secs.map(|secs| Duration::from_secs(u64::from(secs)));
        let (pos, motion) = (look.pos, look.motion);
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
        self.drop_crash_offer();
        self.drop_reset_undo();
        let marked = lock_library(&self.library).mark_announcement_used(id);
        if let Err(err) = marked {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        self.reload_announcements();
        ctx.request_repaint();
        ctx.request_repaint_of(self.output_id);
    }

    /// F6 and the bar button.
    pub(in crate::app) fn stop_announcements(&mut self, ctx: &egui::Context) {
        stop_all(&self.shared, ctx, self.output_id);
    }

    /// The name of a new announcement follows the first words of its text until someone
    /// writes another one.
    fn set_announcement_text(&mut self, text: String) {
        let base = self.tr.t("an-new-name");
        let Some(draft) = self.announce.draft_mut() else {
            return;
        };
        if is_auto_name(&draft.name, &draft.text, &base) {
            let words = first_words(&text);
            draft.name = if words.is_empty() { base } else { words };
        }
        draft.text = text;
        self.announce.field_focused = true;
    }

    /// The draft's name, or that name with a number while an automatic one is taken.
    fn write_announcement(&mut self, id: i64, name: &str, text: &str) -> Result<(), LibraryError> {
        let base = self.tr.t("an-new-name");
        let auto = is_auto_name(name, text, &base);
        let mut library = lock_library(&self.library);
        let mut tried = name.to_owned();
        let mut n = 1;
        loop {
            match library.update_announcement(id, &tried, text) {
                Err(LibraryError::Duplicate(_)) if auto => {
                    n += 1;
                    tried = format!("{name} {n}");
                }
                other => return other,
            }
        }
    }

    /// "Pôr no ar" and "Tirar do ar" of the chosen announcement. It does not join the run
    /// order, so a locked one does not matter.
    pub(in crate::app) fn toggle_announcement_on_air(&mut self, ctx: &egui::Context) {
        let Some(id) = self.announce.selected else {
            return;
        };
        let on = self.on_air_keys();
        if let Some((_, key)) = on.iter().find(|(announcement, _)| *announcement == id) {
            let key = *key;
            with_shared(&self.shared, |shared| shared.on_air.stop(key));
            ctx.request_repaint();
            ctx.request_repaint_of(self.output_id);
        } else if self.save_announcement(false) {
            self.publish_announcement(id, ctx);
        }
    }

    /// The chosen announcement as "Desfazer" kept it.
    pub(in crate::app) fn put_announcement_back(&mut self, name: &str, text: &str, look: Look) {
        let Some(id) = self.announce.selected else {
            return;
        };
        match self.write_announcement(id, name, text) {
            Ok(()) => {
                self.announce.draft = None;
                self.reload_announcements();
                self.announce.set_pos(look.pos);
                self.announce.set_motion(look.motion);
                self.announce.set_secs(look.secs);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Writes the draft. False when it could not be saved. `quiet` keeps an empty name as a
    /// draft without a notice; an explicit save still says why.
    fn save_announcement(&mut self, quiet: bool) -> bool {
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
        let before = self.announcement_now();
        let saved = self.write_announcement(id, &name, &text);
        match saved {
            Ok(()) => {
                self.announce.draft = None;
                self.reload_announcements();
                self.keep_announcement(before);
                true
            }
            Err(LibraryError::EmptyName) if quiet => false,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                false
            }
        }
    }

    /// Chooses `id` after writing the current draft. An empty draft that cannot be written
    /// stays where it is.
    pub(in crate::app) fn choose_announcement(&mut self, id: i64) -> bool {
        if self.announce.selected == Some(id) {
            return true;
        }
        if self.announce.dirty() && !self.save_announcement(false) {
            return false;
        }
        self.announce.select(id);
        true
    }

    /// Adds the chosen announcement to the "Anúncios" section of the open run order. A locked
    /// run order says so in the notice unless `quiet`.
    pub(in crate::app) fn add_announcement_to_run(&mut self, id: i64, quiet: bool) -> bool {
        let section = self.tr.t("run-announce-section");
        self.remember_run();
        let added =
            lock_library(&self.library).add_announcement_to_run(self.event.id, id, &section);
        if added.is_err() {
            self.forget_run();
        }
        let result = match added {
            Ok(_) => self.reload_items(),
            Err(err) => Err(err),
        };
        self.reload_announcements();
        match result {
            Ok(()) => true,
            Err(LibraryError::EventLocked) if quiet => false,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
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
                self.announce.select(id);
                self.announce.draft = None;
                self.announce.focus_text = true;
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    fn delete_announcement(&mut self) {
        let Some(id) = self.announce.selected else {
            return;
        };
        self.remember_run();
        let deleted = lock_library(&self.library).delete_announcement(id);
        if deleted.is_err() {
            self.forget_run();
        }
        match deleted {
            Ok(()) => {
                if let Some(id) = self.announce.selected {
                    self.announce.looks.retain(|(stored, _)| *stored != id);
                }
                self.announce.selected = None;
                self.announce.draft = None;
                self.reload_announcements();
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Applies what the Anúncios tab asked for. Going on air is the centre's job.
    pub(in crate::app) fn apply_announce_intents(
        &mut self,
        intents: Vec<AnnounceIntent>,
        _ctx: &egui::Context,
    ) {
        for intent in intents {
            match intent {
                AnnounceIntent::Select(id) => {
                    self.choose_announcement(id);
                }
                AnnounceIntent::Copy => {
                    if (!self.announce.dirty() || self.save_announcement(false))
                        && let Some(id) = self.announce.selected_id()
                    {
                        self.copy_library_announcement(id);
                    }
                }
                AnnounceIntent::New => {
                    if !self.announce.dirty() || self.save_announcement(false) {
                        self.new_announcement();
                    }
                }
                AnnounceIntent::Delete => self.delete_announcement(),
                AnnounceIntent::Name(name) => {
                    if let Some(draft) = self.announce.draft_mut() {
                        draft.name = name;
                        self.announce.field_focused = true;
                    }
                }
                AnnounceIntent::Text(text) => self.set_announcement_text(text),
                AnnounceIntent::Save => {
                    self.save_announcement(false);
                }
                AnnounceIntent::Pos(pos) => {
                    let before = self.announcement_now();
                    self.announce.set_pos(pos);
                    self.keep_announcement(before);
                }
                AnnounceIntent::Motion(motion) => {
                    let before = self.announcement_now();
                    self.announce.set_motion(motion);
                    self.keep_announcement(before);
                }
                AnnounceIntent::Secs(secs) => {
                    let before = self.announcement_now();
                    self.announce.set_secs(secs);
                    self.keep_announcement(before);
                }
                AnnounceIntent::Add => {
                    if self.save_announcement(false)
                        && let Some(id) = self.announce.selected
                    {
                        self.add_announcement_to_run(id, false);
                    }
                }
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
    use super::super::view::{RunIntent, ViewerIntent};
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

        // Choosing another announcement writes the draft first.
        let other = add(&mut app, "Porta", "Fechar a porta");
        app.apply_announce_intents(vec![AnnounceIntent::Select(other)], &ctx);
        assert_eq!(
            app.announce.items.iter().find(|i| i.id == id).unwrap().name,
            "Carro azul"
        );
        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        assert!(!app.announce.dirty());
        assert_eq!(app.announce.name(), "Carro azul");

        type_into(&mut app, &ctx, "Carro azul", "Farol aceso");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert!(!app.announce.dirty());
        assert_eq!(app.announce.name(), "Carro azul");
        assert_eq!(
            items_named(&app)[1],
            "Carro azul",
            "renamed in the run order"
        );
        let from = app.announce.selected_id().expect("one selected");
        let (name, text) = (
            app.announce.name().to_owned(),
            app.announce.text().to_owned(),
        );
        app.apply_announce_intents(vec![AnnounceIntent::Copy], &ctx);
        assert_ne!(
            app.announce.selected_id(),
            Some(from),
            "the copy is selected"
        );
        assert_ne!(app.announce.name(), name);
        assert_eq!(app.announce.text(), text);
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
        app.notice.clear();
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
        app.notice.clear();
        app.publish_announcement(id, &ctx);
        assert!(app.items.is_empty(), "not added");
        assert!(app.notice.is_none());
        assert!(with_shared(&app.shared, |s| s
            .on_air
            .contains_announcement(id)));
    }

    #[test]
    fn publishing_uses_the_editors_choices() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Pos(AnnouncePos::Bottom),
                AnnounceIntent::Motion(AnnounceMotion::Still),
                AnnounceIntent::Secs(Some(10)),
            ],
            &ctx,
        );
        app.publish_announcement(id, &ctx);
        assert!(app.items.is_empty(), "the centre does not add a row");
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
    fn publishing_uses_the_look_of_the_row_that_goes_on_air() {
        let (mut app, ctx) = app();
        let first = add(&mut app, "Carro", "Farol");
        let second = add(&mut app, "Porta", "Fechar");
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Select(first),
                AnnounceIntent::Pos(AnnouncePos::Bottom),
                AnnounceIntent::Motion(AnnounceMotion::Still),
                AnnounceIntent::Secs(Some(10)),
            ],
            &ctx,
        );
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Select(second),
                AnnounceIntent::Pos(AnnouncePos::Top),
                AnnounceIntent::Motion(AnnounceMotion::Scrolling),
                AnnounceIntent::Secs(None),
            ],
            &ctx,
        );
        app.publish_announcement(first, &ctx);
        let entries = with_shared(&app.shared, |s| s.on_air.entries().to_vec());
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert_eq!(entry.announcement, first);
        assert_eq!(entry.pos, AnnouncePos::Bottom);
        assert_eq!(entry.motion, AnnounceMotion::Still);
        assert_eq!(
            entry.ends_at.map(|end| end - entry.started),
            Some(Duration::from_secs(10))
        );
    }

    #[test]
    fn the_centre_publishes_the_saved_text_not_the_draft() {
        let (mut app, ctx) = app();
        let id = add(&mut app, "Carro", "Farol");
        app.apply_announce_intents(vec![AnnounceIntent::Select(id)], &ctx);
        type_into(&mut app, &ctx, "Carro", "Farol e lanterna");
        app.publish_announcement(id, &ctx);
        assert!(app.announce.dirty(), "the centre publishes what is saved");
        let text = |app: &super::super::PatmosApp| {
            with_shared(&app.shared, |s| s.on_air.entries()[0].text.clone())
        };
        assert_eq!(text(&app), "Farol", "an unsaved draft stays off the screen");
        type_into(&mut app, &ctx, "Carro", "Outro texto");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert_eq!(
            text(&app),
            "Farol",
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
    fn a_double_click_on_an_announcement_row_opens_the_announcements_tab() {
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
        assert_eq!(
            app.floating.topic(),
            Some(super::super::view::Topic::Announcements)
        );
        assert_eq!(app.announce.selected, Some(a));
        assert!(with_shared(&app.shared, |s| s.on_air.is_empty()));
    }

    #[test]
    fn opening_another_announcement_keeps_a_draft_the_library_refuses() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        let b = add(&mut app, "Porta", "Fechar");
        app.apply_announce_intents(vec![AnnounceIntent::Select(a)], &ctx);
        type_into(&mut app, &ctx, "  ", "Farol novo");
        app.open_announcements(Some(b));
        assert_eq!(app.announce.selected, Some(a));
        assert_eq!(app.announce.name(), "  ");
        assert_eq!(app.announce.text(), "Farol novo");
        assert!(app.announce.dirty());
        assert_eq!(
            app.floating.topic(),
            Some(super::super::view::Topic::Announcements)
        );
    }

    #[test]
    fn f6_and_the_bar_button_stop_everything_on_air_even_with_nothing_live() {
        let (mut app, ctx) = app();
        let a = add(&mut app, "Carro", "Farol");
        let b = add(&mut app, "Porta", "Porta");
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Select(a),
                AnnounceIntent::Pos(AnnouncePos::Top),
            ],
            &ctx,
        );
        app.publish_announcement(a, &ctx);
        app.apply_announce_intents(
            vec![
                AnnounceIntent::Select(b),
                AnnounceIntent::Pos(AnnouncePos::Centre),
            ],
            &ctx,
        );
        app.publish_announcement(b, &ctx);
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
            let other = add(&mut app, "Porta", "Fechar");
            app.apply_announce_intents(
                vec![
                    AnnounceIntent::Select(other),
                    AnnounceIntent::Pos(AnnouncePos::Bottom),
                    AnnounceIntent::Motion(AnnounceMotion::Scrolling),
                    AnnounceIntent::Secs(Some(60)),
                ],
                &ctx,
            );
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
            app.flush_writes();
            let kept = app.announce.look_of(other);
            assert_eq!(kept.pos, AnnouncePos::Bottom);
            assert_eq!(kept.motion, AnnounceMotion::Scrolling);
            assert_eq!(kept.secs, Some(60));
        }
        let library = Library::open(&path).expect("reopen");
        let (app, _) = app_on(library);
        assert_eq!(app.announce.selected, Some(id));
        assert_eq!(app.announce.pos, AnnouncePos::Centre);
        assert_eq!(app.announce.motion, AnnounceMotion::Still);
        assert_eq!(app.announce.secs, None);
        assert_eq!(app.announce.name(), "Carro azul", "the draft is kept");
        assert!(app.announce.dirty());
        let other = app
            .announce
            .items
            .iter()
            .find(|item| item.name == "Porta")
            .expect("the other row")
            .id;
        let kept = app.announce.look_of(other);
        assert_eq!(kept.pos, AnnouncePos::Bottom);
        assert_eq!(kept.motion, AnnounceMotion::Scrolling);
        assert_eq!(kept.secs, Some(60));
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

    fn show(app: &mut super::super::PatmosApp, ctx: &egui::Context) {
        app.floating
            .open_topic(super::super::view::Topic::Announcements);
        app.toggle_announcement_on_air(ctx);
    }

    #[test]
    fn two_announcements_go_on_air_from_the_library_while_locked_and_f6_takes_both_off() {
        let (mut app, ctx) = app();
        let first = add(&mut app, "Carro", "Placa ABC bloqueando a saída");
        let second = add(&mut app, "Crianças", "Pais da sala 2");
        app.run_locked = true;
        lock_library(&app.library)
            .set_event_locked(app.event.id, true)
            .unwrap();
        app.choose_announcement(second);
        app.announce.set_pos(AnnouncePos::Bottom);
        show(&mut app, &ctx);
        app.choose_announcement(first);
        app.announce.set_pos(AnnouncePos::Top);
        show(&mut app, &ctx);
        let on: Vec<i64> = app.on_air_keys().iter().map(|(id, _)| *id).collect();
        assert_eq!(on, [second, first]);
        assert!(app.items.is_empty(), "nothing joins the run order");
        app.stop_announcements(&ctx);
        assert!(app.on_air_keys().is_empty());
        show(&mut app, &ctx);
        show(&mut app, &ctx);
        assert!(
            app.on_air_keys().is_empty(),
            "the second press takes it off"
        );
    }

    #[test]
    fn a_new_announcement_is_named_after_its_text_until_someone_names_it() {
        let (mut app, ctx) = app();
        let type_text = |app: &mut super::super::PatmosApp, text: &str| {
            app.apply_announce_intents(vec![AnnounceIntent::Text(text.to_owned())], &ctx);
        };
        app.apply_announce_intents(vec![AnnounceIntent::New], &ctx);
        assert!(app.announce.focus_text);
        type_text(&mut app, "O carro");
        type_text(&mut app, "O carro placa ABC está bloqueando");
        assert_eq!(app.announce.name(), "O carro placa ABC");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        // The same words again get a number, and keep following the text.
        app.apply_announce_intents(vec![AnnounceIntent::New], &ctx);
        type_text(&mut app, "O carro placa ABC");
        app.apply_announce_intents(vec![AnnounceIntent::Save], &ctx);
        assert_eq!(app.announce.name(), "O carro placa ABC 2");
        type_text(&mut app, "Pais da sala");
        assert_eq!(app.announce.name(), "Pais da sala");
        app.apply_announce_intents(vec![AnnounceIntent::Name("Carro".to_owned())], &ctx);
        type_text(&mut app, "Outra coisa");
        assert_eq!(app.announce.name(), "Carro");
    }
}
