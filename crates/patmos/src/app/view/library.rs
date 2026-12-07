//! The library panels in the topic panel: Músicas, Slides and Mídia.
//!
//! Top to bottom: the target grid (one button per section of the run order, the chosen one
//! blue; hidden when there is no section), what is specific to the library (the blue "Escolher
//! nova mídia do computador" and the playlist box in Mídia, "Criar nova música" and "Importar
//! pasta…" in Músicas, the two new-deck buttons in Slides), the search, the list, and the green
//! "Adicionar ao roteiro atual" pinned at the bottom.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never reads the
//! application: marking, targets and adding are the application's.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Button, Metrics, TextInput, Width};

use super::CHIP_H;
use super::run_order::{Library, Swatch, paint_swatch};

const LIB_MEDIA_ROW_H: f32 = 46.0;
const LIB_THUMB_H: f32 = 36.0;
const LIB_TAG_H: f32 = 16.0;
const LIB_TARGET_COLUMNS: usize = 3;
const LIB_LIST_W: f32 = 96.0;
const LIB_COLUMN_W: f32 = 300.0;
const LIB_MAX_COLUMNS: usize = 3;
const LIB_PLAYLIST_BUTTON_W: f32 = 112.0;
const LIB_MENU_W: f32 = 232.0;

/// One row of a list.
pub(crate) struct Row<'a> {
    /// Opaque to the view: a song id, a media id or the index of a deck.
    pub key: i64,
    pub title: &'a str,
    /// The artist of a song, under the title.
    pub detail: &'a str,
    /// Small pills at the right: "No roteiro", "sem letra", "não enviado".
    pub tags: &'a [String],
    /// Blue: what the run order already uses, or what is marked to be added.
    pub on: bool,
    /// A media row shows its thumbnail.
    pub swatch: Option<Swatch<'a>>,
    /// Stored pixel size of a media file. Nothing is a 16:9 thumbnail.
    pub pixels: Option<[u32; 2]>,
    /// Mídia only: whether the file is in each playlist of [`State::playlists`].
    pub lists: &'a [bool],
    /// The row is a file the system file manager can show.
    pub file: bool,
}

pub(crate) struct State<'a> {
    pub kind: Library,
    /// The sections of the run order, in order.
    pub targets: &'a [String],
    /// Index in `targets`; `None` is the end of the run order.
    pub target: Option<usize>,
    pub search: &'a str,
    pub rows: &'a [Row<'a>],
    pub playlists: &'a [String],
    pub new_playlist: &'a str,
    /// How many items "Adicionar" would add.
    pub marked: usize,
    pub locked: bool,
    /// Said under the search when the list has no row.
    pub empty: &'a str,
    /// Take the keyboard focus in the search field now (Ctrl/Cmd+F).
    pub focus_search: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A button of the target grid; the application chooses it, or clears it when it is the
    /// chosen one.
    Target(usize),
    Search(String),
    NewSong,
    ImportFolder,
    /// A click on a row.
    Click(i64),
    /// Ctrl/Cmd, Shift, or a right-click on a media row. A plain click stays [`Intent::Click`].
    MediaSelect {
        key: i64,
        gesture: patmos_core::Gesture<i64>,
    },
    Export(i64),
    /// "Editar música": the song editor on its version.
    Edit(i64),
    Delete(i64),
    UseAsBackground(i64),
    /// Publicar: the file becomes the background override.
    PublishMedia(i64),
    /// Despublicar: the background override comes off.
    UnpublishMedia,
    /// Write this encaixe onto the selection, or onto this file when it is not selected.
    SetEncaixe(i64, patmos_core::Encaixe),
    /// Show this row's file in the system file manager.
    ShowFile(i64),
    Add,
    ChooseFiles,
    NewDeckImages,
    NewDeckFolder,
    PlaylistName(String),
    NewPlaylist,
    TogglePlaylist {
        media: i64,
        playlist: usize,
    },
}

/// A control the panel drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Target(usize),
    Search,
    Row(usize),
    Add,
    Upload,
    NewSong,
    Import,
    DeckImages,
    DeckFolder,
    PlaylistAdd,
    Toggle(usize, usize),
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Draws the panel in `rect`, the body of the floating topic panel.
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
    let mut panel = Panel {
        ui,
        metrics,
        tr,
        state,
        out: &mut out,
        rect,
        y: rect.top(),
    };
    panel.run();
    out
}

struct Panel<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
    rect: Rect,
    /// Top of what is not placed yet.
    y: f32,
}

impl Panel<'_> {
    /// The next full-width band of height `h`; moves the cursor under it and past a gap.
    fn band(&mut self, h: f32) -> Rect {
        let rect = Rect::from_min_size(
            Pos2::new(self.rect.left(), self.y),
            Vec2::new(self.rect.width(), h),
        );
        self.y += h + self.metrics.px(patmos_kit::space::SM);
        rect
    }

    fn button(&mut self, control: Control, rect: Rect, button: Button<'_>) -> bool {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("library-button", control));
        let response = button.width(Width::Fill).show(&mut child, metrics, control);
        self.out.controls.push((control, rect));
        response.intent.is_some()
    }

    fn run(&mut self) {
        let state = self.state;
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        // The add button is pinned at the bottom; everything else flows from the top.
        let add = Rect::from_min_size(
            Pos2::new(self.rect.left(), self.rect.bottom() - h),
            Vec2::new(self.rect.width(), h),
        );
        self.targets();
        if state.kind == Library::Media {
            let upload = self.band(h);
            let label = self.tr.t("lib-upload");
            if self.button(Control::Upload, upload, Button::new(&label).on(true)) {
                self.out.intents.push(Intent::ChooseFiles);
            }
            self.playlist_box();
        }
        let search = self.band(self.metrics.px(patmos_kit::size::CONTROL));
        self.search(search);
        match state.kind {
            Library::Songs => self.two_buttons(
                (
                    Control::NewSong,
                    "lib-new-song",
                    Purpose::Add,
                    Intent::NewSong,
                ),
                (
                    Control::Import,
                    "import-folder",
                    Purpose::Plain,
                    Intent::ImportFolder,
                ),
            ),
            Library::Slides => self.two_buttons(
                (
                    Control::DeckImages,
                    "lib-deck-images",
                    Purpose::Add,
                    Intent::NewDeckImages,
                ),
                (
                    Control::DeckFolder,
                    "lib-deck-folder",
                    Purpose::Add,
                    Intent::NewDeckFolder,
                ),
            ),
            Library::Media => {}
        }
        let list = Rect::from_min_max(
            Pos2::new(self.rect.left(), self.y),
            Pos2::new(
                self.rect.right(),
                (add.top() - self.metrics.px(patmos_kit::space::SM)).max(self.y),
            ),
        );
        self.list(list);
        let label = if state.marked > 1 {
            self.tr
                .t_args("lib-add-n", &[("count", state.marked.to_string())])
        } else {
            self.tr.t("lib-add-one")
        };
        if self.button(
            Control::Add,
            add,
            Button::new(&label)
                .purpose(Purpose::Save)
                .enabled(state.marked > 0 && !state.locked),
        ) {
            self.out.intents.push(Intent::Add);
        }
    }

    /// "Adicionar em" and the grid of sections. Nothing when the run order has no section.
    fn targets(&mut self) {
        let state = self.state;
        if state.targets.is_empty() {
            return;
        }
        let metrics = self.metrics;
        let caption = self.band(metrics.px(patmos_kit::size::HELP_H));
        patmos_kit::paint_text(
            self.ui,
            caption,
            &self.tr.t("lib-target"),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            self.ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        let labels: Vec<&str> = state.targets.iter().map(String::as_str).collect();
        let columns = labels.len().min(LIB_TARGET_COLUMNS);
        let rows = labels.len().div_ceil(columns);
        let gap = metrics.px(patmos_kit::space::XS);
        let grid_h =
            rows as f32 * self.metrics.px(patmos_kit::size::CONTROL) + (rows - 1) as f32 * gap;
        let area = self.band(grid_h);
        let mut child = patmos_kit::place(self.ui, area, "library-targets");
        let response = patmos_kit::choice_grid(
            &mut child,
            metrics,
            "library-target-grid",
            patmos_kit::ChoiceGrid {
                labels: &labels,
                selected: state.target,
                columns,
                enabled: true,
                width: area.width() / metrics.scale,
            },
        );
        let button_w = (area.width() - gap * (columns - 1) as f32) / columns as f32;
        for index in 0..labels.len() {
            self.out.controls.push((
                Control::Target(index),
                Rect::from_min_size(
                    Pos2::new(
                        area.left() + (index % columns) as f32 * (button_w + gap),
                        area.top()
                            + (index / columns) as f32
                                * (self.metrics.px(patmos_kit::size::CONTROL) + gap),
                    ),
                    Vec2::new(button_w, self.metrics.px(patmos_kit::size::CONTROL)),
                ),
            ));
        }
        if let Some(patmos_kit::ChoiceIntent::Choose(index)) = response.intent {
            self.out.intents.push(Intent::Target(index));
        }
    }

    /// The name of a new playlist and the small yellow button.
    fn playlist_box(&mut self) {
        let metrics = self.metrics;
        let row = self.band(metrics.px(patmos_kit::size::CONTROL));
        let gap = self.metrics.px(patmos_kit::space::SM);
        let button_w = metrics.px(LIB_PLAYLIST_BUTTON_W);
        let field = Rect::from_min_max(
            row.min,
            Pos2::new((row.right() - button_w - gap).max(row.left()), row.bottom()),
        );
        let button = Rect::from_min_max(Pos2::new(field.right() + gap, row.top()), row.max);
        let mut name = self.state.new_playlist.to_owned();
        let hint = self.tr.t("lib-playlist-name");
        let mut child = patmos_kit::place(self.ui, field, "library-playlist-name");
        let response = patmos_kit::text_input(
            &mut child,
            metrics,
            "library-playlist-field",
            TextInput {
                text: &mut name,
                hint: &hint,
                enabled: true,
                on: false,
                width: field.width() / metrics.scale,
                password: false,
                number: false,
                focus: false,
                select_all: false,
                invalid: false,
            },
        );
        match response.intent {
            Some(patmos_kit::TextIntent::Changed) => {
                self.out.intents.push(Intent::PlaylistName(name.clone()));
            }
            Some(patmos_kit::TextIntent::Committed)
                if self.ui.input(|input| input.key_pressed(egui::Key::Enter))
                    && !name.trim().is_empty() =>
            {
                self.out.intents.push(Intent::NewPlaylist);
            }
            _ => {}
        }
        let label = self.tr.t("lib-playlist-add");
        if self.button(
            Control::PlaylistAdd,
            button,
            Button::new(&label)
                .purpose(Purpose::Add)
                .enabled(!self.state.new_playlist.trim().is_empty()),
        ) {
            self.out.intents.push(Intent::NewPlaylist);
        }
    }

    fn two_buttons(
        &mut self,
        first: (Control, &str, Purpose, Intent),
        second: (Control, &str, Purpose, Intent),
    ) {
        let h = self.metrics.px(patmos_kit::size::CONTROL);
        let row = self.band(h);
        let gap = self.metrics.px(patmos_kit::space::SM);
        let width = (row.width() - gap) * 0.5;
        for (slot, (control, key, tone, intent)) in [first, second].into_iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(row.left() + slot as f32 * (width + gap), row.top()),
                Vec2::new(width, h),
            );
            let label = self.tr.t(key);
            if self.button(control, rect, Button::new(&label).purpose(tone)) {
                self.out.intents.push(intent);
            }
        }
    }

    /// The search field. It reports every edit.
    fn search(&mut self, rect: Rect) {
        let metrics = self.metrics;
        let hint = self.tr.t(match self.state.kind {
            Library::Songs => "library-search",
            Library::Slides => "lib-search-slides",
            Library::Media => "lib-search-media",
        });
        let mut text = self.state.search.to_owned();
        let mut child = patmos_kit::place(self.ui, rect, "library-search");
        let response = patmos_kit::edit_in(
            &mut child,
            metrics,
            rect,
            TextInput {
                text: &mut text,
                hint: &hint,
                enabled: true,
                on: false,
                width: rect.width() / metrics.scale,
                password: false,
                number: false,
                focus: self.state.focus_search,
                select_all: false,
                invalid: false,
            },
        );
        self.out.controls.push((Control::Search, rect));
        if response.intent == Some(patmos_kit::TextIntent::Changed) {
            self.out.intents.push(Intent::Search(text));
        }
    }

    /// The rows, in a scroll area of their own.
    fn list(&mut self, rect: Rect) {
        if rect.height() <= 0.0 {
            return;
        }
        let state = self.state;
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, "library-list");
        child.set_clip_rect(rect);
        if state.rows.is_empty() {
            patmos_kit::paint_text(
                &child,
                Rect::from_min_size(
                    rect.min,
                    Vec2::new(rect.width(), self.metrics.px(patmos_kit::size::CONTROL)),
                ),
                state.empty,
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                self.ui.theme().text.muted,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let mut shown: Vec<(Control, Rect)> = Vec::new();
        let mut intents: Vec<Intent> = Vec::new();
        let tr = self.tr;
        patmos_kit::scroll_y(
            &mut child,
            ("library-list-scroll", state.kind as u8),
            |ui| {
                // A wide panel lists the rows in columns, row by row from the left.
                let gap = metrics.px(patmos_kit::space::SM);
                let columns = list_columns(ui.available_width(), metrics);
                ui.spacing_mut().item_spacing.x = gap;
                ui.columns(columns, |cols| {
                    for (column, ui) in cols.iter_mut().enumerate() {
                        ui.spacing_mut().item_spacing =
                            Vec2::new(0.0, metrics.px(patmos_kit::space::XS));
                        for index in (column..state.rows.len()).step_by(columns) {
                            let row = &state.rows[index];
                            let placed =
                                paint_row(ui, metrics, tr, state, index, row, &mut intents);
                            shown.extend(placed);
                        }
                    }
                });
            },
        );
        self.out.controls.extend(shown);
        self.out.intents.extend(intents);
    }
}

/// How many columns of rows fit in `width`, at least one and at most [`LIB_MAX_COLUMNS`].
fn list_columns(width: f32, metrics: Metrics) -> usize {
    let gap = metrics.px(patmos_kit::space::SM);
    (((width + gap) / (metrics.px(LIB_COLUMN_W) + gap)).floor() as usize).clamp(1, LIB_MAX_COLUMNS)
}

/// How many playlist toggles fit on one line of `width`.
fn toggles_per_line(width: f32, metrics: Metrics) -> usize {
    let gap = metrics.px(patmos_kit::space::XS);
    (((width + gap) / (metrics.px(LIB_LIST_W) + gap)).floor() as usize).max(1)
}

/// The height of a row, with the playlist toggles under it.
pub(crate) fn row_height(kind: Library, playlists: usize, width: f32, metrics: Metrics) -> f32 {
    let base = match kind {
        Library::Media => metrics.px(LIB_MEDIA_ROW_H),
        _ => metrics.px(patmos_kit::size::ROW),
    };
    if kind != Library::Media || playlists == 0 {
        return base;
    }
    let lines = playlists.div_ceil(toggles_per_line(width, metrics));
    let gap = metrics.px(patmos_kit::space::XS);
    base + lines as f32 * (metrics.px(CHIP_H) + gap)
}

/// One row: the pick, its right-click menu and, in Mídia, the playlist toggles under it.
fn paint_row(
    ui: &mut egui::Ui,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    index: usize,
    row: &Row<'_>,
    intents: &mut Vec<Intent>,
) -> Vec<(Control, Rect)> {
    let mut placed = Vec::new();
    let width = ui.available_width();
    let total = row_height(state.kind, state.playlists.len(), width, metrics);
    let (whole, _) = ui.allocate_exact_size(Vec2::new(width, total), Sense::hover());
    let pick_h = match state.kind {
        Library::Media => metrics.px(LIB_MEDIA_ROW_H),
        _ => metrics.px(patmos_kit::size::ROW),
    };
    let pick = Rect::from_min_size(whole.min, Vec2::new(width, pick_h));
    let response = ui.interact(
        pick,
        ui.scope_id().with(("library-row", index)),
        Sense::click(),
    );
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let (fill, border, text, soft) = if row.on {
        (
            ui.theme().tones.accent.fill,
            ui.theme().tones.accent.border(),
            ui.theme().tones.accent.text,
            ui.theme().accent.light,
        )
    } else if response.hovered() {
        (
            ui.theme().surface.hover,
            ui.theme().border.control,
            ui.theme().text.primary,
            ui.theme().text.muted,
        )
    } else {
        (
            ui.theme().surface.control,
            ui.theme().border.control,
            ui.theme().text.primary,
            ui.theme().text.muted,
        )
    };
    ui.painter().rect(
        pick,
        egui::CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let pad = metrics.px(patmos_kit::space::MD);
    let mut left = pick.left() + pad;
    if let Some(swatch) = row.swatch {
        let row_h = metrics.px(LIB_THUMB_H);
        let (thumb_w, thumb_h) = patmos_core::thumbnail_size(row_h, row.pixels, row_h * 2.0);
        let thumb = Rect::from_min_size(
            Pos2::new(left, pick.center().y - thumb_h * 0.5),
            Vec2::new(thumb_w, thumb_h),
        );
        paint_swatch(ui, thumb, swatch, metrics);
        left = thumb.right() + pad;
    }
    let mut right = pick.right() - pad;
    let tag_h = metrics.px(LIB_TAG_H);
    let tag_pad = metrics.px(patmos_kit::space::SM);
    for tag in row.tags.iter().rev() {
        let font = patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size()));
        let wide = ui
            .painter()
            .layout_no_wrap(tag.clone(), font.clone(), text)
            .size()
            .x
            + 2.0 * tag_pad;
        let wide = wide.min((right - left) * 0.5).max(0.0);
        let pill = Rect::from_min_size(
            Pos2::new(right - wide, pick.center().y - tag_h * 0.5),
            Vec2::new(wide, tag_h),
        );
        ui.painter().rect_filled(
            pill,
            egui::CornerRadius::same(metrics.radius(patmos_kit::radius::SM)),
            ui.theme().surface.scrim_soft,
        );
        patmos_kit::paint_text(
            ui,
            pill.shrink2(Vec2::new(tag_pad, 0.0)),
            tag,
            font,
            text,
            Align2::CENTER_CENTER,
        );
        right = pill.left() - metrics.px(patmos_kit::space::XS);
    }
    let words = Rect::from_min_max(
        Pos2::new(left, pick.top()),
        Pos2::new(right.max(left), pick.bottom()),
    );
    if row.detail.is_empty() {
        patmos_kit::paint_text(
            ui,
            words,
            row.title,
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size())),
            text,
            Align2::LEFT_CENTER,
        );
    } else {
        let half = words.height() * 0.5;
        patmos_kit::paint_text(
            ui,
            Rect::from_min_max(words.min, Pos2::new(words.right(), words.top() + half)),
            row.title,
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size())),
            text,
            Align2::LEFT_BOTTOM,
        );
        patmos_kit::paint_text(
            ui,
            Rect::from_min_max(Pos2::new(words.left(), words.top() + half), words.max),
            row.detail,
            patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
            soft,
            Align2::LEFT_TOP,
        );
    }
    placed.push((Control::Row(index), pick));
    if state.kind == Library::Media && response.secondary_clicked() {
        intents.push(Intent::MediaSelect {
            key: row.key,
            gesture: patmos_core::Gesture::Right(row.key),
        });
    } else if response.clicked() {
        if state.kind == Library::Media {
            let mods = response.ctx.input(|input| input.modifiers);
            if mods.command {
                intents.push(Intent::MediaSelect {
                    key: row.key,
                    gesture: patmos_core::Gesture::Toggle(row.key),
                });
            } else if mods.shift {
                intents.push(Intent::MediaSelect {
                    key: row.key,
                    gesture: patmos_core::Gesture::Range(row.key),
                });
            } else {
                intents.push(Intent::Click(row.key));
            }
        } else {
            intents.push(Intent::Click(row.key));
        }
    }
    menu(
        &response, metrics, tr, state.kind, row.key, row.file, intents,
    );
    if state.kind == Library::Media && !state.playlists.is_empty() {
        let gap = metrics.px(patmos_kit::space::XS);
        let per_line = toggles_per_line(width, metrics);
        for (list, name) in state.playlists.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(
                    whole.left() + (list % per_line) as f32 * (metrics.px(LIB_LIST_W) + gap),
                    pick.bottom() + gap + (list / per_line) as f32 * (metrics.px(CHIP_H) + gap),
                ),
                Vec2::new(metrics.px(LIB_LIST_W), metrics.px(CHIP_H)),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("library-toggle", index, list))
                    .max_rect(cell)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let on = row.lists.get(list).copied().unwrap_or(false);
            let pressed = Button::new(name)
                .size(patmos_kit::Size::Sm)
                .width(Width::Fixed(LIB_LIST_W))
                .on(on)
                .show(&mut child, metrics, ("library-chip", index, list));
            placed.push((Control::Toggle(index, list), cell));
            if pressed.intent.is_some() {
                intents.push(Intent::TogglePlaylist {
                    media: row.key,
                    playlist: list,
                });
            }
        }
    }
    placed
}

/// The right-click menu of a row.
fn menu(
    response: &egui::Response,
    metrics: Metrics,
    tr: &Tr,
    kind: Library,
    key: i64,
    file: bool,
    intents: &mut Vec<Intent>,
) {
    let mut entries: Vec<(&str, Intent)> = match kind {
        Library::Songs => vec![
            ("edit-song", Intent::Edit(key)),
            ("export-song", Intent::Export(key)),
            ("delete-song", Intent::Delete(key)),
        ],
        Library::Media => vec![
            ("run-announce-publish", Intent::PublishMedia(key)),
            ("viewer-image-remove", Intent::UnpublishMedia),
            (
                "encaixe-fill",
                Intent::SetEncaixe(key, patmos_core::Encaixe::Fill),
            ),
            (
                "encaixe-fit",
                Intent::SetEncaixe(key, patmos_core::Encaixe::Fit),
            ),
            (
                "encaixe-stretch",
                Intent::SetEncaixe(key, patmos_core::Encaixe::Stretch),
            ),
            (
                "encaixe-original",
                Intent::SetEncaixe(key, patmos_core::Encaixe::Original),
            ),
            ("lib-use-background", Intent::UseAsBackground(key)),
            ("media-delete", Intent::Delete(key)),
        ],
        Library::Slides => Vec::new(),
    };
    if file {
        entries.push(("show-in-folder", Intent::ShowFile(key)));
    }
    if entries.is_empty() {
        return;
    }
    let mut picked = Vec::new();
    patmos_kit::Menu::new(LIB_MENU_W).show(
        egui::Popup::context_menu(response),
        metrics,
        &response.theme(),
        |body| {
            for (label, intent) in entries {
                if body.item(&tr.t(label)).show().intent.is_some() {
                    picked.push(intent);
                    body.close();
                }
            }
        },
    );
    intents.extend(picked);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);
    /// What the topic panel gives its body at 1280x680: 440 x 480, a title row and padding.
    const BODY: Vec2 = Vec2::new(424.0, 428.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        render_with(ctx, tr, state, events, egui::Modifiers::NONE)
    }

    fn render_with(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(400.0, 100.0), BODY);
        let mut out = None;
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, Metrics::new(1.0), tr, state));
            },
        )
        .drop_without_applying_deltas();
        (out.expect("a frame"), rect)
    }

    struct Data {
        targets: Vec<String>,
        tags: Vec<String>,
        none: Vec<String>,
        playlists: Vec<String>,
        lists: Vec<bool>,
    }

    fn data() -> Data {
        Data {
            targets: vec!["Louvor".into(), "Palavra".into(), "Avisos".into()],
            tags: vec!["No roteiro".into(), "sem letra".into()],
            none: Vec::new(),
            playlists: vec!["Fundos".into(), "Domingo".into()],
            lists: vec![true, false],
        }
    }

    fn with_state<R>(
        data: &Data,
        kind: Library,
        edit: impl FnOnce(&mut State<'_>),
        f: impl FnOnce(&State<'_>) -> R,
    ) -> R {
        let rows: Vec<Row<'_>> = (0..6)
            .map(|index| Row {
                key: 10 + index,
                title: "Grande é o Senhor",
                detail: if kind == Library::Songs { "Banda" } else { "" },
                tags: if index == 0 { &data.tags } else { &data.none },
                on: index == 0,
                swatch: (kind == Library::Media).then_some(Swatch::Pending),
                pixels: None,
                lists: if kind == Library::Media {
                    &data.lists
                } else {
                    &[]
                },
                file: kind != Library::Songs,
            })
            .collect();
        let mut state = State {
            kind,
            targets: &data.targets,
            target: Some(1),
            search: "",
            rows: &rows,
            playlists: if kind == Library::Media {
                &data.playlists
            } else {
                &data.none
            },
            new_playlist: "",
            marked: 1,
            locked: false,
            empty: "Nada",
            focus_search: false,
        };
        edit(&mut state);
        f(&state)
    }

    fn button(pos: Pos2, pressed: bool) -> egui::Event {
        pointer(
            pos,
            egui::PointerButton::Primary,
            pressed,
            egui::Modifiers::NONE,
        )
    }

    fn pointer(
        pos: Pos2,
        button: egui::PointerButton,
        pressed: bool,
        modifiers: egui::Modifiers,
    ) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        }
    }

    /// Clicks the control `control` in a settled second frame; returns the next frame's intents.
    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let (first, _) = render(&ctx, &tr, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            button(pos, true),
            button(pos, false),
        ];
        render(&ctx, &tr, state, events).0.intents
    }

    fn click_modified(
        state: &State<'_>,
        control: Control,
        button: egui::PointerButton,
        modifiers: egui::Modifiers,
    ) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let (first, _) = render(&ctx, &tr, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            pointer(pos, button, true, modifiers),
            pointer(pos, button, false, modifiers),
        ];
        render_with(&ctx, &tr, state, events, modifiers).0.intents
    }

    #[test]
    fn every_control_sits_inside_the_panel_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for kind in [Library::Songs, Library::Slides, Library::Media] {
                with_state(
                    &data(),
                    kind,
                    |_| {},
                    |state| {
                        let ctx = fresh();
                        let _ = render(&ctx, &tr, state, Vec::new());
                        let (out, rect) = render(&ctx, &tr, state, Vec::new());
                        let add = out
                            .controls
                            .iter()
                            .find(|(control, _)| *control == Control::Add)
                            .expect("add")
                            .1;
                        assert!(
                            (add.bottom() - rect.bottom()).abs() < 0.5,
                            "pinned at the bottom"
                        );
                        for (control, placed) in &out.controls {
                            if matches!(control, Control::Row(_) | Control::Toggle(..)) {
                                continue;
                            }
                            assert!(
                                rect.expand(0.5).contains_rect(*placed),
                                "{kind:?} {control:?} {placed:?}"
                            );
                        }
                        // The first row is visible between the controls above and the add button.
                        let row = out
                            .controls
                            .iter()
                            .find(|(control, _)| *control == Control::Row(0))
                            .expect("row")
                            .1;
                        assert!(
                            row.bottom() <= add.top(),
                            "{kind:?}: list over the add button"
                        );
                    },
                );
            }
        }
    }

    #[test]
    fn the_target_grid_is_hidden_without_sections() {
        let mut none = data();
        none.targets.clear();
        with_state(
            &none,
            Library::Songs,
            |state| state.target = None,
            |state| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let _ = render(&ctx, &tr, state, Vec::new());
                let (out, _) = render(&ctx, &tr, state, Vec::new());
                assert!(
                    !out.controls
                        .iter()
                        .any(|(c, _)| matches!(c, Control::Target(_)))
                );
            },
        );
        with_state(
            &data(),
            Library::Songs,
            |_| {},
            |state| {
                let ctx = fresh();
                let tr = Tr::new("pt-BR");
                let _ = render(&ctx, &tr, state, Vec::new());
                let (out, _) = render(&ctx, &tr, state, Vec::new());
                let targets = out
                    .controls
                    .iter()
                    .filter(|(c, _)| matches!(c, Control::Target(_)))
                    .count();
                assert_eq!(targets, 3);
            },
        );
    }

    #[test]
    fn clicks_become_intents() {
        with_state(
            &data(),
            Library::Songs,
            |_| {},
            |state| {
                assert_eq!(click(state, Control::Target(2)), [Intent::Target(2)]);
                assert_eq!(click(state, Control::Row(1)), [Intent::Click(11)]);
                assert_eq!(click(state, Control::Add), [Intent::Add]);
                assert_eq!(click(state, Control::NewSong), [Intent::NewSong]);
                assert_eq!(click(state, Control::Import), [Intent::ImportFolder]);
            },
        );
        with_state(
            &data(),
            Library::Slides,
            |_| {},
            |state| {
                assert_eq!(click(state, Control::DeckImages), [Intent::NewDeckImages]);
                assert_eq!(click(state, Control::DeckFolder), [Intent::NewDeckFolder]);
            },
        );
        with_state(
            &data(),
            Library::Media,
            |_| {},
            |state| {
                assert_eq!(click(state, Control::Upload), [Intent::ChooseFiles]);
                assert_eq!(
                    click(state, Control::Toggle(0, 1)),
                    [Intent::TogglePlaylist {
                        media: 10,
                        playlist: 1
                    }]
                );
            },
        );
    }

    #[test]
    fn media_rows_use_the_deck_gestures() {
        with_state(
            &data(),
            Library::Media,
            |_| {},
            |state| {
                assert_eq!(click(state, Control::Row(1)), [Intent::Click(11)]);
                let command = egui::Modifiers {
                    command: true,
                    ..Default::default()
                };
                assert_eq!(
                    click_modified(
                        state,
                        Control::Row(2),
                        egui::PointerButton::Primary,
                        command
                    ),
                    [Intent::MediaSelect {
                        key: 12,
                        gesture: patmos_core::Gesture::Toggle(12),
                    }]
                );
                let shift = egui::Modifiers {
                    shift: true,
                    ..Default::default()
                };
                assert_eq!(
                    click_modified(state, Control::Row(0), egui::PointerButton::Primary, shift),
                    [Intent::MediaSelect {
                        key: 10,
                        gesture: patmos_core::Gesture::Range(10),
                    }]
                );
                assert_eq!(
                    click_modified(
                        state,
                        Control::Row(0),
                        egui::PointerButton::Secondary,
                        egui::Modifiers::NONE
                    ),
                    [Intent::MediaSelect {
                        key: 10,
                        gesture: patmos_core::Gesture::Right(10),
                    }]
                );
            },
        );
    }

    #[test]
    fn the_add_button_is_off_with_nothing_marked_or_a_locked_run_order() {
        with_state(
            &data(),
            Library::Songs,
            |state| state.marked = 0,
            |state| {
                assert!(click(state, Control::Add).is_empty());
            },
        );
        with_state(
            &data(),
            Library::Songs,
            |state| state.locked = true,
            |state| {
                assert!(click(state, Control::Add).is_empty());
            },
        );
    }

    #[test]
    fn the_add_button_counts_what_is_marked() {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        assert_eq!(tr.t("lib-add-one"), "Adicionar ao roteiro atual");
        assert_eq!(
            tr.t_args("lib-add-n", &[("count", "3".to_string())]),
            "Adicionar 3 ao roteiro atual"
        );
        with_state(
            &data(),
            Library::Songs,
            |state| state.marked = 3,
            |state| {
                let _ = render(&ctx, &tr, state, Vec::new());
            },
        );
    }

    #[test]
    fn a_new_playlist_needs_a_name() {
        with_state(
            &data(),
            Library::Media,
            |_| {},
            |state| {
                assert!(click(state, Control::PlaylistAdd).is_empty());
            },
        );
        with_state(
            &data(),
            Library::Media,
            |state| state.new_playlist = "Culto",
            |state| {
                assert_eq!(click(state, Control::PlaylistAdd), [Intent::NewPlaylist]);
            },
        );
    }

    #[test]
    fn media_rows_grow_by_the_playlist_toggles_only() {
        let metrics = Metrics::new(1.0);
        let song = row_height(Library::Songs, 3, 424.0, metrics);
        assert_eq!(song, patmos_kit::size::ROW);
        let bare = row_height(Library::Media, 0, 424.0, metrics);
        let with = row_height(Library::Media, 2, 424.0, metrics);
        assert_eq!(bare, LIB_MEDIA_ROW_H);
        assert_eq!(with, bare + CHIP_H + patmos_kit::space::XS);
        // More toggles than fit on a line wrap onto another.
        assert!(row_height(Library::Media, 9, 424.0, metrics) > with);
    }

    #[test]
    fn the_library_does_not_scroll_at_1280_by_680_or_at_the_smallest_scale_in_both_languages() {
        use super::super::shell::{Slot, body_of};
        for slot in [Slot::Topic, Slot::TopicBesideDetail] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                let (rect, metrics) = body_of(size, slot);
                for language in ["pt-BR", "en"] {
                    let tr = Tr::new(language);
                    for kind in [Library::Songs, Library::Slides, Library::Media] {
                        with_state(
                            &data(),
                            kind,
                            |_| {},
                            |state| {
                                let ctx = fresh();
                                let mut over = f32::MIN;
                                for _ in 0..2 {
                                    patmos_kit::scroll_probe_reset(&ctx);
                                    ctx.run_ui(
                                        egui::RawInput {
                                            screen_rect: Some(Rect::from_min_size(
                                                Pos2::ZERO,
                                                size,
                                            )),
                                            ..Default::default()
                                        },
                                        |ui| {
                                            let _ = body(ui, rect, metrics, &tr, state);
                                        },
                                    )
                                    .drop_without_applying_deltas();
                                    over = patmos_kit::scroll_overflow(&ctx);
                                }
                                assert!(
                                    over <= 0.5,
                                    "{kind:?} {slot:?} {language} {size:?} overflows by {over}"
                                );
                            },
                        );
                    }
                }
            }
        }
    }
}
