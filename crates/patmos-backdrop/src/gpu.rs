//! One fullscreen draw of the church-backdrop shader.
//!
//! Several previews can share the frame (the live monitor, the next slide, the Plugins
//! page). Each draw claims its own uniform slot, because egui uploads every callback
//! before any of them paints.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::recipe::{MAX_OVERLAYS, Recipe, parse_hex};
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

struct Slot {
    buffer: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

pub struct Engine {
    pipeline: wgpu::RenderPipeline,
    slots: Vec<Slot>,
    next: AtomicUsize,
}

impl Engine {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("patmos-backdrop"),
            source: wgpu::ShaderSource::Wgsl(crate::packs::shader_source().into()),
        });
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
        let slots = (0..SLOTS)
            .map(|_| {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("patmos-backdrop-uniforms"),
                    size: std::mem::size_of::<Uniforms>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("patmos-backdrop"),
                    layout: &layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                });
                Slot { buffer, bind }
            })
            .collect();
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("patmos-backdrop"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("patmos-backdrop"),
            layout: Some(&pipeline_layout),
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
                    format,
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
        });
        Self {
            pipeline,
            slots,
            next: AtomicUsize::new(0),
        }
    }

    /// Upload `uniforms` into the next free slot. The returned index is what [`Self::draw`] uses.
    pub fn write(&self, queue: &wgpu::Queue, uniforms: &Uniforms) -> usize {
        let slot = self.next.fetch_add(1, Ordering::Relaxed) % SLOTS;
        queue.write_buffer(&self.slots[slot].buffer, 0, bytemuck::bytes_of(uniforms));
        slot
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.slots[slot].bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opacity_is_a_separate_scale_from_brightness() {
        let uniforms = Uniforms::new(&Recipe::default(), 1920, 1080, 0.25).with_opacity(0.5);
        assert!((uniforms.brightness - 0.6).abs() < f32::EPSILON);
        assert!((uniforms.opacity - 0.5).abs() < f32::EPSILON);
        assert!((uniforms.phase - 0.25).abs() < f32::EPSILON);
    }
}
