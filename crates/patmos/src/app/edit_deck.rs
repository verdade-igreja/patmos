//! "Editar" on slides: what the page shows and does. Each change is stored at once and is one
//! step of Ctrl/Cmd+Z.

use eframe::egui;
use patmos_core::Encaixe;
use patmos_library::{DeckId, LibraryError, MediaId, MediaKind};

use super::library_panel::Pick;
use super::undo::UndoStep;
use super::view::{self, EditDeckIntent as Intent, Topic};
use super::{PatmosApp, Swatch, library_notice, lock_library};

/// The open page: the deck as last read, the picture chosen, and the topic to go back to.
pub(in crate::app) struct EditDeck {
    pub deck: DeckId,
    title: String,
    name: String,
    images: Vec<MediaId>,
    fits: Vec<Encaixe>,
    chosen: usize,
    pub from: Option<Topic>,
    /// "Da biblioteca" is open.
    pub picking: bool,
}

/// A picture's thumbnail, once painted, and its size.
type Still = (Option<egui::TextureHandle>, Option<[u32; 2]>);

/// The page's data, copied out of the application.
pub(in crate::app) struct EditDeckData {
    title: String,
    name: String,
    pictures: Vec<Still>,
    chosen: usize,
    encaixe: Encaixe,
    on_air: bool,
    library: Option<Vec<Still>>,
    section: Option<String>,
}

impl EditDeckData {
    pub(in crate::app) fn pictures(&self) -> Vec<view::EditDeckPicture<'_>> {
        Self::shown(&self.pictures)
    }

    pub(in crate::app) fn library(&self) -> Option<Vec<view::EditDeckPicture<'_>>> {
        self.library.as_deref().map(Self::shown)
    }

    fn shown(pictures: &[Still]) -> Vec<view::EditDeckPicture<'_>> {
        pictures
            .iter()
            .map(|(still, pixels)| view::EditDeckPicture {
                still: still.as_ref(),
                pixels: *pixels,
            })
            .collect()
    }

    pub(in crate::app) fn state<'a>(
        &'a self,
        pictures: &'a [view::EditDeckPicture<'a>],
        library: Option<&'a [view::EditDeckPicture<'a>]>,
    ) -> view::EditDeckState<'a> {
        view::EditDeckState {
            title: &self.title,
            name: &self.name,
            pictures,
            chosen: self.chosen,
            encaixe: self.encaixe,
            on_air: self.on_air,
            library,
            section: self.section.as_deref(),
        }
    }
}

impl PatmosApp {
    pub(in crate::app) fn open_edit_deck(&mut self, deck: DeckId) {
        let from = self.floating.topic();
        let Ok(kept) = lock_library(&self.library).capture_deck(deck) else {
            return;
        };
        self.open_page(view::Page::EditDeck);
        if self.page == Some(view::Page::EditDeck) {
            self.edit_deck = Some(EditDeck {
                deck,
                title: kept.name().to_owned(),
                name: kept.name().to_owned(),
                images: kept.images().to_vec(),
                fits: kept.fits().to_vec(),
                chosen: 0,
                from,
                picking: false,
            });
        }
    }

    /// Reads the deck again after it was changed, here or by "Desfazer".
    pub(in crate::app) fn reload_edit_deck(&mut self) {
        let Some(page) = &mut self.edit_deck else {
            return;
        };
        let Ok(kept) = lock_library(&self.library).capture_deck(page.deck) else {
            return;
        };
        if page.title != kept.name() {
            page.title = kept.name().to_owned();
            page.name = page.title.clone();
        }
        page.images = kept.images().to_vec();
        page.fits = kept.fits().to_vec();
        page.chosen = page.chosen.min(page.images.len().saturating_sub(1));
    }

    /// Drops the page's state once the page is closed, with the name box stored.
    pub(in crate::app) fn sync_edit_deck(&mut self) {
        let open = self.page == Some(view::Page::EditDeck);
        if open && self.edit_deck.is_none() {
            self.close_page();
        }
        if self.page != Some(view::Page::EditDeck) && self.edit_deck.is_some() {
            self.store_deck_name();
            self.edit_deck = None;
        }
    }

    pub(in crate::app) fn edit_deck_data(&mut self) -> Option<EditDeckData> {
        if self.page != Some(view::Page::EditDeck) {
            return None;
        }
        let page = self.edit_deck.as_ref()?;
        let (images, chosen) = (page.images.clone(), page.chosen);
        let pictures = self.stills(&images);
        let picking = self.edit_deck.as_ref()?.picking;
        let library = picking.then(|| {
            let ids = self.library_pictures();
            self.stills(&ids)
        });
        let page = self.edit_deck.as_ref()?;
        Some(EditDeckData {
            title: page.title.clone(),
            name: page.name.clone(),
            pictures,
            chosen,
            encaixe: page.fits.get(chosen).copied().unwrap_or(Encaixe::Fit),
            on_air: self.deck_on_air(page.deck),
            library,
            section: self.target_section_name(),
        })
    }

    /// The pictures "Da biblioteca" offers, in the library's order.
    fn library_pictures(&self) -> Vec<MediaId> {
        self.media
            .iter()
            .filter(|media| media.kind == MediaKind::Image)
            .map(|media| media.id)
            .collect()
    }

    fn stills(&mut self, ids: &[MediaId]) -> Vec<Still> {
        ids.iter()
            .map(|id| {
                let still = match self.swatch_for(*id) {
                    Swatch::Image(texture) => Some(texture),
                    Swatch::Film | Swatch::Pending => None,
                };
                let pixels = self
                    .media
                    .iter()
                    .find(|media| media.id == *id)
                    .and_then(|media| media.width.zip(media.height))
                    .map(|(w, h)| [w, h]);
                (still, pixels)
            })
            .collect()
    }

    /// One change of the deck in the library, as one step of undo.
    fn change_deck(
        &mut self,
        ctx: &egui::Context,
        change: impl FnOnce(&mut patmos_library::Library, DeckId) -> Result<(), LibraryError>,
    ) {
        let Some(deck) = self.edit_deck.as_ref().map(|page| page.deck) else {
            return;
        };
        let done = {
            let mut library = lock_library(&self.library);
            library
                .capture_deck(deck)
                .and_then(|kept| change(&mut library, deck).map(|()| kept))
        };
        match done {
            Ok(kept) => {
                self.push_undo(UndoStep::Deck(kept));
                if let Err(err) = self.reload_items() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
                self.refresh_library_lists();
                self.sync_live_deck(ctx);
                self.reload_edit_deck();
                ctx.request_repaint_of(self.output_id);
            }
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Stores the name box. An empty or unchanged one leaves the name as it is.
    fn store_deck_name(&mut self) {
        let Some(page) = &self.edit_deck else {
            return;
        };
        let name = page.name.trim().to_owned();
        if name.is_empty() || name == page.title {
            return;
        }
        self.change_deck(&egui::Context::default(), |library, deck| {
            library.rename_deck(deck, &name)
        });
    }

    pub(in crate::app) fn apply_edit_deck_intents(
        &mut self,
        intents: Vec<Intent>,
        ctx: &egui::Context,
    ) {
        for intent in intents {
            let Some(page) = &mut self.edit_deck else {
                return;
            };
            let (mut images, mut fits) = (page.images.clone(), page.fits.clone());
            fits.resize(images.len(), Encaixe::Fit);
            match intent {
                Intent::Name(name) => page.name = name,
                Intent::NameDone => self.store_deck_name(),
                Intent::Choose(at) => page.chosen = at.min(images.len().saturating_sub(1)),
                Intent::Move(from, to) => {
                    if from == to || from >= images.len() || to >= images.len() {
                        continue;
                    }
                    let (image, fit) = (images.remove(from), fits.remove(from));
                    images.insert(to, image);
                    fits.insert(to, fit);
                    page.chosen = to;
                    self.change_deck(ctx, |library, deck| {
                        library.set_deck_slides(deck, &images, &fits)
                    });
                }
                Intent::Remove(at) => {
                    if images.len() <= 1 || at >= images.len() {
                        continue;
                    }
                    images.remove(at);
                    fits.remove(at);
                    self.change_deck(ctx, |library, deck| {
                        library.set_deck_slides(deck, &images, &fits)
                    });
                }
                Intent::Encaixe(mode) => {
                    let at = page.chosen;
                    if fits.get(at) != Some(&mode) {
                        self.change_deck(ctx, |library, deck| {
                            library.set_deck_fit(deck, Some(&[at]), mode)
                        });
                    }
                }
                Intent::AddPictures => {
                    let deck = page.deck;
                    self.open_file_dialog(super::file_dialog::DialogRequest::LibraryDeckImages {
                        deck,
                        title: self.tr.t("deck-pick-files"),
                        filter_name: self.tr.t("deck-file-filter"),
                    });
                }
                Intent::Library(open) => page.picking = open,
                Intent::AddFromLibrary(at) => {
                    let deck = page.deck;
                    if let Some(id) = self.library_pictures().get(at).copied() {
                        self.append_to_library_deck(deck, vec![id], ctx);
                    }
                }
                Intent::Drop(paths) => {
                    let after = super::imports::After::AppendToLibraryDeck { deck: page.deck };
                    self.import_deck_images(&paths, after);
                }
                Intent::Add => {
                    let deck = page.deck;
                    let entry = self.library_panel.decks.iter().find(|d| d.id == deck);
                    if let Some(entry) = entry.cloned() {
                        self.add_picks(vec![Pick::Deck(entry)]);
                    }
                }
            }
        }
    }

    /// Pictures brought from disk join the end of a library deck.
    pub(in crate::app) fn append_to_library_deck(
        &mut self,
        deck: DeckId,
        ids: Vec<MediaId>,
        ctx: &egui::Context,
    ) {
        if ids.is_empty() || self.edit_deck.as_ref().is_none_or(|page| page.deck != deck) {
            return;
        }
        let Some(page) = &self.edit_deck else {
            return;
        };
        let (mut images, mut fits) = (page.images.clone(), page.fits.clone());
        fits.resize(images.len(), Encaixe::Fit);
        fits.extend(ids.iter().map(|id| self.encaixe_of_media(*id).0));
        images.extend(ids);
        self.change_deck(ctx, |library, deck| {
            library.set_deck_slides(deck, &images, &fits)
        });
    }

    /// Back to the library as it was left. With "Da biblioteca" open, back to the slides.
    pub(in crate::app) fn leave_edit_deck(&mut self) {
        if let Some(page) = &mut self.edit_deck
            && page.picking
        {
            page.picking = false;
            return;
        }
        let from = self.edit_deck.as_ref().and_then(|page| page.from);
        self.store_deck_name();
        self.edit_deck = None;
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
    fn order_name_and_fit_are_stored_and_undone() {
        let dir = tempfile::tempdir().expect("dir");
        let mut library =
            patmos_library::Library::open(&dir.path().join("patmos.db")).expect("library");
        let ids: Vec<MediaId> = [1_u8, 2, 3]
            .iter()
            .map(|shade| {
                let source = dir.path().join(format!("{shade}.png"));
                image::RgbaImage::from_pixel(4, 4, image::Rgba([*shade, 0, 0, 255]))
                    .save(&source)
                    .expect("picture");
                library.import_media(&source).expect("import")
            })
            .collect();
        let deck = library.create_deck("Avisos", &ids[..2]).expect("deck");
        let (mut app, _) = crate::app::tests::app_on(library);
        let ctx = egui::Context::default();
        app.refresh_media().expect("media");
        app.refresh_library_lists();
        let stored = |app: &PatmosApp| {
            let kept = lock_library(&app.library).capture_deck(deck).expect("deck");
            (kept.name().to_owned(), kept.images().to_vec())
        };

        app.open_edit_deck(deck);
        assert_eq!(app.page, Some(view::Page::EditDeck));
        app.apply_edit_deck_intents(
            vec![
                Intent::Move(0, 1),
                Intent::Name("Semana".to_owned()),
                Intent::NameDone,
            ],
            &ctx,
        );
        app.append_to_library_deck(deck, vec![ids[2]], &ctx);
        assert_eq!(
            stored(&app),
            ("Semana".to_owned(), vec![ids[1], ids[0], ids[2]])
        );
        app.apply_edit_deck_intents(vec![Intent::Remove(0)], &ctx);
        assert_eq!(stored(&app).1, vec![ids[0], ids[2]]);
        app.apply_edit_deck_intents(vec![Intent::Library(true)], &ctx);
        let offered = app.library_pictures();
        let at = offered
            .iter()
            .position(|id| *id == ids[1])
            .expect("offered");
        app.apply_edit_deck_intents(vec![Intent::AddFromLibrary(at)], &ctx);
        assert_eq!(stored(&app).1, vec![ids[0], ids[2], ids[1]]);
        app.leave_edit_deck();
        assert_eq!(app.page, Some(view::Page::EditDeck), "only the grid closes");
        app.undo_latest(&ctx);
        assert_eq!(stored(&app).1, vec![ids[0], ids[2]]);

        for _ in 0..4 {
            app.undo_latest(&ctx);
        }
        assert_eq!(stored(&app), ("Avisos".to_owned(), ids[..2].to_vec()));

        app.leave_page();
        assert_eq!(app.page, None);
    }
}
