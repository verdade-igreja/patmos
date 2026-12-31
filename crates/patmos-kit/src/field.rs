//! [`Field`] (caption, control, help or error line), [`TextInput`] and [`TextArea`].
//!
//! The field reserves the caption and the help line whether or not they say anything, so
//! its rectangle is the same with no help, with help and with an error. An error only
//! turns the border and the line red.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw;
use super::tokens::{self, TextRole, radius, size, space};
use super::{Metrics, Response};

/// Share of an inline field's width taken by its caption.
const INLINE_CAPTION: f32 = 0.4;
/// Height of one row of a text area at scale 1, and its vertical padding.
const AREA_PAD: f32 = 6.0;

/// A caption above (or, inline, beside) a control, and a line below for help or an error.
#[derive(Clone, Copy, Debug, Default)]
pub struct Field<'a> {
    pub label: &'a str,
    pub help: Option<&'a str>,
    /// Replaces the help text and turns it and the border red.
    pub error: Option<&'a str>,
    /// Caption to the left of the control instead of above it.
    pub inline: bool,
    /// No help or error line under the control (the field never says anything there). The
    /// rectangle is the same in every state, only without the line.
    pub no_help: bool,
}

/// Where a [`Field`] put its control, and what the control returned.
#[allow(
    dead_code,
    reason = "the whole-field rectangle is for the tests and the next migrations"
)]
pub struct FieldResponse<R> {
    /// The whole field: caption, control and help line.
    pub rect: Rect,
    pub control: Rect,
    pub inner: R,
}

impl<'a> Field<'a> {
    /// Height of the whole field at scale 1 for a control of `control_h`.
    pub fn height(self, control_h: f32) -> f32 {
        let caption = if self.inline { 0.0 } else { size::CAPTION_H };
        let help = if self.no_help { 0.0 } else { size::HELP_H };
        caption + control_h.max(if self.inline { size::CAPTION_H } else { 0.0 }) + help
    }

    /// Lays the field out and calls `body` with the control rectangle and whether the
    /// field has an error.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl Hash + Debug,
        width: f32,
        control_h: f32,
        body: impl FnOnce(&mut egui::Ui, Rect, bool) -> R,
    ) -> FieldResponse<R> {
        draw::in_id(ui, id, |ui| {
            let total = Vec2::new(metrics.px(width), metrics.px(self.height(control_h)));
            let (rect, _) = ui.allocate_exact_size(total, egui::Sense::hover());
            let caption_h = metrics.px(size::CAPTION_H);
            let control_h = metrics.px(control_h);
            let (caption, control) = if self.inline {
                let split = rect.left() + rect.width() * INLINE_CAPTION;
                let row = Rect::from_min_size(rect.min, Vec2::new(rect.width(), control_h));
                (
                    Rect::from_min_max(row.min, Pos2::new(split, row.bottom())),
                    Rect::from_min_max(Pos2::new(split, row.top()), row.max),
                )
            } else {
                (
                    Rect::from_min_size(rect.min, Vec2::new(rect.width(), caption_h)),
                    Rect::from_min_size(
                        Pos2::new(rect.left(), rect.top() + caption_h),
                        Vec2::new(rect.width(), control_h),
                    ),
                )
            };
            draw::paint_text(
                ui,
                caption,
                self.label,
                metrics.strong(TextRole::Caption),
                ui.theme().text.soft,
                Align2::LEFT_CENTER,
            );
            let inner = captioned(ui, self.label, |ui| body(ui, control, self.error.is_some()));
            let line = Rect::from_min_max(
                Pos2::new(control.left(), control.bottom()),
                Pos2::new(control.right(), rect.bottom()),
            );
            let (text, color) = match (self.error, self.help) {
                (Some(error), _) => (error, ui.theme().tones.danger.fill),
                (None, Some(help)) => (help, ui.theme().text.disabled),
                (None, None) => ("", ui.theme().text.disabled),
            };
            if !text.is_empty() && !self.no_help {
                draw::paint_text(
                    ui,
                    line,
                    text,
                    metrics.font(TextRole::Small),
                    color,
                    Align2::LEFT_CENTER,
                );
            }
            FieldResponse {
                rect,
                control,
                inner,
            }
        })
    }
}

/// Where [`Field::show`] leaves its caption for the control it lays out.
fn caption_id() -> egui::Id {
    egui::Id::unique("patmos-field-caption")
}

/// Draws `body` under a caption that the view paints itself (a [`Field`] does this for its own):
/// a screen reader names the controls in it by that caption.
pub fn captioned<R>(ui: &mut egui::Ui, caption: &str, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.data_mut(|data| data.insert_temp(caption_id(), caption.to_owned()));
    let inner = body(ui);
    ui.data_mut(|data| data.remove_temp::<String>(caption_id()));
    inner
}

/// Names a stock egui control by the caption it is drawn under.
pub fn name_by_caption(ui: &egui::Ui, control: &egui::Response) {
    name_box(ui, control.id, "");
}

/// The caption of the [`Field`] being drawn, if the control is inside one.
pub(crate) fn field_caption(ui: &egui::Ui) -> Option<String> {
    ui.data(|data| data.get_temp::<String>(caption_id()))
        .filter(|caption| !caption.is_empty())
}

/// Names a control for a screen reader: by the caption over it, or else by its hint.
fn name_box(ui: &egui::Ui, id: egui::Id, hint: &str) {
    let name = field_caption(ui).unwrap_or_else(|| hint.to_owned());
    if !name.is_empty() {
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_label(name));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextIntent {
    Changed,
    /// Enter, or focus left the field. Settings that reconnect something save here, not on
    /// every key.
    Committed,
}

/// A one-line text box.
pub struct TextInput<'a> {
    pub text: &'a mut String,
    pub hint: &'a str,
    pub enabled: bool,
    /// Accent border. The box stays the same size.
    pub on: bool,
    /// Width at scale 1.
    pub width: f32,
    /// Shows dots instead of what is typed.
    pub password: bool,
    /// Keeps only digits and one decimal point.
    pub number: bool,
    /// Takes the keyboard focus (a prompt does when it opens).
    pub focus: bool,
    /// With [`Self::focus`], select the whole text on that focus request. The caller sets this
    /// for one frame: a later frame that leaves it false does not select again.
    pub select_all: bool,
    /// Red border. Set from [`Field::show`]'s `invalid`.
    pub invalid: bool,
}

pub fn text_input(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    input: TextInput<'_>,
) -> Response<TextIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(input.width), metrics.px(size::CONTROL));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        edit_in(ui, metrics, rect, input)
    })
}

/// [`text_input`] inside a rectangle that is already placed (a [`Field`] control).
pub fn edit_in(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    input: TextInput<'_>,
) -> Response<TextIntent> {
    edit_raw(ui, metrics, rect, input).0
}

/// [`edit_in`] that also hands back the text edit's own response, for a caller that reads its
/// focus (Escape to cancel, Enter to keep the focus).
pub fn edit_raw(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    input: TextInput<'_>,
) -> (Response<TextIntent>, egui::Response) {
    let before = input.number.then(|| input.text.clone());
    // The edit fills the box and pads its text down to the middle: a text edit puts its text at
    // the top of whatever height it is given.
    let font = tokens::regular(metrics.px(TextRole::Body.size()));
    let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
    let pad_y = ((rect.height() - row) / 2.0).max(0.0).floor() as i8;
    let widget = egui::TextEdit::singleline(&mut *input.text)
        .hint_text(input.hint)
        .password(input.password)
        .desired_width(rect.width())
        .min_size(rect.size())
        // The margin goes in the frame: egui ignores `.margin()` once a frame is given.
        .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, pad_y)));
    let (edit, mut changed) = place_edit(
        ui,
        metrics,
        rect,
        Look {
            enabled: input.enabled,
            on: input.on,
            invalid: input.invalid,
            focus: input.focus,
        },
        widget,
        Scroll::Never,
    );
    if let Some(before) = before {
        keep_number(input.text);
        changed = *input.text != before;
    }
    name_box(ui, edit.id, input.hint);
    // After the edit has stored its cursor. The next frame, once the field has focus, keeps
    // this range, so the first typed character replaces the text.
    if input.focus && input.select_all && input.enabled {
        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), edit.id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::select_all_str(input.text)));
        state.store(ui.ctx(), edit.id);
    }
    let response = Response {
        rect,
        intent: intent(input.enabled, &edit, changed),
    };
    (response, edit)
}

/// A text box of several lines. Its height is `rows`, whatever is typed; longer text
/// scrolls.
pub struct TextArea<'a> {
    pub text: &'a mut String,
    pub hint: &'a str,
    pub enabled: bool,
    /// Rows shown at least, and the height of the box.
    pub min_rows: usize,
    pub focus: bool,
    pub invalid: bool,
    /// Lines for which this is true are painted in `text.muted` (the song page's `[Verso]`
    /// lines), and every line gets the roomier [`LYRICS_LINE_H`]. `None` paints every line
    /// alike, at the font's own height.
    pub muted_line: Option<fn(&str) -> bool>,
    /// What some lines are, by line number from 0: the line is quiet and the word sits at its
    /// right end. Needs `muted_line`, which sets the height of a line.
    pub tags: &'a [(usize, &'a str)],
    /// The words a search found.
    pub found: Found<'a>,
}

/// The words a search found in a [`TextArea`]. Needs `muted_line`, which sets the height of a line.
#[derive(Clone, Copy, Debug, Default)]
pub struct Found<'a> {
    /// Byte ranges of the text, in order.
    pub ranges: &'a [std::ops::Range<usize>],
    /// The one the search is on, painted stronger.
    pub current: Option<usize>,
    /// Scroll to it now.
    pub reveal: bool,
    /// Room under the text, in points, for a bar over the bottom of the box: the last lines
    /// scroll clear of it.
    pub room_below: f32,
}

/// The line height of a [`TextArea`] with `muted_line`: lyrics read better with air.
pub const LYRICS_LINE_H: f32 = 20.0;

/// Height of a [`TextArea`] that shows `rows` rows without scrolling, at the current scale.
pub fn area_height(ui: &egui::Ui, metrics: Metrics, rows: usize) -> f32 {
    let font = tokens::regular(metrics.px(TextRole::Body.size()));
    let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
    row * rows as f32 + 2.0 * metrics.px(AREA_PAD)
}

/// A [`TextArea`] inside a rectangle that is already placed.
pub fn area_in(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    area: TextArea<'_>,
) -> Response<TextIntent> {
    area_with_id(ui, metrics, rect, None, area)
}

/// [`area_in`] with the text edit's own id, for a caller that reads its cursor (the format bar).
pub fn area_with_id(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    id: Option<egui::Id>,
    area: TextArea<'_>,
) -> Response<TextIntent> {
    let font = tokens::regular(metrics.px(TextRole::Body.size()));
    let (primary, muted) = if area.enabled {
        (ui.theme().text.primary, ui.theme().text.muted)
    } else {
        (ui.theme().text.disabled, ui.theme().text.disabled)
    };
    let muted_line = area.muted_line;
    let tags = area.tags;
    let tag_tops = tag_tops(ui, metrics, rect.width() - 2.0 * AREA_SIDE, &font, &area);
    let found = area.found;
    let reveal = found
        .current
        .filter(|_| found.reveal)
        .and_then(|at| found.ranges.get(at))
        .map(|range| {
            let line = area.text[..range.start].matches('\n').count();
            line_top(
                ui,
                metrics,
                rect.width() - 2.0 * AREA_SIDE,
                &font,
                area.text,
                line,
            )
        });
    let (quiet_mark, strong_mark) = (ui.theme().accent.bg, ui.theme().accent.base);
    let mut layouter = move |ui: &egui::Ui, buffer: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = egui::text::LayoutJob::default();
        let mut start = 0;
        for (number, line) in buffer.as_str().split_inclusive('\n').enumerate() {
            let quiet = tags.iter().any(|(tagged, _)| *tagged == number)
                || muted_line.is_some_and(|is| is(line.trim_end_matches(['\n', '\r'])));
            let color = if quiet { muted } else { primary };
            let format = egui::TextFormat {
                line_height: Some(metrics.px(LYRICS_LINE_H)),
                ..egui::TextFormat::simple(font.clone(), color)
            };
            let mut at = 0;
            for (index, range) in found.ranges.iter().enumerate() {
                // The text may have changed since it was searched.
                let (Some(from), Some(to)) =
                    (range.start.checked_sub(start), range.end.checked_sub(start))
                else {
                    continue;
                };
                let (Some(before), Some(word)) = (line.get(at..from), line.get(from..to)) else {
                    continue;
                };
                job.append(before, 0.0, format.clone());
                let mut marked = format.clone();
                marked.background = if found.current == Some(index) {
                    strong_mark
                } else {
                    quiet_mark
                };
                job.append(word, 0.0, marked);
                at = to;
            }
            job.append(&line[at..], 0.0, format);
            start += line.len();
        }
        job.wrap.max_width = wrap;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let mut widget = egui::TextEdit::multiline(area.text)
        .hint_text(area.hint)
        .desired_rows(area.min_rows)
        .desired_width(rect.width())
        .min_size(rect.size())
        .frame(egui::Frame::NONE.inner_margin(egui::Margin {
            left: AREA_SIDE as i8,
            right: AREA_SIDE as i8,
            top: metrics.px(AREA_PAD) as i8,
            bottom: (metrics.px(AREA_PAD) + found.room_below) as i8,
        }));
    if let Some(id) = id {
        widget = widget.id(id);
    }
    if muted_line.is_some() {
        widget = widget.layouter(&mut layouter);
    }
    let look = Look {
        enabled: area.enabled,
        on: false,
        invalid: area.invalid,
        focus: area.focus,
    };
    let (edit, changed) = place_edit(ui, metrics, rect, look, widget, Scroll::To(reveal));
    name_box(ui, edit.id, area.hint);
    let inner = ui.painter().with_clip_rect(rect.shrink(1.0));
    for ((_, word), top) in tags.iter().zip(tag_tops) {
        let galley = ui.painter().layout_no_wrap(
            (*word).to_owned(),
            metrics.strong(TextRole::Caption),
            ui.theme().accent.light,
        );
        let size = Vec2::new(
            galley.size().x + 2.0 * metrics.space(space::MD),
            metrics.px(size::CAPTION_H),
        );
        let at = Rect::from_min_size(
            Pos2::new(
                rect.right() - AREA_SIDE - size.x,
                edit.rect.top() + top + (metrics.px(LYRICS_LINE_H) - size.y) * 0.5,
            ),
            size,
        );
        inner.rect(
            at,
            metrics.radius(radius::SM),
            ui.theme().surface.control,
            egui::Stroke::new(1.0, ui.theme().accent.base),
            egui::StrokeKind::Inside,
        );
        inner.galley(
            at.center() - galley.size() * 0.5,
            galley,
            ui.theme().accent.light,
        );
    }
    Response {
        rect,
        intent: intent(area.enabled, &edit, changed),
    }
}

/// The space beside the text of an area.
const AREA_SIDE: f32 = 8.0;

/// How far down the text each tagged line starts, wrapped lines counted.
fn tag_tops(
    ui: &egui::Ui,
    metrics: Metrics,
    width: f32,
    font: &egui::FontId,
    area: &TextArea<'_>,
) -> Vec<f32> {
    area.tags
        .iter()
        .map(|(number, _)| line_top(ui, metrics, width, font, area.text, *number))
        .collect()
}

/// How far down the text line `number` starts, wrapped lines counted.
fn line_top(
    ui: &egui::Ui,
    metrics: Metrics,
    width: f32,
    font: &egui::FontId,
    text: &str,
    number: usize,
) -> f32 {
    let rows: usize = text
        .split('\n')
        .take(number)
        .map(|line| {
            ui.painter()
                .layout(line.to_owned(), font.clone(), egui::Color32::WHITE, width)
                .rows
                .len()
                .max(1)
        })
        .sum();
    metrics.px(AREA_PAD) + rows as f32 * metrics.px(LYRICS_LINE_H)
}

/// Whether a field scrolls inside its box, and how far down it must show now.
#[derive(Clone, Copy)]
enum Scroll {
    Never,
    To(Option<f32>),
}

#[derive(Clone, Copy)]
struct Look {
    enabled: bool,
    on: bool,
    invalid: bool,
    focus: bool,
}

/// Paints the box, adds `widget` inside it and draws the focus ring. Returns the
/// widget's response and whether it changed the text.
fn place_edit(
    ui: &mut egui::Ui,
    metrics: Metrics,
    rect: Rect,
    look: Look,
    widget: egui::TextEdit<'_>,
    scroll: Scroll,
) -> (egui::Response, bool) {
    let border = if look.invalid {
        ui.theme().tones.danger.fill
    } else if look.on && look.enabled {
        ui.theme().accent.base
    } else {
        ui.theme().border.control
    };
    draw::paint_control(
        ui,
        rect,
        metrics.radius(radius::MD),
        ui.theme().surface.control,
        border,
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("value")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    let widget = widget
        .font(tokens::regular(metrics.px(TextRole::Body.size())))
        .text_color(if look.enabled {
            ui.theme().text.primary
        } else {
            ui.theme().text.disabled
        });
    let edit = if let Scroll::To(reveal) = scroll {
        // Longer text scrolls inside the box; the box never grows.
        egui::ScrollArea::vertical()
            .id_salt("scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let edit = ui.add_enabled(look.enabled, widget);
                if let Some(top) = reveal {
                    let line = Rect::from_min_size(
                        edit.rect.min + Vec2::new(0.0, top),
                        Vec2::new(1.0, metrics.px(LYRICS_LINE_H)),
                    );
                    ui.scroll_to_rect(line, Some(egui::Align::Center));
                }
                edit
            })
            .inner
    } else {
        child.add_enabled(look.enabled, widget)
    };
    if look.focus && look.enabled {
        edit.request_focus();
    }
    if look.enabled && edit.has_focus() {
        let ring = draw::State::focused_only(&edit);
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::MD), &ring);
    }
    let changed = edit.changed();
    (edit, changed)
}

/// Drops everything but digits and the first decimal point.
fn keep_number(text: &mut String) {
    let mut dot = false;
    text.retain(|c| {
        if c.is_ascii_digit() {
            true
        } else if c == '.' && !dot {
            dot = true;
            true
        } else {
            false
        }
    });
}

fn intent(enabled: bool, edit: &egui::Response, changed: bool) -> Option<TextIntent> {
    if !enabled {
        None
    } else if changed {
        Some(TextIntent::Changed)
    } else if edit.lost_focus() {
        Some(TextIntent::Committed)
    } else {
        None
    }
}
