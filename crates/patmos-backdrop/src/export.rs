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

/// Rows the card draws at once. The projector's frame waits behind whatever the card already
/// has, and a whole 4K frame of a heavy look takes about 30 ms. Bands of 256 rows still left
/// a few frames waiting 60 ms.
const BAND: u32 = 128;

/// H.264 in an mp4, or ProRes in a mov. HAP is not offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExportFormat {
    #[default]
    H264,
    ProRes,
}

impl ExportFormat {
    /// `.mp4` or `.mov`.
    pub fn extension(self) -> &'static str {
        match self {
            Self::H264 => "mp4",
            Self::ProRes => "mov",
        }
    }
}

/// Size, frame rate and codec of one export. The default is today's 1920×1080, 24 fps, H.264.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOptions {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub format: ExportFormat,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            width: WIDTH,
            height: HEIGHT,
            fps: FPS,
            format: ExportFormat::H264,
        }
    }
}

/// Both sides even, each at least 2. H.264 needs that; ProRes accepts it too.
pub fn even_size(width: u32, height: u32) -> (u32, u32) {
    (even_down(width), even_down(height))
}

fn even_down(side: u32) -> u32 {
    side.max(2) & !1
}

/// Whether a texture of this size can be created on a device whose longest side is `max_side`.
pub fn size_fits_gpu(width: u32, height: u32, max_side: u32) -> bool {
    width > 0 && height > 0 && width <= max_side && height <= max_side
}

/// Why an export stopped. The string is a log line, not a sentence for the operator.
#[derive(Debug)]
pub enum ExportError {
    Gpu(String),
    /// The frame is larger than this GPU can render.
    TooLarge {
        width: u32,
        height: u32,
        max_side: u32,
    },
    NoFfmpeg(String),
    Encode(String),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gpu(text) | Self::NoFfmpeg(text) | Self::Encode(text) => f.write_str(text),
            Self::TooLarge {
                width,
                height,
                max_side,
            } => write!(
                f,
                "{width}x{height} is larger than this GPU can render ({max_side})"
            ),
        }
    }
}

/// How many frames cover one loop at `fps`.
pub fn frame_count(recipe: &Recipe, fps: u32) -> u32 {
    let frames = (recipe.loop_seconds * fps as f32).round() as u32;
    frames.max(2)
}

/// The ffmpeg argument list for `options`, ending with `path`.
pub fn ffmpeg_args(options: &ExportOptions, path: &Path) -> Vec<String> {
    let (width, height) = even_size(options.width, options.height);
    let fps = options.fps.max(1);
    let mut args = vec![
        "-y".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-f".to_owned(),
        "rawvideo".to_owned(),
        "-pix_fmt".to_owned(),
        "rgba".to_owned(),
        "-s".to_owned(),
        format!("{width}x{height}"),
        "-r".to_owned(),
        fps.to_string(),
        "-i".to_owned(),
        "-".to_owned(),
    ];
    args.extend(
        codec_args(options.format)
            .iter()
            .map(|flag| (*flag).to_owned()),
    );
    args.push(path.to_string_lossy().into_owned());
    args
}

/// Codec flags. H.264 keeps Patmos's veryfast and CRF 18. ProRes is church-backdrop's
/// `prores_ks`, profile 3, `yuv422p10le`.
fn codec_args(format: ExportFormat) -> &'static [&'static str] {
    match format {
        ExportFormat::H264 => &[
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
        ],
        ExportFormat::ProRes => &[
            "-vf",
            "scale=out_color_matrix=bt709:out_range=tv",
            "-c:v",
            "prores_ks",
            "-profile:v",
            "3",
            "-pix_fmt",
            "yuv422p10le",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
        ],
    }
}

/// Render `recipe` and write a video to `path`. `progress` is `(done, total)`.
pub fn export_video(
    recipe: &Recipe,
    path: &Path,
    options: ExportOptions,
    progress: impl Fn(u32, u32),
) -> Result<(), ExportError> {
    let recipe = recipe.clone().sanitized();
    let (width, height) = even_size(options.width, options.height);
    let fps = options.fps.max(1);
    let total = frame_count(&recipe, fps);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|err| ExportError::Encode(err.to_string()))?;
    }
    let offline = Offline::new(width, height)?;
    let mut child = Command::new(ffmpeg_bin())
        .args(ffmpeg_args(
            &ExportOptions {
                width,
                height,
                fps,
                format: options.format,
            },
            path,
        ))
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

/// Whether [`export_video`] can find the ffmpeg it runs. It looks at files only.
pub fn ffmpeg_available() -> bool {
    let bin = ffmpeg_bin();
    if bin.components().count() > 1 {
        return bin.is_file();
    }
    let name = format!("ffmpeg{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(&name).is_file()))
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

/// RGBA bytes, [`WIDTH`] × [`HEIGHT`], of `recipe` at [`Stills::PHASE`]: the picture "Criar
/// imagem" keeps. It makes its own device, so call it from a thread of its own.
pub fn full_still(recipe: &Recipe) -> Result<Vec<u8>, ExportError> {
    Offline::new(WIDTH, HEIGHT)?.render_frame(&recipe.clone().sanitized(), Stills::PHASE)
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
        let max_side = device.limits().max_texture_dimension_2d;
        if !size_fits_gpu(width, height, max_side) {
            return Err(ExportError::TooLarge {
                width,
                height,
                max_side,
            });
        }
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

    fn wait(&self) -> Result<(), ExportError> {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map(drop)
            .map_err(|err| ExportError::Gpu(err.to_string()))
    }

    fn render_frame(&self, recipe: &Recipe, phase: f32) -> Result<Vec<u8>, ExportError> {
        self.render_in_bands(recipe, phase, BAND)
    }

    /// Draws the frame `band` rows at a time, waiting for each before sending the next.
    fn render_in_bands(
        &self,
        recipe: &Recipe,
        phase: f32,
        band: u32,
    ) -> Result<Vec<u8>, ExportError> {
        let uniforms = Uniforms::new(recipe, self.width, self.height, phase);
        self.engine.compile_now(&uniforms);
        let drawn = self.engine.prepare_full(&self.queue, &uniforms);
        let view = self.texture.create_view(&Default::default());
        let mut top = 0;
        let mut encoder = loop {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("patmos-backdrop-export"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: if top == 0 {
                                wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                            } else {
                                wgpu::LoadOp::Load
                            },
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                let rows = band.min(self.height - top);
                pass.set_scissor_rect(0, top, self.width, rows);
                self.engine.draw(&mut pass, &drawn);
                top += rows;
            }
            if top >= self.height {
                break encoder;
            }
            self.queue.submit([encoder.finish()]);
            self.wait()?;
        };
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
        self.wait()?;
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

    #[test]
    #[ignore = "needs a GPU"]
    fn a_frame_drawn_in_bands_is_the_frame_drawn_at_once() {
        // 700 rows: two whole bands and a short one.
        let offline = Offline::new(640, 700).expect("gpu");
        for look in crate::presets().iter().step_by(7) {
            let recipe = look.recipe().sanitized();
            let once = offline.render_in_bands(&recipe, 0.3, 700).expect("render");
            let banded = offline.render_frame(&recipe, 0.3).expect("render");
            assert!(once == banded, "{:?} differs", recipe.scene);
        }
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

    /// Today's encode: 1920×1080, 24 fps, H.264 veryfast CRF 18. The default choices must
    /// keep this list, including the output path at the end.
    #[test]
    fn default_choices_keep_todays_ffmpeg_arguments() {
        let path = Path::new("/tmp/look.mp4");
        let args = ffmpeg_args(&ExportOptions::default(), path);
        let expected: Vec<String> = [
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1920x1080",
            "-r",
            "24",
            "-i",
            "-",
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
            "/tmp/look.mp4",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        assert_eq!(args, expected);
    }

    #[test]
    fn prores_uses_church_backdrops_flags_and_a_mov() {
        let path = Path::new("/tmp/look.mov");
        let args = ffmpeg_args(
            &ExportOptions {
                width: 1920,
                height: 1080,
                fps: 24,
                format: ExportFormat::ProRes,
            },
            path,
        );
        assert!(args.windows(2).any(|pair| pair == ["-c:v", "prores_ks"]));
        assert!(args.windows(2).any(|pair| pair == ["-profile:v", "3"]));
        assert!(
            args.windows(2)
                .any(|pair| pair == ["-pix_fmt", "yuv422p10le"])
        );
        assert!(!args.iter().any(|flag| flag == "libx264" || flag == "hap"));
        assert_eq!(args.last().map(String::as_str), Some("/tmp/look.mov"));
        assert_eq!(ExportFormat::ProRes.extension(), "mov");
        assert_eq!(ExportFormat::H264.extension(), "mp4");
    }

    #[test]
    fn an_odd_projector_size_rounds_down_to_even() {
        assert_eq!(even_size(1921, 1081), (1920, 1080));
        assert_eq!(even_size(1, 1), (2, 2));
        let args = ffmpeg_args(
            &ExportOptions {
                width: 1921,
                height: 1081,
                fps: 30,
                format: ExportFormat::H264,
            },
            Path::new("a.mp4"),
        );
        assert!(args.windows(2).any(|pair| pair == ["-s", "1920x1080"]));
        assert!(args.windows(2).any(|pair| pair == ["-r", "30"]));
    }

    #[test]
    fn a_side_past_the_gpu_limit_does_not_fit() {
        assert!(!size_fits_gpu(100_000, 1080, 8192));
        assert!(!size_fits_gpu(1920, 100_000, 8192));
        assert!(size_fits_gpu(3840, 2160, 8192));
        assert!(size_fits_gpu(5760, 1200, 8192));
    }

    #[test]
    #[ignore = "needs a GPU and ffmpeg"]
    fn a_short_loop_exports_in_h264_and_in_prores() {
        let dir = std::env::temp_dir().join(format!("patmos-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let recipe = Recipe {
            loop_seconds: crate::MIN_LOOP_SECONDS,
            ..Recipe::default()
        };
        for (format, name, options) in [
            (
                ExportFormat::H264,
                "look.mp4",
                ExportOptions {
                    format: ExportFormat::H264,
                    ..ExportOptions::default()
                },
            ),
            (
                ExportFormat::ProRes,
                "look.mov",
                ExportOptions {
                    format: ExportFormat::ProRes,
                    ..ExportOptions::default()
                },
            ),
        ] {
            let _ = format;
            let path = dir.join(name);
            export_video(&recipe, &path, options, |_, _| {})
                .unwrap_or_else(|err| panic!("{name}: {err}"));
            assert!(path.is_file(), "{name} missing");
            assert!(
                std::fs::metadata(&path).expect("meta").len() > 0,
                "{name} empty"
            );
        }
    }

    #[test]
    #[ignore = "needs a GPU"]
    fn a_size_larger_than_the_gpu_is_an_error_not_a_crash() {
        match Offline::new(100_000, 100_000) {
            Err(ExportError::TooLarge { .. }) => {}
            Err(err) => panic!("expected a size notice, got {err}"),
            Ok(_) => panic!("a frame past the GPU limit was created"),
        }
    }
}
