//! A song open in the centre: the slide cards with a search field, the preview with its mode grid
//! and thumbnails, and the graph with the title area.
//!
//! The view takes plain data ([`SongIn`]) and returns [`Intent`]s. It never names the application
//! type. The rules (which slides a search finds, where the next hit is, where the preview parts
//! sit) are pure functions, tested without a window. The pictures of the preview are painted by
//! the caller in the rectangles returned in [`Pictures`], because only the caller owns the
//! textures and the template.

use super::super::purpose::{Purpose, PurposeExt};
use eframe::egui::{
    self, Align, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, text::LayoutJob,
};
use patmos_core::{Song, Step, plain, spans};
use patmos_kit::{ThemeExt, TooltipExt};
use patmos_library::normalise;

use super::super::super::format_bar;
use crate::i18n::Tr;
use patmos_kit::{self, Metrics};

use super::super::{
    CHIP_H, FONT_SLIDE, MODE_GRID_W, SLIDE_HEAD_H, SLIDE_MINI_MIN_H, SLIDE_STROKE, THUMB_CAPTION_H,
};

const ICON_STROKE: f32 = 1.5;
const DOT_RADIUS: f32 = 3.0;

const SEARCH_COUNT_W: f32 = 56.0;
const SLIDE_TAG_W: f32 = 66.0;
const SLIDE_TAG_H: f32 = 16.0;
const SLIDE_PENCIL: f32 = 16.0;
/// Line height of a lyric card, as a multiple of the slide font. Operator list only.
const LYRIC_LINE: f32 = 1.2;
const GO_LIVE_W: f32 = 96.0;
const THUMB_W: f32 = 132.0;
const NOTE_H: f32 = 22.0;
const SONG_BUTTON_W: f32 = 144.0;
const MODEL_PICKER_W: f32 = 168.0;

/// One slide of the song, in arrangement order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Card {
    /// The section name, or "Instrumental".
    pub heading: String,
    /// The slide text with its markup. For a note, the text of the note.
    pub text: String,
    /// A note is read by the operator and never projected.
    pub note: bool,
    /// The slide's recorded time, already worded, or none (K11).
    pub timing: Option<String>,
    /// This slide is on the output.
    pub live: bool,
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
    pub song: &'a Song,
    pub arrangement: &'a [Step],
    /// The section on air (a detour's too).
    pub current: Option<usize>,
    /// The arrangement step on air, none on a detour or when the song is not live.
    pub current_step: Option<usize>,
    pub detour: bool,
    pub chips: &'a [ChipIn],
}

/// A text model the song can use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelChoice {
    pub id: i64,
    pub name: String,
}

pub(crate) struct SongIn<'a> {
    pub title: &'a str,
    pub cards: &'a [Card],
    /// The slide shown in the preview: the previewed one in Normal, the one on air in Rápido.
    pub chosen: Option<usize>,
    pub edit: Option<EditIn<'a>>,
    pub search: &'a str,
    /// Rápido: a click sends the slide live at once.
    pub quick: bool,
    /// Gravar tempos can be pressed. The recording view turns it on.
    pub record_wired: bool,
    /// Gravar tempos has something to record (the song has slides).
    pub can_record: bool,
    /// The saved text models, for the picker above the preview.
    pub models: &'a [ModelChoice],
    /// The song's own model. `None` follows the run order's.
    pub model: Option<i64>,
    pub graph: Option<GraphIn<'a>>,
    /// Output width divided by output height. 16:9 when the output size is missing.
    pub output_aspect: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A click on a card or a thumbnail, or the second click of a double click.
    Slide {
        index: usize,
        double: bool,
    },
    /// The pencil of a card.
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
    /// `true` is Rápido.
    Quick(bool),
    /// The green "Ao vivo" of Normal mode, for the chosen slide.
    GoLive(usize),
    Node {
        section: usize,
        double: bool,
    },
    Chip {
        step: usize,
        double: bool,
    },
    Record,
    EditArrangement,
    /// The picker of the song's text model. `None` follows the run order's.
    Model(Option<i64>),
    /// A double click on the title in the graph.
    Rename,
}

/// Where the caller paints a slide picture.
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
    pub pencil: Option<Rect>,
    pub update: Option<Rect>,
    pub cancel: Option<Rect>,
    pub search_prev: Option<Rect>,
    pub search_next: Option<Rect>,
    pub mode: Option<Rect>,
    pub go_live: Option<Rect>,
    pub model: Option<Rect>,
}

impl Out {
    pub(super) fn empty() -> Self {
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
    let query = normalise(query);
    if query.is_empty() {
        return Vec::new();
    }
    cards
        .iter()
        .enumerate()
        .filter(|(_, card)| normalise(&searchable(card)).contains(&query))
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

/// Parts of the preview area, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PreviewPlaces {
    pub bar: Rect,
    pub note: Rect,
    pub stage: Rect,
    pub prev: Rect,
    pub next: Rect,
    pub prev_caption: Rect,
    pub next_caption: Rect,
}

/// The bar on top, the note line when there is one, the 16:9 stage, and the thumbnails in the
/// bottom corners under it (their captions above them).
pub(crate) fn preview_places(
    area: Rect,
    metrics: Metrics,
    with_note: bool,
    output_aspect: f32,
) -> PreviewPlaces {
    let pad = metrics.px(patmos_kit::space::MD);
    let gap = metrics.px(patmos_kit::space::SM);
    let bar_h = metrics.px(patmos_kit::size::CONTROL);
    let note_h = if with_note { metrics.px(NOTE_H) } else { 0.0 };
    let caption_h = metrics.px(THUMB_CAPTION_H);
    let thumb_w = metrics.px(THUMB_W).min(area.width() * 0.3).max(0.0);
    let thumb_h = thumb_w * 9.0 / 16.0;
    let inner = area.shrink(pad);
    let bar = Rect::from_min_size(inner.min, Vec2::new(inner.width(), bar_h));
    let note = Rect::from_min_size(
        Pos2::new(inner.left(), bar.bottom() + gap),
        Vec2::new(inner.width(), note_h),
    );
    let thumbs_top = (inner.bottom() - thumb_h).max(note.bottom());
    let caption_top = (thumbs_top - caption_h).max(note.bottom());
    let prev = Rect::from_min_size(
        Pos2::new(inner.left(), thumbs_top),
        Vec2::new(thumb_w, (inner.bottom() - thumbs_top).max(0.0)),
    );
    let next = Rect::from_min_size(
        Pos2::new(inner.right() - thumb_w, thumbs_top),
        Vec2::new(thumb_w, prev.height()),
    );
    let caption = |thumb: Rect| {
        Rect::from_min_max(
            Pos2::new(thumb.left(), caption_top),
            Pos2::new(thumb.right(), thumbs_top.max(caption_top)),
        )
    };
    let stage_area = Rect::from_min_max(
        Pos2::new(inner.left(), note.bottom() + gap),
        Pos2::new(inner.right(), (caption_top - gap).max(note.bottom() + gap)),
    );
    PreviewPlaces {
        bar,
        note,
        stage: super::super::viewer::fit_aspect(stage_area, output_aspect),
        prev,
        next,
        prev_caption: caption(prev),
        next_caption: caption(next),
    }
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
    let pad = metrics.px(patmos_kit::space::MD);
    let search_h = metrics.px(patmos_kit::size::CONTROL) + pad * 2.0;
    let search = Rect::from_min_max(
        Pos2::new(rect.left(), (rect.bottom() - search_h).max(rect.top())),
        rect.right_bottom(),
    );
    let list = Rect::from_min_max(rect.min, Pos2::new(rect.right(), search.top()));
    show_list(ui, list, metrics, tr, song, out);
    show_search(ui, search, metrics, tr, song, out);
}

fn show_list(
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
    let pad = metrics.px(patmos_kit::space::MD);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top() + pad),
        Pos2::new(rect.right() - pad, rect.bottom()),
    );
    let mut child = at(
        ui,
        inner,
        "song-slide-list",
        egui::Layout::top_down(Align::Min),
    );
    if song.cards.is_empty() {
        let text = tr.t("song-slides-empty");
        child.label(
            egui::RichText::new(text)
                .font(patmos_kit::regular(
                    metrics.px(patmos_kit::TextRole::Body.size()),
                ))
                .color(ui.theme().text.muted),
        );
        return;
    }
    let found = hits(song.cards, song.search);
    let memory_id = egui::Id::NULL.with("song-slides-last-chosen");
    let last: Option<Option<usize>> = child.data(|data| data.get_temp(memory_id));
    let reveal = last != Some(song.chosen);
    child.data_mut(|data| data.insert_temp(memory_id, song.chosen));
    egui::ScrollArea::vertical()
        .id_salt("song-slides-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = metrics.px(patmos_kit::space::XXS);
            ui.set_width(inner.width() - metrics.px(patmos_kit::space::SM));
            for (index, card) in song.cards.iter().enumerate() {
                if let Some(edit) = song.edit.filter(|edit| edit.row == index) {
                    edit_form(ui, metrics, tr, index, card, edit, out);
                    continue;
                }
                let chosen = song.chosen == Some(index);
                let shown = slide_card(
                    ui,
                    metrics,
                    tr,
                    index,
                    card,
                    chosen,
                    found.contains(&index),
                    out,
                );
                if chosen && reveal {
                    ui.scroll_to_rect(shown, None);
                }
            }
        });
}

/// One mini card. Returns its rectangle.
#[allow(clippy::too_many_arguments)]
fn slide_card(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    card: &Card,
    chosen: bool,
    hit: bool,
    out: &mut Out,
) -> Rect {
    let pad = metrics.px(patmos_kit::space::XS);
    let gap = metrics.px(patmos_kit::space::XXS);
    let width = ui.available_width();
    let text_color = if chosen {
        ui.theme().tones.accent.text
    } else {
        ui.theme().text.primary
    };
    let galley = ui.painter().layout_job(lyric_job(
        card,
        text_color,
        ui.theme().emphasis,
        (width - pad * 2.0).max(1.0),
        metrics,
    ));
    let head_h = metrics.px(SLIDE_HEAD_H);
    let height = (pad + head_h + gap + galley.size().y + pad).max(metrics.px(SLIDE_MINI_MIN_H));
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    out.places.cards.push(rect);
    if !ui.is_rect_visible(rect) {
        return rect;
    }
    let (fill, border) = if chosen {
        (
            ui.theme().tones.accent.fill,
            ui.theme().tones.accent.border(),
        )
    } else {
        (ui.theme().surface.card, ui.theme().border.subtle)
    };
    let fill = if response.hovered() {
        patmos_kit::lighten(fill)
    } else {
        fill
    };
    let (border, stroke) = if hit {
        (ui.theme().emphasis, metrics.px(SLIDE_STROKE))
    } else {
        (border, metrics.px(SLIDE_STROKE) * 0.5)
    };
    let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(stroke, border),
        StrokeKind::Inside,
    );
    // Head: the number and the section name, then the tag and the time at the right.
    let head = Rect::from_min_size(
        Pos2::new(rect.left() + pad, rect.top() + pad),
        Vec2::new(rect.width() - pad * 2.0, head_h),
    );
    let mut right = head.right();
    if card.live {
        let tag_w = metrics.px(SLIDE_TAG_W);
        let tag = Rect::from_min_size(
            Pos2::new(
                right - tag_w,
                head.center().y - metrics.px(SLIDE_TAG_H) * 0.5,
            ),
            Vec2::new(tag_w, metrics.px(SLIDE_TAG_H)),
        );
        ui.painter().rect_filled(
            tag,
            CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
            ui.theme().tones.positive.fill,
        );
        patmos_kit::paint_text(
            ui,
            tag,
            &tr.t("song-live-tag"),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Key.size())),
            ui.theme().tones.positive.text,
            Align2::CENTER_CENTER,
        );
        right = tag.left() - metrics.px(patmos_kit::space::SM);
    }
    let time_color = if chosen {
        ui.theme().tones.accent.text
    } else {
        ui.theme().text.soft
    };
    right = paint_timing(ui, metrics, head, right, card.timing.as_deref(), time_color)
        - metrics.px(patmos_kit::space::SM);
    let name = Rect::from_min_max(head.min, Pos2::new(right.max(head.left()), head.bottom()));
    patmos_kit::paint_text(
        ui,
        name,
        &format!("{}. {}", index + 1, card.heading),
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
        if chosen {
            ui.theme().tones.accent.text
        } else {
            ui.theme().text.step
        },
        Align2::LEFT_CENTER,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + pad, head.bottom() + gap),
        galley,
        text_color,
    );
    // The pencil shows on hover and takes the click that lands on it.
    let mut on_pencil = false;
    if ui.rect_contains_pointer(rect) {
        let side = metrics.px(SLIDE_PENCIL);
        let pencil = Rect::from_min_size(
            Pos2::new(rect.right() - pad - side, head.center().y - side * 0.5),
            Vec2::splat(side),
        );
        out.places.pencil = Some(pencil);
        let hit = ui.interact(
            pencil,
            ui.scope_id().with(("song-slide-pencil", index)),
            Sense::click(),
        );
        let face = if hit.hovered() {
            ui.theme().surface.hover
        } else {
            ui.theme().surface.control
        };
        ui.painter().rect(
            pencil,
            CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
            face,
            Stroke::new(1.0, ui.theme().border.control),
            StrokeKind::Inside,
        );
        paint_pencil(ui, pencil, metrics);
        let _ = hit.clone().tooltip(tr.t("song-slide-edit-tip"));
        if hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        on_pencil = response
            .interact_pointer_pos()
            .is_some_and(|pos| pencil.contains(pos));
        if hit.clicked() || (response.clicked() && on_pencil) {
            out.intents.push(Intent::BeginEdit(index));
            return rect;
        }
    }
    if !on_pencil {
        if response.double_clicked() {
            out.intents.push(Intent::Slide {
                index,
                double: true,
            });
        } else if response.clicked() {
            out.intents.push(Intent::Slide {
                index,
                double: false,
            });
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
    rect
}

/// A small pencil drawn with lines, so no font has to hold the glyph.
fn paint_pencil(ui: &egui::Ui, rect: Rect, metrics: Metrics) {
    let stroke = Stroke::new(metrics.px(ICON_STROKE), ui.theme().text.primary);
    let unit = rect.width() * 0.5;
    let tip = rect.center() + Vec2::new(-0.30, 0.34) * unit;
    let top = rect.center() + Vec2::new(0.34, -0.30) * unit;
    let side = Vec2::new(0.12, 0.12) * unit;
    ui.painter().line_segment([tip + side, top + side], stroke);
    ui.painter().line_segment([tip - side, top - side], stroke);
    ui.painter().line_segment([tip, tip + side], stroke);
    ui.painter().line_segment([tip, tip - side], stroke);
    ui.painter().line_segment([top + side, top - side], stroke);
}

/// The slide text with bold, italic and the emphasis colour. A note is all italic.
pub(crate) fn lyric_job(
    card: &Card,
    color: egui::Color32,
    emphasis: egui::Color32,
    width: f32,
    metrics: Metrics,
) -> LayoutJob {
    let size = metrics.px(FONT_SLIDE);
    let line_height = Some(size * LYRIC_LINE);
    let mut job = LayoutJob::default();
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

/// A small clock and the time, or a dot when the slide has no timing. Drawn ending at `right`;
/// returns where it begins.
fn paint_timing(
    ui: &egui::Ui,
    metrics: Metrics,
    head: Rect,
    right: f32,
    timing: Option<&str>,
    color: egui::Color32,
) -> f32 {
    let painter = ui.painter();
    let Some(text) = timing else {
        let radius = metrics.px(DOT_RADIUS);
        painter.circle_filled(
            Pos2::new(right - radius, head.center().y),
            radius,
            ui.theme().text.muted,
        );
        return right - radius * 2.0;
    };
    let galley = painter.layout_no_wrap(
        text.to_owned(),
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
        color,
    );
    let clock = metrics.px(patmos_kit::space::LG);
    let gap = metrics.px(patmos_kit::space::XS);
    let left = right - galley.size().x - gap - clock;
    let centre = Pos2::new(left + clock * 0.5, head.center().y);
    let stroke = Stroke::new(1.0, color);
    painter.circle_stroke(centre, clock * 0.5 - 0.5, stroke);
    painter.line_segment([centre, centre + Vec2::new(0.0, -clock * 0.28)], stroke);
    painter.line_segment([centre, centre + Vec2::new(clock * 0.22, 0.0)], stroke);
    painter.galley(
        Pos2::new(left + clock + gap, centre.y - galley.size().y * 0.5),
        galley,
        color,
    );
    left
}

/// The card turned into a text box with the format bar, a green "Atualizar" and a red "Cancelar".
fn edit_form(
    ui: &mut egui::Ui,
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
    let pad = metrics.px(patmos_kit::space::MD);
    let mut text = edit.text.to_owned();
    let mut changed = false;
    let mut pressed = None;
    egui::Frame::new()
        .fill(ui.theme().surface.card)
        .stroke(Stroke::new(
            metrics.px(SLIDE_STROKE),
            ui.theme().tones.accent.border(),
        ))
        .corner_radius(CornerRadius::same(metrics.radius(patmos_kit::radius::LG)))
        .inner_margin(egui::Margin::same(pad as i8))
        .show(ui, |ui| {
            let inner = ui.available_width();
            ui.set_width(inner);
            ui.label(
                egui::RichText::new(format!("{}. {}", index + 1, card.heading))
                    .font(patmos_kit::semibold(
                        metrics.px(patmos_kit::TextRole::Small.size()),
                    ))
                    .color(ui.theme().text.step),
            );
            if !card.note
                && let Some(kind) = format_bar::requested(ui, metrics, tr, id)
            {
                format_bar::apply(ui, &mut text, id, kind);
                changed = true;
            }
            let rows = text.lines().count().clamp(2, 8);
            let (area, _) = ui.allocate_exact_size(
                Vec2::new(inner, patmos_kit::area_height(ui, metrics, rows)),
                Sense::hover(),
            );
            let response = patmos_kit::area_with_id(
                ui,
                metrics,
                area,
                Some(id),
                patmos_kit::TextArea {
                    text: &mut text,
                    hint: "",
                    enabled: true,
                    min_rows: rows,
                    focus: edit.focus || changed,
                    invalid: false,
                },
            );
            changed |= response.intent == Some(patmos_kit::TextIntent::Changed);
            if edit.focus {
                out.intents.push(Intent::EditFocused);
            }
            ui.add_space(metrics.px(patmos_kit::space::SM));
            ui.horizontal(|ui| {
                // Two equal buttons that share the width of the box.
                let each = ((inner - ui.spacing().item_spacing.x) / 2.0 / metrics.scale)
                    .clamp(0.0, patmos_kit::BUTTON_W);
                let save = patmos_kit::Button::new(&tr.t("song-slide-update"))
                    .purpose(Purpose::Save)
                    .width(patmos_kit::Width::Fixed(each))
                    .show(ui, metrics, "song-slide-update");
                let cancel = patmos_kit::Button::new(&tr.t("song-slide-cancel"))
                    .purpose(Purpose::Plain)
                    .width(patmos_kit::Width::Fixed(each))
                    .show(ui, metrics, "song-slide-cancel");
                out.places.update = Some(save.rect);
                out.places.cancel = Some(cancel.rect);
                if save.intent.is_some() {
                    pressed = Some(Intent::Save);
                } else if cancel.intent.is_some() {
                    pressed = Some(Intent::Cancel);
                }
            });
        });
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

fn show_search(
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
    let pad = metrics.px(patmos_kit::space::MD);
    let gap = metrics.px(patmos_kit::space::SM);
    let inner = rect.shrink2(Vec2::new(pad, pad));
    let button_w = metrics.px(patmos_kit::size::CONTROL);
    let count_w = metrics.px(SEARCH_COUNT_W);
    let field_w = (inner.width() - button_w * 2.0 - gap * 2.0).max(0.0);
    let field = Rect::from_min_size(inner.min, Vec2::new(field_w, inner.height()));
    let found = hits(song.cards, song.search);
    let mut query = song.search.to_owned();
    // The kit box fills the field; the count sits over its right end.
    let hint = tr.t("song-search-slides");
    let (_, response) = patmos_kit::edit_raw(
        ui,
        metrics,
        field,
        patmos_kit::TextInput {
            text: &mut query,
            hint: &hint,
            enabled: true,
            on: false,
            width: field.width() / metrics.scale,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    let enter = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if response.changed() {
        out.intents.push(Intent::Search(query.clone()));
    }
    let from = song.chosen;
    if enter {
        response.request_focus();
        if let Some(to) = step_hit(&found, from, true) {
            out.intents.push(Intent::Slide {
                index: to,
                double: false,
            });
        }
    }
    // The count.
    let count = Rect::from_min_max(
        Pos2::new((field.right() - count_w).max(field.left()), field.top()),
        Pos2::new(field.right() - pad * 0.5, field.bottom()),
    );
    let count_text = if song.search.trim().is_empty() {
        String::new()
    } else if found.is_empty() {
        tr.t("song-search-none")
    } else {
        found.len().to_string()
    };
    patmos_kit::paint_text(
        ui,
        count,
        &count_text,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
        ui.theme().text.muted,
        Align2::RIGHT_CENTER,
    );
    // The arrows.
    let arrows = Rect::from_min_max(
        Pos2::new(field.right() + gap, inner.top()),
        inner.right_bottom(),
    );
    let mut arrow_ui = at(
        ui,
        arrows,
        "song-search-arrows",
        egui::Layout::left_to_right(Align::Center),
    );
    arrow_ui.spacing_mut().item_spacing.x = gap;
    for (label, forward, key) in [
        ("▲", false, "song-search-prev"),
        ("▼", true, "song-search-next"),
    ] {
        let pressed = patmos_kit::Button::new(label)
            .width(patmos_kit::Width::Fixed(patmos_kit::size::CONTROL))
            .enabled(!found.is_empty())
            .show(&mut arrow_ui, metrics, key);
        *if forward {
            &mut out.places.search_next
        } else {
            &mut out.places.search_prev
        } = Some(pressed.rect);
        if pressed.intent.is_some()
            && let Some(to) = step_hit(&found, from, forward)
        {
            out.intents.push(Intent::Slide {
                index: to,
                double: false,
            });
        }
    }
}

/// The drop-down of the song's text model. Returns the choice made: `Some(None)` follows the run
/// order's.
fn model_picker(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    song: &SongIn<'_>,
) -> Option<Option<i64>> {
    let inherit = tr.t("song-model-inherit");
    let shown = song
        .model
        .and_then(|id| song.models.iter().find(|model| model.id == id))
        .map_or_else(|| inherit.clone(), |model| model.name.clone());
    let mut child = at(
        ui,
        rect,
        "song-model-picker",
        egui::Layout::left_to_right(Align::Center),
    );
    let options: Vec<String> = std::iter::once(inherit.clone())
        .chain(song.models.iter().map(|model| model.name.clone()))
        .collect();
    let selected = match song.model {
        None => Some(0),
        Some(id) => song
            .models
            .iter()
            .position(|model| model.id == id)
            .map(|index| index + 1),
    };
    let response = patmos_kit::select(
        &mut child,
        metrics,
        "song-model",
        patmos_kit::Select::new(&shown, &options).selected(selected),
    );
    child
        .interact(
            response.rect,
            child.scope_id().with("song-model-tip"),
            egui::Sense::hover(),
        )
        .tooltip(tr.t("song-model-tip"));
    let choice = response
        .intent
        .map(|patmos_kit::SelectIntent::Pick(index)| {
            index
                .checked_sub(1)
                .and_then(|at| song.models.get(at))
                .map(|model| model.id)
        });
    choice.filter(|picked| *picked != song.model)
}

pub(super) fn show_preview(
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
    ui.painter().rect_filled(rect, 0, ui.theme().surface.card);
    let chosen = song.chosen.filter(|index| *index < song.cards.len());
    let note = chosen
        .and_then(|index| song.cards.get(index))
        .filter(|card| card.note);
    let places = preview_places(rect, metrics, note.is_some(), song.output_aspect);
    // The bar: Normal / Rápido, and "Ao vivo" in Normal.
    let mut bar = at(
        ui,
        places.bar,
        "song-preview-bar",
        egui::Layout::left_to_right(Align::Center),
    );
    bar.spacing_mut().item_spacing.x = metrics.px(patmos_kit::space::SM);
    let labels = [tr.t("song-mode-normal"), tr.t("song-mode-quick")];
    let label_refs = [labels[0].as_str(), labels[1].as_str()];
    let grid = patmos_kit::choice_grid(
        &mut bar,
        metrics,
        "song-mode",
        patmos_kit::ChoiceGrid {
            labels: &label_refs,
            selected: Some(usize::from(song.quick)),
            columns: 2,
            enabled: true,
            width: MODE_GRID_W,
        },
    );
    if let Some(patmos_kit::ChoiceIntent::Choose(index)) = grid.intent {
        out.intents.push(Intent::Quick(index == 1));
    }
    out.places.mode = Some(grid.rect);
    let _ = bar
        .interact(
            grid.rect,
            bar.scope_id().with("song-mode-tip"),
            Sense::hover(),
        )
        .tooltip(tr.t("song-mode-tip"));
    // The song's text model sits between the mode grid and "Ao vivo". It takes what is left of
    // the bar, up to its own width.
    let go_w = if song.quick {
        0.0
    } else {
        metrics.px(GO_LIVE_W) + metrics.px(patmos_kit::space::SM)
    };
    let picker = Rect::from_min_max(
        Pos2::new(
            grid.rect.right() + metrics.px(patmos_kit::space::SM),
            places.bar.top(),
        ),
        Pos2::new(
            (places.bar.right() - go_w).max(grid.rect.right() + metrics.px(patmos_kit::space::SM)),
            places.bar.bottom(),
        ),
    );
    if picker.width() >= metrics.px(MODEL_PICKER_W * 0.5) {
        let rect = Rect::from_min_size(
            picker.min,
            Vec2::new(
                picker.width().min(metrics.px(MODEL_PICKER_W)),
                picker.height(),
            ),
        );
        out.places.model = Some(rect);
        if let Some(choice) = model_picker(ui, rect, metrics, tr, song) {
            out.intents.push(Intent::Model(choice));
        }
    }
    if !song.quick {
        let on_air = chosen
            .and_then(|index| song.cards.get(index))
            .is_some_and(|card| card.live);
        let label = tr.t(if on_air {
            "song-on-air"
        } else {
            "song-go-live"
        });
        let rest = Rect::from_min_max(
            Pos2::new(grid.rect.right(), places.bar.top()),
            places.bar.right_bottom(),
        );
        let mut right = at(
            ui,
            rest,
            "song-preview-golive",
            egui::Layout::right_to_left(Align::Center),
        );
        let go = patmos_kit::Button::new(&label)
            .purpose(Purpose::Save)
            .width(patmos_kit::Width::Fixed(GO_LIVE_W))
            .enabled(chosen.is_some() && !on_air)
            .show(&mut right, metrics, "song-go-live");
        out.places.go_live = Some(go.rect);
        if go.intent.is_some()
            && let Some(index) = chosen
        {
            out.intents.push(Intent::GoLive(index));
        }
    }
    if let Some(card) = note {
        patmos_kit::paint_text(
            ui,
            places.note,
            &tr.t_args(
                "song-note-label",
                &[("text", card.text.replace('\n', " · "))],
            ),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size())),
            ui.theme().emphasis,
            Align2::LEFT_CENTER,
        );
    }
    if places.stage.width() > 0.0 {
        out.pictures.main = Some(places.stage);
    }
    // The thumbnails: the previous slide at the left, the next at the right, dimmed at the ends.
    let neighbour = |step: isize| {
        chosen
            .and_then(|index| index.checked_add_signed(step))
            .filter(|index| *index < song.cards.len())
    };
    for (thumb, caption, key, label, target, is_prev) in [
        (
            places.prev,
            places.prev_caption,
            "song-thumb-prev",
            "song-thumb-prev",
            neighbour(-1),
            true,
        ),
        (
            places.next,
            places.next_caption,
            "song-thumb-next",
            "song-thumb-next",
            neighbour(1),
            false,
        ),
    ] {
        if thumb.width() <= 0.0 || thumb.height() <= 0.0 {
            continue;
        }
        patmos_kit::paint_text(
            ui,
            caption,
            &tr.t(label),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            if target.is_some() {
                ui.theme().text.muted
            } else {
                ui.theme().text.disabled
            },
            if is_prev {
                Align2::LEFT_BOTTOM
            } else {
                Align2::RIGHT_BOTTOM
            },
        );
        let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
        let response = ui.interact(
            thumb,
            ui.scope_id().with(key),
            if target.is_some() {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        match target {
            Some(index) => {
                if is_prev {
                    out.pictures.prev = Some((thumb, index));
                } else {
                    out.pictures.next = Some((thumb, index));
                }
                let border = if response.hovered() {
                    ui.theme().accent.base
                } else {
                    ui.theme().border.control
                };
                ui.painter().rect_stroke(
                    thumb,
                    radius,
                    Stroke::new(1.0, border),
                    StrokeKind::Outside,
                );
                if response.clicked() {
                    out.intents.push(Intent::Slide {
                        index,
                        double: false,
                    });
                }
                response.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            None => {
                ui.painter().rect(
                    thumb,
                    radius,
                    ui.theme().surface.bg,
                    Stroke::new(1.0, ui.theme().border.subtle),
                    StrokeKind::Inside,
                );
            }
        }
    }
}

pub(super) fn show_graph(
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
    ui.painter().rect_filled(rect, 0, ui.theme().surface.panel);
    let pad = metrics.px(patmos_kit::space::MD);
    let title_h = metrics.px(patmos_kit::TITLE_H);
    let strip = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), title_h.min(rect.height())),
    );
    let button_w = metrics.px(SONG_BUTTON_W);
    let gap = metrics.px(patmos_kit::space::SM);
    let buttons_w = button_w * 2.0 + gap * 2.0 + pad;
    let name = Rect::from_min_max(
        Pos2::new(strip.left() + pad, strip.top()),
        Pos2::new(
            (strip.right() - buttons_w).max(strip.left() + pad),
            strip.bottom(),
        ),
    );
    patmos_kit::paint_text(
        ui,
        name,
        song.title,
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Title.size())),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let hit = ui
        .interact(name, ui.scope_id().with("song-title"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if hit.double_clicked() {
        out.intents.push(Intent::Rename);
    }
    let mut buttons = at(
        ui,
        Rect::from_min_max(strip.min, Pos2::new(strip.right() - pad, strip.bottom())),
        "song-title-buttons",
        egui::Layout::right_to_left(Align::Center),
    );
    buttons.spacing_mut().item_spacing.x = gap;
    let edit = patmos_kit::Button::new(&tr.t("edit-arrangement"))
        .width(patmos_kit::Width::Fixed(SONG_BUTTON_W))
        .enabled(song.graph.is_some())
        .show(&mut buttons, metrics, "song-edit-arrangement");
    if edit.intent.is_some() {
        out.intents.push(Intent::EditArrangement);
    }
    let record = patmos_kit::Button::new(&tr.t("record-timings"))
        .width(patmos_kit::Width::Fixed(SONG_BUTTON_W))
        .enabled(song.record_wired && song.can_record)
        .show(&mut buttons, metrics, "song-record-timings");
    if !song.record_wired {
        let _ = buttons
            .interact(
                record.rect,
                buttons.scope_id().with("song-record-tip"),
                Sense::hover(),
            )
            .tooltip(tr.t("song-record-soon"));
    }
    if record.intent.is_some() {
        out.intents.push(Intent::Record);
    }
    let body = Rect::from_min_max(
        Pos2::new(rect.left() + pad, strip.bottom()),
        Pos2::new(rect.right() - pad, rect.bottom() - pad * 0.5),
    );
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
            live: false,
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
    fn the_preview_stage_is_16_9_and_the_thumbnails_sit_in_the_bottom_corners() {
        let area = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(520.0, 420.0));
        let metrics = Metrics::new(1.0);
        let places = preview_places(area, metrics, false, 16.0 / 9.0);
        let stage = places.stage;
        assert!(stage.width() > 0.0);
        assert!((stage.width() / stage.height() - 16.0 / 9.0).abs() < 0.02);
        assert!(area.contains_rect(stage));
        assert!(stage.top() >= places.bar.bottom());
        assert!(stage.bottom() <= places.prev_caption.top());
        assert!(places.prev.left() < places.next.left());
        assert!(places.prev.bottom() <= area.bottom());
        assert!((places.next.right() - (area.right() - patmos_kit::space::MD)).abs() < 0.5);
        assert!(!places.prev.intersects(places.next));
        let with_note = preview_places(area, metrics, true, 16.0 / 9.0);
        assert!(with_note.note.height() > 0.0);
        assert!(with_note.stage.top() >= with_note.note.bottom());
        assert!(with_note.stage.height() <= stage.height());
    }

    // Headless drawing ------------------------------------------------------------------

    use super::super::super::shell::{Busy, Centre, OpenItem, Visibility, regions};
    use super::super::{Split, show_split};

    fn cards() -> Vec<Card> {
        vec![
            Card {
                heading: "Verso 1".to_owned(),
                text: "Graça que me alcançou\ne me levantou".to_owned(),
                note: false,
                timing: Some("8 s".to_owned()),
                live: false,
            },
            Card {
                heading: "Refrão".to_owned(),
                text: "Santo é o **Senhor**".to_owned(),
                note: false,
                timing: None,
                live: true,
            },
            Card {
                heading: "Nota".to_owned(),
                text: "todos cantam".to_owned(),
                note: true,
                timing: None,
                live: false,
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
            quick,
            record_wired: false,
            models: &[],
            model: None,
            can_record: true,
            graph: None,
            output_aspect: 16.0 / 9.0,
        }
    }

    /// Frames over a 1280×680 window: each entry of `script` is the events of one frame.
    fn run(song: &SongIn<'_>, lang: &str, script: Vec<Vec<egui::Event>>) -> Vec<Out> {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new(lang);
        let metrics = Metrics::new(1.0);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let laid = regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
            },
        );
        let mut outs = Vec::new();
        for events in script {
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
                            preview: laid.preview,
                        },
                        metrics,
                        true,
                        &tr,
                        "",
                        Some(song),
                    ));
                },
            )
            .drop_without_applying_deltas();
            outs.push(out.expect("the split was drawn"));
        }
        outs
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
    fn every_card_is_drawn_in_order_and_the_pictures_are_left_for_the_caller() {
        let all = cards();
        let song = song_in(&all, Some(1), false, None, "");
        let out = &run(&song, "pt-BR", vec![Vec::new(), Vec::new()])[1];
        assert_eq!(out.places.cards.len(), 3);
        assert!(out.places.cards[0].bottom() < out.places.cards[1].top());
        let main = out.pictures.main.expect("the stage");
        assert!((main.width() / main.height() - 16.0 / 9.0).abs() < 0.02);
        assert_eq!(out.pictures.prev.map(|(_, row)| row), Some(0));
        assert_eq!(out.pictures.next.map(|(_, row)| row), Some(2));
        // At the ends the thumbnail is not a picture.
        let first = song_in(&all, Some(0), false, None, "");
        let out = &run(&first, "pt-BR", vec![Vec::new(), Vec::new()])[1];
        assert!(out.pictures.prev.is_none());
        let last = song_in(&all, Some(2), false, None, "");
        let out = &run(&last, "pt-BR", vec![Vec::new(), Vec::new()])[1];
        assert!(out.pictures.next.is_none());
    }

    #[test]
    fn a_click_on_a_thumbnail_asks_for_the_neighbour() {
        let all = cards();
        let song = song_in(&all, Some(1), false, None, "");
        let first = run(&song, "pt-BR", vec![Vec::new(), Vec::new()]);
        let (next, _) = first[1].pictures.next.expect("next thumbnail");
        let got: Vec<Intent> = run(&song, "pt-BR", click_at(next.center()))
            .into_iter()
            .flat_map(|out| out.intents)
            .collect();
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 2,
                double: false
            }]
        );
        let (prev, _) = first[1].pictures.prev.expect("previous thumbnail");
        let got: Vec<Intent> = run(&song, "pt-BR", click_at(prev.center()))
            .into_iter()
            .flat_map(|out| out.intents)
            .collect();
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 0,
                double: false
            }]
        );
    }

    #[test]
    fn the_mode_grid_switches_between_normal_and_quick() {
        let all = cards();
        let normal = song_in(&all, Some(0), false, None, "");
        let got = click(&normal, |places| {
            let grid = places.mode.expect("mode grid");
            Pos2::new(grid.right() - 10.0, grid.center().y)
        });
        assert_eq!(got, vec![Intent::Quick(true)]);
        let quick = song_in(&all, Some(0), true, None, "");
        let got = click(&quick, |places| {
            let grid = places.mode.expect("mode grid");
            Pos2::new(grid.left() + 10.0, grid.center().y)
        });
        assert_eq!(got, vec![Intent::Quick(false)]);
    }

    #[test]
    fn go_live_exists_only_in_normal_mode_and_sends_the_chosen_slide() {
        let all = cards();
        let normal = song_in(&all, Some(0), false, None, "");
        let got = click(&normal, |places| places.go_live.expect("go live").center());
        assert_eq!(got, vec![Intent::GoLive(0)]);
        let quick = song_in(&all, Some(0), true, None, "");
        let out = &run(&quick, "pt-BR", vec![Vec::new(), Vec::new()])[1];
        assert!(out.places.go_live.is_none(), "Rápido has no Ao vivo button");
        // The slide already on air cannot be sent again; with nothing chosen there is nothing.
        let on_air = song_in(&all, Some(1), false, None, "");
        let got = click(&on_air, |places| places.go_live.expect("go live").center());
        assert!(got.is_empty());
        let none = song_in(&all, None, false, None, "");
        let got = click(&none, |places| places.go_live.expect("go live").center());
        assert!(got.is_empty());
    }

    #[test]
    fn the_model_picker_sits_in_the_bar_between_the_mode_grid_and_ao_vivo() {
        let all = cards();
        let models = vec![
            ModelChoice {
                id: 1,
                name: "Padrão".into(),
            },
            ModelChoice {
                id: 2,
                name: "Rodapé".into(),
            },
        ];
        let mut song = song_in(&all, Some(0), false, None, "");
        song.models = &models;
        let first = run(&song, "pt-BR", vec![Vec::new(), Vec::new()]);
        let places = &first[1].places;
        let picker = places.model.expect("the picker is drawn");
        let mode = places.mode.expect("mode grid");
        let go_live = places.go_live.expect("go live");
        assert!(picker.left() >= mode.right() && picker.right() <= go_live.left());
        // Opening it chooses nothing; the choice maps to the song's model in the app tests.
        let open = Pos2::new(picker.center().x, picker.center().y);
        let script = vec![
            Vec::new(),
            Vec::new(),
            vec![egui::Event::PointerMoved(open)],
            vec![egui::Event::PointerButton {
                pos: open,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos: open,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            Vec::new(),
        ];
        let outs = run(&song, "pt-BR", script);
        assert!(
            outs.iter().all(|out| out.intents.is_empty()),
            "opening chooses nothing"
        );
        // Quick mode has no "Ao vivo": the picker takes the room.
        let quick = song_in(&all, Some(0), true, None, "");
        let out = &run(&quick, "pt-BR", vec![Vec::new(), Vec::new()])[1];
        assert!(out.places.model.is_some());
    }

    #[test]
    fn one_line_lyric_cards_are_short_and_sit_close_together() {
        let all = vec![
            Card {
                heading: "V1".to_owned(),
                text: "Graça".to_owned(),
                note: false,
                timing: None,
                live: false,
            },
            Card {
                heading: "V2".to_owned(),
                text: "Santo".to_owned(),
                note: false,
                timing: None,
                live: false,
            },
        ];
        let song = song_in(&all, None, false, None, "");
        let places = &run(&song, "pt-BR", vec![Vec::new(), Vec::new()])[1].places;
        let height = places.cards[0].height();
        let gap = places.cards[1].top() - places.cards[0].bottom();
        // 4 + 14 + 2 + round(14 * 1.2) + 4. The text row rounds 16.8 up to 17.
        assert!(height <= 41.0, "one-line card height {height}");
        assert!(gap <= 2.5, "gap between cards {gap}");
    }

    #[test]
    fn the_pencil_opens_the_edit_of_its_card_and_a_click_on_it_does_not_open_the_slide() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let first = run(&song, "pt-BR", vec![Vec::new(), Vec::new()]);
        let card = first[1].places.cards[0];
        // Hover the card first so the pencil shows, then read where it is.
        let hover = run(
            &song,
            "pt-BR",
            vec![
                Vec::new(),
                vec![egui::Event::PointerMoved(card.center())],
                Vec::new(),
            ],
        );
        let pencil = hover[2].places.pencil.expect("pencil on hover");
        assert!(card.contains_rect(pencil));
        let got: Vec<Intent> = run(&song, "pt-BR", click_at(pencil.center()))
            .into_iter()
            .flat_map(|out| out.intents)
            .collect();
        assert!(got.contains(&Intent::BeginEdit(0)), "{got:?}");
        assert!(
            !got.iter()
                .any(|intent| matches!(intent, Intent::Slide { .. }))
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
        let settled = song_in(&all, Some(0), false, edit(false), "");
        // The buttons.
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
        // The first frame takes the focus; the keys of the later frames are the box's.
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
        // Without the edit box open, those keys do nothing here.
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

    #[test]
    fn the_search_arrows_go_to_the_next_and_the_previous_hit() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "o");
        let got = click(&song, |places| places.search_next.expect("next").center());
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 1,
                double: false
            }]
        );
        let at_end = song_in(&all, Some(2), false, None, "o");
        let got = click(&at_end, |places| places.search_next.expect("next").center());
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 0,
                double: false
            }],
            "wraps"
        );
        let got = click(&song, |places| {
            places.search_prev.expect("previous").center()
        });
        assert_eq!(
            got,
            vec![Intent::Slide {
                index: 2,
                double: false
            }],
            "wraps backwards"
        );
        // Nothing found: the arrows are off.
        let none = song_in(&all, Some(0), false, None, "zzz");
        assert!(click(&none, |places| places.search_next.expect("next").center()).is_empty());
    }

    #[test]
    fn typing_in_the_search_field_reports_the_word() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let first = run(&song, "pt-BR", vec![Vec::new(), Vec::new()]);
        // The field is the left part of the strip under the cards.
        let list_bottom = first[1].places.search_next.expect("next").center().y;
        let pos = Pos2::new(300.0, list_bottom);
        let mut script = click_at(pos);
        script.push(vec![egui::Event::Text("gra".to_owned())]);
        let got: Vec<Intent> = run(&song, "pt-BR", script)
            .into_iter()
            .flat_map(|out| out.intents)
            .collect();
        assert!(got.contains(&Intent::Search("gra".to_owned())), "{got:?}");
    }

    #[test]
    fn a_busy_centre_acts_on_nothing_but_still_draws() {
        let all = cards();
        let song = song_in(&all, Some(0), false, None, "");
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let metrics = Metrics::new(1.0);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let laid = regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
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
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(window),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let out = show_split(
                        ui,
                        Split {
                            hint: laid.hint,
                            slides: laid.slides,
                            graph: laid.graph,
                            preview: laid.preview,
                        },
                        metrics,
                        false,
                        &tr,
                        "",
                        Some(&song),
                    );
                    all_intents.extend(out.intents);
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(all_intents.is_empty());
    }

    #[test]
    fn a_tiny_preview_does_not_invert() {
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(60.0, 40.0));
        let places = preview_places(area, Metrics::new(1.0), true, 16.0 / 9.0);
        assert!(places.stage.width() >= 0.0 && places.stage.height() >= 0.0);
    }
}
