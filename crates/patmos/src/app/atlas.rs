//! Care of the font atlas: the texture a window's glyphs are drawn from. The operator window and
//! the projector's thread ([`super::projector`]) have one each.
//!
//! egui rasterises a glyph into it the first time a text uses that glyph at that size, and
//! clears it whole when it passes 80 % full. After a clear, every text of its window is
//! rasterised again in one frame. So this logs how full it gets and when it was cleared
//! ([`watch`]), and rasterises the letters of a text model at the output's size while the output
//! is idle ([`warm`]), so the first slide in that model does not have to.
//!
//! The state is kept in the [`egui::Context`], which is what owns the atlas.

use std::sync::{Arc, Mutex, MutexGuard};

use eframe::egui;
use patmos_core::{Template, base_font_size};

/// Fill ratios that are logged when passed on the way up. egui clears the atlas above the last.
const MARKS: [f32; 2] = [0.6, 0.8];

/// Above this nothing is warmed: the letters a slide does use need the room more.
const WARM_BELOW: f32 = 0.5;

/// Letters rasterised in one pass, each at [`BINS`] positions. A slide change that arrives during
/// a pass waits for it (on the projector's thread, and in the fallback on the operator window's),
/// so one pass stays a small part of a frame. Measured on the projector's thread at 1920×1080
/// (Linux, software rendering): 0.8 ms in the middle case, 8 ms at worst, 27 passes per look.
const LETTERS_PER_PASS: usize = 4;

/// egui keeps up to four bitmaps of a glyph, a quarter of a pixel apart.
const BINS: u8 = 4;

/// What Portuguese and English lyrics are written with.
const LETTERS: &str = "aeosrindmutclpvgbfqhjzxykwãçáéêíóôõúàâü\
    AEOSRINDMUTCLPVGBFQHJZXYKWÃÇÁÉÊÍÓÔÕÚÀÂÜ,.!?;:-–—…'\"“”‘’()0123456789";

#[derive(Default)]
struct Atlas {
    /// The fill ratio at the last look.
    fill: f32,
    /// Letters of each font already in the atlas, or on their way.
    warmed: Vec<Warmed>,
}

struct Warmed {
    font: egui::FontId,
    pixels_per_point: f32,
    uppercase: bool,
    letters: usize,
}

/// What happened to the atlas between two looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FillChange {
    /// The ratio passed this mark.
    Passed(f32),
    /// The ratio was this and is lower now. Nothing but a clear makes it fall.
    Cleared(f32),
}

fn fill_change(before: f32, now: f32) -> Option<FillChange> {
    if now < before {
        return Some(FillChange::Cleared(before));
    }
    MARKS
        .into_iter()
        .rev()
        .find(|mark| before < *mark && *mark <= now)
        .map(FillChange::Passed)
}

fn atlas(ctx: &egui::Context) -> Arc<Mutex<Atlas>> {
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Atlas>>>(egui::Id::unique("patmos-font-atlas"))
            .clone()
    })
}

fn lock(atlas: &Mutex<Atlas>) -> MutexGuard<'_, Atlas> {
    atlas
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Logs the marks the atlas passes and each clear. Each window calls it once per pass, with its
/// name: the projector's thread has an atlas of its own.
pub(in crate::app) fn watch(ctx: &egui::Context, window: &str) {
    let fill = ctx.fonts(|fonts| fonts.font_atlas_fill_ratio());
    let atlas = atlas(ctx);
    let mut atlas = lock(&atlas);
    let percent = |ratio: f32| (ratio * 100.0).round();
    match fill_change(atlas.fill, fill) {
        Some(FillChange::Passed(mark)) => {
            log::info!("{window} font atlas passed {} %", percent(mark))
        }
        Some(FillChange::Cleared(from)) => {
            log::warn!(
                "{window} font atlas cleared at {} %: its texts are rasterised again",
                percent(from)
            );
            atlas.warmed.clear();
        }
        None => {}
    }
    atlas.fill = fill;
}

/// Rasterises the next few letters of `template` for an output of `output` points, at the size
/// a slide that fits has. Not covered: a slide shrunk to fit, which has a size of its own, bold
/// marks in a modelo that is not bold, and the forms a font swaps in beside certain letters
/// (Inter's brackets next to a capital).
///
/// Returns whether letters are left, for another idle pass.
pub(in crate::app) fn warm(ctx: &egui::Context, template: &Template, output: [u32; 2]) -> bool {
    let size = base_font_size(template, output);
    if size <= 0.0 || ctx.fonts(|fonts| fonts.font_atlas_fill_ratio()) > WARM_BELOW {
        return false;
    }
    let font = crate::operator::slide_font(template.font, template.bold, size);
    let pixels_per_point = ctx.pixels_per_point();
    let atlas = atlas(ctx);
    let mut atlas = lock(&atlas);
    let known = atlas.warmed.iter().position(|warmed| {
        warmed.font == font
            && warmed.pixels_per_point == pixels_per_point
            && warmed.uppercase == template.uppercase
    });
    let index = known.unwrap_or_else(|| {
        atlas.warmed.push(Warmed {
            font: font.clone(),
            pixels_per_point,
            uppercase: template.uppercase,
            letters: 0,
        });
        atlas.warmed.len() - 1
    });
    let warmed = &mut atlas.warmed[index];
    let wanted = |letter: &char| !(template.uppercase && letter.is_lowercase());
    let total = LETTERS.chars().filter(wanted).count();
    let next = LETTERS.chars().filter(wanted).skip(warmed.letters);
    for letter in next.take(LETTERS_PER_PASS) {
        for bin in 0..BINS {
            let mut job = egui::text::LayoutJob::default();
            let format = egui::TextFormat::simple(font.clone(), egui::Color32::PLACEHOLDER);
            let shift = f32::from(bin) / f32::from(BINS) / pixels_per_point;
            job.append(letter.encode_utf8(&mut [0; 4]), shift, format);
            ctx.fonts_mut(|fonts| fonts.layout_job(job));
        }
        warmed.letters += 1;
    }
    warmed.letters < total
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUTPUT: [u32; 2] = [1920, 1080];

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        pass(&ctx, |_| {});
        ctx
    }

    /// Runs one pass and returns whether it put new glyphs in the atlas.
    fn pass(ctx: &egui::Context, mut draw: impl FnMut(&mut egui::Ui)) -> bool {
        let size = egui::vec2(OUTPUT[0] as f32, OUTPUT[1] as f32);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| draw(ui));
        let font = egui::TextureId::default();
        let grew = output.textures_delta.set.iter().any(|(id, _)| *id == font);
        output.drop_without_applying_deltas();
        grew
    }

    fn slide(ui: &mut egui::Ui, text: &str, template: &Template) {
        crate::output::paint_slide(ui.painter(), ui.ctx().content_rect(), text, template, 1.0);
    }

    fn warm_fully(ctx: &egui::Context, template: &Template) -> usize {
        for passes in 1..200 {
            let mut more = false;
            pass(ctx, |ui| more = warm(ui.ctx(), template, OUTPUT));
            if !more {
                return passes;
            }
        }
        panic!("the warm-up never ends");
    }

    #[test]
    fn a_warmed_model_puts_its_first_slide_up_without_new_glyphs() {
        let text = "Não há, ó Deus, graça igual!\nJesus: \"É só fé\" – 23";
        let mut template = Template::standard();
        template.size = 1.0 / 20.0;
        let cold = context();
        assert!(pass(&cold, |ui| slide(ui, text, &template)));

        let warmed = context();
        assert!(warm_fully(&warmed, &template) > 1, "a few letters per pass");
        assert!(!pass(&warmed, |ui| slide(ui, text, &template)));
        assert!(!pass(&warmed, |ui| {
            assert!(!warm(ui.ctx(), &template, OUTPUT), "warmed once");
        }));
    }

    #[test]
    fn an_uppercase_model_warms_only_capitals() {
        let mut template = Template::standard();
        let all = warm_fully(&context(), &template);
        template.uppercase = true;
        let ctx = context();
        assert!(warm_fully(&ctx, &template) < all);
        assert!(!pass(&ctx, |ui| slide(ui, "Graça e fé", &template)));
    }

    #[test]
    fn the_marks_and_a_clear_are_noticed_once() {
        assert_eq!(fill_change(0.1, 0.5), None);
        assert_eq!(fill_change(0.5, 0.6), Some(FillChange::Passed(0.6)));
        assert_eq!(fill_change(0.6, 0.7), None);
        assert_eq!(fill_change(0.7, 0.81), Some(FillChange::Passed(0.8)));
        assert_eq!(fill_change(0.1, 0.9), Some(FillChange::Passed(0.8)));
        assert_eq!(fill_change(0.9, 0.2), Some(FillChange::Cleared(0.9)));
        assert_eq!(fill_change(0.2, 0.2), None);
    }

    #[test]
    fn a_cleared_atlas_is_warmed_again() {
        let ctx = context();
        let template = Template::standard();
        warm_fully(&ctx, &template);
        pass(&ctx, |ui| {
            watch(ui.ctx(), "test");
            // As if the atlas had been nearly full at the last look.
            lock(&atlas(ui.ctx())).fill = 0.9;
            watch(ui.ctx(), "test");
            assert!(warm(ui.ctx(), &template, OUTPUT));
        });
    }
}
