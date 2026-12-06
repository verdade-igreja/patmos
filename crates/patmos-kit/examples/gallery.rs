//! The kit's widgets in every state, on their own, for manual visual review.
//! `cargo run -p patmos-kit --example gallery [-- --lang en]`
//! `-- --screenshots <dir>` saves every page at both scales as a PNG and exits
//! (see `scripts/gallery-screenshots.sh`).

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use clap::{Parser, ValueEnum};
use eframe::egui;
use patmos_kit::gallery::{Gallery, Language, Page, SCALES};

#[derive(Clone, Copy, ValueEnum)]
enum Lang {
    PtBr,
    En,
}

#[derive(Parser)]
struct Args {
    /// Language of the sample words.
    #[arg(long, value_enum, default_value = "pt-br")]
    lang: Lang,
    /// Save one PNG per page and scale into this folder, then exit.
    #[arg(long)]
    screenshots: Option<PathBuf>,
}

/// Frames to let a page settle (fonts, animations) before it is captured.
const SETTLE_FRAMES: u32 = 6;

struct GalleryApp {
    gallery: Gallery,
    shots: Option<Shots>,
}

/// Walks every page at every scale: settle, request a capture, save it, move on.
struct Shots {
    dir: PathBuf,
    /// Index into the page-by-scale sequence.
    step: usize,
    frames: u32,
    asked: bool,
    language: &'static str,
    sender: Sender<std::sync::Arc<egui::ColorImage>>,
    receiver: Receiver<std::sync::Arc<egui::ColorImage>>,
}

impl Shots {
    fn steps() -> usize {
        Page::ALL.len() * SCALES.len()
    }

    fn name(&self) -> String {
        let (page, scale) = (self.step / SCALES.len(), self.step % SCALES.len());
        let page = format!("{:?}", Page::ALL[page]).to_lowercase();
        format!("{page}-{}-{}.png", ["large", "small"][scale], self.language)
    }
}

impl eframe::App for GalleryApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let Some(shots) = self.shots.as_mut() else {
            self.gallery.show(ui);
            return;
        };
        // The window closes after the last capture, but one more frame may still run.
        let step = shots.step.min(Shots::steps() - 1);
        self.gallery.page = Page::ALL[step / SCALES.len()];
        self.gallery.scale = step % SCALES.len();
        self.gallery.show(ui);
        if shots.step >= Shots::steps() {
            return;
        }
        let ctx = ui.ctx().clone();
        if let Ok(image) = shots.receiver.try_recv() {
            let (width, height) = (image.width() as u32, image.height() as u32);
            let rgba: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
            let path = shots.dir.join(shots.name());
            image::save_buffer(&path, &rgba, width, height, image::ColorType::Rgba8)
                .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
            println!("{}", path.display());
            shots.step += 1;
            shots.frames = 0;
            shots.asked = false;
            if shots.step == Shots::steps() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if !shots.asked && shots.frames >= SETTLE_FRAMES {
            let sender = shots.sender.clone();
            ctx.request_screenshot(move |image| {
                let _ = sender.send(image);
            });
            shots.asked = true;
        }
        shots.frames += 1;
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let args = Args::parse();
    let (language, tag) = match args.lang {
        Lang::PtBr => (Language::PtBr, "pt-br"),
        Lang::En => (Language::En, "en"),
    };
    let shots = args.screenshots.map(|dir| {
        std::fs::create_dir_all(&dir).expect("cannot create the screenshot folder");
        let (sender, receiver) = channel();
        Shots {
            sender,
            receiver,
            dir,
            step: 0,
            frames: 0,
            asked: false,
            language: tag,
        }
    });
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Patmos kit")
            .with_inner_size([1440.0, 900.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Patmos kit",
        options,
        Box::new(move |creation| {
            patmos_kit::apply_style(&creation.egui_ctx);
            Ok(Box::new(GalleryApp {
                gallery: Gallery::new(language),
                shots,
            }))
        }),
    )
}
