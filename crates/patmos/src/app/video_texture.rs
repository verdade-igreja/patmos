//! Video frames written to the GPU on the video's own render thread.
//!
//! The render thread writes each frame into a wgpu texture of its own and submits it. The UI
//! thread does no per-frame work: once per size it points an egui texture handle at that
//! texture, and the screens paint the handle like any other picture.
//!
//! Without wgpu (tests) there is no [`VideoTarget`]; the players hand frames to the UI thread.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use eframe::egui;
use eframe::egui_wgpu::{self, RenderState};
use eframe::wgpu;
use patmos_video::FrameSink;

/// The textures behind the video and large still handles, by egui id. egui's renderer only keeps
/// what it needs to draw them itself; the projector's renderer needs the texture. Lives in the renderer's
/// `callback_resources`, so it changes under the same lock as the handle.
#[derive(Default)]
struct OwnTextures(HashMap<egui::TextureId, wgpu::Texture>);

/// The texture `renderer` draws for `id`, or `None` while it is not on the GPU yet.
pub(in crate::app) fn gpu_texture(
    renderer: &egui_wgpu::Renderer,
    id: egui::TextureId,
) -> Option<wgpu::Texture> {
    // First: for one of these, egui's own texture is the black placeholder.
    renderer
        .callback_resources
        .get::<OwnTextures>()
        .and_then(|own| own.0.get(&id).cloned())
        .or_else(|| renderer.texture(&id)?.texture.clone())
}

/// Makes the handle `id` show `texture`, in the operator window and on the projector. The only
/// way to do it: a texture given to egui's renderer alone stays black on the projector.
pub(in crate::app) fn point_at(gpu: &RenderState, id: egui::TextureId, texture: &wgpu::Texture) {
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut renderer = gpu.renderer.write();
    renderer.update_egui_texture_from_wgpu_texture(
        &gpu.device,
        &view,
        wgpu::FilterMode::Linear,
        id,
    );
    remember_texture(&mut renderer, id, texture);
}

/// Remembers the texture of `id`, and forgets the ones egui has freed.
fn remember_texture(
    renderer: &mut egui_wgpu::Renderer,
    id: egui::TextureId,
    texture: &wgpu::Texture,
) {
    let mut own = renderer
        .callback_resources
        .remove::<OwnTextures>()
        .unwrap_or_default();
    own.0.retain(|id, _| renderer.texture(id).is_some());
    own.0.insert(id, texture.clone());
    renderer.callback_resources.insert(own);
}

/// The UI thread's side of one player's frames.
pub(in crate::app) struct VideoTarget {
    gpu: RenderState,
    sink: Arc<Sink>,
    name: String,
    /// Points at the newest texture the renderer has been told about.
    shown: Option<(u64, egui::TextureHandle)>,
    /// Allocated by egui for a newer texture; bound once the renderer has it.
    next: Option<(u64, egui::TextureHandle)>,
}

struct Sink {
    device: wgpu::Device,
    queue: wgpu::Queue,
    held: AtomicBool,
    texture: Mutex<Current>,
}

#[derive(Default)]
struct Current {
    texture: Option<wgpu::Texture>,
    size: [u32; 2],
    /// Counts textures made; each size change makes one.
    generation: u64,
}

impl VideoTarget {
    pub(in crate::app) fn new(gpu: &RenderState, name: String) -> Self {
        let sink = Arc::new(Sink {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            held: AtomicBool::new(false),
            texture: Mutex::new(Current::default()),
        });
        Self {
            gpu: gpu.clone(),
            sink,
            name,
            shown: None,
            next: None,
        }
    }

    /// What the player's render thread writes to.
    pub(in crate::app) fn sink(&self) -> Arc<dyn FrameSink> {
        self.sink.clone()
    }

    /// While held, new frames are dropped: the texture keeps its last picture.
    pub(in crate::app) fn hold(&self, held: bool) {
        self.sink.held.store(held, Ordering::Release);
    }

    /// The handle that shows the playing frame, once the first frame is on the GPU.
    ///
    /// A new size takes two calls: this one asks egui for a handle of that size, a later one,
    /// after the renderer has allocated it, points it at the video's texture.
    pub(in crate::app) fn texture(&mut self, ctx: &egui::Context) -> Option<&egui::TextureHandle> {
        let (generation, size, texture) = {
            let current = lock(&self.sink.texture);
            (current.generation, current.size, current.texture.clone())
        };
        let texture = texture?;
        if self
            .shown
            .as_ref()
            .is_none_or(|(shown, _)| *shown != generation)
        {
            self.advance(ctx, generation, size, &texture);
        }
        self.shown.as_ref().map(|(_, handle)| handle)
    }

    fn advance(
        &mut self,
        ctx: &egui::Context,
        generation: u64,
        size: [u32; 2],
        texture: &wgpu::Texture,
    ) {
        let waiting = self
            .next
            .as_ref()
            .is_some_and(|(next, _)| *next == generation);
        if !waiting {
            // egui needs a texture of this size first; ours replaces its picture once the
            // renderer has it. The black placeholder never shows: `shown` keeps the old one.
            let image = egui::ColorImage::filled(
                [size[0] as usize, size[1] as usize],
                egui::Color32::BLACK,
            );
            let handle = ctx.load_texture(&self.name, image, egui::TextureOptions::LINEAR);
            self.next = Some((generation, handle));
            ctx.request_repaint();
            return;
        }
        let Some((_, handle)) = self.next.take() else {
            return;
        };
        let id = handle.id();
        let allocated = self.gpu.renderer.read().texture(&id).is_some();
        if !allocated {
            self.next = Some((generation, handle));
            ctx.request_repaint();
            return;
        }
        point_at(&self.gpu, id, texture);
        self.shown = Some((generation, handle));
    }
}

impl FrameSink for Sink {
    fn frame(&self, size: [u32; 2], rows: &[u8], stride: usize) {
        if self.held.load(Ordering::Acquire) || size[0] == 0 || size[1] == 0 {
            return;
        }
        let Ok(bytes_per_row) = u32::try_from(stride) else {
            return;
        };
        let texture = {
            let mut current = lock(&self.texture);
            if current.texture.is_none() || current.size != size {
                current.texture = Some(self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("patmos-video-frame"),
                    size: extent(size),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    // What egui's own textures use: sRGB bytes, alpha premultiplied (opaque).
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                }));
                current.size = size;
                current.generation += 1;
            }
            current.texture.clone()
        };
        let Some(texture) = texture else {
            return;
        };
        let _submitting = crate::gpu_gate::submitting();
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rows,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(size[1]),
            },
            extent(size),
        );
        // Sends the write now, so frames do not pile up in staging while the UI is busy.
        self.queue.submit([]);
    }
}

fn extent(size: [u32; 2]) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: size[0],
        height: size[1],
        depth_or_array_layers: 1,
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Turns a frame from a player without a [`VideoTarget`] into egui pixels. Every byte is
/// opaque, so the bytes are already premultiplied: no per-pixel conversion.
pub(in crate::app) fn frame_image(frame: &patmos_video::Frame) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied(
        [frame.size[0] as usize, frame.size[1] as usize],
        &frame.rgba,
    )
}
