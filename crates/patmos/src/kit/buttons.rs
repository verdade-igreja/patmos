//! The button family: [`Button`], [`IconButton`] and [`close_button`].
//!
//! A button's rectangle comes from its size and width alone, never from its tone, label or
//! state (the Still rule): idle, on, disabled and a long label share one rectangle. The
//! label is ellipsized, only colours change with the pointer. Every tone's colours come from
//! [`tone_face`], the one place a button picks its fill, border and text.
//!
//! Red belongs to [`Tone::Close`] (the Close button) and [`Tone::Danger`] (delete, remove,
//! stop on air). Cancel is neutral.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind, Face};
use super::icon::{icon_size, paint_icon};
use super::tokens::{self, TextRole, radius, size, space};
use super::{Icon, Metrics, Response};

pub const KEY_W: f32 = 22.0;
pub const BUTTON_W: f32 = 120.0;
pub const CLOSE_W: f32 = 72.0;

/// What a button is for, and so what colour it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// The default: a plain control.
    Neutral,
    /// Solid blue: the one chosen among several.
    Accent,
    /// Soft blue: lit, open or on.
    Live,
    /// Warm yellow tint: lit while something is on air.
    Warm,
    /// Solid green.
    Save,
    /// Solid yellow, semibold.
    Add,
    /// Solid red: delete, remove, stop on air.
    Danger,
    /// Solid red: leave a window. Only for [`close_button`].
    Close,
}

impl Tone {
    pub const ALL: [Self; 8] = [
        Self::Neutral,
        Self::Accent,
        Self::Live,
        Self::Warm,
        Self::Save,
        Self::Add,
        Self::Danger,
        Self::Close,
    ];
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

/// The colours of `tone`. `on` lights a neutral button; `hovered` is the pointer's end of the fade.
pub(crate) fn tone_face(tone: Tone, enabled: bool, on: bool, hovered: bool) -> Face {
    let solid = |rest: Color32, hover: Color32, border: Color32, text: Color32| Face {
        fill: if hovered { hover } else { rest },
        border,
        text,
        mark: text,
    };
    // A solid whose border is its own fill.
    let flat = |rest: Color32, hover: Color32, text: Color32| {
        let fill = if hovered { hover } else { rest };
        Face {
            fill,
            border: fill,
            text,
            mark: text,
        }
    };
    if !enabled {
        return lit_face(false, false, false, false);
    }
    match tone {
        Tone::Neutral => lit_face(true, on, false, hovered),
        Tone::Live => lit_face(true, true, false, hovered),
        Tone::Warm => lit_face(true, true, true, hovered),
        Tone::Accent => solid(
            ui.theme().tones.accent.fill,
            ui.theme().tones.accent.hover,
            ui.theme().tones.accent.border(),
            ui.theme().tones.accent.text,
        ),
        Tone::Save => solid(
            ui.theme().tones.positive.fill,
            ui.theme().tones.positive.hover,
            ui.theme().tones.positive.border(),
            ui.theme().tones.positive.text,
        ),
        Tone::Add => flat(ui.theme().tones.emphasis.fill, ui.theme().tones.emphasis.hover, ui.theme().tones.emphasis.text),
        Tone::Danger => flat(
            ui.theme().tones.danger.fill,
            ui.theme().tones.danger.hover,
            ui.theme().tones.danger.text,
        ),
        Tone::Close => flat(
            ui.theme().tones.close.fill,
            ui.theme().tones.close.hover,
            ui.theme().tones.close.text,
        ),
    }
}

/// The face of a control under the pointer's fade: only colours change with state.
pub(crate) fn lit_state(enabled: bool, on: bool, warm: bool, state: &draw::State) -> Face {
    lit_face(enabled, on, warm, false).mix(lit_face(enabled, on, warm, true), state.hover_t)
}

fn lit_face(enabled: bool, on: bool, warm: bool, hovered: bool) -> Face {
    if !enabled {
        return Face {
            fill: ui.theme().surface.control,
            border: ui.theme().border.control,
            text: ui.theme().text.disabled,
            mark: ui.theme().text.disabled,
        };
    }
    let (fill, border, mark) = if on && warm {
        (
            if hovered {
                draw::lighten(ui.theme().warm_fill)
            } else {
                ui.theme().warm_fill
            },
            ui.theme().emphasis,
            ui.theme().emphasis,
        )
    } else if on {
        (
            if hovered {
                draw::lighten(ui.theme().accent.bg)
            } else {
                ui.theme().accent.bg
            },
            ui.theme().accent.base,
            ui.theme().accent.base,
        )
    } else if hovered {
        (
            ui.theme().surface.hover,
            ui.theme().border.control,
            ui.theme().text.primary,
        )
    } else {
        (
            ui.theme().surface.control,
            ui.theme().border.control,
            ui.theme().text.primary,
        )
    };
    Face {
        fill,
        border,
        text: ui.theme().text.primary,
        mark,
    }
}

/// Colours under the pointer's fade.
pub(crate) fn tone_state(tone: Tone, enabled: bool, on: bool, state: &draw::State) -> Face {
    tone_face(tone, enabled, on, false).mix(tone_face(tone, enabled, on, true), state.hover_t)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonIntent {
    Press,
}

/// A labelled button, with an optional icon and key cap.
#[derive(Clone, Copy, Debug)]
pub struct Button<'a> {
    label: &'a str,
    tone: Tone,
    size: Size,
    width: Width,
    key: Option<&'a str>,
    icon: Option<Icon>,
    on: bool,
    enabled: bool,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            tone: Tone::Neutral,
            size: Size::Md,
            width: Width::Fit,
            key: None,
            icon: None,
            on: false,
            enabled: true,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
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

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Lit. Only a neutral button changes with it; the other tones are already coloured.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn font(&self, metrics: Metrics) -> egui::FontId {
        if self.tone == Tone::Add {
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
                if self.key.is_some() {
                    width += metrics.px(KEY_W) + metrics.px(space::SM);
                }
                width.ceil()
            }
        }
    }

    /// Width in points this button would take in `ui`.
    pub(crate) fn fit_width(&self, ui: &egui::Ui, metrics: Metrics) -> f32 {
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
            let (rect, state) = draw::allocate_interact(ui, box_size, self.enabled, self.label);
            let colors = tone_state(self.tone, self.enabled, self.on, &state);
            let corner = metrics.radius(radius::MD);
            draw::paint_state(ui, metrics, rect, corner, &colors, &state);
            let mut text = rect.shrink2(Vec2::new(metrics.px(space::MD), metrics.space(space::XS)));
            if let Some(key) = self.key {
                let key_w = metrics.px(KEY_W);
                let key_h = metrics.px(size::ICON);
                let cap = Rect::from_min_size(
                    Pos2::new(text.right() - key_w, rect.center().y - key_h * 0.5),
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
                text.max.x -= key_w + metrics.px(space::SM);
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
    tone: Tone,
    size: Size,
    on: bool,
    enabled: bool,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: Icon, tip: &'a str) -> Self {
        Self {
            icon,
            tip,
            tone: Tone::Neutral,
            size: Size::Md,
            on: false,
            enabled: true,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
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
            let (rect, state) =
                draw::allocate_interact(ui, Vec2::splat(side), self.enabled, self.tip);
            let colors = tone_state(self.tone, self.enabled, self.on, &state);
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
                state.response.clone().on_hover_text(self.tip);
            }
            let response = Response {
                rect,
                intent: press(&state),
            };
            (response, state.focused)
        })
    }
}

/// The one way to leave a window: solid red, [`CLOSE_W`] wide, the height of a medium button.
pub fn close_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    label: &str,
) -> Response<ButtonIntent> {
    Button::new(label)
        .tone(Tone::Close)
        .width(Width::Fixed(CLOSE_W))
        .show(ui, metrics, id)
}
