//! Design tokens and widgets for the operator interface.
//!
//! Widgets take [`Metrics`] and plain data and return a rectangle plus an intent.
//! Nothing in this module names the application type.

pub mod arrows;
mod button;
mod buttons;
mod chrome;
mod colour_picker;
mod controls;
mod draw;
mod field;
mod fonts;
pub mod gallery;
mod icon;
mod kinds;
mod menu;
mod metrics;
mod modal;
mod position_bar;
mod sheet;
#[cfg(feature = "shots")]
pub mod shots;
mod slider_row;
mod swatches;
mod theme;
mod tokens;

#[cfg(test)]
mod tests;

pub use button::{
    COMMAND_CAP_H, COMMAND_CAP_W, ChoiceGrid, ChoiceIntent, CommandKey, MARK_W, MENU_HEADER_H,
    MenuItem, MenuRoot, ShortcutButton, choice_grid, choice_list, command_key, command_key_width,
    menu_header, menu_item, menu_root, menu_separator, shortcut_button,
};
pub use buttons::{
    BUTTON_W, Button, ButtonIntent, IconButton, NARROW_W, Size, Tone, Variant, Width,
};
pub use chrome::{Notice, NoticeIntent, NoticeTone, Progress, ProgressResponse, notice, progress};
pub use colour_picker::{
    COLOUR_PICKER_H, COLOUR_PICKER_W, ColourPicker, ColourPickerIntent, HUE_H, SHADE,
    colour_picker, format_hex, parse_hex,
};
pub use controls::{
    SegmentIntent, Segmented, Slider, SliderIntent, Switch, SwitchIntent, segmented, slider, switch,
};
pub use field::{
    Field, Found, TextArea, TextInput, TextIntent, captioned, edit_in, name_by_caption, text_input,
};
pub use field::{area_height, area_in, area_with_id, edit_raw};
pub use fonts::Fonts;
pub use icon::Icon;
pub use icon::{icon_size, paint_icon};
pub use kinds::{Kinds, KindsIntent, kinds, kinds_width};
pub use menu::{Menu, MenuBody, MenuEntry, Select, SelectIntent, select};
pub use metrics::Metrics;
pub use modal::prompt;
pub use modal::{Alert, Choice, Confirm, ConfirmIntent, Prompt, alert, choose, confirm};
pub use modal::{DIALOG_H, DIALOG_W, WIDE_DIALOG_W};
pub use modal::{Report, ReportRow, report};
pub use position_bar::{BAR_W, PositionBar, PositionBarIntent, position_bar};
pub use sheet::{
    Card, Cut, SheetSpec, TITLE_H, place, scroll_y, section_header, sheet, sheet_parts,
};
#[cfg(any(test, feature = "scroll-probe"))]
pub use sheet::{scroll_overflow, scroll_probe_reset};
pub use slider_row::{SLIDER_ROW_LABEL_W, SliderRow, SliderRowIntent, SliderScale, slider_row};
pub use swatches::{OTHER_W, SWATCH, SWATCH_RING, SwatchIntent, Swatches, swatches};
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

pub use draw::{
    TooltipExt, color_from_rgba, ellipsize, lighten, name_button, not_a_control, paint_text,
    play_mark,
};

/// Rectangle of a widget and the intent it produced this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response<I> {
    pub rect: egui::Rect,
    pub intent: Option<I>,
}
