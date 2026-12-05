//! The design scale (space, radius, size, type), the colours, the fonts and the global style.
//! Sizes are at scale 1; widgets multiply by [`Metrics`](super::Metrics). A size that belongs to
//! one screen or one widget lives next to it, not here.

use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Shadow, Stroke, Vec2};
use patmos_core::FontFamily;

use super::Metrics;

/// Colours by role. Views name a role, never a hex.
pub mod surface {
    use super::Color32;

    pub const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x14);
    pub const PANEL: Color32 = Color32::from_rgb(0x14, 0x16, 0x1B);
    pub const CARD: Color32 = Color32::from_rgb(0x16, 0x18, 0x1D);
    pub const CONTROL: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x24);
    pub const HOVER: Color32 = Color32::from_rgb(0x24, 0x28, 0x32);
    /// Dims the whole window under a floating panel.
    pub const BACKDROP: Color32 = Color32::from_black_alpha(0x99);
    /// Dark cap under a key hint, resting, disabled and on a pressed button.
    pub const KEYCAP: Color32 = Color32::from_black_alpha(70);
    pub const KEYCAP_DIM: Color32 = Color32::from_black_alpha(30);
    pub const KEYCAP_PRESS: Color32 = Color32::from_black_alpha(50);
}

pub mod text {
    use super::Color32;

    pub const PRIMARY: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xEE);
    pub const SOFT: Color32 = Color32::from_rgb(0xC3, 0xC8, 0xD2);
    pub const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA7, 0xB3);
    pub const STEP: Color32 = Color32::from_rgb(0x8E, 0x95, 0xA3);
    /// Disabled label. Still readable on the control surface.
    pub const DISABLED: Color32 = Color32::from_rgb(0x6E, 0x74, 0x82);
}

pub mod border {
    use super::Color32;

    pub const SUBTLE: Color32 = Color32::from_rgb(0x23, 0x26, 0x2E);
    pub const CONTROL: Color32 = Color32::from_rgb(0x34, 0x38, 0x46);
    pub const FOCUS: Color32 = super::ACCENT;
}

/// The blue of focus, selection and a lit control.
pub const ACCENT: Color32 = Color32::from_rgb(0x4F, 0x8C, 0xFF);
pub const ACCENT_BG: Color32 = Color32::from_rgb(0x1B, 0x2A, 0x4A);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0xB9, 0xD1, 0xFF);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x12, 0x20);
pub const BLACK_TEXT: Color32 = Color32::from_rgb(0xFF, 0xB3, 0x7A);
/// Emphasis in the operator UI. The output uses the template's emphasis colour.
pub const EMPHASIS: Color32 = Color32::from_rgb(0xE2, 0xB3, 0x40);
/// Fill of a clear toggle while that flag is on: [`CONTROL`], shifted warm.
pub const WARM_FILL: Color32 = Color32::from_rgb(0x3A, 0x2C, 0x22);
/// Dims the whole window under a floating panel.
/// Tint of a drop target while files hover over it.
pub const DROP_TINT: Color32 = Color32::from_rgba_premultiplied(0x0B, 0x14, 0x24, 36);
/// Width of the border of a drop target.
pub const DROP_BORDER: f32 = 3.0;

/// Close button. Solid red, white text, so leaving is obvious.
pub const CLOSE_FILL: Color32 = Color32::from_rgb(0xD9, 0x2D, 0x20);
pub const CLOSE_FILL_HOVER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
pub const CLOSE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Delete, remove and stop on air: the close red under its own name, so only
/// `Tone::Close` and `close_button` use the `CLOSE_` tokens.
pub const DANGER_FILL: Color32 = Color32::from_rgb(0xD9, 0x2D, 0x20);
pub const DANGER_FILL_HOVER: Color32 = Color32::from_rgb(0xF0, 0x44, 0x38);
pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

/// Chosen pick-one button. Solid blue.
pub const CHOICE_FILL: Color32 = Color32::from_rgb(0x1D, 0x5F, 0xD1);
pub const CHOICE_FILL_HOVER: Color32 = Color32::from_rgb(0x2B, 0x70, 0xE6);
pub const CHOICE_BORDER: Color32 = Color32::from_rgb(0x4C, 0x8D, 0xF6);
pub const CHOICE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Save and create. Solid green.
pub const SAVE_FILL: Color32 = Color32::from_rgb(0x1F, 0x7A, 0x3E);
pub const SAVE_FILL_HOVER: Color32 = Color32::from_rgb(0x28, 0x94, 0x4B);
pub const SAVE_BORDER: Color32 = Color32::from_rgb(0x34, 0xA8, 0x53);
pub const SAVE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// "Create something new". Yellow, dark text, not a full-weight primary.
pub const ADD_FILL: Color32 = Color32::from_rgb(0xF2, 0xC2, 0x30);
pub const ADD_FILL_HOVER: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x4D);
pub const ADD_TEXT: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
/// The checklist bar at the foot of the run order: plain dark with no checklist, a soft red with none ticked,
/// yellow with some, green with all. The text on the yellow one is dark.
pub const CHECK_EMPTY: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
pub const CHECK_NONE: Color32 = Color32::from_rgb(0x7A, 0x3A, 0x3A);
pub const CHECK_SOME: Color32 = Color32::from_rgb(0xA8, 0x84, 0x1F);
pub const CHECK_ALL: Color32 = Color32::from_rgb(0x2F, 0x7A, 0x4B);
pub const CHECK_SOME_TEXT: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);

/// Spacing scale at scale 1. Take a step through [`Metrics::space`].
pub mod space {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const XXL: f32 = 24.0;
    pub const SCALE: [f32; 7] = [XXS, XS, SM, MD, LG, XL, XXL];
}

/// Corner radii at scale 1. Take a step through [`Metrics::radius`](super::Metrics::radius).
pub mod radius {
    pub const SM: u8 = 4;
    pub const MD: u8 = 6;
    pub const LG: u8 = 8;
    /// A pill or a circle. [`Metrics::radius`](super::Metrics::radius) never scales it.
    pub const FULL: u8 = 255;
}

/// Control and icon sizes at scale 1.
pub mod size {
    pub const CONTROL_SM: f32 = 24.0;
    pub const CONTROL: f32 = 32.0;
    pub const ROW: f32 = 40.0;
    pub const ICON: f32 = 16.0;
    pub const ICON_SM: f32 = 12.0;
    pub const CAPTION_H: f32 = 18.0;
    pub const HELP_H: f32 = 16.0;
    /// Width of the ring that shows keyboard focus, in points. Not scaled.
    pub const FOCUS_RING: f32 = 2.0;
}

/// Seconds a hover colour takes to fade in. Only colours animate, never sizes.
pub const HOVER_FADE: f32 = 0.09;
/// Seconds the pointer rests before a tooltip shows.
pub const TOOLTIP_DELAY: f32 = 0.4;

/// The type scale. Every text size in the operator interface is one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    /// A caption over a field or a group.
    Caption,
    Small,
    Body,
    Title,
    Hero,
    /// The key in a key-cap hint.
    Key,
}

impl TextRole {
    /// Size at scale 1.
    pub const fn size(self) -> f32 {
        match self {
            Self::Key => 10.0,
            Self::Caption | Self::Small => 11.0,
            Self::Body => 13.0,
            Self::Title => 16.0,
            Self::Hero => 26.0,
        }
    }

    /// The role's Inter weight at `size` points, already scaled.
    pub(super) fn font(self, size: f32) -> FontId {
        match self {
            Self::Small | Self::Body => regular(size),
            Self::Caption | Self::Title | Self::Key => semibold(size),
            Self::Hero => bold(size),
        }
    }
}

/// How far a surface stands off the window. The only place a [`Shadow`] is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    /// Menus, popups and tooltips.
    Raised,
    /// Sheets and dialogs over a backdrop.
    Overlay,
}

impl Elevation {
    pub fn shadow(self, metrics: Metrics) -> Shadow {
        let (offset, blur, alpha) = match self {
            Self::Raised => (2, 8, 60),
            Self::Overlay => (8, 24, 120),
        };
        let scaled = |design: u8| (f32::from(design) * metrics.scale).round() as u8;
        Shadow {
            offset: [0, scaled(offset) as i8],
            blur: scaled(blur),
            spread: 0,
            color: Color32::from_black_alpha(alpha),
        }
    }

    /// Fill, outline, corners and shadow of a surface at this elevation. Margins are the caller's.
    pub fn frame(self, metrics: Metrics) -> egui::Frame {
        let (fill, outline, corners) = match self {
            Self::Raised => (surface::CARD, border::CONTROL, radius::MD),
            Self::Overlay => (surface::CONTROL, border::CONTROL, radius::LG),
        };
        egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, outline))
            .corner_radius(CornerRadius::same(metrics.radius(corners)))
            .shadow(self.shadow(metrics))
    }
}

/// The whole style of the operator window, built from the tokens.
///
/// Stock widgets (scroll bars, checkboxes, whatever is not in the kit yet) take their text sizes,
/// spacing, corners and shadows from here, so they sit on the same scale as the kit. Built at
/// scale 1: the window scale only reaches widgets that take [`Metrics`].
pub fn style() -> egui::Style {
    let metrics = Metrics::new(1.0);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = surface::BG;
    visuals.window_fill = surface::CONTROL;
    visuals.extreme_bg_color = surface::CONTROL;
    visuals.window_stroke = Stroke::new(1.0, border::CONTROL);
    visuals.window_corner_radius = CornerRadius::same(metrics.radius(radius::LG));
    visuals.menu_corner_radius = CornerRadius::same(metrics.radius(radius::MD));
    visuals.window_shadow = Elevation::Overlay.shadow(metrics);
    visuals.popup_shadow = Elevation::Raised.shadow(metrics);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border::SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text::SOFT);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.weak_bg_fill = surface::CONTROL;
        widget.bg_fill = surface::CONTROL;
        widget.bg_stroke = Stroke::new(1.0, border::CONTROL);
        widget.fg_stroke = Stroke::new(1.0, text::PRIMARY);
        widget.corner_radius = CornerRadius::same(metrics.radius(radius::MD));
    }
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.selection.bg_fill = ACCENT_BG;
    // The focus ring: egui draws a focused text edit and the like with the selection stroke.
    visuals.selection.stroke = Stroke::new(size::FOCUS_RING, border::FOCUS);
    // The rail is `inactive.bg_fill`. surface::CONTROL is the same tone as the panels, so a slider
    // showed only its thumb. border::CONTROL is the track; the accent run up to the thumb is
    // `selection.bg_fill`, which `slider_trailing_fill` turns on for every slider.
    visuals.widgets.inactive.bg_fill = border::CONTROL;
    visuals.slider_trailing_fill = true;

    let mut style = egui::Style {
        visuals,
        ..egui::Style::default()
    };
    style.text_styles = [
        (egui::TextStyle::Small, TextRole::Small),
        (egui::TextStyle::Body, TextRole::Body),
        (egui::TextStyle::Button, TextRole::Body),
        (egui::TextStyle::Heading, TextRole::Title),
    ]
    .into_iter()
    .map(|(text_style, role)| (text_style, role.font(role.size())))
    .chain([(
        egui::TextStyle::Monospace,
        FontId::monospace(TextRole::Body.size()),
    )])
    .collect();
    let spacing = &mut style.spacing;
    spacing.item_spacing = Vec2::splat(metrics.space(space::SM));
    spacing.button_padding = Vec2::new(metrics.space(space::MD), metrics.space(space::XS));
    spacing.interact_size = Vec2::new(size::CONTROL, size::CONTROL_SM);
    spacing.window_margin = Margin::same(metrics.space(space::LG) as i8);
    spacing.menu_margin = Margin::same(metrics.space(space::SM) as i8);
    spacing.indent = metrics.space(space::XL);
    style.interaction.tooltip_delay = TOOLTIP_DELAY;
    style.animation_time = HOVER_FADE;
    style
}

/// Installs [`style`] and the fonts on the context.
///
/// Also turns off keyboard zoom. That zoom is global, so Ctrl/Cmd +/− would scale the output
/// viewport as well as the operator window. Both interfaces call this once at startup.
pub fn apply_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style());
    ctx.set_fonts(fonts());
    ctx.options_mut(|options| {
        options.zoom_with_keyboard = false;
    });
}

const SANS: &str = "inter";
const SEMIBOLD: &str = "inter-semibold";
const BOLD: &str = "inter-bold";
const SERIF: &str = "source-serif";
const SERIF_BOLD: &str = "source-serif-bold";
const DISPLAY: &str = "montserrat";
const DISPLAY_BOLD: &str = "montserrat-bold";
/// Family of the Phosphor icon font. Registered alone, never a fallback of another family.
pub(super) const ICONS: &str = "icons";

/// Bundled OFL faces (and the MIT icon font) as named families, since egui has no font weights. egui's own fonts stay
/// as fallbacks.
///
/// Sans is Inter. Serif is Source Serif 4.005 (Regular and Bold). Display is Montserrat 7.222
/// (Regular and Bold). The proportional family stays Inter Regular, which is the operator UI.
pub(super) fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            SANS,
            &include_bytes!("../../assets/fonts/Inter-Regular.ttf")[..],
        ),
        (
            SEMIBOLD,
            &include_bytes!("../../assets/fonts/Inter-SemiBold.ttf")[..],
        ),
        (
            BOLD,
            &include_bytes!("../../assets/fonts/Inter-Bold.ttf")[..],
        ),
        (
            SERIF,
            &include_bytes!("../../assets/fonts/SourceSerif4-Regular.ttf")[..],
        ),
        (
            SERIF_BOLD,
            &include_bytes!("../../assets/fonts/SourceSerif4-Bold.ttf")[..],
        ),
        (
            DISPLAY,
            &include_bytes!("../../assets/fonts/Montserrat-Regular.ttf")[..],
        ),
        (
            DISPLAY_BOLD,
            &include_bytes!("../../assets/fonts/Montserrat-Bold.ttf")[..],
        ),
    ] {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
    }
    fonts.font_data.insert(
        ICONS.to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/Phosphor.ttf"
        ))),
    );
    fonts
        .families
        .insert(egui::FontFamily::Name(ICONS.into()), vec![ICONS.to_owned()]);
    let fallbacks = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (family, first) in [
        (egui::FontFamily::Proportional, SANS),
        (egui::FontFamily::Name(SANS.into()), SANS),
        (egui::FontFamily::Name(SEMIBOLD.into()), SEMIBOLD),
        (egui::FontFamily::Name(BOLD.into()), BOLD),
        (egui::FontFamily::Name(SERIF.into()), SERIF),
        (egui::FontFamily::Name(SERIF_BOLD.into()), SERIF_BOLD),
        (egui::FontFamily::Name(DISPLAY.into()), DISPLAY),
        (egui::FontFamily::Name(DISPLAY_BOLD.into()), DISPLAY_BOLD),
    ] {
        let mut list = vec![first.to_owned()];
        list.extend(fallbacks.iter().cloned());
        fonts.families.insert(family, list);
    }
    fonts
}

/// A slide face. Bold is that family's bold file. Italic is faux, set on the text format.
/// Needs [`apply_style`] to have run on the context.
///
/// The output window draws with this. The family files and the sizes callers pass are unchanged
/// by [`Metrics`]: projector text does not follow the operator scale.
pub fn slide_font(family: FontFamily, bold: bool, size: f32) -> FontId {
    let name = match (family, bold) {
        (FontFamily::Sans, false) => SANS,
        (FontFamily::Sans, true) => BOLD,
        (FontFamily::Serif, false) => SERIF,
        (FontFamily::Serif, true) => SERIF_BOLD,
        (FontFamily::Display, false) => DISPLAY,
        (FontFamily::Display, true) => DISPLAY_BOLD,
    };
    FontId::new(size, egui::FontFamily::Name(name.into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(SANS.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(SEMIBOLD.into()))
}

/// Inter Bold. Needs [`apply_style`] to have run on the context.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(BOLD.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_text_styles_come_from_the_type_scale() {
        let style = style();
        let body = &style.text_styles[&egui::TextStyle::Body];
        assert_eq!(body.size, 13.0);
        assert_eq!(body.family, egui::FontFamily::Name(SANS.into()));
        assert_eq!(style.text_styles[&egui::TextStyle::Button], *body);
        assert_eq!(style.text_styles[&egui::TextStyle::Small].size, 11.0);
        assert_eq!(style.text_styles[&egui::TextStyle::Heading].size, 16.0);
    }

    #[test]
    fn style_spacing_and_radii_come_from_the_scales() {
        let style = style();
        assert_eq!(style.spacing.item_spacing, Vec2::splat(space::SM));
        assert_eq!(style.spacing.interact_size.y, size::CONTROL_SM);
        assert_eq!(
            style.visuals.window_corner_radius,
            CornerRadius::same(radius::LG)
        );
        assert_eq!(
            style.visuals.widgets.inactive.corner_radius,
            CornerRadius::same(radius::MD)
        );
        assert_eq!(style.visuals.selection.stroke.width, size::FOCUS_RING);
        assert_eq!(style.animation_time, HOVER_FADE);
    }

    #[test]
    fn elevation_shadows_grow() {
        let metrics = Metrics::new(1.0);
        let raised = Elevation::Raised.shadow(metrics);
        let overlay = Elevation::Overlay.shadow(metrics);
        assert!(raised.blur > 0 && overlay.blur > raised.blur);
        assert!(overlay.offset[1] > raised.offset[1]);
    }
}
