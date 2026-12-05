//! Design tokens and widgets for the operator interface.
//!
//! Widgets take [`Metrics`] and plain data and return a rectangle plus an intent.
//! Nothing in this module names the application type.

mod button;
mod buttons;
mod chrome;
mod controls;
mod draw;
mod field;
mod fonts;
mod gallery;
mod icon;
mod menu;
mod metrics;
mod modal;
mod sheet;
mod theme;
mod tokens;

#[cfg(test)]
mod tests;

pub use button::{
    ChoiceGrid, ChoiceIntent, MARK_W, MenuItem, MenuRoot, ShortcutButton, choice_grid, menu_item,
    menu_root, shortcut_button,
};
pub use buttons::{
    BUTTON_W, Button, ButtonIntent, IconButton, NARROW_W, Size, Tone, Variant, Width,
};
pub use chrome::{Notice, NoticeIntent, NoticeTone, notice};
pub use controls::{
    SegmentIntent, Segmented, Slider, SliderIntent, Switch, SwitchIntent, segmented, slider, switch,
};
pub use field::{Field, TextArea, TextInput, TextIntent, edit_in, text_input};
pub(crate) use field::{area_in, area_with_id, edit_raw};
pub use fonts::Fonts;
pub use icon::Icon;
pub(crate) use icon::{icon_size, paint_icon};
pub use menu::{Menu, MenuBody, Select, SelectIntent, select};
pub use metrics::Metrics;
pub(crate) use modal::prompt;
pub use modal::{Confirm, ConfirmIntent, Prompt, confirm};
#[cfg(test)]
pub(crate) use modal::{DIALOG_H, DIALOG_W};
pub use sheet::{Cut, SheetSpec, TITLE_H, place, scroll_y, section_header, sheet};
#[cfg(test)]
pub(crate) use sheet::{scroll_overflow, scroll_probe_reset, sheet_parts};
pub use theme::*;
pub use tokens::*;

#[cfg(test)]
pub(crate) fn buttons_face(variant: Variant) -> draw::Face {
    buttons::variant_face(
        &Theme::patmos(),
        variant,
        None,
        true,
        buttons::Lit::default(),
        false,
    )
}

pub(crate) use draw::{ellipsize, lighten, paint_text, play_mark};
pub(crate) use gallery::{GalleryApp, Language as GalleryLanguage};

/// Rectangle of a widget and the intent it produced this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response<I> {
    pub rect: eframe::egui::Rect,
    pub intent: Option<I>,
}
