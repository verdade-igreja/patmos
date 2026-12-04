//! A named look for slides, and the `key: value` text stored for one.
//!
//! [`parse`] and [`write()`] live on this module. The crate root uses those names for the song
//! file. The text is the same shape as a song header: a leading BOM is stripped, `\r\n` and `\r`
//! become `\n`, blank lines are ignored, and each other line is `key: value` split at the first
//! colon with both sides trimmed. Each key below appears once. [`parse`] then runs
//! [`Template::validate`]. [`write()`] does not validate, ends with `\n`, and uses `\n` only.
//!
//! | Key | Value |
//! |---|---|
//! | `name` | The template name, as stored |
//! | `font` | `sans`, `serif`, or `display` |
//! | `bold` | `true` or `false` |
//! | `uppercase` | `true` or `false` |
//! | `size` | Decimal `f32` |
//! | `wrap_chars` | Decimal `f32` |
//! | `color` | Eight hex digits `rrggbbaa`, either case |
//! | `emphasis_color` | Eight hex digits `rrggbbaa` |
//! | `outline` | `none`, or `width rrggbbaa` |
//! | `shadow` | `none`, or `x y blur rrggbbaa` |
//! | `position` | `top`, `middle`, or `bottom` |
//! | `align` | `left`, `center`, or `right` |
//! | `margins` | `left top right bottom`, four decimals |
//! | `line_height` | Decimal `f32` |
//! | `max_lines` | Decimal integer |
//! | `background` | `none`, or a decimal [`MediaKey`] |
//! | `dim` | Decimal `f32` |
//!
//! Floats are written with Rust's default format, which reads back as the same `f32`.

use std::error::Error;
use std::fmt;

/// A bundled face. Sans is Inter, serif is Source Serif 4, display is Montserrat. All three are
/// OFL; the app bundles the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontFamily {
    Sans,
    Serif,
    Display,
}

/// Where the text block sits between the top and bottom margins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalPosition {
    Top,
    Middle,
    Bottom,
}

/// How wrapped lines line up inside the text box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Eight-bit colour, red, green, blue, then alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub [u8; 4]);

/// A library media id, the same integer as `patmos_library::MediaId`. Core does not depend on the
/// library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaKey(pub i64);

/// Which saved template an output state paints with.
///
/// [`TemplateKey`]`(0)` is [`Template::standard`] until a saved template is resolved. The app
/// derives any other key from the template id and a revision that increases when that template
/// is saved, so two states differ when the look changes and the existing fade rules run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TemplateKey(pub u64);

/// A named look for slides.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub name: String,
    pub font: FontFamily,
    /// Weight of normal text. Markup bold uses the family's bold face either way.
    pub bold: bool,
    pub uppercase: bool,
    /// Font size before fitting, as a fraction of `min(height, width / 2)` of the output.
    /// `1/12` is step 1's `min(height / 12, width / 24)`.
    pub size: f32,
    /// Lines wrap at `min(text box width, font size × wrap_chars)`.
    pub wrap_chars: f32,
    pub color: Rgba,
    pub emphasis_color: Rgba,
    /// Outline width as a fraction of the font size, then the outline colour.
    pub outline: Option<(f32, Rgba)>,
    /// Shadow offset and blur as fractions of the font size, then the shadow colour.
    /// Offset is `[x, y]`.
    pub shadow: Option<([f32; 2], f32, Rgba)>,
    pub position: VerticalPosition,
    pub align: Align,
    /// Margins as fractions of the output: `[left, top, right, bottom]`.
    pub margins: [f32; 4],
    /// Line spacing as a multiple of the font size.
    ///
    /// [`Template::standard`] uses the bundled Inter face's measured ratio.
    pub line_height: f32,
    /// Lines per slide. Replaces [`crate::DEFAULT_MAX_LINES`] where a template applies.
    pub max_lines: usize,
    pub background: Option<MediaKey>,
    /// Dim the background under the text by this alpha. `0` is off.
    pub dim: f32,
}

/// Why [`Template::validate`] or [`parse`] rejected a template.
///
/// Each variant names the field, except [`TemplateError::Syntax`], which is a line that is not
/// `key: value` or a key this format does not use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateError {
    Name,
    Font,
    Bold,
    Uppercase,
    Size,
    WrapChars,
    Color,
    EmphasisColor,
    Outline,
    Shadow,
    Position,
    Align,
    Margins,
    LineHeight,
    MaxLines,
    Background,
    Dim,
    Syntax,
}

/// `(sTypoAscender − sTypoDescender + sTypoLineGap) / unitsPerEm` of the bundled Inter Bold.
///
/// The renderer leaves egui's line height unset for a sans template at this ratio, which is how
/// slide text is painted today.
///
/// OS/2 typo metrics, with `USE_TYPO_METRICS` set: ascender 1984, descender −494, line gap 0,
/// units per em 2048. egui 0.37 (skrifa, the same choice as FreeType) uses those metrics when
/// `TextFormat::line_height` is unset, which is how slide text is painted today. The ratio is
/// exact in `f32` (`1239 / 1024`). Rounding each metric to a multiple of 1/32, which egui does,
/// can move a rendered row by a fraction of a pixel from `font_size * line_height`.
pub const INTER_LINE_HEIGHT: f32 = 2478.0 / 2048.0;

impl Template {
    /// The built-in "Padrão": today's look.
    ///
    /// Inter Bold, white fill, yellow emphasis, black outline of width `1/24`, centred, size
    /// `1/12`, `wrap_chars` 28, `max_lines` 2, no shadow, margins 5% (the box is 90% of the width,
    /// as step 1), line height 2478/2048, dim 0, no background. Emphasis is yellow (`ffff00ff`);
    /// the spec requires a colour and leaves the built-in one open.
    ///
    /// With this template, text that fits uses the same font size, wrap width and centre as step
    /// 1's `text_layout`. That comparison is the renderer's test, at 1920×1080, 5760×1200,
    /// 1280×720 and 1080×1920.
    pub fn standard() -> Template {
        Template {
            name: "Padrão".to_owned(),
            font: FontFamily::Sans,
            bold: true,
            uppercase: false,
            size: 1.0 / 12.0,
            wrap_chars: 28.0,
            color: Rgba([255, 255, 255, 255]),
            emphasis_color: Rgba([255, 255, 0, 255]),
            outline: Some((1.0 / 24.0, Rgba([0, 0, 0, 255]))),
            shadow: None,
            position: VerticalPosition::Middle,
            align: Align::Center,
            margins: [0.05, 0.05, 0.05, 0.05],
            line_height: INTER_LINE_HEIGHT,
            max_lines: 2,
            background: None,
            dim: 0.0,
        }
    }

    /// Checks the ranges the spec allows.
    ///
    /// `name` is 1–40 characters, already trimmed, with no `\n` or `\r` (a newline would break
    /// the `key: value` line). `size` is 0.02–0.3. Outline width is 0–0.2. Shadow offset is
    /// −0.2–0.2 on each axis and blur is 0–0.5. Each margin is 0–0.4, `left + right < 0.8`, and
    /// `top + bottom < 0.8`. Line height is 0.8–2.5. `wrap_chars` is 10–200. `max_lines` is 1–12.
    /// `dim` is 0–0.9. Floats must be finite. The first failing field, in the order of the fields
    /// on [`Template`], is the error.
    pub fn validate(&self) -> Result<(), TemplateError> {
        if !name_ok(&self.name) {
            return Err(TemplateError::Name);
        }
        if !in_range(self.size, 0.02, 0.3) {
            return Err(TemplateError::Size);
        }
        if !in_range(self.wrap_chars, 10.0, 200.0) {
            return Err(TemplateError::WrapChars);
        }
        if let Some((width, _)) = self.outline
            && !in_range(width, 0.0, 0.2)
        {
            return Err(TemplateError::Outline);
        }
        if let Some((offset, blur, _)) = self.shadow
            && (!in_range(offset[0], -0.2, 0.2)
                || !in_range(offset[1], -0.2, 0.2)
                || !in_range(blur, 0.0, 0.5))
        {
            return Err(TemplateError::Shadow);
        }
        if !margins_ok(self.margins) {
            return Err(TemplateError::Margins);
        }
        if !in_range(self.line_height, 0.8, 2.5) {
            return Err(TemplateError::LineHeight);
        }
        if !(1..=12).contains(&self.max_lines) {
            return Err(TemplateError::MaxLines);
        }
        if !in_range(self.dim, 0.0, 0.9) {
            return Err(TemplateError::Dim);
        }
        Ok(())
    }
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let field = match self {
            TemplateError::Name => "name",
            TemplateError::Font => "font",
            TemplateError::Bold => "bold",
            TemplateError::Uppercase => "uppercase",
            TemplateError::Size => "size",
            TemplateError::WrapChars => "wrap_chars",
            TemplateError::Color => "color",
            TemplateError::EmphasisColor => "emphasis_color",
            TemplateError::Outline => "outline",
            TemplateError::Shadow => "shadow",
            TemplateError::Position => "position",
            TemplateError::Align => "align",
            TemplateError::Margins => "margins",
            TemplateError::LineHeight => "line_height",
            TemplateError::MaxLines => "max_lines",
            TemplateError::Background => "background",
            TemplateError::Dim => "dim",
            TemplateError::Syntax => {
                return write!(f, "template text is not key: value lines");
            }
        };
        write!(f, "template field {field}")
    }
}

impl Error for TemplateError {}

/// Writes `template` as `key: value` lines. Does not validate.
pub fn write(template: &Template) -> String {
    let mut out = String::new();
    push_line(&mut out, "name", &template.name);
    push_line(&mut out, "font", font_token(template.font));
    push_line(&mut out, "bold", bool_token(template.bold));
    push_line(&mut out, "uppercase", bool_token(template.uppercase));
    push_float(&mut out, "size", template.size);
    push_float(&mut out, "wrap_chars", template.wrap_chars);
    push_line(&mut out, "color", &rgba_token(template.color));
    push_line(
        &mut out,
        "emphasis_color",
        &rgba_token(template.emphasis_color),
    );
    push_line(&mut out, "outline", &outline_token(template.outline));
    push_line(&mut out, "shadow", &shadow_token(template.shadow));
    push_line(&mut out, "position", position_token(template.position));
    push_line(&mut out, "align", align_token(template.align));
    push_line(&mut out, "margins", &margins_token(template.margins));
    push_float(&mut out, "line_height", template.line_height);
    push_line(&mut out, "max_lines", &template.max_lines.to_string());
    push_line(
        &mut out,
        "background",
        &background_token(template.background),
    );
    push_float(&mut out, "dim", template.dim);
    out
}

/// Reads a template from [`write()`]. See the module docs for the format.
pub fn parse(text: &str) -> Result<Template, TemplateError> {
    let normalised = normalise(text);
    let mut raw = Raw::default();
    for line in normalised.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            return Err(TemplateError::Syntax);
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty()
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        {
            return Err(TemplateError::Syntax);
        }
        raw.set(key, value)?;
    }
    let template = raw.finish()?;
    template.validate()?;
    Ok(template)
}

fn name_ok(name: &str) -> bool {
    let chars = name.chars().count();
    (1..=40).contains(&chars)
        && name.trim() == name
        && !name.chars().any(|c| c == '\n' || c == '\r')
}

fn in_range(value: f32, min: f32, max: f32) -> bool {
    value.is_finite() && (min..=max).contains(&value)
}

fn margins_ok(margins: [f32; 4]) -> bool {
    margins.iter().all(|margin| in_range(*margin, 0.0, 0.4))
        && margins[0] + margins[2] < 0.8
        && margins[1] + margins[3] < 0.8
}

fn normalise(text: &str) -> String {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn push_line(out: &mut String, key: &str, value: &str) {
    out.push_str(key);
    out.push_str(": ");
    out.push_str(value);
    out.push('\n');
}

fn push_float(out: &mut String, key: &str, value: f32) {
    push_line(out, key, &value.to_string());
}

fn font_token(font: FontFamily) -> &'static str {
    match font {
        FontFamily::Sans => "sans",
        FontFamily::Serif => "serif",
        FontFamily::Display => "display",
    }
}

fn bool_token(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn position_token(position: VerticalPosition) -> &'static str {
    match position {
        VerticalPosition::Top => "top",
        VerticalPosition::Middle => "middle",
        VerticalPosition::Bottom => "bottom",
    }
}

fn align_token(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

fn rgba_token(color: Rgba) -> String {
    let [r, g, b, a] = color.0;
    format!("{r:02x}{g:02x}{b:02x}{a:02x}")
}

fn outline_token(outline: Option<(f32, Rgba)>) -> String {
    match outline {
        None => "none".to_owned(),
        Some((width, color)) => format!("{width} {}", rgba_token(color)),
    }
}

fn shadow_token(shadow: Option<([f32; 2], f32, Rgba)>) -> String {
    match shadow {
        None => "none".to_owned(),
        Some((offset, blur, color)) => {
            format!("{} {} {blur} {}", offset[0], offset[1], rgba_token(color))
        }
    }
}

fn margins_token(margins: [f32; 4]) -> String {
    format!(
        "{} {} {} {}",
        margins[0], margins[1], margins[2], margins[3]
    )
}

fn background_token(background: Option<MediaKey>) -> String {
    match background {
        None => "none".to_owned(),
        Some(MediaKey(id)) => id.to_string(),
    }
}

#[derive(Default)]
struct Raw {
    name: Option<String>,
    font: Option<String>,
    bold: Option<String>,
    uppercase: Option<String>,
    size: Option<String>,
    wrap_chars: Option<String>,
    color: Option<String>,
    emphasis_color: Option<String>,
    outline: Option<String>,
    shadow: Option<String>,
    position: Option<String>,
    align: Option<String>,
    margins: Option<String>,
    line_height: Option<String>,
    max_lines: Option<String>,
    background: Option<String>,
    dim: Option<String>,
}

impl Raw {
    fn set(&mut self, key: &str, value: &str) -> Result<(), TemplateError> {
        let slot = match key {
            "name" => &mut self.name,
            "font" => &mut self.font,
            "bold" => &mut self.bold,
            "uppercase" => &mut self.uppercase,
            "size" => &mut self.size,
            "wrap_chars" => &mut self.wrap_chars,
            "color" => &mut self.color,
            "emphasis_color" => &mut self.emphasis_color,
            "outline" => &mut self.outline,
            "shadow" => &mut self.shadow,
            "position" => &mut self.position,
            "align" => &mut self.align,
            "margins" => &mut self.margins,
            "line_height" => &mut self.line_height,
            "max_lines" => &mut self.max_lines,
            "background" => &mut self.background,
            "dim" => &mut self.dim,
            _ => return Err(TemplateError::Syntax),
        };
        if slot.is_some() {
            return Err(TemplateError::Syntax);
        }
        *slot = Some(value.to_owned());
        Ok(())
    }

    fn finish(self) -> Result<Template, TemplateError> {
        Ok(Template {
            name: self.name.ok_or(TemplateError::Name)?,
            font: parse_font(&self.font.ok_or(TemplateError::Font)?)?,
            bold: parse_bool(&self.bold.ok_or(TemplateError::Bold)?, TemplateError::Bold)?,
            uppercase: parse_bool(
                &self.uppercase.ok_or(TemplateError::Uppercase)?,
                TemplateError::Uppercase,
            )?,
            size: parse_f32(&self.size.ok_or(TemplateError::Size)?, TemplateError::Size)?,
            wrap_chars: parse_f32(
                &self.wrap_chars.ok_or(TemplateError::WrapChars)?,
                TemplateError::WrapChars,
            )?,
            color: parse_rgba(
                &self.color.ok_or(TemplateError::Color)?,
                TemplateError::Color,
            )?,
            emphasis_color: parse_rgba(
                &self.emphasis_color.ok_or(TemplateError::EmphasisColor)?,
                TemplateError::EmphasisColor,
            )?,
            outline: parse_outline(&self.outline.ok_or(TemplateError::Outline)?)?,
            shadow: parse_shadow(&self.shadow.ok_or(TemplateError::Shadow)?)?,
            position: parse_position(&self.position.ok_or(TemplateError::Position)?)?,
            align: parse_align(&self.align.ok_or(TemplateError::Align)?)?,
            margins: parse_margins(&self.margins.ok_or(TemplateError::Margins)?)?,
            line_height: parse_f32(
                &self.line_height.ok_or(TemplateError::LineHeight)?,
                TemplateError::LineHeight,
            )?,
            max_lines: parse_max_lines(&self.max_lines.ok_or(TemplateError::MaxLines)?)?,
            background: parse_background(&self.background.ok_or(TemplateError::Background)?)?,
            dim: parse_f32(&self.dim.ok_or(TemplateError::Dim)?, TemplateError::Dim)?,
        })
    }
}

fn parse_font(value: &str) -> Result<FontFamily, TemplateError> {
    match value {
        "sans" => Ok(FontFamily::Sans),
        "serif" => Ok(FontFamily::Serif),
        "display" => Ok(FontFamily::Display),
        _ => Err(TemplateError::Font),
    }
}

fn parse_bool(value: &str, error: TemplateError) -> Result<bool, TemplateError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(error),
    }
}

fn parse_f32(value: &str, error: TemplateError) -> Result<f32, TemplateError> {
    let parsed: f32 = value.parse().map_err(|_| error)?;
    if parsed.is_finite() {
        Ok(parsed)
    } else {
        Err(error)
    }
}

fn parse_rgba(value: &str, error: TemplateError) -> Result<Rgba, TemplateError> {
    if value.len() != 8 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(error);
    }
    let raw = u32::from_str_radix(value, 16).map_err(|_| error)?;
    Ok(Rgba([
        (raw >> 24) as u8,
        (raw >> 16) as u8,
        (raw >> 8) as u8,
        raw as u8,
    ]))
}

fn parse_outline(value: &str) -> Result<Option<(f32, Rgba)>, TemplateError> {
    if value == "none" {
        return Ok(None);
    }
    let mut parts = value.split_whitespace();
    let width = parse_f32(parts.next().unwrap_or(""), TemplateError::Outline)?;
    let color = parse_rgba(parts.next().unwrap_or(""), TemplateError::Outline)?;
    if parts.next().is_some() {
        return Err(TemplateError::Outline);
    }
    Ok(Some((width, color)))
}

fn parse_shadow(value: &str) -> Result<Option<([f32; 2], f32, Rgba)>, TemplateError> {
    if value == "none" {
        return Ok(None);
    }
    let mut parts = value.split_whitespace();
    let x = parse_f32(parts.next().unwrap_or(""), TemplateError::Shadow)?;
    let y = parse_f32(parts.next().unwrap_or(""), TemplateError::Shadow)?;
    let blur = parse_f32(parts.next().unwrap_or(""), TemplateError::Shadow)?;
    let color = parse_rgba(parts.next().unwrap_or(""), TemplateError::Shadow)?;
    if parts.next().is_some() {
        return Err(TemplateError::Shadow);
    }
    Ok(Some(([x, y], blur, color)))
}

fn parse_position(value: &str) -> Result<VerticalPosition, TemplateError> {
    match value {
        "top" => Ok(VerticalPosition::Top),
        "middle" => Ok(VerticalPosition::Middle),
        "bottom" => Ok(VerticalPosition::Bottom),
        _ => Err(TemplateError::Position),
    }
}

fn parse_align(value: &str) -> Result<Align, TemplateError> {
    match value {
        "left" => Ok(Align::Left),
        "center" => Ok(Align::Center),
        "right" => Ok(Align::Right),
        _ => Err(TemplateError::Align),
    }
}

fn parse_margins(value: &str) -> Result<[f32; 4], TemplateError> {
    let mut parts = value.split_whitespace();
    let margins = [
        parse_f32(parts.next().unwrap_or(""), TemplateError::Margins)?,
        parse_f32(parts.next().unwrap_or(""), TemplateError::Margins)?,
        parse_f32(parts.next().unwrap_or(""), TemplateError::Margins)?,
        parse_f32(parts.next().unwrap_or(""), TemplateError::Margins)?,
    ];
    if parts.next().is_some() {
        return Err(TemplateError::Margins);
    }
    Ok(margins)
}

fn parse_max_lines(value: &str) -> Result<usize, TemplateError> {
    value.parse().map_err(|_| TemplateError::MaxLines)
}

fn parse_background(value: &str) -> Result<Option<MediaKey>, TemplateError> {
    if value == "none" {
        return Ok(None);
    }
    let id: i64 = value.parse().map_err(|_| TemplateError::Background)?;
    Ok(Some(MediaKey(id)))
}

#[cfg(test)]
mod tests {
    use super::{
        Align, FontFamily, MediaKey, Rgba, Template, TemplateError, VerticalPosition, parse, write,
    };

    fn base() -> Template {
        Template::standard()
    }

    fn varied_shadow() -> Template {
        Template {
            name: "Lower third".to_owned(),
            font: FontFamily::Serif,
            bold: false,
            uppercase: true,
            size: 0.3,
            wrap_chars: 200.0,
            color: Rgba([10, 20, 30, 255]),
            emphasis_color: Rgba([1, 2, 3, 4]),
            outline: None,
            shadow: Some(([0.2, -0.2], 0.5, Rgba([0, 0, 0, 128]))),
            position: VerticalPosition::Top,
            align: Align::Left,
            margins: [0.0, 0.4, 0.0, 0.0],
            line_height: 2.5,
            max_lines: 12,
            background: Some(MediaKey(42)),
            dim: 0.9,
        }
    }

    fn varied_outline() -> Template {
        Template {
            name: "á".repeat(40),
            font: FontFamily::Display,
            bold: true,
            uppercase: false,
            size: 0.02,
            wrap_chars: 10.0,
            color: Rgba([255, 255, 255, 255]),
            emphasis_color: Rgba([255, 0, 0, 255]),
            outline: Some((0.0, Rgba([0, 0, 0, 255]))),
            shadow: None,
            position: VerticalPosition::Bottom,
            align: Align::Right,
            margins: [0.4, 0.0, 0.399, 0.4],
            line_height: 0.8,
            max_lines: 1,
            background: None,
            dim: 0.0,
        }
    }

    fn varied_middle() -> Template {
        Template {
            name: "Especial — noite".to_owned(),
            font: FontFamily::Sans,
            bold: false,
            uppercase: true,
            size: 0.12,
            wrap_chars: 28.5,
            color: Rgba([240, 240, 240, 255]),
            emphasis_color: Rgba([255, 214, 0, 200]),
            outline: Some((0.2, Rgba([20, 20, 20, 255]))),
            shadow: Some(([0.0, 0.05], 0.0, Rgba([0, 0, 0, 100]))),
            position: VerticalPosition::Middle,
            align: Align::Center,
            margins: [0.05, 0.1, 0.05, 0.1],
            line_height: 1.15,
            max_lines: 4,
            background: Some(MediaKey(-1)),
            dim: 0.25,
        }
    }

    #[test]
    fn standard_is_today_s_look() {
        let template = Template::standard();
        assert_eq!(template.name, "Padrão");
        assert_eq!(template.font, FontFamily::Sans);
        assert!(template.bold);
        assert!(!template.uppercase);
        assert_eq!(template.size, 1.0 / 12.0);
        assert_eq!(template.wrap_chars, 28.0);
        assert_eq!(template.color, Rgba([255, 255, 255, 255]));
        assert_eq!(template.emphasis_color, Rgba([255, 255, 0, 255]));
        assert_eq!(template.outline, Some((1.0 / 24.0, Rgba([0, 0, 0, 255]))));
        assert_eq!(template.shadow, None);
        assert_eq!(template.position, VerticalPosition::Middle);
        assert_eq!(template.align, Align::Center);
        assert_eq!(template.margins, [0.05, 0.05, 0.05, 0.05]);
        assert_eq!(template.line_height, 2478.0 / 2048.0);
        assert_eq!(template.max_lines, 2);
        assert_eq!(template.background, None);
        assert_eq!(template.dim, 0.0);
        assert!(template.validate().is_ok());
    }

    #[test]
    fn name_edges() {
        let mut template = base();
        template.name = "a".to_owned();
        assert!(template.validate().is_ok());
        template.name = "a".repeat(40);
        assert!(template.validate().is_ok());
        template.name = "á".repeat(40);
        assert!(template.validate().is_ok());
        template.name = "Padrão do culto".to_owned();
        assert!(template.validate().is_ok());

        template.name = String::new();
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = "a".repeat(41);
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = "á".repeat(41);
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = " a".to_owned();
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = "a ".to_owned();
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = " ".to_owned();
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = "a\nb".to_owned();
        assert_eq!(template.validate(), Err(TemplateError::Name));
        template.name = "a\rb".to_owned();
        assert_eq!(template.validate(), Err(TemplateError::Name));
    }

    #[test]
    fn size_edges() {
        let mut template = base();
        template.size = 0.02;
        assert!(template.validate().is_ok());
        template.size = 0.3;
        assert!(template.validate().is_ok());
        template.size = 0.02_f32.next_down();
        assert_eq!(template.validate(), Err(TemplateError::Size));
        template.size = 0.3_f32.next_up();
        assert_eq!(template.validate(), Err(TemplateError::Size));
        template.size = f32::NAN;
        assert_eq!(template.validate(), Err(TemplateError::Size));
        template.size = f32::INFINITY;
        assert_eq!(template.validate(), Err(TemplateError::Size));
        template.size = f32::NEG_INFINITY;
        assert_eq!(template.validate(), Err(TemplateError::Size));
    }

    #[test]
    fn outline_width_edges() {
        let mut template = base();
        template.outline = None;
        assert!(template.validate().is_ok());
        template.outline = Some((0.0, Rgba([0, 0, 0, 255])));
        assert!(template.validate().is_ok());
        template.outline = Some((0.2, Rgba([0, 0, 0, 255])));
        assert!(template.validate().is_ok());
        template.outline = Some((0.0_f32.next_down(), Rgba([0, 0, 0, 255])));
        assert_eq!(template.validate(), Err(TemplateError::Outline));
        template.outline = Some((0.2_f32.next_up(), Rgba([0, 0, 0, 255])));
        assert_eq!(template.validate(), Err(TemplateError::Outline));
        template.outline = Some((f32::NAN, Rgba([0, 0, 0, 255])));
        assert_eq!(template.validate(), Err(TemplateError::Outline));
    }

    #[test]
    fn shadow_edges() {
        let mut template = base();
        template.shadow = None;
        assert!(template.validate().is_ok());
        let color = Rgba([0, 0, 0, 255]);
        for offset in [-0.2_f32, 0.0, 0.2] {
            template.shadow = Some(([offset, 0.0], 0.0, color));
            assert!(template.validate().is_ok(), "x {offset}");
            template.shadow = Some(([0.0, offset], 0.0, color));
            assert!(template.validate().is_ok(), "y {offset}");
        }
        template.shadow = Some(([0.0, 0.0], 0.0, color));
        assert!(template.validate().is_ok());
        template.shadow = Some(([0.0, 0.0], 0.5, color));
        assert!(template.validate().is_ok());

        template.shadow = Some(([(-0.2_f32).next_down(), 0.0], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.2_f32.next_up(), 0.0], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, (-0.2_f32).next_down()], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, 0.2_f32.next_up()], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, 0.0], 0.0_f32.next_down(), color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, 0.0], 0.5_f32.next_up(), color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([f32::NAN, 0.0], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, f32::INFINITY], 0.0, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
        template.shadow = Some(([0.0, 0.0], f32::NAN, color));
        assert_eq!(template.validate(), Err(TemplateError::Shadow));
    }

    #[test]
    fn margin_edges() {
        let mut template = base();
        template.margins = [0.0, 0.0, 0.0, 0.0];
        assert!(template.validate().is_ok());
        template.margins = [0.4, 0.0, 0.0, 0.0];
        assert!(template.validate().is_ok());
        template.margins = [0.0, 0.4, 0.0, 0.0];
        assert!(template.validate().is_ok());
        template.margins = [0.0, 0.0, 0.4, 0.0];
        assert!(template.validate().is_ok());
        template.margins = [0.0, 0.0, 0.0, 0.4];
        assert!(template.validate().is_ok());
        template.margins = [0.4, 0.4, 0.399, 0.399];
        assert!(template.validate().is_ok());

        template.margins = [0.0_f32.next_down(), 0.0, 0.0, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.0_f32.next_down(), 0.0, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.0, 0.0_f32.next_down(), 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.0, 0.0, 0.0_f32.next_down()];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.4_f32.next_up(), 0.0, 0.0, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.4_f32.next_up(), 0.0, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.0, 0.4_f32.next_up(), 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.0, 0.0, 0.4_f32.next_up()];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.4, 0.0, 0.4, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [0.0, 0.4, 0.0, 0.4];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
        template.margins = [f32::NAN, 0.0, 0.0, 0.0];
        assert_eq!(template.validate(), Err(TemplateError::Margins));
    }

    #[test]
    fn line_height_edges() {
        let mut template = base();
        template.line_height = 0.8;
        assert!(template.validate().is_ok());
        template.line_height = 2.5;
        assert!(template.validate().is_ok());
        template.line_height = 0.8_f32.next_down();
        assert_eq!(template.validate(), Err(TemplateError::LineHeight));
        template.line_height = 2.5_f32.next_up();
        assert_eq!(template.validate(), Err(TemplateError::LineHeight));
        template.line_height = f32::NAN;
        assert_eq!(template.validate(), Err(TemplateError::LineHeight));
    }

    #[test]
    fn wrap_chars_edges() {
        let mut template = base();
        template.wrap_chars = 10.0;
        assert!(template.validate().is_ok());
        template.wrap_chars = 200.0;
        assert!(template.validate().is_ok());
        template.wrap_chars = 10.0_f32.next_down();
        assert_eq!(template.validate(), Err(TemplateError::WrapChars));
        template.wrap_chars = 200.0_f32.next_up();
        assert_eq!(template.validate(), Err(TemplateError::WrapChars));
        template.wrap_chars = f32::INFINITY;
        assert_eq!(template.validate(), Err(TemplateError::WrapChars));
    }

    #[test]
    fn max_lines_edges() {
        let mut template = base();
        template.max_lines = 1;
        assert!(template.validate().is_ok());
        template.max_lines = 12;
        assert!(template.validate().is_ok());
        template.max_lines = 0;
        assert_eq!(template.validate(), Err(TemplateError::MaxLines));
        template.max_lines = 13;
        assert_eq!(template.validate(), Err(TemplateError::MaxLines));
    }

    #[test]
    fn dim_edges() {
        let mut template = base();
        template.dim = 0.0;
        assert!(template.validate().is_ok());
        template.dim = 0.9;
        assert!(template.validate().is_ok());
        template.dim = 0.0_f32.next_down();
        assert_eq!(template.validate(), Err(TemplateError::Dim));
        template.dim = 0.9_f32.next_up();
        assert_eq!(template.validate(), Err(TemplateError::Dim));
        template.dim = f32::NAN;
        assert_eq!(template.validate(), Err(TemplateError::Dim));
    }

    #[test]
    fn parse_of_write_round_trips_standard_and_three_varied_templates() {
        for template in [
            Template::standard(),
            varied_shadow(),
            varied_outline(),
            varied_middle(),
        ] {
            assert!(template.validate().is_ok(), "{}", template.name);
            assert_eq!(parse(&write(&template)).unwrap(), template);
        }
    }

    #[test]
    fn standard_is_written_as_these_key_value_lines() {
        let text = "\
name: Padrão
font: sans
bold: true
uppercase: false
size: 0.083333336
wrap_chars: 28
color: ffffffff
emphasis_color: ffff00ff
outline: 0.041666668 000000ff
shadow: none
position: middle
align: center
margins: 0.05 0.05 0.05 0.05
line_height: 1.2099609
max_lines: 2
background: none
dim: 0
";
        assert_eq!(write(&Template::standard()), text);
        assert_eq!(parse(text).unwrap(), Template::standard());
    }

    #[test]
    fn parse_accepts_a_bom_crlf_blank_lines_and_any_key_order() {
        let text = "\u{FEFF}dim: 0\r\n\r\nbackground: none\rmax_lines: 2\nline_height: 1.2099609\nmargins: 0.05 0.05 0.05 0.05\nalign: center\nposition: middle\nshadow: none\noutline: 0.041666668 000000FF\nemphasis_color: FFFF00FF\ncolor: ffffffff\nwrap_chars: 28\nsize: 0.083333336\nuppercase: false\nbold: true\nfont: sans\nname: Padrão\n";
        assert_eq!(parse(text).unwrap(), Template::standard());
    }

    #[test]
    fn parse_rejects_a_broken_line_a_duplicate_and_an_unknown_key() {
        let text = write(&Template::standard());
        assert_eq!(parse("not a line\n").unwrap_err(), TemplateError::Syntax);
        assert_eq!(
            parse(&format!("{text}name: Outro\n")).unwrap_err(),
            TemplateError::Syntax
        );
        assert_eq!(
            parse(&format!("{text}extra: 1\n")).unwrap_err(),
            TemplateError::Syntax
        );
        assert_eq!(parse("").unwrap_err(), TemplateError::Name);
        assert_eq!(
            parse(&text.replacen("color: ffffffff", "color: zz", 1)).unwrap_err(),
            TemplateError::Color
        );
        assert_eq!(
            parse(&text.replacen("size: 0.083333336", "size: 0.5", 1)).unwrap_err(),
            TemplateError::Size
        );
    }
}
