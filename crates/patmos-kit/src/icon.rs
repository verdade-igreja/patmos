//! Icons: Phosphor Regular (MIT) as its own font family, one enum of the glyphs the interface uses.
//!
//! The family is `icons` and nothing falls back to it, so a stray private-use character in a
//! label never turns into an icon. Draw one with [`paint_icon`].

use egui::{self, Align2, Color32, FontFamily, FontId, Rect};

use super::fonts::ICONS;
use super::metrics::Metrics;
use super::tokens::size;

/// A glyph of the icon font. Names follow Phosphor's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Close,
    Check,
    CaretDown,
    CaretUp,
    CaretLeft,
    CaretRight,
    Plus,
    Minus,
    Trash,
    Pencil,
    Search,
    Gear,
    Play,
    Pause,
    Stop,
    Warning,
    Info,
    CheckCircle,
    CloseCircle,
    ArrowUp,
    ArrowDown,
    Dots,
    List,
    Copy,
    FolderOpen,
    Undo,
    TextBold,
    TextItalic,
    Star,
    Lock,
    LockOpen,
    FolderPlus,
    FloppyDisk,
    ArrowClockwise,
    ListChecks,
    ArrowsOut,
    ArrowsIn,
    PushPin,
    PictureInPicture,
    MusicNote,
    Image,
    Power,
    Megaphone,
    Waves,
    SquaresFour,
    Rows,
    Sliders,
    Shuffle,
    FilmStrip,
    Export,
}

impl Icon {
    pub const ALL: [Self; 50] = [
        Self::Close,
        Self::Check,
        Self::CaretDown,
        Self::CaretUp,
        Self::CaretLeft,
        Self::CaretRight,
        Self::Plus,
        Self::Minus,
        Self::Trash,
        Self::Pencil,
        Self::Search,
        Self::Gear,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Warning,
        Self::Info,
        Self::CheckCircle,
        Self::CloseCircle,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::Dots,
        Self::List,
        Self::Copy,
        Self::FolderOpen,
        Self::Undo,
        Self::TextBold,
        Self::TextItalic,
        Self::Star,
        Self::Lock,
        Self::LockOpen,
        Self::FolderPlus,
        Self::FloppyDisk,
        Self::ArrowClockwise,
        Self::ListChecks,
        Self::ArrowsOut,
        Self::ArrowsIn,
        Self::PushPin,
        Self::PictureInPicture,
        Self::MusicNote,
        Self::Image,
        Self::Power,
        Self::Megaphone,
        Self::Waves,
        Self::SquaresFour,
        Self::Rows,
        Self::Sliders,
        Self::Shuffle,
        Self::FilmStrip,
        Self::Export,
    ];

    /// The icon's codepoint in the Phosphor font.
    pub const fn glyph(self) -> char {
        match self {
            Self::Close => '\u{e4f6}',
            Self::Check => '\u{e182}',
            Self::CaretDown => '\u{e136}',
            Self::CaretUp => '\u{e13c}',
            Self::CaretLeft => '\u{e138}',
            Self::CaretRight => '\u{e13a}',
            Self::Plus => '\u{e3d4}',
            Self::Minus => '\u{e32a}',
            Self::Trash => '\u{e4a6}',
            Self::Pencil => '\u{e3b4}',
            Self::Search => '\u{e30c}',
            Self::Gear => '\u{e270}',
            Self::Play => '\u{e3d0}',
            Self::Pause => '\u{e39e}',
            Self::Stop => '\u{e46c}',
            Self::Warning => '\u{e4e0}',
            Self::Info => '\u{e2ce}',
            Self::CheckCircle => '\u{e184}',
            Self::CloseCircle => '\u{e4f8}',
            Self::ArrowUp => '\u{e08e}',
            Self::ArrowDown => '\u{e03e}',
            Self::Dots => '\u{e1fe}',
            Self::List => '\u{e2f0}',
            Self::Copy => '\u{e1ca}',
            Self::FolderOpen => '\u{e256}',
            Self::Undo => '\u{e038}',
            Self::TextBold => '\u{e5be}',
            Self::TextItalic => '\u{e5c0}',
            Self::Star => '\u{e46a}',
            Self::Lock => '\u{e2fa}',
            Self::LockOpen => '\u{e306}',
            Self::FolderPlus => '\u{e258}',
            Self::FloppyDisk => '\u{e248}',
            Self::ArrowClockwise => '\u{e094}',
            Self::ListChecks => '\u{eadc}',
            Self::ArrowsOut => '\u{e0a2}',
            Self::ArrowsIn => '\u{e0a0}',
            Self::PushPin => '\u{e3e2}',
            Self::PictureInPicture => '\u{e64c}',
            Self::MusicNote => '\u{e33c}',
            Self::Image => '\u{e2ca}',
            Self::Power => '\u{e3da}',
            Self::Megaphone => '\u{e324}',
            Self::Waves => '\u{e6de}',
            Self::SquaresFour => '\u{e464}',
            Self::Rows => '\u{e5a2}',
            Self::Sliders => '\u{e434}',
            Self::Shuffle => '\u{e422}',
            Self::FilmStrip => '\u{e792}',
            Self::Export => '\u{e4c0}',
        }
    }

    /// Name shown under the icon in the gallery.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Check => "check",
            Self::CaretDown => "caret-down",
            Self::CaretUp => "caret-up",
            Self::CaretLeft => "caret-left",
            Self::CaretRight => "caret-right",
            Self::Plus => "plus",
            Self::Minus => "minus",
            Self::Trash => "trash",
            Self::Pencil => "pencil",
            Self::Search => "search",
            Self::Gear => "gear",
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Stop => "stop",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::CheckCircle => "check-circle",
            Self::CloseCircle => "close-circle",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::Dots => "dots",
            Self::List => "list",
            Self::Copy => "copy",
            Self::FolderOpen => "folder-open",
            Self::Undo => "undo",
            Self::TextBold => "text-bold",
            Self::TextItalic => "text-italic",
            Self::Star => "star",
            Self::Lock => "lock",
            Self::LockOpen => "lock-open",
            Self::FolderPlus => "folder-plus",
            Self::FloppyDisk => "floppy-disk",
            Self::ArrowClockwise => "arrow-clockwise",
            Self::ListChecks => "list-checks",
            Self::ArrowsOut => "arrows-out",
            Self::ArrowsIn => "arrows-in",
            Self::PushPin => "push-pin",
            Self::PictureInPicture => "picture-in-picture",
            Self::MusicNote => "music-note",
            Self::Image => "image",
            Self::Power => "power",
            Self::Megaphone => "megaphone",
            Self::Waves => "waves",
            Self::SquaresFour => "squares-four",
            Self::Rows => "rows",
            Self::Sliders => "sliders-horizontal",
            Self::Shuffle => "shuffle",
            Self::FilmStrip => "film-strip",
            Self::Export => "export",
        }
    }
}

/// Edge of an icon at this scale: [`size::ICON`] scaled, never under [`size::ICON_SM`].
pub fn icon_size(metrics: Metrics) -> f32 {
    metrics.px(size::ICON).max(size::ICON_SM)
}

/// The icon font at a size in points.
pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(ICONS.into()))
}

/// Paints `icon` centred in `rect`. Needs [`super::apply_style`] to have run on the context.
pub fn paint_icon(ui: &egui::Ui, rect: Rect, icon: Icon, metrics: Metrics, color: Color32) {
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon.glyph(),
        icon_font(icon_size(metrics)),
        color,
    );
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::super::apply_style;
    use super::*;

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        apply_style(&ctx);
        // The fonts installed by the first frame take effect on the next.
        for _ in 0..2 {
            ctx.run_ui(egui::RawInput::default(), |_| {})
                .drop_without_applying_deltas();
        }
        ctx
    }

    #[test]
    fn every_icon_is_a_distinct_glyph_the_font_draws() {
        let ctx = context();
        let font = icon_font(size::ICON);
        let mut seen = HashSet::new();
        for icon in Icon::ALL {
            assert!(seen.insert(icon.glyph()), "{icon:?} repeats a codepoint");
            let (has, width) = ctx.fonts_mut(|f| {
                (
                    f.has_glyph(&font, icon.glyph()),
                    f.glyph_width(&font, icon.glyph()),
                )
            });
            assert!(
                has,
                "{icon:?} U+{:04X} is not in the icon font",
                icon.glyph() as u32
            );
            assert!(width > 0.0, "{icon:?} has no advance");
        }
    }

    #[test]
    fn all_lists_every_variant_once() {
        let names: HashSet<_> = Icon::ALL.iter().map(|i| i.name()).collect();
        assert_eq!(names.len(), Icon::ALL.len());
    }

    #[test]
    fn icons_are_their_own_family_and_no_text_family_falls_back_to_them() {
        let fonts = super::super::fonts::Fonts::bundled().definitions();
        let icons = FontFamily::Name(ICONS.into());
        assert_eq!(fonts.families[&icons], vec![ICONS.to_owned()]);
        for (family, list) in &fonts.families {
            if *family != icons {
                assert!(
                    !list.iter().any(|f| f == ICONS),
                    "{family:?} falls back to the icons"
                );
            }
        }
    }

    #[test]
    fn icons_scale_but_stay_legible() {
        assert_eq!(icon_size(Metrics::new(1.0)), size::ICON);
        assert_eq!(icon_size(Metrics::new(0.75)), size::ICON_SM);
    }
}
