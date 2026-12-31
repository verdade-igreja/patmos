//! The pictures of the draft: real fundos animados, painted once, and a few drawn landscapes.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use eframe::egui::{self, ColorImage, Rect, TextureHandle, TextureOptions};
use patmos_backdrop::Stills;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Picture {
    Black,
    /// A shipped look, by its Portuguese name.
    Look(&'static str),
    /// The same movement in the colours of another look.
    Tinted(&'static str, &'static str),
    /// One of [`LANDS`].
    Land(usize),
}

const W: usize = Stills::WIDTH as usize;
const H: usize = Stills::HEIGHT as usize;

type Rgb = [f32; 3];

/// Sky above, sky at the horizon, sun, the hills, and how far across the sun is.
const LANDS: [(Rgb, Rgb, Rgb, Rgb, f32); 4] = [
    (
        [28.0, 52.0, 92.0],
        [214.0, 150.0, 104.0],
        [255.0, 222.0, 168.0],
        [18.0, 30.0, 48.0],
        0.72,
    ),
    (
        [84.0, 40.0, 30.0],
        [232.0, 168.0, 96.0],
        [255.0, 232.0, 184.0],
        [44.0, 24.0, 18.0],
        0.3,
    ),
    (
        [70.0, 120.0, 128.0],
        [214.0, 224.0, 178.0],
        [255.0, 250.0, 214.0],
        [24.0, 56.0, 38.0],
        0.5,
    ),
    (
        [38.0, 84.0, 122.0],
        [176.0, 214.0, 220.0],
        [250.0, 252.0, 246.0],
        [18.0, 52.0, 68.0],
        0.4,
    ),
];

/// One device for every look.
static STILLS: LazyLock<Option<Mutex<Stills>>> =
    LazyLock::new(|| Stills::new().ok().map(Mutex::new));
/// Pixels by picture. A look takes the GPU a moment, and every state shows the same ones.
static PIXELS: LazyLock<Mutex<HashMap<Picture, Vec<u8>>>> = LazyLock::new(Mutex::default);

/// `None` for black: there is nothing to paint over it.
pub(super) fn texture(ctx: &egui::Context, picture: Picture) -> Option<TextureHandle> {
    if picture == Picture::Black {
        return None;
    }
    let id = egui::Id::unique(("library-draft", picture));
    if let Some(done) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(done);
    }
    let mut kept = PIXELS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let bytes = kept.entry(picture).or_insert_with(|| pixels(picture));
    let image = ColorImage::from_rgba_unmultiplied([W, H], bytes);
    let handle = ctx.load_texture("library-draft", image, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

fn pixels(picture: Picture) -> Vec<u8> {
    match picture {
        Picture::Black => vec![0; W * H * 4],
        Picture::Land(index) => land(index),
        Picture::Look(name) => look(name, name).unwrap_or_else(|| land(3)),
        Picture::Tinted(name, colours) => look(name, colours).unwrap_or_else(|| land(3)),
    }
}

/// `None` without a GPU: the tests run on machines that have none.
fn look(name: &str, colours: &str) -> Option<Vec<u8>> {
    if cfg!(test) {
        return None;
    }
    let find = |wanted: &str| {
        patmos_backdrop::presets()
            .iter()
            .find(|preset| preset.pt == wanted)
    };
    let mut recipe = find(name)?.recipe();
    recipe.colors = find(colours)?.recipe().colors;
    let stills = STILLS.as_ref()?.lock().ok()?;
    stills.render(&recipe).ok()
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

/// A sky, a sun and three rows of hills.
fn land(index: usize) -> Vec<u8> {
    let (top, low, sun, hill, sun_x) = LANDS[index];
    let mut out = Vec::with_capacity(W * H * 4);
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 / W as f32, y as f32 / H as f32);
            let mut colour = mix(top, low, (v / 0.68).powf(1.4));
            let far = ((u - sun_x) * 16.0 / 9.0).hypot(v - 0.46);
            colour = mix(colour, sun, (1.0 - far / 0.5).max(0.0).powi(2) * 0.6);
            colour = mix(colour, sun, (0.085 - far) * 120.0);
            for (row, base) in [0.62_f32, 0.72, 0.84].into_iter().enumerate() {
                let k = row as f32;
                let wave = (u * (5.0 + k * 2.3) + k * 1.9).sin() * 0.045
                    + (u * (13.0 - k * 2.0) + k).sin() * 0.018;
                let near = 0.35 + k * 0.325;
                colour = mix(colour, mix(low, hill, near), (v - base - wave) * H as f32);
            }
            out.extend(colour.map(|c| c.clamp(0.0, 255.0) as u8));
            out.push(u8::MAX);
        }
    }
    out
}

/// Fills `rect`, cut to its shape, with round corners.
pub(super) fn paint(ui: &egui::Ui, rect: Rect, picture: Picture, corner: u8) {
    let Some(handle) = texture(ui.ctx(), picture) else {
        return;
    };
    // The texture is 16:9. A wider or taller rectangle shows the middle of it.
    let shape = rect.width() / rect.height() * 9.0 / 16.0;
    let (w, h) = if shape > 1.0 {
        (1.0, 1.0 / shape)
    } else {
        (shape, 1.0)
    };
    let uv = Rect::from_center_size(egui::pos2(0.5, 0.5), egui::vec2(w, h));
    egui::Image::from_texture(&handle)
        .uv(uv)
        .corner_radius(corner)
        .paint_at(ui, rect);
}
