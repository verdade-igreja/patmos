//! Design tokens and widgets for the operator interface.
//!
//! Tokens moved out of `operator`, which re-exports the names still used there.
//! Widgets take [`Metrics`] and plain data and return a rectangle plus an intent.
//! Nothing in this module names the application type.

mod button;
mod buttons;
mod chrome;
mod controls;
mod draw;
mod field;
mod gallery;
mod icon;
mod menu;
mod metrics;
mod modal;
mod sheet;
mod tokens;

#[cfg(test)]
mod tests;

pub use button::{
    ButtonRole, Chip, ChipIntent, ChoiceGrid, ChoiceIntent, CommandButton, CommandIntent,
    MenuButton, MenuItem, MenuRoot, RoleButton, RoleIntent, ShortcutButton, ToggleIntent,
    ViewToggle, chip, choice_grid, command_button, menu_button, menu_item, menu_root, role_button,
    role_button_h, shortcut_button, view_toggle,
};
pub use buttons::{Button, IconButton, Size, Tone, Width, close_button};
pub use chrome::{Notice, NoticeIntent, NoticeTone, notice};
pub use controls::{
    SegmentIntent, Segmented, Slider, SliderIntent, Switch, SwitchIntent, TextField, TextIntent,
    segmented, slider, switch, text_field,
};
pub use field::{Field, TextArea, TextInput, edit_in, text_input};
pub(crate) use field::{area_in, area_with_id, edit_raw};
pub use icon::Icon;
pub(crate) use icon::{icon_size, paint_icon};
pub use menu::{Menu, MenuBody, Select, SelectIntent, select};
pub use metrics::Metrics;
#[cfg(test)]
pub use modal::ConfirmDialog;
pub(crate) use modal::prompt;
pub use modal::{Confirm, ConfirmIntent, Prompt, confirm};
#[allow(unused_imports, reason = "used by tests and the next migrations")]
pub use sheet::{Card, Cut, SheetIntent, SheetResponse, tip};
pub use sheet::{SheetSpec, place, scroll_y, section_header, sheet};
#[cfg(test)]
pub(crate) use sheet::{scroll_overflow, scroll_probe_reset, sheet_parts};
pub use tokens::*;

#[cfg(test)]
pub(crate) fn buttons_face(tone: Tone) -> draw::Face {
    buttons::tone_face(tone, true, false, false)
}

pub(crate) use draw::{ellipsize, lighten, paint_text, play_mark};
pub(crate) use gallery::{GalleryApp, Language as GalleryLanguage};

/// Rectangle of a widget and the intent it produced this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response<I> {
    pub rect: eframe::egui::Rect,
    pub intent: Option<I>,
}
