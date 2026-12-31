//! The picture the output window paints: one immutable [`OutputFrame`], published when it changes.
//!
//! The operator window builds the frame at the end of its pass and publishes it here. The output
//! viewport loads the newest one and paints from nothing else: it reads no [`Shared`] field and
//! never touches the library.
//!
//! The output is drawn by its own thread ([`super::projector`]), or by eframe as a deferred
//! viewport ([`output_viewport`], the fallback). Both paint with [`paint_frame`].
//!
//! What the output still writes to [`Shared`], because only it knows:
//! - the commands its own keys give (F-keys, arrows), which change the live item for both windows;
//! - one [`Painted`] report after each pass: when it painted (the stall watch and the gap log),
//!   its size in pixels (previews and video render size), and that a change reached the screen
//!   (the key-to-paint time and the fade's frame stats).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use arc_swap::ArcSwapOption;
use eframe::egui;
use patmos_core::announce::OnAirSet;
use patmos_core::{Fade, TemplateKey};

use crate::background::BackgroundSnapshot;
use crate::output;
use crate::templates::TemplateSnapshot;

use super::keys::{self, apply_command, take_commands};
use super::live::Live;
use super::projector::Waker;
use super::shared::{Shared, request_on_air_repaint, with_shared};
use super::{
    PatmosApp, announce, atlas, auto_mode, live_video, output_watch, toggle_freeze_shared,
};

/// Everything the output viewport reads. Never changed after it is published.
pub(in crate::app) struct OutputFrame {
    scene: Arc<OutputScene>,
    fade: Fade,
    /// Frames for live video items, keyed by the run-order id.
    video_frames: HashMap<i64, egui::TextureHandle>,
    on_air: OnAirSet,
    /// The Telas page is showing a test pattern on the output.
    test: Option<TestPattern>,
    /// Command keys are ignored: the operator is typing, or a modal is open.
    keys_blocked: bool,
    video_live: bool,
    /// Preto is on, so announcements stay off the wall.
    blacked: bool,
    /// Input time of the change this frame carries, until the output reports it painted.
    input_at: Option<Instant>,
}

/// The part of the frame that comes from the operator's lists: textures, looks and the generated
/// background. Successive frames share it, so a slide change copies none of it.
pub(in crate::app) struct OutputScene {
    pub(in crate::app) backgrounds: BackgroundSnapshot,
    pub(in crate::app) templates: TemplateSnapshot,
    pub(in crate::app) backdrop: crate::backdrop::Picture,
    /// The look of the operator's selection, the likely next one on air. The output has its
    /// letters ready ([`atlas::warm`]).
    next_look: TemplateKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestPattern {
    name: String,
    resolution: String,
}

impl TestPattern {
    fn of_monitor(monitor: usize) -> Self {
        let fallback = format!("Monitor {}", monitor + 1);
        match crate::monitors::screens().into_iter().nth(monitor) {
            Some(screen) => Self {
                resolution: format!("{}×{}", screen.width, screen.height),
                name: if screen.name.is_empty() {
                    fallback
                } else {
                    screen.name
                },
            },
            None => Self {
                name: fallback,
                resolution: String::new(),
            },
        }
    }
}

impl OutputFrame {
    fn new(shared: &Shared, scene: Arc<OutputScene>) -> Self {
        Self {
            scene,
            fade: shared.fade.clone(),
            video_frames: shared.video_frames.clone(),
            on_air: shared.on_air.clone(),
            test: test_pattern(shared),
            keys_blocked: shared.keys_blocked,
            video_live: video_live(shared),
            blacked: super::shared::output_blacked(shared),
            input_at: shared.pending,
        }
    }

    /// The output paints this frame again and again: a fade runs, or the fundo animado moves.
    pub(in crate::app) fn is_moving(&self, now: Instant) -> bool {
        self.is_fading(now) || self.scene.backdrop.output_moves(&self.fade)
    }

    /// The live backdrop this frame asked for. A surface may paint an older one until its
    /// engine can draw this.
    pub(in crate::app) fn backdrop(&self) -> &crate::backdrop::Picture {
        &self.scene.backdrop
    }

    fn is_fading(&self, now: Instant) -> bool {
        self.fade.from != self.fade.to && self.fade.is_running(now)
    }

    /// True when a frame built now would be this one. Compares in place and copies nothing.
    fn still_shows(&self, shared: &Shared, scene: &Arc<OutputScene>) -> bool {
        // `pending` is cleared by the paint of this very frame: only a new input counts.
        let no_new_input = shared.pending.is_none() || shared.pending == self.input_at;
        Arc::ptr_eq(&self.scene, scene)
            && no_new_input
            && same_fade(&self.fade, &shared.fade)
            && self.video_frames == shared.video_frames
            && self.on_air.entries() == shared.on_air.entries()
            && self.test == test_pattern(shared)
            && self.keys_blocked == shared.keys_blocked
            && self.video_live == video_live(shared)
            && self.blacked == super::shared::output_blacked(shared)
    }
}

fn same_fade(a: &Fade, b: &Fade) -> bool {
    a.start == b.start && a.duration == b.duration && a.from == b.from && a.to == b.to
}

fn video_live(shared: &Shared) -> bool {
    matches!(shared.live, Some(Live::Video { .. }))
}

fn test_pattern(shared: &Shared) -> Option<TestPattern> {
    shared
        .test_pattern
        .then(|| TestPattern::of_monitor(shared.monitor))
}

/// Where the newest [`OutputFrame`] is published. Loading it never waits for the operator window.
#[derive(Default)]
pub(in crate::app) struct OutputFrames {
    /// `None` until the first publish, and while the projection is off.
    newest: ArcSwapOption<OutputFrame>,
    /// Wakes the projector's render thread. Nobody waits on it in the fallback.
    waker: Waker,
    /// When the output painted, kept only while the stall test runs.
    painted: Mutex<Option<Vec<Instant>>>,
    /// The backdrop the old output window last painted, held while a shader compiles.
    backdrop_shown: Mutex<crate::backdrop::Shown>,
}

impl OutputFrames {
    pub(in crate::app) fn newest(&self) -> Option<Arc<OutputFrame>> {
        self.newest.load_full()
    }

    /// Publishes a frame when it would differ from the newest one. Returns whether it did.
    ///
    /// Announcements whose time is up leave here. The [`Shared`] lock is held until the frame is
    /// stored, so an older state never replaces a newer one.
    fn publish(&self, shared: &Mutex<Shared>, scene: &Arc<OutputScene>, now: Instant) -> bool {
        with_shared(shared, |shared| {
            shared.on_air.expire(now);
            super::shared::drop_idle_black_if_empty(shared);
            if let Some(newest) = &*self.newest.load()
                && newest.still_shows(shared, scene)
            {
                return false;
            }
            let frame = OutputFrame::new(shared, Arc::clone(scene));
            self.newest.store(Some(Arc::new(frame)));
            self.waker.wake();
            true
        })
    }

    pub(in crate::app) fn waker(&self) -> &Waker {
        &self.waker
    }

    pub(in crate::app) fn note_painted(&self, at: Instant) {
        if let Some(painted) = &mut *lock(&self.painted) {
            painted.push(at);
        }
    }

    /// Starts keeping the paint times.
    pub(in crate::app) fn keep_painted(&self) {
        *lock(&self.painted) = Some(Vec::new());
    }

    pub(in crate::app) fn painted(&self) -> Vec<Instant> {
        lock(&self.painted).clone().unwrap_or_default()
    }

    /// Lets go of the frame and its textures. The next publish always stores one.
    pub(in crate::app) fn clear(&self) {
        self.newest.store(None);
    }

    /// The backdrop the deferred output window paints. Holds the previous one until `gpu`'s
    /// engine can draw `wanted`.
    pub(in crate::app) fn choose_backdrop(
        &self,
        wanted: &crate::backdrop::Picture,
        gpu: Option<&eframe::egui_wgpu::RenderState>,
    ) -> crate::backdrop::Picture {
        let mut shown = lock(&self.backdrop_shown);
        match gpu {
            Some(gpu) => crate::backdrop::with_engine(gpu, |engine| shown.choose(wanted, engine)),
            None => shown.choose(wanted, None),
        }
    }

    pub(in crate::app) fn backdrop_waiting(&self) -> bool {
        lock(&self.backdrop_shown).waiting()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl PatmosApp {
    /// For a video or shader thread with something new to show. It reaches the projector's
    /// thread first, and by itself: the operator window may be busy.
    pub(in crate::app) fn picture_wake(
        &self,
        ctx: &egui::Context,
    ) -> impl Fn() + Send + Sync + 'static {
        let (ctx, output_id) = (ctx.clone(), self.output_id);
        let frames = Arc::clone(&self.output_frames);
        move || {
            frames.waker.wake();
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(output_id);
        }
    }

    /// Publishes what the output shows now, and wakes the output when that changed. An unchanged
    /// picture costs comparisons only: no texture or template is copied.
    pub(in crate::app) fn publish_output(&self, ctx: &egui::Context) {
        let newest = self.output_frames.newest();
        let next_look = self.selection_template().key;
        let scene = match newest {
            Some(newest) if self.scene_is(&newest.scene, next_look) => Arc::clone(&newest.scene),
            _ => Arc::new(OutputScene {
                backgrounds: self.background_snapshot(),
                templates: self.templates.snapshot(),
                backdrop: self.backdrop.picture(),
                next_look,
            }),
        };
        if self
            .output_frames
            .publish(&self.shared, &scene, Instant::now())
        {
            ctx.request_repaint_of(self.output_id);
        }
    }

    fn scene_is(&self, scene: &OutputScene, next_look: TemplateKey) -> bool {
        scene.next_look == next_look
            && self.templates.is_snapshot(&scene.templates)
            && self.backdrop.is_picture(&scene.backdrop)
            && self.is_background_snapshot(&scene.backgrounds)
    }
}

/// What the output tells the operator window after a pass.
struct Painted {
    at: Instant,
    size: Option<[u32; 2]>,
    /// A fade was running, so this pass counts in its frame stats.
    fading: bool,
    /// The output asked for its next frame.
    awake: bool,
    /// The change the painted frame carried.
    input_at: Option<Instant>,
}

impl Painted {
    fn report_to(self, shared: &Mutex<Shared>) {
        with_shared(shared, |shared| self.report(shared));
    }

    fn report(self, shared: &mut Shared) {
        let previous = shared.output_painted_at.replace(self.at);
        output_watch::note_output_gap(previous, self.at, shared.output_awake);
        shared.output_awake = self.awake;
        if self.size.is_some() {
            shared.output_size = self.size;
        }
        // Only frames of a running fade count: an idle output is not redrawn, so the gap before
        // a fade would read as one very slow frame.
        if self.fading {
            shared.stats.record(self.at);
        }
        // A change made after this frame was published still waits for its own paint.
        if let Some(input_at) = self.input_at
            && shared.pending == Some(input_at)
        {
            shared.pending = None;
            let delay = self.at.saturating_duration_since(input_at);
            log::info!("key to paint: {:.1} ms", delay.as_secs_f64() * 1000.0);
            shared.last_delay = Some(delay);
        }
    }
}

/// One pass of the output window.
pub(in crate::app) fn output_viewport(
    ui: &mut egui::Ui,
    shared: &Mutex<Shared>,
    frames: &OutputFrames,
    output_id: egui::ViewportId,
    gpu: Option<&eframe::egui_wgpu::RenderState>,
) {
    // A minimized window runs no ui, so the operator window restores this one
    // (`PatmosApp::watch_output`).
    if ui.input(|input| input.viewport().close_requested()) {
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
    }
    // The operator window publishes before it shows this viewport.
    let Some(mut frame) = frames.newest() else {
        return;
    };
    // The key's change is in this very paint, even while the operator window is minimized and
    // publishes nothing.
    let ctx = ui.ctx().clone();
    if run_output_keys(ui, &ctx, shared, frames, output_id)
        && let Some(newest) = frames.newest()
    {
        frame = newest;
    }

    let backdrop = frames.choose_backdrop(frame.backdrop(), gpu);
    egui::CentralPanel::no_frame().show(ui, |ui| {
        paint_frame(ui, &frame, Instant::now(), &backdrop);
    });

    let now = Instant::now();
    let awake = frame.is_moving(now) || frames.backdrop_waiting();
    // egui 0.37 keeps `RawInput::screen_rect` as the viewport rect.
    let size = super::output_pixel_size(ui.ctx().viewport_rect(), ui.pixels_per_point());
    frames.note_painted(now);
    painted(&frame, now, size, awake).report_to(shared);
    if awake {
        ui.ctx().request_repaint();
        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
    } else if warm_next_look(ui, &frame) {
        ui.ctx().request_repaint();
    }
    atlas::watch(ui.ctx(), "output");
}

/// Rasterises a few letters of the selection's look. True while some are left. Neither caller
/// runs it during a fade, and it does nothing with a live video or a running text on. The
/// projector's thread also waits for a quiet spell first. The fallback viewport does not: there a
/// step can share the pass of a cut, or come between the frames of a video background.
pub(in crate::app) fn warm_next_look(ui: &egui::Ui, frame: &OutputFrame) -> bool {
    if frame.video_live || frame.on_air.has_motion() {
        return false;
    }
    let OutputScene {
        templates,
        next_look,
        ..
    } = &*frame.scene;
    output::rect_size(ui.max_rect())
        .is_some_and(|size| atlas::warm(ui.ctx(), &templates.lookup(*next_look), size))
}

fn painted(frame: &OutputFrame, at: Instant, size: Option<[u32; 2]>, awake: bool) -> Painted {
    Painted {
        at,
        size,
        fading: frame.is_fading(at),
        awake,
        input_at: frame.input_at,
    }
}

/// The render thread's report for the frame it presented at `at`.
pub(in crate::app) fn report_painted(
    shared: &Mutex<Shared>,
    frame: &OutputFrame,
    at: Instant,
    size: [u32; 2],
    awake: bool,
) {
    painted(frame, at, Some(size), awake).report_to(shared);
}

/// Runs the keys pressed on the output window and publishes their result. True when the output
/// has a new frame. `ctx` is the operator window's, which is woken.
pub(in crate::app) fn run_output_keys(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    shared: &Mutex<Shared>,
    frames: &OutputFrames,
    output_id: egui::ViewportId,
) -> bool {
    let Some(frame) = frames.newest() else {
        return false;
    };
    // F3 works even while the other keys are blocked.
    let black = keys::take_black(ui);
    if black {
        apply_command(shared, patmos_core::Command::ToggleBlack, ctx, output_id);
    }
    let other = !frame.keys_blocked && run_keys(ui, ctx, shared, frame.video_live, output_id);
    (black || other) && frames.publish(shared, &frame.scene, Instant::now())
}

/// Runs the commands of the keys pressed on the output window. True when there was one.
fn run_keys(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    shared: &Mutex<Shared>,
    video_live: bool,
    output_id: egui::ViewportId,
) -> bool {
    let actions = take_commands(ui, true, video_live);
    let any = !actions.is_empty();
    for action in actions {
        match action {
            keys::KeyAction::Command(command) => {
                apply_command(shared, command, ctx, output_id);
            }
            keys::KeyAction::Video(command) => {
                live_video::push_video_command(shared, command);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
                ctx.request_repaint_of(output_id);
            }
            keys::KeyAction::Auto => {
                if auto_mode::toggle_auto(shared, Instant::now()) {
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
            }
            keys::KeyAction::StopAnnouncements => {
                announce::stop_all(shared, ctx, output_id);
            }
            keys::KeyAction::Freeze => toggle_freeze_shared(shared, ctx, output_id),
            keys::KeyAction::ToggleProjection => {
                with_shared(shared, |shared| shared.toggle_projection = true);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            keys::KeyAction::Reset => {
                with_shared(shared, |shared| shared.reset_show = true);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            // The run order is the operator window's.
            keys::KeyAction::SelectAll | keys::KeyAction::OpenItem { .. } => {}
            // So is the shortcuts page.
            keys::KeyAction::Shortcuts => {}
            // The output window has no centre cards. Enter stays an operator action.
            keys::KeyAction::Centre => {}
        }
    }
    any
}

/// Paints `frame` as it looks at `now` into the whole of `ui`. `backdrop` is the picture
/// this surface can draw: the frame's, or the one it held while a shader compiled.
pub(in crate::app) fn paint_frame(
    ui: &egui::Ui,
    frame: &OutputFrame,
    now: Instant,
    backdrop: &crate::backdrop::Picture,
) {
    let rect = ui.max_rect();
    if let Some(test) = &frame.test {
        output::paint_test(ui.painter(), rect, &test.name, &test.resolution);
        return;
    }
    let OutputScene {
        backgrounds,
        templates,
        backdrop: _,
        next_look: _,
    } = &*frame.scene;
    let resolve = |key| backgrounds.get(key);
    let template_of = |key| templates.lookup(key);
    let video = |item: i64| frame.video_frames.get(&item);
    let frame_px = super::output_pixel_size(rect, ui.pixels_per_point()).unwrap_or([1920, 1080]);
    let fit = output::FitSource {
        frame_px,
        key: &|key| backgrounds.fit_of_key(key),
        video: &|item| backgrounds.fit_of_item(item),
    };
    crate::backdrop::paint_with(backdrop, now, |generated| {
        output::paint_fade(
            ui.painter(),
            rect,
            &frame.fade,
            now,
            &resolve,
            &template_of,
            &video,
            &fit,
            generated,
        );
    });
    // Over whatever is shown, a frozen output included. Preto covers them too.
    let on_air = on_air_at(&frame.on_air, now);
    request_on_air_repaint(
        ui.ctx(),
        &[ui.ctx().viewport_id(), egui::ViewportId::ROOT],
        &on_air,
        now,
    );
    if !frame.blacked {
        output::paint_announcements(ui.painter(), rect, on_air.entries(), now);
    }
}

/// What is still on air at `now`. The operator window removes ended entries from [`Shared`];
/// a late one does not hold a text on the projector past its time.
fn on_air_at(published: &OnAirSet, now: Instant) -> Cow<'_, OnAirSet> {
    let mut on_air = Cow::Borrowed(published);
    if published.next_expiry(now) == Some(Duration::ZERO) {
        on_air.to_mut().expire(now);
    }
    on_air
}

#[cfg(test)]
mod tests {
    use patmos_core::announce::{AnnounceMotion, AnnouncePos};
    use patmos_core::{BackgroundKey, Command, OutputState};
    use patmos_library::MediaId;

    use super::super::tests::two_songs;
    use super::*;

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    /// The first song live, its picture settled and published.
    fn on_air(ctx: &egui::Context) -> PatmosApp {
        let (mut app, item, _) = two_songs();
        app.go_live(item, 0, ctx);
        with_shared(&app.shared, |shared| {
            shared.fade = Fade::settled(shared.fade.to.clone(), Instant::now());
        });
        app.publish_output(ctx);
        app
    }

    fn newest(app: &PatmosApp) -> Arc<OutputFrame> {
        app.output_frames.newest().expect("a published frame")
    }

    fn picture(ctx: &egui::Context, name: &str) -> egui::TextureHandle {
        let image = egui::ColorImage::filled([4, 4], egui::Color32::RED);
        ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
    }

    fn put_text_on_air(app: &PatmosApp, text: &str, duration: Option<Duration>, now: Instant) {
        with_shared(&app.shared, |shared| {
            shared.on_air.publish(
                1,
                "aviso",
                text,
                AnnouncePos::Top,
                AnnounceMotion::Still,
                duration,
                now,
            );
        });
    }

    /// Paints with `draw` on a 1280×720 output and returns each text with its opacity.
    fn painted(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        draw: impl FnMut(&mut egui::Ui),
    ) -> Vec<(String, f32)> {
        fn collect(shape: &egui::Shape, texts: &mut Vec<(String, f32)>) {
            match shape {
                // The fill is the last copy of a line: the shadow and the outline are under it.
                egui::Shape::Text(text) => {
                    let line = text.galley.text().to_owned();
                    texts.retain(|(other, _)| *other != line);
                    texts.push((line, text.opacity_factor));
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|one| collect(one, texts)),
                _ => {}
            }
        }
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0));
        let input = egui::RawInput {
            screen_rect: Some(rect),
            events,
            ..Default::default()
        };
        let output = ctx.run_ui(input, draw);
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut texts);
        }
        output.drop_without_applying_deltas();
        texts
    }

    /// Runs one pass of the output window and returns the texts it painted.
    fn output_pass(ctx: &egui::Context, app: &PatmosApp, events: Vec<egui::Event>) -> Vec<String> {
        let texts = painted(ctx, events, |ui| {
            output_viewport(ui, &app.shared, &app.output_frames, app.output_id, None);
        });
        texts.into_iter().map(|(text, _)| text).collect()
    }

    fn press(key: egui::Key) -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    }

    #[test]
    fn a_slide_change_is_in_the_next_published_frame_and_copies_no_texture() {
        let ctx = context();
        let app = on_air(&ctx);
        let before = newest(&app);
        apply_command(&app.shared, Command::Next, &ctx, app.output_id);
        assert!(
            Arc::ptr_eq(&before, &newest(&app)),
            "a published frame never changes by itself"
        );
        app.publish_output(&ctx);
        let after = newest(&app);
        assert_ne!(after.fade.to, before.fade.to);
        assert_eq!(after.fade.from, before.fade.to);
        assert!(
            Arc::ptr_eq(&after.scene, &before.scene),
            "textures and templates are shared, not copied"
        );
    }

    #[test]
    fn a_slide_change_during_the_shader_wait_is_painted_at_once() {
        let ctx = context();
        let mut app = on_air(&ctx);
        app.backdrop.set_movement(0, 9);
        app.backdrop.put_live("Seda");
        app.publish_output(&ctx);
        let held = newest(&app).backdrop().clone();
        let before = painted(&ctx, Vec::new(), |ui| {
            paint_frame(ui, &newest(&app), Instant::now(), &held);
        });
        apply_command(&app.shared, Command::Next, &ctx, app.output_id);
        with_shared(&app.shared, |shared| {
            shared.fade = Fade::settled(shared.fade.to.clone(), Instant::now());
        });
        app.backdrop.set_movement(0, 15);
        app.backdrop.put_live("Nebulosa");
        app.publish_output(&ctx);
        let after = newest(&app);
        let chosen = crate::backdrop::choose_shown(after.backdrop(), &held, false);
        assert_eq!(chosen.recipe(), held.recipe());
        assert!(after.backdrop().on());
        assert_ne!(after.backdrop().recipe(), held.recipe());
        let texts = painted(&ctx, Vec::new(), |ui| {
            paint_frame(ui, &after, Instant::now(), &chosen);
        });
        let before_line = before.first().map(|(text, _)| text.as_str());
        let after_line = texts.first().map(|(text, _)| text.as_str());
        assert!(before_line.is_some(), "{before:?}");
        assert_ne!(
            before_line, after_line,
            "the new slide is painted while the old backdrop is held: {texts:?}"
        );
    }

    #[test]
    fn nothing_changed_publishes_nothing_and_does_not_wake_the_output() {
        let ctx = context();
        let mut app = on_air(&ctx);
        app.decoded.insert(MediaId(7), picture(&ctx, "still"));
        put_text_on_air(&app, "Aviso", None, Instant::now());
        with_shared(&app.shared, |shared| {
            shared.video_frames.insert(4, picture(&ctx, "video"));
            shared.test_pattern = true;
        });
        app.publish_output(&ctx);
        output_pass(&ctx, &app, Vec::new());
        let first = newest(&app);
        let (watched, woken) = watched_context();
        for _ in 0..3 {
            app.publish_output(&watched);
        }
        assert!(Arc::ptr_eq(&first, &newest(&app)));
        assert_eq!(*woken.lock().unwrap(), []);
    }

    #[test]
    fn a_new_frame_wakes_the_output() {
        let ctx = context();
        let app = on_air(&ctx);
        with_shared(&app.shared, |shared| shared.test_pattern = true);
        let (watched, woken) = watched_context();
        app.publish_output(&watched);
        assert_eq!(*woken.lock().unwrap(), [app.output_id]);
    }

    /// A new context and the viewports it is asked to repaint. New, because egui does not report a
    /// request while an earlier one for that viewport is still waiting.
    fn watched_context() -> (egui::Context, Arc<Mutex<Vec<egui::ViewportId>>>) {
        let ctx = egui::Context::default();
        let woken = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&woken);
        ctx.set_request_repaint_callback(move |info| seen.lock().unwrap().push(info.viewport_id));
        (ctx, woken)
    }

    #[test]
    fn every_kind_of_change_is_published() {
        type Change = fn(&mut PatmosApp, &egui::Context);
        let changes: [(&str, Change); 9] = [
            ("a decoded background", |app, ctx| {
                app.decoded.insert(MediaId(7), picture(ctx, "still"));
            }),
            ("a model", |app, _| {
                let mut look = patmos_core::Template::standard();
                look.name = "Novo".to_owned();
                super::super::lock_library(&app.library)
                    .add_template(&look)
                    .expect("template");
                app.reload_templates().expect("reload");
            }),
            ("the fundo animado", |app, _| app.backdrop.set_on(true)),
            ("a live video frame", |app, ctx| {
                let frame = picture(ctx, "video");
                with_shared(&app.shared, |shared| shared.video_frames.insert(4, frame));
            }),
            ("an announcement", |app, _| {
                put_text_on_air(app, "Aviso", None, Instant::now());
            }),
            ("the test pattern", |app, _| {
                with_shared(&app.shared, |shared| shared.test_pattern = true);
            }),
            ("blocked keys", |app, _| {
                with_shared(&app.shared, |shared| shared.keys_blocked ^= true);
            }),
            ("a clear", |app, ctx| {
                let black = Command::ToggleBlack;
                apply_command(&app.shared, black, ctx, app.output_id);
            }),
            ("nothing live", |app, _| {
                with_shared(&app.shared, |shared| {
                    super::super::retarget(shared, OutputState::Black);
                });
            }),
        ];
        for (name, change) in changes {
            let ctx = context();
            let mut app = on_air(&ctx);
            let before = newest(&app);
            change(&mut app, &ctx);
            app.publish_output(&ctx);
            assert!(!Arc::ptr_eq(&before, &newest(&app)), "{name}");
        }
    }

    #[test]
    fn the_output_paints_the_published_frame_and_not_the_state_behind_it() {
        let ctx = context();
        let app = on_air(&ctx);
        let line = output_pass(&ctx, &app, Vec::new());
        assert!(!line.is_empty(), "the live line is on the output");
        with_shared(&app.shared, |shared| {
            shared.fade = Fade::settled(OutputState::Black, Instant::now());
        });
        assert_eq!(output_pass(&ctx, &app, Vec::new()), line);
        app.publish_output(&ctx);
        assert_eq!(output_pass(&ctx, &app, Vec::new()), Vec::<String>::new());
    }

    #[test]
    fn a_key_on_the_output_window_is_in_that_same_paint() {
        let ctx = context();
        let app = on_air(&ctx);
        output_pass(&ctx, &app, Vec::new());
        let before = newest(&app);
        // The operator window does not run here, as when it is minimized.
        output_pass(&ctx, &app, press(egui::Key::ArrowRight));
        assert_ne!(newest(&app).fade.to, before.fade.to);
        let waiting = with_shared(&app.shared, |shared| shared.pending);
        assert_eq!(waiting, None, "painted in the pass of the key");
    }

    #[test]
    fn the_idle_output_readies_the_letters_of_the_selected_look_and_then_rests() {
        let ctx = context();
        let app = on_air(&ctx);
        let warming = |ctx: &egui::Context| {
            let frame = newest(&app);
            let mut more = false;
            painted(ctx, Vec::new(), |ui| more = warm_next_look(ui, &frame));
            more
        };
        assert!(warming(&ctx));
        // The passes the output asks itself for finish the rest.
        for _ in 0..100 {
            output_pass(&ctx, &app, Vec::new());
        }
        assert!(!warming(&ctx));
    }

    #[test]
    fn blocked_keys_do_nothing_on_the_output_window() {
        let ctx = context();
        let app = on_air(&ctx);
        with_shared(&app.shared, |shared| shared.keys_blocked = true);
        app.publish_output(&ctx);
        let before = newest(&app);
        output_pass(&ctx, &app, press(egui::Key::ArrowRight));
        assert!(Arc::ptr_eq(&before, &newest(&app)));
    }

    #[test]
    fn a_change_that_is_not_published_yet_still_waits_for_its_paint() {
        let ctx = context();
        let app = on_air(&ctx);
        apply_command(&app.shared, Command::Next, &ctx, app.output_id);
        let waiting = |app: &PatmosApp| with_shared(&app.shared, |shared| shared.pending.is_some());
        output_pass(&ctx, &app, Vec::new());
        assert!(waiting(&app), "the old frame was painted");
        app.publish_output(&ctx);
        output_pass(&ctx, &app, Vec::new());
        assert!(!waiting(&app));
        let painted = newest(&app);
        app.publish_output(&ctx);
        assert!(
            Arc::ptr_eq(&painted, &newest(&app)),
            "the paint itself is not a change"
        );
    }

    #[test]
    fn an_ended_announcement_leaves_the_output_without_a_new_frame() {
        let ctx = context();
        let app = on_air(&ctx);
        let now = Instant::now();
        put_text_on_air(&app, "Acaba", Some(Duration::from_millis(40)), now);
        app.publish_output(&ctx);
        let frame = newest(&app);
        let shown = |at| on_air_at(&frame.on_air, at).entries().len();
        assert_eq!(shown(now), 1);
        assert_eq!(shown(now + Duration::from_millis(41)), 0);
    }

    #[test]
    fn turning_the_projection_off_lets_go_of_the_textures() {
        let ctx = context();
        let app = on_air(&ctx);
        app.output_frames.clear();
        assert!(app.output_frames.newest().is_none());
        app.publish_output(&ctx);
        assert!(app.output_frames.newest().is_some());
    }

    /// The app with a fade of `duration` published, and that frame.
    fn fading(
        ctx: &egui::Context,
        from: OutputState,
        to: OutputState,
        duration: Duration,
    ) -> (PatmosApp, Arc<OutputFrame>, Instant) {
        let app = on_air(ctx);
        let start = Instant::now();
        with_shared(&app.shared, |shared| {
            shared.fade = Fade::settled(from, start).retarget(to, start, duration);
        });
        app.publish_output(ctx);
        let frame = newest(&app);
        (app, frame, start)
    }

    fn line(text: &str, background: Option<BackgroundKey>) -> OutputState {
        OutputState::Show {
            text: Some(text.to_owned()),
            background,
            template: patmos_core::TemplateKey(0),
        }
    }

    #[track_caller]
    fn assert_texts(got: &[(String, f32)], expect: &[(&str, f32)]) {
        let same = got.len() == expect.len()
            && got
                .iter()
                .zip(expect)
                .all(|(got, expect)| got.0 == expect.0 && (got.1 - expect.1).abs() < 0.001);
        assert!(same, "{got:?} should be {expect:?}");
    }

    #[test]
    fn a_paint_after_a_gap_shows_the_blend_of_the_time_that_passed() {
        let ctx = context();
        let ms = Duration::from_millis;
        let key = Some(BackgroundKey::BUILT_IN);
        // One frame, published once: nothing advances it between these paints.
        let (_app, frame, start) = fading(&ctx, line("sai", key), line("entra", key), ms(400));
        let at = |late| {
            painted(&ctx, Vec::new(), |ui| {
                paint_frame(ui, &frame, start + ms(late), frame.backdrop());
            })
        };
        assert_texts(&at(0), &[("sai", 1.0)]);
        assert_texts(&at(50), &[("sai", 0.75)]);
        // The operator window held the thread for 300 ms: not 0.75 again, nor one step after it.
        assert_texts(&at(350), &[("entra", 0.75)]);
        assert_texts(&at(400), &[("entra", 1.0)]);
        assert_texts(&at(9_000), &[("entra", 1.0)]);

        let to_black = line("sai", key);
        let (_app, frame, start) = fading(&ctx, to_black, OutputState::Black, ms(300));
        let at = |late| {
            painted(&ctx, Vec::new(), |ui| {
                paint_frame(ui, &frame, start + ms(late), frame.backdrop());
            })
        };
        assert_texts(&at(225), &[("sai", 0.25)]);
        assert_texts(&at(300), &[]);
    }

    #[test]
    fn an_ended_fade_lets_the_picture_it_left_go() {
        let ctx = context();
        let from = OutputState::Video { item: 4 };
        let (mut app, _, start) = fading(&ctx, from, line("entra", None), Duration::from_secs(60));
        with_shared(&app.shared, |shared| {
            shared.video_frames.insert(4, picture(&ctx, "video"));
        });
        app.pump_live_video(&ctx);
        app.publish_output(&ctx);
        assert_eq!(newest(&app).video_frames.len(), 1, "still fading out");
        with_shared(&app.shared, |shared| {
            shared.fade.start = start - Duration::from_secs(60);
        });
        app.pump_live_video(&ctx);
        app.publish_output(&ctx);
        assert_eq!(newest(&app).video_frames.len(), 0);
    }

    fn press_output_f3(ctx: &egui::Context, app: &PatmosApp) {
        output_pass(ctx, app, press(egui::Key::F3));
        output_pass(
            ctx,
            app,
            vec![egui::Event::Key {
                key: egui::Key::F3,
                physical_key: Some(egui::Key::F3),
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }

    fn live_black(app: &PatmosApp) -> bool {
        with_shared(&app.shared, |shared| {
            shared.live.as_ref().is_some_and(|live| live.clear().black)
        })
    }

    fn block_output_keys(app: &PatmosApp, ctx: &egui::Context) {
        with_shared(&app.shared, |shared| shared.keys_blocked = true);
        app.publish_output(ctx);
    }

    /// 15-ux/65: a clicker's blank button, on the output window.
    #[test]
    fn the_dot_key_blacks_and_restores_from_the_output_window() {
        let ctx = context();
        let app = on_air(&ctx);
        output_pass(&ctx, &app, press(egui::Key::Period));
        assert!(live_black(&app), "\".\" blacks the output");
        // Let go, or egui reads the second press as a repeat.
        let mut release = press(egui::Key::Period);
        if let egui::Event::Key { pressed, .. } = &mut release[0] {
            *pressed = false;
        }
        output_pass(&ctx, &app, release);
        output_pass(&ctx, &app, press(egui::Key::Period));
        assert!(!live_black(&app), "a second one restores it");
    }

    #[test]
    fn f3_blacks_and_restores_from_the_output_window() {
        let ctx = context();

        let assert_round_trip = |app: &PatmosApp, state: &str| {
            assert!(!live_black(app), "{state}: starts showing");
            press_output_f3(&ctx, app);
            assert!(live_black(app), "{state}: F3 blacks the output");
            press_output_f3(&ctx, app);
            assert!(!live_black(app), "{state}: a second F3 restores it");
        };

        // Keys blocked, as when a text field, a dialog, a menu, a sheet or the background
        // player has the operator window.
        let app = on_air(&ctx);
        block_output_keys(&app, &ctx);
        assert_round_trip(&app, "blocked keys");

        // Recording also blocks the other keys on the output window.
        let mut app = on_air(&ctx);
        app.open_recording();
        with_shared(&app.shared, |shared| shared.keys_blocked = true);
        app.publish_output(&ctx);
        assert_round_trip(&app, "recording");

        // Frozen: the wall goes black at once, then the held picture comes back.
        let app = on_air(&ctx);
        with_shared(&app.shared, |shared| {
            shared.fade = patmos_core::Fade::settled(shared.fade.to.clone(), Instant::now());
            assert!(super::super::shared::set_frozen(shared, true));
        });
        app.publish_output(&ctx);
        let held = newest(&app).fade.to.clone();
        assert_ne!(held, OutputState::Black);
        press_output_f3(&ctx, &app);
        app.publish_output(&ctx);
        assert_eq!(newest(&app).fade.to, OutputState::Black);
        assert!(with_shared(&app.shared, |shared| shared.frozen));
        press_output_f3(&ctx, &app);
        app.publish_output(&ctx);
        assert_eq!(newest(&app).fade.to, held);
        assert!(with_shared(&app.shared, |shared| shared.frozen));

        // Only an announcement on air.
        let mut app = on_air(&ctx);
        put_text_on_air(&app, "Culto agora", None, Instant::now());
        app.end_live(&ctx);
        app.publish_output(&ctx);
        let before = output_pass(&ctx, &app, Vec::new());
        assert!(
            before.iter().any(|line| line.contains("Culto agora")),
            "{before:?}"
        );
        press_output_f3(&ctx, &app);
        app.publish_output(&ctx);
        let hidden = output_pass(&ctx, &app, Vec::new());
        assert!(
            hidden.iter().all(|line| !line.contains("Culto agora")),
            "{hidden:?}"
        );
        press_output_f3(&ctx, &app);
        app.publish_output(&ctx);
        let restored = output_pass(&ctx, &app, Vec::new());
        assert!(
            restored.iter().any(|line| line.contains("Culto agora")),
            "{restored:?}"
        );
    }
}
