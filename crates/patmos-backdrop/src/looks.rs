//! Looks for a lyric screen.
//!
//! These are the calm "Envio" palettes from church-backdrop: a dark centre, slow motion,
//! no more than a faint overlay. A brighter or busier look would fight the line of text.

use crate::recipe::{Overlay, Recipe};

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

/// `base` with movements over it, each `(scene, amount)`, kept low so the centre stays calm.
fn layered(mut base: Recipe, over: &[(u32, f32)]) -> Recipe {
    for (index, (scene, amount)) in over.iter().enumerate() {
        base.overlays.push(Overlay {
            scene: *scene,
            amount: *amount,
            seed: index as f32 + 1.0,
            ..Overlay::default()
        });
    }
    base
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
        Look {
            id: "aurora-stars",
            recipe: layered(
                look(0, ["#001b37", "#1d5f8a", "#74c4dc", "#dcd4d4"], 0.7),
                &[(5, 0.35)],
            ),
        },
        Look {
            id: "dawn",
            recipe: layered(
                look(1, ["#001b37", "#043454", "#d48c64", "#ec9c6c"], 0.7),
                &[(4, 0.3), (2, 0.25)],
            ),
        },
    ]
});

pub fn get(index: usize) -> Option<&'static Look> {
    LOOKS.get(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{MAX_MOVEMENTS, SCENES};

    #[test]
    fn two_stock_looks_combine_two_and_three_movements() {
        let counts: Vec<usize> = LOOKS
            .iter()
            .map(|look| look.recipe.movements().len())
            .collect();
        assert!(counts.contains(&2));
        assert!(counts.contains(&3));
        assert_eq!(
            counts.iter().filter(|count| **count == 1).count(),
            6,
            "the old looks"
        );
    }

    #[test]
    fn every_look_names_a_real_scene_and_survives_sanitize() {
        assert!(LOOKS.len() >= 6);
        for look in LOOKS.iter() {
            assert!((look.recipe.scene as usize) < SCENES.len(), "{}", look.id);
            let sanitized = look.recipe.clone().sanitized();
            assert_eq!(sanitized.scene, look.recipe.scene, "{}", look.id);
            assert_eq!(sanitized.colors, look.recipe.colors, "{}", look.id);
            assert!(
                look.recipe.movements().len() <= MAX_MOVEMENTS,
                "{}",
                look.id
            );
            assert_eq!(
                sanitized.movements(),
                look.recipe.movements(),
                "{}",
                look.id
            );
        }
    }
}
