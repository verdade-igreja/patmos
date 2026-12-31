//! Design screens: the operator window drawn from fixtures, at the design size.
//!
//! `cargo run -p patmos --features design -- --design <screen>` opens one. Add
//! `--screenshots <dir>` to save a PNG per state, language and scale, then exit.
//! `--design all` walks every registered screen. `--design-list` prints their names.
//!
//! Each screen lists the window sizes it is drawn at. The window runs at one pixel per point,
//! so a 1920×1080 design fits on a laptop screen and its PNG is 1920×1080 pixels.

mod bars;
mod centre;
mod centre_built;
mod centre_today;
mod fundo_editor;
mod fundos;
mod main_screen;
mod monitors;
mod monitors_built;
mod monitors_today;
mod offscreen;
mod plugins;
mod plugins_built;
mod run_order;
mod run_order_built;
mod shell;
mod slide_shadow;
mod song;
mod today_panels;
mod ux;
mod wire;

use std::path::Path;

use eframe::egui;
use patmos_kit::{Button, Metrics, Size, ThemeExt, Width};

use super::view::{DESIGN_H, DESIGN_W, Purpose, PurposeExt};

/// The design size and the smallest scale, the two sizes most screens are checked at.
pub(crate) const DESIGN_FRAMES: &[Frame] = &[
    Frame {
        w: DESIGN_W,
        h: DESIGN_H,
        tag: "1",
    },
    Frame {
        w: DESIGN_W * 0.75,
        h: DESIGN_H * 0.75,
        tag: "0.75",
    },
];

/// One window size a screen is drawn at. `tag` ends the PNG name.
pub(crate) struct Frame {
    pub w: f32,
    pub h: f32,
    pub tag: &'static str,
}

/// Chrome under the drawn screen, in points. Outside the screen, so the screen's own
/// rectangle stays the design size. A small button plus padding above and below.
const STRIP_H: f32 = patmos_kit::size::CONTROL_SM + patmos_kit::space::MD * 2.0;

const LANGS: [(&str, &str); 2] = [("pt-BR", "pt-br"), ("en", "en")];

pub(crate) struct Screen {
    pub name: &'static str,
    pub states: &'static [&'static str],
    pub frames: &'static [Frame],
    /// `lang` is `pt-BR` or `en`. The scale comes from the rectangle this is drawn into.
    pub draw: fn(&mut egui::Ui, &str, &str),
}

fn registry() -> &'static [Screen] {
    &[
        main_screen::SCREEN,
        bars::SCREEN,
        song::SCREEN,
        shell::SCREEN,
        run_order_built::SCREEN,
        run_order::SCREEN,
        centre_today::SCREEN,
        centre::SCREEN,
        centre_built::SCREEN,
        monitors_today::SCREEN,
        monitors::SCREEN,
        monitors_built::SCREEN,
        today_panels::SCREEN,
        fundos::SCREEN,
        fundos::SCREEN_A,
        fundos::SCREEN_B,
        plugins::SCREEN,
        plugins_built::SCREEN,
        fundo_editor::SCREEN,
        slide_shadow::SCREEN,
        wire::SCREEN,
        ux::service::SCREEN,
        ux::service_built::SCREEN,
        ux::service_built::PANELS,
        ux::background_built::SCREEN,
        ux::start_built::SCREEN,
        ux::emet_built::SCREEN,
        ux::ready_built::SCREEN,
        ux::search_built::SCREEN,
        ux::fit_built::SCREEN,
        ux::panels::SCREEN,
        ux::search::SCREEN,
        ux::new_song::SCREEN,
        ux::new_song_built::SCREEN,
        ux::start::SCREEN,
        ux::ready::SCREEN,
        ux::background::SCREEN,
        ux::fundos::SCREEN,
        ux::fundos_built::SCREEN,
        ux::programa_built::SCREEN,
        ux::fixed::SCREEN,
        ux::fixed_built::SCREEN,
        ux::fit::SCREEN,
        ux::library::SCREEN,
    ]
}

/// Registered screen names, in the order `--design all` walks them.
pub(crate) fn screen_names() -> impl Iterator<Item = &'static str> {
    registry().iter().map(|screen| screen.name)
}

/// The stock "Raios de luz" / "Light rays" look, for the preview-sheet fixture.
pub(super) fn look_preview_recipe() -> patmos_backdrop::Recipe {
    patmos_backdrop::LOOKS
        .iter()
        .find(|look| look.id == "rays")
        .map(|look| look.recipe.clone())
        .unwrap_or_default()
}

/// Saves the PNGs of `name` without opening a window, for a machine someone is working on.
pub(crate) fn save_without_window(name: &str, dir: &Path) -> Result<(), String> {
    let shown = screen_indices(name)?;
    std::fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    offscreen::save(&shown, dir)
}

/// Opens the design window. `all` walks every screen. An unknown name exits the process.
pub(crate) fn run(name: &str, screenshots: Option<&Path>) -> eframe::Result<()> {
    let shown = match screen_indices(name) {
        Ok(shown) if !shown.is_empty() => shown,
        Ok(_) => {
            eprintln!("no design screens");
            std::process::exit(2);
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    let shots = screenshots.map(|dir| {
        std::fs::create_dir_all(dir).unwrap_or_else(|error| {
            panic!("cannot create {}: {error}", dir.display());
        });
        Shots {
            dir: dir.to_path_buf(),
            step: 0,
            capture: patmos_kit::shots::Capture::new(),
        }
    });
    let chrome = shots.is_none();
    let first = &registry()[shown[0]].frames[0];
    let size = viewport_size(first, chrome);
    let title = format!("Patmos design — {name}");
    let viewport = egui::ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size(size)
        .with_min_inner_size(size)
        .with_max_inner_size(size)
        .with_resizable(false)
        .with_app_id("patmos-design");
    let app = DesignApp {
        shown,
        screen: 0,
        state: 0,
        lang: 0,
        frame: 0,
        shots,
        gpu: false,
    };
    eframe::run_native(
        &title,
        eframe::NativeOptions {
            viewport,
            renderer: eframe::Renderer::Wgpu,
            persist_window: false,
            ..Default::default()
        },
        Box::new(move |creation| {
            crate::operator::apply_style(&creation.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

struct DesignApp {
    /// Registry indices this launch shows.
    shown: Vec<usize>,
    /// Index into [`Self::shown`].
    screen: usize,
    state: usize,
    lang: usize,
    frame: usize,
    shots: Option<Shots>,
    /// The backdrop engine is in the renderer, so a moving look can paint.
    gpu: bool,
}

struct Shots {
    dir: std::path::PathBuf,
    step: usize,
    capture: patmos_kit::shots::Capture,
}

#[derive(Clone, Copy)]
struct Here {
    registry: usize,
    state: &'static str,
    /// `pt-BR` or `en`, for [`crate::i18n::Tr`].
    lang: &'static str,
    lang_tag: &'static str,
    frame: &'static Frame,
}

/// How many PNGs the screens in `shown` make.
fn shot_count(shown: &[usize]) -> usize {
    shown
        .iter()
        .map(|index| {
            let screen = &registry()[*index];
            screen.states.len() * screen.frames.len()
        })
        .sum::<usize>()
        * LANGS.len()
}

impl DesignApp {
    fn total(&self) -> usize {
        shot_count(&self.shown)
    }

    fn current(&self) -> Here {
        if let Some(shots) = &self.shots {
            let last = self.total().saturating_sub(1);
            here_at(&self.shown, shots.step.min(last))
        } else {
            self.here_interactive()
        }
    }

    fn here_interactive(&self) -> Here {
        let slot = self.screen.min(self.shown.len() - 1);
        let registry_index = self.shown[slot];
        let screen = &registry()[registry_index];
        let state_index = self.state.min(screen.states.len() - 1);
        let lang = self.lang.min(LANGS.len() - 1);
        let frame = self.frame.min(screen.frames.len() - 1);
        Here {
            registry: registry_index,
            state: screen.states[state_index],
            lang: LANGS[lang].0,
            lang_tag: LANGS[lang].1,
            frame: &screen.frames[frame],
        }
    }
}

impl eframe::App for DesignApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        one_pixel_per_point(ui.ctx());
        self.install_backdrop(ui.ctx(), frame);
        let here = self.current();
        let chrome = self.shots.is_none();
        let wanted = viewport_size(here.frame, chrome);
        let sized = size_matches(ui.max_rect().size(), wanted);
        if !sized {
            apply_size(ui.ctx(), wanted);
        }
        let look_ready = here.state != "look-preview" || self.look_preview_ready(frame);
        let ready = sized && look_ready;
        if !look_ready {
            ui.ctx().request_repaint();
        }
        let origin = ui.max_rect().min;
        let screen = egui::Rect::from_min_size(origin, egui::vec2(here.frame.w, here.frame.h));
        draw_screen(ui, here, screen);
        if chrome {
            let strip = egui::Rect::from_min_size(
                egui::pos2(origin.x, screen.bottom()),
                egui::vec2(screen.width(), STRIP_H),
            );
            self.chrome(ui, strip);
        }
        let total = self.total();
        let Some(shots) = self.shots.as_mut() else {
            return;
        };
        if shots.step >= total {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let ctx = ui.ctx().clone();
        if let Some(image) = shots.capture.poll(&ctx, ready) {
            let path = shots.dir.join(file_name(
                registry()[here.registry].name,
                here.state,
                here.lang_tag,
                here.frame.tag,
            ));
            patmos_kit::shots::save_png(&path, &image).unwrap_or_else(|error| {
                panic!("cannot write {}: {error}", path.display());
            });
            println!("{}", path.display());
            shots.step += 1;
            if shots.step == total {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl DesignApp {
    /// Give the design window the same shader engine the operator window uses, so a moving
    /// look paints instead of staying black.
    fn install_backdrop(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if self.gpu {
            return;
        }
        let Some(state) = frame.wgpu_render_state() else {
            return;
        };
        crate::gpu_gate::survive_busy_configures(&state.device);
        let wake = ctx.clone();
        let engine = patmos_backdrop::Engine::new(&state.device, state.target_format, move || {
            wake.request_repaint();
        });
        engine.warm(&look_preview_recipe());
        state.renderer.write().callback_resources.insert(engine);
        self.gpu = true;
    }

    fn look_preview_ready(&self, frame: &eframe::Frame) -> bool {
        let Some(state) = frame.wgpu_render_state() else {
            return false;
        };
        state
            .renderer
            .read()
            .callback_resources
            .get::<patmos_backdrop::Engine>()
            .is_some_and(|engine| engine.ready(&look_preview_recipe()))
    }

    fn chrome(&mut self, ui: &mut egui::Ui, strip: egui::Rect) {
        let metrics = Metrics::new(1.0);
        ui.painter().rect_filled(strip, 0, ui.theme().surface.panel);
        let pad = metrics.space(patmos_kit::space::MD);
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(strip.shrink2(egui::vec2(pad, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let registry_index = self.shown[self.screen.min(self.shown.len() - 1)];
        let name = registry()[registry_index].name;
        let states: Vec<&str> = registry()[registry_index].states.to_vec();
        let frames = registry()[registry_index].frames;
        let gap = metrics.space(patmos_kit::space::SM);
        let group = metrics.space(patmos_kit::space::LG);
        if button(&mut row, metrics, "design-screen", name, false) {
            self.screen = (self.screen + 1) % self.shown.len();
            self.state = 0;
            self.frame = 0;
        }
        row.add_space(group);
        for (index, state) in states.iter().enumerate() {
            if button(
                &mut row,
                metrics,
                ("design-state", *state),
                state,
                index == self.state,
            ) {
                self.state = index;
            }
            row.add_space(gap);
        }
        row.add_space(group);
        for (index, (label, tag)) in LANGS.iter().enumerate() {
            if button(
                &mut row,
                metrics,
                ("design-lang", *tag),
                label,
                index == self.lang,
            ) {
                self.lang = index;
            }
            row.add_space(gap);
        }
        row.add_space(group);
        for (index, frame) in frames.iter().enumerate() {
            if button(
                &mut row,
                metrics,
                ("design-frame", frame.tag),
                frame.tag,
                index == self.frame,
            ) {
                self.frame = index;
            }
            row.add_space(gap);
        }
    }
}

fn button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    on: bool,
) -> bool {
    Button::new(label)
        .size(Size::Sm)
        .width(Width::Fit)
        .purpose(Purpose::Plain)
        .on(on)
        .show(ui, metrics, id)
        .intent
        .is_some()
}

fn draw_screen(ui: &mut egui::Ui, here: Here, rect: egui::Rect) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    (registry()[here.registry].draw)(&mut child, here.state, here.lang);
}

fn viewport_size(frame: &Frame, chrome: bool) -> egui::Vec2 {
    let mut height = frame.h;
    if chrome {
        height += STRIP_H;
    }
    egui::vec2(frame.w, height)
}

/// Zooms out by the display's density, so a point is one pixel on any screen.
fn one_pixel_per_point(ctx: &egui::Context) {
    let Some(native) = ctx.native_pixels_per_point() else {
        return;
    };
    let zoom = 1.0 / native;
    if (ctx.zoom_factor() - zoom).abs() > f32::EPSILON {
        ctx.set_zoom_factor(zoom);
    }
}

fn size_matches(got: egui::Vec2, wanted: egui::Vec2) -> bool {
    (got.x - wanted.x).abs() < 1.0 && (got.y - wanted.y).abs() < 1.0
}

fn apply_size(ctx: &egui::Context, size: egui::Vec2) {
    // Drop the previous maximum before asking for a larger window, or the resize is clamped.
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::Vec2::ZERO));
    ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(size));
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(size));
    ctx.request_repaint();
}

fn file_name(screen: &str, state: &str, lang_tag: &str, scale_tag: &str) -> String {
    format!("{screen}-{state}-{lang_tag}-{scale_tag}.png")
}

fn screen_indices(name: &str) -> Result<Vec<usize>, String> {
    let screens = registry();
    if name == "all" {
        return Ok((0..screens.len()).collect());
    }
    screens
        .iter()
        .position(|screen| screen.name == name)
        .map(|index| vec![index])
        .ok_or_else(|| {
            let names: Vec<_> = screens.iter().map(|screen| screen.name).collect();
            format!(
                "unknown design screen '{name}'. screens: {}",
                names.join(", ")
            )
        })
}

fn here_at(shown: &[usize], step: usize) -> Here {
    let mut left = step;
    for &registry_index in shown {
        let screen = &registry()[registry_index];
        let block = LANGS.len() * screen.frames.len();
        let count = screen.states.len() * block;
        if left < count {
            let state_index = left / block;
            let rest = left % block;
            let lang = rest / screen.frames.len();
            let frame = rest % screen.frames.len();
            return Here {
                registry: registry_index,
                state: screen.states[state_index],
                lang: LANGS[lang].0,
                lang_tag: LANGS[lang].1,
                frame: &screen.frames[frame],
            };
        }
        left -= count;
    }
    panic!("design shot {step} is past the end");
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    use super::*;

    #[test]
    fn every_registered_screen_draws_every_state() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        for screen in registry() {
            for (state, frame) in screen
                .states
                .iter()
                .flat_map(|state| screen.frames.iter().map(move |frame| (state, frame)))
            {
                let rect =
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(frame.w, frame.h));
                for lang in ["pt-BR", "en"] {
                    ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(rect),
                            ..Default::default()
                        },
                        |ui| (screen.draw)(ui, state, lang),
                    )
                    .drop_without_applying_deltas();
                }
            }
        }
    }

    /// Sketches of a design, drawn by hand: they are not views of the app.
    const SKETCHES: [&str; 3] = ["library-new", "plugins", "fundo-editor"];

    /// Every state of every screen, in both languages, as a screen reader gets it.
    #[test]
    fn every_control_of_every_screen_has_a_name() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx.enable_accesskit();
        let mut unnamed = std::collections::BTreeSet::new();
        for screen in registry().iter().filter(|s| !SKETCHES.contains(&s.name)) {
            let frame = &screen.frames[0];
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(frame.w, frame.h));
            for state in screen.states {
                for lang in ["pt-BR", "en"] {
                    // Twice: a popup or a sheet is only there from its second frame.
                    let mut update = None;
                    for _ in 0..2 {
                        let output = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(rect),
                                ..Default::default()
                            },
                            |ui| (screen.draw)(ui, state, lang),
                        );
                        update = output.platform_output.accesskit_update.clone();
                        output.drop_without_applying_deltas();
                    }
                    for found in crate::app::tests::unnamed_controls(&update.expect("tree")) {
                        unnamed.insert(format!("{} {state} {lang}: {found}", screen.name));
                    }
                }
            }
        }
        assert!(unnamed.is_empty(), "no name: {unnamed:#?}");
    }

    #[test]
    fn screenshot_names_follow_the_ticket() {
        assert_eq!(
            file_name("main", "live", "pt-br", "0.75"),
            "main-live-pt-br-0.75.png"
        );
        let shown = screen_indices("main").unwrap();
        assert_eq!(
            screen_indices("all").unwrap(),
            (0..registry().len()).collect::<Vec<_>>()
        );
        assert!(screen_indices("missing").is_err());
        let names: Vec<_> = (0..8)
            .map(|step| {
                let here = here_at(&shown, step);
                file_name(
                    registry()[here.registry].name,
                    here.state,
                    here.lang_tag,
                    here.frame.tag,
                )
            })
            .collect();
        assert_eq!(
            names,
            [
                "main-nothing-open-pt-br-1.png",
                "main-nothing-open-pt-br-0.75.png",
                "main-nothing-open-en-1.png",
                "main-nothing-open-en-0.75.png",
                "main-live-pt-br-1.png",
                "main-live-pt-br-0.75.png",
                "main-live-en-1.png",
                "main-live-en-0.75.png",
            ]
        );
    }
}
