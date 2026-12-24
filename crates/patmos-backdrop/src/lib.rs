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
mod recipe;

pub use book::{Book, Entry};
pub use export::{
    ExportError, ExportFormat, ExportOptions, FPS, HEIGHT, Stills, WIDTH, even_size, export_video,
    ffmpeg_args, size_fits_gpu,
};
pub use gpu::{Engine, Uniforms};
pub use looks::{LOOKS, Look, get as look};
pub use palette::{
    FIELDS, LIGHTS, PALETTES, Palette, Swatch, nearest_light, position as swatch_position,
};
pub use presets::{Preset, all as presets, default_overlays};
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
}
