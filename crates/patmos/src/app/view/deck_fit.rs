//! How a deck's images meet the screen: "Ajustar" in the header, and a card's own entry.
//!
//! Each names what it changes: one image, the selected ones, or the whole deck.

use eframe::egui::{self, Id, Rect};
use patmos_core::Encaixe;
use patmos_kit::{Button, Icon, Metrics, ThemeExt, Width, space};

use super::run_order::{MenuAction, encaixe_id, encaixe_menu, show_entries};
use super::viewer::{DeckIn, Intent};
use crate::i18n::Tr;

/// "Ajustar" in the header, at scale 1.
pub(super) const BUTTON_W: f32 = 120.0;
/// Both menus, at scale 1. The longest first line and "Várias" fit in it.
pub(super) const MENU_W: f32 = 264.0;

fn menu_id() -> Id {
    Id::unique("deck-fit-menu")
}

/// Whether "Todas as imagens" is ticked while some are selected. Forgotten when the menu closes.
fn whole_id() -> Id {
    Id::unique("deck-fit-whole")
}

/// Opens or closes the header's menu. The design screen uses it.
#[cfg(feature = "design")]
pub(crate) fn set_menu(ctx: &egui::Context, open: bool) {
    if open {
        egui::Popup::open_id(ctx, menu_id());
    } else {
        egui::Popup::close_id(ctx, menu_id());
    }
}

/// Draws the menu of card `index` open, or none. The design screen uses it.
#[cfg(feature = "design")]
pub(crate) fn draw_card(ctx: &egui::Context, index: Option<usize>) {
    ctx.data_mut(|data| data.insert_temp(Id::unique("deck-fit-drawn"), index));
}

#[cfg(feature = "design")]
pub(super) fn drawn_card(ctx: &egui::Context) -> Option<usize> {
    ctx.data(|data| data.get_temp::<Option<usize>>(Id::unique("deck-fit-drawn")))
        .flatten()
}

fn selected(deck: &DeckIn<'_>) -> Vec<usize> {
    deck.cards
        .iter()
        .enumerate()
        .filter(|(_, card)| card.selected)
        .map(|(index, _)| index)
        .collect()
}

/// The fit those images share. `None` when they differ.
fn shared(deck: &DeckIn<'_>, slides: Option<&[usize]>) -> Option<Encaixe> {
    let mut fits = deck
        .cards
        .iter()
        .enumerate()
        .filter(|(index, _)| slides.is_none_or(|slides| slides.contains(index)))
        .map(|(_, card)| card.encaixe);
    let first = fits.next()?;
    fits.all(|fit| fit == first).then_some(first)
}

/// The four choices, the one in use ticked.
fn modes(body: &mut patmos_kit::MenuBody<'_>, tr: &Tr, shown: Option<Encaixe>) -> Option<Encaixe> {
    match show_entries(body, tr, &encaixe_menu(shown).children, &mut Vec::new()) {
        Some(MenuAction::SetEncaixe(mode)) => Some(mode),
        _ => None,
    }
}

/// "Várias" beside images that differ, where no choice is ticked.
fn mixed(tr: &Tr, shown: Option<Encaixe>) -> Option<String> {
    shown.is_none().then(|| tr.t("deck-fit-mixed"))
}

/// The header's button and its menu. With a selection, the first two rows say which images the
/// choice is for.
pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    deck: &DeckIn<'_>,
) -> Option<Intent> {
    let open = egui::Popup::is_id_open(ui.ctx(), menu_id());
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("deck-fit")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let pressed = Button::new(&tr.t("deck-fit"))
        .icon(Icon::Image)
        .width(Width::Fixed(BUTTON_W))
        .on(open)
        .enabled(enabled)
        .show(&mut child, metrics, "deck-fit")
        .intent
        .is_some();
    if !enabled {
        egui::Popup::close_id(ui.ctx(), menu_id());
        return None;
    }
    if pressed {
        egui::Popup::toggle_id(ui.ctx(), menu_id());
    }
    if !egui::Popup::is_id_open(ui.ctx(), menu_id()) {
        ui.data_mut(|data| data.remove::<bool>(whole_id()));
        return None;
    }
    let picked = selected(deck);
    let whole = picked.is_empty()
        || ui
            .data(|data| data.get_temp::<bool>(whole_id()))
            .unwrap_or(false);
    let slides = (!whole).then_some(picked.as_slice());
    let fit = shared(deck, slides);
    let popup = egui::Popup::new(menu_id(), ui.ctx().clone(), rect, ui.layer_id())
        .gap(metrics.space(space::XXS))
        .align(egui::RectAlign::BOTTOM_END)
        .open_memory(None)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let every = tr.t_count("deck-fit-all", deck.cards.len());
    let some = tr.t_count("deck-fit-selected", picked.len());
    let value = mixed(tr, fit);
    let mut now_whole = whole;
    let shown = patmos_kit::Menu::new(MENU_W).show(popup, metrics, &ui.theme(), |body| {
        if picked.is_empty() {
            body.heading(&match &value {
                Some(value) => format!("{every} · {value}"),
                None => every.clone(),
            });
        } else {
            for (label, all) in [(&some, false), (&every, true)] {
                let chosen = whole == all;
                let row = body
                    .item(label)
                    .check(Some(chosen))
                    .value(value.as_deref().filter(|_| chosen))
                    .show();
                if row.intent.is_some() {
                    now_whole = all;
                }
            }
        }
        body.separator();
        modes(body, tr, fit)
    });
    ui.data_mut(|data| data.insert_temp(whole_id(), now_whole && !picked.is_empty()));
    shown.and_then(|shown| shown.inner).map(|mode| Intent::Fit {
        id: deck.id,
        slides: (!whole).then_some(picked),
        mode,
    })
}

/// A card's "Ajustar imagem". On a card that is one of several selected, it is for all of them.
pub(super) fn card_entry(
    body: &mut patmos_kit::MenuBody<'_>,
    tr: &Tr,
    deck: &DeckIn<'_>,
    index: usize,
) -> Option<Intent> {
    let mut slides = selected(deck);
    if !slides.contains(&index) {
        slides = vec![index];
    }
    let fit = shared(deck, Some(&slides));
    let value = tr.t(fit.map_or("deck-fit-mixed", encaixe_id));
    let label = tr.t_count("deck-fit-images", slides.len());
    let mode = body
        .submenu(&label, Some(&value), |body| modes(body, tr, fit))
        .flatten()?;
    body.close();
    Some(Intent::Fit {
        id: deck.id,
        slides: Some(slides),
        mode,
    })
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Vec2};

    use super::super::run_order::Swatch;
    use super::super::viewer::Card;
    use super::*;

    struct Page {
        ctx: egui::Context,
        lang: &'static str,
        texts: Vec<(String, Pos2)>,
    }

    impl Page {
        fn new(lang: &'static str) -> Self {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            Self {
                ctx,
                lang,
                texts: Vec::new(),
            }
        }

        /// One frame of the header's button, or of a menu with the entry of card `card`.
        fn frame(
            &mut self,
            deck: &DeckIn<'_>,
            card: Option<usize>,
            events: Vec<Event>,
        ) -> Option<Intent> {
            let tr = Tr::new(self.lang);
            let metrics = Metrics::new(1.0);
            let button = Rect::from_min_size(Pos2::new(600.0, 40.0), Vec2::new(BUTTON_W, 32.0));
            let mut out = None;
            let mut full = self.ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events,
                    ..Default::default()
                },
                |ui| match card {
                    None => out = show(ui, button, metrics, true, &tr, deck),
                    Some(index) => {
                        let id = Id::unique("card");
                        egui::Popup::open_id(ui.ctx(), id);
                        let popup = egui::Popup::new(id, ui.ctx().clone(), button, ui.layer_id())
                            .open_memory(None);
                        let shown = patmos_kit::Menu::new(MENU_W).show(
                            popup,
                            metrics,
                            &ui.theme(),
                            |body| card_entry(body, &tr, deck, index),
                        );
                        out = shown.and_then(|shown| shown.inner);
                    }
                },
            );
            self.texts = std::mem::take(&mut full.shapes)
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some((
                        text.galley.job.text.clone(),
                        text.visual_bounding_rect().center(),
                    )),
                    _ => None,
                })
                .collect();
            full.drop_without_applying_deltas();
            out
        }

        fn at(&self, label: &str) -> Pos2 {
            self.texts
                .iter()
                .rev()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| panic!("{label} in {:?}", self.texts))
                .1
        }

        fn has(&self, label: &str) -> bool {
            self.texts.iter().any(|(text, _)| text == label)
        }

        fn click(&mut self, deck: &DeckIn<'_>, card: Option<usize>, label: &str) -> Option<Intent> {
            let pos = self.at(label);
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let mut out = self.frame(deck, card, vec![Event::PointerMoved(pos)]);
            for events in [
                vec![button(true)],
                vec![button(false)],
                Vec::new(),
                Vec::new(),
            ] {
                out = self.frame(deck, card, events).or(out);
            }
            out
        }
    }

    fn cards(fits: &[Encaixe], picked: &[usize]) -> Vec<Card<'static>> {
        fits.iter()
            .enumerate()
            .map(|(index, fit)| Card {
                swatch: Swatch::Pending,
                live: false,
                waiting: false,
                previewed: false,
                selected: picked.contains(&index),
                encaixe: *fit,
                pixels: None,
            })
            .collect()
    }

    fn deck<'a>(cards: &'a [Card<'a>]) -> DeckIn<'a> {
        DeckIn {
            id: 7,
            cards,
            interval_ms: None,
            looping: false,
            presets: &[],
            zoom: 200,
            open: 0,
        }
    }

    fn fit(slides: Option<Vec<usize>>, mode: Encaixe) -> Option<Intent> {
        Some(Intent::Fit {
            id: 7,
            slides,
            mode,
        })
    }

    #[test]
    fn the_header_names_the_whole_deck_and_says_when_its_images_differ() {
        for (lang, button, every, mixed, fill) in [
            (
                "pt-BR",
                "Ajustar",
                "Todas as 3 imagens",
                "Todas as 3 imagens · Várias",
                "Preencher",
            ),
            ("en", "Fit", "All 3 images", "All 3 images · Mixed", "Fill"),
        ] {
            let same = cards(&[Encaixe::Stretch; 3], &[]);
            let mut page = Page::new(lang);
            page.frame(&deck(&same), None, Vec::new());
            page.click(&deck(&same), None, button);
            assert!(page.has(every), "{:?}", page.texts);
            assert_eq!(
                page.click(&deck(&same), None, fill),
                fit(None, Encaixe::Fill)
            );
            page.frame(&deck(&same), None, Vec::new());
            assert!(!page.has(every), "a choice closes the menu");

            let differ = cards(&[Encaixe::Fit, Encaixe::Fill, Encaixe::Fit], &[]);
            page.click(&deck(&differ), None, button);
            assert!(page.has(mixed), "{:?}", page.texts);
        }
    }

    #[test]
    fn a_selection_is_named_first_and_the_whole_deck_can_still_be_picked() {
        let some = cards(&[Encaixe::Fit; 4], &[1, 3]);
        let mut page = Page::new("pt-BR");
        page.frame(&deck(&some), None, Vec::new());
        page.click(&deck(&some), None, "Ajustar");
        assert!(page.has("2 imagens selecionadas"));
        assert_eq!(
            page.click(&deck(&some), None, "Esticar"),
            fit(Some(vec![1, 3]), Encaixe::Stretch)
        );
        page.frame(&deck(&some), None, Vec::new());
        page.click(&deck(&some), None, "Ajustar");
        assert_eq!(page.click(&deck(&some), None, "Todas as 4 imagens"), None);
        assert!(page.has("Esticar"), "the menu stays for the fit");
        assert_eq!(
            page.click(&deck(&some), None, "Esticar"),
            fit(None, Encaixe::Stretch)
        );
        // The next time starts with the selection again.
        page.frame(&deck(&some), None, Vec::new());
        page.click(&deck(&some), None, "Ajustar");
        assert_eq!(
            page.click(&deck(&some), None, "Original"),
            fit(Some(vec![1, 3]), Encaixe::Original)
        );
    }

    #[test]
    fn a_card_is_for_itself_or_for_the_selection_it_is_part_of() {
        for (index, label, slides) in [
            (0, "Ajustar imagem", vec![0]),
            (3, "Ajustar 2 imagens", vec![1, 3]),
        ] {
            let some = cards(&[Encaixe::Fit; 4], &[1, 3]);
            let mut page = Page::new("pt-BR");
            page.frame(&deck(&some), Some(index), Vec::new());
            page.frame(&deck(&some), Some(index), Vec::new());
            let row = page.at(label);
            page.frame(&deck(&some), Some(index), vec![Event::PointerMoved(row)]);
            page.frame(&deck(&some), Some(index), Vec::new());
            page.frame(&deck(&some), Some(index), Vec::new());
            assert_eq!(
                page.click(&deck(&some), Some(index), "Preencher"),
                fit(Some(slides), Encaixe::Fill)
            );
        }
    }
}
