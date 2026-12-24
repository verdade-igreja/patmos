//! The colours the Fundo animado page offers as swatches, and the recipe helpers they use.
//!
//! A swatch is a ready colour, so a volunteer never types a hex code. "Outra…" on the page
//! still takes any colour. The light colours carry a word each: a variation is named
//! "<look> · <word>".

use crate::recipe::{Recipe, parse_hex};

/// A colour on offer: "#rrggbb", and its word in Portuguese and in English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub hex: &'static str,
    pub pt: &'static str,
    pub en: &'static str,
}

const fn swatch(hex: &'static str, pt: &'static str, en: &'static str) -> Swatch {
    Swatch { hex, pt, en }
}

/// The background colours, all dark so the lyric line reads on them.
pub const FIELDS: [Swatch; 7] = [
    swatch("#05081a", "marinho", "navy"),
    swatch("#021018", "mar", "sea"),
    swatch("#031014", "petróleo", "teal"),
    swatch("#0d0718", "ameixa", "plum"),
    swatch("#140604", "brasa", "ember"),
    swatch("#140f04", "trigo", "wheat"),
    swatch("#0c0c0c", "grafite", "graphite"),
];

/// The light colours: the look's first accent.
pub const LIGHTS: [Swatch; 7] = [
    swatch("#3b6cff", "azul", "blue"),
    swatch("#2fd0c8", "turquesa", "turquoise"),
    swatch("#4ad08a", "verde", "green"),
    swatch("#8a4dff", "roxo", "purple"),
    swatch("#ff7a2f", "laranja", "orange"),
    swatch("#e0b84a", "dourado", "gold"),
    swatch("#dcdce6", "branco", "white"),
];

/// One colour scheme: four colours and a name. Applying one changes the four colours only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub pt: &'static str,
    pub en: &'static str,
    /// [background, accent1, accent2, accent3]
    pub colors: [&'static str; 4],
}

const fn palette(pt: &'static str, en: &'static str, colors: [&'static str; 4]) -> Palette {
    Palette { pt, en, colors }
}

/// The 16 colour schemes. church-backdrop's `PALETTES`, with pt-BR and English names.
pub const PALETTES: &[Palette] = &[
    palette(
        "Arte completa",
        "Full art",
        ["#001b37", "#1d5f8a", "#74c4dc", "#ec9c6c"],
    ),
    palette(
        "Marinho e gelo",
        "Navy & Ice",
        ["#001b37", "#1d5f8a", "#74c4dc", "#dcd4d4"],
    ),
    palette(
        "Marinho e pôr do sol",
        "Navy & Sunset",
        ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"],
    ),
    palette(
        "Névoa",
        "Mist",
        ["#043454", "#74949c", "#dcd4d4", "#74c4dc"],
    ),
    palette(
        "Ouro do amanhecer",
        "Sunrise Gold",
        ["#2a0f1e", "#ff9f43", "#ffd36e", "#ff6f61"],
    ),
    palette(
        "Dia de sol",
        "Sunny Day",
        ["#0b2a5b", "#ffc93c", "#ffe9a8", "#4fc3f7"],
    ),
    palette(
        "Prado",
        "Spring Meadow",
        ["#06301f", "#7bd88f", "#d9f99d", "#fde68a"],
    ),
    palette(
        "Recife",
        "Coral Reef",
        ["#0a2a43", "#ff7f6e", "#ffb88c", "#2ec4b6"],
    ),
    palette(
        "Flor de pêssego",
        "Peach Blossom",
        ["#3a1030", "#ff9aa2", "#ffd1a9", "#ffe9c7"],
    ),
    palette(
        "Tropical",
        "Tropical",
        ["#002b36", "#00d2a8", "#ffd23f", "#ff6b6b"],
    ),
    palette(
        "Celebração",
        "Celebration",
        ["#1a0b3d", "#ff4fa3", "#ffcf3f", "#3ec9ff"],
    ),
    palette(
        "Céu azul",
        "Sky Blue",
        ["#0a3d8f", "#5ec8ff", "#cfeeff", "#ffe27a"],
    ),
    palette(
        "Lavanda",
        "Lavender Joy",
        ["#1c1247", "#b794f6", "#f9a8d4", "#fde68a"],
    ),
    palette(
        "Menta",
        "Fresh Mint",
        ["#053b3f", "#5eead4", "#a7f3d0", "#fef3c7"],
    ),
    palette(
        "Brilho quente",
        "Warm Glow",
        ["#3b1305", "#ff8a3d", "#ffc15e", "#fff1c1"],
    ),
    palette(
        "Ouro real",
        "Royal Gold",
        ["#0d1033", "#4a5be0", "#ffd166", "#fff3c4"],
    ),
];

/// Which of `swatches` is `hex`, ignoring case.
pub fn position(swatches: &[Swatch], hex: &str) -> Option<usize> {
    swatches
        .iter()
        .position(|swatch| swatch.hex.eq_ignore_ascii_case(hex.trim()))
}

/// The light swatch nearest to `hex`, for a colour typed under "Outra…".
pub fn nearest_light(hex: &str) -> &'static Swatch {
    let Some(target) = parse_hex(hex) else {
        return &LIGHTS[0];
    };
    let distance = |swatch: &Swatch| {
        parse_hex(swatch.hex).map_or(f32::MAX, |rgb| {
            rgb.iter()
                .zip(target)
                .map(|(left, right)| (left - right).powi(2))
                .sum::<f32>()
        })
    };
    LIGHTS
        .iter()
        .min_by(|left, right| distance(left).total_cmp(&distance(right)))
        .unwrap_or(&LIGHTS[0])
}

impl Recipe {
    /// The background colour becomes `hex`. The lights stay.
    pub fn with_field(mut self, hex: &str) -> Self {
        if parse_hex(hex).is_some() {
            self.colors[0] = hex.to_ascii_lowercase();
        }
        self
    }

    /// The first accent becomes `hex`, and the other two turn by the same hue change, so a
    /// two-tone look keeps its character in the new colour.
    pub fn with_light(mut self, hex: &str) -> Self {
        let (Some(new), Some(old)) = (parse_hex(hex), parse_hex(&self.colors[1])) else {
            return self;
        };
        let (new_hue, _, _) = hsv(new);
        let (old_hue, _, _) = hsv(old);
        let turn = new_hue - old_hue;
        self.colors[1] = hex.to_ascii_lowercase();
        for colour in &mut self.colors[2..4] {
            if let Some(rgb) = parse_hex(colour) {
                let (hue, sat, value) = hsv(rgb);
                *colour = to_hex(from_hsv((hue + turn).rem_euclid(360.0), sat, value));
            }
        }
        self
    }

    /// The four colours become `colors`. Nothing else changes.
    pub fn with_palette(mut self, colors: [&str; 4]) -> Self {
        if colors.iter().all(|hex| parse_hex(hex).is_some()) {
            self.colors = colors.map(|hex| hex.to_ascii_lowercase());
        }
        self
    }

    /// Accent `index` (1, 2 or 3) becomes `hex`. The other colours stay.
    pub fn with_accent(mut self, index: usize, hex: &str) -> Self {
        if (1..=3).contains(&index) && parse_hex(hex).is_some() {
            self.colors[index] = hex.to_ascii_lowercase();
        }
        self
    }

    /// Which scheme is these four colours, or `None` after a colour has changed.
    pub fn palette_index(&self) -> Option<usize> {
        PALETTES.iter().position(|palette| {
            palette
                .colors
                .iter()
                .zip(self.colors.iter())
                .all(|(want, got)| want.eq_ignore_ascii_case(got))
        })
    }
}

/// Hue in degrees, saturation and value, each 0..1 but the hue.
pub(crate) fn hsv([red, green, blue]: [f32; 3]) -> (f32, f32, f32) {
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    let hue = if delta == 0.0 {
        0.0
    } else if max == red {
        60.0 * ((green - blue) / delta).rem_euclid(6.0)
    } else if max == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    (hue.rem_euclid(360.0), sat, max)
}

fn from_hsv(hue: f32, sat: f32, value: f32) -> [f32; 3] {
    let chroma = value * sat;
    let side = hue / 60.0;
    let x = chroma * (1.0 - (side.rem_euclid(2.0) - 1.0).abs());
    let (red, green, blue) = match side as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let lift = value - chroma;
    [red + lift, green + lift, blue + lift]
}

fn to_hex(rgb: [f32; 3]) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(rgb[0]),
        byte(rgb[1]),
        byte(rgb[2])
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue_of(hex: &str) -> f32 {
        hsv(parse_hex(hex).expect("hex")).0
    }

    fn apart(left: f32, right: f32) -> f32 {
        (left - right).rem_euclid(360.0)
    }

    #[test]
    fn each_palette_has_seven_valid_colours_with_words() {
        for palette in [&FIELDS, &LIGHTS] {
            assert_eq!(palette.len(), 7);
            for swatch in palette.iter() {
                assert!(parse_hex(swatch.hex).is_some(), "{}", swatch.hex);
                assert_eq!(swatch.hex, swatch.hex.to_ascii_lowercase());
                assert!(!swatch.pt.is_empty() && !swatch.en.is_empty());
            }
        }
        let words: Vec<_> = LIGHTS.iter().map(|swatch| swatch.pt).collect();
        assert_eq!(
            words,
            [
                "azul", "turquesa", "verde", "roxo", "laranja", "dourado", "branco"
            ]
        );
    }

    #[test]
    fn a_new_light_keeps_the_hue_distance_between_the_accents() {
        let recipe = Recipe {
            colors: [
                "#001b37".into(),
                "#d48c64".into(),
                "#74c4dc".into(),
                "#dcd4d4".into(),
            ],
            ..Recipe::default()
        };
        let before = apart(hue_of(&recipe.colors[2]), hue_of(&recipe.colors[1]));
        let turned = recipe.clone().with_light("#8a4dff");
        assert_eq!(turned.colors[1], "#8a4dff");
        assert_eq!(turned.colors[0], recipe.colors[0], "the field stays");
        let after = apart(hue_of(&turned.colors[2]), hue_of(&turned.colors[1]));
        assert!((before - after).abs() < 2.0, "{before} vs {after}");
        let grey = parse_hex(&turned.colors[3]).expect("hex");
        let old = parse_hex(&recipe.colors[3]).expect("hex");
        assert!((hsv(grey).2 - hsv(old).2).abs() < 0.01, "value stays");
    }

    #[test]
    fn a_field_sets_only_the_background_and_bad_hex_changes_nothing() {
        let recipe = Recipe::default();
        let field = recipe.clone().with_field("#0C0C0C");
        assert_eq!(field.colors[0], "#0c0c0c");
        assert_eq!(field.colors[1..], recipe.colors[1..]);
        assert_eq!(recipe.clone().with_field("nope"), recipe);
        assert_eq!(recipe.clone().with_light("#12"), recipe);
    }

    #[test]
    fn a_typed_light_finds_its_nearest_word() {
        assert_eq!(nearest_light("#8a4dff").pt, "roxo");
        assert_eq!(nearest_light("#7a40f0").pt, "roxo");
        assert_eq!(nearest_light("#ffffff").pt, "branco");
        assert_eq!(position(&LIGHTS, "#8A4DFF"), Some(3));
        assert_eq!(position(&LIGHTS, "#000000"), None);
    }

    #[test]
    fn palettes_are_valid_and_unique() {
        let mut names = std::collections::HashSet::new();
        assert_eq!(PALETTES.len(), 16);
        for palette in PALETTES {
            assert!(names.insert(palette.en), "duplicate palette {}", palette.en);
            assert!(!palette.pt.is_empty() && !palette.en.is_empty());
            for colour in palette.colors {
                assert!(
                    parse_hex(colour).is_some(),
                    "{}: bad color {colour}",
                    palette.en
                );
                assert_eq!(colour, colour.to_ascii_lowercase());
            }
        }
    }

    #[test]
    fn a_palette_sets_only_the_four_colours() {
        let recipe = Recipe {
            scene: 4,
            brightness: 0.7,
            vignette: 0.35,
            loop_seconds: 16.0,
            ..Recipe::default()
        };
        let painted = recipe.clone().with_palette(PALETTES[0].colors);
        assert_eq!(painted.colors, PALETTES[0].colors.map(str::to_owned));
        assert_eq!(painted.scene, recipe.scene);
        assert_eq!(painted.brightness, recipe.brightness);
        assert_eq!(painted.vignette, recipe.vignette);
        assert_eq!(painted.loop_seconds, recipe.loop_seconds);
        assert_eq!(painted.overlays, recipe.overlays);
        assert_eq!(recipe.palette_index(), None);
        assert_eq!(painted.palette_index(), Some(0));
    }

    #[test]
    fn lights_two_and_three_change_alone() {
        let recipe = Recipe {
            colors: [
                "#001b37".into(),
                "#d48c64".into(),
                "#74c4dc".into(),
                "#dcd4d4".into(),
            ],
            ..Recipe::default()
        };
        let second = recipe.clone().with_accent(2, "#8A4DFF");
        assert_eq!(second.colors[2], "#8a4dff");
        assert_eq!(second.colors[0], recipe.colors[0]);
        assert_eq!(second.colors[1], recipe.colors[1]);
        assert_eq!(second.colors[3], recipe.colors[3]);
        let third = recipe.clone().with_accent(3, "#3b6cff");
        assert_eq!(third.colors[3], "#3b6cff");
        assert_eq!(third.colors[..3], recipe.colors[..3]);
        assert_eq!(recipe.clone().with_accent(2, "nope"), recipe);
        assert_eq!(recipe.clone().with_accent(0, "#8a4dff"), recipe);
    }
}
