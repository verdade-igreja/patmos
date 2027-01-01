//! Live lyrics backgrounds from the church-backdrop engine.
//!
//! Patmos does not load plugins at runtime (`docs/adr/0001-local-api-instead-of-plugins.md`).
//! This crate is the backdrop that decision left for later: it draws in the output's wgpu
//! pass, behind the text. The operator turns it on from the Plugins page.
//!
//! The shader and the scene packs are the church-backdrop sources. A lyric look is one of
//! [`looks::LOOKS`]: dark in the centre, one slow loop, no overlay.
//!
//! The projector draws one recipe. A second recipe is the draft: designing it, previewing it
//! and exporting it do not change the live picture until [`book::Book::put_live`].

#![forbid(unsafe_code)]

mod book;
mod export;
mod gpu;
mod looks;
mod packs;
mod palette;
mod presets;
mod random;
mod recipe;
mod scaled;

pub use book::{Book, Entry};
pub use export::{
    ExportError, ExportFormat, ExportOptions, FPS, HEIGHT, Stills, WIDTH, even_size, export_video,
    ffmpeg_args, ffmpeg_available, full_still, size_fits_gpu,
};
pub use gpu::{Drawn, Engine, Uniforms};
pub use looks::{LOOKS, Look, get as look};
pub use palette::{
    FIELDS, LIGHTS, PALETTES, Palette, Swatch, nearest_light, position as swatch_position,
};
pub use presets::{Preset, all as presets, default_overlays};
pub use random::{Draw, Locks, SeededRng, randomize};
pub use recipe::{
    ADDED_AMOUNT, Family, MAX_MOVEMENTS, MAX_OVERLAY_SPEED, MIN_LOOP_SECONDS, Overlay, Recipe,
    SCENES, family_of, fingerprint, overlay_scenes,
};

/// Position in the loop, 0..1. The image at 1 is the image at 0.
pub fn phase(elapsed_secs: f32, loop_seconds: f32) -> f32 {
    let loop_seconds = loop_seconds.max(recipe::MIN_LOOP_SECONDS);
    elapsed_secs.max(0.0).rem_euclid(loop_seconds) / loop_seconds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_loops_and_a_full_cycle_lands_on_the_start() {
        assert!((phase(0.0, 16.0)).abs() < f32::EPSILON);
        assert!((phase(16.0, 16.0)).abs() < f32::EPSILON);
        assert!((phase(8.0, 16.0) - 0.5).abs() < 0.0001);
        assert!((phase(20.0, 16.0) - 0.25).abs() < 0.0001);
    }

    #[test]
    fn a_shader_holds_only_the_scenes_it_was_asked_for() {
        let source = packs::shader_source(&[4, 21]);
        assert!(source.contains("fn fs("));
        assert!(source.contains("u._spare"));
        assert!(source.contains("case 4u: { c = rays(uv); }"));
        assert!(source.contains("case 21u: { c = pack_a(1u, uv); }"));
        assert!(!source.contains("c = lava(uv)"));
        assert!(!source.contains("fn pack_b("));
    }

    struct Seeded(u64);

    impl Draw for Seeded {
        fn unit(&mut self) -> f32 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / (1u64 << 24) as f32
        }
    }

    fn start_recipe() -> Recipe {
        Recipe {
            scene: 4,
            overlays: vec![Overlay {
                scene: 5,
                amount: 0.45,
                zoom: 1.0,
                seed: 12.0,
                hue: 10.0,
                sat: 1.0,
                speed: 1,
            }],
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
            hue: 7.0,
            sat: 1.2,
            grain: 1.5,
        }
    }

    fn whole_seconds(value: f32) -> bool {
        (value - value.round()).abs() < 1e-4
    }

    fn colours_are_a_scheme(colors: &[String; 4]) -> bool {
        PALETTES.iter().any(|palette| {
            palette
                .colors
                .iter()
                .zip(colors)
                .all(|(want, got)| *want == got)
        })
    }

    fn colours_are_hex(colors: &[String; 4]) -> bool {
        colors.iter().all(|hex| recipe::parse_hex(hex).is_some())
    }

    #[test]
    fn a_seeded_draw_keeps_locked_groups_and_stays_in_the_calm_limits() {
        let start = start_recipe();
        let sparse = overlay_scenes();
        let mut rng = Seeded(0xC0FF_EE00_D15E_A5E5);
        let mut saw_scheme = false;
        let mut saw_made_up = false;
        let mut saw_none = false;
        let mut saw_one = false;
        let mut saw_two = false;
        for _ in 0..400 {
            let mut recipe = start.clone();
            randomize(&mut recipe, Locks::default(), &mut rng);
            assert_eq!(recipe.grain, start.grain, "grain never changes");
            assert_eq!(recipe.hue, start.hue, "base hue never changes");
            assert_eq!(recipe.sat, start.sat, "base saturation never changes");
            assert_eq!(recipe.motion, start.motion, "motion never changes");
            assert!(
                recipe.movements().len() <= MAX_MOVEMENTS,
                "never more than 3 movements: {:?}",
                recipe.movements()
            );
            assert!(
                (5.0..=16.0).contains(&recipe.loop_seconds) && whole_seconds(recipe.loop_seconds),
                "loop {}",
                recipe.loop_seconds
            );
            assert!(
                (0.65..=0.9).contains(&recipe.brightness),
                "brightness {}",
                recipe.brightness
            );
            assert!(
                (0.2..=0.45).contains(&recipe.vignette),
                "vignette {}",
                recipe.vignette
            );
            let zoom_lo = (-0.3_f32).exp();
            let zoom_hi = 0.35_f32.exp();
            assert!(
                recipe.zoom >= zoom_lo - 1e-5 && recipe.zoom <= zoom_hi + 1e-5,
                "zoom {}",
                recipe.zoom
            );
            assert!(
                (0.0..=100.0).contains(&recipe.seed),
                "variation {}",
                recipe.seed
            );
            assert!(
                colours_are_hex(&recipe.colors),
                "colours {:?}",
                recipe.colors
            );
            if colours_are_a_scheme(&recipe.colors) {
                saw_scheme = true;
            } else {
                saw_made_up = true;
            }
            match recipe.overlays.len() {
                0 => saw_none = true,
                1 => saw_one = true,
                2 => saw_two = true,
                n => panic!("overlays {n}"),
            }
            let mut seen = vec![recipe.scene];
            for overlay in &recipe.overlays {
                assert!(
                    sparse.contains(&overlay.scene),
                    "overlay scene {} is not sparse",
                    overlay.scene
                );
                assert!(
                    !seen.contains(&overlay.scene),
                    "scene {} used twice",
                    overlay.scene
                );
                seen.push(overlay.scene);
                assert!(
                    (0.35..=0.8).contains(&overlay.amount),
                    "amount {}",
                    overlay.amount
                );
                let overlay_zoom_lo = (-0.2_f32).exp();
                let overlay_zoom_hi = 0.3_f32.exp();
                assert!(
                    overlay.zoom >= overlay_zoom_lo - 1e-5
                        && overlay.zoom <= overlay_zoom_hi + 1e-5,
                    "overlay zoom {}",
                    overlay.zoom
                );
                assert!(
                    overlay.hue.abs() <= 60.0 + 1e-4,
                    "overlay hue {}",
                    overlay.hue
                );
                assert!(
                    (overlay.sat - 1.0).abs() < 1e-5,
                    "overlay sat {}",
                    overlay.sat
                );
                assert!(
                    overlay.speed == 1 || overlay.speed == 2,
                    "overlay speed {}",
                    overlay.speed
                );
            }
        }
        assert!(saw_scheme, "some draws pick a scheme");
        assert!(saw_made_up, "some draws make up colours");
        assert!(saw_none && saw_one && saw_two, "none, one and two overlays");

        for locks in [
            Locks {
                movement: true,
                colours: false,
                settings: false,
            },
            Locks {
                movement: false,
                colours: true,
                settings: false,
            },
            Locks {
                movement: false,
                colours: false,
                settings: true,
            },
            Locks {
                movement: true,
                colours: true,
                settings: true,
            },
        ] {
            let mut rng = Seeded(0x51EE_D000_0000_0001);
            for _ in 0..80 {
                let mut recipe = start.clone();
                randomize(&mut recipe, locks, &mut rng);
                if locks.movement {
                    assert_eq!(recipe.scene, start.scene);
                    assert_eq!(recipe.overlays, start.overlays);
                }
                if locks.colours {
                    assert_eq!(recipe.colors, start.colors);
                }
                if locks.settings {
                    assert_eq!(recipe.loop_seconds, start.loop_seconds);
                    assert_eq!(recipe.brightness, start.brightness);
                    assert_eq!(recipe.vignette, start.vignette);
                    assert_eq!(recipe.zoom, start.zoom);
                    assert_eq!(recipe.seed, start.seed);
                }
                assert_eq!(recipe.grain, start.grain);
            }
        }
    }
}
