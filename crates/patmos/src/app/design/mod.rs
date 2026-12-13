//! Design screens: the operator window drawn from fixtures, at the design size.
//!
//! `cargo run -p patmos --features design -- --design <screen>` opens one. Add
//! `--screenshots <dir>` to save a PNG per state, language and scale, then exit.
//! `--design all` walks every registered screen.

mod main_screen;

use std::path::Path;

use eframe::egui;
use patmos_kit::{Button, Metrics, Size, ThemeExt, Width};

use super::view::{DESIGN_H, DESIGN_W, Purpose, PurposeExt};

/// Chrome under the drawn screen, in points. Outside the screen, so the screen's own
/// rectangle stays the design size. A small button plus padding above and below.
const STRIP_H: f32 = patmos_kit::size::CONTROL_SM + patmos_kit::space::MD * 2.0;

const LANGS: [(&str, &str); 2] = [("pt-BR", "pt-br"), ("en", "en")];
const SCALES: [(f32, &str); 2] = [(1.0, "1"), (0.75, "0.75")];

pub(crate) struct Screen {
    pub name: &'static str,
    pub states: &'static [&'static str],
    /// `lang` is `pt-BR` or `en`. The scale comes from the rectangle this is drawn into.
    pub draw: fn(&mut egui::Ui, &str, &str),
}

fn registry() -> &'static [Screen] {
    &[main_screen::SCREEN]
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
    let size = viewport_size(SCALES[0].0, chrome);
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
        scale: 0,
        shots,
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
    scale: usize,
    shots: Option<Shots>,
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
    scale: f32,
    scale_tag: &'static str,
}

impl DesignApp {
    fn total(&self) -> usize {
        self.shown
            .iter()
            .map(|index| registry()[*index].states.len())
            .sum::<usize>()
            * LANGS.len()
            * SCALES.len()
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
        let scale = self.scale.min(SCALES.len() - 1);
        Here {
            registry: registry_index,
            state: screen.states[state_index],
            lang: LANGS[lang].0,
            lang_tag: LANGS[lang].1,
            scale: SCALES[scale].0,
            scale_tag: SCALES[scale].1,
        }
    }
}

impl eframe::App for DesignApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let here = self.current();
        let chrome = self.shots.is_none();
        let wanted = viewport_size(here.scale, chrome);
        let ready = size_matches(ui.max_rect().size(), wanted);
        if !ready {
            apply_size(ui.ctx(), wanted);
        }
        let origin = ui.max_rect().min;
        let screen = egui::Rect::from_min_size(
            origin,
            egui::vec2(DESIGN_W * here.scale, DESIGN_H * here.scale),
        );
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
                here.scale_tag,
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
        let gap = metrics.space(patmos_kit::space::SM);
        let group = metrics.space(patmos_kit::space::LG);
        if button(&mut row, metrics, "design-screen", name, false) {
            self.screen = (self.screen + 1) % self.shown.len();
            self.state = 0;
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
        for (index, (_, tag)) in SCALES.iter().enumerate() {
            if button(
                &mut row,
                metrics,
                ("design-scale", *tag),
                tag,
                index == self.scale,
            ) {
                self.scale = index;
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

fn viewport_size(scale: f32, chrome: bool) -> egui::Vec2 {
    let mut height = DESIGN_H * scale;
    if chrome {
        height += STRIP_H;
    }
    egui::vec2(DESIGN_W * scale, height)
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
    let block = LANGS.len() * SCALES.len();
    for &registry_index in shown {
        let states = registry()[registry_index].states;
        let count = states.len() * block;
        if left < count {
            let state_index = left / block;
            let rest = left % block;
            let lang = rest / SCALES.len();
            let scale = rest % SCALES.len();
            return Here {
                registry: registry_index,
                state: states[state_index],
                lang: LANGS[lang].0,
                lang_tag: LANGS[lang].1,
                scale: SCALES[scale].0,
                scale_tag: SCALES[scale].1,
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
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(DESIGN_W, DESIGN_H));
        for screen in registry() {
            for state in screen.states {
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
                    here.scale_tag,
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
