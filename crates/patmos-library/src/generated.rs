//! Shipped still backgrounds, painted from recipes. No image files ship with the app.

use rusqlite::OptionalExtension;

use crate::error::sqlite;
use crate::{LibraryError, MediaId};

use super::Library;

/// Output size of every generated still.
pub const STILL_WIDTH: u32 = 1920;
/// Output size of every generated still.
pub const STILL_HEIGHT: u32 = 1080;

/// One shipped still: colours, edge darkening, and names in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub id: &'static str,
    pub name_pt: &'static str,
    pub name_en: &'static str,
    pub top: [u8; 3],
    pub bottom: [u8; 3],
    /// How dark the edges are, 0 (none) to 255 (black).
    pub edge: u8,
}

/// The recipes this version ships. A later version may append more.
///
/// The first twelve use the richer hues of the design Imagens tiles and the animated
/// samples: flats and soft two-colour gradients. Wheat and sand are darkened only as
/// far as white lyrics need (4.5:1). The twelve dark stills follow. Edges darken a
/// little so a lyric sits on a quieter rim.
const RECIPES: &[Recipe] = &[
    Recipe {
        id: "ceu",
        name_pt: "Céu",
        name_en: "Sky",
        top: [70, 110, 160],
        bottom: [70, 110, 160],
        edge: 40,
    },
    Recipe {
        id: "dourado",
        name_pt: "Dourado",
        name_en: "Gold",
        top: [141, 114, 44],
        bottom: [88, 70, 26],
        edge: 48,
    },
    Recipe {
        id: "marinho",
        name_pt: "Marinho",
        name_en: "Marine",
        top: [30, 90, 130],
        bottom: [30, 90, 130],
        edge: 40,
    },
    Recipe {
        id: "azul",
        name_pt: "Azul",
        name_en: "Blue",
        top: [40, 90, 180],
        bottom: [22, 48, 110],
        edge: 48,
    },
    Recipe {
        id: "verde",
        name_pt: "Verde",
        name_en: "Green",
        top: [50, 110, 55],
        bottom: [50, 110, 55],
        edge: 40,
    },
    Recipe {
        id: "terracota",
        name_pt: "Terracota",
        name_en: "Terracotta",
        top: [120, 70, 40],
        bottom: [120, 70, 40],
        edge: 40,
    },
    Recipe {
        id: "bege",
        name_pt: "Bege",
        name_en: "Beige",
        top: [131, 116, 87],
        bottom: [131, 116, 87],
        edge: 40,
    },
    Recipe {
        id: "outono",
        name_pt: "Outono",
        name_en: "Autumn",
        top: [140, 80, 30],
        bottom: [90, 48, 18],
        edge: 48,
    },
    Recipe {
        id: "horizonte",
        name_pt: "Horizonte",
        name_en: "Horizon",
        top: [70, 110, 160],
        bottom: [35, 70, 140],
        edge: 48,
    },
    Recipe {
        id: "oliva",
        name_pt: "Oliva",
        name_en: "Olive",
        top: [70, 95, 45],
        bottom: [70, 95, 45],
        edge: 40,
    },
    Recipe {
        id: "poente",
        name_pt: "Poente",
        name_en: "Sunset",
        top: [150, 80, 50],
        bottom: [80, 36, 24],
        edge: 48,
    },
    Recipe {
        id: "turquesa",
        name_pt: "Turquesa",
        name_en: "Turquoise",
        top: [30, 131, 126],
        bottom: [12, 60, 70],
        edge: 48,
    },
    Recipe {
        id: "noite",
        name_pt: "Noite",
        name_en: "Night",
        top: [8, 12, 28],
        bottom: [8, 12, 28],
        edge: 48,
    },
    Recipe {
        id: "carvao",
        name_pt: "Carvão",
        name_en: "Charcoal",
        top: [22, 22, 24],
        bottom: [22, 22, 24],
        edge: 40,
    },
    Recipe {
        id: "ardosia",
        name_pt: "Ardósia",
        name_en: "Slate",
        top: [24, 30, 38],
        bottom: [24, 30, 38],
        edge: 40,
    },
    Recipe {
        id: "vinho",
        name_pt: "Vinho",
        name_en: "Wine",
        top: [48, 12, 22],
        bottom: [18, 6, 12],
        edge: 56,
    },
    Recipe {
        id: "floresta",
        name_pt: "Floresta",
        name_en: "Forest",
        top: [10, 28, 18],
        bottom: [4, 12, 8],
        edge: 56,
    },
    Recipe {
        id: "oceano",
        name_pt: "Oceano",
        name_en: "Ocean",
        top: [8, 28, 40],
        bottom: [4, 12, 20],
        edge: 56,
    },
    Recipe {
        id: "crepusculo",
        name_pt: "Crepúsculo",
        name_en: "Dusk",
        top: [28, 16, 42],
        bottom: [10, 6, 18],
        edge: 56,
    },
    Recipe {
        id: "ambar",
        name_pt: "Âmbar",
        name_en: "Amber",
        top: [42, 24, 10],
        bottom: [16, 8, 4],
        edge: 56,
    },
    Recipe {
        id: "musgo",
        name_pt: "Musgo",
        name_en: "Moss",
        top: [22, 32, 16],
        bottom: [8, 14, 6],
        edge: 56,
    },
    Recipe {
        id: "indigo",
        name_pt: "Índigo",
        name_en: "Indigo",
        top: [16, 18, 48],
        bottom: [6, 8, 22],
        edge: 56,
    },
    Recipe {
        id: "brasa",
        name_pt: "Brasa",
        name_en: "Ember",
        top: [42, 14, 12],
        bottom: [16, 6, 6],
        edge: 56,
    },
    Recipe {
        id: "nevoa",
        name_pt: "Névoa",
        name_en: "Mist",
        top: [28, 32, 40],
        bottom: [12, 14, 20],
        edge: 48,
    },
];

/// Bayer 8×8, values 0..63. Ordered dither, so the same recipe always paints the same bytes.
const BAYER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

/// The recipes this version ships. A later version may append more.
pub fn recipes() -> &'static [Recipe] {
    RECIPES
}

/// The recipe with this id, when this version still ships it.
pub fn recipe_by_id(id: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.id == id)
}

/// The name a shipped still shows in `en` or pt-BR. A renamed file keeps the stored name.
pub fn shown_name(recipe: Option<&str>, stored: &str, en: bool) -> String {
    let Some(recipe) = recipe.and_then(recipe_by_id) else {
        return stored.to_owned();
    };
    if stored == recipe.name_pt || stored == recipe.name_en {
        if en {
            recipe.name_en.to_owned()
        } else {
            recipe.name_pt.to_owned()
        }
    } else {
        stored.to_owned()
    }
}

/// PNG bytes of `recipe` at [`STILL_WIDTH`]×[`STILL_HEIGHT`]. The same recipe always
/// gives the same bytes.
pub fn paint_png(recipe: &Recipe) -> Result<Vec<u8>, LibraryError> {
    let rgb = paint_rgb(recipe);
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png);
    image::ImageEncoder::write_image(
        encoder,
        &rgb,
        STILL_WIDTH,
        STILL_HEIGHT,
        image::ExtendedColorType::Rgb8,
    )
    .map_err(|err| LibraryError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err)))?;
    Ok(png)
}

/// RGB bytes of `recipe`, row-major, three bytes a pixel.
pub fn paint_rgb(recipe: &Recipe) -> Vec<u8> {
    let mut rgb = vec![0u8; (STILL_WIDTH * STILL_HEIGHT * 3) as usize];
    let last_y = (STILL_HEIGHT - 1).max(1);
    let last_x = (STILL_WIDTH - 1).max(1);
    for y in 0..STILL_HEIGHT {
        for x in 0..STILL_WIDTH {
            let mut pixel = [
                lerp(recipe.top[0], recipe.bottom[0], y, last_y),
                lerp(recipe.top[1], recipe.bottom[1], y, last_y),
                lerp(recipe.top[2], recipe.bottom[2], y, last_y),
            ];
            darken_edge(&mut pixel, x, y, last_x, last_y, recipe.edge);
            dither(&mut pixel, x, y);
            let i = ((y * STILL_WIDTH + x) * 3) as usize;
            rgb[i] = pixel[0];
            rgb[i + 1] = pixel[1];
            rgb[i + 2] = pixel[2];
        }
    }
    rgb
}

fn lerp(top: u8, bottom: u8, y: u32, last: u32) -> u8 {
    let top = u32::from(top);
    let bottom = u32::from(bottom);
    ((top * (last - y) + bottom * y) / last) as u8
}

fn darken_edge(pixel: &mut [u8; 3], x: u32, y: u32, last_x: u32, last_y: u32, edge: u8) {
    if edge == 0 {
        return;
    }
    let dx = x.min(last_x - x);
    let dy = y.min(last_y - y);
    // Ease-out on each axis, combined so the corner has no crease and the inner
    // edge has no slope jump. At the middle of a side only one axis contributes,
    // and the square stays at or under the old linear ramp.
    let ax = axis_darkening(dx);
    let ay = axis_darkening(dy);
    let combined = 255 - (255 - ax) * (255 - ay) / 255;
    if combined == 0 {
        return;
    }
    let amount = u32::from(edge) * combined / 255;
    for channel in pixel.iter_mut() {
        *channel = (u32::from(*channel) * (255 - amount) / 255) as u8;
    }
}

/// Darkening on one axis, 0 at `EDGE_REACH` and beyond, 255 on the rim.
fn axis_darkening(dist: u32) -> u32 {
    if dist >= EDGE_REACH {
        return 0;
    }
    let fall = EDGE_REACH - dist;
    fall * fall * 255 / (EDGE_REACH * EDGE_REACH)
}

/// How far in from each side the vignette reaches.
const EDGE_REACH: u32 = 280;

fn dither(pixel: &mut [u8; 3], x: u32, y: u32) {
    let threshold = BAYER[(y % 8) as usize][(x % 8) as usize];
    // ±1 around the threshold, so a long run of one value breaks up.
    let delta: i16 = if threshold < 32 { -1 } else { 1 };
    for channel in pixel.iter_mut() {
        *channel = (i16::from(*channel) + delta).clamp(0, 255) as u8;
    }
}

impl Library {
    /// Paints every recipe this library has not yet recorded, stores the files, and
    /// records which recipe made each file. A recipe already recorded is left alone,
    /// even when its file was deleted. Returns how many files were added.
    ///
    /// Painting and PNG encoding happen here. Call this off the window thread.
    pub fn ensure_generated_stills(&mut self) -> Result<usize, LibraryError> {
        let mut pending = Vec::new();
        for recipe in recipes() {
            if !self.generated_recorded(recipe.id)? {
                pending.push(*recipe);
            }
        }
        let mut added = 0;
        for recipe in pending {
            if self.generated_recorded(recipe.id)? {
                continue;
            }
            self.store_generated(&recipe)?;
            added += 1;
        }
        Ok(added)
    }

    /// [`Library::ensure_generated_stills`] for a library other threads use.
    ///
    /// Painting, PNG encoding, and the import copy happen without the lock. The lock
    /// is taken only for the short writes.
    pub fn ensure_generated_stills_shared(
        library: &std::sync::Mutex<Library>,
    ) -> Result<usize, LibraryError> {
        let (pending, dir) = {
            let library = library
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut pending = Vec::new();
            for recipe in recipes() {
                if !library.generated_recorded(recipe.id)? {
                    pending.push(*recipe);
                }
            }
            (pending, library.media_dir())
        };
        let mut added = 0;
        for recipe in pending {
            let png = paint_png(&recipe)?;
            let scratch = write_scratch(&dir, &recipe, &png)?;
            let id = match Library::import_media_shared(library, &scratch) {
                Ok(id) => id,
                Err(err) => {
                    let _ = std::fs::remove_file(&scratch);
                    return Err(err);
                }
            };
            let mut library = library
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if library.generated_recorded(recipe.id)? {
                continue;
            }
            library.finish_generated(&recipe, id)?;
            added += 1;
        }
        Ok(added)
    }

    fn generated_recorded(&self, recipe: &str) -> Result<bool, LibraryError> {
        let found: Option<String> = self
            .conn
            .query_row(
                "SELECT recipe FROM generated_stills WHERE recipe = ?1",
                [recipe],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?;
        Ok(found.is_some())
    }

    fn store_generated(&mut self, recipe: &Recipe) -> Result<MediaId, LibraryError> {
        let png = paint_png(recipe)?;
        self.store_generated_png(recipe, &png)
    }

    fn store_generated_png(
        &mut self,
        recipe: &Recipe,
        png: &[u8],
    ) -> Result<MediaId, LibraryError> {
        let scratch = write_scratch(&self.media_dir(), recipe, png)?;
        let id = match self.import_media(&scratch) {
            Ok(id) => id,
            Err(err) => {
                let _ = std::fs::remove_file(&scratch);
                return Err(err);
            }
        };
        self.finish_generated(recipe, id)
    }

    fn finish_generated(&mut self, recipe: &Recipe, id: MediaId) -> Result<MediaId, LibraryError> {
        self.rename_media(id, recipe.name_pt)?;
        self.conn
            .execute(
                "UPDATE media SET recipe = ?1 WHERE id = ?2",
                rusqlite::params![recipe.id, id.0],
            )
            .map_err(sqlite)?;
        if let Some(fundos) = self.playlists()?.into_iter().find(|list| list.builtin) {
            self.add_to_playlist(fundos.id, id)?;
        }
        self.conn
            .execute(
                "INSERT INTO generated_stills (recipe, media_id) VALUES (?1, ?2)",
                rusqlite::params![recipe.id, id.0],
            )
            .map_err(sqlite)?;
        Ok(id)
    }
}

fn write_scratch(
    dir: &std::path::Path,
    recipe: &Recipe,
    png: &[u8],
) -> Result<std::path::PathBuf, LibraryError> {
    std::fs::create_dir_all(dir).map_err(LibraryError::Io)?;
    let scratch = dir.join(format!("generated-{}.png", recipe.id));
    std::fs::write(&scratch, png).map_err(LibraryError::Io)?;
    Ok(scratch)
}
