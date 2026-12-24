//! A looping video of one recipe, rendered on its own device.
//!
//! The projector keeps the device it is already drawing with. This one is created for the
//! export and dropped when the file is finished, so a long encode cannot stall the live pass.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::gpu::{Engine, Uniforms};
use crate::recipe::Recipe;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// 1080p is a lyric screen. The church wall's wide frame is not the projector.
pub const WIDTH: u32 = 1920;
pub const HEIGHT: u32 = 1080;
pub const FPS: u32 = 24;

/// Why an export stopped. The string is a log line, not a sentence for the operator.
#[derive(Debug)]
pub enum ExportError {
    Gpu(String),
    NoFfmpeg(String),
    Encode(String),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gpu(text) | Self::NoFfmpeg(text) | Self::Encode(text) => f.write_str(text),
        }
    }
}

/// How many frames cover one loop at `fps`.
pub fn frame_count(recipe: &Recipe, fps: u32) -> u32 {
    let frames = (recipe.loop_seconds * fps as f32).round() as u32;
    frames.max(2)
}

/// Render `recipe` and write an h264 mp4 to `path`. `progress` is `(done, total)`.
pub fn export_video(
    recipe: &Recipe,
    path: &Path,
    progress: impl Fn(u32, u32),
) -> Result<(), ExportError> {
    let recipe = recipe.clone().sanitized();
    let total = frame_count(&recipe, FPS);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|err| ExportError::Encode(err.to_string()))?;
    }
    let offline = Offline::new(WIDTH, HEIGHT)?;
    let mut child = Command::new(ffmpeg_bin())
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
        ])
        .args([
            "-s",
            &format!("{WIDTH}x{HEIGHT}"),
            "-r",
            &FPS.to_string(),
            "-i",
            "-",
        ])
        .args([
            "-vf",
            "scale=out_color_matrix=bt709:out_range=tv",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "18",
            "-tune",
            "grain",
            "-pix_fmt",
            "yuv420p",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-color_range",
            "tv",
            "-movflags",
            "+faststart",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|err| ExportError::NoFfmpeg(err.to_string()))?;

    let Some(mut stderr) = child.stderr.take() else {
        let _ = child.wait();
        return Err(ExportError::Encode(
            "ffmpeg stderr was not piped".to_owned(),
        ));
    };
    let err_thread = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });

    let mut frame_err = None;
    let mut write_err = None;
    if let Some(mut stdin) = child.stdin.take() {
        progress(0, total);
        for index in 0..total {
            let phase = index as f32 / total as f32;
            let frame = match offline.render_frame(&recipe, phase) {
                Ok(frame) => frame,
                Err(err) => {
                    frame_err = Some(err);
                    break;
                }
            };
            if let Err(err) = stdin.write_all(&frame) {
                write_err = Some(err);
                break;
            }
            progress(index + 1, total);
        }
    } else {
        frame_err = Some(ExportError::Encode("ffmpeg stdin was not piped".to_owned()));
    }
    let status = child
        .wait()
        .map_err(|err| ExportError::Encode(err.to_string()))?;
    let log = err_thread.join().unwrap_or_default();
    if let Some(err) = frame_err {
        return Err(err);
    }
    if let Some(err) = write_err {
        return Err(ExportError::Encode(format!("{err}: {}", clip(&log))));
    }
    if !status.success() {
        return Err(ExportError::Encode(format!("{status}: {}", clip(&log))));
    }
    Ok(())
}

fn clip(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.chars().take(400).collect()
}

/// `FFMPEG_PATH`, else an ffmpeg next to the executable, else Homebrew on macOS, else `ffmpeg`.
fn ffmpeg_bin() -> PathBuf {
    if let Some(path) = std::env::var_os("FFMPEG_PATH") {
        return path.into();
    }
    let bundled = std::env::current_exe().ok().and_then(|exe| {
        Some(
            exe.parent()?
                .join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX)),
        )
    });
    if let Some(path) = bundled.filter(|path| path.is_file()) {
        return path;
    }
    if cfg!(target_os = "macos") {
        for path in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"] {
            if Path::new(path).is_file() {
                return path.into();
            }
        }
    }
    PathBuf::from("ffmpeg")
}

/// Still pictures of looks, for the tiles of the Fundo animado page. One device, made once,
/// and one small frame per call: a tile does not move, so it costs the GPU nothing after this.
pub struct Stills {
    offline: Offline,
}

impl Stills {
    /// The frame size, in pixels. A tile is about this big on a 1080p operator screen.
    pub const WIDTH: u32 = 320;
    pub const HEIGHT: u32 = 180;
    /// Where in the loop a still is taken: past the fade-in of most scenes.
    pub const PHASE: f32 = 0.3;

    pub fn new() -> Result<Self, ExportError> {
        Ok(Self {
            offline: Offline::new(Self::WIDTH, Self::HEIGHT)?,
        })
    }

    /// RGBA bytes, `WIDTH` × `HEIGHT`, of `recipe` at [`Self::PHASE`].
    pub fn render(&self, recipe: &Recipe) -> Result<Vec<u8>, ExportError> {
        self.offline
            .render_frame(&recipe.clone().sanitized(), Self::PHASE)
    }
}

struct Offline {
    device: wgpu::Device,
    queue: wgpu::Queue,
    engine: Engine,
    texture: wgpu::Texture,
    buffer: wgpu::Buffer,
    width: u32,
    height: u32,
    padded_bpr: u32,
}

impl Offline {
    fn new(width: u32, height: u32) -> Result<Self, ExportError> {
        let instance = wgpu::Instance::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .map_err(|err| ExportError::Gpu(err.to_string()))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|err| ExportError::Gpu(err.to_string()))?;
        let engine = Engine::new(&device, FORMAT, || {});
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("patmos-backdrop-export"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bpr = (width * 4).div_ceil(align) * align;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("patmos-backdrop-readback"),
            size: padded_bpr as u64 * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Ok(Self {
            device,
            queue,
            engine,
            texture,
            buffer,
            width,
            height,
            padded_bpr,
        })
    }

    fn render_frame(&self, recipe: &Recipe, phase: f32) -> Result<Vec<u8>, ExportError> {
        let uniforms = Uniforms::new(recipe, self.width, self.height, phase);
        self.engine.compile_now(&uniforms);
        let slot = self.engine.write(&self.queue, &uniforms);
        let view = self.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("patmos-backdrop-export"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.engine.draw(&mut pass, slot, &uniforms);
        }
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_bpr),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);
        let slice = self.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|err| ExportError::Gpu(err.to_string()))?;
        rx.recv()
            .map_err(|err| ExportError::Gpu(err.to_string()))?
            .map_err(|err| ExportError::Gpu(err.to_string()))?;
        let data = slice
            .get_mapped_range()
            .map_err(|err| ExportError::Gpu(err.to_string()))?;
        let row = (self.width * 4) as usize;
        let mut out = Vec::with_capacity(row * self.height as usize);
        for y in 0..self.height as usize {
            let start = y * self.padded_bpr as usize;
            out.extend_from_slice(&data[start..start + row]);
        }
        drop(data);
        self.buffer.unmap();
        // Drain the map before the next submit. Leaving it queued has killed the
        // Windows driver after a long export (STATUS_ACCESS_VIOLATION).
        let _ = self.device.poll(wgpu::PollType::Poll);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a GPU"]
    fn a_still_is_the_tile_size_and_not_black() {
        let stills = Stills::new().expect("gpu");
        let pixels = stills.render(&Recipe::default()).expect("render");
        assert_eq!(pixels.len(), (Stills::WIDTH * Stills::HEIGHT * 4) as usize);
        assert!(
            pixels
                .chunks(4)
                .any(|px| px[0] > 8 || px[1] > 8 || px[2] > 8)
        );
    }

    /// One shader with every scene took 48 s on Linux with an Intel GPU and froze the app.
    /// Run with `MESA_SHADER_CACHE_DISABLE=true`, or a second run proves nothing.
    #[test]
    #[ignore = "needs a GPU"]
    fn every_scene_draws_and_none_takes_seconds_to_compile() {
        let stills = Stills::new().expect("gpu");
        for scene in 0..crate::SCENES.len() as u32 {
            let recipe = Recipe {
                scene,
                brightness: 1.0,
                ..Recipe::default()
            };
            let started = std::time::Instant::now();
            let pixels = stills.render(&recipe).expect("render");
            assert!(started.elapsed().as_secs() < 5, "scene {scene} is slow");
            assert!(
                pixels
                    .chunks(4)
                    .any(|px| px[0] > 8 || px[1] > 8 || px[2] > 40),
                "scene {scene} is blank"
            );
        }
    }

    #[test]
    fn one_loop_is_one_frame_per_step_and_never_a_single_frame() {
        let recipe = Recipe {
            loop_seconds: 16.0,
            ..Recipe::default()
        };
        assert_eq!(frame_count(&recipe, 24), 384);
        let short = Recipe {
            loop_seconds: 0.01,
            ..Recipe::default()
        };
        assert_eq!(frame_count(&short, 24), 2);
    }

    #[test]
    fn ffmpeg_lookup_returns_a_path() {
        assert!(!ffmpeg_bin().as_os_str().is_empty());
    }
}
