//! Drawing the output: the picture placed by its encaixe, the outlined slide text, and the
//! crossfade.

use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::announce::{self, AnnounceMotion, AnnouncePos, OnAir};
use patmos_core::{
    Align as SlideAlign, BackgroundKey, Fade, FontFamily, INTER_LINE_HEIGHT, OutputState, Rgba,
    Template, TemplateKey, VerticalPosition, base_font_size, fit_font_size, spans, text_box,
    wrap_width,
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

/// The live lyrics background, when the Plugins page has it on.
///
/// The painter, the destination, the background's key, and an opacity that fades the picture
/// toward black. It answers whether it painted: an item's own still is not covered, and an
/// item's own look is painted from its key.
pub(crate) type Generated<'a> =
    Option<&'a dyn Fn(&egui::Painter, egui::Rect, BackgroundKey, f32) -> bool>;

/// How a running crossfade is painted.
///
/// Between two show states the text never shares the screen: the outgoing line fades out, then
/// the incoming line fades in. The same `Some` key on both sides keeps that background still.
/// Two other show states dissolve the incoming background over the outgoing one, with no dip
/// to black. Any other pair (black, a video, a deck image) fades each side's whole picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Crossfade {
    /// Paint `key` once. Fade the outgoing text out, then the incoming text in.
    TextOnly(BackgroundKey),
    /// Two show states with different backgrounds: dissolve the background, and fade the text
    /// out, then in.
    Lyrics,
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
        (OutputState::Show { .. }, OutputState::Show { .. }) => Crossfade::Lyrics,
        _ => Crossfade::Whole,
    }
}

/// True when `from` to `to` changes one show state for another, which runs on the lyric clock.
pub(crate) fn lyric_pair(from: &OutputState, to: &OutputState) -> bool {
    !matches!(crossfade(from, to), Crossfade::Whole)
}

/// How long a fade from `from` to `to` runs.
///
/// Two show states take two legs of `lyric_fade_ms`: the outgoing line leaves, then the
/// incoming line arrives. Zero legs cut on this frame. Any other pair keeps [`Fade::DURATION`].
pub(crate) fn fade_duration(from: &OutputState, to: &OutputState, lyric_fade_ms: u32) -> Duration {
    if lyric_pair(from, to) {
        Duration::from_millis(u64::from(lyric_fade_ms) * 2)
    } else {
        Fade::DURATION
    }
}

/// A grid with the screen name and its resolution, shown while Telas asks for a test.
pub fn paint_test(painter: &egui::Painter, rect: egui::Rect, name: &str, resolution: &str) {
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let stroke = egui::Stroke::new(1.0, egui::Color32::from_gray(72));
    const DIVISIONS: i32 = 8;
    for step in 1..DIVISIONS {
        let x = rect.left() + rect.width() * step as f32 / DIVISIONS as f32;
        let y = rect.top() + rect.height() * step as f32 / DIVISIONS as f32;
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            stroke,
        );
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            stroke,
        );
    }
    let name_size = (rect.height() * 0.08).clamp(18.0, 96.0);
    let res_size = (rect.height() * 0.045).clamp(14.0, 56.0);
    let name_font = crate::operator::slide_font(FontFamily::Sans, true, name_size);
    let res_font = crate::operator::slide_font(FontFamily::Sans, false, res_size);
    painter.text(
        rect.center() - egui::vec2(0.0, name_size * 0.6),
        egui::Align2::CENTER_CENTER,
        name,
        name_font,
        egui::Color32::WHITE,
    );
    painter.text(
        rect.center() + egui::vec2(0.0, res_size * 1.2),
        egui::Align2::CENTER_CENTER,
        resolution,
        res_font,
        egui::Color32::from_gray(180),
    );
}

/// Paint a crossfade into `rect`, on black.
///
/// When both sides show the same background, it is painted once at full opacity. The outgoing
/// text fades out, and only then the incoming text fades in: the two never share the screen.
/// A side with no text paints none. Two show states with different backgrounds take turns with
/// the text the same way, while the incoming background dissolves over the outgoing one. Any
/// other pair fades the whole picture of each side over black across [`Fade::DURATION`]. A
/// settled fade (`from` == `to`) and one past its end are `to` alone, at full opacity.
///
/// `resolve` returns the texture for a key. `None` — the built-in black, not decoded yet, or a
/// file that failed — paints black. `template_of` returns the
/// look for a [`TemplateKey`]. `video` returns the frame for a live video item. `None` paints
/// black until the first frame. A video, a deck image and a background use the file's encaixe
/// and stay black until a texture exists.
///
/// `generated`, when set, is the live lyrics background. It replaces the still behind a show
/// state whose background layer is on. Two such states keep that one picture up and fade only
/// the line, even when their stills differ. A video, a deck image and a cleared background
/// ignore it.
#[allow(clippy::too_many_arguments)]
pub fn paint_fade<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    fade: &Fade,
    now: Instant,
    resolve: &dyn Fn(BackgroundKey) -> Option<&'tex egui::TextureHandle>,
    template_of: &dyn Fn(TemplateKey) -> Cow<'tex, Template>,
    video: &dyn Fn(i64) -> Option<&'tex egui::TextureHandle>,
    fit: &FitSource<'_>,
    generated: Generated<'_>,
) {
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    // An ended fade is its last picture alone. The one it left would still show beside a
    // letterboxed background.
    if fade.from == fade.to || !fade.is_running(now) {
        paint(
            painter,
            rect,
            &fade.to,
            1.0,
            resolve,
            template_of,
            video,
            fit,
            generated,
        );
        return;
    }

    let progress = fade.progress(now);
    if let Crossfade::TextOnly(key) = crossfade(&fade.from, &fade.to) {
        paint_show_background(painter, rect, key, resolve, fit, generated, 1.0);
        paint_text_legs(painter, rect, fade, progress, template_of);
        return;
    }
    // The generated picture does not change with the still, so two lyric slides share it
    // and only the line moves, whichever keys the stills had. An item's own picture is not
    // covered by it, and dissolves like any other below.
    if let Some(paint) = generated
        && let Some(key) = covered_key(&fade.from).and(covered_key(&fade.to))
        && paint(painter, rect, key, 1.0)
    {
        paint_text_legs(painter, rect, fade, progress, template_of);
        return;
    }
    // Two other show states: the incoming background dissolves over the outgoing one, so the
    // picture never dips to black, and the lines take turns as above.
    if let (
        OutputState::Show {
            background: from_key,
            ..
        },
        OutputState::Show {
            background: to_key, ..
        },
    ) = (&fade.from, &fade.to)
    {
        match (*from_key, *to_key) {
            (Some(from_key), Some(to_key)) => {
                paint_show_background(painter, rect, from_key, resolve, fit, generated, 1.0);
                paint_show_background(painter, rect, to_key, resolve, fit, generated, progress);
            }
            (Some(from_key), None) => {
                let opacity = 1.0 - progress;
                paint_show_background(painter, rect, from_key, resolve, fit, generated, opacity);
            }
            (None, Some(to_key)) => {
                paint_show_background(painter, rect, to_key, resolve, fit, generated, progress);
            }
            (None, None) => {}
        }
        paint_text_legs(painter, rect, fade, progress, template_of);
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
        fit,
        generated,
    );
    paint(
        painter,
        rect,
        &fade.to,
        to_opacity,
        resolve,
        template_of,
        video,
        fit,
        generated,
    );
}

/// The background's key of a lyric state whose picture the run order's generated layer
/// would cover.
fn covered_key(state: &OutputState) -> Option<BackgroundKey> {
    match state {
        OutputState::Show {
            background: Some(key),
            ..
        } if !key.is_own() && crate::backdrop::shows_lyrics(state) => Some(*key),
        _ => None,
    }
}

/// The still, or the generated lyrics background when `generated` paints it instead.
fn paint_show_background<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    key: BackgroundKey,
    resolve: &dyn Fn(BackgroundKey) -> Option<&'tex egui::TextureHandle>,
    fit: &FitSource<'_>,
    generated: Generated<'_>,
    opacity: f32,
) {
    if let Some(paint) = generated
        && paint(painter, rect, key, opacity)
    {
        return;
    }
    if let Some(texture) = resolve(key) {
        let (mode, pixels) = (fit.key)(key);
        paint_placed(painter, rect, fit.frame_px, pixels, mode, texture, opacity);
    } else {
        painter.rect_filled(rect, 0.0, egui::Color32::BLACK.gamma_multiply(opacity));
    }
}

/// First half of the clock: the outgoing line fades out. Second half: the incoming line
/// fades in. A zero-length clock has progress 1, so only the incoming line shows.
fn paint_text_legs<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    fade: &Fade,
    progress: f32,
    template_of: &dyn Fn(TemplateKey) -> Cow<'tex, Template>,
) {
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
}

/// Paint one output state at `opacity`.
///
/// [`OutputState::Black`] draws nothing. A show state draws its background when the layer is
/// on, and the text when there is any. A key with no texture yet, including the built-in black,
/// fills the rect with black. A video or deck image is fitted inside `rect` on the black already
/// there. No texture yet leaves that black. Each picture uses the encaixe in `fit`.
/// `generated` replaces the still of a show state; see [`paint_fade`].
#[allow(clippy::too_many_arguments)]
pub fn paint<'tex>(
    painter: &egui::Painter,
    rect: egui::Rect,
    state: &OutputState,
    opacity: f32,
    resolve: &dyn Fn(BackgroundKey) -> Option<&'tex egui::TextureHandle>,
    template_of: &dyn Fn(TemplateKey) -> Cow<'tex, Template>,
    video: &dyn Fn(i64) -> Option<&'tex egui::TextureHandle>,
    fit: &FitSource<'_>,
    generated: Generated<'_>,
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
                paint_show_background(painter, rect, key, resolve, fit, generated, opacity);
            }
            if let Some(text) = text {
                paint_slide(painter, rect, text, &template_of(*template), opacity);
            }
        }
        OutputState::Video { item } => {
            if let Some(texture) = video(*item) {
                let (mode, pixels) = (fit.video)(*item);
                paint_placed(painter, rect, fit.frame_px, pixels, mode, texture, opacity);
            }
        }
        OutputState::DeckImage { key, encaixe } => {
            if let Some(texture) = resolve(*key) {
                // Only the size is the file's. Two decks can show one file differently.
                let (_, pixels) = (fit.key)(*key);
                paint_placed(
                    painter,
                    rect,
                    fit.frame_px,
                    pixels,
                    *encaixe,
                    texture,
                    opacity,
                );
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

/// The output frame and the encaixe of each picture painted into it.
///
/// A pixel size of `[0, 0]` means the texture's own size. `frame_px` is the output in pixels.
/// The destination [`patmos_core::place`] returns is scaled uniformly onto `rect`.
pub(crate) struct FitSource<'a> {
    pub frame_px: [u32; 2],
    pub key: &'a dyn Fn(BackgroundKey) -> (patmos_core::Encaixe, [u32; 2]),
    pub video: &'a dyn Fn(i64) -> (patmos_core::Encaixe, [u32; 2]),
}

/// Draw `texture` with `mode` inside `rect`, as it would sit in an output of `frame_px`.
pub(crate) fn paint_placed(
    painter: &egui::Painter,
    rect: egui::Rect,
    frame_px: [u32; 2],
    image_px: [u32; 2],
    mode: patmos_core::Encaixe,
    texture: &egui::TextureHandle,
    opacity: f32,
) {
    let image = if image_px[0] == 0 || image_px[1] == 0 {
        let [width, height] = texture.resolution();
        [width as u32, height as u32]
    } else {
        image_px
    };
    let Some(placed) = patmos_core::place(image, frame_px, mode) else {
        return;
    };
    let dest = map_dest(placed.destination, frame_px, rect);
    if dest.width() <= 0.0 || dest.height() <= 0.0 {
        return;
    }
    painter.image(
        texture.id(),
        dest,
        egui::Rect::from_min_max(
            egui::pos2(placed.uv.min_x, placed.uv.min_y),
            egui::pos2(placed.uv.max_x, placed.uv.max_y),
        ),
        egui::Color32::WHITE.gamma_multiply(opacity),
    );
}

fn map_dest(dest: patmos_core::PxRect, frame_px: [u32; 2], rect: egui::Rect) -> egui::Rect {
    let frame_w = frame_px[0] as f32;
    let frame_h = frame_px[1] as f32;
    if frame_w <= 0.0 || frame_h <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return egui::Rect::from_center_size(rect.center(), egui::Vec2::ZERO);
    }
    let scale = (rect.width() / frame_w).min(rect.height() / frame_h);
    let origin = rect.min
        + egui::vec2(
            (rect.width() - frame_w * scale) * 0.5,
            (rect.height() - frame_h * scale) * 0.5,
        );
    egui::Rect::from_min_size(
        origin + egui::vec2(dest.x * scale, dest.y * scale),
        egui::vec2(dest.w * scale, dest.h * scale),
    )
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
    paint_block(painter, rect, output, &galley, template, font_size, opacity);
}

/// The dim, the shadow, the outline and the letters of a laid out slide in `rect`, whose
/// rounded size is `output`.
fn paint_block(
    painter: &egui::Painter,
    rect: egui::Rect,
    output: [u32; 2],
    galley: &Arc<egui::text::Galley>,
    template: &Template,
    font_size: f32,
    opacity: f32,
) {
    if galley.is_empty() {
        return;
    }
    let pos = place_text(rect, template, output, galley);
    if template.dim > 0.0 {
        painter.rect_filled(
            rect,
            0.0,
            egui::Color32::BLACK.gamma_multiply(template.dim * opacity),
        );
    }
    if let Some(shadow) = template.shadow {
        paint_shadow(painter, pos, galley, font_size, shadow, opacity);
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
                galley,
                opacity,
                Some(outline),
            );
        }
    }
    paint_galley(painter, pos, galley, opacity, None);
}

/// A small picture, in `rect`, of `text` on an output of `frame` pixels: the output's own
/// lines and size, scaled. `rect` has the proportions of `frame`. Returns whether the text is
/// too much for the look, so the output draws it smaller than the look says.
pub(crate) fn paint_slide_scaled(
    painter: &egui::Painter,
    rect: egui::Rect,
    text: &str,
    template: &Template,
    frame: [u32; 2],
) -> bool {
    if text.is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 || frame[1] == 0 {
        return false;
    }
    let font_size = fitted_font_size(painter, text, template, frame);
    let wrap = wrap_width(template, frame, font_size);
    let Some(output) = rect_size(rect) else {
        return false;
    };
    if font_size <= 0.0 || !font_size.is_finite() || wrap <= 0.0 {
        return false;
    }
    // The layout the output window asks for: egui keeps it until the slide or the look change.
    let full = layout_slide(painter, text, template, font_size, wrap);
    let scale = rect.height() / frame[1] as f32;
    let mut job = slide_job(text, template, font_size * scale, f32::INFINITY);
    break_like(&mut job, &full);
    let galley = painter.layout_job(job);
    paint_block(
        painter,
        rect,
        output,
        &galley,
        template,
        font_size * scale,
        1.0,
    );
    font_size < base_font_size(template, frame) - 0.01
}

/// Puts a line break in `job` wherever `full` wrapped, so it needs no wrapping of its own.
fn break_like(job: &mut egui::text::LayoutJob, full: &egui::text::Galley) {
    let mut chars = 0;
    let mut wraps = Vec::new();
    for (index, row) in full.rows.iter().enumerate() {
        chars += row.glyphs.len();
        if row.ends_with_newline {
            chars += 1;
        } else if index + 1 < full.rows.len() {
            wraps.push(chars);
        }
    }
    // From the last one, so the places before it stay where they were.
    for at in wraps.into_iter().rev() {
        let Some((byte, _)) = job.text.char_indices().nth(at) else {
            continue;
        };
        job.text.insert(byte, '\n');
        for section in &mut job.sections {
            let range = &mut section.byte_range;
            if range.start.0 >= byte {
                range.start.0 += 1;
            }
            if range.end.0 >= byte {
                range.end.0 += 1;
            }
        }
    }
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
    let pixels_per_point = painter.pixels_per_point().to_bits();
    // Runs on every paint of every slide: the lookup borrows, and only a miss copies.
    if let Some(size) = recall_fit(text, template, output, pixels_per_point) {
        return size;
    }
    // Glyph advances and line heights grow with the font size. So the block at `font_size`
    // wrapped at `wrap` is the block at `reference` wrapped at `wrap × reference / font_size`,
    // scaled by `font_size / reference`. Measuring at one size keeps the search from
    // rasterising the slide's glyphs at a dozen sizes into the font atlas both windows share
    // (a full atlas is cleared and every text in both windows rasterised again).
    let reference = base_font_size(template, output);
    let size = fit_font_size(template, output, |font_size| {
        let wrap = wrap_width(template, output, font_size);
        let scale = font_size / reference;
        let galley = layout_slide(painter, text, template, reference, wrap / scale);
        [galley.size().x * scale, galley.size().y * scale]
    });
    let size = settle_fit(painter, text, template, output, size);
    remember_fit(
        FitKey {
            text: text.to_owned(),
            template: template.clone(),
            output,
            pixels_per_point,
        },
        size,
    );
    size
}

/// The scaled measure can be off by the pixel rounding of a glyph. The size it found is laid
/// out for real (the paint reuses that layout); a block that still spills over steps down a
/// little, at most [`SETTLE_STEPS`] times, never below the search's floor.
fn settle_fit(
    painter: &egui::Painter,
    text: &str,
    template: &Template,
    output: [u32; 2],
    found: f32,
) -> f32 {
    let bounds = text_box(output, template);
    let floor = base_font_size(template, output) * 0.4;
    let mut size = found;
    for _ in 0..SETTLE_STEPS {
        if size.is_nan() || size <= floor {
            break;
        }
        let galley = layout_slide(
            painter,
            text,
            template,
            size,
            wrap_width(template, output, size),
        );
        let fits = galley.size().x <= bounds.max[0] - bounds.min[0]
            && galley.size().y <= bounds.max[1] - bounds.min[1];
        if fits {
            break;
        }
        size = (size * 0.98).max(floor);
    }
    size
}

/// Most steps [`settle_fit`] takes down from the scaled search's size.
const SETTLE_STEPS: usize = 4;

fn layout_slide(
    painter: &egui::Painter,
    text: &str,
    template: &Template,
    font_size: f32,
    wrap: f32,
) -> Arc<egui::text::Galley> {
    painter.layout_job(slide_job(text, template, font_size, wrap))
}

fn slide_job(text: &str, template: &Template, font_size: f32, wrap: f32) -> egui::text::LayoutJob {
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
    job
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

/// Weights of a soft shadow's copies on each axis: one to each side, and the middle one.
///
/// They were chosen against the 5×5 Gaussian this replaced (25 copies): of the nine-copy
/// patterns tried, a 3×3 grid at the same spacing with these weights came closest to its picture.
const SHADOW_TAPS: [f32; 3] = [0.304, 0.392, 0.304];

/// A zero blur is one copy at the offset. A positive blur is a 3×3 grid, one sigma apart, whose
/// weights sum to 1. Every copy is the whole text again, so their number is the shadow's cost.
fn for_each_shadow_sample(blur_px: f32, mut draw: impl FnMut(f32, f32, f32)) {
    if !blur_px.is_finite() || blur_px <= 0.5 {
        draw(0.0, 0.0, 1.0);
        return;
    }
    let sigma = blur_px / 2.0;
    for (y, row) in [-sigma, 0.0, sigma].into_iter().zip(SHADOW_TAPS) {
        for (x, column) in [-sigma, 0.0, sigma].into_iter().zip(SHADOW_TAPS) {
            draw(x, y, row * column);
        }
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

struct FitKey {
    text: String,
    template: Template,
    output: [u32; 2],
    pixels_per_point: u32,
}

fn fit_cache() -> &'static Mutex<Vec<(FitKey, f32)>> {
    static CACHE: Mutex<Vec<(FitKey, f32)>> = Mutex::new(Vec::new());
    &CACHE
}

fn recall_fit(
    text: &str,
    template: &Template,
    output: [u32; 2],
    pixels_per_point: u32,
) -> Option<f32> {
    let mut cache = fit_cache().lock().unwrap_or_else(|err| err.into_inner());
    let index = cache.iter().position(|(cached, _)| {
        cached.output == output
            && cached.pixels_per_point == pixels_per_point
            && cached.text == text
            && cached.template == *template
    })?;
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
pub(crate) fn rect_size(rect: egui::Rect) -> Option<[u32; 2]> {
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
    use std::sync::Arc;

    use std::borrow::Cow;
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    use eframe::egui;
    use patmos_core::{BackgroundKey, Encaixe, Fade, OutputState, TemplateKey};

    use super::{
        Crossfade, FitSource, Generated, crossfade, fade_duration, paint_fade, paint_slide,
    };

    fn show(text: &str, background: Option<BackgroundKey>) -> OutputState {
        OutputState::Show {
            text: Some(text.to_owned()),
            background,
            template: TemplateKey(0),
        }
    }

    /// The text layouts one pass of `ctx` painted for this slide.
    fn painted_layouts(
        ctx: &egui::Context,
        size: egui::Vec2,
        text: &str,
        template: &patmos_core::Template,
        opacity: f32,
    ) -> Vec<Arc<egui::text::Galley>> {
        fn collect(shape: &egui::Shape, found: &mut Vec<Arc<egui::text::Galley>>) {
            match shape {
                egui::Shape::Text(text) => found.push(Arc::clone(&text.galley)),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
                _ => {}
            }
        }
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| super::paint_slide(ui.painter(), rect, text, template, opacity),
        );
        let mut found = Vec::new();
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut found);
        }
        output.drop_without_applying_deltas();
        found
    }

    #[test]
    fn a_small_picture_breaks_its_lines_where_the_output_does() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let frame = [1920, 1080];
        let rows = |galley: &egui::text::Galley| -> Vec<String> {
            galley
                .rows
                .iter()
                .map(|row| {
                    let text: String = row.glyphs.iter().map(|glyph| glyph.chr).collect();
                    text.trim().to_owned()
                })
                .collect()
        };
        let standard = patmos_core::Template::standard();
        let mut wide = standard.clone();
        wide.uppercase = true;
        wide.align = patmos_core::Align::Left;
        let mut narrow = standard.clone();
        narrow.font = patmos_core::FontFamily::Serif;
        narrow.wrap_chars = 14.0;
        let long = "O vento abre a porta e a casa inteira fica em paz\n\
                    Uma luz na mesa espera quem ainda vai chegar";
        let mut seen_wrap = false;
        let mut seen_shrunk = false;
        for template in [&standard, &wide, &narrow] {
            for text in ["Canta", long, &format!("{long}\n{long}\n{long}")] {
                let real = painted_layouts(&ctx, egui::vec2(1920.0, 1080.0), text, template, 1.0);
                for width in [110.0, 176.0, 400.0] {
                    let rect = egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, width * 9.0 / 16.0),
                    );
                    let mut shrunk = false;
                    let output = ctx.run_ui(Default::default(), |ui| {
                        shrunk =
                            super::paint_slide_scaled(ui.painter(), rect, text, template, frame);
                    });
                    let small = output
                        .shapes
                        .iter()
                        .rev()
                        .find_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(text) => Some(Arc::clone(&text.galley)),
                            _ => None,
                        })
                        .expect("text");
                    output.drop_without_applying_deltas();
                    let real = real.last().expect("text");
                    assert_eq!(rows(&small), rows(real), "{text} at {width}");
                    assert!(small.rect.width() <= width + 1.0, "{text} at {width}");
                    seen_wrap |= real.rows.len() > text.lines().count();
                    seen_shrunk |= shrunk;
                }
            }
        }
        assert!(seen_wrap && seen_shrunk, "the cases wrap and overflow");
    }

    #[test]
    fn an_unchanged_slide_is_not_laid_out_again() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let template = patmos_core::Template::standard();
        let size = egui::vec2(1280.0, 720.0);
        let words = "A graça do Senhor não cabe numa só linha";
        let first = painted_layouts(&ctx, size, words, &template, 1.0);
        assert!(!first.is_empty());
        // The very same layout, not an equal one: a later frame, then a step of a fade.
        for opacity in [1.0, 0.4, 0.2] {
            let later = painted_layouts(&ctx, size, words, &template, opacity);
            assert_eq!(later.len(), first.len());
            assert!(Arc::ptr_eq(&later[0], &first[0]), "at opacity {opacity}");
        }
        let mut bigger = template.clone();
        bigger.uppercase = !bigger.uppercase;
        for (size, text, template) in [
            (size, "Outras palavras", &template),
            (size, words, &bigger),
            (egui::vec2(640.0, 360.0), words, &template),
        ] {
            let changed = painted_layouts(&ctx, size, text, template, 1.0);
            assert!(!Arc::ptr_eq(&changed[0], &first[0]));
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
    fn different_background_keys_take_turns_with_the_text() {
        assert_eq!(
            crossfade(
                &show("from", Some(BackgroundKey(1))),
                &show("to", Some(BackgroundKey(2))),
            ),
            Crossfade::Lyrics
        );
        assert_eq!(
            crossfade(
                &show("from", Some(BackgroundKey::BUILT_IN)),
                &show("to", Some(BackgroundKey(u64::MAX))),
            ),
            Crossfade::Lyrics
        );
    }

    #[test]
    fn none_against_some_takes_turns_and_black_fades_the_whole_picture() {
        let some = show("slide", Some(BackgroundKey::BUILT_IN));
        let none = OutputState::Show {
            text: Some("slide".to_owned()),
            background: None,
            template: TemplateKey(0),
        };
        assert_eq!(crossfade(&some, &none), Crossfade::Lyrics);
        assert_eq!(crossfade(&none, &some), Crossfade::Lyrics);
        assert_eq!(
            crossfade(&none, &none),
            Crossfade::Lyrics,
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
            encaixe: Encaixe::Fit,
        };
        assert_eq!(crossfade(&show, &video), Crossfade::Whole);
        assert_eq!(crossfade(&video, &OutputState::Black), Crossfade::Whole);
        assert_eq!(crossfade(&deck, &show), Crossfade::Whole);
        assert_eq!(crossfade(&video, &deck), Crossfade::Whole);
        assert_eq!(crossfade(&video, &video), Crossfade::Whole);
    }

    #[test]
    fn the_generated_layer_replaces_the_still_and_stays_up_across_a_line_change() {
        let draws = Cell::new(0u32);
        let full = Cell::new(true);
        let layer =
            |_painter: &egui::Painter, _rect: egui::Rect, key: BackgroundKey, opacity: f32| {
                if key.is_own() {
                    return false;
                }
                draws.set(draws.get() + 1);
                full.set(full.get() && opacity > 0.99);
                true
            };
        let start = Instant::now();
        let mid = start + Duration::from_millis(200);
        let different_stills = running(
            show("from", Some(BackgroundKey(1))),
            show("to", Some(BackgroundKey(2))),
            start,
            Duration::from_millis(400),
        );
        paint_layer(&different_stills, mid, Some(&layer));
        assert_eq!(
            draws.get(),
            1,
            "two lyric slides share one generated picture"
        );
        assert!(
            full.get(),
            "that picture stays at full opacity while the line changes"
        );

        // A song's own still is never covered: on its own, or while it changes places with the
        // run order's.
        draws.set(0);
        let own = show("own", Some(BackgroundKey(1).own()));
        paint_layer(&Fade::settled(own.clone(), start), mid, Some(&layer));
        assert_eq!(draws.get(), 0, "the song's own background shows");
        let back = running(
            own,
            show("to", Some(BackgroundKey(1))),
            start,
            Duration::from_millis(400),
        );
        paint_layer(&back, mid, Some(&layer));
        assert_eq!(draws.get(), 1, "the run order's comes back over it");

        draws.set(0);
        full.set(true);
        let hidden = running(
            show("from", None),
            show("to", None),
            start,
            Duration::from_millis(400),
        );
        paint_layer(&hidden, mid, Some(&layer));
        assert_eq!(
            draws.get(),
            0,
            "a cleared background paints no generated picture"
        );

        draws.set(0);
        let video = running(
            OutputState::Video { item: 4 },
            OutputState::Video { item: 4 },
            start,
            Duration::from_millis(400),
        );
        paint_layer(&video, mid, Some(&layer));
        assert_eq!(draws.get(), 0, "a video keeps its own picture");
    }

    #[test]
    fn two_looks_of_songs_dissolve_with_the_old_one_full_under_the_new() {
        let drawn = std::cell::RefCell::new(Vec::new());
        let layer =
            |_painter: &egui::Painter, _rect: egui::Rect, key: BackgroundKey, opacity: f32| {
                drawn.borrow_mut().push((key.look_id(), opacity));
                key.look_id().is_some()
            };
        let start = Instant::now();
        let fade = running(
            show("from", Some(BackgroundKey::look(1))),
            show("to", Some(BackgroundKey::look(2))),
            start,
            Duration::from_millis(400),
        );
        paint_layer(&fade, start + Duration::from_millis(100), Some(&layer));
        let drawn = drawn.into_inner();
        assert_eq!(drawn[0], (Some(1), 1.0), "no dip to black");
        assert_eq!(drawn[1].0, Some(2));
        assert!(drawn[1].1 > 0.0 && drawn[1].1 < 1.0);
    }

    #[test]
    fn every_change_between_show_states_runs_on_the_lyric_clock() {
        let from = show("from", Some(BackgroundKey(1)));
        let to = show("to", Some(BackgroundKey(2)));
        let hidden = show("from", None);
        for (a, b) in [(&from, &to), (&from, &hidden), (&hidden, &to)] {
            assert_eq!(fade_duration(a, b, 100), Duration::from_millis(200));
            assert_eq!(fade_duration(a, b, 0), Duration::ZERO, "zero cuts");
        }
        assert_eq!(
            fade_duration(&from, &OutputState::Black, 0),
            patmos_core::Fade::DURATION,
            "going to black keeps the picture fade"
        );
    }

    fn paint_layer(fade: &Fade, now: Instant, generated: Generated<'_>) {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(320.0, 180.0));
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| {
                let fit = FitSource {
                    frame_px: [320, 180],
                    key: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                    video: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                };
                paint_fade(
                    ui.painter(),
                    rect,
                    fade,
                    now,
                    &|_| None,
                    &|_| Cow::Owned(patmos_core::Template::standard()),
                    &|_| None,
                    &fit,
                    generated,
                );
            },
        );
        output.drop_without_applying_deltas();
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
                let fit = FitSource {
                    frame_px: [1280, 720],
                    key: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                    video: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                };
                paint_fade(
                    ui.painter(),
                    rect,
                    fade,
                    now,
                    &|_| Some(&texture),
                    &|_| Cow::Owned(patmos_core::Template::standard()),
                    &|_| None,
                    &fit,
                    None,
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
    fn different_backgrounds_dissolve_while_the_lines_take_turns() {
        let start = Instant::now();
        let leg = Duration::from_millis(100);
        let fade = running(
            show("outgoing", Some(BackgroundKey(1))),
            show("incoming", Some(BackgroundKey(2))),
            start,
            leg * 2,
        );
        let leg1 = paint_texts(&fade, start + leg / 2);
        only(&leg1, "outgoing", 0.5);
        assert_eq!(leg1.backgrounds.len(), 2);
        assert_eq!(
            leg1.backgrounds[0], 255,
            "the outgoing background stays fully on under the incoming one"
        );
        assert!(leg1.backgrounds[1] < 255);

        let leg2 = paint_texts(&fade, start + leg + leg / 2);
        only(&leg2, "incoming", 0.5);

        let cleared = running(
            show("outgoing", Some(BackgroundKey(1))),
            show("incoming", None),
            start,
            leg * 2,
        );
        only(&paint_texts(&cleared, start + leg / 2), "outgoing", 0.5);
        only(&paint_texts(&cleared, start + leg * 2), "incoming", 1.0);
    }

    #[test]
    fn past_the_end_only_the_picture_the_fade_goes_to_is_painted() {
        // A letterboxed background does not cover the one before it.
        let start = Instant::now();
        let to = show("incoming", Some(BackgroundKey(2)));
        let fade = running(
            show("outgoing", Some(BackgroundKey(1))),
            to.clone(),
            start,
            Duration::from_millis(200),
        );
        for late in [200, 5_000] {
            let end = paint_texts(&fade, start + Duration::from_millis(late));
            only(&end, "incoming", 1.0);
            assert_eq!(end.backgrounds, vec![255], "{late} ms after the start");
        }
    }

    #[test]
    fn going_to_black_still_fades_the_whole_picture() {
        let start = Instant::now();
        let fade = running(
            show("outgoing", Some(BackgroundKey(1))),
            OutputState::Black,
            start,
            Fade::DURATION,
        );
        let mid = paint_texts(&fade, start + Duration::from_millis(150));
        only(&mid, "outgoing", 0.5);
        assert!(mid.backgrounds.iter().all(|alpha| *alpha < 255));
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

    /// The text copies one slide with a shadow of `blur` puts on the output.
    fn text_copies(blur: f32) -> Vec<(egui::Pos2, f32)> {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut template = patmos_core::Template::standard();
        template.outline = None;
        template.shadow = Some(([0.0, 0.0], blur, patmos_core::Rgba([0, 0, 0, 255])));
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0));
        let input = egui::RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| {
            paint_slide(ui.painter(), rect, "Graça", &template, 1.0);
        });
        let copies = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((text.pos, text.opacity_factor)),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        copies
    }

    #[test]
    fn a_soft_shadow_is_nine_copies_around_the_text_that_add_up_to_one() {
        let copies = text_copies(0.12);
        let (fill, shadow) = copies.split_last().expect("the slide is painted");
        assert_eq!(shadow.len(), 9);
        let total: f32 = shadow.iter().map(|(_, opacity)| opacity).sum();
        assert!((total - 1.0).abs() < 0.001, "{total}");
        // Nothing pulls the shadow to one side, and no single copy stands out as a second text.
        let drift: egui::Vec2 = shadow
            .iter()
            .map(|(pos, opacity)| (*pos - fill.0) * *opacity)
            .fold(egui::Vec2::ZERO, |sum, one| sum + one);
        assert!(drift.length() < 0.01, "{drift:?}");
        assert!(shadow.iter().all(|(_, opacity)| *opacity < 0.2));

        assert_eq!(text_copies(0.0).len(), 2, "a hard shadow is one copy");
    }

    #[test]
    fn a_wide_frame_is_letterboxed_in_the_middle() {
        let placed = patmos_core::place([200, 100], [100, 100], patmos_core::Encaixe::Fit).unwrap();
        assert!((placed.destination.w - 100.0).abs() < 0.01);
        assert!((placed.destination.h - 50.0).abs() < 0.01);
        assert!((placed.destination.x + placed.destination.w * 0.5 - 50.0).abs() < 0.01);
        assert!((placed.destination.y + placed.destination.h * 0.5 - 50.0).abs() < 0.01);
    }
    mod announcements {
        use std::borrow::Cow;
        use std::time::{Duration, Instant};

        use eframe::egui;
        use patmos_core::announce::{AnnounceMotion, AnnouncePos, OnAirSet};
        use patmos_core::{Fade, OutputState};

        use crate::output::{FitSource, announce_band_rect, paint_announcements, paint_fade};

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
                        let fit = FitSource {
                            frame_px: [1280, 720],
                            key: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                            video: &|_| (patmos_core::Encaixe::Fit, [0, 0]),
                        };
                        paint_fade(
                            painter,
                            rect,
                            fade,
                            now,
                            &|_| None,
                            &|_| Cow::Owned(patmos_core::Template::standard()),
                            &|_| None,
                            &fit,
                            None,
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

    /// The fit measured at one size picks what a search laying out every size picked, within
    /// 3 %, and the block it picks fits the text box.
    #[test]
    fn the_scaled_fit_matches_a_full_search_and_fits() {
        use crate::output::{fitted_font_size, layout_slide};
        use patmos_core::{Template, base_font_size, fit_font_size, text_box, wrap_width};
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let texts = [
            "Grande é o Senhor",
            "Santo, santo, santo é o Senhor\nDeus todo-poderoso\nQue era, que é e que há de vir",
            "Tu és digno de receber a glória, a honra e o poder, porque criaste todas as coisas \
             e por tua vontade elas existem e foram criadas",
            "**Aleluia**\n*Aleluia*\nAleluia\nAleluia\nAleluia\nAleluia\nAleluia\nAleluia",
            "Linha um do hino\nLinha dois do hino\nLinha três do hino\nLinha quatro do hino\n\
             Linha cinco do hino\nLinha seis do hino\nLinha sete do hino\nLinha oito do hino\n\
             Linha nove do hino\nLinha dez do hino\nLinha onze do hino\nLinha doze do hino",
            "Porque Deus amou o mundo de tal maneira que deu o seu Filho unigênito, para que \
             todo aquele que nele crê não pereça, mas tenha a vida eterna. Porque Deus enviou o \
             seu Filho ao mundo, não para que condenasse o mundo, mas para que o mundo fosse \
             salvo por ele. Quem crê nele não é condenado; mas quem não crê já está condenado.",
        ];
        let mut bold = Template::standard();
        bold.bold = true;
        bold.uppercase = true;
        let templates = [Template::standard(), bold];
        let outputs = [[1920, 1080], [1280, 720], [320, 180]];
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1920.0, 1080.0));
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| {
                let painter = ui.painter();
                for template in &templates {
                    for output in outputs {
                        for text in texts {
                            let full = fit_font_size(template, output, |font_size| {
                                let wrap = wrap_width(template, output, font_size);
                                let galley = layout_slide(painter, text, template, font_size, wrap);
                                [galley.size().x, galley.size().y]
                            });
                            let scaled = fitted_font_size(painter, text, template, output);
                            assert!(
                                (scaled - full).abs() <= full * 0.03,
                                "{output:?} {text:?}: scaled {scaled}, full search {full}"
                            );
                            let bounds = text_box(output, template);
                            let floor = base_font_size(template, output) * 0.4;
                            let galley = layout_slide(
                                painter,
                                text,
                                template,
                                scaled,
                                wrap_width(template, output, scaled),
                            );
                            assert!(
                                scaled <= floor
                                    || (galley.size().x <= bounds.max[0] - bounds.min[0]
                                        && galley.size().y <= bounds.max[1] - bounds.min[1]),
                                "{output:?} {text:?}: {scaled} spills over the text box"
                            );
                        }
                    }
                }
            },
        );
        output.textures_delta.clear();
    }
}
