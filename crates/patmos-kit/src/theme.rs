//! The palette: a [`Theme`] of semantic colour slots, held in the egui context.
//!
//! Widgets and views never name a hex. They ask the context for the active theme
//! (`ui.theme().surface.card`) and read a slot. [`Theme::patmos`] is the one place a colour is
//! written; a second palette is a second constructor and changes no rectangle, because only
//! colours live here.

use egui::{self, Color32};

/// Surfaces, from the window down to a hovered control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub control: Color32,
    pub hover: Color32,
    /// Dims the whole window under a floating panel.
    pub backdrop: Color32,
    /// Dark cap under a key hint, resting, disabled and on a pressed button.
    pub keycap: Color32,
    pub keycap_dim: Color32,
    pub keycap_press: Color32,
    /// Translucent black under small marks and tags drawn over a picture: soft, regular, strong.
    pub scrim_soft: Color32,
    pub scrim: Color32,
    pub scrim_strong: Color32,
    /// Plate behind a caption painted over a picture.
    pub caption_plate: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextColors {
    pub primary: Color32,
    pub soft: Color32,
    pub muted: Color32,
    pub step: Color32,
    /// Disabled label. Still readable on the control surface.
    pub disabled: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Borders {
    pub subtle: Color32,
    pub control: Color32,
    pub focus: Color32,
}

/// The blue of focus, selection and a lit control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub base: Color32,
    /// Soft fill of a lit control.
    pub bg: Color32,
    pub light: Color32,
    /// Text on a solid [`Accent::base`].
    pub on: Color32,
    /// A faint wash of the accent over a whole surface (files hovering over the window).
    pub wash: Color32,
}

/// The four colours of a solid button tone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneSlots {
    pub fill: Color32,
    pub hover: Color32,
    /// `None`: the border is the fill, whatever the fade of the moment.
    pub outline: Option<Color32>,
    pub text: Color32,
}

impl ToneSlots {
    /// The border at rest: the outline, or the fill when there is none.
    pub fn border(self) -> Color32 {
        self.outline.unwrap_or(self.fill)
    }
}

/// The solid tones. Neutral is made of surfaces, so it has no slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones {
    /// `Tone::Accent`: the primary colour, the chosen one of several.
    pub accent: ToneSlots,
    /// `Tone::Positive`: a good outcome.
    pub positive: ToneSlots,
    /// `Tone::Emphasis`: a new thing.
    pub emphasis: ToneSlots,
    /// `Tone::Danger`: the destructive red.
    pub danger: ToneSlots,
}

/// The checklist bar at the foot of the run order: plain with no checklist, then none, some or all ticked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Status {
    pub empty: Color32,
    pub bad: Color32,
    pub partial: Color32,
    pub good: Color32,
    /// Text on the partial fill.
    pub on_partial: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Base for the stock egui visuals: dark or light.
    pub dark: bool,
    pub surface: Surface,
    pub text: TextColors,
    pub border: Borders,
    pub accent: Accent,
    pub tones: Tones,
    pub status: Status,
    /// Emphasis in the operator UI. The output uses the template's emphasis colour.
    pub emphasis: Color32,
    /// Fill of a lit toggle while a flag is on: the control surface, shifted warm.
    pub warm_fill: Color32,
    /// A warning label, and the black-screen marker.
    pub black_text: Color32,
    /// Tint of a drop target while files hover over it.
    pub drop_tint: Color32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::patmos()
    }
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Theme {
    /// The shipped palette. The only place a colour is written.
    ///
    /// Built on the dark scales of Radix Colors (MIT, radix-ui.com/colors): slate for the
    /// greys, blue for selection, amber for live, red, green and orange. A comment names the
    /// step each value takes; a value between two steps says so. The steps mean: 1 app
    /// background, 2 subtle background, 3–5 element backgrounds (rest, hover, pressed), 6–8
    /// borders, 9–10 solid fills, 11 low-contrast text, 12 high-contrast text.
    pub const fn patmos() -> Self {
        let red = ToneSlots {
            fill: rgb(0xE5484D),  // red 9
            hover: rgb(0xEC5D5E), // red 10
            outline: None,
            text: rgb(0xFFFFFF),
        };
        let accent = rgb(0x0090FF); // blue 9
        Self {
            dark: true,
            surface: Surface {
                bg: rgb(0x111113),      // slate 1
                panel: rgb(0x18191B),   // slate 2
                card: rgb(0x212225),    // slate 3
                control: rgb(0x272A2D), // slate 4
                hover: rgb(0x2E3135),   // slate 5
                backdrop: Color32::from_black_alpha(0x99),
                keycap: Color32::from_black_alpha(70),
                keycap_dim: Color32::from_black_alpha(30),
                keycap_press: Color32::from_black_alpha(50),
                scrim_soft: Color32::from_black_alpha(0x55),
                scrim: Color32::from_black_alpha(0x99),
                scrim_strong: Color32::from_black_alpha(0xB0),
                caption_plate: Color32::from_rgba_premultiplied(12, 12, 13, 180),
            },
            text: TextColors {
                primary: rgb(0xEDEEF0),  // slate 12
                soft: rgb(0xCDD0D5),     // between slate 11 and 12
                muted: rgb(0xB0B4BA),    // slate 11
                step: rgb(0x8B9099),     // between slate 10 and 11
                disabled: rgb(0x6E737C), // slate 9, a shade up to read on slate 4
            },
            border: Borders {
                subtle: rgb(0x363A3F),  // slate 6
                control: rgb(0x43484E), // slate 7
                focus: accent,
            },
            accent: Accent {
                base: accent,
                bg: rgb(0x0D2847),    // blue 3
                light: rgb(0x70B8FF), // blue 11
                on: rgb(0x0D1520),    // blue 1
                wash: Color32::from_rgba_premultiplied(2, 3, 5, 36),
            },
            tones: Tones {
                accent: ToneSlots {
                    fill: rgb(0x2870BD),          // blue 8: white text reads at 5:1
                    hover: rgb(0x2F7FD6),         // between blue 8 and 9
                    outline: Some(rgb(0x3B9EFF)), // blue 10
                    text: rgb(0xFFFFFF),
                },
                positive: ToneSlots {
                    fill: rgb(0x2F7C57),          // green 8
                    hover: rgb(0x28684A),         // green 7, darker so white stays readable
                    outline: Some(rgb(0x30A46C)), // green 9
                    text: rgb(0xFFFFFF),
                },
                emphasis: ToneSlots {
                    fill: rgb(0xFFC53D),  // amber 9
                    hover: rgb(0xFFD60A), // amber 10
                    outline: None,
                    text: rgb(0x16120C), // amber 1
                },
                danger: red,
            },
            status: Status {
                empty: rgb(0x111113),      // slate 1
                bad: rgb(0x8C333A),        // red 7
                partial: rgb(0x8F6424),    // amber 8
                good: rgb(0x2F7C57),       // green 8
                on_partial: rgb(0xFFE7B3), // amber 12
            },
            emphasis: rgb(0xFFC53D),   // amber 9
            warm_fill: rgb(0x3F2700),  // amber 4
            black_text: rgb(0xFFA057), // orange 11
            drop_tint: Color32::from_rgba_premultiplied(2, 3, 5, 36),
        }
    }

    /// The theme installed on `ctx`, or [`Theme::patmos`] when none is.
    pub fn of(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(egui::Id::NULL))
            .unwrap_or_default()
    }

    /// Installs this theme on the context. [`apply_style`](super::apply_style) does it for the
    /// shipped one; call [`apply_theme`](super::apply_theme) to change palette later.
    fn store(self, ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, self));
    }
}

/// Reads the active theme from a `Ui`, a `Response` or a `Painter` (from a context: [`Theme::of`]).
pub trait ThemeExt {
    fn theme(&self) -> Theme;
}

impl ThemeExt for egui::Ui {
    fn theme(&self) -> Theme {
        Theme::of(self.ctx())
    }
}

impl ThemeExt for egui::Response {
    fn theme(&self) -> Theme {
        Theme::of(&self.ctx)
    }
}

impl ThemeExt for egui::Painter {
    fn theme(&self) -> Theme {
        Theme::of(self.ctx())
    }
}

/// Makes `theme` the palette of the whole context and rebuilds the stock style from it.
pub fn apply_theme(ctx: &egui::Context, theme: Theme) {
    theme.store(ctx);
    let (egui_theme, style) = (
        if theme.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        },
        super::tokens::style(&theme),
    );
    ctx.set_theme(egui_theme);
    ctx.set_style_of(egui_theme, style);
}
