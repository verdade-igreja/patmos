use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{AnnounceMotion, AnnouncePos};

use super::super::shared::with_shared;
use super::super::tests::two_songs;
use super::render::{Canvas, Geometry, Picture, rest, retarget_pictures, shortest_frame};
use super::{ProjectorLink, Waker, own_thread_wanted};
use crate::app::PatmosApp;

const FULL_HD: Geometry = Geometry {
    size: [1920, 1080],
    scale: 1.0,
    refresh_hz: None,
};

#[test]
fn the_output_has_its_own_thread_unless_the_old_window_is_asked_for() {
    assert!(own_thread_wanted(None));
    assert!(own_thread_wanted(Some("")));
    assert!(own_thread_wanted(Some("thread")));
    assert!(!own_thread_wanted(Some("viewport")));
    assert!(!own_thread_wanted(Some(" Viewport ")));
}

#[test]
fn hiding_takes_the_wish_back() {
    let link = ProjectorLink::default();
    assert!(!link.has_failed());
    link.hide();
    assert!(super::lock(&link.wanted).is_none());
}

/// Where the picture has pixels, in pixels.
fn drawn(picture: &Picture) -> egui::Rect {
    let mut all = egui::Rect::NOTHING;
    for clipped in &picture.primitives {
        if let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive {
            all |= mesh.calc_bounds();
        }
    }
    all * picture.pixels_per_point
}

#[test]
fn the_canvas_paints_the_published_slide_at_the_window_size_and_scale() {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let (mut app, item, _) = two_songs();
    app.go_live(item, 0, &ctx);
    app.publish_output(&ctx);
    let frame = app.output_frames.newest().expect("published");
    let later = Instant::now() + Duration::from_secs(5);
    let mut canvas = Canvas::new();
    let picture = canvas.paint(&frame, FULL_HD, 8192, later, frame.backdrop());
    let full = drawn(&picture);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0));
    assert!(screen.expand(1.0).contains_rect(full), "{full:?}");
    assert!(full.width() > 100.0, "the slide text is there: {full:?}");
    // The same pixels at another scale: the picture stays the same size on the projector.
    let scaled = Geometry {
        scale: 2.0,
        ..FULL_HD
    };
    let picture = canvas.paint(&frame, scaled, 8192, later, frame.backdrop());
    assert_eq!(picture.pixels_per_point, 2.0);
    let double = drawn(&picture);
    assert!((double.width() - full.width()).abs() < 40.0, "{double:?}");
}

#[test]
fn announcements_say_when_the_next_frame_is_due() {
    let ctx = egui::Context::default();
    let (app, _, _) = two_songs();
    let mut canvas = Canvas::new();
    let mut due = |motion, duration| {
        let now = Instant::now();
        with_shared(&app.shared, |shared| {
            shared.on_air.stop_all();
            shared
                .on_air
                .publish(1, "aviso", "Aviso", AnnouncePos::Top, motion, duration, now);
        });
        app.publish_output(&ctx);
        let frame = app.output_frames.newest().expect("published");
        // egui asks for another pass in each of its first two.
        canvas.paint(&frame, FULL_HD, 8192, now, frame.backdrop());
        canvas.paint(&frame, FULL_HD, 8192, now, frame.backdrop());
        canvas
            .paint(&frame, FULL_HD, 8192, now, frame.backdrop())
            .repaint
    };
    assert_eq!(due(AnnounceMotion::Still, None), Duration::MAX, "it stays");
    let ends = due(AnnounceMotion::Still, Some(Duration::from_secs(9)));
    assert!(
        ends > Duration::ZERO && ends <= Duration::from_secs(9),
        "{ends:?}"
    );
    assert_eq!(due(AnnounceMotion::Scrolling, None), Duration::ZERO);
}

#[test]
fn a_key_command_wakes_the_render_thread() {
    let ctx = egui::Context::default();
    let (mut app, item, _) = two_songs();
    app.go_live(item, 0, &ctx);
    app.publish_output(&ctx);
    let frames = Arc::clone(&app.output_frames);
    frames.waker().wait(Some(Duration::ZERO));
    with_shared(&app.shared, |shared| shared.test_pattern = true);
    app.publish_output(&ctx);
    // Would hang without the wake.
    frames.waker().wait(None);
}

/// Whether the canvas has made glyphs since the last look. Takes them, as a drawn frame does.
fn new_glyphs(canvas: &mut Canvas) -> bool {
    let grew = canvas.pending.set.contains_key(&egui::TextureId::default());
    canvas.pending.clear();
    grew
}

/// Puts the first song up on a canvas that showed the idle output before, warmed or not.
/// Returns whether that slide needed new glyphs.
fn first_slide_needs_glyphs(warm: bool) -> bool {
    let ctx = egui::Context::default();
    crate::operator::apply_style(&ctx);
    let (mut app, item, _) = two_songs();
    app.publish_output(&ctx);
    let idle = app.output_frames.newest().expect("published");
    let mut canvas = Canvas::new();
    canvas.paint(&idle, FULL_HD, 8192, Instant::now(), idle.backdrop());
    if warm {
        let mut passes = 1;
        while canvas.warm(&idle, FULL_HD, 8192) {
            passes += 1;
            assert!(passes < 200, "the warm-up never ends");
        }
        assert!(passes > 1, "a few letters per pass");
    }
    new_glyphs(&mut canvas);
    app.go_live(item, 0, &ctx);
    app.publish_output(&ctx);
    let frame = app.output_frames.newest().expect("published");
    canvas.paint(
        &frame,
        FULL_HD,
        8192,
        Instant::now() + Duration::from_secs(5),
        frame.backdrop(),
    );
    new_glyphs(&mut canvas)
}

#[test]
fn a_warmed_canvas_puts_the_first_slide_up_without_new_glyphs() {
    assert!(first_slide_needs_glyphs(false), "the check sees glyphs");
    assert!(!first_slide_needs_glyphs(true));
}

#[test]
fn a_canvas_with_a_running_text_is_not_warmed() {
    let ctx = egui::Context::default();
    let (app, _, _) = two_songs();
    let now = Instant::now();
    with_shared(&app.shared, |shared| {
        shared.on_air.publish(
            1,
            "aviso",
            "Aviso",
            AnnouncePos::Top,
            AnnounceMotion::Scrolling,
            None,
            now,
        );
    });
    app.publish_output(&ctx);
    let frame = app.output_frames.newest().expect("published");
    let mut canvas = Canvas::new();
    canvas.paint(&frame, FULL_HD, 8192, now, frame.backdrop());
    new_glyphs(&mut canvas);
    assert!(!canvas.warm(&frame, FULL_HD, 8192));
    assert!(!new_glyphs(&mut canvas));
}

/// How many warm steps a rest takes. `step` says whether letters are left.
fn warm_steps(waker: &Waker, mut step: impl FnMut(usize) -> bool) -> usize {
    let mut steps = 0;
    rest(waker, Duration::from_millis(10), || {
        steps += 1;
        step(steps)
    });
    steps
}

#[test]
fn warming_waits_for_a_quiet_projector_and_gives_way_to_a_wake() {
    let waker = Waker::default();
    waker.wake();
    assert_eq!(warm_steps(&waker, |_| true), 0, "something to paint");
    let woken_in_the_second = warm_steps(&waker, |step| {
        if step == 2 {
            waker.wake();
        }
        true
    });
    assert_eq!(woken_in_the_second, 2);
    // With no letters left it sleeps until a wake, which this one sends itself.
    let finished = warm_steps(&waker, |step| {
        if step == 3 {
            waker.wake();
        }
        step < 3
    });
    assert_eq!(finished, 3);
}

fn mesh(id: egui::TextureId) -> egui::ClippedPrimitive {
    egui::ClippedPrimitive {
        clip_rect: egui::Rect::EVERYTHING,
        primitive: egui::epaint::Primitive::Mesh(egui::Mesh::with_texture(id)),
    }
}

#[test]
fn pictures_get_this_renderers_id_and_an_unknown_one_is_left_out() {
    let atlas = egui::TextureId::default();
    let (still, video) = (egui::TextureId::Managed(7), egui::TextureId::Managed(9));
    let own = |id| (id == still).then_some(egui::TextureId::User(3));
    let ids = |primitives: &[egui::ClippedPrimitive]| {
        primitives
            .iter()
            .map(|clipped| match &clipped.primitive {
                egui::epaint::Primitive::Mesh(mesh) => mesh.texture_id,
                _ => unreachable!("only meshes here"),
            })
            .collect::<Vec<_>>()
    };
    let mut known = vec![mesh(still), mesh(atlas)];
    assert!(retarget_pictures(&mut known, own));
    assert_eq!(ids(&known), [egui::TextureId::User(3), atlas]);
    let mut missing = vec![mesh(video), mesh(atlas)];
    assert!(!retarget_pictures(&mut missing, own));
    assert_eq!(ids(&missing), [atlas]);
}

#[test]
fn an_unknown_refresh_rate_is_taken_as_60_hz() {
    let usual = shortest_frame(Some(60.0));
    assert_eq!(usual, Duration::from_secs_f32(0.0125));
    for unknown in [None, Some(0.0), Some(f32::NAN), Some(f32::INFINITY)] {
        assert_eq!(shortest_frame(unknown), usual, "{unknown:?}");
    }
    assert!(shortest_frame(Some(144.0)) < usual);
}

/// Whether the app asks for its ui to run, in a pass of a window that is `covered` or not.
fn asks_for_ui(app: &mut PatmosApp, ctx: &egui::Context, covered: bool, ui_runs: bool) -> bool {
    let mut input = egui::RawInput::default();
    let window = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    window.minimized = Some(false);
    window.occluded = Some(covered);
    let output = ctx.run_logic(&input, |ctx| {
        app.ask_for_hidden_ui(ctx);
        if ui_runs {
            app.renew_hidden_ui(ctx);
        }
    });
    output
        .viewport_commands
        .values()
        .any(|commands| commands.contains(&egui::ViewportCommand::RequestPaintWhileHidden))
}

#[test]
fn a_covered_operator_window_keeps_working_for_the_projector() {
    let ctx = egui::Context::default();
    let (app, _, _) = two_songs();
    let mut app = app.with_projector(Some(Arc::default()));
    assert!(!asks_for_ui(&mut app, &ctx, false, true), "it runs anyway");
    assert!(asks_for_ui(&mut app, &ctx, true, false), "just covered");
    assert!(!asks_for_ui(&mut app, &ctx, true, false), "asked already");
    assert!(asks_for_ui(&mut app, &ctx, true, true), "for the next wake");
    assert!(!asks_for_ui(&mut app, &ctx, false, true), "shown again");
    assert!(asks_for_ui(&mut app, &ctx, true, false), "covered again");
}

#[test]
fn the_old_output_window_needs_no_help_to_keep_a_covered_operator_working() {
    let ctx = egui::Context::default();
    let (mut app, _, _) = two_songs();
    assert!(!asks_for_ui(&mut app, &ctx, true, true));
}

/// The window as the system made it, a moment after it opened.
#[cfg(any(windows, target_os = "linux"))]
#[derive(Default)]
struct OneWindow {
    window: Option<winit::window::Window>,
    until: Option<Instant>,
    /// The window's size, and its monitor's.
    sizes: Option<([u32; 2], [u32; 2])>,
}

#[cfg(any(windows, target_os = "linux"))]
impl winit::application::ApplicationHandler for OneWindow {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        // A machine with no screen has nothing to fill.
        if event_loop.available_monitors().next().is_none() {
            event_loop.exit();
            return;
        }
        let builder = crate::app::output_builder(0, false, [960.0, 540.0], "test");
        let window = egui_winit::create_window(&egui::Context::default(), event_loop, &builder)
            .expect("a window");
        self.window = Some(window);
        let until = Instant::now() + Duration::from_secs(1);
        self.until = Some(until);
        event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(until));
    }

    fn window_event(
        &mut self,
        _: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        _: winit::event::WindowEvent,
    ) {
    }

    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let (Some(window), Some(until)) = (&self.window, self.until) else {
            return;
        };
        if Instant::now() < until {
            return;
        }
        let inner = window.inner_size();
        let screen = window.current_monitor().expect("a monitor").size();
        self.sizes = Some((inner.into(), screen.into()));
        event_loop.exit();
    }
}

/// egui asks for the builder's size after the window is fullscreen, and Windows obeys: the
/// output filled a quarter of the projector until it was moved to another screen and back.
#[cfg(any(windows, target_os = "linux"))]
#[cfg_attr(
    target_os = "linux",
    ignore = "needs a window manager: run it under gnome-shell on a virtual screen"
)]
#[test]
fn the_output_fills_its_screen_when_it_opens() {
    #[cfg(windows)]
    use winit::platform::windows::EventLoopBuilderExtWindows as _;
    #[cfg(target_os = "linux")]
    use winit::platform::x11::EventLoopBuilderExtX11 as _;

    let event_loop = winit::event_loop::EventLoop::builder()
        .with_any_thread(true)
        .build()
        .expect("an event loop");
    let mut one = OneWindow::default();
    event_loop.run_app(&mut one).expect("the loop ran");
    if let Some((window, screen)) = one.sizes {
        println!("window {window:?}, screen {screen:?}");
        assert_eq!(window, screen);
    }
}
