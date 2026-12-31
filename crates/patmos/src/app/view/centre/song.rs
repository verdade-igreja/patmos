//! A song open in the centre: its section buttons, a grid of slide cards, the slide search that
//! opens over them, and the graph.
//!
//! The view takes plain data ([`SongIn`]) and returns [`Intent`]s. It never names the application
//! type. A click is [`Intent::Slide`]; the app decides select or on air with [`super::super::on_air`].
//! The rules (which slides a search finds, where the next hit is, how many columns fit) are pure
//! functions, tested without a window.

use super::super::purpose::{Purpose, PurposeExt};
use eframe::egui::{
    self, Align, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use patmos_core::{plain, spans};
use patmos_kit::ThemeExt;

use super::super::super::format_bar;
use crate::i18n::Tr;
use patmos_kit::arrows;
use patmos_kit::{self, Metrics, TextRole, radius, size, space};

use super::super::{CHIP_H, FONT_SLIDE, live_rows};
use super::sections::{self, SectionKey};

/// The narrowest slide card. The grid takes as many columns as fit, up to [`COLUMNS_MAX`].
pub(crate) const SLIDE_MIN_W: f32 = 220.0;
/// A song with long lines gets cards at least this wide, when its longest line needs it.
pub(crate) const SLIDE_LONG_W: f32 = 280.0;
pub(crate) const COLUMNS_MAX: usize = 4;
/// Lines of text the edit box has room for, whatever the cards' height.
const EDIT_LINES: usize = 4;
pub(crate) const LINE_H: f32 = 19.0;
pub(crate) const HEADING_H: f32 = 18.0;
pub(crate) const BADGE_H: f32 = 18.0;
pub(crate) const LIVE_STROKE: f32 = 2.0;

/// Line height of a lyric card, as a multiple of the slide font. The song editor's preview.
const LYRIC_LINE: f32 = 1.2;
/// "Editar texto" in the card's menu.
const EDIT_MENU_W: f32 = 180.0;

/// One slide of the song, in arrangement order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Card {
    /// The section name, or "Instrumental".
    pub heading: String,
    /// The slide text with its markup. For a note, the text of the note.
    pub text: String,
    /// A note is read by the operator and never projected.
    pub note: bool,
    /// The slide's recorded time, already worded. The grid does not show it.
    #[allow(dead_code)]
    pub timing: Option<String>,
    /// This slide is on the output.
    pub live: bool,
    /// Live while the wall is frozen on another slide.
    pub waiting: bool,
    /// Próximo shows this slide.
    pub next: bool,
}

/// The slide being corrected and its draft.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EditIn<'a> {
    pub row: usize,
    pub text: &'a str,
    /// Take the keyboard focus now, so the command keys stop and Esc cancels.
    pub focus: bool,
}

/// One arrangement chip under the graph (K14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChipIn {
    pub label: String,
    pub current: bool,
}

pub(crate) struct GraphIn<'a> {
    pub song: &'a patmos_core::Song,
    pub arrangement: &'a [patmos_core::Step],
    /// The section on air (a detour's too).
    pub current: Option<usize>,
    /// The arrangement step on air, none on a detour or when the song is not live.
    pub current_step: Option<usize>,
    pub detour: bool,
    pub chips: &'a [ChipIn],
}

/// A text model the song can use. The picker moves to the item menu; the data stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelChoice {
    pub id: i64,
    pub name: String,
}

pub(crate) struct SongIn<'a> {
    pub title: &'a str,
    pub cards: &'a [Card],
    /// The card drawn selected. Live is [`Card::live`] and wins the outline.
    pub chosen: Option<usize>,
    pub edit: Option<EditIn<'a>>,
    pub search: &'a str,
    /// The slide search is open over the grid. `Some(true)`: its field takes the keyboard now.
    pub find: Option<bool>,
    /// The slide the search is on.
    pub found: Option<usize>,
    /// The song's sections that have slides, in order.
    pub sections: &'a [SectionKey],
    /// The header switch is on: one click goes on air. The grid does not read this; tests do.
    #[allow(dead_code)]
    pub quick: bool,
    /// The saved text models. The item menu reads them (ticket 06); tests read them now.
    #[allow(dead_code)]
    pub models: &'a [ModelChoice],
    /// The song's own model. `None` follows the run order's.
    #[allow(dead_code)]
    pub model: Option<i64>,
    pub graph: Option<GraphIn<'a>>,
    /// The church can see the output. Off keeps the live outline and drops the amber badge.
    pub projection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A click on a card, or the second click of a double click.
    Slide {
        index: usize,
        double: bool,
    },
    /// "Editar texto" on the card's menu.
    BeginEdit(usize),
    /// The draft changed.
    EditText(String),
    /// The edit box took the focus that [`EditIn::focus`] asked for.
    EditFocused,
    /// "Atualizar" or Ctrl/Cmd+Enter.
    Save,
    /// "Cancelar" or Esc.
    Cancel,
    Search(String),
    /// The slide the search went to. Nothing is chosen by it.
    Found(Option<usize>),
    /// Opens or closes the slide search.
    Find(bool),
    /// The search field took the keyboard that [`SongIn::find`] asked for.
    FindFocused,
    /// A section button: what its number key does.
    Section(usize),
    Node {
        section: usize,
        double: bool,
    },
    Chip {
        step: usize,
        double: bool,
    },
    /// The graph's title row used to send this. The apply arm stays.
    #[allow(dead_code)]
    Record,
    /// The graph's title row used to send this. The apply arm stays.
    #[allow(dead_code)]
    EditArrangement,
    /// The picker of the song's text model. `None` follows the run order's.
    #[allow(dead_code)]
    Model(Option<i64>),
    /// The song title. The graph no longer paints it; the item menu will send this.
    #[allow(dead_code)]
    Rename,
}

/// Where the caller paints a slide picture. The grid leaves these empty.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) struct Pictures {
    pub main: Option<Rect>,
    /// The previous slide's thumbnail and its row.
    pub prev: Option<(Rect, usize)>,
    pub next: Option<(Rect, usize)>,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub pictures: Pictures,
    /// What the headless tests aim at.
    pub places: Places,
}

/// Rectangles of what was drawn. Parts that are not drawn stay empty.
#[derive(Clone, Debug, Default)]
pub(crate) struct Places {
    pub cards: Vec<Rect>,
    pub update: Option<Rect>,
    pub cancel: Option<Rect>,
    pub search_prev: Option<Rect>,
    pub search_next: Option<Rect>,
    /// The scrolling grid, above the search slot.
    pub grid: Option<Rect>,
    /// The slide search, while it is open over the grid.
    pub search: Option<Rect>,
    /// The section buttons, in the order given.
    pub sections: Vec<Rect>,
    /// "Editar texto", while the card's menu is open.
    pub edit_item: Option<Rect>,
    /// The edit box's text, while a card is being edited.
    pub edit_text: Option<Rect>,
}

impl Out {
    pub(crate) fn empty() -> Self {
        Self {
            intents: Vec::new(),
            pictures: Pictures::default(),
            places: Places::default(),
        }
    }
}

// Rules ------------------------------------------------------------------------------------

/// What a search looks at: the shown text of a slide, markers dropped.
fn searchable(card: &Card) -> String {
    card.text.lines().map(plain).collect::<Vec<_>>().join("\n")
}

/// The slides that hold the word, in order. Accents and case are ignored. An empty query finds
/// nothing.
pub(crate) fn hits(cards: &[Card], query: &str) -> Vec<usize> {
    let query = patmos_library::normalise(query);
    if query.is_empty() {
        return Vec::new();
    }
    cards
        .iter()
        .enumerate()
        .filter(|(_, card)| patmos_library::normalise(&searchable(card)).contains(&query))
        .map(|(index, _)| index)
        .collect()
}

/// The hit after (or before) `from`, wrapping round. With no slide chosen the first hit is next
/// and the last is previous.
pub(crate) fn step_hit(hits: &[usize], from: Option<usize>, forward: bool) -> Option<usize> {
    let first = hits.first().copied()?;
    let last = hits.last().copied()?;
    Some(match (from, forward) {
        (None, true) => first,
        (None, false) => last,
        (Some(from), true) => hits
            .iter()
            .copied()
            .find(|hit| *hit > from)
            .unwrap_or(first),
        (Some(from), false) => hits
            .iter()
            .rev()
            .copied()
            .find(|hit| *hit < from)
            .unwrap_or(last),
    })
}

/// Columns that fit `width` with cards at least `min` wide and `gap` between them.
pub(crate) fn columns(width: f32, min: f32, gap: f32) -> usize {
    (((width + gap) / (min + gap)).floor() as usize).max(1)
}

/// The card Enter selects when nothing is selected: the one after `live`, or the first.
/// Empty songs have none. This is not a card gesture and does not go on air.
pub(crate) fn after_live(live: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match live {
        Some(index) if index.saturating_add(1) < count => Some(index + 1),
        _ => Some(0),
    }
}

/// A card with room for `lines` lines of text.
pub(crate) fn card_height(metrics: Metrics, lines: usize) -> f32 {
    let pad = metrics.space(space::MD);
    pad * 2.0 + metrics.px(HEADING_H) + metrics.space(space::XS) + metrics.px(LINE_H) * lines as f32
}

/// The lines of the song's longest slide: every card is as tall as that one needs.
pub(crate) fn longest(cards: &[Card]) -> usize {
    cards
        .iter()
        .map(|card| card.text.lines().count())
        .max()
        .unwrap_or(1)
        .max(1)
}

/// The narrowest card for this song, in points: what its widest line needs, between
/// [`SLIDE_MIN_W`] and [`SLIDE_LONG_W`].
fn card_min_width(ui: &egui::Ui, metrics: Metrics, cards: &[Card]) -> f32 {
    let font = metrics.font(TextRole::Body);
    let color = ui.theme().text.primary;
    let widest = cards
        .iter()
        .flat_map(|card| card.text.lines())
        .map(|line| {
            ui.painter()
                .layout_no_wrap(plain(line), font.clone(), color)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    (widest + metrics.space(space::MD) * 2.0)
        .ceil()
        .clamp(metrics.px(SLIDE_MIN_W), metrics.px(SLIDE_LONG_W))
}

// Drawing ----------------------------------------------------------------------------------

fn at(ui: &mut egui::Ui, rect: Rect, salt: &str, layout: egui::Layout) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(layout),
    );
    child.set_clip_rect(rect);
    child
}

pub(super) fn show_slides(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    song: &SongIn<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    ui.painter().rect_filled(rect, 0, ui.theme().surface.bg);
    let sections_h = metrics.px(sections::SECTIONS_H).min(rect.height());
    let keys = Rect::from_min_size(rect.min, Vec2::new(rect.width(), sections_h));
    let grid = Rect::from_min_max(Pos2::new(rect.left(), keys.bottom()), rect.max)
        .shrink2(Vec2::new(metrics.space(space::LG), 0.0));
    if grid.width() <= 0.0 {
        return;
    }
    sections::show(ui, keys, metrics, song.sections, out);
    out.places.grid = Some(grid);
    show_grid(ui, grid, metrics, tr, song, out);
    if let Some(focus) = song.find {
        show_search(ui, rect, metrics, tr, song, focus, out);
    } else {
        ui.data_mut(|data| data.insert_temp(find_focus_id(), false));
    }
}

fn find_focus_id() -> egui::Id {
    egui::Id::unique("song-slide-find-focused")
}

/// Whether the slide search had the keyboard when it was last drawn.
pub(crate) fn find_focused(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp(find_focus_id()))
        .unwrap_or(false)
}

fn show_grid(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    song: &SongIn<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    if song.cards.is_empty() {
        let mut child = at(
            ui,
            rect,
            "song-slides-empty",
            egui::Layout::top_down(Align::Min),
        );
        let text = tr.t("song-slides-empty");
        child.label(
            egui::RichText::new(text)
                .font(metrics.font(TextRole::Body))
                .color(ui.theme().text.muted),
        );
        return;
    }
    let gap = metrics.space(space::MD);
    let min_w = card_min_width(ui, metrics, song.cards);
    let cols = columns(rect.width(), min_w, gap).min(COLUMNS_MAX);
    let card_h = card_height(metrics, longest(song.cards));
    let edit_h = card_h.max(card_height(metrics, EDIT_LINES));
    let memory_id = egui::Id::NULL.with("song-slides-last-chosen");
    // A new choice comes into sight, else a slide the search went to. Closing the search moves
    // nothing.
    let now = (song.chosen, song.found);
    let last: Option<(Option<usize>, Option<usize>)> = ui.data(|data| data.get_temp(memory_id));
    let reveal = match last {
        Some(last) if last.0 == now.0 && last.1 == now.1 => None,
        Some(last) if last.0 == now.0 => song.found,
        _ => song.chosen,
    };
    ui.data_mut(|data| data.insert_temp(memory_id, now));
    let mut child = at(
        ui,
        rect,
        "song-slide-grid",
        egui::Layout::top_down(Align::Min),
    );
    patmos_kit::scroll_y(&mut child, "song-slides-scroll", |ui| {
        let width = ui.available_width().max(1.0);
        let card_w = ((width - gap * (cols - 1) as f32) / cols as f32).max(0.0);
        let rows = song.cards.len().div_ceil(cols);
        let mut content_h = card_h * rows as f32 + gap * rows.saturating_sub(1) as f32;
        if song.edit.is_some() {
            content_h = content_h.max(edit_h);
        }
        let mut editing = None;
        let (area, _) = ui.allocate_exact_size(Vec2::new(width, content_h), Sense::hover());
        // The arrows only move the keyboard: choosing a slide may put it on air.
        let scope = ui.scope_id();
        let moved = arrows::moved(ui, arrows_id(), song.cards.len(), cols, |index| {
            scope.with(("song-card", index))
        });
        for (index, card) in song.cards.iter().enumerate() {
            let row = index / cols;
            let col = index % cols;
            let slot = Rect::from_min_size(
                Pos2::new(
                    area.left() + col as f32 * (card_w + gap),
                    area.top() + row as f32 * (card_h + gap),
                ),
                Vec2::new(card_w, card_h),
            );
            if let Some(edit) = song.edit.filter(|edit| edit.row == index) {
                editing = Some((slot, index, card, edit));
                continue;
            }
            let chosen = song.chosen == Some(index);
            paint_card(
                ui,
                metrics,
                tr,
                (index, cols),
                card,
                chosen,
                song.projection,
                song.search,
                slot,
                out,
            );
            if moved.is_some_and(|moved| moved.to == index) {
                arrows::reveal(ui, slot);
            }
            if song.found == Some(index) {
                ui.painter().rect_stroke(
                    slot,
                    CornerRadius::same(metrics.radius(radius::MD)),
                    Stroke::new(metrics.px(size::FOCUS_RING), ui.theme().border.focus),
                    StrokeKind::Inside,
                );
            }
            if reveal == Some(index) {
                ui.scroll_to_rect(slot, None);
            }
        }
        // The box needs more room than a short card. It covers the cards under it, and moves none.
        if let Some((slot, index, card, edit)) = editing {
            let top = slot.top().min(area.bottom() - edit_h);
            let slot =
                Rect::from_min_size(Pos2::new(slot.left(), top), Vec2::new(slot.width(), edit_h));
            // A click on the box's own edge is not a click on the card it covers.
            let _ = ui.interact(slot, ui.scope_id().with("song-edit-box"), Sense::click());
            if edit.focus {
                ui.scroll_to_rect(slot, None);
            }
            edit_form(ui, slot, metrics, tr, index, card, edit, out);
        }
    });
}

/// A card's outline: amber 2 px when live, blue 1 px when only selected, a hairline at rest.
fn paint_outline(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    live: bool,
    waiting: bool,
    selected: bool,
) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(radius::MD));
    let (stroke, color) = if live {
        (LIVE_STROKE, theme.emphasis)
    } else if waiting {
        (1.0, theme.emphasis)
    } else if selected {
        (1.0, theme.accent.base)
    } else {
        (1.0, theme.border.subtle)
    };
    ui.painter().rect(
        rect,
        corner,
        theme.surface.card,
        Stroke::new(stroke, color),
        StrokeKind::Inside,
    );
}

/// The "AO VIVO" badge, its top-right corner at `corner`.
fn badge(ui: &egui::Ui, corner: Pos2, metrics: Metrics, label: &str) -> Rect {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Caption);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.surface.bg)
        .size()
        .x;
    let h = metrics.px(BADGE_H);
    let rect = Rect::from_min_size(
        Pos2::new(corner.x - text_w - metrics.space(space::MD) * 2.0, corner.y),
        Vec2::new(text_w + metrics.space(space::MD) * 2.0, h),
    );
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(metrics.radius(radius::SM)),
        theme.emphasis,
    );
    patmos_kit::paint_text(
        ui,
        rect,
        label,
        font,
        theme.surface.bg,
        Align2::CENTER_CENTER,
    );
    rect
}

/// The badge's rectangle, without painting it, so a live card keeps the same heading room.
fn reserved_badge(ui: &egui::Ui, corner: Pos2, metrics: Metrics, label: &str) -> Rect {
    let font = metrics.strong(TextRole::Caption);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, ui.theme().surface.bg)
        .size()
        .x;
    let h = metrics.px(BADGE_H);
    Rect::from_min_size(
        Pos2::new(corner.x - text_w - metrics.space(space::MD) * 2.0, corner.y),
        Vec2::new(text_w + metrics.space(space::MD) * 2.0, h),
    )
}

/// The words the search found in a line of a card, marked behind the text.
fn paint_found(ui: &egui::Ui, row: Rect, metrics: Metrics, line: &str, search: &str) {
    let found = patmos_library::find_in(line, search);
    if found.is_empty() {
        return;
    }
    let galley = ui.painter().layout_no_wrap(
        line.to_owned(),
        metrics.font(TextRole::Body),
        ui.theme().text.primary,
    );
    let x_at = |byte: usize| {
        let cursor = egui::text::CCursor::new(line[..byte].chars().count());
        row.left() + galley.pos_from_cursor(cursor).min.x
    };
    for range in found {
        let mark = Rect::from_x_y_ranges(x_at(range.start)..=x_at(range.end), row.y_range());
        ui.painter().rect_filled(
            mark.intersect(row),
            CornerRadius::same(metrics.radius(radius::SM)),
            ui.theme().accent.bg,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_card(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    (index, cols): (usize, usize),
    card: &Card,
    chosen: bool,
    projection: bool,
    search: &str,
    rect: Rect,
    out: &mut Out,
) {
    out.places.cards.push(rect);
    let response = ui.interact(
        rect,
        ui.scope_id().with(("song-card", index)),
        Sense::click(),
    );
    arrows::row(arrows_id(), index, cols, &response);
    // On the slide that is on air Enter is a click: it does not start it again.
    let enter = !card.live && arrows::enter_pressed(&response);
    if ui.is_rect_visible(rect) {
        paint_outline(ui, rect, metrics, card.live, card.waiting, chosen);
        let pad = metrics.space(space::MD);
        let inner = rect.shrink(pad);
        let heading =
            Rect::from_min_size(inner.min, Vec2::new(inner.width(), metrics.px(HEADING_H)));
        let label = tr.t("song-live-tag");
        // The badge slot stays on a live card whether or not the church can see it.
        let badge_rect = if card.live {
            Some(if projection {
                badge(ui, heading.right_top(), metrics, &label)
            } else {
                reserved_badge(ui, heading.right_top(), metrics, &label)
            })
        } else if card.waiting {
            let tag = tr.t("song-waiting-tag");
            Some(live_rows::next_tag(ui, heading.right_top(), metrics, &tag))
        } else {
            card.next.then(|| {
                live_rows::next_tag(ui, heading.right_top(), metrics, &tr.t("song-next-tag"))
            })
        };
        let text_right = badge_rect.map_or(heading.right(), |badge| {
            badge.left() - metrics.space(space::XS)
        });
        patmos_kit::paint_text(
            ui,
            Rect::from_min_max(
                heading.min,
                Pos2::new(text_right.max(heading.left()), heading.bottom()),
            ),
            &card.heading,
            metrics.strong(TextRole::Caption),
            ui.theme().text.step,
            Align2::LEFT_CENTER,
        );
        let mut y = heading.bottom() + metrics.space(space::XS);
        for line in card.text.lines() {
            let line = plain(line);
            let row = Rect::from_min_size(
                Pos2::new(inner.left(), y),
                Vec2::new(inner.width(), metrics.px(LINE_H)),
            );
            paint_found(ui, row, metrics, &line, search);
            patmos_kit::paint_text(
                ui,
                row,
                &line,
                metrics.font(TextRole::Body),
                ui.theme().text.primary,
                Align2::LEFT_CENTER,
            );
            y += metrics.px(LINE_H);
        }
    }
    arrows::ring(ui, rect, metrics, metrics.radius(radius::MD), &response);
    card_menu(ui, metrics, tr, index, &response, out);
    // A right click opens the menu and is not a slide. `clicked` is the primary button.
    if enter || !response.secondary_clicked() && response.double_clicked() {
        out.intents.push(Intent::Slide {
            index,
            double: true,
        });
    } else if !response.secondary_clicked() && response.clicked() {
        out.intents.push(Intent::Slide {
            index,
            double: false,
        });
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
}

fn arrows_id() -> egui::Id {
    egui::Id::unique("song-slides-arrows")
}

/// "Editar texto". A right click opens it; the click that opened it is not a slide.
fn card_menu(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    response: &egui::Response,
    out: &mut Out,
) {
    let open = if response.secondary_clicked() {
        Some(egui::SetOpenCommand::Bool(true))
    } else if response.clicked() {
        Some(egui::SetOpenCommand::Bool(false))
    } else {
        None
    };
    let popup = egui::Popup::context_menu(response).open_memory(open);
    let theme = ui.theme();
    let label = tr.t("song-slide-edit");
    let shown = patmos_kit::Menu::new(EDIT_MENU_W).show(popup, metrics, &theme, |body| {
        let pressed = body.item(&label).show();
        let picked = pressed.intent.is_some();
        (pressed.rect, picked)
    });
    if let Some(shown) = shown {
        out.places.edit_item = Some(shown.inner.0);
        if shown.inner.1 {
            out.intents.push(Intent::BeginEdit(index));
        }
    }
}

/// The card turned into a text box, in the same rectangle the card occupies.
#[allow(clippy::too_many_arguments)]
fn edit_form(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    card: &Card,
    edit: EditIn<'_>,
    out: &mut Out,
) {
    let id = egui::Id::NULL.with(("song-slide-edit", index));
    // egui drops the focus of a box on Escape before the frame is drawn, so the box counts as
    // focused when it was a frame ago.
    let focused = ui.memory(|memory| memory.has_focus(id) || memory.had_focus_last_frame(id));
    let (save_key, cancel_key) = if focused {
        ui.input_mut(|input| {
            (
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter),
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        })
    } else {
        (false, false)
    };
    paint_outline(ui, rect, metrics, false, false, true);
    let pad = metrics.space(space::XS);
    let gap = metrics.space(space::XS);
    let inner = rect.shrink(pad);
    let mut text = edit.text.to_owned();
    let mut changed = false;
    let mut pressed = None;
    let head_h = metrics.px(HEADING_H);
    let heading = Rect::from_min_size(inner.min, Vec2::new(inner.width(), head_h));
    patmos_kit::paint_text(
        ui,
        heading,
        &card.heading,
        metrics.strong(TextRole::Caption),
        ui.theme().text.step,
        Align2::LEFT_CENTER,
    );
    // The card cannot grow. The format icons share the button row, so the text keeps a line.
    let button_h = metrics.px(size::CONTROL_SM);
    let buttons = Rect::from_min_size(
        Pos2::new(inner.left(), inner.bottom() - button_h),
        Vec2::new(inner.width(), button_h),
    );
    let text_top = heading.bottom() + gap;
    let text_rect = Rect::from_min_max(
        Pos2::new(inner.left(), text_top),
        Pos2::new(inner.right(), (buttons.top() - gap).max(text_top)),
    );
    out.places.edit_text = Some(text_rect);
    let actions_left = if card.note {
        buttons.left()
    } else {
        let icons =
            Rect::from_min_size(buttons.min, Vec2::new(button_h * 3.0 + gap * 2.0, button_h));
        let mut bar = at(
            ui,
            icons,
            &format!("song-slide-format-{index}"),
            egui::Layout::left_to_right(Align::Center),
        );
        if let Some(kind) = format_bar::requested(&mut bar, metrics, tr, id, patmos_kit::Size::Sm) {
            format_bar::apply(ui, &mut text, id, kind);
            changed = true;
        }
        icons.right() + gap
    };
    if text_rect.height() > 1.0 {
        let response = patmos_kit::area_with_id(
            ui,
            metrics,
            text_rect,
            Some(id),
            patmos_kit::TextArea {
                text: &mut text,
                hint: "",
                enabled: true,
                min_rows: 1,
                focus: edit.focus || changed,
                invalid: false,
                muted_line: None,
                tags: &[],
                found: patmos_kit::Found::default(),
            },
        );
        changed |= response.intent == Some(patmos_kit::TextIntent::Changed);
    }
    if edit.focus {
        out.intents.push(Intent::EditFocused);
    }
    let actions = Rect::from_min_max(
        Pos2::new(actions_left.min(buttons.right()), buttons.top()),
        buttons.right_bottom(),
    );
    let mut row = at(
        ui,
        actions,
        &format!("song-slide-edit-buttons-{index}"),
        egui::Layout::left_to_right(Align::Center),
    );
    row.spacing_mut().item_spacing.x = gap;
    let each = ((actions.width() - gap) / 2.0 / metrics.scale).clamp(0.0, patmos_kit::BUTTON_W);
    let save = patmos_kit::Button::new(&tr.t("song-slide-update"))
        .purpose(Purpose::Save)
        .size(patmos_kit::Size::Sm)
        .width(patmos_kit::Width::Fixed(each))
        .show(&mut row, metrics, "song-slide-update");
    let cancel = patmos_kit::Button::new(&tr.t("song-slide-cancel"))
        .purpose(Purpose::Plain)
        .size(patmos_kit::Size::Sm)
        .width(patmos_kit::Width::Fixed(each))
        .show(&mut row, metrics, "song-slide-cancel");
    out.places.update = Some(save.rect);
    out.places.cancel = Some(cancel.rect);
    if save.intent.is_some() {
        pressed = Some(Intent::Save);
    } else if cancel.intent.is_some() {
        pressed = Some(Intent::Cancel);
    }
    if changed {
        out.intents.push(Intent::EditText(text));
    }
    if cancel_key {
        out.intents.push(Intent::Cancel);
    } else if save_key {
        out.intents.push(Intent::Save);
    } else if let Some(intent) = pressed {
        out.intents.push(intent);
    }
}

/// The slide search. It moves over the slides that hold the word, and never chooses one: with
/// "Publicar com um clique" on, a choice is on the projection.
fn show_search(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    song: &SongIn<'_>,
    focus: bool,
    out: &mut Out,
) {
    let found = hits(song.cards, song.search);
    let from = song.found.or(song.chosen);
    let shown = super::super::find_bar::show(
        ui,
        rect,
        metrics,
        tr,
        super::super::find_bar::Bar {
            id: egui::Id::unique("song-slide-find"),
            query: song.search,
            focus,
            place: from.and_then(|from| found.iter().position(|hit| *hit == from)),
            found: found.len(),
            below: false,
        },
    );
    if focus {
        out.intents.push(Intent::FindFocused);
    }
    if let Some(typed) = shown.typed {
        // The one in sight stays if it still has the word.
        let found = hits(song.cards, &typed);
        let to = from
            .filter(|from| found.contains(from))
            .or_else(|| step_hit(&found, from, true));
        out.intents.push(Intent::Search(typed));
        out.intents.push(Intent::Found(to));
    } else if let Some(forward) = shown.step
        && let Some(to) = step_hit(&found, from, forward)
    {
        out.intents.push(Intent::Found(Some(to)));
    }
    ui.data_mut(|data| data.insert_temp(find_focus_id(), shown.has_focus));
    out.places.search = Some(shown.rect);
    out.places.search_prev = Some(shown.previous);
    out.places.search_next = Some(shown.next);
}

/// The slide text with bold, italic and the emphasis colour. A note is all italic.
/// The song editor's preview uses this; the centre grid paints plain lines.
pub(crate) fn lyric_job(
    card: &Card,
    color: egui::Color32,
    emphasis: egui::Color32,
    width: f32,
    metrics: Metrics,
) -> egui::text::LayoutJob {
    let size = metrics.px(FONT_SLIDE);
    let line_height = Some(size * LYRIC_LINE);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    if card.note {
        job.append(
            &card.text,
            0.0,
            egui::text::TextFormat {
                font_id: patmos_kit::regular(size),
                color,
                italics: true,
                line_height,
                ..Default::default()
            },
        );
        return job;
    }
    let runs = spans(&card.text);
    if runs.is_empty() {
        job.append(
            "",
            0.0,
            egui::text::TextFormat {
                font_id: patmos_kit::regular(size),
                color,
                line_height,
                ..Default::default()
            },
        );
    }
    for span in runs {
        job.append(
            &span.text,
            0.0,
            egui::text::TextFormat {
                font_id: if span.bold {
                    patmos_kit::bold(size)
                } else {
                    patmos_kit::regular(size)
                },
                color: if span.emphasis { emphasis } else { color },
                italics: span.italic,
                line_height,
                ..Default::default()
            },
        );
    }
    job
}

pub(super) fn show_graph(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    song: &SongIn<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    ui.painter().rect_filled(rect, 0, ui.theme().surface.panel);
    let pad = metrics.space(space::MD);
    let body = rect.shrink(pad);
    let Some(graph) = &song.graph else {
        return;
    };
    if body.width() <= 0.0 || body.height() <= 0.0 {
        return;
    }
    let mut child = at(
        ui,
        body,
        "song-graph-body",
        egui::Layout::top_down(Align::Min),
    );
    egui::ScrollArea::vertical()
        .id_salt("song-graph-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width(body.width() - metrics.px(patmos_kit::space::SM));
            let cycle = super::graph::graph_of(graph.song, graph.arrangement);
            let at = super::graph::here(
                &cycle,
                graph.current_step,
                graph.current.filter(|_| graph.detour),
            );
            if let Some(hit) = super::graph::show(ui, metrics, &cycle, at, "song-cycle") {
                // A part with a section goes where the session sends a node click (its next
                // row, or a detour while live). An instrumental has none: it goes to its step.
                match cycle.nodes[hit.node].section {
                    Some(section) => out.intents.push(Intent::Node {
                        section,
                        double: hit.double,
                    }),
                    None => {
                        if let Some(step) =
                            super::graph::click_target(&cycle, graph.current_step, hit.node)
                        {
                            out.intents.push(Intent::Chip {
                                step,
                                double: hit.double,
                            });
                        }
                    }
                }
            }
            ui.add_space(metrics.px(patmos_kit::space::SM));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(metrics.px(patmos_kit::space::SM));
                for (step, chip) in graph.chips.iter().enumerate() {
                    let text_w = ui
                        .painter()
                        .layout_no_wrap(
                            chip.label.clone(),
                            patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
                            ui.theme().text.primary,
                        )
                        .size()
                        .x;
                    let width = text_w / metrics.scale + patmos_kit::space::MD * 2.0 + 2.0;
                    let pressed = patmos_kit::Button::new(&chip.label)
                        .size(patmos_kit::Size::Sm)
                        .width(patmos_kit::Width::Fixed(width.max(CHIP_H)))
                        .on(chip.current)
                        .show(ui, metrics, ("song-chip", step));
                    if pressed.intent.is_some() {
                        out.intents.push(Intent::Chip {
                            step,
                            double: false,
                        });
                    }
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(text: &str, note: bool) -> Card {
        Card {
            heading: String::new(),
            text: text.to_owned(),
            note,
            timing: None,
            next: false,
            live: false,
            waiting: false,
        }
    }

    #[test]
    fn search_ignores_accents_case_and_markers() {
        let cards = [
            card("Graça que me **alcançou**", false),
            card("Santo é o Senhor", false),
            card("tocar baixo", true),
            card("", false),
        ];
        assert_eq!(hits(&cards, "GRACA"), vec![0]);
        assert_eq!(hits(&cards, "alcancou"), vec![0]);
        assert_eq!(hits(&cards, "senhor"), vec![1]);
        assert_eq!(hits(&cards, "BAIXO"), vec![2], "a note is searched too");
        assert!(hits(&cards, "").is_empty());
        assert!(hits(&cards, "   ").is_empty());
        assert!(hits(&cards, "zzz").is_empty());
        assert_eq!(hits(&cards, "o"), vec![0, 1, 2]);
    }

    #[test]
    fn next_and_previous_hit_wrap_round() {
        let found = [1, 4, 7];
        assert_eq!(step_hit(&found, Some(1), true), Some(4));
        assert_eq!(step_hit(&found, Some(4), true), Some(7));
        assert_eq!(
            step_hit(&found, Some(7), true),
            Some(1),
            "wraps to the first"
        );
        assert_eq!(step_hit(&found, Some(7), false), Some(4));
        assert_eq!(
            step_hit(&found, Some(1), false),
            Some(7),
            "wraps to the last"
        );
        assert_eq!(step_hit(&found, Some(5), true), Some(7));
        assert_eq!(step_hit(&found, Some(5), false), Some(4));
        assert_eq!(step_hit(&found, None, true), Some(1));
        assert_eq!(step_hit(&found, None, false), Some(7));
        assert_eq!(step_hit(&[], Some(2), true), None);
    }

    #[test]
    fn columns_follow_the_width() {
        let min = SLIDE_MIN_W;
        let gap = patmos_kit::space::MD;
        assert_eq!(columns(0.0, min, gap), 1);
        assert_eq!(columns(min - 1.0, min, gap), 1);
        assert_eq!(columns(min, min, gap), 1);
        assert_eq!(columns(min + gap + min - 1.0, min, gap), 1);
        assert_eq!(columns(min + gap + min, min, gap), 2);
        assert_eq!(columns(900.0, min, gap), 3);
        assert_eq!(columns(4.0 * min + 3.0 * gap, min, gap), 4);
    }

    #[test]
    fn enter_with_nothing_selected_lands_after_the_live_card() {
        assert_eq!(after_live(None, 0), None);
        assert_eq!(after_live(None, 4), Some(0));
        assert_eq!(after_live(Some(1), 4), Some(2));
        assert_eq!(after_live(Some(3), 4), Some(0), "the last wraps");
        assert_eq!(after_live(Some(9), 4), Some(0));
    }

    // Headless drawing ------------------------------------------------------------------

    use super::super::super::shell::{Busy, Centre, OpenItem, Visibility, regions};
    use super::super::super::window_metrics::{SizeChoice, window_metrics};
    use super::super::{Split, show_split};

    fn cards() -> Vec<Card> {
        vec![
            Card {
                heading: "Verso 1".to_owned(),
                text: "Graça que me alcançou\ne me levantou".to_owned(),
                note: false,
                timing: Some("8 s".to_owned()),
                next: false,
                live: false,
                waiting: false,
            },
            Card {
                heading: "Refrão".to_owned(),
                text: "Santo é o **Senhor**".to_owned(),
                note: false,
                timing: None,
                next: false,
                live: true,
                waiting: false,
            },
            Card {
                heading: "Nota".to_owned(),
                text: "todos cantam".to_owned(),
                note: true,
                timing: None,
                next: false,
                live: false,
                waiting: false,
            },
        ]
    }

    fn song_in<'a>(
        cards: &'a [Card],
        chosen: Option<usize>,
        quick: bool,
        edit: Option<EditIn<'a>>,
        search: &'a str,
    ) -> SongIn<'a> {
        SongIn {
            title: "Graça",
            cards,
            chosen,
            edit,
            search,
            find: None,
            found: None,
            sections: &[],
            quick,
            models: &[],
            model: None,
            graph: None,
            projection: true,
        }
    }

    fn paint(
        ctx: &egui::Context,
        song: &SongIn<'_>,
        lang: &str,
        w: f32,
        h: f32,
        events: Vec<egui::Event>,
        enabled: bool,
    ) -> Out {
        paint_strip(ctx, song, lang, (w, h), events, enabled, true)
    }

    /// [`paint`], with the Fundos strip open or folded.
    fn paint_strip(
        ctx: &egui::Context,
        song: &SongIn<'_>,
        lang: &str,
        (w, h): (f32, f32),
        events: Vec<egui::Event>,
        enabled: bool,
        fundos: bool,
    ) -> Out {
        let tr = Tr::new(lang);
        let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
        let laid = regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos,
                fundos_rows: 1,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
                fundos_expanded: false,
            },
        );
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(window),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(show_split(
                    ui,
                    Split {
                        hint: laid.hint,
                        slides: laid.slides,
                        graph: laid.graph,
                    },
                    metrics,
                    enabled,
                    &tr,
                    Some(song),
                ));
            },
        )
        .drop_without_applying_deltas();
        out.expect("the split was drawn")
    }

    /// Height of one row in the kit's text box, at this window's scale.
    fn one_text_row(w: f32, h: f32) -> f32 {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
        let mut line = 0.0;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            },
            |ui| line = patmos_kit::area_height(ui, metrics, 1),
        )
        .drop_without_applying_deltas();
        line
    }

    /// Frames over a 1280×680 window: each entry of `script` is the events of one frame.
    fn run(song: &SongIn<'_>, lang: &str, script: Vec<Vec<egui::Event>>) -> Vec<Out> {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        script
            .into_iter()
            .map(|events| paint(&ctx, song, lang, 1280.0, 680.0, events, true))
            .collect()
    }

    fn click_at(pos: Pos2) -> Vec<Vec<egui::Event>> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![
            Vec::new(),
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ]
    }

    /// The intents of a click aimed with `aim` on the places of a first frame.
    fn click(song: &SongIn<'_>, aim: impl Fn(&Places) -> Pos2) -> Vec<Intent> {
        let first = run(song, "pt-BR", vec![Vec::new(), Vec::new()]);
        let pos = aim(&first[1].places);
        let outs = run(song, "pt-BR", click_at(pos));
        outs.into_iter().flat_map(|out| out.intents).collect()
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn a_click_on_a_card_asks_for_that_slide() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let got = click(&song, |places| places.cards[1].center());
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 1,
                double: false
            }]
        );
    }

    #[test]
    fn the_cards_menu_edits_that_slide_and_a_right_click_does_not_open_it() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let laid = paint(&ctx, &song, "pt-BR", 1280.0, 680.0, Vec::new(), true);
        let pos = laid.places.cards[1].center();
        let secondary = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![egui::Event::PointerMoved(pos)],
            true,
        );
        let _ = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![secondary(true)],
            true,
        );
        let opened = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![secondary(false)],
            true,
        );
        assert!(
            opened
                .intents
                .iter()
                .all(|intent| !matches!(intent, Intent::Slide { .. })),
            "{:?}",
            opened.intents
        );
        // The menu settles on the next frame; its first rect can still be moving.
        let settled = paint(&ctx, &song, "pt-BR", 1280.0, 680.0, Vec::new(), true);
        let item = settled.places.edit_item.expect("Editar texto");
        let primary = |pressed| egui::Event::PointerButton {
            pos: item.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![egui::Event::PointerMoved(item.center())],
            true,
        );
        let _ = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![primary(true)],
            true,
        );
        let picked = paint(
            &ctx,
            &song,
            "pt-BR",
            1280.0,
            680.0,
            vec![primary(false)],
            true,
        );
        assert!(
            picked.intents.contains(&Intent::BeginEdit(1)),
            "{:?}",
            picked.intents
        );
        assert!(
            picked
                .intents
                .iter()
                .all(|intent| !matches!(intent, Intent::Slide { .. })),
            "{:?}",
            picked.intents
        );
    }

    #[test]
    fn the_edit_box_replaces_the_card_and_saves_or_cancels() {
        let all = cards();
        let edit = |focus| {
            Some(EditIn {
                row: 0,
                text: "Graça que me alcançou",
                focus,
            })
        };
        let song = song_in(&all, Some(0), false, edit(true), "");
        let outs = run(&song, "pt-BR", vec![Vec::new(), Vec::new()]);
        let out = &outs[1];
        assert_eq!(out.places.cards.len(), 2, "card 0 is a box, not a card");
        assert!(out.intents.contains(&Intent::EditFocused));
        assert!(out.places.update.is_some() && out.places.cancel.is_some());
        let text_rect = out.places.edit_text.expect("the line");
        let line = one_text_row(1280.0, 680.0);
        assert!(
            text_rect.height() + 0.5 >= line,
            "the line is clipped: {} < {line}",
            text_rect.height()
        );
        let settled = song_in(&all, Some(0), false, edit(false), "");
        let pos = outs[1].places.update.expect("update").center();
        let got = click_intents(&settled, pos);
        assert!(got.contains(&Intent::Save), "{got:?}");
        let pos = outs[1].places.cancel.expect("cancel").center();
        let got = click_intents(&settled, pos);
        assert!(got.contains(&Intent::Cancel), "{got:?}");
    }

    fn click_intents(song: &SongIn<'_>, pos: Pos2) -> Vec<Intent> {
        run(song, "pt-BR", click_at(pos))
            .into_iter()
            .flat_map(|out| out.intents)
            .collect()
    }

    #[test]
    fn escape_and_ctrl_enter_work_only_while_the_edit_box_has_the_focus() {
        let all = cards();
        let focused = Some(EditIn {
            row: 0,
            text: "Graça",
            focus: true,
        });
        let song = song_in(&all, Some(0), false, focused, "");
        let ctrl = egui::Modifiers::COMMAND;
        let outs = run(
            &song,
            "pt-BR",
            vec![Vec::new(), Vec::new(), vec![key(egui::Key::Enter, ctrl)]],
        );
        assert!(
            outs[2].intents.contains(&Intent::Save),
            "{:?}",
            outs[2].intents
        );
        let outs = run(
            &song,
            "pt-BR",
            vec![
                Vec::new(),
                Vec::new(),
                vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
            ],
        );
        assert!(outs[2].intents.contains(&Intent::Cancel));
        let closed = song_in(&all, Some(0), false, None, "");
        let outs = run(
            &closed,
            "pt-BR",
            vec![
                Vec::new(),
                Vec::new(),
                vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
                vec![key(egui::Key::Enter, ctrl)],
            ],
        );
        assert!(outs.iter().all(|out| out.intents.is_empty()));
    }

    /// [`song_in`] with the slide search open.
    fn searching<'a>(cards: &'a [Card], chosen: usize, search: &'a str) -> SongIn<'a> {
        SongIn {
            find: Some(false),
            ..song_in(cards, Some(chosen), false, None, search)
        }
    }

    #[test]
    fn the_search_arrows_go_to_the_next_and_the_previous_hit() {
        let all = cards();
        let go = |index| {
            // The slide is shown, never chosen: a choice may be on the projection.
            vec![Intent::Found(Some(index))]
        };
        let song = searching(&all, 0, "o");
        let next = |places: &Places| places.search_next.expect("next").center();
        let previous = |places: &Places| places.search_prev.expect("previous").center();
        assert_eq!(click(&song, next), go(1));
        assert_eq!(click(&searching(&all, 2, "o"), next), go(0), "wraps");
        assert_eq!(click(&song, previous), go(2), "wraps backwards");
        assert!(click(&searching(&all, 0, "zzz"), next).is_empty());
    }

    #[test]
    fn the_search_opens_over_the_grid_and_moves_nothing() {
        let all = cards();
        let closed = song_in(&all, Some(0), false, None, "");
        let outs = run(&closed, "pt-BR", vec![Vec::new(), Vec::new()]);
        assert!(outs[1].places.search.is_none());
        let open = SongIn {
            find: Some(true),
            ..song_in(&all, Some(0), false, None, "")
        };
        let mut script = vec![Vec::new(), Vec::new()];
        script.push(vec![egui::Event::Text("gra".to_owned())]);
        let shown = run(&open, "pt-BR", script);
        assert_eq!(shown[2].places.cards, outs[1].places.cards);
        let over = shown[2].places.search.expect("the search");
        assert!(over.top() < shown[2].places.grid.expect("grid").top());
        assert!(shown[0].intents.contains(&Intent::FindFocused));
        // It has the keyboard at once.
        assert!(
            shown[2].intents.contains(&Intent::Search("gra".to_owned())),
            "{:?}",
            shown[2].intents
        );
        // A click on its edge is not a click on the card under it.
        let edge = over.left_bottom() + Vec2::new(3.0, -3.0);
        assert!(click_intents(&searching(&all, 0, ""), edge).is_empty());
    }

    /// A song of `count` slides, each with `lines` lines.
    fn slides_of(count: usize, lines: usize, line: &str) -> Vec<Card> {
        (0..count)
            .map(|index| Card {
                heading: format!("Verso {index}"),
                text: vec![line; lines].join("\n"),
                note: false,
                timing: None,
                next: false,
                live: index == 0,
                waiting: false,
            })
            .collect()
    }

    #[test]
    fn cards_are_as_tall_as_the_longest_slide_and_no_line_is_cut() {
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
            let mut before = 0.0;
            for lines in 1..=6 {
                let mut all = slides_of(3, 1, "Canta, canta, toda a terra");
                all[1] = slides_of(1, lines, "Canta, canta, toda a terra").remove(0);
                for lang in ["pt-BR", "en"] {
                    let ctx = egui::Context::default();
                    crate::operator::apply_style(&ctx);
                    let song = song_in(&all, None, false, None, "");
                    let out = paint(&ctx, &song, lang, w, h, Vec::new(), true);
                    let card = out.places.cards[0];
                    assert!(out.places.cards.iter().all(|c| c.size() == card.size()));
                    let text = metrics.px(HEADING_H)
                        + metrics.space(space::XS)
                        + metrics.px(LINE_H) * lines as f32;
                    assert!(card.height() >= text, "{w}x{h} {lines}: {card:?}");
                    if lang == "en" {
                        assert!(card.height() > before, "{lines} lines are taller");
                        before = card.height();
                    }
                }
            }
        }
    }

    #[test]
    fn a_song_of_twelve_slides_is_seen_whole_on_a_small_laptop() {
        let all = slides_of(12, 2, "Quando a estrada foi cinzenta");
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            for (fundos, least) in [(false, 12), (true, 8)] {
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let song = song_in(&all, None, false, None, "");
                let out = paint_strip(&ctx, &song, "pt-BR", (w, h), Vec::new(), true, fundos);
                let grid = out.places.grid.expect("grid");
                let whole = out.places.cards.iter();
                let whole = whole.filter(|card| card.bottom() <= grid.bottom()).count();
                assert!(whole >= least, "{w}x{h} fundos={fundos}: {whole}");
            }
        }
    }

    #[test]
    fn a_long_line_makes_the_cards_wider_not_shorter_text() {
        let short = slides_of(4, 2, "Canta");
        let long = slides_of(4, 2, "Quando a estrada foi tão cinzenta, tua luz");
        let width = |all: &[Card]| {
            let song = song_in(all, None, false, None, "");
            run(&song, "pt-BR", vec![Vec::new()])[0].places.cards[0].width()
        };
        assert!(width(&long) > width(&short));
        assert!(width(&long) >= SLIDE_LONG_W);
    }

    #[test]
    fn the_edit_box_has_room_and_covers_the_cards_under_it_without_moving_them() {
        let all = slides_of(12, 2, "Canta, canta, toda a terra");
        let still = run(
            &song_in(&all, None, false, None, ""),
            "pt-BR",
            vec![Vec::new()],
        );
        let still = &still[0].places.cards;
        for row in [0, 4, 11] {
            let edit = EditIn {
                row,
                text: "Canta",
                focus: false,
            };
            let edit = EditIn {
                focus: true,
                ..edit
            };
            let song = song_in(&all, Some(row), false, Some(edit), "");
            // Time for the grid to scroll to the box.
            let outs = run(&song, "pt-BR", vec![Vec::new(); 60]);
            let places = &outs[59].places;
            assert_eq!(places.cards.len(), 11);
            let moved = places.cards[0].top() - still[usize::from(row == 0)].top();
            assert!(places.cards.iter().all(|card| {
                let back = card.translate(Vec2::new(0.0, -moved));
                still.iter().any(|at| at.distance_sq_to_pos(back.min) < 0.1)
            }));
            let text = places.edit_text.expect("the box");
            assert!(text.height() + 0.5 >= one_text_row(1280.0, 680.0));
            let grid = places.grid.expect("grid");
            assert!(places.update.expect("Atualizar").bottom() <= grid.bottom());
        }
    }

    fn section_keys(count: usize, current: usize) -> Vec<SectionKey> {
        (0..count)
            .map(|section| SectionKey {
                section,
                name: format!("Verso {}", section + 1),
                current: section == current,
            })
            .collect()
    }

    #[test]
    fn a_section_button_asks_for_its_section_and_one_section_keeps_the_empty_row() {
        let all = cards();
        let keys = section_keys(5, 1);
        let with = SongIn {
            sections: &keys,
            ..song_in(&all, None, false, None, "")
        };
        for (at, section) in [(0, 0), (3, 3)] {
            let got = click(&with, |places| places.sections[at].center());
            assert_eq!(got, vec![Intent::Section(section)]);
        }
        let one = section_keys(1, 0);
        let alone = SongIn {
            sections: &one,
            ..song_in(&all, None, false, None, "")
        };
        let many = run(&with, "pt-BR", vec![Vec::new()]);
        let few = run(&alone, "pt-BR", vec![Vec::new()]);
        assert!(few[0].places.sections.is_empty());
        assert_eq!(few[0].places.cards, many[0].places.cards, "nothing moves");
    }

    #[test]
    fn long_section_names_are_cut_and_stay_in_the_row() {
        let all = cards();
        for (count, w, h) in [(9, 1280.0, 680.0), (9, 960.0, 510.0), (30, 1280.0, 680.0)] {
            let mut keys = section_keys(count, 0);
            for key in &mut keys {
                key.name = "Uma seção de nome bem comprido".to_owned();
            }
            let song = SongIn {
                sections: &keys,
                ..song_in(&all, None, false, None, "")
            };
            for lang in ["pt-BR", "en"] {
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let out = paint(&ctx, &song, lang, w, h, Vec::new(), true);
                let grid = out.places.grid.expect("grid");
                let row = &out.places.sections;
                assert!(row.len() >= count.min(9), "{count} {w}: {}", row.len());
                assert!(row.windows(2).all(|pair| pair[0].right() < pair[1].left()));
                let last = row.last().expect("buttons");
                assert!(last.right() <= grid.right() + 0.5, "{w}x{h} {last:?}");
                assert!(last.bottom() <= grid.top());
            }
        }
    }

    #[test]
    fn a_busy_centre_acts_on_nothing_but_still_draws() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let metrics = window_metrics(window.size(), SizeChoice::Auto);
        let laid = regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
                fundos_expanded: false,
            },
        );
        let pos = Pos2::new(laid.slides.left() + 30.0, laid.slides.top() + 30.0);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut all_intents = Vec::new();
        let mut drawn = 0;
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            let out = paint(&ctx, &song, "pt-BR", 1280.0, 680.0, events, false);
            drawn = out.places.cards.len();
            all_intents.extend(out.intents);
        }
        assert_eq!(drawn, 3);
        assert!(all_intents.is_empty());
    }

    #[test]
    fn the_grid_fits_the_centre_in_both_languages() {
        let all = cards();
        let song = song_in(&all, Some(1), false, None, "");
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            let mut rects = Vec::new();
            for lang in ["pt-BR", "en"] {
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let out = paint(&ctx, &song, lang, w, h, Vec::new(), true);
                let grid = out.places.grid.expect("grid");
                assert!(!out.places.cards.is_empty(), "{w}x{h} {lang}");
                let height = out.places.cards[0].height();
                assert!(
                    out.places
                        .cards
                        .iter()
                        .all(|card| (card.height() - height).abs() < 0.5),
                    "{w}x{h} {lang}"
                );
                for (i, a) in out.places.cards.iter().enumerate() {
                    for b in out.places.cards.iter().skip(i + 1) {
                        assert!(!a.intersects(*b), "{a:?} overlaps {b:?}");
                    }
                }
                assert!(out.places.cards[0].top() >= grid.top() - 0.5);
                assert!(out.places.cards[0].left() >= grid.left() - 0.5);
                assert!(out.places.cards[0].right() <= grid.right() + 0.5);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let cols = columns(
                    grid.width(),
                    metrics.px(SLIDE_MIN_W),
                    metrics.space(space::MD),
                );
                assert!(cols >= 1, "{w}x{h}");
                let top = out.places.cards[0].top();
                let first_row = out
                    .places
                    .cards
                    .iter()
                    .filter(|card| (card.top() - top).abs() < 0.5)
                    .count();
                assert_eq!(first_row, cols.min(out.places.cards.len()), "{w}x{h}");
                rects.push(out.places.cards);
            }
            assert_eq!(rects[0], rects[1], "{w}x{h} pt and en");
        }
    }

    fn painted_texts(song: &SongIn<'_>) -> (Vec<Rect>, Vec<String>, Vec<egui::Color32>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let laid = regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
                fundos_expanded: false,
            },
        );
        let mut out = None;
        let mut full = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(window),
                ..Default::default()
            },
            |ui| {
                out = Some(show_split(
                    ui,
                    Split {
                        hint: laid.hint,
                        slides: laid.slides,
                        graph: laid.graph,
                    },
                    metrics,
                    true,
                    &tr,
                    Some(song),
                ));
            },
        );
        full.textures_delta.clear();
        let mut texts = Vec::new();
        let mut fills = Vec::new();
        fn walk(shape: &egui::Shape, texts: &mut Vec<String>, fills: &mut Vec<egui::Color32>) {
            match shape {
                egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
                egui::Shape::Rect(rect) if rect.fill != egui::Color32::TRANSPARENT => {
                    fills.push(rect.fill);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, texts, fills);
                    }
                }
                _ => {}
            }
        }
        for clipped in &full.shapes {
            walk(&clipped.shape, &mut texts, &mut fills);
        }
        (out.expect("song").places.cards, texts, fills)
    }

    #[test]
    fn a_live_card_keeps_its_outline_and_drops_the_amber_badge_when_the_church_cannot_see() {
        let all = cards();
        let mut shown = song_in(&all, Some(1), true, None, "");
        shown.projection = true;
        let mut hidden = song_in(&all, Some(1), true, None, "");
        hidden.projection = false;
        let (shown_cards, shown_texts, shown_fills) = painted_texts(&shown);
        let (hidden_cards, hidden_texts, hidden_fills) = painted_texts(&hidden);
        assert_eq!(shown_cards, hidden_cards, "the cards moved");
        let tag = Tr::new("pt-BR").t("song-live-tag");
        assert!(
            shown_texts.iter().any(|text| text == &tag),
            "{shown_texts:?}"
        );
        assert!(
            !hidden_texts.iter().any(|text| text == &tag),
            "hidden still says live: {hidden_texts:?}"
        );
        let amber = patmos_kit::Theme::patmos().emphasis;
        assert!(shown_fills.contains(&amber));
        assert!(
            !hidden_fills.contains(&amber),
            "hidden still paints amber: {hidden_fills:?}"
        );
    }
}
