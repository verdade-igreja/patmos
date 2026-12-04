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

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};

use crate::i18n::Tr;
use crate::kit::{self, ButtonRole, Metrics, RoleButton, RoleIntent};

use super::run_order::{Library, Swatch, paint_swatch};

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
    /// Mídia only: whether the file is in each playlist of [`State::playlists`].
    pub lists: &'a [bool],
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
    Export(i64),
    /// "Editar música": the song editor on its version.
    Edit(i64),
    Delete(i64),
    UseAsBackground(i64),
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
    fn gap(&self) -> f32 {
        self.metrics.px(kit::GAP)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(kit::COMMAND_H)
    }

    /// The next full-width band of height `h`; moves the cursor under it and past a gap.
    fn band(&mut self, h: f32) -> Rect {
        let rect = Rect::from_min_size(
            Pos2::new(self.rect.left(), self.y),
            Vec2::new(self.rect.width(), h),
        );
        self.y += h + self.gap();
        rect
    }

    fn at(&mut self, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Ui {
        self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        )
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
        let mut child = self.at(rect, ("library-button", control));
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

    fn run(&mut self) {
        let state = self.state;
        let h = self.button_h();
        // The add button is pinned at the bottom; everything else flows from the top.
        let add = Rect::from_min_size(
            Pos2::new(self.rect.left(), self.rect.bottom() - h),
            Vec2::new(self.rect.width(), h),
        );
        self.targets();
        if state.kind == Library::Media {
            let upload = self.band(h);
            let label = self.tr.t("lib-upload");
            if self.button(
                Control::Upload,
                upload,
                &label,
                ButtonRole::Choice { on: true },
                true,
            ) {
                self.out.intents.push(Intent::ChooseFiles);
            }
            self.playlist_box();
        }
        let search = self.band(self.metrics.px(kit::FIELD_H));
        self.search(search);
        match state.kind {
            Library::Songs => self.two_buttons(
                (
                    Control::NewSong,
                    "lib-new-song",
                    ButtonRole::Add,
                    Intent::NewSong,
                ),
                (
                    Control::Import,
                    "import-folder",
                    ButtonRole::Choice { on: false },
                    Intent::ImportFolder,
                ),
            ),
            Library::Slides => self.two_buttons(
                (
                    Control::DeckImages,
                    "lib-deck-images",
                    ButtonRole::Add,
                    Intent::NewDeckImages,
                ),
                (
                    Control::DeckFolder,
                    "lib-deck-folder",
                    ButtonRole::Add,
                    Intent::NewDeckFolder,
                ),
            ),
            Library::Media => {}
        }
        let list = Rect::from_min_max(
            Pos2::new(self.rect.left(), self.y),
            Pos2::new(self.rect.right(), (add.top() - self.gap()).max(self.y)),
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
            &label,
            ButtonRole::Save,
            state.marked > 0 && !state.locked,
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
        let caption = self.band(metrics.px(kit::LIB_LABEL_H));
        kit::paint_text(
            self.ui,
            caption,
            &self.tr.t("lib-target"),
            kit::semibold(metrics.px(kit::FONT_SMALL)),
            kit::MUTED,
            Align2::LEFT_CENTER,
        );
        let labels: Vec<&str> = state.targets.iter().map(String::as_str).collect();
        let columns = labels.len().min(kit::LIB_TARGET_COLUMNS);
        let rows = labels.len().div_ceil(columns);
        let gap = metrics.px(kit::CHOICE_GAP);
        let grid_h = rows as f32 * self.button_h() + (rows - 1) as f32 * gap;
        let area = self.band(grid_h);
        let mut child = self.at(area, "library-targets");
        let response = kit::choice_grid(
            &mut child,
            metrics,
            "library-target-grid",
            kit::ChoiceGrid {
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
                        area.top() + (index / columns) as f32 * (self.button_h() + gap),
                    ),
                    Vec2::new(button_w, self.button_h()),
                ),
            ));
        }
        if let Some(kit::ChoiceIntent::Choose(index)) = response.intent {
            self.out.intents.push(Intent::Target(index));
        }
    }

    /// The name of a new playlist and the small yellow button.
    fn playlist_box(&mut self) {
        let metrics = self.metrics;
        let row = self.band(metrics.px(kit::FIELD_H));
        let gap = self.gap();
        let button_w = metrics.px(kit::LIB_PLAYLIST_BUTTON_W);
        let field = Rect::from_min_max(
            row.min,
            Pos2::new((row.right() - button_w - gap).max(row.left()), row.bottom()),
        );
        let button = Rect::from_min_max(Pos2::new(field.right() + gap, row.top()), row.max);
        let mut name = self.state.new_playlist.to_owned();
        let hint = self.tr.t("lib-playlist-name");
        let mut child = self.at(field, "library-playlist-name");
        let response = kit::text_field(
            &mut child,
            metrics,
            "library-playlist-field",
            kit::TextField {
                text: &mut name,
                hint: &hint,
                enabled: true,
                on: false,
                width: field.width() / metrics.scale,
                password: false,
            },
        );
        match response.intent {
            Some(kit::TextIntent::Changed) => {
                self.out.intents.push(Intent::PlaylistName(name.clone()));
            }
            Some(kit::TextIntent::Committed)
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
            &label,
            ButtonRole::Add,
            !self.state.new_playlist.trim().is_empty(),
        ) {
            self.out.intents.push(Intent::NewPlaylist);
        }
    }

    fn two_buttons(
        &mut self,
        first: (Control, &str, ButtonRole, Intent),
        second: (Control, &str, ButtonRole, Intent),
    ) {
        let h = self.button_h();
        let row = self.band(h);
        let gap = self.gap();
        let width = (row.width() - gap) * 0.5;
        for (slot, (control, key, role, intent)) in [first, second].into_iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(row.left() + slot as f32 * (width + gap), row.top()),
                Vec2::new(width, h),
            );
            let label = self.tr.t(key);
            if self.button(control, rect, &label, role, true) {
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
        let focus = self.state.focus_search;
        let mut child = self.at(rect, "library-search");
        child.set_clip_rect(rect);
        let edit = egui::TextEdit::singleline(&mut text)
            .hint_text(hint)
            .desired_width(rect.width())
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::symmetric(8, 0))
            .align(egui::Align2::LEFT_CENTER)
            .font(kit::regular(metrics.px(kit::FONT_BODY)))
            .text_color(kit::TEXT);
        let response = child.put(rect, edit);
        if focus {
            response.request_focus();
        }
        let border = if response.has_focus() {
            kit::ACCENT
        } else {
            kit::CONTROL_BORDER
        };
        self.ui.painter().rect(
            rect,
            egui::CornerRadius::same(metrics.radius(kit::RADIUS)),
            egui::Color32::TRANSPARENT,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        self.out.controls.push((Control::Search, rect));
        if response.changed() {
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
        let mut child = self.at(rect, "library-list");
        child.set_clip_rect(rect);
        if state.rows.is_empty() {
            kit::paint_text(
                &child,
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), self.button_h())),
                state.empty,
                kit::regular(metrics.px(kit::FONT_BODY)),
                kit::MUTED,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let mut shown: Vec<(Control, Rect)> = Vec::new();
        let mut intents: Vec<Intent> = Vec::new();
        let tr = self.tr;
        egui::ScrollArea::vertical()
            .id_salt(("library-list-scroll", state.kind as u8))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(kit::CHOICE_GAP));
                for (index, row) in state.rows.iter().enumerate() {
                    let placed = paint_row(ui, metrics, tr, state, index, row, &mut intents);
                    shown.extend(placed);
                }
            });
        self.out.controls.extend(shown);
        self.out.intents.extend(intents);
    }
}

/// How many playlist toggles fit on one line of `width`.
fn toggles_per_line(width: f32, metrics: Metrics) -> usize {
    let gap = metrics.px(kit::CHOICE_GAP);
    (((width + gap) / (metrics.px(kit::LIB_LIST_W) + gap)).floor() as usize).max(1)
}

/// The height of a row, with the playlist toggles under it.
pub(crate) fn row_height(kind: Library, playlists: usize, width: f32, metrics: Metrics) -> f32 {
    let base = match kind {
        Library::Media => metrics.px(kit::LIB_MEDIA_ROW_H),
        _ => metrics.px(kit::LIB_ROW_H),
    };
    if kind != Library::Media || playlists == 0 {
        return base;
    }
    let lines = playlists.div_ceil(toggles_per_line(width, metrics));
    let gap = metrics.px(kit::CHOICE_GAP);
    base + lines as f32 * (metrics.px(kit::CHIP_H) + gap)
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
        Library::Media => metrics.px(kit::LIB_MEDIA_ROW_H),
        _ => metrics.px(kit::LIB_ROW_H),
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
            kit::CHOICE_FILL,
            kit::CHOICE_BORDER,
            kit::CHOICE_TEXT,
            kit::ACCENT_LIGHT,
        )
    } else if response.hovered() {
        (kit::HOVER, kit::CONTROL_BORDER, kit::TEXT, kit::MUTED)
    } else {
        (kit::CONTROL, kit::CONTROL_BORDER, kit::TEXT, kit::MUTED)
    };
    ui.painter().rect(
        pick,
        egui::CornerRadius::same(metrics.radius(kit::RADIUS)),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let pad = metrics.px(kit::PAD);
    let mut left = pick.left() + pad;
    if let Some(swatch) = row.swatch {
        let thumb = Rect::from_min_size(
            Pos2::new(left, pick.center().y - metrics.px(kit::LIB_THUMB_H) * 0.5),
            Vec2::new(metrics.px(kit::LIB_THUMB_W), metrics.px(kit::LIB_THUMB_H)),
        );
        paint_swatch(ui, thumb, swatch, metrics);
        left = thumb.right() + pad;
    }
    let mut right = pick.right() - pad;
    let tag_h = metrics.px(kit::LIB_TAG_H);
    let tag_pad = metrics.px(kit::LIB_TAG_PAD);
    for tag in row.tags.iter().rev() {
        let font = kit::regular(metrics.px(kit::FONT_SMALL));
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
            egui::CornerRadius::same(metrics.radius(kit::RADIUS_SM)),
            egui::Color32::from_black_alpha(0x55),
        );
        kit::paint_text(
            ui,
            pill.shrink2(Vec2::new(tag_pad, 0.0)),
            tag,
            font,
            text,
            Align2::CENTER_CENTER,
        );
        right = pill.left() - metrics.px(kit::CHOICE_GAP);
    }
    let words = Rect::from_min_max(
        Pos2::new(left, pick.top()),
        Pos2::new(right.max(left), pick.bottom()),
    );
    if row.detail.is_empty() {
        kit::paint_text(
            ui,
            words,
            row.title,
            kit::semibold(metrics.px(kit::FONT_BODY)),
            text,
            Align2::LEFT_CENTER,
        );
    } else {
        let half = words.height() * 0.5;
        kit::paint_text(
            ui,
            Rect::from_min_max(words.min, Pos2::new(words.right(), words.top() + half)),
            row.title,
            kit::semibold(metrics.px(kit::FONT_BODY)),
            text,
            Align2::LEFT_BOTTOM,
        );
        kit::paint_text(
            ui,
            Rect::from_min_max(Pos2::new(words.left(), words.top() + half), words.max),
            row.detail,
            kit::regular(metrics.px(kit::FONT_SMALL)),
            soft,
            Align2::LEFT_TOP,
        );
    }
    placed.push((Control::Row(index), pick));
    if response.clicked() {
        intents.push(Intent::Click(row.key));
    }
    menu(&response, metrics, tr, state.kind, row.key, intents);
    if state.kind == Library::Media && !state.playlists.is_empty() {
        let gap = metrics.px(kit::CHOICE_GAP);
        let per_line = toggles_per_line(width, metrics);
        for (list, name) in state.playlists.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(
                    whole.left() + (list % per_line) as f32 * (metrics.px(kit::LIB_LIST_W) + gap),
                    pick.bottom()
                        + gap
                        + (list / per_line) as f32 * (metrics.px(kit::CHIP_H) + gap),
                ),
                Vec2::new(metrics.px(kit::LIB_LIST_W), metrics.px(kit::CHIP_H)),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("library-toggle", index, list))
                    .max_rect(cell)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let on = row.lists.get(list).copied().unwrap_or(false);
            let pressed = kit::chip(
                &mut child,
                metrics,
                ("library-chip", index, list),
                kit::Chip {
                    label: name,
                    on,
                    enabled: true,
                    width: kit::LIB_LIST_W,
                },
            );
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
    intents: &mut Vec<Intent>,
) {
    let entries: Vec<(&str, Intent)> = match kind {
        Library::Songs => vec![
            ("edit-song", Intent::Edit(key)),
            ("export-song", Intent::Export(key)),
            ("delete-song", Intent::Delete(key)),
        ],
        Library::Media => vec![
            ("lib-use-background", Intent::UseAsBackground(key)),
            ("media-delete", Intent::Delete(key)),
        ],
        Library::Slides => return,
    };
    let mut picked = Vec::new();
    egui::Popup::context_menu(response).show(|ui| {
        ui.set_min_width(metrics.px(kit::LIB_MENU_W));
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for (position, (label, intent)) in entries.into_iter().enumerate() {
            let pressed = kit::menu_item(
                ui,
                metrics,
                position,
                kit::MenuItem {
                    label: &tr.t(label),
                    check: None,
                    enabled: true,
                    width: kit::LIB_MENU_W,
                    separator: false,
                },
            )
            .intent
            .is_some();
            if pressed {
                picked.push(intent);
                ui.close();
            }
        }
    });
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
        kit::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(400.0, 100.0), BODY);
        let mut out = None;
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
                lists: if kind == Library::Media {
                    &data.lists
                } else {
                    &[]
                },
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
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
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
        assert_eq!(song, kit::LIB_ROW_H);
        let bare = row_height(Library::Media, 0, 424.0, metrics);
        let with = row_height(Library::Media, 2, 424.0, metrics);
        assert_eq!(bare, kit::LIB_MEDIA_ROW_H);
        assert_eq!(with, bare + kit::CHIP_H + kit::CHOICE_GAP);
        // More toggles than fit on a line wrap onto another.
        assert!(row_height(Library::Media, 9, 424.0, metrics) > with);
    }
}
