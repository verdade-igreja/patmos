//! The search of everything (Ctrl/Cmd+K): songs, decks, media, announcements, the open run
//! order, the other ones, and the pages. The drawing is `view/find_any.rs`.
//!
//! Enter opens what is chosen and never changes the output. Nothing that does is ever listed.

use std::collections::HashMap;

use eframe::egui;
use patmos_core::Gesture;
use patmos_kit::Icon;
use patmos_library::{EventId, ItemId, MediaKind, RunItem, SongId, fold_search};
use serde::{Deserialize, Serialize};

use super::library_panel::Pick;
use super::view::{self, FindAnyIntent, FindAnyRow, Topic};
use super::{PatmosApp, view::RunLibrary};

/// What was opened last, kept for the empty search.
const RECENT: usize = 8;
/// Things listed for one search, and of one kind among them.
const MOST: usize = 40;
const MOST_OF_KIND: usize = 12;

/// Something that was opened, as it is written with the window's settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Opened {
    Song(i64),
    Deck(i64),
    Media(i64),
    Announcement(i64),
    Run(i64),
    /// The place in [`PAGES`] by its name.
    Page(PageName),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PageName {
    Songs,
    Slides,
    Media,
    Announcements,
    Runs,
    RunTemplates,
    TextLook,
    Output,
    Sound,
    Phone,
    Obs,
    Emet,
    Plugins,
    Updates,
}

/// The pages the search knows, each with its name and the page it belongs to.
const PAGES: [(PageName, &str, &str, Icon); 14] = [
    (PageName::Songs, "lib-tab-songs", "library", Icon::MusicNote),
    (PageName::Slides, "lib-tab-slides", "library", Icon::Copy),
    (PageName::Media, "lib-tab-media", "library", Icon::Image),
    (
        PageName::Announcements,
        "lib-tab-announce",
        "library",
        Icon::Info,
    ),
    (PageName::Runs, "floating-event-open", "", Icon::List),
    (
        PageName::RunTemplates,
        "floating-event-types",
        "",
        Icon::List,
    ),
    (
        PageName::TextLook,
        "floating-sheet-text-models",
        "library",
        Icon::Gear,
    ),
    (
        PageName::Output,
        "floating-output",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Sound,
        "floating-sound",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Phone,
        "floating-phone",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Obs,
        "floating-obs",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Emet,
        "floating-emet",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Plugins,
        "floating-plugins",
        "menubar-settings",
        Icon::Gear,
    ),
    (
        PageName::Updates,
        "floating-updates",
        "menubar-settings",
        Icon::Gear,
    ),
];

impl PageName {
    fn topic(self) -> Option<Topic> {
        Some(match self {
            Self::Songs => Topic::Songs,
            Self::Slides => Topic::Slides,
            Self::Media => Topic::Media,
            Self::Announcements => Topic::Announcements,
            Self::Runs => Topic::Event(view::EventTab::Open),
            Self::RunTemplates => Topic::Event(view::EventTab::Types),
            Self::TextLook => return None,
            Self::Output => Topic::Output,
            Self::Sound => Topic::Sound,
            Self::Phone => Topic::Phone,
            Self::Obs => Topic::Obs,
            Self::Emet => Topic::Emet,
            Self::Plugins => Topic::Plugins,
            Self::Updates => Topic::Updates,
        })
    }

    fn of(topic: Topic) -> Option<Self> {
        PAGES
            .iter()
            .map(|(name, ..)| *name)
            .find(|name| name.topic() == Some(topic))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Thing(Opened),
    /// An item or a section of the open run order.
    Item(ItemId),
    NewSong,
    NewRun,
    NewAnnouncement,
}

/// "23/12" of "2026-12-23"; the month first in English.
fn short_day(iso: &str, en: bool) -> String {
    match iso.split('-').collect::<Vec<_>>()[..] {
        [_, month, day] if en => format!("{month}/{day}"),
        [_, month, day] => format!("{day}/{month}"),
        _ => iso.to_owned(),
    }
}

/// The kinds of a hit, in the order they stand among equals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Kind {
    Song,
    Slides,
    Media,
    Announcement,
    Section,
    Run,
    Page,
    Create,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Song => "find-any-song",
            Self::Slides => "lib-tab-slides",
            Self::Media => "lib-tab-media",
            Self::Announcement => "find-any-announcement",
            Self::Section => "find-any-section",
            Self::Run => "find-any-run",
            Self::Page => "find-any-page",
            Self::Create => "find-any-create",
        }
    }
}

/// Everything but the songs, folded once when the search opens.
struct Named {
    target: Target,
    kind: Kind,
    icon: Icon,
    name: String,
    note: String,
    folded: String,
}

struct Hit {
    target: Target,
    add: Option<Pick>,
    row: FindAnyRow,
}

#[derive(Default)]
pub(in crate::app) struct FindAny {
    pub(in crate::app) open: bool,
    text: String,
    chosen: usize,
    reveal: bool,
    select: bool,
    named: Vec<Named>,
    /// Songs, decks and media in the open run order, with their first item.
    in_run: HashMap<(Kind, i64), ItemId>,
    hits: Vec<Hit>,
    rows: Vec<FindAnyRow>,
    /// What the hits were made from: the songs' serial. The text is compared when typed.
    songs: u64,
    /// The field that had the keyboard before.
    back: Option<egui::Id>,
    /// The page, the item and the run order seen in the last frame.
    seen: Option<(Option<Opened>, Option<Opened>, i64)>,
}

impl FindAny {
    pub(in crate::app) fn state(&self, locked: bool) -> Option<view::FindAnyState<'_>> {
        self.open.then(|| view::FindAnyState {
            text: &self.text,
            rows: &self.rows,
            chosen: self.chosen,
            recent: self.text.trim().is_empty(),
            can_add: !locked
                && self
                    .hits
                    .get(self.chosen)
                    .is_some_and(|hit| hit.add.is_some()),
            reveal: self.reveal,
            select: self.select,
        })
    }
}

impl PatmosApp {
    /// Ctrl/Cmd+K, and the keys of the open search. Read before anything draws, so a page under
    /// it never sees them. `free`: no dialog or menu holds the keyboard.
    pub(in crate::app) fn find_any_keys(&mut self, ui: &mut egui::Ui, free: bool) {
        self.note_opened();
        if !free {
            return;
        }
        let ctx = ui.ctx().clone();
        let take = |modifiers, key| ui.input_mut(|input| input.consume_key(modifiers, key));
        if take(egui::Modifiers::COMMAND, egui::Key::K) {
            if self.find_any.open {
                self.close_find_any(&ctx, true);
            } else if self.recording.is_none() {
                self.open_find_any(&ctx);
            }
        }
        if !self.find_any.open {
            return;
        }
        self.find_any.reveal = false;
        self.find_any.select = false;
        if take(egui::Modifiers::NONE, egui::Key::Escape) {
            self.close_find_any(&ctx, true);
            return;
        }
        // The one with Ctrl first: a plain Enter also matches with a modifier held.
        if take(egui::Modifiers::COMMAND, egui::Key::Enter) {
            self.add_found();
        } else if take(egui::Modifiers::NONE, egui::Key::Enter) {
            self.open_found(self.find_any.chosen, &ctx);
            return;
        }
        let last = self.find_any.hits.len().saturating_sub(1);
        if take(egui::Modifiers::NONE, egui::Key::ArrowDown) {
            self.find_any.chosen = (self.find_any.chosen + 1).min(last);
            self.find_any.reveal = true;
        }
        if take(egui::Modifiers::NONE, egui::Key::ArrowUp) {
            self.find_any.chosen = self.find_any.chosen.saturating_sub(1);
            self.find_any.reveal = true;
        }
        self.song_search.pump(&self.library, &self.summaries, &ctx);
        if self.find_any.songs != self.song_search.serial() {
            self.find_everything();
        }
    }

    pub(in crate::app) fn apply_find_any(
        &mut self,
        intents: Vec<FindAnyIntent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            match intent {
                FindAnyIntent::Text(text) => {
                    self.find_any.text = text;
                    self.find_any.chosen = 0;
                    self.find_any.reveal = true;
                    self.find_everything();
                }
                FindAnyIntent::Open(index) => self.open_found(index, ctx),
                FindAnyIntent::Add => self.add_found(),
                FindAnyIntent::Close => self.close_find_any(ctx, true),
            }
        }
    }

    pub(in crate::app) fn open_find_any(&mut self, ctx: &egui::Context) {
        if self.library_panel.never_read() {
            self.refresh_library_lists();
        }
        self.find_any.back = ctx.memory(|memory| memory.focused());
        self.find_any.open = true;
        self.find_any.text.clear();
        self.find_any.chosen = 0;
        self.find_any.reveal = true;
        self.name_everything();
        self.find_everything();
        ctx.request_repaint();
    }

    fn close_find_any(&mut self, ctx: &egui::Context, restore: bool) {
        self.find_any.open = false;
        self.find_any.named = Vec::new();
        self.find_any.hits = Vec::new();
        self.find_any.rows = Vec::new();
        ctx.memory_mut(|memory| {
            if let Some(now) = memory.focused() {
                memory.surrender_focus(now);
            }
            if let Some(back) = self.find_any.back.take().filter(|_| restore) {
                memory.request_focus(back);
            }
        });
        ctx.request_repaint();
    }

    /// Folds the names of everything but the songs.
    fn name_everything(&mut self) {
        let mut named = Vec::new();
        let mut add = |target, kind, icon, name: String, note: String| {
            named.push(Named {
                target,
                kind,
                icon,
                folded: fold_search(&name),
                name,
                note,
            });
        };
        for deck in &self.library_panel.decks {
            if deck.id.0 == 0 {
                continue;
            }
            let note = self.tr.t_count("find-any-images", deck.images.len());
            let target = Target::Thing(Opened::Deck(deck.id.0));
            add(target, Kind::Slides, Icon::Copy, deck.name.clone(), note);
        }
        for media in &self.media {
            let (icon, note) = match media.kind {
                MediaKind::Video => (Icon::Play, "find-any-video"),
                _ => (Icon::Image, "find-any-image"),
            };
            let target = Target::Thing(Opened::Media(media.id.0));
            add(
                target,
                Kind::Media,
                icon,
                media.name.clone(),
                self.tr.t(note),
            );
        }
        for item in self.announce.items() {
            let target = Target::Thing(Opened::Announcement(item.id));
            let text = item.text.lines().next().unwrap_or_default().to_owned();
            add(
                target,
                Kind::Announcement,
                Icon::Info,
                item.name.clone(),
                text,
            );
        }
        for item in &self.items {
            if let RunItem::Section(section) = item {
                add(
                    Target::Item(section.id),
                    Kind::Section,
                    Icon::List,
                    section.name.clone(),
                    self.tr.t("lib-in-run"),
                );
            }
        }
        let open = self.event.id;
        for event in self.all_events() {
            if event.id == open {
                continue;
            }
            let day = short_day(&event.date, self.tr.lang() == "en");
            // Found by its name and by its day.
            let name = if event.name.trim().is_empty() {
                self.tr.t("find-any-run-unnamed")
            } else {
                event.name.clone()
            };
            named.push(Named {
                target: Target::Thing(Opened::Run(event.id.0)),
                kind: Kind::Run,
                icon: Icon::List,
                folded: format!("{} {}", fold_search(&name), fold_search(&day)),
                name,
                note: format!("{day} {}", event.time).trim().to_owned(),
            });
        }
        for (page, name, parent, icon) in PAGES {
            let name = self.tr.t(name);
            named.push(Named {
                target: Target::Thing(Opened::Page(page)),
                kind: Kind::Page,
                icon,
                folded: fold_search(&name),
                name,
                note: if parent.is_empty() {
                    String::new()
                } else {
                    self.tr.t(parent)
                },
            });
        }
        for (target, word) in [
            (Target::NewSong, "new-song-title"),
            (Target::NewRun, "find-any-new-run"),
            (Target::NewAnnouncement, "find-any-new-announcement"),
        ] {
            let name = self.tr.t(word);
            named.push(Named {
                target,
                kind: Kind::Create,
                icon: Icon::Plus,
                folded: fold_search(&name),
                name,
                note: String::new(),
            });
        }
        let mut in_run = HashMap::new();
        for item in &self.items {
            let key = match item {
                RunItem::Song(song) => (Kind::Song, song.song.0),
                RunItem::Deck(deck) => (Kind::Slides, deck.deck.0),
                RunItem::Video(video) => (Kind::Media, video.media.0),
                RunItem::Image(image) => (Kind::Media, image.media.0),
                _ => continue,
            };
            in_run.entry(key).or_insert(item.id());
        }
        self.find_any.named = named;
        self.find_any.in_run = in_run;
    }

    /// Fills the list for the text typed: what starts with it, what has it, then songs by their
    /// artist or their lyrics. An empty text lists what was opened last.
    fn find_everything(&mut self) {
        self.find_any.songs = self.song_search.serial();
        let text = self.find_any.text.trim().to_owned();
        let phrase = fold_search(&text);
        let mut hits: Vec<Hit> = Vec::new();
        if phrase.is_empty() {
            let current = Opened::Run(self.event.id.0);
            for opened in self.ui.state.opened.clone() {
                if opened != current {
                    hits.extend(self.hit_of_opened(opened));
                }
            }
        } else {
            let mut found: Vec<(u8, Kind, usize)> = Vec::new();
            let index = std::sync::Arc::clone(self.song_search.index());
            for (order, song) in index.search(&text).into_iter().enumerate() {
                // Songs come best first, so past this many none is better than one listed.
                if order >= MOST {
                    break;
                }
                let title = index.song(song.at).map_or("", |song| song.title.as_str());
                let title = fold_search(title);
                let rank = if title.starts_with(&phrase) {
                    0
                } else if phrase.split(' ').all(|word| title.contains(word)) {
                    1
                } else {
                    2
                };
                found.push((rank, Kind::Song, song.at));
            }
            for (at, named) in self.find_any.named.iter().enumerate() {
                if named.folded.starts_with(&phrase) {
                    found.push((0, named.kind, at));
                } else if phrase.split(' ').all(|word| named.folded.contains(word)) {
                    found.push((1, named.kind, at));
                }
            }
            // Stable: songs of one rank stay best first, the rest in the order of its page.
            found.sort_by_key(|(rank, kind, _)| (*rank, *kind));
            let mut of_kind: HashMap<Kind, usize> = HashMap::new();
            for (_, kind, at) in found {
                let many = of_kind.entry(kind).or_default();
                *many += 1;
                if *many > MOST_OF_KIND || hits.len() >= MOST {
                    continue;
                }
                hits.extend(if kind == Kind::Song {
                    self.song_hit(&index, at, &text)
                } else {
                    self.find_any
                        .named
                        .get(at)
                        .map(|named| self.named_hit(named))
                });
            }
            hits.push(Hit {
                target: Target::NewSong,
                add: None,
                row: FindAnyRow {
                    icon: Icon::Plus,
                    name: self.tr.t_args("find-any-new-song", &[("name", text)]),
                    note: self.tr.t("find-any-new-song-note"),
                    kind: self.tr.t(Kind::Create.word()),
                },
            });
        }
        self.find_any.rows = hits.iter().map(|hit| hit.row.clone()).collect();
        self.find_any.hits = hits;
        self.find_any.chosen = self
            .find_any
            .chosen
            .min(self.find_any.hits.len().saturating_sub(1));
    }

    fn song_hit(&self, index: &patmos_library::SongIndex, at: usize, text: &str) -> Option<Hit> {
        let song = index.song(at)?;
        let by_lyrics = !text.is_empty() && {
            let names = format!("{} {}", fold_search(&song.title), fold_search(&song.artist));
            !fold_search(text)
                .split(' ')
                .all(|word| names.contains(word))
        };
        let line = by_lyrics.then(|| index.line(at, text)).flatten();
        Some(Hit {
            target: Target::Thing(Opened::Song(song.id.0)),
            add: Some(Pick::Song(song.id, None)),
            row: FindAnyRow {
                icon: Icon::MusicNote,
                name: song.title.clone(),
                note: match line {
                    Some(line) => format!("…{}", line.text),
                    None => self.with_run_mark(Kind::Song, song.id.0, &song.artist),
                },
                kind: self.tr.t(Kind::Song.word()),
            },
        })
    }

    /// `note`, with "no roteiro" after it when the open run order has the thing.
    fn with_run_mark(&self, kind: Kind, id: i64, note: &str) -> String {
        if !self.find_any.in_run.contains_key(&(kind, id)) {
            return note.to_owned();
        }
        let mark = self.tr.t("lib-in-run");
        if note.is_empty() {
            mark
        } else {
            format!("{note} · {mark}")
        }
    }

    fn named_hit(&self, named: &Named) -> Hit {
        let (add, note) = match named.target {
            Target::Thing(Opened::Deck(id)) => (
                self.library_panel
                    .decks
                    .iter()
                    .find(|deck| deck.id.0 == id)
                    .cloned()
                    .map(Pick::Deck),
                self.with_run_mark(Kind::Slides, id, &named.note),
            ),
            Target::Thing(Opened::Media(id)) => (
                Some(Pick::Media(patmos_library::MediaId(id))),
                self.with_run_mark(Kind::Media, id, &named.note),
            ),
            Target::Thing(Opened::Announcement(id)) => {
                (Some(Pick::Announcement(id)), named.note.clone())
            }
            _ => (None, named.note.clone()),
        };
        Hit {
            target: named.target,
            add,
            row: FindAnyRow {
                icon: named.icon,
                name: named.name.clone(),
                note,
                kind: self.tr.t(named.kind.word()),
            },
        }
    }

    /// `None` when what was opened is gone.
    fn hit_of_opened(&self, opened: Opened) -> Option<Hit> {
        if let Opened::Song(id) = opened {
            let index = self.song_search.index();
            let at = (0..index.len()).find(|at| index.song(*at).is_some_and(|s| s.id.0 == id))?;
            return self.song_hit(index, at, "");
        }
        self.find_any
            .named
            .iter()
            .find(|named| named.target == Target::Thing(opened))
            .map(|named| self.named_hit(named))
    }

    /// Ctrl/Cmd+Enter: the thing goes to the run order. The search stays, for the next one.
    fn add_found(&mut self) {
        let Some(pick) = self
            .find_any
            .hits
            .get(self.find_any.chosen)
            .and_then(|hit| hit.add.clone())
        else {
            return;
        };
        if self.run_locked {
            self.notice = Some(self.tr.t("run-locked-notice"));
            return;
        }
        self.add_picks(vec![pick]);
        self.name_everything();
        self.find_everything();
        self.find_any.select = true;
    }

    /// Enter: opens the thing where it is worked on. Nothing here touches the output: an item
    /// is selected without the click that may put a video on air, and another run order asks
    /// first while something is live.
    fn open_found(&mut self, index: usize, ctx: &egui::Context) {
        let Some(target) = self.find_any.hits.get(index).map(|hit| hit.target) else {
            return;
        };
        let text = self.find_any.text.trim().to_owned();
        let in_run = match target {
            Target::Item(item) => Some(item),
            Target::Thing(Opened::Song(id)) => self.find_any.in_run.get(&(Kind::Song, id)).copied(),
            Target::Thing(Opened::Deck(id)) => {
                self.find_any.in_run.get(&(Kind::Slides, id)).copied()
            }
            Target::Thing(Opened::Media(id)) => {
                self.find_any.in_run.get(&(Kind::Media, id)).copied()
            }
            _ => None,
        };
        self.close_find_any(ctx, false);
        if self.floating.floats() {
            self.floating.close_top();
        }
        self.bg_expanded = false;
        if let Some(item) = in_run {
            self.run_reveal = Some(item);
            let section = self
                .items
                .iter()
                .any(|row| row.id() == item && row.is_section());
            if !section && self.settle_slide_edit(ctx) {
                self.take_middle_column();
                self.select_item(item);
            }
            return;
        }
        match target {
            Target::Item(_) => {}
            Target::NewSong if text.is_empty() => self.open_new_song(),
            Target::NewSong => {
                // Chosen by its own name ("nova música"), it opens empty.
                let named = fold_search(&self.tr.t("new-song-title")).contains(&fold_search(&text));
                if named {
                    self.open_new_song();
                } else {
                    self.open_new_song_with(format!("{text}\n"));
                }
            }
            Target::NewRun => self.floating.open_topic(Topic::Event(view::EventTab::New)),
            Target::NewAnnouncement => {
                self.floating.open_topic(Topic::Announcements);
                self.apply_announce_intents(vec![view::AnnounceIntent::New], ctx);
            }
            Target::Thing(opened) => {
                self.remember_opened(opened);
                match opened {
                    Opened::Song(id) => self.show_in_library(RunLibrary::Songs, id),
                    Opened::Media(id) => self.show_in_library(RunLibrary::Media, id),
                    Opened::Deck(id) => {
                        let at = self
                            .library_panel
                            .decks
                            .iter()
                            .position(|deck| deck.id.0 == id);
                        if let Some(at) = at {
                            self.show_in_library(RunLibrary::Slides, at as i64);
                        }
                    }
                    Opened::Announcement(id) => {
                        self.floating.open_topic(Topic::Announcements);
                        self.apply_announce_intents(vec![view::AnnounceIntent::Select(id)], ctx);
                    }
                    Opened::Run(id) => self.ask_to_open_run(EventId(id), ctx),
                    Opened::Page(page) => match page.topic() {
                        Some(topic) => self.floating.open_topic(topic),
                        None => self.open_page(view::Page::TextLook),
                    },
                }
            }
        }
    }

    /// The library page on one thing, chosen and in sight.
    fn show_in_library(&mut self, kind: RunLibrary, key: i64) {
        if kind == RunLibrary::Songs
            && let Some(version) = self.first_version(SongId(key))
        {
            self.open_songs_on(SongId(key), version);
        } else {
            self.open_library_on(kind);
            self.choose_rows(Gesture::Click(key));
        }
        self.reveal_in_library(kind, key);
    }

    fn remember_opened(&mut self, opened: Opened) {
        let list = &mut self.ui.state.opened;
        list.retain(|other| *other != opened);
        list.insert(0, opened);
        list.truncate(RECENT + 1);
    }

    /// Watches what is open, so the empty search can offer it again.
    fn note_opened(&mut self) {
        let page = match (self.floating.topic(), self.page) {
            (Some(topic), _) => PageName::of(topic).map(Opened::Page),
            (None, Some(view::Page::TextLook)) => Some(Opened::Page(PageName::TextLook)),
            _ => None,
        };
        let song = self.selected_song_id().map(|song| Opened::Song(song.0));
        let run = self.event.id.0;
        let now = (page, song, run);
        let before = self.find_any.seen.replace(now);
        // What is there when the application starts was opened in an earlier session.
        let Some(before) = before.filter(|before| *before != now) else {
            return;
        };
        if before.2 != run {
            self.remember_opened(Opened::Run(before.2));
            self.remember_opened(Opened::Run(run));
        }
        for (was, is) in [(before.0, page), (before.1, song)] {
            if was != is
                && let Some(opened) = is
            {
                self.remember_opened(opened);
            }
        }
    }
}

#[cfg(test)]
mod tests;
