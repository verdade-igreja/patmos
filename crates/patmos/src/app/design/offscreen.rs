//! The design screens drawn into a texture: the same PNGs as the window makes, with no window.

use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};
use eframe::{egui, wgpu};

use super::{draw_screen, file_name, here_at, look_preview_recipe, registry, shot_count};

/// What eframe's surface uses on a Mac apart from the order of the channels: not sRGB.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// How long the backdrop's shader may take to compile.
const SHADER_WAIT: Duration = Duration::from_secs(20);
const FRAME_SECS: f64 = 1.0 / 60.0;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

pub(super) fn save(shown: &[usize], dir: &Path) -> Result<(), String> {
    let mut gpu = Gpu::new()?;
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let mut time = 0.0;
    for step in 0..shot_count(shown) {
        let here = here_at(shown, step);
        let size = egui::vec2(here.frame.w, here.frame.h);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut image = None;
        for frame in 0..=patmos_kit::shots::SETTLE_FRAMES {
            time += FRAME_SECS;
            let input = egui::RawInput {
                screen_rect: Some(rect),
                time: Some(time),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| draw_screen(ui, here, rect));
            let last = frame == patmos_kit::shots::SETTLE_FRAMES;
            image = gpu.paint(&ctx, output, size, last)?;
        }
        let image = image.ok_or("nothing was drawn")?;
        let path = dir.join(file_name(
            registry()[here.registry].name,
            here.state,
            here.lang_tag,
            here.frame.tag,
        ));
        patmos_kit::shots::save_png(&path, &image)
            .map_err(|err| format!("{}: {err}", path.display()))?;
        println!("{}", path.display());
    }
    Ok(())
}

impl Gpu {
    fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .map_err(|err| err.to_string())?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|err| err.to_string())?;
        let mut renderer = Renderer::new(&device, FORMAT, RendererOptions::default());
        // The engine the operator window has, so a moving look paints here too.
        let engine = patmos_backdrop::Engine::new(&device, FORMAT, || {});
        let look = look_preview_recipe();
        engine.warm(&look);
        let since = Instant::now();
        while !engine.ready(&look) {
            if since.elapsed() > SHADER_WAIT {
                return Err("the backdrop's shader did not compile".to_owned());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        renderer.callback_resources.insert(engine);
        Ok(Self {
            device,
            queue,
            renderer,
        })
    }

    /// Applies the frame's textures and, when `read`, draws it and reads it back.
    fn paint(
        &mut self,
        ctx: &egui::Context,
        mut output: egui::FullOutput,
        size: egui::Vec2,
        read: bool,
    ) -> Result<Option<egui::ColorImage>, String> {
        for (id, deltas) in output.textures_delta.set.drain() {
            for delta in deltas {
                self.renderer
                    .update_texture(&self.device, &self.queue, id, &delta);
            }
        }
        let shapes = std::mem::take(&mut output.shapes);
        let image = if read {
            Some(self.draw(&ctx.tessellate(shapes, output.pixels_per_point), size)?)
        } else {
            None
        };
        for id in output.textures_delta.free.drain() {
            self.renderer.free_texture(&id);
        }
        Ok(image)
    }

    fn draw(
        &mut self,
        jobs: &[egui::ClippedPrimitive],
        size: egui::Vec2,
    ) -> Result<egui::ColorImage, String> {
        let (width, height) = (size.x.round() as u32, size.y.round() as u32);
        let extent = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("patmos-design"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let stride = (width * 4).div_ceil(align) * align;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("patmos-design-readback"),
            size: u64::from(stride) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let screen = ScreenDescriptor {
            size_in_pixels: [width, height],
            pixels_per_point: 1.0,
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut commands =
            self.renderer
                .update_buffers(&self.device, &self.queue, &mut encoder, jobs, &screen);
        let view = texture.create_view(&Default::default());
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("patmos-design"),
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
            self.renderer
                .render(&mut pass.forget_lifetime(), jobs, &screen);
        }
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(height),
                },
            },
            extent,
        );
        commands.push(encoder.finish());
        self.queue.submit(commands);
        let slice = buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|err| err.to_string())?;
        receiver
            .recv()
            .map_err(|err| err.to_string())?
            .map_err(|err| err.to_string())?;
        let data = slice.get_mapped_range().map_err(|err| err.to_string())?;
        let row = width as usize * 4;
        let mut bytes = Vec::with_capacity(row * height as usize);
        for line in data.chunks(stride as usize) {
            bytes.extend_from_slice(&line[..row]);
        }
        Ok(egui::ColorImage::from_rgba_premultiplied(
            [width as usize, height as usize],
            &bytes,
        ))
    }
}
