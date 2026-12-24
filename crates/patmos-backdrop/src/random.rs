//! A random look within calm limits. The random source is passed in, so tests can seed it.
//!
//! Limits follow church-backdrop's `randomize`: loop 5–16 s in whole seconds, brightness
//! 0.65–0.9, vignette 0.2–0.45, zoom e^(−0.3…0.35), variation 0–100. Added movements: none
//! 40 % of the time, else mostly one, sometimes two; from the sparse scenes, never the same
//! scene twice. Colours: 60 % one of the 16 schemes, else a made-up set.

use crate::palette::PALETTES;
use crate::recipe::{Overlay, Recipe, SCENES, overlay_scenes};

/// Which groups Sortear leaves as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Locks {
    /// The scene and the added movements.
    pub movement: bool,
    /// The four colours.
    pub colours: bool,
    /// Speed, brightness, vignette, zoom and variation of the base.
    pub settings: bool,
}

impl Locks {
    /// Every group is locked: Sortear has nothing to change.
    pub fn all(self) -> bool {
        self.movement && self.colours && self.settings
    }
}

/// Uniform in `[0, 1)`.
pub trait Draw {
    fn unit(&mut self) -> f32;
}

/// xorshift64*, the same family church-backdrop uses.
#[derive(Clone, Debug)]
pub struct SeededRng(u64);

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }
}

impl Draw for SeededRng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / (1u64 << 24) as f32
    }
}

fn range(draw: &mut impl Draw, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * draw.unit()
}

fn pick(draw: &mut impl Draw, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (draw.unit() * len as f32) as usize % len
}

fn hsv_hex(h: f32, s: f32, v: f32) -> String {
    let h = h.rem_euclid(1.0) * 6.0;
    let (i, f) = (h.floor() as i32, h.fract());
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    format!(
        "#{:02x}{:02x}{:02x}",
        (r * 255.0) as u8,
        (g * 255.0) as u8,
        (b * 255.0) as u8
    )
}

/// Change every unlocked group of `recipe`. Name, grain, hue, saturation, motion and
/// export settings stay. All three locks: no change.
pub fn randomize(recipe: &mut Recipe, locks: Locks, draw: &mut impl Draw) {
    if locks.all() {
        return;
    }
    if !locks.movement {
        recipe.scene = pick(draw, SCENES.len()) as u32;
        let pool = overlay_scenes();
        let n = if pool.is_empty() || draw.unit() > 0.6 {
            0
        } else if draw.unit() < 0.25 {
            2
        } else {
            1
        };
        let mut list = Vec::new();
        for _ in 0..n {
            let scene = pool[pick(draw, pool.len())];
            if scene == recipe.scene || list.iter().any(|overlay: &Overlay| overlay.scene == scene)
            {
                continue;
            }
            list.push(Overlay {
                scene,
                amount: range(draw, 0.35, 0.8),
                zoom: range(draw, -0.2, 0.3).exp(),
                seed: range(draw, 0.0, 100.0),
                hue: if draw.unit() < 0.5 {
                    range(draw, -60.0, 60.0)
                } else {
                    0.0
                },
                sat: 1.0,
                speed: if draw.unit() < 0.7 { 1 } else { 2 },
            });
        }
        recipe.overlays = list;
    }
    if !locks.colours {
        recipe.colors = if draw.unit() < 0.6 {
            let i = pick(draw, PALETTES.len());
            PALETTES[i].colors.map(String::from)
        } else {
            let h = draw.unit();
            let spread = range(draw, 0.06, 0.2);
            let (s1, s2) = (range(draw, 0.45, 0.85), range(draw, 0.3, 0.7));
            [
                hsv_hex(h, 0.85, range(draw, 0.1, 0.25)),
                hsv_hex(h + spread, s1, 0.95),
                hsv_hex(h + spread * 2.0, s2, 1.0),
                hsv_hex(h + 0.5 + range(draw, -0.1, 0.1), range(draw, 0.3, 0.6), 1.0),
            ]
        };
    }
    if !locks.settings {
        recipe.loop_seconds = range(draw, 5.0, 16.0).round();
        recipe.brightness = range(draw, 0.65, 0.9);
        recipe.vignette = range(draw, 0.2, 0.45);
        recipe.zoom = range(draw, -0.3, 0.35).exp();
        recipe.seed = range(draw, 0.0, 100.0);
    }
}
