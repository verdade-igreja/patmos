//! The kit's widgets in every state, on their own, for manual visual review.
//! `cargo run -p patmos-kit --example gallery --features shots [-- --lang en]`
//! `-- --screenshots <dir>` saves every page at both scales as a PNG and exits
//! (see `scripts/gallery-screenshots.sh`).

use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use eframe::egui;
use patmos_kit::gallery::{Gallery, Language, Page, SCALES};
use patmos_kit::shots::Capture;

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

struct GalleryApp {
    gallery: Gallery,
    shots: Option<Shots>,
}

/// Walks every page at every scale: settle, request a capture, save it, move on.
struct Shots {
    dir: PathBuf,
    /// Index into the page-by-scale sequence.
    step: usize,
    capture: Capture,
    language: &'static str,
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
        if let Some(image) = shots.capture.poll(&ctx, true) {
            let path = shots.dir.join(shots.name());
            patmos_kit::shots::save_png(&path, &image).unwrap_or_else(|error| {
                panic!("cannot write {}: {error}", path.display());
            });
            println!("{}", path.display());
            shots.step += 1;
            if shots.step == Shots::steps() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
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
        Shots {
            capture: Capture::new(),
            dir,
            step: 0,
            language: tag,
        }
    });
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Patmos kit")
            .with_inner_size([1920.0, 1020.0]),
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
