//! Settle a drawn frame, then read it back as a PNG.
//!
//! The gallery and the design harness share this. Call [`Capture::poll`] once per frame after
//! drawing. After [`SETTLE_FRAMES`] it sends [`egui::ViewportCommand::Screenshot`] (through
//! [`egui::Context::request_screenshot`]) and hands the image back on a later frame.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::ColorImage;

/// Frames to let fonts and animations settle before a capture.
pub const SETTLE_FRAMES: u32 = 6;

/// One screenshot in flight.
pub struct Capture {
    frames: u32,
    asked: bool,
    sender: Sender<Arc<ColorImage>>,
    receiver: Receiver<Arc<ColorImage>>,
}

impl Default for Capture {
    fn default() -> Self {
        Self::new()
    }
}

impl Capture {
    pub fn new() -> Self {
        let (sender, receiver) = channel();
        Self {
            frames: 0,
            asked: false,
            sender,
            receiver,
        }
    }

    /// `ready` is false while the window is still changing size. The image is returned once;
    /// the next call starts a new settle.
    pub fn poll(&mut self, ctx: &egui::Context, ready: bool) -> Option<Arc<ColorImage>> {
        if !ready {
            self.frames = 0;
            self.asked = false;
            ctx.request_repaint();
            return None;
        }
        if let Ok(image) = self.receiver.try_recv() {
            self.frames = 0;
            self.asked = false;
            // Nothing else schedules the frame that draws the next shot.
            ctx.request_repaint();
            return Some(image);
        }
        if !self.asked && self.frames >= SETTLE_FRAMES {
            let sender = self.sender.clone();
            ctx.request_screenshot(move |image| {
                let _ = sender.send(image);
            });
            self.asked = true;
        }
        self.frames += 1;
        ctx.request_repaint();
        None
    }
}

/// Writes one RGBA PNG. The directory must already exist.
pub fn save_png(path: &Path, image: &ColorImage) -> Result<(), image::ImageError> {
    let width = image.width() as u32;
    let height = image.height() as u32;
    let rgba: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    image::save_buffer(path, &rgba, width, height, image::ColorType::Rgba8)
}
