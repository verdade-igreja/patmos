//! The kit's widgets in every state, on their own, for manual visual review.
//! `cargo run -p patmos-kit --example gallery [-- --lang en]`

use clap::{Parser, ValueEnum};
use patmos_kit::gallery::{Gallery, Language};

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
}

struct GalleryApp(Gallery);

impl eframe::App for GalleryApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.0.show(ui);
    }
}

fn main() -> eframe::Result {
    let language = match Args::parse().lang {
        Lang::PtBr => Language::PtBr,
        Lang::En => Language::En,
    };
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
            Ok(Box::new(GalleryApp(Gallery::new(language))))
        }),
    )
}
