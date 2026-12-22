//! Large still pictures written to the GPU by the worker that decoded them.
//!
//! A 4K background is 33 MB. Handing it to egui copies all of it on the window thread in one
//! turn, and the output waits for that turn. So the worker writes it into a texture of its own,
//! as a video's render thread does with a frame (`video_texture.rs`), and the window only points
//! an egui handle at it.

use eframe::egui;
use eframe::egui_wgpu::RenderState;
use eframe::wgpu;
use patmos_library::MediaId;

/// Rows written at once. The queue is busy during a write, and the window needs it to draw.
const STRIP: u32 = 64;

/// Pixels from which a picture goes this way. A smaller one costs the window almost nothing.
const LARGE: usize = 512 * 512;

/// The worker's side: writes pictures to the GPU.
#[derive(Clone)]
pub(crate) struct Uploader {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Uploader {
    pub(in crate::app) fn new(gpu: &RenderState) -> Self {
        Self {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
        }
    }

    /// Writes `image`, or gives it back when it is small enough for the window to hand to egui.
    pub(crate) fn upload(&self, image: egui::ColorImage) -> Result<GpuPicture, egui::ColorImage> {
        let [width, height] = image.resolution();
        let (Ok(columns), Ok(rows)) = (u32::try_from(width), u32::try_from(height)) else {
            return Err(image);
        };
        let side = self.device.limits().max_texture_dimension_2d;
        if !is_large(width, height) || columns > side || rows > side {
            return Err(image);
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("patmos-still"),
            size: extent(columns, rows),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // What egui's own textures use: sRGB bytes, alpha premultiplied.
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let stride = width * 4;
        let mut top = 0;
        for strip in image.as_raw().chunks(stride * STRIP as usize) {
            let lines = STRIP.min(rows - top);
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: 0, y: top, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                strip,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(columns * 4),
                    rows_per_image: Some(lines),
                },
                extent(columns, lines),
            );
            // Sent now: the window's next frame does not carry the whole picture.
            self.queue.submit([]);
            top += lines;
        }
        Ok(GpuPicture { texture })
    }
}

fn is_large(width: usize, height: usize) -> bool {
    width * height >= LARGE
}

fn extent(width: u32, height: u32) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}

/// A picture already on the GPU.
pub(crate) struct GpuPicture {
    texture: wgpu::Texture,
}

/// Pictures on the GPU that egui has no handle for yet.
#[derive(Default)]
pub(in crate::app) struct WaitingStills {
    waiting: Vec<(MediaId, egui::TextureHandle, GpuPicture)>,
}

impl WaitingStills {
    /// Asks egui for a handle. Its own picture is one black pixel, which never shows: the
    /// handle is given out by [`Self::ready`], after it points at `picture`. So it does not
    /// know the picture's size; a library image has that in its row.
    pub(in crate::app) fn add(&mut self, ctx: &egui::Context, id: MediaId, picture: GpuPicture) {
        let image = egui::ColorImage::filled([1, 1], egui::Color32::BLACK);
        let name = format!("background-{}", id.0);
        let handle = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
        self.waiting.push((id, handle, picture));
    }

    pub(in crate::app) fn contains(&self, id: MediaId) -> bool {
        self.waiting.iter().any(|(waiting, ..)| *waiting == id)
    }

    pub(in crate::app) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// The handles the renderer has allocated since the last call, pointed at their pictures.
    pub(in crate::app) fn ready(
        &mut self,
        gpu: &RenderState,
    ) -> Vec<(MediaId, egui::TextureHandle)> {
        let mut ready = Vec::new();
        let mut kept = Vec::new();
        for (id, handle, picture) in self.waiting.drain(..) {
            if gpu.renderer.read().texture(&handle.id()).is_none() {
                kept.push((id, handle, picture));
                continue;
            }
            let view = picture
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            gpu.renderer.write().update_egui_texture_from_wgpu_texture(
                &gpu.device,
                &view,
                wgpu::FilterMode::Linear,
                handle.id(),
            );
            ready.push((id, handle));
        }
        self.waiting = kept;
        ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_background_is_large_and_a_video_thumbnail_is_not() {
        assert!(is_large(3840, 2160));
        assert!(is_large(1280, 720));
        // Its stored size can still be missing, so egui has to know it.
        assert!(!is_large(320, 180));
    }
}
