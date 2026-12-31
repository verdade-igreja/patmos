//! The song editor sheet: a new song, a new version of a song, or the text of one
//! version. Left: the song fields, the pasted lyrics with the format bar and the slide rule.
//! Right: the slides that result, read only, with the song graph.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. What is valid, what a save
//! writes and what is kept across a restart are the application's.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_core::{Song, Step};
use patmos_kit::ThemeExt;

use super::centre::{self, SongCard};
use super::{EDITOR_PICK_ROWS, SLIDE_HEAD_H, SLIDE_MINI_MIN_H, SLIDE_STROKE};
use crate::i18n::Tr;
use patmos_kit::{self, Button, Confirm, Field, Metrics, TextArea, TextInput, Width, size};

const EDITOR_CARDS_TWO_COLUMNS_W: f32 = 560.0;
const EDITOR_LEFT_SHARE: f32 = 0.48;
const EDITOR_TEXT_MIN_H: f32 = 96.0;
const EDITOR_GRAPH_MAX_H: f32 = 170.0;
const EDITOR_PICK_TWO_COLUMNS_W: f32 = 400.0;
const EDITOR_TITLE_SHARE: f32 = 0.55;
const EDITOR_MAX_LINES: usize = 6;

/// What the sheet edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    NewSong,
    NewVersion,
    Edit,
}

/// A song the new version can be made for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SongChoice {
    pub title: String,
    pub artist: String,
}

/// One slide that results from the text and the rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Slide {
    pub heading: String,
    pub text: String,
    pub note: bool,
}

pub(crate) struct State<'a> {
    /// The sheet's title.
    pub title: &'a str,
    pub mode: Mode,
    pub name: &'a str,
    pub artist: &'a str,
    pub version: &'a str,
    /// What the version name box says while empty.
    pub version_hint: &'a str,
    pub text: &'a str,
    /// Lines per slide, `0` for a whole paragraph.
    pub lines: usize,
    /// The song's title and artist can be typed (a new song, or its first version).
    pub header_editable: bool,
    /// A new version asks which song: the list, and the one chosen.
    pub songs: Option<&'a [SongChoice]>,
    pub picked: Option<usize>,
    pub slides: &'a [Slide],
    pub graph: Option<(&'a Song, &'a [Step])>,
    /// Why Save is off, worded.
    pub problem: Option<&'a str>,
    pub can_save: bool,
    /// The discard question is open.
    pub confirm_discard: bool,
    /// Take the keyboard focus in the first box now.
    pub focus_first: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Name(String),
    Artist(String),
    Version(String),
    Text(String),
    /// A lines-per-slide button: `0` is "Por parágrafo".
    Lines(usize),
    PickSong(usize),
    Save,
    DiscardYes,
    DiscardNo,
    /// The first box took the focus asked for.
    FocusTaken,
}

/// A control the sheet drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Name,
    Artist,
    Version,
    Text,
    Paragraph,
    ByLines,
    Lines(usize),
    Song(usize),
    Save,
    Yes,
    No,
    Graph,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Lines per slide that "Por linhas" starts on: the core's default rule.
fn default_lines() -> usize {
    match patmos_core::SlideRule::default() {
        patmos_core::SlideRule::Lines(lines) => lines,
        patmos_core::SlideRule::Paragraph => EDITOR_MAX_LINES,
    }
}

/// The id of the lyrics box, so the application can find its cursor.
pub(crate) fn text_id() -> egui::Id {
    egui::Id::NULL.with("song-editor-text")
}

/// Draws the sheet in `rect`, the body of the wide floating sheet.
pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut sheet = Sheet {
        ui,
        metrics,
        tr,
        state,
        out: &mut out,
    };
    sheet.run(rect);
    out
}

/// What one captioned box says and does.
struct FieldSpec<'a> {
    control: Control,
    caption: &'a str,
    text: &'a str,
    hint: &'a str,
    enabled: bool,
    focus: bool,
}

struct Sheet<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
}

impl Sheet<'_> {
    fn label(&mut self, rect: Rect, text: &str) {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("song-editor-label", text));
        patmos_kit::section_header(&mut child, metrics, "header", text);
    }

    fn button(&mut self, control: Control, rect: Rect, button: Button<'_>) -> bool {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("song-editor-button", control));
        let response = button.width(Width::Fill).show(&mut child, metrics, control);
        self.out.controls.push((control, rect));
        response.intent.is_some()
    }

    /// A captioned one-line box filling `rect`. Returns the text when it was typed in.
    fn field(&mut self, rect: Rect, spec: FieldSpec<'_>) -> Option<String> {
        let FieldSpec {
            control,
            caption,
            text,
            hint,
            enabled,
            focus,
        } = spec;
        let metrics = self.metrics;
        let mut typed = text.to_owned();
        let mut child = patmos_kit::place(self.ui, rect, ("song-editor-field", control));
        let field = Field {
            label: caption,
            ..Field::default()
        };
        let shown = field.show(
            &mut child,
            metrics,
            control,
            rect.width() / metrics.scale,
            patmos_kit::size::CONTROL,
            |ui, control_rect, invalid| {
                patmos_kit::edit_in(
                    ui,
                    metrics,
                    control_rect,
                    TextInput {
                        text: &mut typed,
                        hint,
                        enabled,
                        on: false,
                        width: control_rect.width() / metrics.scale,
                        password: false,
                        number: false,
                        focus,
                        select_all: false,
                        invalid,
                    },
                )
            },
        );
        self.out.controls.push((control, shown.control));
        (shown.inner.intent == Some(patmos_kit::TextIntent::Changed)).then_some(typed)
    }

    fn run(&mut self, area: Rect) {
        let state = self.state;
        if state.confirm_discard {
            self.confirm();
            return;
        }
        // Ctrl/Cmd+S saves, only when the song is valid.
        let shortcut = self
            .ui
            .input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        if shortcut && state.can_save {
            self.out.intents.push(Intent::Save);
        }
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let gap = self.metrics.px(patmos_kit::space::SM);
        let footer = Rect::from_min_size(
            Pos2::new(area.left(), area.bottom() - h),
            Vec2::new(area.width(), h),
        );
        let columns = Rect::from_min_max(
            area.min,
            Pos2::new(area.right(), (footer.top() - gap).max(area.top())),
        );
        let column_gap = self.metrics.px(patmos_kit::space::LG);
        let left_w = (columns.width() * EDITOR_LEFT_SHARE).min(columns.width());
        let left = Rect::from_min_size(columns.min, Vec2::new(left_w, columns.height()));
        let right = Rect::from_min_max(
            Pos2::new(
                (left.right() + column_gap).min(columns.right()),
                columns.top(),
            ),
            columns.max,
        );
        self.left(left);
        self.right(right);
        self.footer(footer);
    }

    // The left side -------------------------------------------------------------------------

    fn left(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let gap = self.metrics.px(patmos_kit::space::SM);
        let h = metrics.px(patmos_kit::size::CONTROL);
        let label_h = metrics.px(size::CAPTION_H);
        let field_h = metrics.px(Field::default().height(patmos_kit::size::CONTROL));
        let mut y = rect.top();
        let band = |height: f32, y: &mut f32| {
            let band =
                Rect::from_min_size(Pos2::new(rect.left(), *y), Vec2::new(rect.width(), height));
            *y += height + gap;
            band
        };

        // Title and artist, side by side, each with its caption.
        let row = band(field_h, &mut y);
        let rest = (row.width() - gap).max(0.0);
        let title_w = rest * EDITOR_TITLE_SHARE;
        let artist_w = rest - title_w;
        let cell = |from: Rect, left: f32, width: f32| {
            Rect::from_min_size(Pos2::new(left, from.top()), Vec2::new(width, from.height()))
        };
        let title_x = rect.left();
        let artist_x = title_x + title_w + gap;
        let song_label = if state.mode == Mode::NewVersion {
            self.tr.t("song-editor-of")
        } else {
            self.tr.t("song-title")
        };
        let editable = state.header_editable;
        let title_hint = if state.mode == Mode::NewVersion && state.picked.is_none() {
            self.tr.t("song-editor-pick-hint")
        } else {
            String::new()
        };
        if let Some(text) = self.field(
            cell(row, title_x, title_w),
            FieldSpec {
                control: Control::Name,
                caption: &song_label,
                text: state.name,
                hint: &title_hint,
                enabled: editable,
                focus: state.focus_first && editable,
            },
        ) {
            self.out.intents.push(Intent::Name(text));
        }
        if state.focus_first && editable {
            self.out.intents.push(Intent::FocusTaken);
        }
        let caption = self.tr.t("song-artist");
        if let Some(text) = self.field(
            cell(row, artist_x, artist_w),
            FieldSpec {
                control: Control::Artist,
                caption: &caption,
                text: state.artist,
                hint: "",
                enabled: editable,
                focus: false,
            },
        ) {
            self.out.intents.push(Intent::Artist(text));
        }

        // A new version of a song picked from the list.
        if let Some(songs) = state.songs {
            let rows = EDITOR_PICK_ROWS as f32;
            let list_h = rows * h + (rows - 1.0) * metrics.px(patmos_kit::space::XS);
            let list = band(list_h, &mut y);
            self.song_list(list, songs);
        }

        // The version name.
        let row = band(field_h, &mut y);
        let caption = self.tr.t("song-version-name");
        if let Some(text) = self.field(
            row,
            FieldSpec {
                control: Control::Version,
                caption: &caption,
                text: state.version,
                hint: state.version_hint,
                enabled: true,
                focus: false,
            },
        ) {
            self.out.intents.push(Intent::Version(text));
        }

        // From the bottom up: the rule, then the lyrics take what is left.
        let lines_open = state.lines > 0;
        let rule_rows = if lines_open { 2.0 } else { 1.0 };
        let rule_h = rule_rows * h + (rule_rows - 1.0) * metrics.px(patmos_kit::space::XS);
        let rule = Rect::from_min_size(
            Pos2::new(rect.left(), (rect.bottom() - rule_h).max(y)),
            Vec2::new(rect.width(), rule_h),
        );
        let rule_caption = Rect::from_min_size(
            Pos2::new(rect.left(), rule.top() - gap - label_h),
            Vec2::new(rect.width(), label_h),
        );
        let lyrics_bottom = (rule_caption.top() - gap).max(y);
        let lyrics_caption = band(label_h, &mut y);
        self.label(lyrics_caption, &self.tr.t("song-lyrics-original"));
        let min_h = metrics.px(EDITOR_TEXT_MIN_H);
        let lyrics = Rect::from_min_max(
            Pos2::new(rect.left(), y),
            Pos2::new(rect.right(), lyrics_bottom.max(y + min_h)),
        );
        self.lyrics(lyrics);
        self.label(rule_caption, &self.tr.t("song-editor-split"));
        self.rule(rule);
    }

    fn song_list(&mut self, rect: Rect, songs: &[SongChoice]) {
        let metrics = self.metrics;
        let labels: Vec<String> = songs
            .iter()
            .map(|song| {
                if song.artist.is_empty() {
                    song.title.clone()
                } else {
                    format!("{} - {}", song.title, song.artist)
                }
            })
            .collect();
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let width = rect.width() - self.metrics.px(patmos_kit::space::SM) * 2.0;
        // A wide list is two columns, so the first six songs show without scrolling.
        let columns = if rect.width() >= metrics.px(EDITOR_PICK_TWO_COLUMNS_W) {
            2
        } else {
            1
        };
        let mut child = patmos_kit::place(self.ui, rect, "song-editor-songs");
        let mut choice = None;
        let mut grid_rect = rect;
        patmos_kit::scroll_y(&mut child, "song-editor-songs-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let response = patmos_kit::choice_list(
                ui,
                metrics,
                "song-editor-songs-grid",
                patmos_kit::ChoiceGrid {
                    labels: &refs,
                    selected: self.state.picked,
                    columns,
                    enabled: true,
                    item_enabled: &[],
                    width: width / metrics.scale,
                },
            );
            grid_rect = response.rect;
            if let Some(patmos_kit::ChoiceIntent::Choose(index)) = response.intent {
                choice = Some(index);
            }
        });
        let gap = metrics.px(patmos_kit::space::XS);
        let cell_w = (grid_rect.width() - gap * (columns - 1) as f32) / columns as f32;
        for index in 0..songs.len() {
            let (column, row) = (index % columns, index / columns);
            let cell = Rect::from_min_size(
                Pos2::new(
                    grid_rect.left() + column as f32 * (cell_w + gap),
                    grid_rect.top() + row as f32 * (metrics.px(patmos_kit::size::CONTROL) + gap),
                ),
                Vec2::new(cell_w, metrics.px(patmos_kit::size::CONTROL)),
            );
            if cell.intersects(rect) {
                self.out
                    .controls
                    .push((Control::Song(index), cell.intersect(rect)));
            }
        }
        if let Some(index) = choice {
            self.out.intents.push(Intent::PickSong(index));
        }
    }

    fn lyrics(&mut self, rect: Rect) {
        let metrics = self.metrics;
        let id = text_id();
        let bar_h = metrics.px(patmos_kit::size::CONTROL);
        let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), bar_h));
        let area = Rect::from_min_max(
            Pos2::new(
                rect.left(),
                (bar.bottom() + metrics.px(patmos_kit::space::SM)).min(rect.bottom()),
            ),
            rect.max,
        );
        let mut text = self.state.text.to_owned();
        let mut changed = false;
        // The format bar, and Ctrl/Cmd+B, I and E while the box has the focus (K16).
        let mut bar_ui = patmos_kit::place(self.ui, bar, "song-editor-format");
        if let Some(kind) = super::super::format_bar::requested(
            &mut bar_ui,
            metrics,
            self.tr,
            id,
            patmos_kit::Size::Md,
        ) {
            super::super::format_bar::apply(&bar_ui, &mut text, id, kind);
            changed = true;
        }
        let hint = self.tr.t("song-paste-hint");
        let mut child = patmos_kit::place(self.ui, area, "song-editor-lyrics");
        // The box scrolls long lyrics inside itself; it never grows.
        let response = patmos_kit::area_with_id(
            &mut child,
            metrics,
            area,
            Some(id),
            TextArea {
                text: &mut text,
                hint: &hint,
                enabled: true,
                min_rows: 4,
                focus: changed,
                invalid: false,
                muted_line: None,
                tags: &[],
                found: patmos_kit::Found::default(),
            },
        );
        self.out.controls.push((Control::Text, area));
        if response.intent == Some(patmos_kit::TextIntent::Changed) || changed {
            self.out.intents.push(Intent::Text(text));
        }
    }

    /// "Por parágrafo" and "Por linhas", and under them 1 to 6 when "Por linhas" is chosen: two
    /// joined pick-one rows.
    fn rule(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let h = metrics.px(patmos_kit::size::CONTROL);
        let gap = metrics.px(patmos_kit::space::XS);
        let by_paragraph = self.tr.t("song-editor-by-paragraph");
        let by_lines = self.tr.t("song-editor-by-lines");
        let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
        let picked = self.joined(
            top,
            "song-editor-rule",
            &[by_paragraph.as_str(), by_lines.as_str()],
            Some(usize::from(state.lines > 0)),
            &[Control::Paragraph, Control::ByLines],
        );
        match picked {
            Some(0) => self.out.intents.push(Intent::Lines(0)),
            Some(_) if state.lines == 0 => self.out.intents.push(Intent::Lines(default_lines())),
            _ => {}
        }
        if state.lines == 0 {
            return;
        }
        let numbers: Vec<String> = (1..=EDITOR_MAX_LINES).map(|n| n.to_string()).collect();
        let labels: Vec<&str> = numbers.iter().map(String::as_str).collect();
        let controls: Vec<Control> = (1..=EDITOR_MAX_LINES).map(Control::Lines).collect();
        let row = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + h + gap),
            Vec2::new(rect.width(), h),
        );
        if let Some(index) = self.joined(
            row,
            "song-editor-lines",
            &labels,
            state.lines.checked_sub(1),
            &controls,
        ) {
            self.out.intents.push(Intent::Lines(index + 1));
        }
    }

    /// One joined pick-one row in `rect`; each cell is reported as its control.
    fn joined(
        &mut self,
        rect: Rect,
        id: &str,
        labels: &[&str],
        selected: Option<usize>,
        controls: &[Control],
    ) -> Option<usize> {
        let metrics = self.metrics;
        let cell_w = rect.width() / labels.len().max(1) as f32;
        for (index, control) in controls.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + index as f32 * cell_w, rect.top()),
                Vec2::new(cell_w, rect.height()),
            );
            self.out.controls.push((*control, cell));
        }
        let mut child = patmos_kit::place(self.ui, rect, id);
        let response = patmos_kit::choice_grid(
            &mut child,
            metrics,
            id,
            patmos_kit::ChoiceGrid {
                labels,
                selected,
                columns: labels.len().max(1),
                enabled: true,
                item_enabled: &[],
                width: rect.width() / metrics.scale,
            },
        );
        response
            .intent
            .map(|patmos_kit::ChoiceIntent::Choose(index)| index)
    }

    // The right side ------------------------------------------------------------------------

    fn right(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let gap = self.metrics.px(patmos_kit::space::SM);
        let label_h = metrics.px(size::CAPTION_H);
        let caption = Rect::from_min_size(rect.min, Vec2::new(rect.width(), label_h));
        let text = format!(
            "{} · {}",
            self.tr.t("song-editor-slides"),
            self.tr
                .t_count("song-editor-slides-count", state.slides.len())
        );
        self.label(caption, &text);
        let mut y = caption.bottom() + gap;
        if let Some((song, arrangement)) = state.graph {
            let graph = centre::graph::graph_of(song, arrangement);
            if !graph.nodes.is_empty() {
                let wanted = centre::graph::layout(&graph, metrics).height;
                let height = wanted.min(metrics.px(EDITOR_GRAPH_MAX_H));
                let band = Rect::from_min_size(
                    Pos2::new(rect.left(), y),
                    Vec2::new(rect.width(), height.min((rect.bottom() - y).max(0.0))),
                );
                let mut child = patmos_kit::place(self.ui, band, "song-editor-graph");
                let _ = centre::graph::show(
                    &mut child,
                    metrics,
                    &graph,
                    centre::graph::Where::default(),
                    "song-editor-graph-scroll",
                );
                self.out.controls.push((Control::Graph, band));
                y = band.bottom() + gap;
            }
        }
        let list = Rect::from_min_max(Pos2::new(rect.left(), y.min(rect.bottom())), rect.max);
        self.cards(list);
    }

    fn cards(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let pad = metrics.px(patmos_kit::space::XS);
        let gap = metrics.px(patmos_kit::space::XXS);
        if state.slides.is_empty() {
            patmos_kit::paint_text(
                self.ui,
                rect,
                &self.tr.t("song-editor-no-slides"),
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                self.ui.theme().text.muted,
                Align2::LEFT_TOP,
            );
            return;
        }
        let mut child = patmos_kit::place(self.ui, rect, "song-editor-cards");
        patmos_kit::scroll_y(&mut child, "song-editor-cards-scroll", |ui| {
            // A wide column lays the cards in two columns, left to right then down.
            let columns = if ui.available_width() >= metrics.px(EDITOR_CARDS_TWO_COLUMNS_W) {
                2
            } else {
                1
            };
            ui.spacing_mut().item_spacing.x = metrics.px(patmos_kit::space::SM);
            ui.columns(columns, |cols| {
                for (column, ui) in cols.iter_mut().enumerate() {
                    ui.spacing_mut().item_spacing =
                        Vec2::new(0.0, metrics.px(patmos_kit::space::XXS));
                    for index in (column..state.slides.len()).step_by(columns) {
                        let slide = &state.slides[index];
                        let card = SongCard {
                            heading: slide.heading.clone(),
                            text: slide.text.clone(),
                            note: slide.note,
                            timing: None,
                            next: false,
                            live: false,
                            waiting: false,
                        };
                        let width = ui.available_width();
                        let galley = ui.painter().layout_job(centre::lyric_job(
                            &card,
                            ui.theme().text.primary,
                            ui.theme().emphasis,
                            (width - pad * 2.0).max(1.0),
                            metrics,
                        ));
                        let head_h = metrics.px(SLIDE_HEAD_H);
                        let height = (pad + head_h + gap + galley.size().y + pad)
                            .max(metrics.px(SLIDE_MINI_MIN_H));
                        let (cell, _) =
                            ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
                        if !ui.is_rect_visible(cell) {
                            continue;
                        }
                        let radius = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
                        ui.painter().rect(
                            cell,
                            radius,
                            ui.theme().surface.card,
                            Stroke::new(metrics.px(SLIDE_STROKE) * 0.5, ui.theme().border.subtle),
                            StrokeKind::Inside,
                        );
                        let head = Rect::from_min_size(
                            Pos2::new(cell.left() + pad, cell.top() + pad),
                            Vec2::new(cell.width() - pad * 2.0, head_h),
                        );
                        patmos_kit::paint_text(
                            ui,
                            head,
                            &format!("{}. {}", index + 1, card.heading),
                            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
                            ui.theme().text.step,
                            Align2::LEFT_CENTER,
                        );
                        ui.painter().galley(
                            Pos2::new(cell.left() + pad, head.bottom() + gap),
                            galley,
                            ui.theme().text.primary,
                        );
                    }
                }
            });
        });
    }

    // The footer ----------------------------------------------------------------------------

    fn footer(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let button_w = metrics.px(patmos_kit::BUTTON_W);
        let save = Rect::from_min_size(
            Pos2::new(rect.right() - button_w, rect.top()),
            Vec2::new(button_w, rect.height()),
        );
        if let Some(problem) = state.problem {
            let text = Rect::from_min_max(
                rect.min,
                Pos2::new(
                    (save.left() - self.metrics.px(patmos_kit::space::SM)).max(rect.left()),
                    rect.bottom(),
                ),
            );
            patmos_kit::paint_text(
                self.ui,
                text,
                problem,
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                self.ui.theme().black_text,
                Align2::LEFT_CENTER,
            );
        }
        let label = self.tr.t(match state.mode {
            Mode::NewSong => "song-editor-save-song",
            Mode::NewVersion => "song-editor-save-version",
            Mode::Edit => "song-editor-save-edit",
        });
        if self.button(
            Control::Save,
            save,
            Button::new(&label)
                .purpose(Purpose::Save)
                .enabled(state.can_save),
        ) {
            self.out.intents.push(Intent::Save);
        }
    }

    /// The discard question over the whole window: Esc keeps editing, the button discards.
    fn confirm(&mut self) {
        let tr = self.tr;
        let title = tr.t("song-editor-discard-title");
        let body = tr.t("song-editor-discard-body");
        let yes = tr.t("discard-confirm");
        let no = tr.t("template-keep-editing");
        let ctx = self.ui.ctx().clone();
        let response = patmos_kit::confirm(
            &ctx,
            self.metrics,
            "song-editor-confirm-dialog",
            Confirm {
                title: &title,
                body: &body,
                confirm_label: &yes,
                cancel_label: &no,
                danger: false,
            },
        );
        self.out.controls.push((Control::Yes, response.confirm));
        self.out.controls.push((Control::No, response.cancel));
        match response.intent {
            Some(patmos_kit::ConfirmIntent::Confirm) => self.out.intents.push(Intent::DiscardYes),
            Some(patmos_kit::ConfirmIntent::Cancel) => self.out.intents.push(Intent::DiscardNo),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        size: Vec2,
        scale: f32,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(80.0, 80.0), size);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, Metrics::new(scale), tr, state));
            },
        )
        .drop_without_applying_deltas();
        (out.expect("a frame"), rect)
    }

    fn slides() -> Vec<Slide> {
        (1..=8)
            .map(|n| Slide {
                heading: format!("Seção {n}"),
                text: "Linha um\n**Linha dois**".to_owned(),
                note: n == 3,
            })
            .collect()
    }

    fn song() -> Song {
        Song::from_pasted("T", "a\n\nb\n\na")
    }

    struct Data {
        slides: Vec<Slide>,
        song: Song,
        songs: Vec<SongChoice>,
    }

    fn data() -> Data {
        Data {
            slides: slides(),
            song: song(),
            songs: (1..=6)
                .map(|n| SongChoice {
                    title: format!("Música {n}"),
                    artist: "Banda".to_owned(),
                })
                .collect(),
        }
    }

    fn state<'a>(data: &'a Data, mode: Mode, lines: usize, confirm: bool) -> State<'a> {
        State {
            title: "Nova música",
            mode,
            name: "Grande é o Senhor",
            artist: "Banda",
            version: "Acústica",
            version_hint: "Original",
            text: "Linha um\nLinha dois\n\nRefrão",
            lines,
            header_editable: mode != Mode::NewVersion,
            songs: (mode == Mode::NewVersion).then_some(data.songs.as_slice()),
            picked: Some(1),
            slides: &data.slides,
            graph: Some((&data.song, data.song.arrangement.as_slice())),
            problem: Some("Dê um título à música."),
            can_save: true,
            confirm_discard: confirm,
            focus_first: false,
        }
    }

    fn pointer(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, state, size, 1.0, Vec::new());
        let (first, _) = render(&ctx, &tr, state, size, 1.0, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            pointer(pos, true),
            pointer(pos, false),
        ];
        render(&ctx, &tr, state, size, 1.0, events).0.intents
    }

    #[test]
    fn the_controls_sit_inside_the_sheet_and_do_not_overlap_in_both_languages() {
        let data = data();
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for (size, scale) in [
                (Vec2::new(1104.0, 580.0), 1.0),
                (Vec2::new(1104.0, 628.0), 1.0),
                (Vec2::new(828.0, 435.0), 0.75),
            ] {
                for mode in [Mode::NewSong, Mode::NewVersion, Mode::Edit] {
                    for lines in [0, 2] {
                        let state = state(&data, mode, lines, false);
                        let ctx = fresh();
                        let _ = render(&ctx, &tr, &state, size, scale, Vec::new());
                        let (out, rect) = render(&ctx, &tr, &state, size, scale, Vec::new());
                        let flat: Vec<&(Control, Rect)> = out
                            .controls
                            .iter()
                            .filter(|(control, _)| !matches!(control, Control::Song(_)))
                            .collect();
                        for (control, placed) in &flat {
                            assert!(
                                rect.expand(0.5).contains_rect(*placed),
                                "{language} {mode:?} {size:?} {control:?} {placed:?}"
                            );
                        }
                        for (index, (a, ra)) in flat.iter().enumerate() {
                            for (b, rb) in flat.iter().skip(index + 1) {
                                assert!(
                                    !ra.shrink(0.5).intersects(rb.shrink(0.5)),
                                    "{language} {mode:?} {size:?} {a:?} {ra:?} overlaps {b:?} {rb:?}"
                                );
                            }
                        }
                        let drawn =
                            |control| out.controls.iter().any(|(found, _)| *found == control);
                        assert!(drawn(Control::Save) && drawn(Control::Text));
                        assert!(drawn(Control::Name) && drawn(Control::Artist));
                        assert_eq!(drawn(Control::Lines(6)), lines > 0);
                        assert_eq!(drawn(Control::Song(0)), mode == Mode::NewVersion);
                    }
                }
            }
        }
    }

    #[test]
    fn the_editor_has_no_tom_control() {
        let data = data();
        let state = state(&data, Mode::Edit, 2, false);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let (out, _) = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let name = out
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Name)
            .expect("title")
            .1;
        let artist = out
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Artist)
            .expect("artist")
            .1;
        assert!(name.right() < artist.left());
        // Title and artist share the first row; nothing sits to the artist's right.
        let left_w = size.x * EDITOR_LEFT_SHARE;
        assert!(
            (artist.right() - (80.0 + left_w)).abs() < 2.0,
            "artist ends at the left column: {artist:?}"
        );
        for language in ["pt-BR", "en"] {
            let caption = Tr::new(language).t("song-key");
            assert_eq!(caption, "song-key", "{language} still has a Tom caption");
        }
    }

    #[test]
    fn the_rule_buttons_ask_for_a_whole_paragraph_or_one_to_six_lines() {
        let data = data();
        let by_lines = state(&data, Mode::NewSong, 2, false);
        assert_eq!(click(&by_lines, Control::Paragraph), vec![Intent::Lines(0)]);
        assert_eq!(click(&by_lines, Control::Lines(5)), vec![Intent::Lines(5)]);
        assert_eq!(click(&by_lines, Control::Lines(1)), vec![Intent::Lines(1)]);
        let paragraph = state(&data, Mode::NewSong, 0, false);
        assert_eq!(
            click(&paragraph, Control::ByLines),
            vec![Intent::Lines(default_lines())]
        );
    }

    #[test]
    fn save_and_the_song_list_ask_for_their_intents() {
        let data = data();
        let song = state(&data, Mode::NewVersion, 2, false);
        assert_eq!(click(&song, Control::Save), vec![Intent::Save]);
        assert_eq!(click(&song, Control::Song(2)), vec![Intent::PickSong(2)]);
    }

    #[test]
    fn save_is_off_until_the_song_is_valid() {
        let data = data();
        let mut off = state(&data, Mode::NewSong, 2, false);
        off.can_save = false;
        assert!(click(&off, Control::Save).is_empty());
    }

    #[test]
    fn the_discard_question_replaces_the_sheet_and_answers_both_ways() {
        let data = data();
        let asking = state(&data, Mode::NewSong, 2, true);
        assert_eq!(click(&asking, Control::Yes), vec![Intent::DiscardYes]);
        assert_eq!(click(&asking, Control::No), vec![Intent::DiscardNo]);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, &asking, size, 1.0, Vec::new());
        let (out, _) = render(&ctx, &tr, &asking, size, 1.0, Vec::new());
        assert!(!out.controls.iter().any(|(c, _)| *c == Control::Save));
    }

    #[test]
    fn the_cards_and_the_graph_are_drawn_read_only() {
        let data = data();
        let state = state(&data, Mode::NewSong, 2, false);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let (out, rect) = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let graph = out
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Graph)
            .expect("the graph is drawn")
            .1;
        let text = out
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Text)
            .expect("the lyrics are drawn")
            .1;
        assert!(
            graph.left() > text.right(),
            "the graph is on the right side"
        );
        assert!(graph.right() <= rect.right() + 0.5);
        // Clicking a card or the graph asks for nothing.
        for point in [
            graph.center(),
            Pos2::new(graph.center().x, graph.bottom() + 40.0),
        ] {
            let events = vec![
                egui::Event::PointerMoved(point),
                pointer(point, true),
                pointer(point, false),
            ];
            assert!(
                render(&ctx, &tr, &state, size, 1.0, events)
                    .0
                    .intents
                    .is_empty()
            );
        }
    }

    #[test]
    fn typing_in_the_boxes_comes_back_as_intents() {
        let data = data();
        let state = state(&data, Mode::NewSong, 2, false);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let size = Vec2::new(1104.0, 580.0);
        let _ = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let (first, _) = render(&ctx, &tr, &state, size, 1.0, Vec::new());
        let name = first
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Name)
            .expect("name")
            .1
            .center();
        let _ = render(
            &ctx,
            &tr,
            &state,
            size,
            1.0,
            vec![
                egui::Event::PointerMoved(name),
                pointer(name, true),
                pointer(name, false),
            ],
        );
        let (typed, _) = render(
            &ctx,
            &tr,
            &state,
            size,
            1.0,
            vec![egui::Event::Text("!".to_owned())],
        );
        assert!(
            typed
                .intents
                .iter()
                .any(|intent| matches!(intent, Intent::Name(text) if text.contains('!')))
        );
    }

    #[test]
    fn the_song_editor_does_not_scroll_at_1280_by_680_or_at_the_smallest_scale_in_both_languages() {
        use super::super::shell::{Slot, body_of};
        let data = data();
        for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let (rect, metrics) = body_of(size, Slot::SheetWide);
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                for mode in [Mode::NewSong, Mode::NewVersion, Mode::Edit] {
                    let state = state(&data, mode, 2, false);
                    let ctx = fresh();
                    let mut over = f32::MIN;
                    for _ in 0..2 {
                        patmos_kit::scroll_probe_reset(&ctx);
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                ..Default::default()
                            },
                            |ui| {
                                let _ = body(ui, rect, metrics, &tr, &state);
                            },
                        )
                        .drop_without_applying_deltas();
                        over = patmos_kit::scroll_overflow(&ctx);
                    }
                    assert!(
                        over <= 0.5,
                        "{language} {mode:?} {size:?}: overflows by {over}"
                    );
                }
            }
        }
    }
}
