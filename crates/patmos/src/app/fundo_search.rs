//! Name and colour match for the Fundos panel and for "Modelos…".
//!
//! One classifier serves pictures, video thumbnails and fundo animado recipes.
//! It is not `patmos_backdrop::Family`: that grouping has six families and files red under Gold.

/// The eight search colours, plus grey, which the classifier reports and the button does not offer.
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
    /// The eight colours the header button offers, in menu order.
    pub const SEARCH: [Self; 8] = [
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Purple,
        Self::White,
        Self::Black,
    ];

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

/// A colour is main when it covers at least this share of the pixels.
const MAIN_SHARE: f32 = 0.18;
/// Below this value a pixel is black, whatever its hue.
const BLACK_VALUE: f32 = 0.18;
/// Below this saturation a pixel is white, grey or black, by value.
const GREY_SAT: f32 = 0.18;
/// At or above this value a low-saturation pixel is white.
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

/// The word for `colour` in the interface language (`en` or anything else for pt-BR).
pub fn word_of(colour: Colour, en: bool) -> &'static str {
    match (colour, en) {
        (Colour::Blue, false) => "azul",
        (Colour::Blue, true) => "blue",
        (Colour::Green, false) => "verde",
        (Colour::Green, true) => "green",
        (Colour::Yellow, false) => "amarelo",
        (Colour::Yellow, true) => "yellow",
        (Colour::Orange, false) => "laranja",
        (Colour::Orange, true) => "orange",
        (Colour::Red, false) => "vermelho",
        (Colour::Red, true) => "red",
        (Colour::Purple, false) => "roxo",
        (Colour::Purple, true) => "purple",
        (Colour::White, false) => "branco",
        (Colour::White, true) => "white",
        (Colour::Black, false) => "preto",
        (Colour::Black, true) => "black",
        (Colour::Grey, false) => "cinza",
        (Colour::Grey, true) => "grey",
    }
}

/// The place of a picture in the order "Por cor", by its strongest colour: around the wheel, then
/// white, grey and black. With no colour known yet, last.
pub fn wheel_place(colours: Option<&[Colour]>) -> u8 {
    match colours.and_then(<[Colour]>::first) {
        Some(Colour::Red) => 0,
        Some(Colour::Orange) => 1,
        Some(Colour::Yellow) => 2,
        Some(Colour::Green) => 3,
        Some(Colour::Blue) => 4,
        Some(Colour::Purple) => 5,
        Some(Colour::White) => 6,
        Some(Colour::Grey) => 7,
        Some(Colour::Black) => 8,
        None => 9,
    }
}

/// A name match always counts. A colour word also matches when `colours` holds that colour.
/// `None` colours (no thumbnail yet) match by name only.
pub fn matches(name: &str, colours: Option<&[Colour]>, query: &str) -> bool {
    if name_matches(name, query) {
        return true;
    }
    let Some(wanted) = colour_of_query(query) else {
        return false;
    };
    colours.is_some_and(|have| have.contains(&wanted))
}

/// Main colours of an RGBA picture, the strongest first. Empty when there are no pixels.
pub fn colours_of_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<Colour> {
    let pixels = (width as usize).saturating_mul(height as usize);
    if pixels == 0 || rgba.len() < pixels.saturating_mul(4) {
        return Vec::new();
    }
    let mut counts = [0u32; 9];
    let mut seen = 0u32;
    for pixel in rgba.as_chunks::<4>().0.iter().take(pixels) {
        if pixel[3] < 16 {
            continue;
        }
        counts[colour_of_rgb(pixel[0], pixel[1], pixel[2]).index()] += 1;
        seen += 1;
    }
    main_colours(&counts, seen)
}

/// Main colours of a fundo animado recipe, from its four hex colours. Nothing is rendered.
pub fn colours_of_recipe(colors: &[String; 4]) -> Vec<Colour> {
    let mut rgba = Vec::with_capacity(16);
    for hex in colors {
        if let Some([r, g, b]) = parse_hex(hex) {
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let n = (rgba.len() / 4) as u32;
    colours_of_rgba(n, 1, &rgba)
}

/// A look matches by its name in either language, by its movement's name, or by a colour word.
pub fn look_matches(names: [&str; 4], colours: &[Colour], query: &str) -> bool {
    names.iter().any(|name| name_matches(name, query))
        || colour_of_query(query).is_some_and(|wanted| colours.contains(&wanted))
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
    found.sort_by_key(|colour| std::cmp::Reverse(counts[colour.index()]));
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
    use super::{
        Colour, colour_of_query, colours_of_recipe, colours_of_rgba, look_matches, matches,
        name_matches, word_of,
    };

    fn solid(width: u32, height: u32, rgb: [u8; 3]) -> Vec<u8> {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..width * height {
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        rgba
    }

    fn has(colours: &[Colour], wanted: Colour) -> bool {
        colours.contains(&wanted)
    }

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
    fn fixtures_with_known_colours_classify_right() {
        let dark = colours_of_rgba(8, 8, &solid(8, 8, [12, 14, 18]));
        assert!(has(&dark, Colour::Black), "dark: {dark:?}");
        assert!(!has(&dark, Colour::Blue), "dark is not blue: {dark:?}");

        let white = colours_of_rgba(8, 8, &solid(8, 8, [245, 245, 245]));
        assert_eq!(white, [Colour::White]);

        let grey = colours_of_rgba(8, 8, &solid(8, 8, [128, 128, 128]));
        assert_eq!(grey, [Colour::Grey]);

        let red = colours_of_rgba(8, 8, &solid(8, 8, [200, 30, 30]));
        assert_eq!(red, [Colour::Red]);

        let blue = colours_of_rgba(8, 8, &solid(8, 8, [40, 90, 180]));
        assert_eq!(blue, [Colour::Blue]);

        let mut two = solid(8, 8, [220, 20, 20]);
        for y in 0..8 {
            for x in 4..8 {
                let i = ((y * 8 + x) * 4) as usize;
                two[i] = 20;
                two[i + 1] = 40;
                two[i + 2] = 200;
            }
        }
        let both = colours_of_rgba(8, 8, &two);
        assert!(has(&both, Colour::Red), "two-colour red: {both:?}");
        assert!(has(&both, Colour::Blue), "two-colour blue: {both:?}");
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
        assert!(has(&colours, Colour::Red), "{colours:?}");
        assert!(has(&colours, Colour::Black), "{colours:?}");
    }

    #[test]
    fn colour_words_work_in_pt_and_en() {
        assert_eq!(colour_of_query("azul"), Some(Colour::Blue));
        assert_eq!(colour_of_query("blue"), Some(Colour::Blue));
        assert_eq!(colour_of_query("AZUL"), Some(Colour::Blue));
        assert_eq!(colour_of_query("Vermelho"), Some(Colour::Red));
        assert_eq!(colour_of_query("red"), Some(Colour::Red));
        assert_eq!(colour_of_query("roxo"), Some(Colour::Purple));
        assert_eq!(colour_of_query("purple"), Some(Colour::Purple));
        assert_eq!(colour_of_query("xyzzy"), None);
        assert_eq!(colour_of_query("céu azul"), None);
        assert_eq!(word_of(Colour::Blue, false), "azul");
        assert_eq!(word_of(Colour::Blue, true), "blue");
    }

    #[test]
    fn a_name_match_always_counts_and_a_colour_word_finds_the_picture() {
        assert!(matches("Céu azul", Some(&[Colour::Green]), "azul"));
        assert!(matches("Cruz", Some(&[Colour::Blue]), "azul"));
        assert!(matches("Cruz", Some(&[Colour::Blue]), "blue"));
        assert!(!matches("Cruz", Some(&[Colour::Green]), "azul"));
        assert!(
            !matches("Cruz", None, "azul"),
            "no thumbnail yet: name only"
        );
        assert!(matches("Azul.png", None, "azul"));
        assert!(matches("Cruz", Some(&[Colour::Blue]), ""));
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
            [
                "Nuvens · Marinho e gelo",
                "Clouds · Navy & Ice",
                "Nuvens",
                "Clouds"
            ],
            &colours,
            "navy"
        ));
        assert!(look_matches(
            [
                "Nuvens · Marinho e gelo",
                "Clouds · Navy & Ice",
                "Nuvens",
                "Clouds"
            ],
            &colours,
            "nuvens"
        ));
        assert!(look_matches(
            [
                "Nuvens · Marinho e gelo",
                "Clouds · Navy & Ice",
                "Nuvens",
                "Clouds"
            ],
            &colours,
            "clouds"
        ));
        assert!(!look_matches(
            [
                "Nuvens · Marinho e gelo",
                "Clouds · Navy & Ice",
                "Nuvens",
                "Clouds"
            ],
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
            ["Brasas", "Embers", "Brasas", "Embers"],
            &colours,
            "vermelho"
        ));
        assert!(look_matches(
            ["Brasas", "Embers", "Brasas", "Embers"],
            &colours,
            "red"
        ));
        assert!(!look_matches(
            ["Brasas", "Embers", "Brasas", "Embers"],
            &colours,
            "verde"
        ));
    }
}
