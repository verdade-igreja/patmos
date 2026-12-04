//! The song editor sheet: a new song, a new version of a song, or the text of one
//! version. Left: the song fields, the pasted lyrics with the format bar and the slide rule.
//! Right: the slides that result, read only, with the song graph.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. What is valid, what a save
//! writes and what is kept across a restart are the application's.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_core::{Song, Step};

use super::centre::{self, SongCard};
use crate::i18n::Tr;
use crate::kit::{self, ButtonRole, Metrics, RoleButton, RoleIntent};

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
    pub key: &'a str,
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
    Key(String),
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
    Key,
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
        patmos_core::SlideRule::Paragraph => kit::EDITOR_MAX_LINES,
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

struct Sheet<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
}

impl Sheet<'_> {
    fn gap(&self) -> f32 {
        self.metrics.px(kit::GAP)
    }

    fn at(&mut self, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Ui {
        let mut child = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(rect);
        child
    }

    fn label(&self, rect: Rect, text: &str) {
        kit::paint_text(
            self.ui,
            rect,
            text,
            kit::semibold(self.metrics.px(kit::FONT_SMALL)),
            kit::MUTED,
            Align2::LEFT_CENTER,
        );
    }

    fn button(
        &mut self,
        control: Control,
        rect: Rect,
        label: &str,
        role: ButtonRole,
        enabled: bool,
    ) -> bool {
        let metrics = self.metrics;
        let mut child = self.at(rect, ("song-editor-button", control));
        let response = kit::role_button(
            &mut child,
            metrics,
            control,
            RoleButton {
                label,
                role,
                enabled,
                width: rect.width() / metrics.scale,
            },
        );
        self.out.controls.push((control, rect));
        response.intent == Some(RoleIntent::Press)
    }

    /// A one-line box. Returns the text when it was typed in.
    fn field(
        &mut self,
        control: Control,
        rect: Rect,
        text: &str,
        hint: &str,
        enabled: bool,
        focus: bool,
    ) -> Option<String> {
        let metrics = self.metrics;
        let mut typed = text.to_owned();
        let radius = CornerRadius::same(metrics.radius(kit::RADIUS));
        self.ui.painter().rect(
            rect,
            radius,
            kit::CONTROL,
            Stroke::new(1.0, kit::CONTROL_BORDER),
            StrokeKind::Inside,
        );
        let mut child = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("song-editor-field", control))
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.set_clip_rect(rect);
        let edit = child.add_enabled(
            enabled,
            egui::TextEdit::singleline(&mut typed)
                .id(egui::Id::NULL.with(("song-editor-field", control)))
                .hint_text(hint)
                .desired_width(rect.width())
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::symmetric(8, 0))
                .font(kit::regular(metrics.px(kit::FONT_BODY)))
                .text_color(if enabled { kit::TEXT } else { kit::DIM }),
        );
        self.out.controls.push((control, rect));
        if focus {
            edit.request_focus();
        }
        edit.changed().then_some(typed)
    }

    fn run(&mut self, area: Rect) {
        let state = self.state;
        if state.confirm_discard {
            self.confirm(area);
            return;
        }
        // Ctrl/Cmd+S saves, only when the song is valid.
        let shortcut = self
            .ui
            .input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        if shortcut && state.can_save {
            self.out.intents.push(Intent::Save);
        }
        let h = self.metrics.px(kit::COMMAND_H);
        let gap = self.gap();
        let footer = Rect::from_min_size(
            Pos2::new(area.left(), area.bottom() - h),
            Vec2::new(area.width(), h),
        );
        let columns = Rect::from_min_max(
            area.min,
            Pos2::new(area.right(), (footer.top() - gap).max(area.top())),
        );
        let column_gap = self.metrics.px(kit::EDITOR_COLUMN_GAP);
        let left_w = (columns.width() * kit::EDITOR_LEFT_SHARE).min(columns.width());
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
        let gap = self.gap();
        let h = metrics.px(kit::COMMAND_H);
        let label_h = metrics.px(kit::EDITOR_LABEL_H);
        let mut y = rect.top();
        let band = |height: f32, y: &mut f32| {
            let band =
                Rect::from_min_size(Pos2::new(rect.left(), *y), Vec2::new(rect.width(), height));
            *y += height + gap;
            band
        };

        // Title, artist and key, side by side.
        let labels = band(label_h, &mut y);
        let row = band(h, &mut y);
        let key_w = metrics
            .px(kit::EDITOR_KEY_W)
            .min(row.width() * kit::EDITOR_KEY_SHARE);
        let rest = (row.width() - key_w - 2.0 * gap).max(0.0);
        let title_w = rest * kit::EDITOR_TITLE_SHARE;
        let artist_w = rest - title_w;
        let cell = |from: Rect, left: f32, width: f32| {
            Rect::from_min_size(Pos2::new(left, from.top()), Vec2::new(width, from.height()))
        };
        let title_x = rect.left();
        let artist_x = title_x + title_w + gap;
        let key_x = artist_x + artist_w + gap;
        let song_label = if state.mode == Mode::NewVersion {
            self.tr.t("song-editor-of")
        } else {
            self.tr.t("song-title")
        };
        self.label(cell(labels, title_x, title_w), &song_label);
        self.label(cell(labels, artist_x, artist_w), &self.tr.t("song-artist"));
        self.label(cell(labels, key_x, key_w), &self.tr.t("song-key"));
        let editable = state.header_editable;
        let title_hint = if state.mode == Mode::NewVersion && state.picked.is_none() {
            self.tr.t("song-editor-pick-hint")
        } else {
            String::new()
        };
        if let Some(text) = self.field(
            Control::Name,
            cell(row, title_x, title_w),
            state.name,
            &title_hint,
            editable,
            state.focus_first && editable,
        ) {
            self.out.intents.push(Intent::Name(text));
        }
        if state.focus_first && editable {
            self.out.intents.push(Intent::FocusTaken);
        }
        if let Some(text) = self.field(
            Control::Artist,
            cell(row, artist_x, artist_w),
            state.artist,
            "",
            editable,
            false,
        ) {
            self.out.intents.push(Intent::Artist(text));
        }
        if let Some(text) = self.field(
            Control::Key,
            cell(row, key_x, key_w),
            state.key,
            "",
            true,
            false,
        ) {
            self.out.intents.push(Intent::Key(text));
        }

        // A new version of a song picked from the list.
        if let Some(songs) = state.songs {
            let rows = kit::EDITOR_PICK_ROWS as f32;
            let list_h = rows * h + (rows - 1.0) * metrics.px(kit::CHOICE_GAP);
            let list = band(list_h, &mut y);
            self.song_list(list, songs);
        }

        // The version name.
        let caption = band(label_h, &mut y);
        self.label(caption, &self.tr.t("song-version-name"));
        let row = band(h, &mut y);
        if let Some(text) = self.field(
            Control::Version,
            row,
            state.version,
            state.version_hint,
            true,
            false,
        ) {
            self.out.intents.push(Intent::Version(text));
        }

        // From the bottom up: the rule, then the lyrics take what is left.
        let lines_open = state.lines > 0;
        let rule_rows = if lines_open { 2.0 } else { 1.0 };
        let rule_h = rule_rows * h + (rule_rows - 1.0) * metrics.px(kit::CHOICE_GAP);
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
        let min_h = metrics.px(kit::EDITOR_TEXT_MIN_H);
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
        let width = rect.width() - self.gap() * 2.0;
        let mut child = self.at(rect, "song-editor-songs");
        let mut choice = None;
        let mut grid_rect = rect;
        egui::ScrollArea::vertical()
            .id_salt("song-editor-songs-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let response = kit::choice_grid(
                    ui,
                    metrics,
                    "song-editor-songs-grid",
                    kit::ChoiceGrid {
                        labels: &refs,
                        selected: self.state.picked,
                        columns: 1,
                        enabled: true,
                        width: width / metrics.scale,
                    },
                );
                grid_rect = response.rect;
                if let Some(kit::ChoiceIntent::Choose(index)) = response.intent {
                    choice = Some(index);
                }
            });
        let step = metrics.px(kit::COMMAND_H) + metrics.px(kit::CHOICE_GAP);
        for index in 0..songs.len() {
            let top = grid_rect.top() + index as f32 * step;
            let cell = Rect::from_min_size(
                Pos2::new(grid_rect.left(), top),
                Vec2::new(grid_rect.width(), metrics.px(kit::COMMAND_H)),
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
        let radius = CornerRadius::same(metrics.radius(kit::RADIUS));
        let bar_h = metrics.px(kit::COMMAND_H);
        let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), bar_h));
        let area = Rect::from_min_max(
            Pos2::new(rect.left(), (bar.bottom() + self.gap()).min(rect.bottom())),
            rect.max,
        );
        self.ui.painter().rect(
            area,
            radius,
            kit::CONTROL,
            Stroke::new(1.0, kit::CONTROL_BORDER),
            StrokeKind::Inside,
        );
        let mut text = self.state.text.to_owned();
        let mut changed = false;
        // The format bar, and Ctrl/Cmd+B, I and E while the box has the focus (K16).
        let mut bar_ui = self.at(bar, "song-editor-format");
        if let Some(kind) = super::super::format_bar::requested(&mut bar_ui, self.tr, id) {
            super::super::format_bar::apply(&bar_ui, &mut text, id, kind);
            changed = true;
        }
        let hint = self.tr.t("song-paste-hint");
        let mut child = self.at(area.shrink(metrics.px(kit::GAP)), "song-editor-lyrics");
        let typed = egui::ScrollArea::vertical()
            .id_salt("song-editor-lyrics-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let response = ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .id(id)
                        .hint_text(hint)
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .desired_rows(4)
                        .font(kit::regular(metrics.px(kit::FONT_BODY)))
                        .text_color(kit::TEXT),
                );
                if changed {
                    response.request_focus();
                }
                response.changed()
            })
            .inner;
        self.out.controls.push((Control::Text, area));
        if typed || changed {
            self.out.intents.push(Intent::Text(text));
        }
    }

    /// "Por parágrafo" and "Por linhas", and under them 1 to 6 when "Por linhas" is chosen.
    fn rule(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let h = metrics.px(kit::COMMAND_H);
        let gap = metrics.px(kit::CHOICE_GAP);
        let half = (rect.width() - gap) / 2.0;
        let first = Rect::from_min_size(rect.min, Vec2::new(half, h));
        let second = Rect::from_min_size(
            Pos2::new(first.right() + gap, rect.top()),
            Vec2::new(half, h),
        );
        if self.button(
            Control::Paragraph,
            first,
            &self.tr.t("song-editor-by-paragraph"),
            ButtonRole::Choice {
                on: state.lines == 0,
            },
            true,
        ) {
            self.out.intents.push(Intent::Lines(0));
        }
        if self.button(
            Control::ByLines,
            second,
            &self.tr.t("song-editor-by-lines"),
            ButtonRole::Choice {
                on: state.lines > 0,
            },
            true,
        ) && state.lines == 0
        {
            self.out.intents.push(Intent::Lines(default_lines()));
        }
        if state.lines == 0 {
            return;
        }
        let count = kit::EDITOR_MAX_LINES;
        let width = (rect.width() - gap * (count - 1) as f32) / count as f32;
        for n in 1..=count {
            let cell = Rect::from_min_size(
                Pos2::new(
                    rect.left() + (n - 1) as f32 * (width + gap),
                    rect.top() + h + gap,
                ),
                Vec2::new(width, h),
            );
            if self.button(
                Control::Lines(n),
                cell,
                &n.to_string(),
                ButtonRole::Choice {
                    on: state.lines == n,
                },
                true,
            ) {
                self.out.intents.push(Intent::Lines(n));
            }
        }
    }

    // The right side ------------------------------------------------------------------------

    fn right(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let gap = self.gap();
        let label_h = metrics.px(kit::EDITOR_LABEL_H);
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
                let height = wanted.min(metrics.px(kit::EDITOR_GRAPH_MAX_H));
                let band = Rect::from_min_size(
                    Pos2::new(rect.left(), y),
                    Vec2::new(rect.width(), height.min((rect.bottom() - y).max(0.0))),
                );
                let mut child = self.at(band, "song-editor-graph");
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
        let pad = metrics.px(kit::PAD);
        if state.slides.is_empty() {
            kit::paint_text(
                self.ui,
                rect,
                &self.tr.t("song-editor-no-slides"),
                kit::regular(metrics.px(kit::FONT_BODY)),
                kit::MUTED,
                Align2::LEFT_TOP,
            );
            return;
        }
        let mut child = self.at(rect, "song-editor-cards");
        egui::ScrollArea::vertical()
            .id_salt("song-editor-cards-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(kit::GAP));
                for (index, slide) in state.slides.iter().enumerate() {
                    let card = SongCard {
                        heading: slide.heading.clone(),
                        text: slide.text.clone(),
                        note: slide.note,
                        timing: None,
                        live: false,
                    };
                    let width = ui.available_width();
                    let galley = ui.painter().layout_job(centre::lyric_job(
                        &card,
                        kit::TEXT,
                        (width - pad * 2.0).max(1.0),
                        metrics,
                    ));
                    let head_h = metrics.px(kit::SLIDE_HEAD_H);
                    let height = (pad + head_h + galley.size().y + pad)
                        .max(metrics.px(kit::SLIDE_MINI_MIN_H));
                    let (cell, _) =
                        ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
                    if !ui.is_rect_visible(cell) {
                        continue;
                    }
                    let radius = CornerRadius::same(metrics.radius(kit::RADIUS_LG));
                    ui.painter().rect(
                        cell,
                        radius,
                        kit::CARD,
                        Stroke::new(metrics.px(kit::SLIDE_STROKE) * 0.5, kit::BORDER),
                        StrokeKind::Inside,
                    );
                    let head = Rect::from_min_size(
                        Pos2::new(cell.left() + pad, cell.top() + pad * 0.5),
                        Vec2::new(cell.width() - pad * 2.0, head_h),
                    );
                    kit::paint_text(
                        ui,
                        head,
                        &format!("{}. {}", index + 1, card.heading),
                        kit::semibold(metrics.px(kit::FONT_SMALL)),
                        kit::STEP,
                        Align2::LEFT_CENTER,
                    );
                    ui.painter().galley(
                        Pos2::new(cell.left() + pad, head.bottom() + pad * 0.25),
                        galley,
                        kit::TEXT,
                    );
                }
            });
    }

    // The footer ----------------------------------------------------------------------------

    fn footer(&mut self, rect: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let button_w = metrics.px(kit::BUTTON_W);
        let save = Rect::from_min_size(
            Pos2::new(rect.right() - button_w, rect.top()),
            Vec2::new(button_w, rect.height()),
        );
        if let Some(problem) = state.problem {
            let text = Rect::from_min_max(
                rect.min,
                Pos2::new((save.left() - self.gap()).max(rect.left()), rect.bottom()),
            );
            kit::paint_text(
                self.ui,
                text,
                problem,
                kit::regular(metrics.px(kit::FONT_BODY)),
                kit::BLACK_TEXT,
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
            &label,
            ButtonRole::Save,
            state.can_save,
        ) {
            self.out.intents.push(Intent::Save);
        }
    }

    fn confirm(&mut self, area: Rect) {
        let tr = self.tr;
        let title = tr.t("song-editor-discard-title");
        let body = tr.t("song-editor-discard-body");
        let yes = tr.t("discard-confirm");
        let no = tr.t("template-keep-editing");
        let mut child = self.at(area, "song-editor-confirm");
        let response = kit::confirm_dialog(
            &mut child,
            self.metrics,
            "song-editor-confirm-dialog",
            kit::ConfirmDialog {
                title: &title,
                body: &body,
                confirm_label: &yes,
                cancel_label: &no,
                enabled: true,
                confirm_on: false,
            },
        );
        self.out.controls.push((Control::Yes, response.confirm));
        self.out.controls.push((Control::No, response.cancel));
        match response.intent {
            Some(kit::ConfirmIntent::Confirm) => self.out.intents.push(Intent::DiscardYes),
            Some(kit::ConfirmIntent::Cancel) => self.out.intents.push(Intent::DiscardNo),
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
        kit::apply_style(&ctx);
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
            key: "D",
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
                        assert_eq!(drawn(Control::Lines(6)), lines > 0);
                        assert_eq!(drawn(Control::Song(0)), mode == Mode::NewVersion);
                    }
                }
            }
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
                .any(|intent| matches!(intent, Intent::Name(text) if text.ends_with('!')))
        );
    }
}
