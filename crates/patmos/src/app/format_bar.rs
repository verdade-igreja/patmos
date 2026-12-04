//! Bold, italic and emphasis in a lyrics field.
//!
//! The toolbar and Ctrl+B / Ctrl+I / Ctrl+E call [`patmos_core::wrap_text`]. An empty selection
//! inserts the marker pair with the cursor between the tokens. Ctrl is egui's command key, which
//! is Ctrl on Linux and Cmd on macOS, the same modifier as Ctrl+F.

use eframe::egui;
use patmos_core::{MarkerKind, wrap_text};

use crate::i18n::Tr;
use crate::operator;

/// B, I and ★. Returns the marker whose button was clicked this frame.
pub(in crate::app) fn toolbar(ui: &mut egui::Ui, tr: &Tr) -> Option<MarkerKind> {
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if marker_button(
            ui,
            egui::RichText::new(tr.t("format-bold")).font(operator::bold(14.0)),
            &tr.t("format-bold-tip"),
        ) {
            chosen = Some(MarkerKind::Bold);
        }
        if marker_button(
            ui,
            egui::RichText::new(tr.t("format-italic"))
                .italics()
                .size(14.0),
            &tr.t("format-italic-tip"),
        ) {
            chosen = Some(MarkerKind::Italic);
        }
        if marker_button(
            ui,
            egui::RichText::new(tr.t("format-emphasis")).size(14.0),
            &tr.t("format-emphasis-tip"),
        ) {
            chosen = Some(MarkerKind::Emphasis);
        }
    });
    chosen
}

fn marker_button(ui: &mut egui::Ui, text: egui::RichText, tip: &str) -> bool {
    ui.add(egui::Button::new(text).min_size(egui::vec2(28.0, 28.0)))
        .on_hover_text(tip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// Ctrl+B, Ctrl+I and Ctrl+E. The key is consumed. Call only while the field is focused.
pub(in crate::app) fn shortcut(ui: &mut egui::Ui) -> Option<MarkerKind> {
    let (bold, italic, emphasis) = ui.input_mut(|input| {
        (
            input.consume_key(egui::Modifiers::COMMAND, egui::Key::B),
            input.consume_key(egui::Modifiers::COMMAND, egui::Key::I),
            input.consume_key(egui::Modifiers::COMMAND, egui::Key::E),
        )
    });
    if bold {
        Some(MarkerKind::Bold)
    } else if italic {
        Some(MarkerKind::Italic)
    } else if emphasis {
        Some(MarkerKind::Emphasis)
    } else {
        None
    }
}

/// A toolbar click, or the shortcut when `id` is the focused field.
pub(in crate::app) fn requested(ui: &mut egui::Ui, tr: &Tr, id: egui::Id) -> Option<MarkerKind> {
    let clicked = toolbar(ui, tr);
    let focused = ui.memory(|memory| memory.has_focus(id));
    let keyed = if focused { shortcut(ui) } else { None };
    clicked.or(keyed)
}

/// Wrap the field's selection and store the cursor for the next time the field is shown.
pub(in crate::app) fn apply(ui: &egui::Ui, text: &mut String, id: egui::Id, kind: MarkerKind) {
    let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
    let (start, end) = state
        .cursor
        .char_range()
        .map(|range| {
            let sorted = range.as_sorted_char_range();
            (usize::from(sorted.start), usize::from(sorted.end))
        })
        .unwrap_or((0, 0));
    let edited = wrap_text(text, start, end, kind);
    *text = edited.text;
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(edited.start),
            egui::text::CCursor::new(edited.end),
        )));
    state.store(ui.ctx(), id);
}
