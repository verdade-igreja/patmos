//! Look of the operator window, after the "Patmos output sample" design: the sample
//! song with its arrangement.
//!
//! Colours, fonts and [`apply_style`] live in [`crate::kit`] and are re-exported here.
//! The output window still draws slides with [`slide_font`].

use crate::kit::ThemeExt;
use patmos_core::Section;
#[cfg(test)]
use patmos_core::{Song, Step};

use crate::i18n::Tr;

pub use crate::kit::{ui.theme().accent.base, apply_style, bold, slide_font};

/// Title of [`sample_song`]. Tests use it; the operator window no longer starts on this song.
#[cfg(test)]
pub const SONG_TITLE: &str = "Ilha de visões";

/// The sample song: sections V1, C, V2 and P, sung as V1 C V2 C P C.
///
/// Lines are untagged, so [`patmos_core::DEFAULT_MAX_LINES`] splits each section into the same
/// slides the sample used to list by hand. Kept for the graph tests.
#[cfg(test)]
pub fn sample_song() -> Song {
    Song {
        title: SONG_TITLE.to_owned(),
        sections: vec![
            Section {
                label: "V1".to_owned(),
                name: "Verso 1".to_owned(),
                lines: lyric(&[
                    "Quando a noite cai",
                    "tua luz me guia",
                    "Sobre o mar e o vento",
                    "a tua voz me chama",
                ]),
            },
            Section {
                label: "C".to_owned(),
                name: "Refrão".to_owned(),
                lines: lyric(&[
                    "Ilha de visões",
                    "céu aberto sobre mim",
                    "Tudo novo se fará",
                    "Tudo novo se fará",
                ]),
            },
            Section {
                label: "V2".to_owned(),
                name: "Verso 2".to_owned(),
                lines: lyric(&["Eu vejo além do horizonte", "um novo dia vem"]),
            },
            Section {
                label: "P".to_owned(),
                name: "Ponte".to_owned(),
                lines: lyric(&["Amém, amém", "amém"]),
            },
        ],
        arrangement: vec![
            Step::Section(0),
            Step::Section(1),
            Step::Section(2),
            Step::Section(1),
            Step::Section(3),
            Step::Section(1),
        ],
        ..Song::default()
    }
}

#[cfg(test)]
fn lyric(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

/// Name shown for a section. An empty name is Fluent `section-default-name`
/// ("Seção {n}" / "Section {n}", n = index + 1). A name that was set is shown as written.
pub fn section_name(tr: &Tr, index: usize, section: &Section) -> String {
    if section.name.is_empty() {
        tr.t_args("section-default-name", &[("n", (index + 1).to_string())])
    } else {
        section.name.clone()
    }
}

/// Chip text for an instrumental step. The glyph is the same in every language.
pub const INSTRUMENTAL_CHIP: &str = "♪";

#[cfg(test)]
mod tests {
    use eframe::egui;
    use patmos_core::{DEFAULT_MAX_LINES, rows};

    use super::*;
    use ui.theme().accent.bg;

    #[test]
    fn sliders_use_a_visible_rail_and_a_trailing_fill() {
        let ctx = egui::Context::default();
        apply_style(&ctx);
        let visuals = ctx.global_style().visuals.clone();
        assert!(visuals.slider_trailing_fill);
        assert_eq!(
            visuals.widgets.inactive.bg_fill,
            ui.theme().border.control
        );
        assert_eq!(visuals.selection.bg_fill, ui.theme().accent.bg);
        assert!(!ctx.options(|options| options.zoom_with_keyboard));
    }

    #[test]
    fn sample_song_is_ilha_de_visoes() {
        let song = sample_song();
        assert_eq!(song.title, SONG_TITLE);
        assert!(song.validate().is_ok());
        assert_eq!(
            song.sections
                .iter()
                .map(|section| (section.label.as_str(), section.name.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("V1", "Verso 1"),
                ("C", "Refrão"),
                ("V2", "Verso 2"),
                ("P", "Ponte"),
            ]
        );
        assert_eq!(
            song.arrangement,
            vec![
                Step::Section(0),
                Step::Section(1),
                Step::Section(2),
                Step::Section(1),
                Step::Section(3),
                Step::Section(1),
            ]
        );
        let played = rows(&song, &song.arrangement, DEFAULT_MAX_LINES);
        assert_eq!(played.len(), 2 + 2 + 1 + 2 + 1 + 2);
        assert_eq!(played[0].text, "Quando a noite cai\ntua luz me guia");
        assert!(played[0].first_of_step && !played[1].first_of_step);
        assert_eq!(played[4].text, "Eu vejo além do horizonte\num novo dia vem");
        assert_eq!(played[7].text, "Amém, amém\namém");
        assert_eq!(played.last().map(|row| row.step), Some(5));
        assert_eq!(played.last().and_then(|row| row.section), Some(1));
    }

    #[test]
    fn empty_section_name_uses_the_fluent_default() {
        use crate::i18n::Tr;

        let section = Section {
            label: "1".to_owned(),
            name: String::new(),
            lines: vec!["linha".to_owned()],
        };
        let named = Section {
            name: "Refrão".to_owned(),
            ..section.clone()
        };
        assert_eq!(section_name(&Tr::new("pt-BR"), 0, &section), "Seção 1");
        assert_eq!(section_name(&Tr::new("en"), 1, &section), "Section 2");
        assert_eq!(section_name(&Tr::new("en"), 0, &named), "Refrão");
    }
}
