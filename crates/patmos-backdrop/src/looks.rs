//! Looks for a lyric screen.
//!
//! These are the calm "Envio" palettes from church-backdrop: a dark centre, slow motion,
//! no overlay. A brighter or busier look would fight the line of text.

use crate::recipe::Recipe;

pub struct Look {
    /// Stable id. The Plugins page translates `plugins-look-{id}`.
    pub id: &'static str,
    pub recipe: Recipe,
}

fn look(scene: u32, colors: [&str; 4], brightness: f32) -> Recipe {
    Recipe {
        scene,
        colors: colors.map(str::to_owned),
        brightness,
        vignette: 0.35,
        loop_seconds: 16.0,
        ..Recipe::default()
    }
}

pub static LOOKS: std::sync::LazyLock<Vec<Look>> = std::sync::LazyLock::new(|| {
    vec![
        Look {
            id: "aurora",
            recipe: look(0, ["#001b37", "#1d5f8a", "#74c4dc", "#74949c"], 0.7),
        },
        Look {
            id: "clouds",
            recipe: look(1, ["#001b37", "#043454", "#74949c", "#74c4dc"], 0.8),
        },
        Look {
            id: "rays",
            recipe: look(4, ["#001b37", "#d48c64", "#ec9c6c", "#74c4dc"], 0.7),
        },
        Look {
            id: "mesh",
            recipe: look(11, ["#001b37", "#043454", "#1d5f8a", "#74949c"], 0.8),
        },
        Look {
            id: "silk",
            recipe: look(9, ["#001b37", "#043454", "#74949c", "#dcd4d4"], 0.8),
        },
        Look {
            id: "embers",
            recipe: look(7, ["#001b37", "#d48c64", "#ec9c6c", "#dcd4d4"], 0.7),
        },
    ]
});

pub fn get(index: usize) -> Option<&'static Look> {
    LOOKS.get(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::SCENES;

    #[test]
    fn every_look_names_a_real_scene_and_survives_sanitize() {
        assert!(LOOKS.len() >= 6);
        for look in LOOKS.iter() {
            assert!((look.recipe.scene as usize) < SCENES.len(), "{}", look.id);
            let sanitized = look.recipe.clone().sanitized();
            assert_eq!(sanitized.scene, look.recipe.scene, "{}", look.id);
            assert_eq!(sanitized.colors, look.recipe.colors, "{}", look.id);
            assert!(look.recipe.overlays.is_empty(), "{}", look.id);
        }
    }
}
