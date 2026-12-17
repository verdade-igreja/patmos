//! Bold, italic and emphasis in a lyrics field.
//!
//! The toolbar and Ctrl+B / Ctrl+I / Ctrl+E call [`patmos_core::wrap_text`]. An empty selection
//! inserts the marker pair with the cursor between the tokens. Ctrl is egui's command key, which
//! is Ctrl on Linux and Cmd on macOS, the same modifier as Ctrl+F.

use eframe::egui;
use patmos_core::{MarkerKind, wrap_text};

use crate::i18n::Tr;
use patmos_kit::{Icon, IconButton, Metrics, Size, space};

/// B, I and ★ as icon buttons. Returns the marker whose button was clicked this frame.
pub(in crate::app) fn toolbar(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    size: Size,
) -> Option<MarkerKind> {
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = metrics.space(space::XS);
        for (icon, tip, id, kind) in [
            (Icon::TextBold, "format-bold-tip", "bold", MarkerKind::Bold),
            (
                Icon::TextItalic,
                "format-italic-tip",
                "italic",
                MarkerKind::Italic,
            ),
            (
                Icon::Star,
                "format-emphasis-tip",
                "emphasis",
                MarkerKind::Emphasis,
            ),
        ] {
            let label = tr.t(tip);
            if IconButton::new(icon, &label)
                .size(size)
                .show(ui, metrics, ("format-bar", id))
                .intent
                .is_some()
            {
                chosen = Some(kind);
            }
        }
    });
    chosen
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
pub(in crate::app) fn requested(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    id: egui::Id,
    size: Size,
) -> Option<MarkerKind> {
    let clicked = toolbar(ui, metrics, tr, size);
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
