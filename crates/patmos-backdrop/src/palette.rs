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
        for slot in 2..4 {
            if let Some(rgb) = parse_hex(&self.colors[slot]) {
                let (hue, sat, value) = hsv(rgb);
                self.colors[slot] = to_hex(from_hsv((hue + turn).rem_euclid(360.0), sat, value));
            }
        }
        self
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
}
