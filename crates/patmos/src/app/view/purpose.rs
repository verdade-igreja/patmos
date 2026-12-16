//! What a button is for, and the generic variant that wears it.
//!
//! The kit offers variants (Default, Secondary, Outline, Ghost, Destructive) and no actions.
//! This is the app's one mapping from an action to a variant, so the colour rules live in one
//! place: red is only [`Purpose::Close`] and [`Purpose::Delete`] (delete, remove, stop on air);
//! cancel and "keep editing" are [`Purpose::Plain`].

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui;

use patmos_kit::{
    self, Button, ButtonIntent, IconButton, MenuEntry, Metrics, Response, Size, Tone, Variant,
    Width,
};

/// Width of the "Fechar" button at scale 1.
pub(crate) const CLOSE_W: f32 = patmos_kit::NARROW_W;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// A plain control: edit, cancel, move.
    Plain,
    /// Save, create from a form, publish, start.
    Save,
    /// Add something new.
    Add,
    /// Delete, remove, stop on air.
    Delete,
    /// Leave a window.
    Close,
}

impl Purpose {
    /// The variant, and the tone that recolours a default one.
    pub(crate) const fn style(self) -> (Variant, Option<Tone>) {
        match self {
            Self::Plain => (Variant::Secondary, None),
            Self::Save => (Variant::Default, Some(Tone::Positive)),
            Self::Add => (Variant::Default, Some(Tone::Emphasis)),
            Self::Delete | Self::Close => (Variant::Destructive, None),
        }
    }
}

/// `.purpose(..)` on the kit's buttons.
pub(crate) trait PurposeExt: Sized {
    fn purpose(self, purpose: Purpose) -> Self;
}

impl PurposeExt for Button<'_> {
    fn purpose(self, purpose: Purpose) -> Self {
        let (variant, tone) = purpose.style();
        let button = self.variant(variant);
        match tone {
            Some(tone) => button.tone(tone),
            None => button,
        }
    }
}

impl PurposeExt for IconButton<'_> {
    fn purpose(self, purpose: Purpose) -> Self {
        let (variant, tone) = purpose.style();
        let button = self.variant(variant);
        match tone {
            Some(tone) => button.tone(tone),
            None => button,
        }
    }
}

/// A menu entry has no variant: only its label turns red, for the same two purposes.
impl PurposeExt for MenuEntry<'_, '_> {
    fn purpose(self, purpose: Purpose) -> Self {
        self.danger(purpose.style().0 == Variant::Destructive)
    }
}

/// The one way to leave a window: red, [`CLOSE_W`] wide, short enough to sit inside a title row
/// with padding above and below.
pub(crate) fn close_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    label: &str,
) -> Response<ButtonIntent> {
    Button::new(label)
        .purpose(Purpose::Close)
        .size(Size::Sm)
        .width(Width::Fixed(CLOSE_W))
        .show(ui, metrics, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Red means close or delete, and nothing else: the one place the rule is enforced.
    #[test]
    fn only_close_and_delete_are_red() {
        for purpose in [
            Purpose::Plain,
            Purpose::Save,
            Purpose::Add,
            Purpose::Delete,
            Purpose::Close,
        ] {
            assert_eq!(
                purpose.style().0 == Variant::Destructive,
                matches!(purpose, Purpose::Delete | Purpose::Close),
                "{purpose:?}"
            );
        }
    }

    /// The mapping keeps every colour the app had: green save, yellow add, plain neutral.
    #[test]
    fn purposes_keep_their_old_colours() {
        assert_eq!(
            Purpose::Save.style(),
            (Variant::Default, Some(Tone::Positive))
        );
        assert_eq!(
            Purpose::Add.style(),
            (Variant::Default, Some(Tone::Emphasis))
        );
        assert_eq!(Purpose::Plain.style(), (Variant::Secondary, None));
    }
}
