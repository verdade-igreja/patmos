//! One fullscreen draw of the church-backdrop shader.
//!
//! Several previews can share the frame (the live monitor, the next slide, the Plugins
//! page). Each draw claims its own uniform slot, because egui uploads every callback
//! before any of them paints.
//!
//! Each set of scenes has a pipeline of its own, compiled off the UI thread: a compile may
//! take hundreds of milliseconds, and one shader with every scene took most of a minute on
//! Linux with an Intel GPU, which froze the app.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::recipe::{MAX_OVERLAYS, Recipe, parse_hex};
use crate::scaled::{Small, Stretch, drawn_size};
use bytemuck::{Pod, Zeroable};

const SLOTS: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Uniforms {
    res: [f32; 2],
    phase: f32,
    scene: u32,
    motion: u32,
    brightness: f32,
    vignette: f32,
    grain: f32,
    zoom: f32,
    seed: f32,
    overlay_count: u32,
    base_hue: f32,
    /// Top-left of the render area in framebuffer pixels (non-zero for a monitor preview).
    origin: [f32; 2],
    base_sat: f32,
    /// Layer opacity, 0..1. The shader premultiplies by this (`_spare` in the WGSL).
    opacity: f32,
    colors: [[f32; 4]; 4],
    ov_a: [[f32; 4]; MAX_OVERLAYS],
    ov_b: [[f32; 4]; MAX_OVERLAYS],
}

const _: () = assert!(std::mem::size_of::<Uniforms>() == 384);

impl Uniforms {
    /// `phase` is the position in the loop, 0.0..=1.0. 1.0 renders the same image as 0.0.
    pub fn new(recipe: &Recipe, width: u32, height: u32, phase: f32) -> Self {
        let mut colors = [[0.0; 4]; 4];
        for (slot, hex) in colors.iter_mut().zip(recipe.colors.iter()) {
            let [red, green, blue] = parse_hex(hex).unwrap_or([0.0; 3]);
            *slot = [red, green, blue, 1.0];
        }
        let (mut ov_a, mut ov_b) = ([[0.0; 4]; MAX_OVERLAYS], [[0.0; 4]; MAX_OVERLAYS]);
        for (index, overlay) in recipe.overlays.iter().take(MAX_OVERLAYS).enumerate() {
            ov_a[index] = [
                overlay.scene as f32,
                overlay.amount,
                overlay.zoom,
                overlay.seed,
            ];
            ov_b[index] = [
                overlay.speed as f32,
                overlay.hue.to_radians(),
                overlay.sat,
                0.0,
            ];
        }
        Self {
            res: [width as f32, height as f32],
            phase,
            scene: recipe.scene,
            motion: recipe.motion,
            brightness: recipe.brightness,
            vignette: recipe.vignette,
            grain: recipe.grain,
            zoom: recipe.zoom,
            seed: recipe.seed,
            overlay_count: recipe.overlays.len().min(MAX_OVERLAYS) as u32,
            origin: [0.0; 2],
            base_hue: recipe.hue.to_radians(),
            base_sat: recipe.sat,
            opacity: 1.0,
            colors,
            ov_a,
            ov_b,
        }
    }

    /// The scenes this draw needs, sorted and without repeats: the key of its pipeline.
    fn scenes(&self) -> Vec<u32> {
        let overlays = self.ov_a.iter().take(self.overlay_count as usize);
        scene_set(std::iter::once(self.scene).chain(overlays.map(|layer| layer[0] as u32)))
    }

    pub fn with_origin(mut self, origin: [f32; 2]) -> Self {
        self.origin = origin;
        self
    }

    /// Fade the picture toward black. 1 leaves the look as authored.
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }
}

fn scene_set(scenes: impl Iterator<Item = u32>) -> Vec<u32> {
    let mut set: Vec<u32> = scenes.collect();
    set.sort_unstable();
    set.dedup();
    set
}

struct Slot {
    buffer: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

/// What a pipeline is built from. The worker thread has its own handle.
struct Builder {
    device: wgpu::Device,
    format: wgpu::TextureFormat,
    /// Of the one bind group: the uniforms.
    uniforms: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
}

impl Builder {
    fn build(&self, scenes: &[u32]) -> wgpu::RenderPipeline {
        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("patmos-backdrop"),
                source: wgpu::ShaderSource::Wgsl(crate::packs::shader_source(scenes).into()),
            });
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("patmos-backdrop"),
                layout: Some(&self.layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.format,
                        // Premultiplied: opacity 1 replaces the black under a lyric line, and a
                        // fade toward a video blends instead of punching the previous picture out.
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
    }
}

#[derive(Default)]
struct Pipelines {
    ready: HashMap<Vec<u32>, wgpu::RenderPipeline>,
    /// Still to compile. The last one is next, so what is on screen passes what is only likely.
    wanted: Vec<Vec<u32>>,
    /// The set the worker is compiling.
    compiling: Option<Vec<u32>>,
    /// A worker thread is running. It ends when nothing is wanted.
    working: bool,
}

impl Pipelines {
    /// Every set asked for so far, compiled or not.
    fn known(&self) -> Vec<Vec<u32>> {
        let waiting = self.wanted.iter().chain(&self.compiling);
        self.ready.keys().chain(waiting).cloned().collect()
    }
}

type Wake = Arc<dyn Fn() + Send + Sync>;

pub struct Engine {
    builder: Arc<Builder>,
    pipelines: Arc<Mutex<Pipelines>>,
    /// Called on the worker thread when a pipeline is ready, so an idle window paints it.
    wake: Wake,
    slots: Vec<Slot>,
    next: AtomicUsize,
    stretch: Arc<Stretch>,
}

/// What [`Engine::prepare`] made ready for [`Engine::draw`].
#[derive(Clone)]
pub struct Drawn {
    slot: usize,
    scenes: Vec<u32>,
    /// A big picture, already drawn small.
    small: Option<Small>,
}

fn slots(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Vec<Slot> {
    (0..SLOTS)
        .map(|_| {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("patmos-backdrop-uniforms"),
                size: std::mem::size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("patmos-backdrop"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            Slot { buffer, bind }
        })
        .collect()
}

fn lock(pipelines: &Mutex<Pipelines>) -> MutexGuard<'_, Pipelines> {
    pipelines.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine {
    /// Cheap: no shader is compiled here.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("patmos-backdrop"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("patmos-backdrop"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        Self {
            stretch: Stretch::new(device, format),
            slots: slots(device, &layout),
            builder: Arc::new(Builder {
                device: device.clone(),
                format,
                uniforms: layout,
                layout: pipeline_layout,
            }),
            pipelines: Arc::default(),
            wake: Arc::new(wake),
            next: AtomicUsize::new(0),
        }
    }

    /// An engine for a second renderer on the same device, which may draw on another thread. It
    /// has its own uniforms. The compiled shaders are shared when `format` is the same.
    pub fn for_renderer(&self, format: wgpu::TextureFormat) -> Self {
        let Builder {
            device,
            uniforms,
            layout,
            ..
        } = &*self.builder;
        let same = format == self.builder.format;
        let engine = Self {
            builder: if same {
                Arc::clone(&self.builder)
            } else {
                Arc::new(Builder {
                    device: device.clone(),
                    format,
                    uniforms: uniforms.clone(),
                    layout: layout.clone(),
                })
            },
            pipelines: if same {
                Arc::clone(&self.pipelines)
            } else {
                Arc::default()
            },
            wake: Arc::clone(&self.wake),
            stretch: Stretch::new(device, format),
            slots: slots(device, uniforms),
            next: AtomicUsize::new(0),
        };
        if !same {
            for scenes in lock(&self.pipelines).known() {
                engine.want(scenes);
            }
        }
        engine
    }

    /// Compile what `recipe` needs in the background, ahead of its first draw.
    pub fn warm(&self, recipe: &Recipe) {
        self.want(scene_set(recipe.movements().into_iter()));
    }

    /// True when this engine can draw `recipe` now. Ready is a question for the engine
    /// that draws the surface: another format has its own pipelines.
    pub fn ready(&self, recipe: &Recipe) -> bool {
        let scenes = scene_set(recipe.movements().into_iter());
        lock(&self.pipelines).ready.contains_key(&scenes)
    }

    /// Ask for `recipe`'s shader when it is not ready. Does not wait.
    pub fn ask(&self, recipe: &Recipe) {
        if !self.ready(recipe) {
            self.warm(recipe);
        }
    }

    /// Compile what `uniforms` needs on this thread. For off-screen work, which can wait.
    pub(crate) fn compile_now(&self, uniforms: &Uniforms) {
        let scenes = uniforms.scenes();
        if lock(&self.pipelines).ready.contains_key(&scenes) {
            return;
        }
        let pipeline = self.builder.build(&scenes);
        lock(&self.pipelines).ready.insert(scenes, pipeline);
    }

    fn want(&self, scenes: Vec<u32>) {
        let mut pipelines = lock(&self.pipelines);
        if pipelines.ready.contains_key(&scenes) || pipelines.compiling.as_ref() == Some(&scenes) {
            return;
        }
        pipelines.wanted.retain(|other| *other != scenes);
        pipelines.wanted.push(scenes);
        if pipelines.working {
            return;
        }
        let (builder, shared, wake) = (
            self.builder.clone(),
            self.pipelines.clone(),
            self.wake.clone(),
        );
        // A thread that did not start is tried again by the next frame.
        pipelines.working = std::thread::Builder::new()
            .name("patmos-backdrop-shaders".to_owned())
            .spawn(move || compile_wanted(&builder, &shared, &wake))
            .is_ok();
    }

    /// [`Self::prepare`] at the picture's own size, however big: for a video file, where a
    /// frame may take as long as it needs.
    pub(crate) fn prepare_full(&self, queue: &wgpu::Queue, uniforms: &Uniforms) -> Drawn {
        let scenes = uniforms.scenes();
        self.want(scenes.clone());
        let slot = self.next.fetch_add(1, Ordering::Relaxed) % SLOTS;
        queue.write_buffer(&self.slots[slot].buffer, 0, bytemuck::bytes_of(uniforms));
        Drawn {
            slot,
            scenes,
            small: None,
        }
    }

    /// Gets `uniforms` ready for [`Self::draw`] in the next free slot. A picture bigger than
    /// 1920×1080 is drawn here, small, with `encoder`.
    pub fn prepare(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        uniforms: &Uniforms,
    ) -> Drawn {
        let size = drawn_size(uniforms.res[0], uniforms.res[1]);
        let scenes = uniforms.scenes();
        let pipeline = lock(&self.pipelines).ready.get(&scenes).cloned();
        let (Some(size), Some(pipeline)) = (size, pipeline) else {
            return self.prepare_full(queue, uniforms);
        };
        self.want(scenes.clone());
        let slot = self.next.fetch_add(1, Ordering::Relaxed) % SLOTS;
        let mut smaller = *uniforms;
        smaller.res = [size[0] as f32, size[1] as f32];
        smaller.origin = [0.0; 2];
        queue.write_buffer(&self.slots[slot].buffer, 0, bytemuck::bytes_of(&smaller));
        let small = self.stretch.small(&self.builder.device, slot, size);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("patmos-backdrop-small"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &small.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &self.slots[slot].bind, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        Drawn {
            slot,
            scenes,
            small: Some(small),
        }
    }

    /// Draws what [`Self::prepare`] made ready, over the pass's viewport. Draws nothing while its
    /// shader is compiling.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, drawn: &Drawn) {
        if let Some(small) = &drawn.small {
            self.stretch.draw(pass, small);
            return;
        }
        let Some(pipeline) = lock(&self.pipelines).ready.get(&drawn.scenes).cloned() else {
            return;
        };
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &self.slots[drawn.slot].bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn compile_wanted(builder: &Builder, shared: &Mutex<Pipelines>, wake: &Wake) {
    loop {
        let scenes = {
            let mut pipelines = lock(shared);
            let Some(scenes) = pipelines.wanted.pop() else {
                pipelines.working = false;
                return;
            };
            pipelines.compiling = Some(scenes.clone());
            scenes
        };
        let pipeline = builder.build(&scenes);
        {
            let mut pipelines = lock(shared);
            pipelines.compiling = None;
            pipelines.ready.insert(scenes, pipeline);
        }
        wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_with_the_same_scenes_share_one_pipeline_whatever_the_order() {
        let mut recipe = Recipe {
            scene: 9,
            ..Recipe::default()
        };
        recipe.add_movement(4);
        recipe.add_movement(9);
        let uniforms = Uniforms::new(&recipe, 1920, 1080, 0.0);
        assert_eq!(uniforms.scenes(), [4, 9]);
        assert_eq!(
            scene_set(recipe.movements().into_iter()),
            uniforms.scenes(),
            "warming a look compiles what drawing it asks for"
        );
    }

    #[test]
    fn opacity_is_a_separate_scale_from_brightness() {
        let uniforms = Uniforms::new(&Recipe::default(), 1920, 1080, 0.25).with_opacity(0.5);
        assert!((uniforms.brightness - 0.6).abs() < f32::EPSILON);
        assert!((uniforms.opacity - 0.5).abs() < f32::EPSILON);
        assert!((uniforms.phase - 0.25).abs() < f32::EPSILON);
    }

    /// Scene 15 (Nebula) is in no stock look, so a fresh engine has not compiled it.
    /// Run with `MESA_SHADER_CACHE_DISABLE=true`.
    #[test]
    #[ignore = "needs a GPU"]
    fn draw_leaves_the_target_black_until_a_never_used_scene_is_compiled() {
        let gpu = Headless::new();
        let recipe = Recipe {
            scene: 15,
            brightness: 1.0,
            ..Recipe::default()
        };
        let pixels = gpu.draw_now(&recipe);
        assert!(
            pixels
                .chunks(4)
                .all(|px| px[0] == 0 && px[1] == 0 && px[2] == 0),
            "draw before the shader is ready must leave the clear colour"
        );
        assert!(!gpu.engine.ready(&recipe));
        gpu.engine.ask(&recipe);
        let started = std::time::Instant::now();
        while !gpu.engine.ready(&recipe) {
            assert!(
                started.elapsed().as_secs() < 5,
                "the shader never became ready"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let drawn = gpu.draw_now(&recipe);
        assert!(
            drawn
                .chunks(4)
                .any(|px| px[0] > 8 || px[1] > 8 || px[2] > 8),
            "once ready, the scene draws"
        );
        let mut other = recipe.clone();
        other.brightness = 0.3;
        assert!(
            gpu.engine.ready(&other),
            "same scenes, new brightness: already ready"
        );
        let other_format = gpu.engine.for_renderer(wgpu::TextureFormat::Rgba8UnormSrgb);
        assert!(
            !other_format.ready(&recipe),
            "another surface format has its own pipelines"
        );
        other_format.ask(&recipe);
        let started = std::time::Instant::now();
        while !other_format.ready(&recipe) {
            assert!(
                started.elapsed().as_secs() < 5,
                "the other format never became ready"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let same_format = gpu.engine.for_renderer(wgpu::TextureFormat::Rgba8Unorm);
        assert!(
            same_format.ready(&recipe),
            "the same format shares compiled shaders"
        );
    }

    #[test]
    fn a_4k_picture_is_the_full_hd_one_stretched() {
        let mut gpu = Headless::new();
        let recipe = Recipe::default();
        gpu.engine.warm(&recipe);
        while !gpu.engine.ready(&recipe) {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        gpu.resize(3840, 2160);
        let big = gpu.draw_now(&recipe);
        gpu.resize(1920, 1080);
        let full = gpu.draw_now(&recipe);
        // A pixel of the big one sits between the same small ones: near, not equal.
        let at = |bytes: &[u8], width: usize, x: usize, y: usize| bytes[(y * width + x) * 4 + 2];
        for (x, y) in [(10, 10), (960, 540), (1900, 1000), (300, 800)] {
            let near = at(&big, 3840, x * 2, y * 2).abs_diff(at(&full, 1920, x, y));
            assert!(near <= 6, "{x},{y} differs by {near}");
        }
    }

    fn targets(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::Buffer, u32) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("repro"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let padded_bpr = (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("repro-readback"),
            size: padded_bpr as u64 * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        (texture, buffer, padded_bpr)
    }

    struct Headless {
        device: wgpu::Device,
        queue: wgpu::Queue,
        engine: Engine,
        texture: wgpu::Texture,
        buffer: wgpu::Buffer,
        width: u32,
        height: u32,
        padded_bpr: u32,
    }

    impl Headless {
        fn new() -> Self {
            let instance = wgpu::Instance::default();
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    ..Default::default()
                }))
                .expect("gpu");
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("device");
            let engine = Engine::new(&device, wgpu::TextureFormat::Rgba8Unorm, || {});
            let (width, height) = (64, 36);
            let (texture, buffer, padded_bpr) = targets(&device, width, height);
            Self {
                device,
                queue,
                engine,
                texture,
                buffer,
                width,
                height,
                padded_bpr,
            }
        }

        fn resize(&mut self, width: u32, height: u32) {
            (self.texture, self.buffer, self.padded_bpr) = targets(&self.device, width, height);
            (self.width, self.height) = (width, height);
        }

        fn draw_now(&self, recipe: &Recipe) -> Vec<u8> {
            let uniforms = Uniforms::new(recipe, self.width, self.height, 0.3);
            let view = self.texture.create_view(&Default::default());
            let mut encoder = self.device.create_command_encoder(&Default::default());
            let drawn = self.engine.prepare(&self.queue, &mut encoder, &uniforms);
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("repro"),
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
                self.engine.draw(&mut pass, &drawn);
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
                .expect("poll");
            rx.recv().expect("map").expect("map ok");
            let data = slice.get_mapped_range().expect("range");
            let row = (self.width * 4) as usize;
            let mut out = Vec::with_capacity(row * self.height as usize);
            for y in 0..self.height as usize {
                let start = y * self.padded_bpr as usize;
                out.extend_from_slice(&data[start..start + row]);
            }
            drop(data);
            self.buffer.unmap();
            out
        }
    }
}
