//! Drawing the output: the background, cropped to fill at any aspect ratio, the outlined slide
//! text, and the crossfade.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{self, AnnounceMotion, AnnouncePos, OnAir};
use patmos_core::{
    Align as SlideAlign, BackgroundKey, Fade, FontFamily, INTER_LINE_HEIGHT, OutputState, Rgba,
    Template, TemplateKey, VerticalPosition, fit_font_size, spans, text_box, wrap_width,
};

const OUTLINE_OFFSETS: [(f32, f32); 8] = [
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (-1.0, 0.0),
    (1.0, 0.0),
    (-1.0, 1.0),
    (0.0, 1.0),
    (1.0, 1.0),
];

/// How a running crossfade is painted.
///
/// The same `Some` key on both sides keeps that background still and fades the text out, then in.
/// Any other pair, including two different keys or `None` against `Some`, fades each side's
/// whole picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Crossfade {
    /// Paint `key` once. Fade the outgoing text out, then the incoming text in.
    TextOnly(BackgroundKey),
    /// Fade each side, background included.
    Whole,
}

pub(crate) fn crossfade(from: &OutputState, to: &OutputState) -> Crossfade {
    match (from, to) {
        (
            OutputState::Show {
                background: Some(from_key),
                ..
            },
            OutputState::Show {
                background: Some(to_key),
                ..
            },
        ) if from_key == to_key => Crossfade::TextOnly(*from_key),
        _ => Crossfade::Whole,
    }
}

/// How long a fade from `from` to `to` runs.
///
/// A text-only pair takes two legs of `lyric_fade_ms`: the outgoing line leaves, then the
/// incoming line arrives. Zero legs finish on this frame. Any other pair keeps [`Fade::DURATION`].
pub(crate) fn fade_duration(from: &OutputState, to: &OutputState, lyric_fade_ms: u32) -> Duration {
    match crossfade(from, to) {
        Crossfade::TextOnly(_) => Duration::from_millis(u64::from(lyric_fade_ms) * 2),
        Crossfade::Whole => Fade::DURATION,
    }
}

/// Paint a crossfade into `rect`, on black.
///
/// When both sides show the same background, it is painted once at full opacity. The outgoing
/// text fades out, and only then the incoming text fades in: the two never share the screen.
/// A side with no text paints none. Any other pair fades the whole picture of each side over
/// black across [`Fade::DURATION`]. A settled fade (`from` == `to`) is painted once at full opacity.
///
/// `resolve` returns the texture for a key. `None` — the built-in black, not decoded yet, or a
/// file that failed — paints black. `template_of` returns the
/// look for a [`TemplateKey`]. `video` returns the frame for a live video item. `None` paints
/// black until the first frame. A video is fitted, letterboxed on black, with no text, template,
/// or background. A deck image uses the same fit and stays black until its texture exists.
#[allow(clippy::too_many_arguments)]
pub fn paint_fade<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    fade: &Fade,
    now: Instant,
    resolve: &dyn Fn(BackgroundKey) -> Option<&'tex egui::TextureHandle>,
    template_of: &dyn Fn(TemplateKey) -> Template,
    video: &dyn Fn(i64) -> Option<&'tex egui::TextureHandle>,
) {
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    if fade.from == fade.to {
        paint(painter, rect, &fade.to, 1.0, resolve, template_of, video);
        return;
    }

    let progress = fade.progress(now);
    if let Crossfade::TextOnly(key) = crossfade(&fade.from, &fade.to) {
        if let Some(texture) = resolve(key) {
            paint_background(painter, rect, 1.0, texture);
        }
        // First half of the clock: the outgoing line fades out. Second half: the incoming
        // line fades in. A zero-length clock has progress 1, so only the incoming line shows.
        if progress < 0.5 {
            let opacity = 1.0 - progress * 2.0;
            if let Some((text, template)) = show_text(&fade.from) {
                paint_slide(painter, rect, text, &template_of(template), opacity);
            }
        } else {
            let opacity = (progress - 0.5) * 2.0;
            if let Some((text, template)) = show_text(&fade.to) {
                paint_slide(painter, rect, text, &template_of(template), opacity);
            }
        }
        return;
    }

    let from_opacity = 1.0 - progress;
    let to_opacity = progress;
    paint(
        painter,
        rect,
        &fade.from,
        from_opacity,
        resolve,
        template_of,
        video,
    );
    paint(
        painter,
        rect,
        &fade.to,
        to_opacity,
        resolve,
        template_of,
        video,
    );
}

/// Paint one output state at `opacity`.
///
/// [`OutputState::Black`] draws nothing. A show state draws its background when the layer is
/// on, and the text when there is any. A key with no texture yet, including the built-in black,
/// fills the rect with black. A video or deck image is fitted inside `rect` on the black already
/// there. No texture yet leaves that black.
#[allow(clippy::too_many_arguments)]
pub fn paint<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    state: &OutputState,
    opacity: f32,
    resolve: &dyn Fn(BackgroundKey) -> Option<&'tex egui::TextureHandle>,
    template_of: &dyn Fn(TemplateKey) -> Template,
    video: &dyn Fn(i64) -> Option<&'tex egui::TextureHandle>,
) {
    if opacity <= 0.0 {
        return;
    }
    match state {
        OutputState::Black => {}
        OutputState::Show {
            text,
            background,
            template,
        } => {
            if let Some(key) = *background {
                if let Some(texture) = resolve(key) {
                    paint_background(painter, rect, opacity, texture);
                } else {
                    painter.rect_filled(rect, 0.0, egui::Color32::BLACK.gamma_multiply(opacity));
                }
            }
            if let Some(text) = text {
                paint_slide(painter, rect, text, &template_of(*template), opacity);
            }
        }
        OutputState::Video { item } => {
            if let Some(texture) = video(*item) {
                paint_fitted(painter, rect, opacity, texture);
            }
        }
        OutputState::DeckImage { key } => {
            if let Some(texture) = resolve(*key) {
                paint_fitted(painter, rect, opacity, texture);
            }
        }
    }
}

/// Fill of an announcement band and the edge of the centre box.
const ANNOUNCE_YELLOW: egui::Color32 = egui::Color32::from_rgb(0xFA, 0xCC, 0x15);
/// Text on a band.
const ANNOUNCE_BAND_TEXT: egui::Color32 = egui::Color32::BLACK;
/// Fill of the centre box.
const ANNOUNCE_BOX_FILL: egui::Color32 = egui::Color32::from_black_alpha(209);
/// Text in the centre box.
const ANNOUNCE_BOX_TEXT: egui::Color32 = egui::Color32::WHITE;

/// The band of `pos` inside the output `rect`.
pub(crate) fn announce_band_rect(rect: egui::Rect, pos: AnnouncePos) -> egui::Rect {
    let band = announce::band(pos, rect.width(), rect.height());
    egui::Rect::from_min_size(
        rect.min + egui::vec2(band.x, band.y),
        egui::vec2(band.w, band.h),
    )
}

/// Paint what is on air over the output `rect`: a band 10% of the height at the top, the
/// bottom or the middle, with the text still (centred) or running right to left; a still text
/// in the middle is a box. Type scales with the output height.
///
/// This takes no slide or fade: announcements sit over whatever is shown, a frozen output
/// included, so the caller paints them after the picture whatever state the picture is in.
pub fn paint_announcements(
    painter: &egui::Painter,
    rect: egui::Rect,
    entries: &[OnAir],
    now: Instant,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let size = announce::text_size(rect.height());
    let font = crate::operator::slide_font(FontFamily::Sans, true, size);
    for entry in entries {
        if entry.pos == AnnouncePos::Centre && entry.motion == AnnounceMotion::Still {
            paint_centre_box(painter, rect, &entry.text, &font, size);
            continue;
        }
        // A band is one line: line breaks become spaces.
        let line = entry.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let band = announce_band_rect(rect, entry.pos);
        let galley = painter.layout_no_wrap(line, font.clone(), ANNOUNCE_BAND_TEXT);
        let text_w = galley.size().x;
        let x = match entry.motion {
            AnnounceMotion::Scrolling => {
                let elapsed = now.saturating_duration_since(entry.started);
                band.left() + announce::scroll_x(elapsed, band.width(), text_w)
            }
            AnnounceMotion::Still => band.left() + ((band.width() - text_w) / 2.0).max(0.0),
        };
        let y = band.center().y - galley.size().y / 2.0;
        painter.rect_filled(band, 0.0, ANNOUNCE_YELLOW);
        painter
            .with_clip_rect(band.intersect(painter.clip_rect()))
            .galley(egui::pos2(x, y), galley, ANNOUNCE_BAND_TEXT);
    }
}

fn paint_centre_box(
    painter: &egui::Painter,
    rect: egui::Rect,
    text: &str,
    font: &egui::FontId,
    size: f32,
) {
    let pad = egui::vec2(size * 1.0, size * 0.6);
    let wrap = (announce::centre_box_max_width(rect.width()) - pad.x * 2.0).max(1.0);
    let galley = painter.layout(text.to_owned(), font.clone(), ANNOUNCE_BOX_TEXT, wrap);
    let boxed = egui::Rect::from_center_size(rect.center(), galley.size() + pad * 2.0);
    painter.rect(
        boxed,
        size * 0.4,
        ANNOUNCE_BOX_FILL,
        egui::Stroke::new(size * 0.1, ANNOUNCE_YELLOW),
        egui::StrokeKind::Inside,
    );
    painter.galley(boxed.min + pad, galley, ANNOUNCE_BOX_TEXT);
}

fn show_text(state: &OutputState) -> Option<(&str, TemplateKey)> {
    match state {
        OutputState::Show {
            text: Some(text),
            template,
            ..
        } => Some((text.as_str(), *template)),
        OutputState::Show { text: None, .. }
        | OutputState::Black
        | OutputState::Video { .. }
        | OutputState::DeckImage { .. } => None,
    }
}

/// The image fitted inside `rect`, centered. The leftover is the black behind it.
fn paint_fitted(
    painter: &egui::Painter,
    rect: egui::Rect,
    opacity: f32,
    texture: &egui::TextureHandle,
) {
    painter.image(
        texture.id(),
        fit_rect(texture.resolution(), rect),
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE.gamma_multiply(opacity),
    );
}

/// Letterbox: `image` keeps its aspect ratio and sits in the middle of `rect`.
fn fit_rect(image: [usize; 2], rect: egui::Rect) -> egui::Rect {
    let image_w = image[0] as f32;
    let image_h = image[1] as f32;
    if image_w <= 0.0 || image_h <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return egui::Rect::from_center_size(rect.center(), egui::Vec2::ZERO);
    }
    let scale = (rect.width() / image_w).min(rect.height() / image_h);
    egui::Rect::from_center_size(rect.center(), egui::vec2(image_w * scale, image_h * scale))
}

fn paint_background(
    painter: &egui::Painter,
    rect: egui::Rect,
    opacity: f32,
    background: &egui::TextureHandle,
) {
    painter.image(
        background.id(),
        rect,
        cover_uv(background.resolution(), rect),
        egui::Color32::WHITE.gamma_multiply(opacity),
    );
}

/// UV rect that covers `rect` with the image, cropping the overflow instead of stretching.
pub(crate) fn cover_uv(image: [usize; 2], rect: egui::Rect) -> egui::Rect {
    let image_width = image[0] as f32;
    let image_height = image[1] as f32;
    let rect_width = rect.width();
    let rect_height = rect.height();
    if image_width <= 0.0 || image_height <= 0.0 || rect_width <= 0.0 || rect_height <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }

    let image_aspect = image_width / image_height;
    let rect_aspect = rect_width / rect_height;
    if image_aspect > rect_aspect {
        let visible = rect_aspect / image_aspect;
        let margin = (1.0 - visible) * 0.5;
        egui::Rect::from_min_max(egui::pos2(margin, 0.0), egui::pos2(1.0 - margin, 1.0))
    } else {
        let visible = image_aspect / rect_aspect;
        let margin = (1.0 - visible) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, margin), egui::pos2(1.0, 1.0 - margin))
    }
}

/// Paint one slide's text into `rect`.
///
/// Spans become an egui layout job: bold selects the family's bold face, italic sets
/// [`egui::text::TextFormat::italics`], emphasis uses the template colour, and uppercase is
/// applied to the span text. The font size is [`fit_font_size`], cached per slide text, template
/// and output size, so an unchanged slide is not measured again. The block is then placed by
/// `position` and `align`. Draw order is the dim overlay (black at alpha `dim` over the whole
/// rect), the shadow, the outline (eight offsets, width from the template) and the fill.
pub fn paint_slide(
    painter: &egui::Painter,
    rect: egui::Rect,
    text: &str,
    template: &Template,
    opacity: f32,
) {
    if opacity <= 0.0 || text.is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let Some(output) = rect_size(rect) else {
        return;
    };
    let font_size = fitted_font_size(painter, text, template, output);
    let wrap = wrap_width(template, output, font_size);
    if font_size <= 0.0 || !font_size.is_finite() || wrap <= 0.0 {
        return;
    }

    let galley = layout_slide(painter, text, template, font_size, wrap);
    if galley.is_empty() {
        return;
    }
    let pos = place_text(rect, template, output, &galley);
    if template.dim > 0.0 {
        painter.rect_filled(
            rect,
            0.0,
            egui::Color32::BLACK.gamma_multiply(template.dim * opacity),
        );
    }
    if let Some(shadow) = template.shadow {
        paint_shadow(painter, pos, &galley, font_size, shadow, opacity);
    }
    if let Some((width, color)) = template.outline
        && width > 0.0
    {
        let outline = color32(color);
        let px = font_size * width;
        for (x, y) in OUTLINE_OFFSETS {
            paint_galley(
                painter,
                pos + egui::vec2(x * px, y * px),
                &galley,
                opacity,
                Some(outline),
            );
        }
    }
    paint_galley(painter, pos, &galley, opacity, None);
}

/// Font size [`paint_slide`] uses for `text` on an output of `output` pixels.
///
/// The same cache, so the template editor's caption matches the painted slide.
pub fn slide_font_size(
    painter: &egui::Painter,
    text: &str,
    template: &Template,
    output: [u32; 2],
) -> f32 {
    fitted_font_size(painter, text, template, output)
}

/// Fitted size for this slide, remembered so a later frame does not binary-search again.
///
/// The key is the slide text, the template's `key: value` text, the output size and the pixels
/// per point. egui rounds glyph positions to pixels, so a scale change is a new fit.
fn fitted_font_size(
    painter: &egui::Painter,
    text: &str,
    template: &Template,
    output: [u32; 2],
) -> f32 {
    let key = FitKey {
        text: text.to_owned(),
        template: patmos_core::template::write(template),
        output,
        pixels_per_point: painter.pixels_per_point().to_bits(),
    };
    if let Some(size) = recall_fit(&key) {
        return size;
    }
    let size = fit_font_size(template, output, |font_size| {
        let wrap = wrap_width(template, output, font_size);
        let galley = layout_slide(painter, text, template, font_size, wrap);
        [galley.size().x, galley.size().y]
    });
    remember_fit(key, size);
    size
}

fn layout_slide(
    painter: &egui::Painter,
    text: &str,
    template: &Template,
    font_size: f32,
    wrap: f32,
) -> Arc<egui::text::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap;
    job.halign = match template.align {
        SlideAlign::Left => egui::Align::LEFT,
        SlideAlign::Center => egui::Align::Center,
        SlideAlign::Right => egui::Align::RIGHT,
    };
    // Inter at its measured ratio stays unset: that is how slide text is painted today.
    // An explicit value of the same ratio can move a row by a fraction of a pixel.
    let line_height =
        if template.font == FontFamily::Sans && template.line_height == INTER_LINE_HEIGHT {
            None
        } else {
            Some(font_size * template.line_height)
        };
    for span in spans(text) {
        let content = if template.uppercase {
            span.text.to_uppercase()
        } else {
            span.text
        };
        let color = if span.emphasis {
            color32(template.emphasis_color)
        } else {
            color32(template.color)
        };
        job.append(
            &content,
            0.0,
            egui::text::TextFormat {
                font_id: crate::operator::slide_font(
                    template.font,
                    template.bold || span.bold,
                    font_size,
                ),
                line_height,
                color,
                italics: span.italic,
                ..Default::default()
            },
        );
    }
    painter.layout_job(job)
}

/// Galley origin so the block sits in the text box. The galley's top is 0; a centred galley's
/// horizontal centre is 0, a right-aligned one's right edge is 0.
fn place_text(
    rect: egui::Rect,
    template: &Template,
    output: [u32; 2],
    galley: &egui::text::Galley,
) -> egui::Pos2 {
    let bounds = text_box(output, template);
    let box_rect = egui::Rect::from_min_max(
        rect.min + egui::vec2(bounds.min[0], bounds.min[1]),
        rect.min + egui::vec2(bounds.max[0], bounds.max[1]),
    );
    let local = galley.rect;
    let x = match template.align {
        SlideAlign::Left => box_rect.left() - local.left(),
        SlideAlign::Center => box_rect.center().x - local.center().x,
        SlideAlign::Right => box_rect.right() - local.right(),
    };
    let y = match template.position {
        VerticalPosition::Top => box_rect.top() - local.top(),
        VerticalPosition::Middle => box_rect.center().y - local.center().y,
        VerticalPosition::Bottom => box_rect.bottom() - local.bottom(),
    };
    egui::pos2(x, y)
}

fn paint_shadow(
    painter: &egui::Painter,
    pos: egui::Pos2,
    galley: &Arc<egui::text::Galley>,
    font_size: f32,
    shadow: ([f32; 2], f32, Rgba),
    opacity: f32,
) {
    let (offset, blur, color) = shadow;
    let color = color32(color);
    let origin = pos + egui::vec2(offset[0] * font_size, offset[1] * font_size);
    let blur_px = blur * font_size;
    for_each_shadow_sample(blur_px, |dx, dy, weight| {
        paint_galley(
            painter,
            origin + egui::vec2(dx, dy),
            galley,
            opacity * weight,
            Some(color),
        );
    });
}

/// A zero blur is one copy at the offset. A positive blur is a 5×5 Gaussian whose spread is
/// the blur width, weights summing to 1.
fn for_each_shadow_sample(blur_px: f32, mut draw: impl FnMut(f32, f32, f32)) {
    if !blur_px.is_finite() || blur_px <= 0.5 {
        draw(0.0, 0.0, 1.0);
        return;
    }
    let sigma = blur_px / 2.0;
    let mut samples = [(0.0_f32, 0.0_f32, 0.0_f32); 25];
    let mut total = 0.0;
    let mut index = 0;
    for y in -2..=2 {
        for x in -2..=2 {
            let dx = x as f32 * sigma;
            let dy = y as f32 * sigma;
            let weight = (-0.5 * (dx * dx + dy * dy) / (sigma * sigma)).exp();
            samples[index] = (dx, dy, weight);
            total += weight;
            index += 1;
        }
    }
    if total <= 0.0 {
        draw(0.0, 0.0, 1.0);
        return;
    }
    for (dx, dy, weight) in samples {
        draw(dx, dy, weight / total);
    }
}

fn paint_galley(
    painter: &egui::Painter,
    pos: egui::Pos2,
    galley: &Arc<egui::text::Galley>,
    opacity: f32,
    override_color: Option<egui::Color32>,
) {
    if opacity <= 0.0 {
        return;
    }
    let mut shape = egui::epaint::TextShape::new(
        pos,
        Arc::clone(galley),
        override_color.unwrap_or(egui::Color32::WHITE),
    )
    .with_opacity_factor(opacity);
    if let Some(color) = override_color {
        shape = shape.with_override_text_color(color);
    }
    painter.add(shape);
}

fn color32(color: Rgba) -> egui::Color32 {
    let [red, green, blue, alpha] = color.0;
    egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}

#[derive(Clone, PartialEq, Eq)]
struct FitKey {
    text: String,
    template: String,
    output: [u32; 2],
    pixels_per_point: u32,
}

fn fit_cache() -> &'static Mutex<Vec<(FitKey, f32)>> {
    static CACHE: Mutex<Vec<(FitKey, f32)>> = Mutex::new(Vec::new());
    &CACHE
}

fn recall_fit(key: &FitKey) -> Option<f32> {
    let mut cache = fit_cache().lock().unwrap_or_else(|err| err.into_inner());
    let index = cache.iter().position(|(cached, _)| cached == key)?;
    let size = cache[index].1;
    let entry = cache.remove(index);
    cache.push(entry);
    Some(size)
}

fn remember_fit(key: FitKey, size: f32) {
    let mut cache = fit_cache().lock().unwrap_or_else(|err| err.into_inner());
    // A live set and the two monitors, with room for the slides just shown.
    if cache.len() >= 128 {
        cache.remove(0);
    }
    cache.push((key, size));
}

/// Width and height of `rect`, rounded to whole units. `None` when either side is not a
/// positive size the fitter can take.
fn rect_size(rect: egui::Rect) -> Option<[u32; 2]> {
    let width = rect.width().round();
    let height = rect.height().round();
    Some([positive_length(width)?, positive_length(height)?])
}

fn positive_length(value: f32) -> Option<u32> {
    if value.is_finite() && (1.0..4_294_967_296.0).contains(&value) {
        Some(value as u32)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    use eframe::egui;
    use patmos_core::{BackgroundKey, Fade, OutputState, TemplateKey};

    use super::{Crossfade, crossfade, paint_fade};

    fn show(text: &str, background: Option<BackgroundKey>) -> OutputState {
        OutputState::Show {
            text: Some(text.to_owned()),
            background,
            template: TemplateKey(0),
        }
    }

    #[test]
    fn the_same_background_key_crossfades_only_the_text() {
        let key = BackgroundKey(4);
        assert_eq!(
            crossfade(&show("from", Some(key)), &show("to", Some(key))),
            Crossfade::TextOnly(key)
        );
        assert_eq!(
            crossfade(
                &OutputState::Show {
                    text: None,
                    background: Some(key),
                    template: TemplateKey(0),
                },
                &show("to", Some(key)),
            ),
            Crossfade::TextOnly(key)
        );
    }

    #[test]
    fn different_background_keys_fade_the_whole_picture() {
        assert_eq!(
            crossfade(
                &show("from", Some(BackgroundKey(1))),
                &show("to", Some(BackgroundKey(2))),
            ),
            Crossfade::Whole
        );
        assert_eq!(
            crossfade(
                &show("from", Some(BackgroundKey::BUILT_IN)),
                &show("to", Some(BackgroundKey(u64::MAX))),
            ),
            Crossfade::Whole
        );
    }

    #[test]
    fn none_against_some_fades_the_whole_picture() {
        let some = show("slide", Some(BackgroundKey::BUILT_IN));
        let none = OutputState::Show {
            text: Some("slide".to_owned()),
            background: None,
            template: TemplateKey(0),
        };
        assert_eq!(crossfade(&some, &none), Crossfade::Whole);
        assert_eq!(crossfade(&none, &some), Crossfade::Whole);
        assert_eq!(
            crossfade(&none, &none),
            Crossfade::Whole,
            "two cleared backgrounds are not the same Some key"
        );
        assert_eq!(crossfade(&OutputState::Black, &some), Crossfade::Whole);
        assert_eq!(crossfade(&some, &OutputState::Black), Crossfade::Whole);
    }

    #[test]
    fn a_different_template_on_the_same_background_still_crossfades_only_the_text() {
        let key = BackgroundKey(4);
        let from = show("from", Some(key));
        let to = OutputState::Show {
            text: Some("to".to_owned()),
            background: Some(key),
            template: TemplateKey(1),
        };
        assert_ne!(from, to);
        assert_eq!(crossfade(&from, &to), Crossfade::TextOnly(key));
    }

    #[test]
    fn a_video_or_deck_image_fades_the_whole_picture() {
        let show = show("slide", Some(BackgroundKey(1)));
        let video = OutputState::Video { item: 4 };
        let deck = OutputState::DeckImage {
            key: BackgroundKey(2),
        };
        assert_eq!(crossfade(&show, &video), Crossfade::Whole);
        assert_eq!(crossfade(&video, &OutputState::Black), Crossfade::Whole);
        assert_eq!(crossfade(&deck, &show), Crossfade::Whole);
        assert_eq!(crossfade(&video, &deck), Crossfade::Whole);
        assert_eq!(crossfade(&video, &video), Crossfade::Whole);
    }

    fn running(from: OutputState, to: OutputState, start: Instant, duration: Duration) -> Fade {
        Fade::settled(from, start).retarget(to, start, duration)
    }

    struct Painted {
        text: BTreeMap<String, f32>,
        /// Alpha of each background image, in paint order.
        backgrounds: Vec<u8>,
    }

    fn paint_texts(fade: &Fade, now: Instant) -> Painted {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let texture = ctx.load_texture(
            "lyric-fade-bg",
            egui::ColorImage::filled([4, 4], egui::Color32::RED),
            egui::TextureOptions::LINEAR,
        );
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| {
                paint_fade(
                    ui.painter(),
                    rect,
                    fade,
                    now,
                    &|_| Some(&texture),
                    &|_| patmos_core::Template::standard(),
                    &|_| None,
                );
            },
        );
        let mut painted = Painted {
            text: BTreeMap::new(),
            backgrounds: Vec::new(),
        };
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut painted);
        }
        output.drop_without_applying_deltas();
        painted
    }

    fn collect(shape: &egui::Shape, out: &mut Painted) {
        match shape {
            egui::Shape::Text(text) => {
                let words = text.galley.text().to_owned();
                let opacity = out.text.entry(words).or_insert(0.0);
                *opacity = opacity.max(text.opacity_factor);
            }
            egui::Shape::Mesh(mesh) => {
                if let Some(vertex) = mesh.vertices.first() {
                    out.backgrounds.push(vertex.color.a());
                }
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|inner| collect(inner, out)),
            _ => {}
        }
    }

    fn near(got: f32, expect: f32) {
        assert!((got - expect).abs() < 0.05, "{got} should be near {expect}");
    }

    fn only(painted: &Painted, words: &str, opacity: f32) {
        assert_eq!(
            painted.text.keys().cloned().collect::<Vec<_>>(),
            vec![words.to_owned()],
            "other text was painted: {:?}",
            painted.text
        );
        near(painted.text[words], opacity);
    }

    #[test]
    fn a_text_only_change_fades_the_outgoing_line_out_before_the_incoming_line_in() {
        let start = Instant::now();
        let key = Some(BackgroundKey(4));
        let leg = Duration::from_millis(100);
        let fade = running(show("outgoing", key), show("incoming", key), start, leg * 2);

        let cut = running(
            show("outgoing", key),
            show("incoming", key),
            start,
            Duration::ZERO,
        );
        let cut_paint = paint_texts(&cut, start);
        only(&cut_paint, "incoming", 1.0);
        assert_eq!(cut_paint.backgrounds, vec![255]);

        let leg1 = paint_texts(&fade, start + leg / 2);
        only(&leg1, "outgoing", 0.5);
        assert!(
            !leg1.text.contains_key("incoming"),
            "the incoming line is not painted during the fade out"
        );
        assert_eq!(leg1.backgrounds, vec![255], "the background stays fully on");

        let leg2 = paint_texts(&fade, start + leg + leg / 2);
        only(&leg2, "incoming", 0.5);
        assert!(!leg2.text.contains_key("outgoing"));
        assert_eq!(leg2.backgrounds, vec![255]);

        // Past the two legs, and past where a 300 ms picture fade would still be running.
        let done = paint_texts(&fade, start + leg * 2);
        only(&done, "incoming", 1.0);
        assert!(!fade.is_running(start + leg * 2));

        let long = running(
            show("outgoing", key),
            show("incoming", key),
            start,
            Duration::from_millis(4_000),
        );
        let still_out = paint_texts(&long, start + Duration::from_millis(400));
        only(&still_out, "outgoing", 0.8);
        assert!(long.is_running(start + Fade::DURATION));

        let blank = running(
            OutputState::Show {
                text: None,
                background: key,
                template: TemplateKey(0),
            },
            show("incoming", key),
            start,
            leg * 2,
        );
        let no_text = paint_texts(&blank, start + leg / 2);
        assert!(
            no_text.text.is_empty(),
            "a side with no text paints none: {:?}",
            no_text.text
        );
    }

    #[test]
    fn a_whole_picture_fade_still_overlaps_both_sides_across_300ms() {
        let start = Instant::now();
        let fade = running(
            show("outgoing", Some(BackgroundKey(1))),
            show("incoming", Some(BackgroundKey(2))),
            start,
            Fade::DURATION,
        );
        assert_eq!(fade.duration, Fade::DURATION);
        let mid = paint_texts(&fade, start + Duration::from_millis(150));
        assert!(mid.text.contains_key("outgoing") && mid.text.contains_key("incoming"));
        near(mid.text["outgoing"], 0.5);
        near(mid.text["incoming"], 0.5);
        assert_eq!(mid.backgrounds.len(), 2);
        assert!(mid.backgrounds.iter().all(|alpha| *alpha < 255));
        assert!(fade.is_running(start + Duration::from_millis(299)));
        assert!(!fade.is_running(start + Fade::DURATION));
        let done = paint_texts(&fade, start + Fade::DURATION);
        only(&done, "incoming", 1.0);
    }

    #[test]
    fn retarget_mid_fade_does_not_paint_a_third_text() {
        let start = Instant::now();
        let key = Some(BackgroundKey(4));
        let clock = Duration::from_millis(200);
        let first = running(show("one", key), show("two", key), start, clock);

        let early_at = start + Duration::from_millis(40);
        let early = first.retarget(show("three", key), early_at, clock);
        let early_paint = paint_texts(&early, early_at);
        only(&early_paint, "one", 1.0);
        assert!(!early_paint.text.contains_key("two"));
        assert!(!early_paint.text.contains_key("three"));

        let late_at = start + Duration::from_millis(160);
        let late = first.retarget(show("three", key), late_at, clock);
        let late_paint = paint_texts(&late, late_at);
        only(&late_paint, "two", 1.0);
        assert!(!late_paint.text.contains_key("one"));
        assert!(!late_paint.text.contains_key("three"));

        let leg2 = paint_texts(&late, late_at + Duration::from_millis(150));
        only(&leg2, "three", 0.5);
        assert!(!leg2.text.contains_key("one") && !leg2.text.contains_key("two"));
    }

    #[test]
    fn a_wide_frame_is_letterboxed_in_the_middle() {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        let fitted = super::fit_rect([200, 100], rect);
        assert!((fitted.width() - 100.0).abs() < 0.01);
        assert!((fitted.height() - 50.0).abs() < 0.01);
        assert!((fitted.center().x - 50.0).abs() < 0.01);
        assert!((fitted.center().y - 50.0).abs() < 0.01);
    }
    mod announcements {
        use std::time::{Duration, Instant};

        use eframe::egui;
        use patmos_core::announce::{AnnounceMotion, AnnouncePos, OnAirSet};
        use patmos_core::{Fade, OutputState};

        use crate::output::{announce_band_rect, paint_announcements, paint_fade};

        fn output_rect(w: f32, h: f32) -> egui::Rect {
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))
        }

        #[test]
        fn band_rectangles_for_each_position_at_two_output_sizes() {
            for (w, h) in [(1920.0, 1080.0), (1280.0, 720.0)] {
                let rect = output_rect(w, h);
                let top = announce_band_rect(rect, AnnouncePos::Top);
                let centre = announce_band_rect(rect, AnnouncePos::Centre);
                let bottom = announce_band_rect(rect, AnnouncePos::Bottom);
                for band in [top, centre, bottom] {
                    assert!((band.height() - h / 10.0).abs() < 0.01);
                    assert_eq!(band.width(), w);
                }
                assert_eq!(top.top(), 0.0);
                assert_eq!(bottom.bottom(), h);
                assert!((centre.center().y - h / 2.0).abs() < 0.01);
            }
            // The output is not always at the origin (the live monitor sits inside the window).
            let moved = egui::Rect::from_min_size(egui::pos2(40.0, 30.0), egui::vec2(640.0, 360.0));
            let band = announce_band_rect(moved, AnnouncePos::Bottom);
            assert_eq!(band.min, egui::pos2(40.0, 354.0));
        }

        /// Runs one frame that paints `fade`, then the announcements, and returns how many shapes
        /// the announcements added.
        fn announcement_shapes(
            ctx: &egui::Context,
            fade: &Fade,
            set: &OnAirSet,
            now: Instant,
        ) -> usize {
            let rect = output_rect(1280.0, 720.0);
            let mut counts = Vec::new();
            for entries in [set.entries(), &[][..]] {
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(rect),
                        ..Default::default()
                    },
                    |ui| {
                        let painter = ui.painter();
                        paint_fade(
                            painter,
                            rect,
                            fade,
                            now,
                            &|_| None,
                            &|_| patmos_core::Template::standard(),
                            &|_| None,
                        );
                        paint_announcements(painter, rect, entries, now);
                    },
                );
                counts.push(output.shapes.len());
                output.drop_without_applying_deltas();
            }
            counts[0].saturating_sub(counts[1])
        }

        #[test]
        fn the_overlay_is_drawn_over_a_frozen_or_black_output() {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let now = Instant::now();
            let mut set = OnAirSet::new();
            set.publish(
                1,
                "n",
                "Luzes acesas",
                AnnouncePos::Top,
                AnnounceMotion::Still,
                None,
                now,
            );
            // A settled fade is what a frozen output keeps showing; nothing asks the fade to
            // advance, and the announcement is still painted.
            let black = Fade::settled(OutputState::Black, now);
            let held = Fade::settled(
                OutputState::Show {
                    text: Some("slide".to_owned()),
                    background: None,
                    template: patmos_core::TemplateKey(0),
                },
                now,
            );
            assert!(announcement_shapes(&ctx, &black, &set, now) >= 2);
            assert!(announcement_shapes(&ctx, &held, &set, now) >= 2);
            assert_eq!(announcement_shapes(&ctx, &held, &OnAirSet::new(), now), 0);
        }

        #[test]
        fn the_middle_box_is_drawn_for_a_still_text_and_a_band_for_a_running_one() {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let now = Instant::now();
            let fade = Fade::settled(OutputState::Black, now);
            let mut still = OnAirSet::new();
            still.publish(
                1,
                "n",
                "Aviso\nem duas linhas",
                AnnouncePos::Centre,
                AnnounceMotion::Still,
                None,
                now,
            );
            assert!(announcement_shapes(&ctx, &fade, &still, now) >= 2);
            let mut running = OnAirSet::new();
            running.publish(
                1,
                "n",
                "Aviso",
                AnnouncePos::Centre,
                AnnounceMotion::Scrolling,
                None,
                now,
            );
            assert!(announcement_shapes(&ctx, &fade, &running, now) >= 2);
        }

        #[test]
        fn a_running_text_moves_between_frames() {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let start = Instant::now();
            let mut set = OnAirSet::new();
            set.publish(
                1,
                "n",
                "Aviso corrido",
                AnnouncePos::Bottom,
                AnnounceMotion::Scrolling,
                None,
                start,
            );
            let rect = output_rect(1280.0, 720.0);
            let text_x = |now: Instant| {
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(rect),
                        ..Default::default()
                    },
                    |ui| paint_announcements(ui.painter(), rect, set.entries(), now),
                );
                let x = output
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) => Some(text.pos.x),
                        _ => None,
                    })
                    .expect("a text shape");
                output.drop_without_applying_deltas();
                x
            };
            let first = text_x(start);
            let later = text_x(start + Duration::from_secs(2));
            assert!(later < first, "{later} should be left of {first}");
        }
    }
}
