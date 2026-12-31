//! The button family: [`Button`] and [`IconButton`].
//!
//! A button's rectangle comes from its size and width alone, never from its tone, label or
//! state (the Still rule): idle, on, disabled and a long label share one rectangle. The
//! label is ellipsized, only colours change with the pointer. Every tone's colours come from
//! [`variant_face`], the one place a button picks its fill, border and text.
//!
//! The kit knows generic [`Variant`]s only. Which action wears which variant (red only for
//! close and delete, never for cancel) is the app's mapping, in `app/view/purpose.rs`.

use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Color32, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind, Face};
use super::icon::{icon_size, paint_icon};
use super::tokens::{TextRole, radius, size, space};
use super::{Icon, Metrics, Response, Theme, ThemeExt, ToneSlots};

pub const KEY_W: f32 = 22.0;
/// The key cap of a chord, such as "Ctrl ↵".
pub const CHORD_W: f32 = 44.0;

/// How wide the cap of `key` is.
fn cap_w(key: &str) -> f32 {
    if key.chars().count() > 3 {
        CHORD_W
    } else {
        KEY_W
    }
}
pub const BUTTON_W: f32 = 120.0;
/// Width of a short action button (one word), such as a sheet's dismiss button.
pub const NARROW_W: f32 = 72.0;

/// The colour role of a button. Roles are generic: what an action means is the app's business.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Surfaces only: a plain control.
    Neutral,
    /// The primary blue: the one chosen among several.
    Accent,
    /// Solid green.
    Positive,
    /// Solid yellow, semibold.
    Emphasis,
    /// Solid red.
    Danger,
}

/// How loud a tone is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Emphasis {
    /// A filled control.
    Solid,
    /// Transparent with a border; the fill fades in under the pointer.
    Outline,
    /// Transparent with no border; the fill fades in under the pointer.
    Ghost,
}

/// The generic button variants. Each is a [`Tone`] plus an [`Emphasis`], resolved from the
/// [`Theme`] by [`Variant::parts`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// Solid primary blue. [`Button::tone`] recolours it (green, yellow).
    #[default]
    Default,
    /// A plain control on the control surface.
    Secondary,
    /// Transparent, bordered.
    Outline,
    /// Transparent, no border.
    Ghost,
    /// Solid red. Only for what cannot be undone or what leaves.
    Destructive,
}

impl Variant {
    #[cfg(test)]
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Secondary,
        Self::Outline,
        Self::Ghost,
        Self::Destructive,
    ];

    /// The tone and emphasis this variant stands for. `tone` replaces the colour of a
    /// [`Variant::Default`]; the other variants keep their own.
    pub const fn parts(self, tone: Option<Tone>) -> (Tone, Emphasis) {
        match (self, tone) {
            (Self::Default, Some(tone)) => (tone, Emphasis::Solid),
            (Self::Default, None) => (Tone::Accent, Emphasis::Solid),
            (Self::Secondary, _) => (Tone::Neutral, Emphasis::Solid),
            (Self::Outline, _) => (Tone::Neutral, Emphasis::Outline),
            (Self::Ghost, _) => (Tone::Neutral, Emphasis::Ghost),
            (Self::Destructive, _) => (Tone::Danger, Emphasis::Solid),
        }
    }
}

/// Height of a button: [`size::CONTROL_SM`], [`size::CONTROL`] or [`HERO_H`].
pub(crate) const HERO_H: f32 = 56.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Size {
    Sm,
    #[default]
    Md,
    /// A hero action, such as the mark button of a timing recording.
    Lg,
}

impl Size {
    /// Height at scale 1.
    pub const fn height(self) -> f32 {
        match self {
            Self::Sm => size::CONTROL_SM,
            Self::Md => size::CONTROL,
            Self::Lg => HERO_H,
        }
    }

    fn font(self) -> TextRole {
        match self {
            Self::Sm => TextRole::Small,
            Self::Md | Self::Lg => TextRole::Body,
        }
    }
}

/// How wide a button is. The width never depends on state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Width {
    /// Design pixels at scale 1.
    Fixed(f32),
    /// The room the layout has left.
    Fill,
    /// Its content (icon, label and key) and padding.
    Fit,
}

/// How a button is lit: resting, `on` (soft blue) or `on` and `warm` (yellow tint).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lit {
    pub on: bool,
    pub warm: bool,
}

/// The colours of a variant. `hovered` is the pointer's end of the fade.
pub(crate) fn variant_face(
    theme: &Theme,
    variant: Variant,
    tone: Option<Tone>,
    enabled: bool,
    lit: Lit,
    hovered: bool,
) -> Face {
    let (tone, emphasis) = variant.parts(tone);
    // A solid tone: its outline, or its own fill when it has none.
    let solid = |slots: ToneSlots| {
        let fill = if hovered { slots.hover } else { slots.fill };
        Face {
            fill,
            border: slots.outline.unwrap_or(fill),
            text: slots.text,
            mark: slots.text,
        }
    };
    let ghostly = |face: Face, border: bool| {
        // Transparent at rest, the control's own hover fill under the pointer.
        let fill = if hovered {
            face.fill
        } else {
            face.fill.gamma_multiply(0.0)
        };
        Face {
            fill,
            border: if border || hovered {
                face.border
            } else {
                face.border.gamma_multiply(0.0)
            },
            ..face
        }
    };
    if !enabled {
        let face = lit_face(theme, false, false, false, false);
        return match emphasis {
            Emphasis::Ghost => ghostly(face, false),
            Emphasis::Outline | Emphasis::Solid => face,
        };
    }
    match (tone, emphasis) {
        // A lit control is filled whatever its emphasis.
        (Tone::Neutral, Emphasis::Solid) | (Tone::Neutral, _) if lit.on || lit.warm => {
            lit_face(theme, true, true, lit.warm, hovered)
        }
        (Tone::Neutral, Emphasis::Solid) => lit_face(theme, true, false, false, hovered),
        (Tone::Neutral, Emphasis::Outline) => {
            ghostly(lit_face(theme, true, false, false, true), true)
        }
        (Tone::Neutral, Emphasis::Ghost) => {
            ghostly(lit_face(theme, true, false, false, true), false)
        }
        (Tone::Accent, _) => solid(theme.tones.accent),
        (Tone::Positive, _) => solid(theme.tones.positive),
        (Tone::Emphasis, _) => solid(theme.tones.emphasis),
        (Tone::Danger, _) => solid(theme.tones.danger),
    }
}

/// The face of a control under the pointer's fade: only colours change with state.
pub(crate) fn lit_state(enabled: bool, on: bool, warm: bool, state: &draw::State) -> Face {
    let theme = state.response.theme();
    lit_face(&theme, enabled, on, warm, false)
        .mix(lit_face(&theme, enabled, on, warm, true), state.hover_t)
}

fn lit_face(theme: &Theme, enabled: bool, on: bool, warm: bool, hovered: bool) -> Face {
    if !enabled {
        return Face {
            fill: theme.surface.control,
            border: theme.border.control,
            text: theme.text.disabled,
            mark: theme.text.disabled,
        };
    }
    let (fill, border, mark) = if on && warm {
        (
            if hovered {
                draw::lighten(theme.warm_fill)
            } else {
                theme.warm_fill
            },
            theme.emphasis,
            theme.emphasis,
        )
    } else if on {
        (
            if hovered {
                draw::lighten(theme.accent.bg)
            } else {
                theme.accent.bg
            },
            theme.accent.base,
            theme.accent.base,
        )
    } else if hovered {
        (
            theme.surface.hover,
            theme.border.control,
            theme.text.primary,
        )
    } else {
        (
            theme.surface.control,
            theme.border.control,
            theme.text.primary,
        )
    };
    Face {
        fill,
        border,
        text: theme.text.primary,
        mark,
    }
}

/// Colours under the pointer's fade.
pub(crate) fn variant_state(
    variant: Variant,
    tone: Option<Tone>,
    enabled: bool,
    lit: Lit,
    state: &draw::State,
) -> Face {
    let theme = state.response.theme();
    variant_face(&theme, variant, tone, enabled, lit, false).mix(
        variant_face(&theme, variant, tone, enabled, lit, true),
        state.hover_t,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonIntent {
    Press,
}

/// A labelled button, with an optional icon and key cap.
#[derive(Clone, Copy, Debug)]
pub struct Button<'a> {
    label: &'a str,
    variant: Variant,
    tone: Option<Tone>,
    size: Size,
    width: Width,
    key: Option<&'a str>,
    key_first: bool,
    icon: Option<Icon>,
    lit: Lit,
    enabled: bool,
    tip: Option<&'a str>,
    why: Option<&'a str>,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: Variant::Secondary,
            tone: None,
            size: Size::Md,
            width: Width::Fit,
            key: None,
            key_first: false,
            icon: None,
            lit: Lit::default(),
            enabled: true,
            tip: None,
            why: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Recolours a [`Variant::Default`] button (green, yellow); the other variants ignore it.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: Width) -> Self {
        self.width = width;
        self
    }

    /// A keyboard hint on a cap at the right edge.
    pub fn key(mut self, key: &'a str) -> Self {
        self.key = Some(key);
        self
    }

    /// The keyboard hint sits before the label, for a row of buttons that the keys tell apart.
    pub fn key_first(mut self, key: &'a str) -> Self {
        self.key = Some(key);
        self.key_first = true;
        self
    }

    /// Lit warm (yellow tint), for what is on air. Implies [`Button::on`].
    pub fn warm(mut self, warm: bool) -> Self {
        self.lit.warm = warm;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Lit (soft blue). Only a neutral variant changes with it; the solid ones are already coloured.
    pub fn on(mut self, on: bool) -> Self {
        self.lit.on = on;
        self
    }

    /// A button dimmed with `enabled(false)` says why with [`Button::why`].
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// What the button does, in one line, under the pointer.
    pub fn tip(mut self, tip: &'a str) -> Self {
        self.tip = Some(tip);
        self
    }

    /// Why the button is dimmed. Shown only while it is, by pointer and by keyboard focus.
    pub fn why(mut self, why: &'a str) -> Self {
        self.why = Some(why);
        self
    }

    fn font(&self, metrics: Metrics) -> egui::FontId {
        if self.variant.parts(self.tone).0 == Tone::Emphasis {
            metrics.strong(self.size.font())
        } else {
            metrics.font(self.size.font())
        }
    }

    /// Width in points. State and tone leave it alone; the label only matters to [`Width::Fit`].
    fn width_in(&self, ui: &egui::Ui, metrics: Metrics) -> f32 {
        match self.width {
            Width::Fixed(design) => metrics.px(design),
            Width::Fill => draw::width_of(ui),
            Width::Fit => {
                let text = ui
                    .painter()
                    .layout_no_wrap(self.label.to_owned(), self.font(metrics), Color32::WHITE)
                    .size()
                    .x;
                let mut width = text + metrics.px(space::MD) * 2.0;
                if self.icon.is_some() {
                    width += icon_size(metrics) + metrics.px(space::SM);
                }
                if let Some(key) = self.key {
                    width += metrics.px(cap_w(key)) + metrics.px(space::SM);
                }
                width.ceil()
            }
        }
    }

    /// Width in points this button would take in `ui`.
    pub fn fit_width(&self, ui: &egui::Ui, metrics: Metrics) -> f32 {
        self.width_in(ui, metrics)
    }

    pub fn show(
        self,
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl Hash + Debug,
    ) -> Response<ButtonIntent> {
        draw::in_id(ui, id, |ui| {
            let width = self.width_in(ui, metrics);
            let box_size = Vec2::new(width, metrics.px(self.size.height()));
            let tip = if self.enabled { self.tip } else { self.why };
            let (rect, state) =
                draw::allocate_explained(ui, box_size, self.enabled, self.label, tip);
            let colors = variant_state(self.variant, self.tone, self.enabled, self.lit, &state);
            let corner = metrics.radius(radius::MD);
            draw::paint_state(ui, metrics, rect, corner, &colors, &state);
            let mut text = rect.shrink2(Vec2::new(metrics.px(space::MD), metrics.space(space::XS)));
            if let Some(key) = self.key {
                let key_w = metrics.px(cap_w(key));
                let key_h = metrics.px(size::ICON);
                let left = if self.key_first {
                    text.left()
                } else {
                    text.right() - key_w
                };
                let cap = Rect::from_min_size(
                    Pos2::new(left, rect.center().y - key_h * 0.5),
                    Vec2::new(key_w, key_h),
                );
                draw::paint_control(
                    ui,
                    cap,
                    metrics.radius(radius::SM),
                    ui.theme().surface.keycap_press,
                    colors.border,
                );
                draw::paint_text(
                    ui,
                    cap,
                    key,
                    metrics.font(TextRole::Key),
                    colors.mark,
                    Align2::CENTER_CENTER,
                );
                if self.key_first {
                    text.min.x += key_w + metrics.px(space::SM);
                } else {
                    text.max.x -= key_w + metrics.px(space::SM);
                }
            }
            if let Some(icon) = self.icon {
                let edge = icon_size(metrics);
                let cell = Rect::from_min_size(
                    Pos2::new(text.left(), rect.center().y - edge * 0.5),
                    Vec2::splat(edge),
                );
                paint_icon(ui, cell, icon, metrics, colors.text);
                text.min.x += edge + metrics.px(space::SM);
            }
            draw::paint_text(
                ui,
                text,
                self.label,
                self.font(metrics),
                colors.text,
                Align2::CENTER_CENTER,
            );
            Response {
                rect,
                intent: press(&state),
            }
        })
    }
}

fn press(state: &draw::State) -> Option<ButtonIntent> {
    match state.click() {
        ClickKind::None => None,
        ClickKind::Single | ClickKind::Double => Some(ButtonIntent::Press),
    }
}

/// A square button that is only an icon. `tip` is its accessibility label and its tooltip.
#[derive(Clone, Copy, Debug)]
pub struct IconButton<'a> {
    icon: Icon,
    tip: &'a str,
    variant: Variant,
    tone: Option<Tone>,
    size: Size,
    lit: Lit,
    enabled: bool,
    why: Option<&'a str>,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: Icon, tip: &'a str) -> Self {
        Self {
            icon,
            tip,
            variant: Variant::Secondary,
            tone: None,
            size: Size::Md,
            lit: Lit::default(),
            enabled: true,
            why: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Recolours a [`Variant::Default`] button; the other variants ignore it.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.lit.on = on;
        self
    }

    /// Lit warm (yellow tint). Implies [`IconButton::on`].
    pub fn warm(mut self, warm: bool) -> Self {
        self.lit.warm = warm;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Why the button is dimmed. Shown in place of the tip while it is.
    pub fn why(mut self, why: &'a str) -> Self {
        self.why = Some(why);
        self
    }

    pub fn show(
        self,
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl Hash + Debug,
    ) -> Response<ButtonIntent> {
        self.show_focus(ui, metrics, id).0
    }

    /// [`Self::show`] that also says whether the button has the keyboard focus, for a caller
    /// whose hover-only controls stay on screen while one of them is focused.
    pub fn show_focus(
        self,
        ui: &mut egui::Ui,
        metrics: Metrics,
        id: impl Hash + Debug,
    ) -> (Response<ButtonIntent>, bool) {
        draw::in_id(ui, id, |ui| {
            let side = metrics.px(self.size.height());
            let why = self.why.filter(|_| !self.enabled);
            let (rect, state) =
                draw::allocate_explained(ui, Vec2::splat(side), self.enabled, self.tip, why);
            let colors = variant_state(self.variant, self.tone, self.enabled, self.lit, &state);
            draw::paint_state(
                ui,
                metrics,
                rect,
                metrics.radius(radius::MD),
                &colors,
                &state,
            );
            paint_icon(ui, rect, self.icon, metrics, colors.text);
            if self.enabled {
                super::TooltipExt::tooltip(state.response.clone(), self.tip);
            }
            let response = Response {
                rect,
                intent: press(&state),
            };
            (response, state.focused)
        })
    }
}
