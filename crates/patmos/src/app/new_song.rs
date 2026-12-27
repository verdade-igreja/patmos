//! "Nova música" (part 05, ticket 04): paste the lyrics, check what they make, save. What its
//! view is given and what its intents do; the drawing is `view/new_song.rs`, the reading of the
//! paste is `patmos_core::Song::from_new_paste`.
//!
//! "Salvar e adicionar" puts the song in the run order: after the live item when the live item is
//! in the chosen section, otherwise at the end of that section. The new row is selected; nothing
//! goes on the wall. Esc and "Voltar" discard, asking first only when something was typed.

use eframe::egui;
use patmos_core::{Song, Step};
use patmos_library::{ItemId, RunItem};

use super::library_panel::insert_index;
use super::modals::song_problem_text;
use super::song_page::{lines_of, slides_of, step_name};
use super::view;
use super::{PatmosApp, library_notice, lock_library};

/// The page's own state: what was typed, and where the song goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct NewSong {
    pub text: String,
    /// What was typed over the title; `None` takes the first line.
    pub title: Option<String>,
    /// The run-order section the song goes to; `None` is the end of the run order.
    pub target: Option<ItemId>,
    pub confirm_discard: bool,
}

impl NewSong {
    /// The song the page would save.
    fn model(&self, tr: &crate::i18n::Tr) -> Song {
        let mut song = Song::from_new_paste(&self.text, &tr.t("new-song-verse"));
        if let Some(title) = &self.title {
            song.title = title.trim().to_owned();
        }
        song
    }
}

/// What the view is given, owned for the frame.
pub(in crate::app) struct NewSongData {
    text: String,
    title: String,
    found: Vec<view::NewSongFound>,
    slides: Vec<view::SongPageSlide>,
    lines: usize,
    targets: Vec<String>,
    target: Option<usize>,
    can_save: bool,
    confirm_discard: bool,
}

impl NewSongData {
    pub(in crate::app) fn state(&self) -> view::NewSongState<'_> {
        view::NewSongState {
            text: &self.text,
            title: &self.title,
            found: &self.found,
            slides: &self.slides,
            lines: self.lines,
            targets: &self.targets,
            target: self.target,
            can_save: self.can_save,
            confirm_discard: self.confirm_discard,
        }
    }
}

/// The run order's sections, as "Adicionando em" lists them: not the special one (Anúncios).
fn sections(items: &[RunItem]) -> Vec<(ItemId, String)> {
    items
        .iter()
        .filter_map(|item| match item {
            RunItem::Section(section) if !section.special => {
                Some((section.id, section.name.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The section `index` sits under, if any.
fn section_of(items: &[RunItem], index: usize) -> Option<ItemId> {
    items[..index]
        .iter()
        .rev()
        .find(|item| item.is_section())
        .map(RunItem::id)
}

/// Where "Salvar e adicionar" puts the song: after the live item when it is in `target`, else
/// the end of `target` (before Anúncios when there is no target).
pub(in crate::app) fn add_index(
    items: &[RunItem],
    target: Option<ItemId>,
    live: Option<ItemId>,
) -> usize {
    let live_at = live.and_then(|live| items.iter().position(|item| item.id() == live));
    match live_at {
        Some(at) if section_of(items, at) == target => at + 1,
        _ => insert_index(items, target),
    }
}

/// The rows of "SEÇÕES ENCONTRADAS": one per step, a repeat saying what it repeats.
fn found(tr: &crate::i18n::Tr, song: &Song) -> Vec<view::NewSongFound> {
    let mut seen = Vec::new();
    song.arrangement
        .iter()
        .map(|step| {
            let name = step_name(tr, song, *step);
            let detail = match *step {
                Step::Instrumental => String::new(),
                Step::Section(index) if seen.contains(&index) => {
                    tr.t_args("new-song-repeats", &[("name", name.clone())])
                }
                Step::Section(index) => {
                    seen.push(index);
                    let lines = song
                        .sections
                        .get(index)
                        .map_or(0, |section| section.lines.len());
                    tr.t_args("new-song-lines", &[("n", lines.to_string())])
                }
            };
            view::NewSongFound { name, detail }
        })
        .collect()
}

/// What the view shows for `page`, adding to `targets[target]`.
pub(in crate::app) fn data_of(
    tr: &crate::i18n::Tr,
    page: &NewSong,
    targets: Vec<String>,
    target: Option<usize>,
) -> NewSongData {
    let song = page.model(tr);
    NewSongData {
        text: page.text.clone(),
        title: song.title.clone(),
        found: found(tr, &song),
        slides: slides_of(tr, &song),
        lines: lines_of(song.slide_rule),
        targets,
        target,
        can_save: song.validate().is_ok(),
        confirm_discard: page.confirm_discard,
    }
}

impl PatmosApp {
    /// "Nova música" from the menu or the library: the page opens on the section the library
    /// was adding to, else the live item's, else the end of the run order.
    pub(in crate::app) fn open_new_song(&mut self) {
        let sections = sections(&self.items);
        let has = |id: ItemId| sections.iter().any(|(section, _)| *section == id);
        let target = self.library_target.filter(|id| has(*id)).or_else(|| {
            let at = self
                .live
                .and_then(|live| self.items.iter().position(|item| item.id() == live))?;
            section_of(&self.items, at).filter(|id| has(*id))
        });
        if self.page == Some(view::Page::NewSong) {
            return;
        }
        self.open_page(view::Page::NewSong);
        if self.page == Some(view::Page::NewSong) {
            self.new_song = Some(NewSong {
                target,
                ..NewSong::default()
            });
        }
    }

    /// "Nova música" with this text already in it. A draft on the page is asked about first, and
    /// then stays.
    pub(in crate::app) fn open_new_song_with(&mut self, text: String) {
        if self.page == Some(view::Page::NewSong) {
            if self.new_song_guard_close() {
                return;
            }
            self.close_page();
        }
        self.open_new_song();
        if let Some(page) = &mut self.new_song {
            page.text = text;
        }
    }

    /// Drops the page's state once the page is closed.
    pub(in crate::app) fn sync_new_song(&mut self) {
        if self.page != Some(view::Page::NewSong) {
            self.new_song = None;
        } else if self.new_song.is_none() {
            self.new_song = Some(NewSong::default());
        }
    }

    pub(in crate::app) fn new_song_data(&self) -> Option<NewSongData> {
        if self.page != Some(view::Page::NewSong) {
            return None;
        }
        let page = self.new_song.as_ref()?;
        let sections = sections(&self.items);
        let target = page
            .target
            .and_then(|id| sections.iter().position(|(section, _)| *section == id));
        let names = sections.into_iter().map(|(_, name)| name).collect();
        Some(data_of(&self.tr, page, names, target))
    }

    /// "Voltar" and Esc: `true` when the page took it (asked first, or closed the question).
    pub(in crate::app) fn new_song_guard_close(&mut self) -> bool {
        if self.page != Some(view::Page::NewSong) {
            return false;
        }
        let Some(page) = self.new_song.as_mut() else {
            return false;
        };
        if page.confirm_discard {
            page.confirm_discard = false;
            return true;
        }
        if !page.text.trim().is_empty() {
            page.confirm_discard = true;
            return true;
        }
        false
    }

    pub(in crate::app) fn apply_new_song_intents(
        &mut self,
        intents: Vec<view::NewSongIntent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            let Some(page) = self.new_song.as_mut() else {
                return;
            };
            match intent {
                view::NewSongIntent::Text(text) => page.text = text,
                view::NewSongIntent::Title(title) => page.title = Some(title),
                view::NewSongIntent::Target(index) => {
                    page.target =
                        index.and_then(|index| sections(&self.items).get(index).map(|s| s.0));
                }
                view::NewSongIntent::SaveOnly => self.save_new_song(false, ctx),
                view::NewSongIntent::SaveAndAdd => self.save_new_song(true, ctx),
                view::NewSongIntent::DiscardYes => self.close_page(),
                view::NewSongIntent::DiscardNo => page.confirm_discard = false,
            }
        }
    }

    /// Saves the song in the library and, with `add`, puts it in the run order and selects it.
    fn save_new_song(&mut self, add: bool, ctx: &egui::Context) {
        let Some(page) = self.new_song.as_ref() else {
            return;
        };
        let song = page.model(&self.tr);
        if let Err(err) = song.validate() {
            self.notice = Some(song_problem_text(&self.tr, &err));
            return;
        }
        let at = add_index(&self.items, page.target, self.live);
        if add {
            self.remember_run();
        }
        let result = {
            let mut library = lock_library(&self.library);
            library.add_song(&song).and_then(|id| {
                if !add {
                    return Ok((id, None));
                }
                let item = library.add_item_version(self.event.id, id, None)?;
                if at < self.items.len() {
                    library.move_item(item, at)?;
                }
                Ok((id, Some(item)))
            })
        };
        match result {
            Ok((id, item)) => {
                if let Err(err) = self.reload_lists() {
                    self.notice = Some(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.close_page();
                match item {
                    Some(item) => self.select_item(item),
                    None => self.select_song(id),
                }
                ctx.request_repaint();
            }
            Err(err) => {
                if add {
                    self.forget_run();
                }
                self.notice = Some(library_notice(&self.tr, &err));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::Step;
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::*;

    const PASTE: &str = "Casa aberta\n\nO vento abre a porta\ne a casa fica em paz\nUma luz na mesa\nespera quem chegar\n\nRefrão:\nCanta, casa, canta\no dia já chegou\nHá pão no meio da sala\ne lugar para os dois\n\nO vento abre a porta...";

    fn app() -> (PatmosApp, egui::Context) {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        (app, egui::Context::default())
    }

    fn section(app: &mut PatmosApp, name: &str) -> ItemId {
        let at = insert_index(&app.items, None);
        let id = lock_library(&app.library)
            .add_section(app.event.id, name, Some(at))
            .expect("section");
        app.reload_items().expect("items");
        id
    }

    /// A song row at the end of the last section, invented for the test.
    fn song_row(app: &mut PatmosApp, title: &str) -> ItemId {
        let at = insert_index(&app.items, None);
        let mut library = lock_library(&app.library);
        let song = library
            .add_song(&Song::from_pasted(title, "Uma linha\noutra linha"))
            .expect("song");
        let item = library.add_item(app.event.id, song).expect("item");
        library.move_item(item, at).expect("move");
        drop(library);
        app.reload_items().expect("items");
        item
    }

    fn type_paste(app: &mut PatmosApp) {
        app.new_song.as_mut().expect("open").text = PASTE.to_owned();
    }

    #[test]
    fn the_paste_shows_its_title_sections_and_slides() {
        let (mut app, _) = app();
        app.open_new_song();
        type_paste(&mut app);
        let data = app.new_song_data().expect("the page is open");
        assert_eq!(data.title, "Casa aberta");
        let names: Vec<&str> = data.found.iter().map(|found| found.name.as_str()).collect();
        assert_eq!(names, ["Verso 1", "Refrão", "Verso 1"]);
        assert_eq!(data.found[0].detail, "4 linhas");
        assert_eq!(data.found[2].detail, "repete o Verso 1");
        assert_eq!(data.slides.len(), 6);
        assert_eq!(data.lines, 2);
        assert!(data.can_save);
    }

    #[test]
    fn a_typed_title_replaces_the_first_line() {
        let (mut app, ctx) = app();
        app.open_new_song();
        type_paste(&mut app);
        app.apply_new_song_intents(
            vec![view::NewSongIntent::Title("Porta aberta".into())],
            &ctx,
        );
        assert_eq!(app.new_song_data().expect("open").title, "Porta aberta");
    }

    #[test]
    fn save_and_add_puts_the_song_after_the_live_item_of_its_section() {
        let (mut app, ctx) = app();
        let louvor = section(&mut app, "Louvor");
        let first = song_row(&mut app, "Primeira");
        song_row(&mut app, "Segunda");
        section(&mut app, "Palavra");
        app.live = Some(first);
        app.open_new_song();
        assert_eq!(app.new_song.as_ref().expect("open").target, Some(louvor));
        type_paste(&mut app);
        app.apply_new_song_intents(vec![view::NewSongIntent::SaveAndAdd], &ctx);
        assert_eq!(app.page, None);
        let at = app
            .items
            .iter()
            .position(|item| item.id() == first)
            .expect("first");
        let added = &app.items[at + 1];
        let row = added.as_song().expect("a song row");
        assert_eq!(app.selection_item(), Some(added.id()));
        assert_eq!(app.live, Some(first), "nothing goes on the wall");
        let saved = lock_library(&app.library).get_song(row.song).expect("song");
        assert_eq!(saved.title, "Casa aberta");
        assert_eq!(
            saved.arrangement,
            [Step::Section(0), Step::Section(1), Step::Section(0)]
        );
    }

    #[test]
    fn a_live_item_in_another_section_sends_the_song_to_the_end_of_the_target() {
        let (mut app, _) = app();
        let louvor = section(&mut app, "Louvor");
        let first = song_row(&mut app, "Primeira");
        section(&mut app, "Palavra");
        let sermon = song_row(&mut app, "Sermão");
        let after_first = app
            .items
            .iter()
            .position(|item| item.id() == first)
            .expect("first")
            + 1;
        assert_eq!(
            add_index(&app.items, Some(louvor), Some(sermon)),
            after_first
        );
        assert_eq!(add_index(&app.items, Some(louvor), None), after_first);
    }

    #[test]
    fn save_only_keeps_the_run_order_and_selects_the_song() {
        let (mut app, ctx) = app();
        let before = app.items.len();
        app.open_new_song();
        type_paste(&mut app);
        app.apply_new_song_intents(vec![view::NewSongIntent::SaveOnly], &ctx);
        assert_eq!(app.items.len(), before);
        assert!(
            app.summaries
                .iter()
                .any(|summary| summary.title == "Casa aberta")
        );
        assert_eq!(app.page, None);
    }

    #[test]
    fn esc_asks_only_when_something_was_typed() {
        let (mut app, ctx) = app();
        app.open_new_song();
        assert!(!app.new_song_guard_close(), "an empty page just closes");
        app.new_song.as_mut().expect("open").text = "Casa".to_owned();
        assert!(app.new_song_guard_close());
        assert!(app.new_song_data().expect("open").confirm_discard);
        app.apply_new_song_intents(vec![view::NewSongIntent::DiscardYes], &ctx);
        assert_eq!(app.page, None);
    }
}
