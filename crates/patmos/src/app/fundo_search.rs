//! Name and colour match for the Fundos panel and for "Modelos…".
//!
//! Ticket 13/08 is building the full classifier (pictures, videos and recipes) on another
//! branch. This module holds the recipe half: about eight colours, not `Family`.

/// The eight search colours, plus grey, which the classifier reports and a search word does not offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Colour {
    Blue,
    Green,
    Yellow,
    Orange,
    Red,
    Purple,
    White,
    Black,
    Grey,
}

impl Colour {
    const ALL: [Self; 9] = [
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Purple,
        Self::White,
        Self::Black,
        Self::Grey,
    ];

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|colour| *colour == self)
            .unwrap_or(0)
    }
}

/// A colour is main when it covers at least this share of the recipe's four colours.
const MAIN_SHARE: f32 = 0.18;
/// Below this value a colour is black, whatever its hue.
const BLACK_VALUE: f32 = 0.18;
/// Below this saturation a colour is white, grey or black, by value.
const GREY_SAT: f32 = 0.18;
/// At or above this value a low-saturation colour is white.
const WHITE_VALUE: f32 = 0.82;

/// True when `name` contains `query` after folding case, accents and spacing.
/// An empty query, or one that folds to nothing, matches every name.
pub fn name_matches(name: &str, query: &str) -> bool {
    let query = patmos_library::normalise(query);
    query.is_empty() || patmos_library::normalise(name).contains(&query)
}

/// The colour a query names, in pt-BR or en, after folding case and accents.
/// `None` when the query is not a colour word. Either language works in either interface.
pub fn colour_of_query(query: &str) -> Option<Colour> {
    match patmos_library::normalise(query).as_str() {
        "azul" | "blue" => Some(Colour::Blue),
        "verde" | "green" => Some(Colour::Green),
        "amarelo" | "yellow" => Some(Colour::Yellow),
        "laranja" | "orange" => Some(Colour::Orange),
        "vermelho" | "red" => Some(Colour::Red),
        "roxo" | "purple" => Some(Colour::Purple),
        "branco" | "white" => Some(Colour::White),
        "preto" | "black" => Some(Colour::Black),
        _ => None,
    }
}

/// Main colours of a fundo animado recipe, from its four hex colours. Nothing is rendered.
pub fn colours_of_recipe(colors: &[String; 4]) -> Vec<Colour> {
    let mut counts = [0u32; 9];
    let mut seen = 0u32;
    for hex in colors {
        if let Some([r, g, b]) = parse_hex(hex) {
            counts[colour_of_rgb(r, g, b).index()] += 1;
            seen += 1;
        }
    }
    main_colours(&counts, seen)
}

/// A look matches by its name in either language, by its movement's name, or by a colour word.
pub fn look_matches(
    pt_name: &str,
    en_name: &str,
    pt_scene: &str,
    en_scene: &str,
    colours: &[Colour],
    query: &str,
) -> bool {
    if name_matches(pt_name, query)
        || name_matches(en_name, query)
        || name_matches(pt_scene, query)
        || name_matches(en_scene, query)
    {
        return true;
    }
    let Some(wanted) = colour_of_query(query) else {
        return false;
    };
    colours.contains(&wanted)
}

fn main_colours(counts: &[u32; 9], seen: u32) -> Vec<Colour> {
    if seen == 0 {
        return Vec::new();
    }
    let total = seen as f32;
    let mut found: Vec<Colour> = Colour::ALL
        .into_iter()
        .filter(|colour| counts[colour.index()] as f32 / total >= MAIN_SHARE)
        .collect();
    if found.is_empty()
        && let Some(colour) = Colour::ALL
            .into_iter()
            .max_by_key(|colour| counts[colour.index()])
        && counts[colour.index()] > 0
    {
        found.push(colour);
    }
    found
}

fn colour_of_rgb(red: u8, green: u8, blue: u8) -> Colour {
    let (hue, sat, value) = hue_sat_value(red, green, blue);
    if value < BLACK_VALUE {
        return Colour::Black;
    }
    if sat < GREY_SAT {
        return if value >= WHITE_VALUE {
            Colour::White
        } else {
            Colour::Grey
        };
    }
    match hue {
        hue if !(15.0..345.0).contains(&hue) => Colour::Red,
        hue if hue < 40.0 => Colour::Orange,
        hue if hue < 70.0 => Colour::Yellow,
        hue if hue < 165.0 => Colour::Green,
        hue if hue < 255.0 => Colour::Blue,
        _ => Colour::Purple,
    }
}

fn hue_sat_value(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let red = f32::from(red) / 255.0;
    let green = f32::from(green) / 255.0;
    let blue = f32::from(blue) / 255.0;
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let value = max;
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    let hue = if delta == 0.0 {
        0.0
    } else if max == red {
        60.0 * (((green - blue) / delta) % 6.0)
    } else if max == green {
        60.0 * (((blue - red) / delta) + 2.0)
    } else {
        60.0 * (((red - green) / delta) + 4.0)
    };
    let hue = if hue < 0.0 { hue + 360.0 } else { hue };
    (hue, sat, value)
}

fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let n = u32::from_str_radix(hex, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[cfg(test)]
mod tests {
    use super::{Colour, colour_of_query, colours_of_recipe, look_matches, name_matches};

    #[test]
    fn graca_finds_graca_with_the_cedilla() {
        assert!(name_matches("Graça", "graca"));
        assert!(name_matches("Graça.png", "graca"));
    }

    #[test]
    fn a_query_that_is_not_in_the_name_misses() {
        assert!(!name_matches("Graça", "xyzzy"));
        assert!(!name_matches("Céu azul", "verde"));
    }

    #[test]
    fn an_empty_query_matches_every_name() {
        assert!(name_matches("Graça", ""));
        assert!(name_matches("Graça", "   "));
    }

    #[test]
    fn case_and_accents_are_ignored() {
        assert!(name_matches("Céu azul", "CEU"));
        assert!(name_matches("Blue sky", "blue"));
    }

    #[test]
    fn a_recipe_classifies_from_its_four_colours() {
        let recipe = [
            "#cc2020".to_owned(),
            "#141414".to_owned(),
            "#141414".to_owned(),
            "#141414".to_owned(),
        ];
        let colours = colours_of_recipe(&recipe);
        assert!(colours.contains(&Colour::Red), "{colours:?}");
        assert!(colours.contains(&Colour::Black), "{colours:?}");
    }

    #[test]
    fn colour_words_work_in_pt_and_en() {
        assert_eq!(colour_of_query("azul"), Some(Colour::Blue));
        assert_eq!(colour_of_query("blue"), Some(Colour::Blue));
        assert_eq!(colour_of_query("AZUL"), Some(Colour::Blue));
        assert_eq!(colour_of_query("Vermelho"), Some(Colour::Red));
        assert_eq!(colour_of_query("red"), Some(Colour::Red));
        assert_eq!(colour_of_query("xyzzy"), None);
    }

    #[test]
    fn a_look_matches_by_name_in_either_language_or_by_its_movement() {
        let colours = colours_of_recipe(&[
            "#001b37".to_owned(),
            "#1d5f8a".to_owned(),
            "#74c4dc".to_owned(),
            "#dcd4d4".to_owned(),
        ]);
        assert!(look_matches(
            "Nuvens · Marinho e gelo",
            "Clouds · Navy & Ice",
            "Nuvens",
            "Clouds",
            &colours,
            "navy"
        ));
        assert!(look_matches(
            "Nuvens · Marinho e gelo",
            "Clouds · Navy & Ice",
            "Nuvens",
            "Clouds",
            &colours,
            "nuvens"
        ));
        assert!(look_matches(
            "Nuvens · Marinho e gelo",
            "Clouds · Navy & Ice",
            "Nuvens",
            "Clouds",
            &colours,
            "clouds"
        ));
        assert!(!look_matches(
            "Nuvens · Marinho e gelo",
            "Clouds · Navy & Ice",
            "Nuvens",
            "Clouds",
            &colours,
            "xyzzy"
        ));
    }

    #[test]
    fn a_colour_word_finds_a_look_whose_name_does_not_say_it() {
        let colours = colours_of_recipe(&[
            "#cc2020".to_owned(),
            "#141414".to_owned(),
            "#141414".to_owned(),
            "#141414".to_owned(),
        ]);
        assert!(look_matches(
            "Brasas", "Embers", "Brasas", "Embers", &colours, "vermelho"
        ));
        assert!(look_matches(
            "Brasas", "Embers", "Brasas", "Embers", &colours, "red"
        ));
        assert!(!look_matches(
            "Brasas", "Embers", "Brasas", "Embers", &colours, "verde"
        ));
    }
}
