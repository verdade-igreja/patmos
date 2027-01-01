//! Frame times of the output's picture on this machine's graphics card, with no window.
//!
//! `scripts/measure-frames.sh` runs it. The picture is painted at 1920×1080 (4K with `MEASURE_4K=1`) by the code the
//! projector uses, into a texture. A frame's time is everything from painting it to the card
//! having finished it. It is not run by the checks: it needs a real card and an idle machine.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor, WgpuConfiguration};
use eframe::{egui, wgpu};
use patmos_core::{BackgroundKey, Encaixe, Fade, OutputState, Template, TemplateKey};
use patmos_library::MediaId;
use patmos_video::{AudioOutput, Video, VideoOptions};

use super::still_texture::{Uploader, WaitingStills};
use super::video_texture::VideoTarget;
use crate::output::{self, FitSource};

/// The projector's size: 1920×1080, or 3840×2160 when `MEASURE_4K` is set.
static SIZE: LazyLock<[u32; 2]> = LazyLock::new(|| {
    if std::env::var_os("MEASURE_4K").is_some() {
        [3840, 2160]
    } else {
        [1920, 1080]
    }
});
const FRAMES: usize = 600;
const BUDGET: Duration = Duration::from_micros(16_667);

struct Card {
    gpu: RenderState,
    ctx: egui::Context,
    target: wgpu::Texture,
}

impl Card {
    fn new() -> Card {
        let instance = wgpu::Instance::default();
        // The app's own device settings.
        let mut config = WgpuConfiguration::default();
        crate::gpu_gate::reserve_small_blocks(&mut config);
        let gpu = pollster::block_on(RenderState::create(
            &config,
            &instance,
            None,
            RendererOptions::default(),
        ))
        .expect("a graphics device");
        let info = gpu.adapter.get_info();
        assert!(
            info.device_type != wgpu::DeviceType::Cpu,
            "software rendering ({}): these numbers would say nothing",
            info.name
        );
        println!(
            "card: {} ({:?}, {})",
            info.name, info.backend, info.driver_info
        );
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("patmos-measure"),
            size: wgpu::Extent3d {
                width: SIZE[0],
                height: SIZE[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        Card { gpu, ctx, target }
    }

    /// Paints one frame with `draw` and waits for the card.
    fn frame(&self, time: f64, draw: &mut dyn FnMut(&egui::Context, &egui::Painter, egui::Rect)) {
        let rect =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE[0] as f32, SIZE[1] as f32));
        let input = egui::RawInput {
            screen_rect: Some(rect),
            time: Some(time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            draw(&ctx, ui.painter(), rect);
        });
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        let jobs = self
            .ctx
            .tessellate(std::mem::take(&mut output.shapes), output.pixels_per_point);
        let screen = ScreenDescriptor {
            size_in_pixels: *SIZE,
            pixels_per_point: 1.0,
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut renderer = self.gpu.renderer.write();
        for (id, deltas) in output.textures_delta.set.drain() {
            for delta in deltas {
                renderer.update_texture(device, queue, id, &delta);
            }
        }
        let mut commands = renderer.update_buffers(device, queue, &mut encoder, &jobs, &screen);
        let view = self.target.create_view(&Default::default());
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("patmos-measure"),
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
            renderer.render(&mut pass.forget_lifetime(), &jobs, &screen);
        }
        commands.push(encoder.finish());
        // Only this frame's work: a worker may be sending a picture at the same time.
        let sent = queue.submit(commands);
        device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(sent),
                timeout: None,
            })
            .expect("the card answers");
        for id in output.textures_delta.free.drain() {
            renderer.free_texture(&id);
        }
    }

    /// Runs `FRAMES` frames at 60 a second and prints what they cost.
    fn measure(
        &self,
        name: &str,
        draw: &mut dyn FnMut(&egui::Context, &egui::Painter, egui::Rect),
    ) {
        // The first frames make the textures and lay the words out.
        for frame in 0..30 {
            self.frame(f64::from(frame) / 60.0, draw);
            std::thread::sleep(BUDGET);
        }
        let mut times = Vec::with_capacity(FRAMES);
        for frame in 0..FRAMES {
            let since = Instant::now();
            self.frame((30 + frame) as f64 / 60.0, draw);
            let took = since.elapsed();
            if took > BUDGET {
                println!(
                    "  slow frame {frame}: {:.1} ms",
                    took.as_secs_f64() * 1000.0
                );
            }
            times.push(took);
            std::thread::sleep(BUDGET.saturating_sub(took));
        }
        times.sort();
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        println!(
            "{name}: median {:.2} ms, worst 1 % {:.2} ms, longest {:.2} ms, over 16.7 ms {} of {FRAMES}",
            ms(times[FRAMES / 2]),
            ms(times[FRAMES * 99 / 100]),
            ms(times[FRAMES - 1]),
            times.iter().filter(|time| **time > BUDGET).count(),
        );
    }
}

fn film(dir: &Path) -> PathBuf {
    let path = dir.join("film.mp4");
    let status = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i"])
        .arg("testsrc2=size=1920x1080:rate=30:duration=10")
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg(&path)
        .status()
        .expect("ffmpeg runs");
    assert!(status.success(), "ffmpeg made no film");
    path
}

fn show(text: &str, background: Option<BackgroundKey>) -> OutputState {
    OutputState::Show {
        text: Some(text.to_owned()),
        background,
        template: TemplateKey(0),
    }
}

#[test]
#[ignore = "a measurement on a real graphics card: scripts/measure-frames.sh"]
fn frames_on_this_card() {
    let card = Card::new();
    let template = Template::standard();
    let template_of = |_: TemplateKey| Cow::Borrowed(&template);
    let fit = FitSource {
        frame_px: *SIZE,
        key: &|_| (Encaixe::default(), *SIZE),
        video: &|_| (Encaixe::default(), *SIZE),
    };
    let picture = card.ctx.load_texture(
        "still",
        egui::ColorImage::filled([3840, 2160], egui::Color32::DARK_GRAY),
        egui::TextureOptions::LINEAR,
    );
    let words = "Canta, casa, canta\nhá pão na mesa";
    let still = show(words, Some(BackgroundKey(1)));

    card.measure("still 4K background and words", &mut |_, painter, rect| {
        output::paint(
            painter,
            rect,
            &still,
            1.0,
            &|_| Some(&picture),
            &template_of,
            &|_| None,
            &fit,
            None,
        );
    });

    // A lyric change fading, started again whenever it ends.
    let next = show(
        "Degrau por degrau\na noite se desfaz",
        Some(BackgroundKey(1)),
    );
    let mut fade = Fade {
        from: still.clone(),
        to: next.clone(),
        start: Instant::now(),
        duration: Fade::DURATION,
    };
    card.measure("fade between two lines", &mut |_, painter, rect| {
        let now = Instant::now();
        if !fade.is_running(now) {
            fade.start = now;
        }
        output::paint_fade(
            painter,
            rect,
            &fade,
            now,
            &|_| Some(&picture),
            &template_of,
            &|_| None,
            &fit,
            None,
        );
    });

    let dir = tempfile::tempdir().expect("a folder");
    let mut target = VideoTarget::new(&card.gpu, "film".to_owned());
    let _video = Video::open_into(
        &film(dir.path()),
        VideoOptions {
            looping: true,
            silent: true,
            volume: 0.0,
            audio: AudioOutput::Null,
            max_render: [3840, 2160],
            paused: false,
        },
        Box::new(|| {}),
        target.sink(),
    )
    .expect("the film opens");
    let mut shown = 0;
    card.measure("1080p video with words", &mut |ctx, painter, rect| {
        if let Some(texture) = target.texture(ctx) {
            shown += 1;
            painter.image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        output::paint_slide(painter, rect, words, &template, 1.0);
    });
    assert!(shown > FRAMES / 2, "the video did not play");

    let mut video = |ctx: &egui::Context, painter: &egui::Painter, rect: egui::Rect| {
        if let Some(texture) = target.texture(ctx) {
            painter.image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
    };
    while_other_work(&card, &mut video, dir.path());

    every_look(&card, words, &template);
}

/// The video on air while something else uses the card.
fn while_other_work(
    card: &Card,
    video: &mut dyn FnMut(&egui::Context, &egui::Painter, egui::Rect),
    dir: &Path,
) {
    // A 4K still chosen while it plays, sent to the card the way the app does it: by a worker,
    // with the window only pointing a handle at it.
    let (send, sent) = std::sync::mpsc::channel();
    let uploader = Uploader::new(&card.gpu);
    let mut waiting = WaitingStills::default();
    let mut workers = Vec::new();
    // Every picture is kept, as the app keeps them: the card's memory keeps growing.
    let mut stills = Vec::new();
    let mut arrived = 0;
    let mut frame = 0;
    card.measure(
        "video, a new 4K still every half second",
        &mut |ctx, painter, rect| {
            if frame % 30 == 0 {
                let (uploader, send) = (uploader.clone(), send.clone());
                workers.push(std::thread::spawn(move || {
                    let image = egui::ColorImage::filled([3840, 2160], egui::Color32::DARK_GRAY);
                    let Ok(picture) = uploader.upload(image) else {
                        panic!("not a large picture");
                    };
                    send.send(picture).expect("the window");
                }));
            }
            frame += 1;
            for picture in sent.try_iter() {
                waiting.add(ctx, MediaId(frame), picture);
            }
            if let Some((_, handle)) = waiting.ready(&card.gpu).pop() {
                stills.push(handle);
                arrived += 1;
            }
            if let Some(still) = stills.last() {
                painter.image(
                    still.id(),
                    egui::Rect::from_min_size(rect.min, rect.size() * 0.1),
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
            video(ctx, painter, rect);
        },
    );
    assert!(arrived > 15, "the stills did not arrive: {arrived}");
    for worker in workers {
        worker.join().expect("the upload");
    }

    let heavy = patmos_backdrop::presets()
        .iter()
        .find(|look| look.name == "Meadow · Warm Glow")
        .expect("the look")
        .recipe();
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut made = 0;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                patmos_backdrop::export_video(
                    &heavy,
                    &dir.join(format!("export-{made}.mp4")),
                    patmos_backdrop::ExportOptions::default(),
                    |_, _| {},
                )
                .expect("the export");
                made += 1;
            }
        });
        // Past the export's start, which compiles its shader.
        std::thread::sleep(Duration::from_secs(2));
        card.measure("video while a video is exported", video);
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    });

    // The "Fundos animados" wall opened: two dozen looks move beside the video.
    let engine = patmos_backdrop::Engine::new(&card.gpu.device, card.gpu.target_format, || {});
    card.gpu.renderer.write().callback_resources.insert(engine);
    let looks: Vec<_> = patmos_backdrop::presets()
        .iter()
        .step_by(patmos_backdrop::presets().len() / 24)
        .take(24)
        .map(|look| look.recipe())
        .collect();
    let started = Instant::now();
    card.measure("video beside 24 moving looks", &mut |ctx, painter, rect| {
        video(ctx, painter, rect);
        for (at, recipe) in looks.iter().enumerate() {
            let tile = egui::Rect::from_min_size(
                rect.min + egui::vec2((at % 6) as f32 * 320.0, (at / 6) as f32 * 180.0),
                egui::vec2(312.0, 176.0),
            );
            crate::backdrop::paint_preview(painter, tile, recipe, started, Instant::now());
        }
    });
}

/// Every ready-made look, briefly, to find the heaviest ones.
fn every_look(card: &Card, words: &str, template: &Template) {
    let mut costs = Vec::new();
    for look in patmos_backdrop::presets().iter() {
        let recipe = look.recipe();
        let engine = patmos_backdrop::Engine::new(&card.gpu.device, card.gpu.target_format, || {});
        engine.warm(&recipe);
        let since = Instant::now();
        while !engine.ready(&recipe) {
            assert!(
                since.elapsed() < Duration::from_secs(60),
                "no shader: {}",
                look.name
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        card.gpu.renderer.write().callback_resources.insert(engine);
        let started = Instant::now();
        let mut draw = |_: &egui::Context, painter: &egui::Painter, rect: egui::Rect| {
            crate::backdrop::paint_preview(painter, rect, &recipe, started, Instant::now());
            output::paint_slide(painter, rect, words, template, 1.0);
        };
        let mut times: Vec<Duration> = (0..40)
            .map(|frame| {
                let since = Instant::now();
                card.frame(f64::from(frame) / 60.0, &mut draw);
                since.elapsed()
            })
            .skip(10)
            .collect();
        times.sort();
        costs.push((times[times.len() / 2], look.name));
    }
    costs.sort_by_key(|cost| std::cmp::Reverse(cost.0));
    println!("{} looks, the heaviest by median frame:", costs.len());
    for (time, id) in costs
        .iter()
        .enumerate()
        .filter(|(place, cost)| *place < 8 || cost.1.starts_with("Spark Fountains"))
        .map(|(_, cost)| cost)
    {
        println!("  {id}: {:.2} ms", time.as_secs_f64() * 1000.0);
    }
}

/// How long the window thread is held while a folder of 200 4K pictures comes in and gets its
/// thumbnails. The window is built and painted with no screen; only the processor's time counts.
#[test]
#[ignore = "a measurement: scripts/measure-frames.sh jobs"]
fn the_window_while_a_folder_comes_in() {
    let dir = tempfile::tempdir().expect("a folder");
    let status = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i"])
        .arg("testsrc2=size=3840x2160:rate=1:duration=200")
        .args(["-q:v", "3"])
        .arg(dir.path().join("%03d.jpg"))
        .status()
        .expect("ffmpeg runs");
    assert!(status.success(), "ffmpeg made no pictures");
    let paths: Vec<PathBuf> = (1..=200)
        .map(|n| dir.path().join(format!("{n:03}.jpg")))
        .collect();

    let mut app = super::tests::song_app();
    let window = super::tests::Window::new(&mut app);
    let before = app.media.len();
    app.import_files(
        vec![super::imports::Batch::files(paths)],
        None,
        super::imports::After::Stay,
    );
    let mut turns: Vec<(Duration, &str)> = Vec::new();
    let started = Instant::now();
    let (mut imported, mut worst) = (false, Duration::ZERO);
    loop {
        let since = Instant::now();
        app.pump_imports(&window.ctx);
        app.pump_thumbs(&window.ctx);
        window.frame(&mut app, Vec::new());
        let took = since.elapsed();
        if !imported && !app.imports.is_running() {
            imported = true;
            println!("imported in {:.0} s", started.elapsed().as_secs_f64());
        }
        worst = worst.max(took);
        turns.push((took, if imported { "after" } else { "importing" }));
        if imported && app.thumb_textures.len() + app.thumb_failed.len() >= app.media.len() {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(600), "never ends");
        std::thread::sleep(BUDGET.saturating_sub(took));
    }
    println!("{} pictures added", app.media.len() - before);
    for phase in ["importing", "after"] {
        let mut times: Vec<Duration> = turns.iter().filter(|t| t.1 == phase).map(|t| t.0).collect();
        times.sort();
        if times.is_empty() {
            continue;
        }
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        println!(
            "{phase}: {} turns, median {:.2} ms, worst 1 % {:.2} ms, longest {:.2} ms, over 50 ms {}",
            times.len(),
            ms(times[times.len() / 2]),
            ms(times[times.len() * 99 / 100]),
            ms(times[times.len() - 1]),
            times
                .iter()
                .filter(|t| **t > Duration::from_millis(50))
                .count(),
        );
    }
}

/// Processor time the operator window takes for one frame with a long run order, a large
/// library and Programa floating: what each frame of a video on air asks of it.
#[test]
#[ignore = "a measurement: scripts/measure-frames.sh window"]
fn the_operator_window_for_one_video_frame() {
    let mut app = super::tests::song_app();
    {
        let mut library = super::lock_library(&app.library);
        let mut songs = Vec::new();
        for n in 0..2000 {
            let song = patmos_core::Song::from_pasted(
                &format!("Canção {n:04}"),
                "Degrau por degrau\na noite se desfaz\n\nCanta, casa, canta\nhá pão na mesa",
            );
            songs.push(library.add_song(&song).expect("song"));
        }
        for song in songs.into_iter().take(60) {
            library.add_item(app.event.id, song).expect("item");
        }
    }
    app.reload_items().expect("items");
    app.programa.place = super::view::ProgramaPlace::Float;
    let window = super::tests::Window::new(&mut app);
    let frame = |app: &mut super::PatmosApp| {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0));
        let input = egui::RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        };
        let output = window.ctx.run_ui(input, |ui| app.new_frame(ui, None, None));
        window
            .ctx
            .tessellate(output.shapes, output.pixels_per_point)
            .len()
    };
    let time = |app: &mut super::PatmosApp, name: &str| {
        for _ in 0..30 {
            frame(app);
        }
        let mut times: Vec<Duration> = (0..600)
            .map(|_| {
                let since = Instant::now();
                frame(app);
                since.elapsed()
            })
            .collect();
        times.sort();
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        println!(
            "{name}: median {:.2} ms, worst 1 % {:.2} ms, longest {:.2} ms",
            ms(times[300]),
            ms(times[594]),
            ms(times[599]),
        );
    };
    time(
        &mut app,
        "60 rows in the run order, 2000 songs, Programa floating",
    );
    app.open_library_on(super::view::RunLibrary::Songs);
    time(&mut app, "the same with the song library open");
    let meshes = frame(&mut app);
    let songs = super::lock_library(&app.library)
        .summaries()
        .expect("songs")
        .len();
    println!(
        "rows in the run order: {}, songs: {songs}, meshes in a frame: {meshes}",
        app.items.len()
    );
}

/// What this process holds: memory, threads, open files.
fn held() -> (u64, u64, usize) {
    let status = std::fs::read_to_string("/proc/self/status").expect("Linux");
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|number| number.parse::<u64>().ok())
            .expect("a number")
    };
    let files = std::fs::read_dir("/proc/self/fd").expect("fd").count();
    (field("VmRSS:") / 1024, field("Threads:"), files)
}

/// Hours of a service in minutes: slides changed, videos opened and closed, the library
/// searched, moving backgrounds changed. Prints what the process holds as it goes.
#[test]
#[ignore = "a measurement: scripts/soak.sh"]
fn a_long_service() {
    let rounds: usize = std::env::var("SOAK_ROUNDS")
        .ok()
        .and_then(|rounds| rounds.parse().ok())
        .unwrap_or(600);
    let card = Card::new();
    let template = Template::standard();
    let dir = tempfile::tempdir().expect("a folder");
    let film = film(dir.path());
    let engine = patmos_backdrop::Engine::new(&card.gpu.device, card.gpu.target_format, || {});
    card.gpu.renderer.write().callback_resources.insert(engine);
    let looks = patmos_backdrop::presets();
    let started = Instant::now();

    let mut app = super::tests::song_app();
    {
        let mut library = super::lock_library(&app.library);
        for n in 0..300 {
            let song = patmos_core::Song::from_pasted(&format!("Canção {n:03}"), "Canta\n\nCasa");
            library.add_song(&song).expect("song");
        }
    }
    let window = super::tests::Window::new(&mut app);
    let item = app.selection_item().expect("selected item");
    app.go_live(item, 0, &window.ctx);
    let typed = |text: &str| vec![egui::Event::Text(text.to_owned())];

    println!("round  memory MB  threads  open files  graphics MB");
    let mut shown = 0;
    for round in 1..=rounds {
        for step in 0..10 {
            let command = if step < 5 {
                patmos_core::Command::Next
            } else {
                patmos_core::Command::Previous
            };
            super::keys::apply_command(&app.shared, command, &window.ctx, app.output_id);
            window.frame(&mut app, Vec::new());
        }
        app.open_library_on(super::view::RunLibrary::Songs);
        app.open_library_search();
        window.frame(&mut app, Vec::new());
        window.frame(&mut app, typed(&format!("{:02}", round % 100)));
        window.frame(&mut app, Vec::new());
        app.floating.close_topic();

        let mut target = VideoTarget::new(&card.gpu, format!("film-{round}"));
        let video = Video::open_into(
            &film,
            VideoOptions {
                looping: true,
                silent: true,
                volume: 0.0,
                audio: AudioOutput::Null,
                max_render: [3840, 2160],
                paused: false,
            },
            Box::new(|| {}),
            target.sink(),
        )
        .expect("the film opens");
        let recipe = looks[round % looks.len()].recipe();
        for frame in 0..12 {
            card.frame(
                (round * 12 + frame) as f64 / 60.0,
                &mut |ctx, painter, rect| {
                    crate::backdrop::paint_preview(painter, rect, &recipe, started, Instant::now());
                    if let Some(texture) = target.texture(ctx) {
                        shown += 1;
                        painter.image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    output::paint_slide(painter, rect, "Canta, casa", &template, 1.0);
                },
            );
            std::thread::sleep(BUDGET);
        }
        drop(video);
        drop(target);

        if round == 1 || round % (rounds / 12).max(1) == 0 {
            let (memory, threads, files) = held();
            let graphics = card
                .gpu
                .device
                .generate_allocator_report()
                .map_or(0, |report| report.total_allocated_bytes / (1024 * 1024));
            println!("{round:5}  {memory:9}  {threads:7}  {files:10}  {graphics:11}");
        }
    }
    println!(
        "{rounds} rounds in {:.0} s, {shown} video frames shown",
        started.elapsed().as_secs_f64()
    );
}
