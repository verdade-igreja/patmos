//! A look: which scene, which colours, how fast it loops.
//!
//! Scene indices match `switch u.scene` in `scenes.wgsl`, then the packs.

use serde::{Deserialize, Serialize};

use crate::packs;

/// Scene names, in the same order as the `switch u.scene` cases in scenes.wgsl.
pub const BASE_SCENES: &[&str] = &[
    "Aurora",
    "Clouds",
    "Bokeh",
    "Waves",
    "Light Rays",
    "Starfield",
    "Horizon",
    "Embers",
    "Snowfall",
    "Silk",
    "Lava Lamp",
    "Mesh Gradient",
    "Caustics",
    "Mandala",
    "Light Leaks",
    "Nebula",
    "Contours",
    "Constellation",
    "Stained Glass",
    "Ripples",
];

/// All scene names: the 20 base scenes, then every pack.
pub static SCENES: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
    let mut names: Vec<&'static str> = BASE_SCENES.to_vec();
    names.extend(packs::names());
    names
});

/// Sparse, mostly-dark scenes that look good drawn on top of another scene.
const OVERLAY_NAMES: &[&str] = &[
    "Starfield",
    "Snowfall",
    "Embers",
    "Bokeh",
    "Constellation",
    "Light Rays",
    "Sunbeams",
    "Sun Glitter",
    "Rain of Light",
    "Fireflies",
    "Dandelions",
    "Confetti",
    "Fireworks",
    "Glitter Rise",
    "Sky Lanterns",
    "Bubbles",
    "Petals",
    "Light Balloons",
    "String Lights",
    "Comets",
    "Spark Fountains",
    "Fireflies Swarm",
];

/// Scene indices suited to the overlay layer, in [`SCENES`] order.
pub fn overlay_scenes() -> Vec<u32> {
    SCENES
        .iter()
        .enumerate()
        .filter(|(_, name)| OVERLAY_NAMES.contains(name))
        .map(|(index, _)| index as u32)
        .collect()
}

/// Most overlay layers at once (each one costs a full scene per pixel).
pub const MAX_OVERLAYS: usize = 8;
/// Most movements the editor combines: the base scene and two overlays.
pub const MAX_MOVEMENTS: usize = 3;
/// How strongly a movement the editor adds shows over the ones under it.
pub const ADDED_AMOUNT: f32 = 0.45;
/// Overlays may run at 1x..4x the base speed; whole numbers keep the loop seamless.
pub const MAX_OVERLAY_SPEED: u32 = 4;

pub const MIN_LOOP_SECONDS: f32 = 0.5;
pub const MAX_LOOP_SECONDS: f32 = 120.0;

/// One extra layer drawn over the base scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Overlay {
    pub scene: u32,
    pub amount: f32,
    pub zoom: f32,
    pub seed: f32,
    /// Hue shift in degrees and saturation multiplier for this layer's own colours.
    pub hue: f32,
    pub sat: f32,
    /// Speed multiplier relative to the base scene (whole number).
    pub speed: u32,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            scene: 0,
            amount: 0.6,
            zoom: 1.0,
            seed: 0.0,
            hue: 0.0,
            sat: 1.0,
            speed: 1,
        }
    }
}

/// Everything that defines one looping background.
///
/// The centre of the frame stays calm (the shader's `edge()`), so a lyric line can sit on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recipe {
    pub scene: u32,
    pub overlays: Vec<Overlay>,
    /// [background, accent1, accent2, accent3] as "#rrggbb".
    pub colors: [String; 4],
    /// Whole cycles of the base motion per loop. An integer keeps the loop seamless.
    pub motion: u32,
    pub loop_seconds: f32,
    pub brightness: f32,
    pub vignette: f32,
    pub zoom: f32,
    pub seed: f32,
    /// Base scene hue shift (degrees) and saturation multiplier.
    pub hue: f32,
    pub sat: f32,
    /// Dither strength in 8-bit levels. Static, so it never breaks the loop.
    pub grain: f32,
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            scene: 0,
            overlays: Vec::new(),
            colors: [
                "#05081a".into(),
                "#3b6cff".into(),
                "#8a4dff".into(),
                "#2fd0c8".into(),
            ],
            motion: 1,
            loop_seconds: 16.0,
            brightness: 0.6,
            vignette: 0.35,
            zoom: 1.0,
            seed: 0.0,
            hue: 0.0,
            sat: 1.0,
            grain: 1.5,
        }
    }
}

pub fn parse_hex(hex: &str) -> Option<[f32; 3]> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let channel = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|value| value as f32 / 255.0)
    };
    Some([channel(0)?, channel(2)?, channel(4)?])
}

impl Recipe {
    /// Clamp everything into valid ranges. A bad colour falls back to the default.
    /// The base scene, then each overlay's scene: what the editor lists as movements.
    pub fn movements(&self) -> Vec<u32> {
        std::iter::once(self.scene)
            .chain(self.overlays.iter().map(|overlay| overlay.scene))
            .collect()
    }

    /// Adds a movement over the others. Refused (false) once there are [`MAX_MOVEMENTS`].
    pub fn add_movement(&mut self, scene: u32) -> bool {
        if 1 + self.overlays.len() >= MAX_MOVEMENTS {
            return false;
        }
        let last = SCENES.len().saturating_sub(1) as u32;
        self.overlays.push(Overlay {
            scene: scene.min(last),
            amount: ADDED_AMOUNT,
            seed: self.overlays.len() as f32 + 1.0,
            ..Overlay::default()
        });
        true
    }

    /// Sets movement `index`'s scene: 0 is the base scene. False when there is no such movement.
    pub fn set_movement(&mut self, index: usize, scene: u32) -> bool {
        let scene = scene.min(SCENES.len().saturating_sub(1) as u32);
        match index {
            0 => self.scene = scene,
            _ => match self.overlays.get_mut(index - 1) {
                Some(overlay) => overlay.scene = scene,
                None => return false,
            },
        }
        true
    }

    /// Removes an added movement. The base scene (0) always stays.
    pub fn remove_movement(&mut self, index: usize) -> bool {
        if index == 0 || index > self.overlays.len() {
            return false;
        }
        self.overlays.remove(index - 1);
        true
    }

    pub fn sanitized(mut self) -> Self {
        let fallback = Recipe::default();
        self.fold_motion();
        let last = SCENES.len().saturating_sub(1) as u32;
        self.scene = self.scene.min(last);
        self.motion = self.motion.clamp(1, 8);
        self.overlays.truncate(MAX_OVERLAYS);
        for overlay in &mut self.overlays {
            overlay.scene = overlay.scene.min(last);
            overlay.amount = overlay.amount.clamp(0.0, 1.0);
            overlay.zoom = overlay.zoom.clamp(0.25, 4.0);
            overlay.seed = overlay.seed.clamp(0.0, 1000.0);
            overlay.hue = overlay.hue.clamp(-180.0, 180.0);
            overlay.sat = overlay.sat.clamp(0.0, 2.0);
            overlay.speed = overlay.speed.clamp(1, MAX_OVERLAY_SPEED);
        }
        self.loop_seconds = self.loop_seconds.clamp(MIN_LOOP_SECONDS, MAX_LOOP_SECONDS);
        self.brightness = self.brightness.clamp(0.0, 1.0);
        self.vignette = self.vignette.clamp(0.0, 1.0);
        self.zoom = self.zoom.clamp(0.25, 4.0);
        self.seed = self.seed.clamp(0.0, 1000.0);
        self.hue = self.hue.clamp(-180.0, 180.0);
        self.sat = self.sat.clamp(0.0, 2.0);
        self.grain = self.grain.clamp(0.0, 8.0);
        for (color, fallback) in self.colors.iter_mut().zip(fallback.colors) {
            if parse_hex(color).is_none() {
                *color = fallback;
            }
        }
        self
    }

    /// "Motion k over L seconds" is the same animation as "motion 1 over L/k seconds".
    pub fn fold_motion(&mut self) {
        let cycles = self.motion.clamp(1, 8) as f32;
        self.loop_seconds /= cycles;
        self.motion = 1;
    }
}

/// Colour families a library can group by. The family is the brightest colour that
/// still reads as a colour; a dark navy field alone stays [`Family::Navy`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Navy,
    #[default]
    Blue,
    Gold,
    Green,
    Violet,
    Neutral,
}

impl Family {
    pub const ALL: [Family; 6] = [
        Family::Navy,
        Family::Blue,
        Family::Gold,
        Family::Green,
        Family::Violet,
        Family::Neutral,
    ];

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|family| *family == self)
            .unwrap_or(1)
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Blue)
    }
}

/// Which family `recipe` belongs in, from the colour that actually shows.
pub fn family_of(recipe: &Recipe) -> Family {
    let parsed: Vec<[f32; 3]> = recipe
        .colors
        .iter()
        .filter_map(|hex| parse_hex(hex))
        .collect();
    let hsv = |rgb: [f32; 3]| hue_sat_value(rgb);
    let bright: Vec<(f32, f32, f32)> = parsed
        .iter()
        .copied()
        .map(hsv)
        .filter(|(_, _, value)| *value >= 0.4)
        .collect();
    let pool = if bright.is_empty() {
        parsed.iter().copied().map(hsv).collect::<Vec<_>>()
    } else {
        bright
    };
    let Some((hue, sat, value)) = pool.into_iter().max_by(|left, right| {
        left.1
            .partial_cmp(&right.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    }) else {
        return Family::Neutral;
    };
    if sat < 0.18 {
        return Family::Neutral;
    }
    if value < 0.4 && (190.0..260.0).contains(&hue) {
        return Family::Navy;
    }
    match hue {
        hue if (20.0..75.0).contains(&hue) => Family::Gold,
        hue if (75.0..170.0).contains(&hue) => Family::Green,
        hue if (170.0..260.0).contains(&hue) => Family::Blue,
        hue if (260.0..330.0).contains(&hue) => Family::Violet,
        _ => Family::Gold,
    }
}

fn hue_sat_value(rgb: [f32; 3]) -> (f32, f32, f32) {
    let [red, green, blue] = rgb;
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let value = max;
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    let hue = if delta == 0.0 {
        0.0
    } else if max == red {
        60.0 * (((green - blue) / delta).rem_euclid(6.0))
    } else if max == green {
        60.0 * (((blue - red) / delta) + 2.0)
    } else {
        60.0 * (((red - green) / delta) + 4.0)
    };
    (if hue < 0.0 { hue + 360.0 } else { hue }, sat, value)
}

/// Stable identity of a look. Two recipes with the same fingerprint are the same picture.
pub fn fingerprint(recipe: &Recipe) -> String {
    serde_json::to_string(&recipe.clone().sanitized()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recipe_saved_before_movements_loads_as_one_movement() {
        let old = r##"{"scene":4,"colors":["#001b37","#d48c64","#ec9c6c","#74c4dc"],
            "motion":1,"loop_seconds":16.0,"brightness":0.7,"vignette":0.35,"zoom":1.0,
            "seed":0.0,"hue":0.0,"sat":1.0,"grain":1.0}"##;
        let recipe: Recipe = serde_json::from_str(old).expect("old recipe");
        assert_eq!(recipe.movements(), [4]);
    }

    #[test]
    fn three_movements_round_trip_and_a_fourth_is_refused() {
        let mut recipe = Recipe {
            scene: 1,
            ..Recipe::default()
        };
        assert!(recipe.add_movement(4));
        assert!(recipe.add_movement(2));
        assert!(!recipe.add_movement(5), "a fourth movement");
        assert_eq!(recipe.movements(), [1, 4, 2]);
        let json = serde_json::to_string(&recipe).expect("save");
        let back: Recipe = serde_json::from_str(&json).expect("load");
        assert_eq!(back, recipe);
        assert_eq!(back.sanitized().movements(), [1, 4, 2]);
        assert!(recipe.set_movement(2, 3));
        assert!(!recipe.set_movement(3, 3));
        assert!(!recipe.remove_movement(0), "the base stays");
        assert!(recipe.remove_movement(1));
        assert_eq!(recipe.movements(), [1, 3]);
        assert!(recipe.add_movement(9_999));
        assert_eq!(recipe.movements()[2] as usize, SCENES.len() - 1);
    }

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex("#ff0000"), Some([1.0, 0.0, 0.0]));
        assert!(parse_hex("ff0000").is_none());
        assert!(parse_hex("#ff00").is_none());
        assert!(parse_hex("#gg0000").is_none());
    }

    #[test]
    fn sanitize_repairs_a_bad_colour_and_folds_motion() {
        let mut colors = Recipe::default().colors;
        colors[2] = "nope".into();
        let recipe = Recipe {
            loop_seconds: 0.1,
            motion: 0,
            colors,
            ..Recipe::default()
        }
        .sanitized();
        assert_eq!(recipe.loop_seconds, MIN_LOOP_SECONDS);
        assert_eq!(recipe.motion, 1);
        assert_eq!(recipe.colors[2], Recipe::default().colors[2]);

        let doubled = Recipe {
            motion: 2,
            loop_seconds: 10.0,
            ..Recipe::default()
        }
        .sanitized();
        assert_eq!((doubled.motion, doubled.loop_seconds), (1, 5.0));
    }

    #[test]
    fn families_follow_the_colour_that_shows() {
        let paint = |hexes: [&str; 4]| {
            family_of(&Recipe {
                colors: hexes.map(str::to_owned),
                ..Recipe::default()
            })
        };
        assert_eq!(
            paint(["#001b37", "#001428", "#000c18", "#001020"]),
            Family::Navy
        );
        assert_eq!(
            paint(["#1d5f8a", "#74c4dc", "#001b37", "#043454"]),
            Family::Blue
        );
        assert_eq!(
            paint(["#d48c64", "#ec9c6c", "#001b37", "#dcd4d4"]),
            Family::Gold
        );
        assert_eq!(
            paint(["#1d8a3a", "#001b37", "#0a2010", "#dcd4d4"]),
            Family::Green
        );
        assert_eq!(
            paint(["#6a1d8a", "#001b37", "#2a1038", "#dcd4d4"]),
            Family::Violet
        );
        assert_eq!(
            paint(["#222222", "#333333", "#2a2a2a", "#111111"]),
            Family::Neutral
        );
    }

    #[test]
    fn a_fingerprint_survives_a_json_round_trip() {
        let recipe = Recipe::default().sanitized();
        let again: Recipe = serde_json::from_str(&fingerprint(&recipe)).expect("json");
        assert_eq!(fingerprint(&recipe), fingerprint(&again));
    }

    #[test]
    fn overlay_scenes_are_the_sparse_scenes_in_scene_order() {
        let names: Vec<&str> = overlay_scenes()
            .into_iter()
            .map(|index| SCENES[index as usize])
            .collect();
        assert_eq!(
            names,
            [
                "Bokeh",
                "Light Rays",
                "Starfield",
                "Embers",
                "Snowfall",
                "Constellation",
                "Sunbeams",
                "Sun Glitter",
                "Rain of Light",
                "Fireflies",
                "Dandelions",
                "Confetti",
                "Fireworks",
                "Glitter Rise",
                "Sky Lanterns",
                "Bubbles",
                "Petals",
                "Light Balloons",
                "String Lights",
                "Comets",
                "Spark Fountains",
                "Fireflies Swarm",
            ]
        );
    }
}
