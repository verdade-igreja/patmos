//! A picture bigger than 1920×1080 is drawn at that size and stretched: the looks are soft, and
//! a 4K frame of the heavy ones does not fit in a sixtieth of a second.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The most pixels a look is drawn with, as a width and a height.
pub(crate) const MAX_DRAWN: [u32; 2] = [1920, 1080];

/// The size to draw a `width` by `height` picture at, or `None` when it needs no stretching.
pub(crate) fn drawn_size(width: f32, height: f32) -> Option<[u32; 2]> {
    let scale = (MAX_DRAWN[0] as f32 / width).min(MAX_DRAWN[1] as f32 / height);
    (scale < 1.0).then(|| {
        [
            ((width * scale).round() as u32).max(1),
            ((height * scale).round() as u32).max(1),
        ]
    })
}

const SHADER: &str = "
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
struct Out { @builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Out(vec4<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), p);
}
@fragment
fn fs(v: Out) -> @location(0) vec4<f32> {
    return textureSample(picture, linear, v.uv);
}
";

/// The small picture of one uniform slot.
#[derive(Clone)]
pub(crate) struct Small {
    pub(crate) size: [u32; 2],
    pub(crate) view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub(crate) struct Stretch {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// One per slot, made when a slot first draws a big picture.
    slots: Mutex<Vec<Option<Small>>>,
}

fn lock(slots: &Mutex<Vec<Option<Small>>>) -> MutexGuard<'_, Vec<Option<Small>>> {
    slots.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Stretch {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Arc<Self> {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("patmos-backdrop-stretch"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("patmos-backdrop-stretch"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("patmos-backdrop-stretch"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("patmos-backdrop-stretch"),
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
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("patmos-backdrop-stretch"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Arc::new(Self {
            pipeline,
            layout,
            sampler,
            format,
            slots: Mutex::default(),
        })
    }

    /// The picture of `slot` at `size`, kept from the last time when the size is the same.
    pub(crate) fn small(&self, device: &wgpu::Device, slot: usize, size: [u32; 2]) -> Small {
        let mut slots = lock(&self.slots);
        if slots.len() <= slot {
            slots.resize(slot + 1, None);
        }
        if let Some(small) = &slots[slot]
            && small.size == size
        {
            return small.clone();
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("patmos-backdrop-small"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("patmos-backdrop-stretch"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let small = Small { size, view, bind };
        slots[slot] = Some(small.clone());
        small
    }

    /// Stretches `small` over the pass's viewport.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, small: &Small) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &small.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_bigger_than_full_hd_is_drawn_smaller() {
        assert_eq!(drawn_size(1920.0, 1080.0), None);
        assert_eq!(drawn_size(640.0, 360.0), None);
        assert_eq!(drawn_size(3840.0, 2160.0), Some([1920, 1080]));
        assert_eq!(drawn_size(5760.0, 1200.0), Some([1920, 400]));
        assert_eq!(drawn_size(1080.0, 1920.0), Some([608, 1080]));
    }
}
