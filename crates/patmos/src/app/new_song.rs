//! "Nova música" (part 05, ticket 04): paste the lyrics, check what they make, save. What its
//! view is given and what its intents do; the drawing is `view/new_song.rs`, the reading of the
//! paste is `patmos_core::Song::from_new_paste`.
//!
//! "Salvar e adicionar" puts the song in the run order: after the live item when the live item is
//! in the chosen section, otherwise at the end of that section. The new row is selected; nothing
//! goes on the wall. Esc and "Voltar" discard, asking first only when something was typed.

use eframe::egui;
use patmos_core::{FirstLines, PasteHead, Song};
use patmos_library::{ItemId, RunItem, SongId, VersionId, normalise};

use super::library_panel::insert_index;
use super::modals::song_problem_text;
use super::song_page::{lines_of, rule_of, slides_of};
use super::view;
use super::{PatmosApp, library_notice, lock_library};

/// The page's own state: what was typed, and where the song goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct NewSong {
    pub text: String,
    /// What was typed over the title; `None` takes the first line.
    pub title: Option<String>,
    /// What was typed over the author; `None` takes the second line, when it is the author.
    pub artist: Option<String>,
    /// "Título na 1ª linha" was turned off: the paste starts with the lyrics.
    pub lyrics_first: bool,
    /// "Autor na 2ª linha" as the operator put it. `None`: on when the line stands alone.
    pub author_line: Option<bool>,
    /// Lines per slide; 0 is a stanza. `None` is the default.
    pub lines: Option<usize>,
    /// The run-order section the song goes to; `None` is the end of the run order.
    pub target: Option<ItemId>,
    /// "Letra" from a picture or a video: the file the saved song keeps behind it.
    pub behind: Option<patmos_library::MediaId>,
    pub confirm_discard: bool,
    /// The song of the library with this page's title, looked up when the title changes.
    pub same: Same,
}

/// A song that is already in the library under the title being typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct Same {
    /// The title looked for, without accents or case.
    title: String,
    /// The first such song, and "Title · Author" as the page says it.
    pub found: Option<(SongId, String)>,
}

#[cfg(feature = "design")]
impl Same {
    pub(in crate::app) fn design(label: Option<String>) -> Self {
        Self {
            title: String::new(),
            found: label.map(|label| (SongId(0), label)),
        }
    }
}

impl NewSong {
    fn first_lines(&self, head: PasteHead) -> FirstLines {
        FirstLines {
            title: !self.lyrics_first,
            artist: !self.lyrics_first && self.author_line.unwrap_or(head.second_alone),
        }
    }

    /// The song the page would save.
    fn model(&self, tr: &crate::i18n::Tr) -> Song {
        let first = self.first_lines(PasteHead::of(&self.text));
        let mut song = Song::from_new_paste_as(&self.text, &tr.t("new-song-verse"), first);
        if let Some(artist) = &self.artist {
            song.artist = artist.trim().to_owned();
        }
        if let Some(lines) = self.lines {
            song.slide_rule = rule_of(lines);
        }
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
    artist: String,
    first: FirstLines,
    tags: Vec<(usize, String)>,
    slides: Vec<view::SongPageSlide>,
    look: view::SlideLook,
    lines: usize,
    targets: Vec<String>,
    target: Option<usize>,
    can_save: bool,
    confirm_discard: bool,
    existing: Option<String>,
}

impl NewSongData {
    pub(in crate::app) fn state(&self) -> view::NewSongState<'_> {
        view::NewSongState {
            text: &self.text,
            title: &self.title,
            artist: &self.artist,
            title_line: self.first.title,
            author_line: self.first.artist,
            tags: &self.tags,
            slides: &self.slides,
            look: &self.look,
            lines: self.lines,
            targets: &self.targets,
            target: self.target,
            can_save: self.can_save,
            confirm_discard: self.confirm_discard,
            existing: self.existing.as_deref(),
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

/// What the view shows for `page`, adding to `targets[target]`.
pub(in crate::app) fn data_of(
    tr: &crate::i18n::Tr,
    page: &NewSong,
    targets: Vec<String>,
    target: Option<usize>,
    look: view::SlideLook,
) -> NewSongData {
    let song = page.model(tr);
    let head = PasteHead::of(&page.text);
    let first = page.first_lines(head);
    let tags = [
        (head.first.filter(|_| first.title), "new-song-title-field"),
        (
            head.second.filter(|_| first.artist),
            "new-song-artist-field",
        ),
    ]
    .into_iter()
    .filter_map(|(line, word)| Some((line?, tr.t(word))))
    .collect();
    NewSongData {
        first,
        tags,
        artist: song.artist.clone(),
        text: page.text.clone(),
        title: song.title.clone(),
        slides: slides_of(tr, &song),
        look,
        lines: lines_of(song.slide_rule),
        targets,
        target,
        can_save: song.validate().is_ok(),
        confirm_discard: page.confirm_discard,
        existing: page.same.found.as_ref().map(|(_, label)| label.clone()),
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
            // Not a fixed one unless chosen: the song would be in every run order.
            section_of(&self.items, at)
                .filter(|id| has(*id) && super::run_fixed::fixed_of(&self.items, *id).is_none())
        });
        if self.page == Some(view::Page::NewSong) {
            return;
        }
        self.open_page(view::Page::NewSong);
        if self.page == Some(view::Page::NewSong) {
            self.new_song = Some(NewSong {
                target,
                lines: Some(self.ui.state.new_song_lines),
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
        self.look_for_the_same_song();
    }

    /// Finds the library's song with the page's title, ignoring accents and case. Only a new
    /// title is looked up.
    fn look_for_the_same_song(&mut self) {
        let Some(page) = self.new_song.as_mut() else {
            return;
        };
        let title = normalise(&page.model(&self.tr).title);
        if title == page.same.title {
            return;
        }
        let found = self
            .summaries
            .iter()
            .find(|song| !title.is_empty() && normalise(&song.title) == title)
            .map(|song| {
                let label = if song.artist.is_empty() {
                    song.title.clone()
                } else {
                    format!("{} · {}", song.title, song.artist)
                };
                (song.id, label)
            });
        page.same = Same { title, found };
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
        let look = self.slide_look(None);
        Some(data_of(&self.tr, page, names, target, look))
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
                view::NewSongIntent::Artist(artist) => page.artist = Some(artist),
                view::NewSongIntent::TitleLine(on) => page.lyrics_first = !on,
                view::NewSongIntent::AuthorLine(on) => page.author_line = Some(on),
                view::NewSongIntent::Lines(lines) => {
                    page.lines = Some(lines);
                    // The next song starts from it.
                    self.ui.state.new_song_lines = lines;
                }
                view::NewSongIntent::Target(index) => {
                    page.target =
                        index.and_then(|index| sections(&self.items).get(index).map(|s| s.0));
                }
                view::NewSongIntent::SaveOnly => self.save_new_song(false, ctx),
                view::NewSongIntent::SaveAndAdd => self.save_new_song(true, ctx),
                view::NewSongIntent::DiscardYes => self.close_page(),
                view::NewSongIntent::DiscardNo => page.confirm_discard = false,
                view::NewSongIntent::UseExisting => self.use_the_same_song(ctx),
                view::NewSongIntent::SaveAsVersion => self.save_as_version(ctx),
            }
        }
    }

    /// "Usar essa": the library's song goes into the run order, and the paste is dropped.
    fn use_the_same_song(&mut self, ctx: &egui::Context) {
        let Some(page) = self.new_song.as_ref() else {
            return;
        };
        let Some((song, _)) = page.same.found else {
            return;
        };
        self.add_known_song(page.target, song, None, ctx);
    }

    /// "Salvar como versão": the paste becomes another version of that song, and that version
    /// goes into the run order.
    fn save_as_version(&mut self, ctx: &egui::Context) {
        let Some(page) = self.new_song.as_ref() else {
            return;
        };
        let Some((song, _)) = page.same.found else {
            return;
        };
        let target = page.target;
        let text = page.model(&self.tr);
        let stored = {
            let mut library = lock_library(&self.library);
            library.versions(song).and_then(|versions| {
                // "Versão 2", or the next number the song does not use.
                let name = (versions.len() + 1..)
                    .map(|number| {
                        self.tr
                            .t_args("new-song-version-name", &[("number", number.to_string())])
                    })
                    .find(|name| versions.iter().all(|version| &version.name != name))
                    .unwrap_or_default();
                library.create_version(song, &name, &text)
            })
        };
        match stored {
            Ok(version) => self.add_known_song(target, song, Some(version), ctx),
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    fn add_known_song(
        &mut self,
        target: Option<ItemId>,
        song: SongId,
        version: Option<VersionId>,
        ctx: &egui::Context,
    ) {
        let at = add_index(&self.items, target, self.live);
        self.remember_run();
        let result = {
            let mut library = lock_library(&self.library);
            library
                .add_item_version(self.event.id, song, version)
                .and_then(|item| {
                    library.move_item(item, at)?;
                    Ok(item)
                })
        };
        match result {
            Ok(item) => {
                if let Err(err) = self.reload_lists() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.close_page();
                self.select_item(item);
                ctx.request_repaint();
            }
            Err(err) => {
                self.forget_run();
                self.notice.problem(library_notice(&self.tr, &err));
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
            self.notice.problem(song_problem_text(&self.tr, &err));
            return;
        }
        let at = add_index(&self.items, page.target, self.live);
        let behind = page.behind;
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
                library.move_item(item, at)?;
                Ok((id, Some(item)))
            })
        };
        match result {
            Ok((id, item)) => {
                if let Some(file) = behind {
                    let own = patmos_library::SongBackground::Media(file);
                    self.set_library_song_background(id, Some(own), ctx);
                }
                if let Err(err) = self.reload_lists() {
                    self.notice.problem(library_notice(&self.tr, &err));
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
                self.notice.problem(library_notice(&self.tr, &err));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use patmos_core::{SlideRule, Step};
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
        assert_eq!(data.slides.len(), 6);
        assert_eq!(data.lines, 2);
        assert!(data.can_save);
    }

    #[test]
    fn a_toggle_never_rewrites_the_paste_or_what_was_typed() {
        use view::NewSongIntent as Intent;
        let (mut app, ctx) = app();
        app.open_new_song();
        let text = "Casa aberta\nBanda do Pátio\n\nO vento abre\na porta";
        app.apply_new_song_intents(vec![Intent::Text(text.to_owned())], &ctx);
        let read = |app: &PatmosApp| {
            let data = app.new_song_data().expect("open");
            (data.title, data.artist, data.first, data.tags.len())
        };
        let start = read(&app);
        assert_eq!(start.0, "Casa aberta");
        assert_eq!(start.1, "Banda do Pátio", "found alone under the title");
        assert_eq!(start.3, 2);
        app.apply_new_song_intents(vec![Intent::TitleLine(false)], &ctx);
        let off = read(&app);
        assert_eq!(
            (off.0.as_str(), off.1.as_str(), off.3),
            ("Casa aberta", "", 0)
        );
        assert!(!off.2.artist, "there is no second line without a first");
        app.apply_new_song_intents(vec![Intent::TitleLine(true)], &ctx);
        assert_eq!(read(&app), start);
        assert_eq!(app.new_song.as_ref().expect("open").text, text);

        // Touched, it stays as it was put, whatever is pasted next.
        app.apply_new_song_intents(vec![Intent::AuthorLine(false)], &ctx);
        app.apply_new_song_intents(vec![Intent::Text(format!("{text}\ne entra"))], &ctx);
        assert_eq!(read(&app).1, "");
        app.apply_new_song_intents(
            vec![
                Intent::Title("Porta".into()),
                Intent::Artist("Ana".into()),
                Intent::AuthorLine(true),
                Intent::TitleLine(false),
                Intent::TitleLine(true),
            ],
            &ctx,
        );
        let typed = read(&app);
        assert_eq!((typed.0.as_str(), typed.1.as_str()), ("Porta", "Ana"));
    }

    #[test]
    fn the_split_reaches_the_song_and_the_next_page_starts_from_it() {
        let (mut app, ctx) = app();
        for (lines, rule) in [
            (0, SlideRule::Paragraph),
            (1, SlideRule::Lines(1)),
            (3, SlideRule::Lines(3)),
            (4, SlideRule::Lines(4)),
        ] {
            app.open_new_song();
            type_paste(&mut app);
            app.apply_new_song_intents(
                vec![
                    view::NewSongIntent::Title(format!("Casa {lines}")),
                    view::NewSongIntent::Lines(lines),
                    view::NewSongIntent::SaveOnly,
                ],
                &ctx,
            );
            let id = app
                .summaries
                .iter()
                .find(|song| song.title == format!("Casa {lines}"))
                .expect("saved")
                .id;
            let song = lock_library(&app.library).get_song(id).expect("song");
            assert_eq!(song.slide_rule, rule);
            app.open_new_song();
            assert_eq!(app.new_song_data().expect("open").lines, lines);
            app.close_page();
        }
    }

    #[test]
    fn a_title_already_in_the_library_is_said_and_can_be_used_or_versioned() {
        use view::NewSongIntent as Intent;
        let (mut app, ctx) = app();
        app.open_new_song();
        app.apply_new_song_intents(vec![Intent::Text("Casa Abérta\n\nUma linha".into())], &ctx);
        app.sync_new_song();
        assert_eq!(app.new_song_data().expect("open").existing, None);
        app.apply_new_song_intents(vec![Intent::SaveOnly], &ctx);
        let songs = app.summaries.len();

        // Accents and case do not count.
        app.open_new_song();
        app.apply_new_song_intents(
            vec![Intent::Text("casa aberta\n\nOutra linha".into())],
            &ctx,
        );
        app.sync_new_song();
        let data = app.new_song_data().expect("open");
        assert_eq!(data.existing.as_deref(), Some("Casa Abérta"));
        assert!(data.can_save, "it never blocks saving");
        let rows = app.items.len();
        app.apply_new_song_intents(vec![Intent::UseExisting], &ctx);
        assert_eq!(app.page, None);
        assert_eq!(app.summaries.len(), songs, "no second song");
        assert_eq!(app.items.len(), rows + 1);
        let song = app.summaries[0].id;

        app.open_new_song();
        app.apply_new_song_intents(
            vec![Intent::Text("casa aberta\n\nOutra linha".into())],
            &ctx,
        );
        app.sync_new_song();
        app.apply_new_song_intents(vec![Intent::SaveAsVersion], &ctx);
        assert_eq!(app.page, None);
        assert_eq!(app.summaries.len(), songs);
        assert_eq!(app.items.len(), rows + 2);
        let versions = lock_library(&app.library).versions(song).expect("versions");
        assert_eq!(versions.len(), 2);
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
