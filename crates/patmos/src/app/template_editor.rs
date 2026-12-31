//! The Modelos editor: a thumbnail list, grouped form and a live preview.
//!
//! The preview paints the draft on every frame, including while a slider is dragged. Salvar
//! writes the library and stays disabled until the draft differs from what is stored. Esc,
//! Cancelar, the backdrop and the close button ask before discarding a dirty draft. The built-in
//! row can be edited and renamed; Excluir stays disabled.
//!
//! Enabling shadow on a template that has none starts at offset `(0.04, 0.06)`, blur `0.12` and
//! black at alpha 180. Enabling outline starts at width `1/24` and black, the same as Padrão.
//! `wrap_chars` is on the form with the other text fields.

use eframe::egui;
use patmos_core::{
    BackgroundKey, MediaKey, Rgba, Template, TemplateError, base_font_size, spans, wrap_width,
};
use patmos_kit::ThemeExt;
use patmos_library::{LibraryError, MediaId, TemplateId};

use crate::background::media_background_key;
use crate::i18n::Tr;
use crate::operator;
use crate::output;

use super::library_notice;

pub(in crate::app) mod text_models;

/// `Template::standard` size is `1/12`. A readout of 100% is that size.
const STANDARD_SIZE: f32 = 1.0 / 12.0;

/// Outline used when a template with none turns the outline on.
const DEFAULT_OUTLINE_WIDTH: f32 = 1.0 / 24.0;

const DEFAULT_OUTLINE_COLOR: Rgba = Rgba([0, 0, 0, 255]);

/// Drop shadow used when a template with none turns the shadow on.
const DEFAULT_SHADOW_OFFSET: [f32; 2] = [0.04, 0.06];

const DEFAULT_SHADOW_BLUR: f32 = 0.12;

const DEFAULT_SHADOW_COLOR: Rgba = Rgba([0, 0, 0, 180]);

/// The three above, as a template holds them.
#[cfg(feature = "design")]
pub(in crate::app) const DEFAULT_SHADOW: ([f32; 2], f32, Rgba) = (
    DEFAULT_SHADOW_OFFSET,
    DEFAULT_SHADOW_BLUR,
    DEFAULT_SHADOW_COLOR,
);

/// One saved template in the list. `builtin` is the row delete must refuse.
struct TemplateRow {
    id: TemplateId,
    builtin: bool,
    template: Template,
    /// How many songs use it as their text model.
    songs: usize,
}

/// One step of Ctrl+Z: the draft and the values the outline and the shadow keep while off.
struct Snap {
    draft: Template,
    outline: (f32, Rgba),
    shadow: ([f32; 2], f32, Rgba),
}

/// What the form is editing. `New` is not in the library until Salvar.
#[derive(Clone, Copy)]
enum Selection {
    Saved(TemplateId),
    New,
}

/// Where a dirty draft would go if the operator confirms the discard.
enum TemplateLeave {
    Close,
    Select(TemplateId),
    Duplicate,
    /// The yellow button of the text models sheet: a copy of the look on screen.
    CopyLook,
}

/// Which control a [`TemplateError`] belongs under.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    Font,
    Bold,
    Uppercase,
    Size,
    Wrap,
    Color,
    Emphasis,
    Outline,
    Shadow,
    Position,
    Align,
    Margins,
    LineHeight,
    MaxLines,
    Background,
    Dim,
}

enum PreviewBg {
    Black,
    Image(MediaId),
}

pub(in crate::app) struct TemplateEditor {
    rows: Vec<TemplateRow>,
    selection: Selection,
    draft: Template,
    outline_width: f32,
    outline_color: Rgba,
    shadow_offset: [f32; 2],
    shadow_blur: f32,
    shadow_color: Rgba,
    /// `template::write` of the stored look. Empty while the draft is new.
    stored: String,
    focus_name: bool,
    /// Long sample text, so fitting is visible. Short is the default.
    long_sample: bool,
    leave: Option<TemplateLeave>,
    confirm_delete: bool,
    /// The open group of the inspector.
    group: Option<super::view::ModelGroup>,
    /// What Ctrl+Z gives back, the last change on top.
    undo: Vec<Snap>,
    /// When the last step of `undo` was taken, so a drag joins it.
    undo_at: Option<f64>,
    /// A change waits to be written since this time.
    dirty_since: Option<f64>,
    /// "Mudar só quando eu terminar": forgotten with the page.
    hold: bool,
}

impl TemplateEditor {
    fn blank() -> Self {
        Self {
            rows: Vec::new(),
            selection: Selection::New,
            draft: Template::standard(),
            outline_width: DEFAULT_OUTLINE_WIDTH,
            outline_color: DEFAULT_OUTLINE_COLOR,
            shadow_offset: DEFAULT_SHADOW_OFFSET,
            shadow_blur: DEFAULT_SHADOW_BLUR,
            shadow_color: DEFAULT_SHADOW_COLOR,
            stored: String::new(),
            focus_name: false,
            long_sample: false,
            leave: None,
            confirm_delete: false,
            group: Some(super::view::ModelGroup::Text),
            undo: Vec::new(),
            undo_at: None,
            dirty_since: None,
            hold: false,
        }
    }

    /// Keeps the draft for Ctrl+Z before a change, unless the last change was a moment ago.
    fn remember(&mut self, now: f64, join: f64, depth: usize) {
        let joined = self.undo_at.is_some_and(|at| now - at <= join);
        self.undo_at = Some(now);
        if joined && !self.undo.is_empty() {
            return;
        }
        self.undo.push(Snap {
            draft: self.draft.clone(),
            outline: (self.outline_width, self.outline_color),
            shadow: (self.shadow_offset, self.shadow_blur, self.shadow_color),
        });
        if self.undo.len() > depth {
            self.undo.remove(0);
        }
    }

    /// Gives the last change back. Returns whether there was one.
    fn undo_last(&mut self) -> bool {
        let Some(snap) = self.undo.pop() else {
            return false;
        };
        self.draft = snap.draft;
        (self.outline_width, self.outline_color) = snap.outline;
        (self.shadow_offset, self.shadow_blur, self.shadow_color) = snap.shadow;
        self.undo_at = None;
        true
    }

    fn adopt(&mut self, template: Template, selection: Selection) {
        match template.outline {
            Some((width, color)) => {
                self.outline_width = width;
                self.outline_color = color;
            }
            None => {
                self.outline_width = DEFAULT_OUTLINE_WIDTH;
                self.outline_color = DEFAULT_OUTLINE_COLOR;
            }
        }
        match template.shadow {
            Some((offset, blur, color)) => {
                self.shadow_offset = offset;
                self.shadow_blur = blur;
                self.shadow_color = color;
            }
            None => {
                self.shadow_offset = DEFAULT_SHADOW_OFFSET;
                self.shadow_blur = DEFAULT_SHADOW_BLUR;
                self.shadow_color = DEFAULT_SHADOW_COLOR;
            }
        }
        self.stored = match selection {
            Selection::New => String::new(),
            Selection::Saved(_) => patmos_core::template::write(&template),
        };
        self.draft = template;
        self.selection = selection;
        self.focus_name = false;
        self.leave = None;
        self.confirm_delete = false;
    }

    fn load_saved(&mut self, id: TemplateId) {
        let Some(template) = self
            .rows
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.template.clone())
        else {
            return;
        };
        self.adopt(template, Selection::Saved(id));
    }

    fn start_new(&mut self, base: &str) {
        let mut template = Template::standard();
        template.name = unused_name(|name| self.row_named(name), base, false);
        self.adopt(template, Selection::New);
        self.focus_name = true;
    }

    fn start_duplicate(&mut self) {
        let source = match self.selection {
            Selection::Saved(id) => self
                .rows
                .iter()
                .find(|row| row.id == id)
                .map(|row| row.template.clone())
                .unwrap_or_else(|| self.draft.clone()),
            Selection::New => self.draft.clone(),
        };
        let mut template = source;
        template.name = unused_name(|name| self.row_named(name), &template.name, true);
        self.adopt(template, Selection::New);
        self.focus_name = true;
    }

    /// A new draft that starts as the look on screen, named from `base`.
    fn start_copy(&mut self, base: &str) {
        let mut template = self.draft.clone();
        template.name = unused_name(|name| self.row_named(name), base, false);
        self.adopt(template, Selection::New);
        self.focus_name = true;
    }

    fn row_named(&self, name: &str) -> bool {
        self.rows.iter().any(|row| row.template.name == name)
    }

    fn is_dirty(&self) -> bool {
        match self.selection {
            Selection::New => true,
            Selection::Saved(_) => patmos_core::template::write(&self.draft) != self.stored,
        }
    }

    fn name_taken(&self) -> bool {
        self.rows.iter().any(|row| {
            row.template.name == self.draft.name
                && !matches!(self.selection, Selection::Saved(id) if id == row.id)
        })
    }

    fn can_save(&self) -> bool {
        self.is_dirty() && self.draft.validate().is_ok() && !self.name_taken()
    }

    fn selected_builtin(&self) -> bool {
        let Selection::Saved(id) = self.selection else {
            return false;
        };
        self.rows.iter().any(|row| row.id == id && row.builtin)
    }

    fn delete_enabled(&self) -> bool {
        matches!(self.selection, Selection::Saved(_)) && !self.selected_builtin()
    }

    fn listed_name(&self) -> String {
        match self.selection {
            Selection::Saved(id) => self
                .rows
                .iter()
                .find(|row| row.id == id)
                .map(|row| row.template.name.clone())
                .unwrap_or_else(|| self.draft.name.clone()),
            Selection::New => self.draft.name.clone(),
        }
    }
}

impl super::PatmosApp {
    /// Picture the open sheet is previewing, so the background worker decodes it.
    ///
    /// The draft's own image or video wins. A video is its thumbnail. The event's picture is next.
    pub(in crate::app) fn template_preview_image(&self) -> Option<MediaId> {
        let editor = self.text_models.as_ref()?;
        self.preview_image(&editor.draft)
    }

    fn editor_rows(&self) -> Result<Vec<TemplateRow>, LibraryError> {
        let templates = super::lock_library(&self.library).templates()?;
        let mut rows = Vec::with_capacity(templates.len());
        for (id, template) in templates {
            let library = super::lock_library(&self.library);
            rows.push(TemplateRow {
                builtin: library.template_is_builtin(id)?,
                songs: library.template_song_count(id)?,
                id,
                template,
            });
        }
        Ok(rows)
    }

    fn refresh_rows(&mut self, editor: &mut TemplateEditor) -> Result<(), LibraryError> {
        editor.rows = self.editor_rows()?;
        Ok(())
    }

    /// `true` when the leave was Close.
    fn apply_leave(&mut self, editor: &mut TemplateEditor) -> bool {
        let Some(leave) = editor.leave.take() else {
            return false;
        };
        match leave {
            TemplateLeave::Close => true,
            TemplateLeave::Select(id) => {
                editor.load_saved(id);
                false
            }
            TemplateLeave::Duplicate => {
                editor.start_duplicate();
                false
            }
            TemplateLeave::CopyLook => {
                let base = self.tr.t("template-new-name");
                editor.start_copy(&base);
                false
            }
        }
    }

    fn save_editor(&mut self, editor: &mut TemplateEditor) {
        if !editor.can_save() {
            return;
        }
        let draft = editor.draft.clone();
        let id = match editor.selection {
            Selection::New => {
                let added = super::lock_library(&self.library).add_template(&draft);
                match added {
                    Ok(id) => id,
                    Err(err) => {
                        self.save_failed(editor, err);
                        return;
                    }
                }
            }
            Selection::Saved(id) => {
                let updated = super::lock_library(&self.library).update_template(id, &draft);
                match updated {
                    Ok(()) => id,
                    Err(err) => {
                        self.save_failed(editor, err);
                        return;
                    }
                }
            }
        };
        editor.selection = Selection::Saved(id);
        editor.stored = patmos_core::template::write(&editor.draft);
        // What was written is one step: the next change is a new one for Ctrl+Z.
        editor.undo_at = None;
        if let Err(err) = self.reload_templates() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        if let Err(err) = self.refresh_rows(editor) {
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        editor.load_saved(id);
    }

    fn save_failed(&mut self, editor: &mut TemplateEditor, err: LibraryError) {
        if matches!(err, LibraryError::Duplicate(_)) {
            if let Err(reload) = self.refresh_rows(editor) {
                self.notice.problem(library_notice(&self.tr, &reload));
            }
            return;
        }
        self.notice.problem(library_notice(&self.tr, &err));
    }

    fn delete_selected(&mut self, editor: &mut TemplateEditor) {
        editor.confirm_delete = false;
        let Selection::Saved(id) = editor.selection else {
            return;
        };
        if editor.selected_builtin() {
            return;
        }
        let index = editor.rows.iter().position(|row| row.id == id).unwrap_or(0);
        self.remember_run();
        let deleted = super::lock_library(&self.library).delete_template(id);
        if let Err(err) = deleted {
            self.forget_run();
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        if let Err(err) = self.reload_templates() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        if let Err(err) = self.refresh_rows(editor) {
            self.notice.problem(library_notice(&self.tr, &err));
            return;
        }
        let next = editor
            .rows
            .get(index)
            .or_else(|| editor.rows.last())
            .map(|row| row.id);
        if let Some(next) = next {
            editor.load_saved(next);
        } else {
            let base = self.tr.t("template-new-name");
            editor.start_new(&base);
            editor.focus_name = false;
        }
    }

    /// Template picture, else the current event's picture, else black.
    /// A video uses the same slot as an image; the preview draws its thumbnail.
    fn resolved_preview(&self, template: &Template) -> PreviewBg {
        if let Some(background) = self.known_background(template.background) {
            return background;
        }
        if let Some(id) = self.event_background
            && let Some(background) = self.known_background(Some(MediaKey(id.0)))
        {
            return background;
        }
        PreviewBg::Black
    }

    fn preview_image(&self, template: &Template) -> Option<MediaId> {
        match self.resolved_preview(template) {
            PreviewBg::Image(id) => Some(id),
            PreviewBg::Black => None,
        }
    }

    fn known_background(&self, key: Option<MediaKey>) -> Option<PreviewBg> {
        let id = media_id(key)?;
        self.media
            .iter()
            .any(|media| media.id == id)
            .then_some(PreviewBg::Image(id))
    }

    fn preview_texture(&self, background: PreviewBg) -> Option<&egui::TextureHandle> {
        let image = match background {
            PreviewBg::Image(id) => self.full_or_thumb(id),
            PreviewBg::Black => None,
        };
        image.or_else(|| self.texture(BackgroundKey::BUILT_IN))
    }

    fn full_or_thumb(&self, id: MediaId) -> Option<&egui::TextureHandle> {
        self.texture(media_background_key(id))
            .or_else(|| self.thumb_textures.get(&id))
    }
}

/// How a raw template number is shown and typed back.
#[derive(Clone, Copy)]
pub(in crate::app) enum ValueKind {
    /// Percent of the standard size, so `1/12` reads as 100%.
    Size,
    /// `0.05` reads as 5%.
    Percent,
    /// A fraction of the font size: `0.04` reads as 4% of the font.
    OfFont,
    /// `1.15` reads as `1,15×` in pt-BR.
    LineHeight,
    /// Characters per line, or lines per slide.
    Integer,
    /// `0.4` reads as 40%, and the range stops at 90%.
    Dim,
}

impl ValueKind {
    pub(in crate::app) fn speed(self) -> f64 {
        match self {
            Self::Size => 1.0 / 1200.0,
            Self::Percent | Self::OfFont | Self::Dim | Self::LineHeight => 0.01,
            Self::Integer => 1.0,
        }
    }
}

pub(in crate::app) fn format_value(tr: &Tr, kind: ValueKind, raw: f64) -> String {
    match kind {
        ValueKind::Size => tr.t_args(
            "template-value-percent",
            &[("n", size_percent(raw as f32).to_string())],
        ),
        ValueKind::Percent | ValueKind::Dim => tr.t_args(
            "template-value-percent",
            &[("n", (raw * 100.0).round().to_string())],
        ),
        ValueKind::OfFont => tr.t_args(
            "template-value-of-font",
            &[("n", (raw * 100.0).round().to_string())],
        ),
        ValueKind::LineHeight => tr.t_args("template-value-line", &[("n", tr.places(raw, 2))]),
        ValueKind::Integer => raw.round().to_string(),
    }
}

fn size_percent(size: f32) -> i64 {
    (f64::from(size) / f64::from(STANDARD_SIZE) * 100.0).round() as i64
}

pub(in crate::app) fn parse_value(kind: ValueKind, text: &str) -> Option<f64> {
    let number = parse_number(text)?;
    Some(match kind {
        ValueKind::Size => number / 100.0 * f64::from(STANDARD_SIZE),
        ValueKind::Percent | ValueKind::OfFont | ValueKind::Dim => number / 100.0,
        ValueKind::LineHeight | ValueKind::Integer => number,
    })
}

fn parse_number(text: &str) -> Option<f64> {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '0'..='9' | '.' | '+' => out.push(c),
            ',' => out.push('.'),
            '-' | '−' => out.push('-'),
            _ => {}
        }
    }
    if out.is_empty() || out == "-" || out == "." || out == "-." {
        return None;
    }
    out.parse().ok()
}

fn long_sample(tr: &Tr, max_lines: usize) -> String {
    let lines = [
        tr.t("template-sample-line-1"),
        tr.t("template-sample-line-2"),
        tr.t("template-sample-line-3"),
        tr.t("template-sample-line-4"),
    ];
    let count = max_lines.clamp(1, 12);
    (0..count)
        .map(|index| lines[index % lines.len()].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn sample_words(tr: &Tr) -> Vec<String> {
    let lines = [
        tr.t("template-sample-line-1"),
        tr.t("template-sample-line-2"),
        tr.t("template-sample-line-3"),
        tr.t("template-sample-line-4"),
    ];
    let mut words = Vec::new();
    for line in lines {
        words.extend(line.split_whitespace().map(str::to_owned));
    }
    words
}

/// Lines that fill `max_lines` at the preview's wrap width. A line stops before the next word
/// would pass `fits`, so a short last word is not left alone on the following line.
fn pack_words(words: &[String], max_lines: usize, fits: impl Fn(&str) -> bool) -> String {
    let count = max_lines.clamp(1, 12);
    if words.is_empty() {
        return String::new();
    }
    let mut lines = Vec::with_capacity(count);
    let mut index = 0usize;
    for _ in 0..count {
        let mut line: Vec<String> = Vec::new();
        loop {
            let word = &words[index % words.len()];
            let mut trial = line.clone();
            trial.push(word.clone());
            let text = trial.join(" ");
            let alone = line.is_empty();
            if alone || fits(&text) {
                line.push(word.clone());
                index += 1;
                if (alone && !fits(&text)) || line.len() >= 24 {
                    break;
                }
            } else {
                break;
            }
        }
        lines.push(line);
    }
    balance_last_line(&mut lines, &fits);
    lines
        .into_iter()
        .map(|line| line.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Pulls a word down when the last line would be a one-word widow and both lines still fit.
fn balance_last_line(lines: &mut [Vec<String>], fits: &impl Fn(&str) -> bool) {
    if lines.len() < 2 {
        return;
    }
    let last = lines.len() - 1;
    let prev = last - 1;
    while lines[last].len() < 2 && lines[prev].len() >= 3 {
        let Some(word) = lines[prev].last().cloned() else {
            break;
        };
        let mut trial_prev = lines[prev].clone();
        trial_prev.pop();
        let mut trial_last = lines[last].clone();
        trial_last.insert(0, word);
        if !fits(&trial_prev.join(" ")) || !fits(&trial_last.join(" ")) {
            break;
        }
        lines[prev] = trial_prev;
        lines[last] = trial_last;
    }
}

pub(in crate::app) fn fitted_long_sample(
    ui: &egui::Ui,
    tr: &Tr,
    template: &Template,
    preview: egui::Vec2,
) -> String {
    let words = sample_words(tr);
    let count = template.max_lines.clamp(1, 12);
    if words.is_empty() || preview.x < 8.0 || preview.y < 8.0 {
        return long_sample(tr, count);
    }
    let output = [
        preview.x.round().max(1.0) as u32,
        preview.y.round().max(1.0) as u32,
    ];
    let mut font_size = base_font_size(template, output);
    let mut text = pack_words(&words, count, |line| {
        line_px(ui, template, line, font_size) <= wrap_width(template, output, font_size) + 0.5
    });
    let fitted = output::slide_font_size(ui.painter(), &text, template, output);
    if fitted.is_finite() && fitted > 0.0 && (fitted - font_size).abs() > 0.5 {
        font_size = fitted;
        text = pack_words(&words, count, |line| {
            line_px(ui, template, line, font_size) <= wrap_width(template, output, font_size) + 0.5
        });
    }
    if text.is_empty() {
        long_sample(tr, count)
    } else {
        text
    }
}

fn line_px(ui: &egui::Ui, template: &Template, text: &str, font_size: f32) -> f32 {
    if font_size <= 0.0 || !font_size.is_finite() {
        return f32::INFINITY;
    }
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let runs = spans(text);
    if runs.is_empty() {
        return 0.0;
    }
    for span in runs {
        let content = if template.uppercase {
            span.text.to_uppercase()
        } else {
            span.text
        };
        job.append(
            &content,
            0.0,
            egui::text::TextFormat {
                font_id: operator::slide_font(template.font, template.bold || span.bold, font_size),
                italics: span.italic,
                color: ui.theme().text.primary,
                ..Default::default()
            },
        );
    }
    ui.painter().layout_job(job).size().x
}

#[allow(clippy::too_many_arguments)]
pub(in crate::app) fn paint_slide_preview(
    ui: &egui::Ui,
    rect: egui::Rect,
    text: &str,
    template: &Template,
    texture: Option<&egui::TextureHandle>,
    encaixe: patmos_core::Encaixe,
    image_px: [u32; 2],
    frame_px: [u32; 2],
    radius: u8,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, radius, egui::Color32::BLACK);
    if let Some(texture) = texture {
        output::paint_placed(&painter, rect, frame_px, image_px, encaixe, texture, 1.0);
    }
    output::paint_slide(&painter, rect, text, template, 1.0);
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(1.0, ui.theme().border.control),
        egui::StrokeKind::Inside,
    );
}

fn name_message(editor: &TemplateEditor, tr: &Tr) -> Option<String> {
    if matches!(editor.draft.validate(), Err(TemplateError::Name)) {
        return Some(tr.t("template-error-name"));
    }
    if editor.name_taken() {
        return Some(tr.t_args(
            "template-error-duplicate",
            &[("name", editor.draft.name.clone())],
        ));
    }
    None
}

fn template_problem(error: TemplateError) -> (Field, &'static str) {
    match error {
        TemplateError::Name => (Field::Name, "template-error-name"),
        TemplateError::Font => (Field::Font, "template-error-font"),
        TemplateError::Bold => (Field::Bold, "template-error-bold"),
        TemplateError::Uppercase => (Field::Uppercase, "template-error-uppercase"),
        TemplateError::Size => (Field::Size, "template-error-size"),
        TemplateError::WrapChars => (Field::Wrap, "template-error-wrap"),
        TemplateError::Color => (Field::Color, "template-error-color"),
        TemplateError::EmphasisColor => (Field::Emphasis, "template-error-emphasis"),
        TemplateError::Outline => (Field::Outline, "template-error-outline"),
        TemplateError::Shadow => (Field::Shadow, "template-error-shadow"),
        TemplateError::Position => (Field::Position, "template-error-position"),
        TemplateError::Align => (Field::Align, "template-error-align"),
        TemplateError::Margins => (Field::Margins, "template-error-margins"),
        TemplateError::LineHeight => (Field::LineHeight, "template-error-line-height"),
        TemplateError::MaxLines => (Field::MaxLines, "template-error-max-lines"),
        TemplateError::Background => (Field::Background, "template-error-background"),
        TemplateError::Dim => (Field::Dim, "template-error-dim"),
        TemplateError::Syntax => (Field::Name, "template-error-syntax"),
    }
}

pub(in crate::app) fn output_aspect(output_size: Option<[u32; 2]>) -> f32 {
    match output_size {
        Some([width, height]) if width > 0 && height > 0 => width as f32 / height as f32,
        _ => 16.0 / 9.0,
    }
}

pub(in crate::app) fn fit_aspect(bounds: egui::Vec2, aspect: f32) -> egui::Vec2 {
    if bounds.x <= 0.0 || bounds.y <= 0.0 || !aspect.is_finite() || aspect <= 0.0 {
        return egui::Vec2::ZERO;
    }
    let height_at_full_width = bounds.x / aspect;
    if height_at_full_width <= bounds.y {
        egui::vec2(bounds.x, height_at_full_width)
    } else {
        egui::vec2(bounds.y * aspect, bounds.y)
    }
}

pub(in crate::app) fn to_color32(color: Rgba) -> egui::Color32 {
    let [red, green, blue, alpha] = color.0;
    patmos_kit::color_from_rgba([red, green, blue, alpha])
}

pub(in crate::app) fn from_color32(color: egui::Color32) -> Rgba {
    Rgba(color.to_srgba_unmultiplied())
}

fn media_id(key: Option<MediaKey>) -> Option<MediaId> {
    key.map(|MediaKey(raw)| MediaId(raw))
}

fn unused_name(taken: impl Fn(&str) -> bool, base: &str, always_number: bool) -> String {
    let mut stem: String = base.trim().chars().take(40).collect();
    if stem.is_empty() {
        stem = "Template".to_owned();
    }
    if !always_number && !taken(&stem) {
        return stem;
    }
    for n in 2..10_000 {
        let suffix = format!(" {n}");
        let room = 40usize.saturating_sub(suffix.chars().count());
        let head: String = stem.chars().take(room).collect();
        let candidate = format!("{head}{suffix}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    stem
}

#[cfg(test)]
mod tests {
    use patmos_core::plain;

    use super::{ValueKind, long_sample, pack_words, parse_value, sample_words, size_percent};
    use crate::i18n::Tr;

    #[test]
    fn standard_size_reads_as_one_hundred_percent() {
        let standard = 1.0_f32 / 12.0;
        assert_eq!(size_percent(standard), 100);
        let raw = parse_value(ValueKind::Size, "100%").unwrap();
        assert!((raw - f64::from(standard)).abs() < 1e-5);
        assert!((parse_value(ValueKind::Percent, "5%").unwrap() - 0.05).abs() < 1e-9);
        assert!((parse_value(ValueKind::OfFont, "−4% da fonte").unwrap() - -0.04).abs() < 1e-9);
        assert!((parse_value(ValueKind::LineHeight, "1,15×").unwrap() - 1.15).abs() < 1e-9);
        assert_eq!(parse_value(ValueKind::Dim, "90%"), Some(0.9));
    }

    #[test]
    fn long_sample_is_max_lines_of_about_forty_characters() {
        for tr in [Tr::new("pt-BR"), Tr::new("en")] {
            let text = long_sample(&tr, 5);
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.len(), 5);
            for line in lines {
                let count = plain(line).chars().count();
                assert!((32..=48).contains(&count), "{line} is {count} characters");
            }
        }
    }

    #[test]
    fn packed_long_sample_fills_each_line_without_a_one_word_widow() {
        for tr in [Tr::new("pt-BR"), Tr::new("en")] {
            let words = sample_words(&tr);
            let text = pack_words(&words, 4, |line| plain(line).chars().count() <= 28);
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.len(), 4);
            for line in lines {
                let words = plain(line).split_whitespace().count();
                assert!(words >= 2, "{line} is a one-word widow");
                assert!(
                    plain(line).chars().count() <= 28 || words == 1,
                    "{line} is wider than the wrap"
                );
            }
        }
    }
}
