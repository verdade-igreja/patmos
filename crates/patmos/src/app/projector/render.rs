//! The projector's render thread.
//!
//! It owns everything it paints with: an egui context (its own glyph atlas), an egui renderer and
//! the window's surface. It shares eframe's device and queue, so the pictures and video frames
//! the operator window has on the GPU are drawn here without a copy. It waits for nothing the
//! operator window does while its `ui` runs, and it calls no window function: those belong to the
//! main thread ([`super::ProjectorWindow`]).

use std::collections::HashMap;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};

use super::super::output_frame::{self, OutputFrame};
use super::super::{atlas, video_texture};
use super::{Notifier, Source, Waker as FrameWaker};
use crate::gpu_gate;

/// How long the last picture stays up while a new one is not on the GPU yet. The operator window
/// uploads a picture right after the pass that publishes it, so this is only reached when that
/// window is stuck; then the new text matters more than its background.
const HOLD: Duration = Duration::from_millis(500);

/// Between two looks for a picture that is still being uploaded, or two tries to configure.
const UPLOAD_RETRY: Duration = Duration::from_millis(4);

/// Between two tries while the system gives no surface texture (covered or minimized window).
const NO_SURFACE_RETRY: Duration = Duration::from_millis(100);

/// Taken for a monitor that does not tell its refresh rate.
const USUAL_REFRESH_HZ: f32 = 60.0;

/// The shortest frame, for a driver that does not wait for vsync: three quarters of the
/// monitor's, so it never holds back one that does.
pub(super) fn shortest_frame(refresh_hz: Option<f32>) -> Duration {
    let hz = refresh_hz
        .filter(|hz| hz.is_finite() && *hz > 1.0)
        .unwrap_or(USUAL_REFRESH_HZ);
    Duration::from_secs_f32(0.75 / hz)
}

/// How long a still picture stays unchanged before its glyphs are warmed. Longer than the time
/// between two frames of a video, so the warm-up never comes between them.
const QUIET: Duration = Duration::from_millis(250);

/// Sleeps until a wake. After [`QUIET`] without one, `warm` is run until it says nothing is left.
/// A wake ends that at once, so it never waits for more than the step it came in.
pub(super) fn rest(waker: &FrameWaker, quiet: Duration, mut warm: impl FnMut() -> bool) {
    let mut wait = quiet;
    while !waker.wait(Some(wait)) {
        if !warm() {
            waker.wait(None);
            return;
        }
        wait = Duration::ZERO;
    }
}

/// The window as the main thread last saw it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Geometry {
    pub(super) size: [u32; 2],
    pub(super) scale: f32,
    pub(super) refresh_hz: Option<f32>,
}

/// What the main thread tells the render thread, and hears back.
#[derive(Default)]
pub(super) struct Control {
    geometry: Mutex<Geometry>,
    stop: AtomicBool,
    /// The surface is gone. Only the main thread may make a new one from the window.
    lost: AtomicBool,
}

impl Control {
    /// True when it differs from the last one.
    pub(super) fn set_geometry(&self, geometry: Geometry) -> bool {
        let mut current = self.geometry.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *current != geometry;
        *current = geometry;
        changed
    }

    fn geometry(&self) -> Geometry {
        *self.geometry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    pub(super) fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }
}

/// The projector picture as triangles, from its own egui context. No GPU here.
pub(super) struct Canvas {
    ctx: egui::Context,
    started: Instant,
    /// Glyph atlas changes not uploaded yet.
    pub(super) pending: egui::TexturesDelta,
}

pub(super) struct Picture {
    pub(super) primitives: Vec<egui::ClippedPrimitive>,
    pub(super) pixels_per_point: f32,
    /// When egui wants the next pass (a scrolling text, or an announcement that ends).
    pub(super) repaint: Duration,
}

impl Canvas {
    pub(super) fn new() -> Self {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        Self {
            ctx,
            started: Instant::now(),
            pending: egui::TexturesDelta::default(),
        }
    }

    pub(super) fn paint(
        &mut self,
        frame: &OutputFrame,
        geometry: Geometry,
        max_texture_side: usize,
        now: Instant,
        backdrop: &crate::backdrop::Picture,
    ) -> Picture {
        let mut output = self.pass(geometry, max_texture_side, |ui| {
            output_frame::paint_frame(ui, frame, now, backdrop);
        });
        let repaint = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::MAX, |viewport| viewport.repaint_delay);
        Picture {
            primitives: self
                .ctx
                .tessellate(std::mem::take(&mut output.shapes), output.pixels_per_point),
            pixels_per_point: output.pixels_per_point,
            repaint,
        }
    }

    /// A pass that paints nothing and rasterises a few letters of the look `frame` expects next.
    /// True while some are left. See [`atlas::warm`].
    pub(super) fn warm(
        &mut self,
        frame: &OutputFrame,
        geometry: Geometry,
        max_texture_side: usize,
    ) -> bool {
        let mut more = false;
        self.pass(geometry, max_texture_side, |ui| {
            more = output_frame::warm_next_look(ui, frame);
        });
        more
    }

    /// One pass of the projector's context over the whole window. Its glyphs go to `pending`.
    fn pass(
        &mut self,
        geometry: Geometry,
        max_texture_side: usize,
        mut contents: impl FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        let [width, height] = geometry.size.map(|side| side as f32 / geometry.scale);
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, height),
            )),
            max_texture_side: Some(max_texture_side),
            time: Some(self.started.elapsed().as_secs_f64()),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(geometry.scale);
        let mut output = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::no_frame().show(ui, &mut contents);
        });
        self.pending
            .append(std::mem::take(&mut output.textures_delta));
        atlas::watch(&self.ctx, "projector");
        output
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        self.pending.clear();
    }
}

/// Points every picture at this renderer's id for it. The glyph atlas is this context's own;
/// every other id was made by the operator window's context. `false` when `resolve` knew no id
/// for one: that mesh is left out, because an unknown id paints nothing useful.
pub(super) fn retarget_pictures(
    primitives: &mut Vec<egui::ClippedPrimitive>,
    mut resolve: impl FnMut(egui::TextureId) -> Option<egui::TextureId>,
) -> bool {
    let mut complete = true;
    primitives.retain_mut(|clipped| {
        let egui::epaint::Primitive::Mesh(mesh) = &mut clipped.primitive else {
            return true;
        };
        if mesh.texture_id == egui::TextureId::default() {
            return true;
        }
        match resolve(mesh.texture_id) {
            Some(id) => {
                mesh.texture_id = id;
                true
            }
            None => {
                complete = false;
                false
            }
        }
    });
    complete
}

/// The operator window's pictures, bound for this renderer.
#[derive(Default)]
struct Pictures {
    bound: HashMap<egui::TextureId, Bound>,
}

struct Bound {
    id: egui::TextureId,
    used: bool,
}

impl Pictures {
    /// The operator renderer's lock is taken only for a picture not seen in the last frame.
    fn resolve(
        &mut self,
        id: egui::TextureId,
        gpu: &egui_wgpu::RenderState,
        renderer: &mut egui_wgpu::Renderer,
    ) -> Option<egui::TextureId> {
        if let Some(bound) = self.bound.get_mut(&id) {
            bound.used = true;
            return Some(bound.id);
        }
        let texture = video_texture::gpu_texture(&gpu.renderer.read(), id)?;
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let own = renderer.register_native_texture(&gpu.device, &view, wgpu::FilterMode::Linear);
        self.bound.insert(
            id,
            Bound {
                id: own,
                used: true,
            },
        );
        Some(own)
    }

    /// Lets go of what the frame just painted did not use.
    fn end_frame(&mut self, renderer: &mut egui_wgpu::Renderer) {
        self.bound.retain(|_, bound| {
            if !bound.used {
                renderer.free_texture(&bound.id);
            }
            std::mem::take(&mut bound.used)
        });
    }
}

/// The window's surface and how it is configured.
pub(super) struct Screen {
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    size: [u32; 2],
    stale: bool,
}

impl Screen {
    /// Main thread only: macOS makes the window's layer here, and Windows gives out the window
    /// handle on no other thread.
    pub(super) fn new(
        gpu: &egui_wgpu::RenderState,
        window: Arc<winit::window::Window>,
    ) -> Result<Self, String> {
        let surface = gpu
            .instance
            .create_surface(window)
            .map_err(|err| err.to_string())?;
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        let format =
            egui_wgpu::preferred_framebuffer_format(&formats).map_err(|err| err.to_string())?;
        Ok(Self {
            surface,
            format,
            size: [0, 0],
            stale: true,
        })
    }

    fn configure(&mut self, gpu: &egui_wgpu::RenderState, size: [u32; 2]) -> bool {
        let Some(config) = self
            .surface
            .get_default_config(&gpu.adapter, size[0], size[1])
        else {
            return false;
        };
        let _alone = gpu_gate::alone();
        // The operator window's thread can still submit meanwhile. Then the GPU was not idle, and
        // this is tried again. The scope is this thread's own.
        let errors = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.surface.configure(
            &gpu.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                present_mode: wgpu::PresentMode::AutoVsync,
                desired_maximum_frame_latency: 2,
                view_formats: Vec::new(),
                ..config
            },
        );
        if let Some(error) = ready(errors.pop()).flatten() {
            log::debug!("the projector surface was not configured: {error}");
            return false;
        }
        self.size = size;
        self.stale = false;
        true
    }
}

/// What a future that needs no waiting holds.
fn ready<T>(future: impl Future<Output = T>) -> Option<T> {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

/// When the thread paints again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// The next frame of something that moves.
    Now,
    After(Duration),
    /// A still picture is up: when something changes, and until then its glyphs can be warmed.
    Still,
    /// Nothing can be painted: when something changes.
    OnWake,
}

pub(super) struct RenderThread {
    pub(super) source: Source,
    pub(super) control: Arc<Control>,
    pub(super) notifier: Notifier,
    screen: Screen,
    renderer: egui_wgpu::Renderer,
    canvas: Canvas,
    pictures: Pictures,
    /// The frame last painted whole. Kept so its textures live while the GPU may read them.
    shown: Option<Arc<OutputFrame>>,
    /// A newer frame waits for its picture since then.
    held_since: Option<Instant>,
    reported_size: [u32; 2],
    /// The backdrop this thread last painted, held while its engine compiles a new look.
    backdrop_shown: crate::backdrop::Shown,
}

impl RenderThread {
    pub(super) fn new(
        source: Source,
        control: Arc<Control>,
        notifier: Notifier,
        screen: Screen,
    ) -> Self {
        let mut renderer = egui_wgpu::Renderer::new(
            &source.gpu.device,
            screen.format,
            egui_wgpu::RendererOptions::default(),
        );
        crate::backdrop::share_engine(&source.gpu, &mut renderer, screen.format);
        Self {
            source,
            control,
            notifier,
            screen,
            renderer,
            canvas: Canvas::new(),
            pictures: Pictures::default(),
            shown: None,
            held_since: None,
            reported_size: [0, 0],
            backdrop_shown: crate::backdrop::Shown::default(),
        }
    }

    /// Paints until it is stopped or the surface is lost. The surface goes back to the main
    /// thread, which lets go of it before the window.
    pub(super) fn run(mut self) -> Screen {
        while !self.control.stop.load(Ordering::Acquire) {
            let began = Instant::now();
            let next = self.pass();
            if self.control.is_lost() {
                break;
            }
            match next {
                Next::Now => {
                    let shortest = shortest_frame(self.control.geometry().refresh_hz);
                    std::thread::sleep(shortest.saturating_sub(began.elapsed()));
                }
                Next::After(wait) => {
                    self.source.frames.waker().wait(Some(wait));
                }
                Next::Still => self.rest(),
                Next::OnWake => {
                    self.source.frames.waker().wait(None);
                }
            }
        }
        self.screen
    }

    /// Waits under a still picture, and meanwhile warms the next look. The glyphs are uploaded
    /// at once, so the next slide change does not carry them.
    fn rest(&mut self) {
        let geometry = self.geometry();
        let frames = Arc::clone(&self.source.frames);
        rest(frames.waker(), QUIET, || {
            let Some(frame) = self.shown.clone() else {
                return false;
            };
            let limit = self.source.gpu.device.limits().max_texture_dimension_2d;
            let began = Instant::now();
            let more = self.canvas.warm(&frame, geometry, limit as usize);
            {
                let _submitting = gpu_gate::submitting();
                self.upload_glyphs();
            }
            log::debug!(
                "projector warm step: {:.2} ms",
                began.elapsed().as_secs_f64() * 1000.0
            );
            more
        });
    }

    fn upload_glyphs(&mut self) {
        let (device, queue) = (&self.source.gpu.device, &self.source.gpu.queue);
        for (id, deltas) in self.canvas.pending.set.drain() {
            for delta in deltas {
                self.renderer.update_texture(device, queue, id, &delta);
            }
        }
    }

    /// The window's geometry, no larger than a texture can be.
    fn geometry(&self) -> Geometry {
        let geometry = self.control.geometry();
        let limit = self.source.gpu.device.limits().max_texture_dimension_2d;
        Geometry {
            size: geometry.size.map(|side| side.min(limit)),
            ..geometry
        }
    }

    fn pass(&mut self) -> Next {
        let geometry = self.geometry();
        // Minimized on Windows, or not laid out yet.
        if geometry.size.contains(&0) || geometry.scale <= 0.0 {
            return Next::OnWake;
        }
        if self.source.frames.newest().is_none() {
            return Next::OnWake;
        }
        if (self.screen.stale || self.screen.size != geometry.size)
            && !self.screen.configure(&self.source.gpu, geometry.size)
        {
            return Next::After(UPLOAD_RETRY);
        }
        // This is the wait for vsync. The picture is chosen after it, so it is as new as it can be.
        let target = match self.screen.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(target) => target,
            wgpu::CurrentSurfaceTexture::Suboptimal(target) => {
                self.screen.stale = true;
                target
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.screen.stale = true;
                return Next::After(UPLOAD_RETRY);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                log::warn!("the projector surface was lost; making a new one");
                self.control.lost.store(true, Ordering::Release);
                return Next::OnWake;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return Next::After(NO_SURFACE_RETRY),
        };
        let Some(newest) = self.source.frames.newest() else {
            return Next::OnWake;
        };
        let now = Instant::now();
        let backdrop = self.backdrop_shown.choose(
            newest.backdrop(),
            self.renderer
                .callback_resources
                .get::<patmos_backdrop::Engine>(),
        );
        let (frame, picture, waiting) = self.choose(newest, geometry, now, &backdrop);
        let submitting = gpu_gate::submitting();
        self.draw(&picture, geometry, &target);
        self.source.gpu.queue.present(target);
        drop(submitting);
        self.pictures.end_frame(&mut self.renderer);

        let at = Instant::now();
        let holding = self.backdrop_shown.waiting();
        let awake = frame.is_moving(now);
        self.source.frames.note_painted(at);
        output_frame::report_painted(&self.source.shared, &frame, at, geometry.size, awake);
        // The operator's previews follow the output's size.
        if self.reported_size != geometry.size {
            self.reported_size = geometry.size;
            self.notifier.notify();
        }
        self.shown = Some(frame);
        if awake || picture.repaint.is_zero() {
            Next::Now
        } else if waiting || holding {
            Next::After(UPLOAD_RETRY)
        } else if picture.repaint == Duration::MAX {
            Next::Still
        } else {
            Next::After(picture.repaint)
        }
    }

    /// `newest`, or the frame on screen while a picture of `newest` is still being uploaded.
    /// The flag is true in that second case.
    fn choose(
        &mut self,
        newest: Arc<OutputFrame>,
        geometry: Geometry,
        now: Instant,
        backdrop: &crate::backdrop::Picture,
    ) -> (Arc<OutputFrame>, Picture, bool) {
        let (picture, complete) = self.lay_out(&newest, geometry, now, backdrop);
        if complete {
            self.held_since = None;
            return (newest, picture, false);
        }
        let held_since = *self.held_since.get_or_insert(now);
        let waited = now.saturating_duration_since(held_since);
        match self.shown.clone() {
            Some(shown) if waited < HOLD && !Arc::ptr_eq(&shown, &newest) => {
                let (picture, _) = self.lay_out(&shown, geometry, now, backdrop);
                (shown, picture, true)
            }
            _ => (newest, picture, true),
        }
    }

    fn lay_out(
        &mut self,
        frame: &OutputFrame,
        geometry: Geometry,
        now: Instant,
        backdrop: &crate::backdrop::Picture,
    ) -> (Picture, bool) {
        let gpu = &self.source.gpu;
        let side = gpu.device.limits().max_texture_dimension_2d as usize;
        let mut picture = self.canvas.paint(frame, geometry, side, now, backdrop);
        let (pictures, renderer) = (&mut self.pictures, &mut self.renderer);
        let complete = retarget_pictures(&mut picture.primitives, |id| {
            pictures.resolve(id, gpu, renderer)
        });
        (picture, complete)
    }

    fn draw(&mut self, picture: &Picture, geometry: Geometry, target: &wgpu::SurfaceTexture) {
        self.upload_glyphs();
        let (device, queue) = (&self.source.gpu.device, &self.source.gpu.queue);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: geometry.size,
            pixels_per_point: picture.pixels_per_point,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("patmos-projector"),
        });
        let prepared =
            self.renderer
                .update_buffers(device, queue, &mut encoder, &picture.primitives, &screen);
        {
            let view = target
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("patmos-projector"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.renderer
                .render(&mut pass.forget_lifetime(), &picture.primitives, &screen);
        }
        queue.submit(prepared.into_iter().chain([encoder.finish()]));
        for id in self.canvas.pending.free.drain() {
            self.renderer.free_texture(&id);
        }
    }
}
