//! "Editar" on a picture or a video: what the page shows and does. Each change is stored at once
//! and is one step of Ctrl/Cmd+Z.

use eframe::egui;
use patmos_core::Encaixe;
use patmos_library::{MediaId, MediaKind, RunItem};

use super::item_rename::NamePrompt;
use super::library_panel::Pick;
use super::undo::UndoStep;
use super::view::{self, EditFileIntent as Intent, Topic};
use super::{PatmosApp, Swatch, library_notice, lock_library};

/// The open page: the file, what its name box holds, and the topic to go back to.
pub(in crate::app) struct EditFile {
    pub file: MediaId,
    name: String,
    pub from: Option<Topic>,
}

/// The page's data, copied out of the application.
pub(in crate::app) struct EditFileData {
    title: String,
    name: String,
    still: Option<egui::TextureHandle>,
    pixels: Option<[u32; 2]>,
    encaixe: Encaixe,
    collections: Vec<(String, bool)>,
    video: bool,
    on_air: bool,
    section: Option<String>,
}

impl EditFileData {
    pub(in crate::app) fn state(&self) -> view::EditFileState<'_> {
        view::EditFileState {
            title: &self.title,
            name: &self.name,
            still: self.still.as_ref(),
            pixels: self.pixels,
            encaixe: self.encaixe,
            collections: &self.collections,
            video: self.video,
            on_air: self.on_air,
            section: self.section.as_deref(),
        }
    }
}

impl PatmosApp {
    pub(in crate::app) fn open_edit_file(&mut self, file: MediaId) {
        let Some(media) = self.media.iter().find(|media| media.id == file) else {
            return;
        };
        let name = media.name.clone();
        let from = self.floating.topic();
        self.open_page(view::Page::EditFile);
        if self.page == Some(view::Page::EditFile) {
            self.edit_file = Some(EditFile { file, name, from });
        }
    }

    /// Drops the page's state once the page is closed, with what was typed in the name box
    /// stored; and closes the page when its file is gone.
    pub(in crate::app) fn sync_edit_file(&mut self) {
        let open = self.page == Some(view::Page::EditFile);
        let gone = self
            .edit_file
            .as_ref()
            .is_none_or(|page| !self.media.iter().any(|media| media.id == page.file));
        if open && gone {
            self.close_page();
        }
        if self.page != Some(view::Page::EditFile) && self.edit_file.is_some() {
            self.store_file_name();
            self.edit_file = None;
        }
    }

    pub(in crate::app) fn edit_file_data(&mut self) -> Option<EditFileData> {
        if self.page != Some(view::Page::EditFile) {
            return None;
        }
        let file = self.edit_file.as_ref()?.file;
        let still = match self.swatch_for(file) {
            Swatch::Image(texture) => Some(texture),
            Swatch::Film | Swatch::Pending => None,
        };
        let page = self.edit_file.as_ref()?;
        let media = self.media.iter().find(|media| media.id == file)?;
        Some(EditFileData {
            title: media.name.clone(),
            name: page.name.clone(),
            still,
            pixels: media.width.zip(media.height).map(|(w, h)| [w, h]),
            encaixe: media.encaixe,
            collections: self.collections_of(file),
            video: media.kind == MediaKind::Video,
            on_air: self.file_on_air(file),
            section: self.target_section_name(),
        })
    }

    /// The chosen section's name: where "Adicionar" puts the file.
    pub(in crate::app) fn target_section_name(&self) -> Option<String> {
        let target = self.library_target?;
        self.items.iter().find_map(|item| match item {
            RunItem::Section(section) if section.id == target && !section.special => {
                Some(section.name.clone())
            }
            _ => None,
        })
    }

    /// Stores the name box. An empty or unchanged one leaves the name as it is.
    fn store_file_name(&mut self) {
        let Some(page) = &self.edit_file else {
            return;
        };
        let (file, name) = (page.file, page.name.trim().to_owned());
        let Some(old) = self.media.iter().find(|media| media.id == file) else {
            return;
        };
        let old = old.name.clone();
        if name.is_empty() || name == old {
            return;
        }
        if self.name_file(file, &name) {
            self.push_undo(UndoStep::Renamed(file, old));
        }
    }

    /// Renames the file, everywhere it shows.
    pub(in crate::app) fn name_file(&mut self, file: MediaId, name: &str) -> bool {
        let renamed = lock_library(&self.library).rename_media(file, name);
        let renamed = renamed.and_then(|()| self.refresh_media());
        if let Err(err) = renamed.and_then(|()| self.reload_items()) {
            self.notice.problem(library_notice(&self.tr, &err));
            return false;
        }
        self.refresh_library_lists();
        if let Some(page) = &mut self.edit_file
            && page.file == file
        {
            page.name = name.to_owned();
        }
        true
    }

    pub(in crate::app) fn apply_edit_file_intents(
        &mut self,
        intents: Vec<Intent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            let Some(file) = self.edit_file.as_ref().map(|page| page.file) else {
                return;
            };
            match intent {
                Intent::Name(name) => {
                    if let Some(page) = &mut self.edit_file {
                        page.name = name;
                    }
                }
                Intent::NameDone => self.store_file_name(),
                Intent::Encaixe(mode) => {
                    let old = self.media.iter().find(|media| media.id == file);
                    let Some(old) = old.map(|media| media.encaixe) else {
                        continue;
                    };
                    if old != mode {
                        self.store_encaixe(&[file], mode, ctx);
                        self.push_undo(UndoStep::Fitted(file, old));
                    }
                }
                Intent::Collection(at) => {
                    if let Some(list) = self.toggle_in_playlist(file, at) {
                        self.push_undo(UndoStep::Listed(file, list));
                    }
                }
                Intent::NewCollection => {
                    self.name_prompt = Some(NamePrompt::NewCollection {
                        file,
                        name: String::new(),
                        fault: None,
                    });
                }
                Intent::MakeSlides => {
                    self.leave_edit_file();
                    self.make_slides_from(file);
                }
                Intent::MakeLyrics => self.make_lyrics_over(file),
                Intent::UseBackground => {
                    self.set_event_background(Some(file));
                }
                Intent::Add => self.add_picks(vec![Pick::Media(file)]),
            }
        }
    }

    /// Back to the library as it was left.
    pub(in crate::app) fn leave_edit_file(&mut self) {
        let from = self.edit_file.as_ref().and_then(|page| page.from);
        self.store_file_name();
        self.edit_file = None;
        self.close_page();
        if let Some(topic) = from {
            self.floating.open_topic(topic);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_change_is_stored_and_each_is_one_undo_step() {
        let dir = tempfile::tempdir().expect("dir");
        let source = dir.path().join("antes.png");
        image::RgbaImage::new(4, 4).save(&source).expect("picture");
        let mut library =
            patmos_library::Library::open(&dir.path().join("patmos.db")).expect("library");
        let file = library.import_media(&source).expect("import");
        let (mut app, _) = crate::app::tests::app_on(library);
        let ctx = egui::Context::default();
        app.refresh_media().expect("media");
        app.refresh_library_lists();
        let stored = |app: &PatmosApp| {
            let media = app.media.iter().find(|m| m.id == file).expect("file");
            (media.name.clone(), media.encaixe)
        };
        let old = stored(&app).1;

        app.open_library_on(view::RunLibrary::Media);
        app.library_data(&ctx);
        app.library_panel.picked = vec![Pick::Media(file)];
        app.open_edit_file(file);
        app.library_data(&ctx);
        assert_eq!(app.page, Some(view::Page::EditFile));
        app.apply_edit_file_intents(
            vec![
                Intent::Name("Depois".to_owned()),
                Intent::NameDone,
                Intent::Encaixe(Encaixe::Stretch),
            ],
            &ctx,
        );
        assert_eq!(stored(&app), ("Depois".to_owned(), Encaixe::Stretch));

        app.undo_latest(&ctx);
        assert_eq!(stored(&app), ("Depois".to_owned(), old));
        app.undo_latest(&ctx);
        assert_eq!(stored(&app).0, "antes.png");

        app.apply_edit_file_intents(vec![Intent::NewCollection], &ctx);
        if let Some(NamePrompt::NewCollection { name, .. }) = &mut app.name_prompt {
            *name = "Natal".to_owned();
        }
        app.apply_name_prompt(crate::app::item_rename::NameChoice::Confirm, &ctx);
        assert_eq!(app.name_prompt, None);
        let lists = app.collections_of(file);
        assert!(lists.contains(&("Natal".to_owned(), true)), "{lists:?}");

        app.leave_page();
        assert_eq!(app.page, None);
        app.library_data(&ctx);
        assert_eq!(app.library_panel.picked, vec![Pick::Media(file)]);
        app.sync_edit_file();
        assert!(app.edit_file.is_none());
    }
}
