//! The run-order column: a toolbar and the rows, grouped by section headers.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never names the application
//! type or the library. The rules a drag or an arrow follows are pure functions
//! ([`step_index`], [`drop_index`], [`shapes`], [`place`]), so they are tested without a window.
//!
//! Nothing here moves the column's own rectangles: [`parts`] and [`place`] depend only on the
//! column and the row kinds, never on the selection or what is live.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Modifiers, Order, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2,
};

use crate::i18n::Tr;
use crate::kit::{self, Metrics};

/// What a row holds. Decides the icon and which menu entries it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Song,
    Video,
    Deck,
    Image,
    Announcement,
    Section,
}

/// The row's own background, as a small swatch.
#[derive(Clone, Copy)]
pub(crate) enum Swatch<'a> {
    Image(&'a egui::TextureHandle),
    Film,
    Pending,
}

/// A deck's entries in the right-click menu.
pub(crate) struct DeckMenu<'a> {
    pub interval_ms: Option<u32>,
    pub looping: bool,
    /// Seconds per image presets, each with its label.
    pub presets: &'a [(u32, String)],
}

/// What the right-click menu of a row offers.
#[derive(Default)]
pub(crate) struct Menu<'a> {
    /// A song: the text model of this item. Empty when the row has no text model.
    pub template_label: Option<&'a str>,
    /// The text models to choose from, by id.
    pub options: &'a [(i64, String)],
    /// The model chosen for this item. `None` follows the run order's.
    pub assigned: Option<i64>,
    /// A song can have its timings recorded.
    pub record: bool,
    pub deck: Option<DeckMenu<'a>>,
    /// The item has a background of its own, so "Usar fundo do roteiro" clears it.
    pub own_background: bool,
}

pub(crate) struct Row<'a> {
    pub id: i64,
    pub kind: Kind,
    pub title: &'a str,
    pub live: bool,
    pub selected: bool,
    pub swatch: Option<Swatch<'a>>,
    pub menu: Menu<'a>,
    /// The key of the entry on air, for an announcement that is on air: its button reads "Parar".
    pub air: Option<u64>,
    /// The special "Anúncios" section: a yellow edge, no autoplay gear.
    pub special: bool,
    /// A section's autoplay gear and menu. `None` on every other row.
    pub auto: Option<AutoMenu>,
}

/// Seconds per item offered as buttons in the gear's menu.
pub(crate) const AUTO_SECS_PRESETS: [u32; 3] = [5, 10, 30];

/// How an autoplay moves from one item to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AutoTransition {
    Cut,
    Fade,
    Slide,
}

/// What a section's gear menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AutoMenu {
    pub secs: u32,
    pub looping: bool,
    pub transition: AutoTransition,
    /// This section's autoplay is on: the gear is yellow and turns.
    pub running: bool,
    /// Images, videos and deck pages it would go through. None: it cannot start.
    pub steps: usize,
}

/// One item of the run order's checklist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Check<'a> {
    pub label: &'a str,
    pub done: bool,
}

/// A question the column asks before it acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    /// Overwrite the run order's template with this run order.
    Overwrite,
    /// Remove the item that is on the output.
    RemoveLive,
}

pub(crate) struct State<'a> {
    pub rows: &'a [Row<'a>],
    /// The template this run order came from. Nothing for a blank one.
    pub template: Option<&'a str>,
    pub locked: bool,
    /// False on the free run order.
    pub can_close: bool,
    pub confirm: Option<Confirm>,
    /// The checklist, in order. Empty: the run order has none.
    pub checks: &'a [Check<'a>],
}

/// A library the "+" buttons open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Library {
    Songs,
    Media,
    Slides,
}

/// Why a drop on the column is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropRefusal {
    /// The run order is locked.
    Locked,
    /// The centre is busy with an editor or a recording.
    Busy,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A click on an item row. `double` is the second click of a double click.
    Select {
        id: i64,
        double: bool,
    },
    ToggleLock,
    /// Files from the computer were dropped on the column: the paths, in order.
    DropFiles(Vec<std::path::PathBuf>),
    /// A drop the column cannot take. The files are not imported.
    DropRefused(DropRefusal),
    /// Files hover over the column this frame, so the window's own drop overlay stays off.
    DropHover,
    NewSection,
    SaveAsTemplate,
    /// Asks first ([`Confirm::Overwrite`]).
    OverwriteTemplate,
    Close,
    Rename {
        id: i64,
        name: String,
    },
    /// Move the row to this index of the whole list (the index it ends up at).
    MoveTo {
        id: i64,
        to: usize,
    },
    Remove(i64),
    /// Open the library panel with this section as the target (`None`: loose).
    Add {
        section: Option<i64>,
        library: Library,
    },
    SetTemplate {
        id: i64,
        template: Option<i64>,
    },
    Record(i64),
    RenameDeck(i64),
    SetDeckInterval {
        id: i64,
        interval_ms: Option<u32>,
    },
    PromptDeckInterval(i64),
    ToggleDeckLoop(i64),
    /// Clear the item's own background, so the run order's applies.
    UseRunOrderBackground(i64),
    /// The green "Publicar" of an announcement's row (the row's id).
    PublishAnnouncement(i64),
    /// The red "Parar" of an announcement that is on air (the key of the entry).
    StopAnnouncement(u64),
    /// Seconds per item of a section's autoplay.
    AutoSecs {
        id: i64,
        secs: u32,
    },
    /// What a section's autoplay does at the end: start again (`true`) or stop.
    AutoLoop {
        id: i64,
        looping: bool,
    },
    AutoTransition {
        id: i64,
        transition: AutoTransition,
    },
    /// The green "Iniciar autoplay" of a section (the section's id).
    AutoStart(i64),
    /// The red "Parar autoplay".
    AutoStop,
    /// Tick or untick the checklist item at this index.
    CheckToggle(usize),
    CheckRemove(usize),
    /// A new item, as typed (the app trims it and drops an empty one).
    CheckAdd(String),
    ConfirmYes,
    ConfirmNo,
}

// Rules ------------------------------------------------------------------------------------

/// Where an arrow sends a row: the index it ends up at, or `None` at an end of the list. A row
/// that steps over a header changes section.
pub(crate) fn step_index(len: usize, from: usize, up: bool) -> Option<usize> {
    if from >= len {
        return None;
    }
    if up {
        from.checked_sub(1)
    } else {
        (from + 1 < len).then_some(from + 1)
    }
}

/// Where a dragged row is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropAt {
    /// On a section's header (or its add buttons): first inside it.
    Into(usize),
    /// Between rows: before this row.
    Before(usize),
    End,
}

/// The index the dragged row ends up at, or `None` when it would not move. `sections[i]` says
/// whether row `i` is a header. A section dropped on a header goes before it: sections do not
/// nest.
pub(crate) fn drop_index(sections: &[bool], from: usize, at: DropAt) -> Option<usize> {
    if from >= sections.len() {
        return None;
    }
    let after_removal = |index: usize| if index > from { index - 1 } else { index };
    let to = match at {
        DropAt::End => sections.len() - 1,
        DropAt::Before(index) => after_removal(index.min(sections.len())),
        DropAt::Into(header) if sections.get(header).copied().unwrap_or(false) => {
            if sections[from] {
                after_removal(header)
            } else if header == from {
                return None;
            } else {
                after_removal(header) + 1
            }
        }
        DropAt::Into(header) => after_removal(header.min(sections.len())),
    };
    (to != from).then_some(to)
}

/// Where the pointer would drop a row, given each row's rectangle and, for a section, the
/// rectangle of its add buttons when they show.
pub(crate) fn drop_at(
    rows: &[Placed],
    sections: &[bool],
    dragged_is_section: bool,
    pointer: Pos2,
) -> DropAt {
    for (index, placed) in rows.iter().enumerate() {
        let on_header = sections[index]
            && !dragged_is_section
            && (placed.row.y_range().contains(pointer.y)
                || placed
                    .add
                    .is_some_and(|add| add.y_range().contains(pointer.y)));
        if on_header {
            return DropAt::Into(index);
        }
        if pointer.y < placed.row.top() {
            return DropAt::Before(index);
        }
        if pointer.y <= placed.row.bottom() {
            return if pointer.y < placed.row.center().y {
                DropAt::Before(index)
            } else if index + 1 < rows.len() {
                DropAt::Before(index + 1)
            } else {
                DropAt::End
            };
        }
    }
    DropAt::End
}

/// What the layout needs to know about one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowShape {
    pub section: bool,
    /// A row after the first header is indented.
    pub indented: bool,
    /// The section's three add buttons show under its header.
    pub add: bool,
}

/// The shape of each row. A section's add buttons always show while it is empty and, once it has
/// items, only while `expanded` (the pointer over its header). A locked run order shows none.
pub(crate) fn shapes(sections: &[bool], locked: bool, expanded: Option<usize>) -> Vec<RowShape> {
    let mut seen_section = false;
    sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let shape = RowShape {
                section: *section,
                indented: !*section && seen_section,
                add: *section
                    && !locked
                    && (sections.get(index + 1).copied().unwrap_or(true)
                        || expanded == Some(index)),
            };
            seen_section |= *section;
            shape
        })
        .collect()
}

/// The three dashed buttons after the rows show with no section in the run order.
pub(crate) fn loose_visible(sections: &[bool], locked: bool) -> bool {
    !locked && !sections.iter().any(|section| *section)
}

/// What a menu entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuAction {
    UseRunTemplate,
    Template(i64),
    Record,
    RenameDeck,
    DeckInterval(Option<u32>),
    DeckOther,
    DeckLoop,
    UseRunBackground,
}

impl MenuAction {
    fn intent(self, id: i64) -> Intent {
        match self {
            Self::UseRunTemplate => Intent::SetTemplate { id, template: None },
            Self::Template(template) => Intent::SetTemplate {
                id,
                template: Some(template),
            },
            Self::Record => Intent::Record(id),
            Self::RenameDeck => Intent::RenameDeck(id),
            Self::DeckInterval(interval_ms) => Intent::SetDeckInterval { id, interval_ms },
            Self::DeckOther => Intent::PromptDeckInterval(id),
            Self::DeckLoop => Intent::ToggleDeckLoop(id),
            Self::UseRunBackground => Intent::UseRunOrderBackground(id),
        }
    }
}

/// The text of an entry: a catalog id, the text as given, or "Modelo de letra: name".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Text<'a> {
    Id(&'static str),
    Raw(&'a str),
    Model(&'a str),
}

/// One line of the right-click menu. A line with no action is a heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry<'a> {
    pub text: Text<'a>,
    pub check: Option<bool>,
    pub action: Option<MenuAction>,
}

/// The right-click menu of a row: the text model of a song, record timings, a deck's settings,
/// and "use the run order's background" for an item that has one of its own. A section has none.
pub(crate) fn entries<'a>(kind: Kind, menu: &'a Menu<'a>) -> Vec<Entry<'a>> {
    let mut out = Vec::new();
    if kind == Kind::Section {
        return out;
    }
    let item = |text: Text<'a>, check: Option<bool>, action: MenuAction| Entry {
        text,
        check,
        action: Some(action),
    };
    if let Some(name) = menu.template_label {
        out.push(Entry {
            text: Text::Model(name),
            check: None,
            action: None,
        });
        out.push(item(
            Text::Id("run-template-run"),
            Some(menu.assigned.is_none()),
            MenuAction::UseRunTemplate,
        ));
        for (id, name) in menu.options {
            out.push(item(
                Text::Raw(name),
                Some(menu.assigned == Some(*id)),
                MenuAction::Template(*id),
            ));
        }
    }
    if menu.record {
        out.push(item(Text::Id("record-timings"), None, MenuAction::Record));
    }
    if let Some(deck) = &menu.deck {
        out.push(item(Text::Id("deck-rename"), None, MenuAction::RenameDeck));
        out.push(Entry {
            text: Text::Id("deck-time-per-image"),
            check: None,
            action: None,
        });
        out.push(item(
            Text::Id("deck-interval-off"),
            Some(deck.interval_ms.is_none()),
            MenuAction::DeckInterval(None),
        ));
        let mut on_preset = false;
        for (ms, label) in deck.presets {
            let on = deck.interval_ms == Some(*ms);
            on_preset |= on;
            out.push(item(
                Text::Raw(label),
                Some(on),
                MenuAction::DeckInterval(Some(*ms)),
            ));
        }
        out.push(item(
            Text::Id("deck-interval-other"),
            Some(deck.interval_ms.is_some() && !on_preset),
            MenuAction::DeckOther,
        ));
        out.push(item(
            Text::Id("deck-loop"),
            Some(deck.looping),
            MenuAction::DeckLoop,
        ));
    }
    if menu.own_background {
        out.push(item(
            Text::Id("run-use-background"),
            None,
            MenuAction::UseRunBackground,
        ));
    }
    out
}

// Geometry ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Parts {
    pub toolbar: Rect,
    pub list: Rect,
    /// The checklist bar. Its open list floats over `list` and moves nothing.
    pub footer: Rect,
}

/// The three stacked regions of the column. They depend on the column alone.
pub(crate) fn parts(column: Rect, metrics: Metrics) -> Parts {
    let toolbar_h = metrics.px(kit::RUN_TOOLBAR_H).min(column.height());
    let footer_h = metrics
        .px(kit::CHECK_BAR_H)
        .min(column.height() - toolbar_h);
    let footer_top = column.bottom() - footer_h;
    Parts {
        toolbar: Rect::from_min_size(column.min, Vec2::new(column.width(), toolbar_h)),
        list: Rect::from_min_max(
            column.left_top() + Vec2::new(0.0, toolbar_h),
            Pos2::new(column.right(), footer_top),
        ),
        footer: Rect::from_min_max(Pos2::new(column.left(), footer_top), column.right_bottom()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub row: Rect,
    /// The add buttons under a section header.
    pub add: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placement {
    pub rows: Vec<Placed>,
    /// The hint of an empty run order.
    pub hint: Option<Rect>,
    /// The dashed add buttons after the rows.
    pub loose: Option<Rect>,
    pub height: f32,
}

/// Stacks the rows from `origin` (top left of the content) in `width`.
pub(crate) fn place(
    shapes: &[RowShape],
    loose: bool,
    origin: Pos2,
    width: f32,
    metrics: Metrics,
) -> Placement {
    let gap = metrics.px(kit::RUN_ROW_GAP);
    let indent = metrics.px(kit::RUN_INDENT);
    let mut y = origin.y;
    let hint = shapes.is_empty().then(|| {
        let rect = Rect::from_min_size(
            Pos2::new(origin.x, y),
            Vec2::new(width, metrics.px(kit::RUN_ROW_H)),
        );
        y = rect.bottom() + gap;
        rect
    });
    let mut rows = Vec::with_capacity(shapes.len());
    for shape in shapes {
        let x = origin.x + if shape.indented { indent } else { 0.0 };
        let h = if shape.section {
            metrics.px(kit::RUN_SECTION_H)
        } else {
            metrics.px(kit::RUN_ROW_H)
        };
        let row = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width - (x - origin.x), h));
        y = row.bottom() + gap;
        let add = shape.add.then(|| {
            let rect = Rect::from_min_size(
                Pos2::new(x, y),
                Vec2::new(row.width(), metrics.px(kit::RUN_ADD_H)),
            );
            y = rect.bottom() + gap;
            rect
        });
        rows.push(Placed { row, add });
    }
    let loose = loose.then(|| {
        let rect = Rect::from_min_size(
            Pos2::new(origin.x, y),
            Vec2::new(width, metrics.px(kit::RUN_ADD_H)),
        );
        y = rect.bottom() + gap;
        rect
    });
    Placement {
        rows,
        hint,
        loose,
        height: y - origin.y,
    }
}

/// The three buttons that float over a row on hover or focus, and what they must not cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowParts {
    pub grip: Rect,
    pub up: Rect,
    pub down: Rect,
    pub remove: Rect,
    /// Where the section's autoplay gear sits (the gear is drawn elsewhere). It never moves.
    pub gear: Option<Rect>,
}

impl RowParts {
    /// The floating controls together.
    pub(crate) fn controls(&self) -> Rect {
        self.up.union(self.remove)
    }
}

pub(crate) fn row_parts(row: Rect, section: bool, metrics: Metrics) -> RowParts {
    let side = metrics.px(kit::RUN_ROW_CONTROL).min(row.height());
    let inset = metrics.px(2.0);
    let pad = metrics.px(kit::PAD) * 0.5;
    let mut right = row.right() - inset;
    let top = row.top() + inset.min((row.height() - side) * 0.5).max(0.0);
    let square = |right: f32| Rect::from_min_size(Pos2::new(right - side, top), Vec2::splat(side));
    let gear = section.then(|| {
        let gear = square(right);
        right = gear.left() - metrics.px(2.0);
        gear
    });
    let remove = square(right);
    let down = square(remove.left());
    let up = square(down.left());
    let grip = Rect::from_min_size(
        Pos2::new(row.left() + pad, row.top()),
        Vec2::new(metrics.px(kit::RUN_GRIP_W), row.height()),
    );
    RowParts {
        grip,
        up,
        down,
        remove,
        gear,
    }
}

// Drawing ----------------------------------------------------------------------------------

/// What [`show`] reports.
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    /// Read by the headless tests.
    #[cfg(test)]
    pub placement: Placement,
    #[cfg(test)]
    pub parts: Parts,
}

#[derive(Clone, Copy)]
enum Icon {
    Lock { on: bool },
    Section,
    SaveTemplate,
    Overwrite,
    Close,
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let laid = parts(rect, metrics);
    let mut intents = Vec::new();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Out {
            intents,
            #[cfg(test)]
            placement: Placement {
                rows: Vec::new(),
                hint: None,
                loose: None,
                height: 0.0,
            },
            #[cfg(test)]
            parts: laid,
        };
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("run-order")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    let _ = child.allocate_rect(rect, Sense::hover());
    child.painter().rect(
        rect,
        CornerRadius::ZERO,
        kit::PANEL,
        Stroke::new(1.0, kit::BORDER),
        StrokeKind::Inside,
    );
    let enabled = enabled && state.confirm.is_none();
    toolbar(
        &mut child,
        laid.toolbar,
        metrics,
        enabled,
        tr,
        state,
        &mut intents,
    );
    let _placement = list(
        &mut child,
        laid.list,
        metrics,
        enabled,
        tr,
        state,
        &mut intents,
    );
    checklist::show(
        &mut child,
        laid.footer,
        metrics,
        enabled,
        tr,
        state.checks,
        &mut intents,
    );
    drop_zone(ui, rect, metrics, enabled, state.locked, &mut intents);
    if let Some(confirm) = state.confirm {
        dialog(ui.ctx(), metrics, tr, state, confirm, &mut intents);
    }
    Out {
        intents,
        #[cfg(test)]
        placement: _placement,
        #[cfg(test)]
        parts: laid,
    }
}

/// Files dragged from the computer. Over the column they are highlighted while hovering and
/// reported when dropped; a locked column or a busy centre refuses them. The drop is taken
/// out of the input only when the pointer is over the column, so a drop elsewhere reaches
/// the window's import. The pointer is the last one egui saw: if the platform sends no
/// pointer position while a file is dragged, the drop counts as elsewhere.
fn drop_zone(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    enabled: bool,
    locked: bool,
    intents: &mut Vec<Intent>,
) {
    let over = ui
        .input(|input| input.pointer.latest_pos())
        .is_some_and(|pos| rect.contains(pos));
    if !over {
        return;
    }
    let refusal = if !enabled {
        Some(DropRefusal::Busy)
    } else if locked {
        Some(DropRefusal::Locked)
    } else {
        None
    };
    if ui.input(|input| !input.raw.hovered_files.is_empty()) {
        intents.push(Intent::DropHover);
        if refusal.is_none() {
            let painter = ui.painter().with_clip_rect(rect);
            painter.rect_filled(rect, CornerRadius::ZERO, kit::DROP_TINT);
            painter.rect_stroke(
                rect.shrink(metrics.px(kit::DROP_BORDER) * 0.5),
                CornerRadius::ZERO,
                Stroke::new(metrics.px(kit::DROP_BORDER), kit::ACCENT),
                StrokeKind::Inside,
            );
        }
    }
    let files = ui.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
    if files.is_empty() {
        return;
    }
    match refusal {
        Some(why) => intents.push(Intent::DropRefused(why)),
        None => intents.push(Intent::DropFiles(
            files.iter().map(|file| file.path().to_path_buf()).collect(),
        )),
    }
}

fn toolbar(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) {
    let side = metrics.px(kit::RUN_ICON_BUTTON);
    let gap = metrics.px(2.0);
    let pad = metrics.px(kit::PAD) * 0.5;
    let top = bar.center().y - side * 0.5;
    let mut right = bar.right() - pad;
    let slot = |right: &mut f32| {
        let rect = Rect::from_min_size(Pos2::new(*right - side, top), Vec2::splat(side));
        *right = rect.left() - gap;
        rect
    };
    if state.can_close {
        let rect = slot(&mut right);
        if icon_button(
            ui,
            rect,
            metrics,
            "run-close",
            Icon::Close,
            true,
            enabled,
            &tr.t("run-close"),
        ) {
            intents.push(Intent::Close);
        }
    }
    let can_overwrite = state.template.is_some();
    let rect = slot(&mut right);
    if icon_button(
        ui,
        rect,
        metrics,
        "run-overwrite-template",
        Icon::Overwrite,
        can_overwrite,
        enabled,
        &tr.t("run-overwrite-template"),
    ) {
        intents.push(Intent::OverwriteTemplate);
    }
    let rect = slot(&mut right);
    if icon_button(
        ui,
        rect,
        metrics,
        "run-save-template",
        Icon::SaveTemplate,
        !state.rows.is_empty(),
        enabled,
        &tr.t("run-save-template"),
    ) {
        intents.push(Intent::SaveAsTemplate);
    }
    if !state.locked {
        let rect = slot(&mut right);
        if icon_button(
            ui,
            rect,
            metrics,
            "run-new-section",
            Icon::Section,
            true,
            enabled,
            &tr.t("run-new-section"),
        ) {
            intents.push(Intent::NewSection);
        }
    }
    let rect = slot(&mut right);
    let lock_tip = tr.t(if state.locked {
        "run-unlock"
    } else {
        "run-lock"
    });
    if icon_button(
        ui,
        rect,
        metrics,
        "run-lock",
        Icon::Lock { on: state.locked },
        true,
        enabled,
        &lock_tip,
    ) {
        intents.push(Intent::ToggleLock);
    }
    if let Some(name) = state.template {
        let text = Rect::from_min_max(
            Pos2::new(bar.left() + pad * 2.0, bar.top()),
            Pos2::new((right - gap).max(bar.left()), bar.bottom()),
        );
        kit::paint_text(
            ui,
            text,
            name,
            kit::regular(metrics.px(kit::FONT_SMALL)),
            kit::MUTED,
            Align2::LEFT_CENTER,
        );
    }
    let rule = Rect::from_min_size(bar.left_bottom(), Vec2::new(bar.width(), 1.0));
    ui.painter()
        .rect_filled(rule, CornerRadius::ZERO, kit::BORDER);
}

#[allow(clippy::too_many_arguments)]
fn icon_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    id: &str,
    icon: Icon,
    usable: bool,
    enabled: bool,
    label: &str,
) -> bool {
    let live = enabled && usable;
    let response = ui.interact(
        rect,
        ui.scope_id().with(id),
        if live { Sense::click() } else { Sense::hover() },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, live, label));
    let response = if live {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    let response = response.on_hover_text(label);
    let (fill, color) = match icon {
        Icon::Close => (
            if live && response.hovered() {
                kit::CLOSE_FILL_HOVER
            } else {
                kit::CLOSE_FILL
            },
            kit::CLOSE_TEXT,
        ),
        Icon::Lock { on: true } => (kit::ADD_FILL, kit::ADD_TEXT),
        _ if !live => (Color32::TRANSPARENT, kit::DIM),
        _ if response.hovered() || response.has_focus() => (kit::HOVER, kit::TEXT),
        _ => (Color32::TRANSPARENT, kit::TEXT_SOFT),
    };
    let radius = metrics.radius(kit::RADIUS_SM);
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(1.0, kit::ACCENT),
            StrokeKind::Inside,
        );
    }
    paint_icon(
        ui.painter(),
        rect.shrink(rect.width() * 0.22),
        icon,
        color,
        metrics,
    );
    response.clicked()
}

fn paint_icon(painter: &egui::Painter, area: Rect, icon: Icon, color: Color32, metrics: Metrics) {
    let stroke = Stroke::new(metrics.px(1.4).max(1.0), color);
    let c = area.center();
    let u = area.width() * 0.5;
    match icon {
        Icon::Lock { on } => {
            let body =
                Rect::from_center_size(c + Vec2::new(0.0, 0.3 * u), Vec2::new(1.5 * u, 1.0 * u));
            painter.rect_filled(body, CornerRadius::same(1), color);
            let left = c.x - 0.5 * u;
            let right = c.x + 0.5 * u;
            let base = body.top();
            let arc_y = base - 0.5 * u;
            let mut path = vec![Pos2::new(left, base)];
            path.push(Pos2::new(left, arc_y));
            path.push(Pos2::new(c.x - 0.3 * u, arc_y - 0.45 * u));
            path.push(Pos2::new(c.x + 0.3 * u, arc_y - 0.45 * u));
            path.push(Pos2::new(right, arc_y));
            path.push(Pos2::new(right, if on { base } else { arc_y + 0.1 * u }));
            painter.add(Shape::line(path, stroke));
        }
        Icon::Section => {
            let folder =
                Rect::from_center_size(c + Vec2::new(0.0, 0.2 * u), Vec2::new(2.0 * u, 1.4 * u));
            painter.rect_stroke(folder, CornerRadius::same(1), stroke, StrokeKind::Inside);
            let tab = Rect::from_min_size(
                folder.left_top() - Vec2::new(0.0, 0.35 * u),
                Vec2::new(0.8 * u, 0.35 * u),
            );
            painter.rect_stroke(tab, CornerRadius::same(1), stroke, StrokeKind::Inside);
            plus(painter, folder.center(), 0.4 * u, stroke);
        }
        Icon::SaveTemplate => {
            let (l, r, t, b) = (c.x - 0.8 * u, c.x + 0.8 * u, c.y - 1.0 * u, c.y + 1.0 * u);
            painter.add(Shape::closed_line(
                vec![
                    Pos2::new(l, t),
                    Pos2::new(r, t),
                    Pos2::new(r, b),
                    Pos2::new(c.x, b - 0.5 * u),
                    Pos2::new(l, b),
                ],
                stroke,
            ));
            plus(painter, Pos2::new(c.x, c.y - 0.15 * u), 0.4 * u, stroke);
        }
        Icon::Overwrite => {
            let body = Rect::from_center_size(c, Vec2::splat(2.0 * u));
            painter.rect_stroke(body, CornerRadius::same(1), stroke, StrokeKind::Inside);
            let shutter = Rect::from_min_size(
                body.left_top() + Vec2::new(0.4 * u, 0.0),
                Vec2::new(1.2 * u, 0.7 * u),
            );
            painter.rect_stroke(shutter, CornerRadius::ZERO, stroke, StrokeKind::Inside);
            let label = Rect::from_min_max(
                Pos2::new(body.left() + 0.35 * u, body.bottom() - 0.8 * u),
                Pos2::new(body.right() - 0.35 * u, body.bottom()),
            );
            painter.rect_stroke(label, CornerRadius::ZERO, stroke, StrokeKind::Inside);
        }
        Icon::Close => cross(painter, c, 0.7 * u, stroke),
    }
}

fn plus(painter: &egui::Painter, c: Pos2, r: f32, stroke: Stroke) {
    painter.line_segment([c - Vec2::new(r, 0.0), c + Vec2::new(r, 0.0)], stroke);
    painter.line_segment([c - Vec2::new(0.0, r), c + Vec2::new(0.0, r)], stroke);
}

fn cross(painter: &egui::Painter, c: Pos2, r: f32, stroke: Stroke) {
    painter.line_segment([c - Vec2::splat(r), c + Vec2::splat(r)], stroke);
    painter.line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
}

fn chevron(painter: &egui::Painter, c: Pos2, r: f32, up: bool, stroke: Stroke) {
    let dy = if up { r * 0.5 } else { -r * 0.5 };
    painter.add(Shape::line(
        vec![
            c + Vec2::new(-r, dy),
            c + Vec2::new(0.0, -dy),
            c + Vec2::new(r, dy),
        ],
        stroke,
    ));
}

fn grip(painter: &egui::Painter, rect: Rect, color: Color32, metrics: Metrics) {
    let radius = metrics.px(1.1).max(0.8);
    let step = metrics.px(4.0);
    let c = rect.center();
    for dx in [-0.5, 0.5] {
        for dy in [-1.0, 0.0, 1.0] {
            painter.circle_filled(c + Vec2::new(dx * step, dy * step), radius, color);
        }
    }
}

pub(super) fn kind_icon(
    painter: &egui::Painter,
    rect: Rect,
    kind: Kind,
    color: Color32,
    metrics: Metrics,
) {
    let stroke = Stroke::new(metrics.px(1.2).max(1.0), color);
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.38;
    match kind {
        Kind::Song => {
            painter.circle_filled(c + Vec2::new(-r * 0.35, r * 0.65), r * 0.45, color);
            painter.line_segment(
                [
                    c + Vec2::new(r * 0.1, r * 0.55),
                    c + Vec2::new(r * 0.1, -r * 0.9),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(r * 0.1, -r * 0.9),
                    c + Vec2::new(r * 0.75, -r * 0.4),
                ],
                stroke,
            );
        }
        Kind::Video => {
            painter.add(Shape::convex_polygon(
                vec![
                    c + Vec2::new(-r * 0.6, -r),
                    c + Vec2::new(-r * 0.6, r),
                    c + Vec2::new(r * 0.9, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Kind::Deck => {
            let back =
                Rect::from_center_size(c + Vec2::new(r * 0.25, -r * 0.25), Vec2::splat(r * 1.5));
            let front =
                Rect::from_center_size(c + Vec2::new(-r * 0.2, r * 0.2), Vec2::splat(r * 1.5));
            painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::same(1), kit::PANEL);
            painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Kind::Image => {
            let frame = Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.6));
            painter.rect_stroke(frame, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.add(Shape::line(
                vec![
                    frame.left_bottom() + Vec2::new(r * 0.2, -r * 0.2),
                    c + Vec2::new(-r * 0.1, -r * 0.1),
                    c + Vec2::new(r * 0.3, r * 0.3),
                    c + Vec2::new(r * 0.5, 0.0),
                    frame.right_bottom() + Vec2::new(-r * 0.2, -r * 0.2),
                ],
                stroke,
            ));
        }
        Kind::Announcement => {
            let body = Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.4));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.4), c + Vec2::new(0.0, r * 0.1)],
                stroke,
            );
            painter.circle_filled(c + Vec2::new(0.0, r * 0.4), stroke.width * 0.7, color);
        }
        Kind::Section => {}
    }
}

pub(super) fn paint_swatch(ui: &egui::Ui, rect: Rect, swatch: Swatch<'_>, metrics: Metrics) {
    let radius = CornerRadius::same(metrics.radius(kit::RADIUS_SM));
    match swatch {
        Swatch::Pending => {
            ui.painter().rect_filled(rect, radius, kit::CONTROL);
        }
        Swatch::Film => {
            ui.painter().rect_filled(rect, radius, Color32::BLACK);
            kind_icon(ui.painter(), rect, Kind::Video, kit::TEXT_SOFT, metrics);
        }
        Swatch::Image(texture) => {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, kit::CONTROL_BORDER),
        StrokeKind::Inside,
    );
}

fn list(
    ui: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) -> Placement {
    let sections: Vec<bool> = state
        .rows
        .iter()
        .map(|row| row.kind == Kind::Section)
        .collect();
    let base = ui.scope_id().with("list");
    let expanded_key = base.with("expanded");
    let drag_key = base.with("dragging");
    let expanded: Option<usize> = ui.data(|data| data.get_temp(expanded_key)).flatten();
    let dragging: Option<i64> = ui.data(|data| data.get_temp(drag_key)).flatten();
    let shapes = shapes(
        &sections,
        state.locked,
        if dragging.is_some() { None } else { expanded },
    );
    let pad = metrics.px(kit::PAD) * 0.5;
    let inner = area.shrink2(Vec2::new(pad, pad));
    let mut list_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("run-order-list")
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    list_ui.set_clip_rect(area);
    let mut next_expanded = None;
    let mut next_drag = dragging;
    let scroll = egui::ScrollArea::vertical()
        .id_salt("run-order-scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(&mut list_ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // Content coordinates follow the scroll offset: place relative to the content's top.
            let origin = ui.max_rect().min + Vec2::splat(pad);
            let moved = place(
                &shapes,
                loose_visible(&sections, state.locked),
                origin,
                inner.width(),
                metrics,
            );
            let (_, _) = ui.allocate_exact_size(
                Vec2::new(inner.width() + 2.0 * pad, moved.height + 2.0 * pad),
                Sense::hover(),
            );
            let mut cx = Cx {
                ui,
                metrics,
                enabled,
                tr,
                state,
                sections: &sections,
                intents,
                next_expanded: &mut next_expanded,
                next_drag: &mut next_drag,
                dragging,
                placement: &moved,
            };
            cx.draw();
            moved
        });
    list_ui.data_mut(|data| {
        data.insert_temp(expanded_key, next_expanded);
        data.insert_temp(drag_key, next_drag);
    });
    scroll.inner
}

/// Everything one pass over the rows needs.
struct Cx<'a, 'b> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    enabled: bool,
    tr: &'a Tr,
    state: &'a State<'b>,
    sections: &'a [bool],
    intents: &'a mut Vec<Intent>,
    next_expanded: &'a mut Option<usize>,
    next_drag: &'a mut Option<i64>,
    dragging: Option<i64>,
    placement: &'a Placement,
}

impl Cx<'_, '_> {
    fn draw(&mut self) {
        let pointer = self.ui.input(|input| input.pointer.hover_pos());
        let locked = self.state.locked;
        if let Some(hint) = self.placement.hint {
            kit::paint_text(
                self.ui,
                hint,
                &self.tr.t("run-empty"),
                kit::regular(self.metrics.px(kit::FONT_BODY)),
                kit::MUTED,
                Align2::LEFT_CENTER,
            );
        }
        for index in 0..self.state.rows.len() {
            self.row(index, pointer);
        }
        if let Some(loose) = self.placement.loose {
            self.add_buttons(loose, None, true);
        }
        if let Some(from) = self.dragging {
            self.drag_feedback(from, pointer);
        }
        if locked {
            *self.next_drag = None;
        }
    }

    fn row(&mut self, index: usize, pointer: Option<Pos2>) {
        let state = self.state;
        let row = &state.rows[index];
        let placed = self.placement.rows[index];
        let section = row.kind == Kind::Section;
        let metrics = self.metrics;
        let editable = self.enabled && !self.state.locked;
        let id = self.ui.scope_id().with(("run-row", row.id));
        let response = self.ui.interact(
            placed.row,
            id,
            if self.enabled && !section {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, self.enabled, row.title));
        let focus_key = id.with("controls-focus");
        let controls_focused: bool = self
            .ui
            .data(|data| data.get_temp(focus_key))
            .unwrap_or(false);
        let inside = |rect: Rect| {
            self.enabled
                && self.dragging.is_none()
                && pointer
                    .is_some_and(|pos| self.ui.clip_rect().contains(pos) && rect.contains(pos))
        };
        let hovered = inside(placed.row);
        let in_block = hovered || placed.add.is_some_and(inside);
        let has_focus = response.has_focus() || controls_focused;
        let mut parts = row_parts(placed.row, section && !row.special, metrics);
        if row.kind == Kind::Announcement {
            // The button keeps the row's right edge. The floating controls slide left of it.
            let shift = Vec2::new(-(metrics.px(kit::RUN_PUBLISH_W) + metrics.px(2.0)), 0.0);
            parts.up = parts.up.translate(shift);
            parts.down = parts.down.translate(shift);
            parts.remove = parts.remove.translate(shift);
        }
        let show_controls = editable && (hovered || has_focus) && self.dragging.is_none();
        if section && (in_block || has_focus) {
            *self.next_expanded = Some(index);
        }

        // Face.
        let radius = CornerRadius::same(metrics.radius(kit::RADIUS_LG));
        let (fill, border) = if row.live {
            (kit::ACCENT_BG, kit::ACCENT)
        } else if row.selected {
            (kit::CARD, kit::ACCENT)
        } else if section {
            (kit::CONTROL, kit::CONTROL_BORDER)
        } else {
            (kit::CARD, kit::BORDER)
        };
        let faded = self.dragging == Some(row.id);
        let painter = self.ui.painter();
        painter.rect(
            placed.row,
            radius,
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if response.has_focus() {
            painter.rect_stroke(
                placed.row,
                radius,
                Stroke::new(2.0, kit::ACCENT),
                StrokeKind::Inside,
            );
        }
        if section && row.special {
            let side = metrics.radius(kit::RADIUS_LG);
            painter.rect_filled(
                Rect::from_min_size(
                    placed.row.min,
                    Vec2::new(metrics.px(kit::RUN_SPECIAL_EDGE_W), placed.row.height()),
                ),
                CornerRadius {
                    nw: side,
                    sw: side,
                    ne: 0,
                    se: 0,
                },
                kit::ADD_FILL,
            );
        }
        let ink = if faded { kit::DIM } else { kit::TEXT };

        // Left: grip, icon, swatch.
        let mut left = if self.state.locked {
            placed.row.left() + metrics.px(kit::PAD)
        } else {
            grip(self.ui.painter(), parts.grip, kit::STEP, metrics);
            parts.grip.right() + metrics.px(2.0)
        };
        if !section {
            let kind_rect = Rect::from_min_size(
                Pos2::new(left, placed.row.top()),
                Vec2::new(metrics.px(kit::RUN_KIND_W), placed.row.height()),
            );
            kind_icon(
                self.ui.painter(),
                kind_rect,
                row.kind,
                kit::TEXT_SOFT,
                metrics,
            );
            left = kind_rect.right() + metrics.px(4.0);
            if let Some(swatch) = row.swatch {
                let rect = Rect::from_center_size(
                    Pos2::new(
                        left + metrics.px(kit::RUN_SWATCH_W) * 0.5,
                        placed.row.center().y,
                    ),
                    Vec2::new(metrics.px(kit::RUN_SWATCH_W), metrics.px(kit::RUN_SWATCH_H)),
                );
                paint_swatch(self.ui, rect, swatch, metrics);
                left = rect.right() + metrics.px(4.0);
            }
        }

        // Right edge of the title: the live mark, and on a section the gear's slot.
        let mut right = parts.gear.map_or(placed.row.right(), |gear| gear.left()) - metrics.px(4.0);
        if row.live {
            let text = self.tr.t("live-tag");
            let font = kit::semibold(metrics.px(kit::FONT_KEY));
            let galley =
                self.ui
                    .painter()
                    .layout_no_wrap(text.clone(), font.clone(), kit::ON_ACCENT);
            let pill = Rect::from_min_size(
                Pos2::new(
                    right - galley.size().x - metrics.px(10.0),
                    placed.row.center().y - metrics.px(8.0),
                ),
                Vec2::new(galley.size().x + metrics.px(10.0), metrics.px(16.0)),
            );
            self.ui
                .painter()
                .rect_filled(pill, CornerRadius::same(metrics.radius(8)), kit::ACCENT);
            kit::paint_text(
                self.ui,
                pill,
                &text,
                font,
                kit::ON_ACCENT,
                Align2::CENTER_CENTER,
            );
            right = pill.left() - metrics.px(4.0);
        }
        // An announcement's "Publicar" or "Parar" sits at the row's right edge and never moves.
        if row.kind == Kind::Announcement {
            let button = self.publish_button(row, placed.row);
            right = button.left() - metrics.px(4.0);
        }
        let title = Rect::from_min_max(
            Pos2::new(left, placed.row.top()),
            Pos2::new(right.max(left), placed.row.bottom()),
        );
        if section {
            self.section_name(index, title, id, editable);
        } else {
            kit::paint_text(
                self.ui,
                title,
                row.title,
                kit::regular(metrics.px(kit::FONT_BODY)),
                ink,
                Align2::LEFT_CENTER,
            );
        }

        // Select.
        if self.enabled && !section && response.clicked() {
            // A click leaves the keyboard on the row: Delete and Alt with an arrow act on it.
            response.request_focus();
            self.intents.push(Intent::Select {
                id: row.id,
                double: response.double_clicked(),
            });
        }
        if self.enabled {
            self.keyboard(index, &response);
            self.menu(index, &response);
        }

        // Floating controls and the drag grip are drawn last, so they win the pointer.
        let mut focused = false;
        if editable {
            let grip_response = self.ui.interact(parts.grip, id.with("grip"), Sense::drag());
            grip_response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, self.tr.t("run-drag"))
            });
            let grip_response = grip_response
                .on_hover_cursor(egui::CursorIcon::Grab)
                .on_hover_text(self.tr.t("run-drag"));
            if grip_response.drag_started() {
                *self.next_drag = Some(row.id);
            }
            if grip_response.drag_stopped() && self.dragging == Some(row.id) {
                if let Some(pos) = self.ui.input(|input| input.pointer.interact_pos()) {
                    let at = drop_at(&self.placement.rows, self.sections, section, pos);
                    if let Some(to) = drop_index(self.sections, index, at) {
                        self.intents.push(Intent::MoveTo { id: row.id, to });
                    }
                }
                *self.next_drag = None;
            }
            focused |= grip_response.has_focus();
        }
        if show_controls {
            let strip = parts.controls().expand2(Vec2::new(metrics.px(2.0), 0.0));
            self.ui.painter().rect(
                strip,
                CornerRadius::same(metrics.radius(kit::RADIUS_SM)),
                kit::HOVER,
                Stroke::new(1.0, kit::CONTROL_BORDER),
                StrokeKind::Inside,
            );
            let up = step_index(self.state.rows.len(), index, true);
            let down = step_index(self.state.rows.len(), index, false);
            focused |= self.control(
                parts.up,
                id.with("up"),
                ControlGlyph::Up,
                up.is_some(),
                "run-row-up",
                |this| {
                    if let Some(to) = up {
                        this.intents.push(Intent::MoveTo { id: row.id, to });
                    }
                },
            );
            focused |= self.control(
                parts.down,
                id.with("down"),
                ControlGlyph::Down,
                down.is_some(),
                "run-row-down",
                |this| {
                    if let Some(to) = down {
                        this.intents.push(Intent::MoveTo { id: row.id, to });
                    }
                },
            );
            focused |= self.control(
                parts.remove,
                id.with("remove"),
                ControlGlyph::Remove,
                true,
                "run-row-remove",
                |this| {
                    this.intents.push(Intent::Remove(row.id));
                },
            );
        }
        self.ui
            .data_mut(|data| data.insert_temp(focus_key, focused));
        if let (Some(gear), Some(auto)) = (parts.gear, row.auto) {
            self.auto_gear(row, auto, gear, id);
        }

        // Add buttons under a section header.
        if let Some(add) = placed.add {
            self.add_buttons(add, Some(row.id), false);
        }
    }

    /// A section's autoplay gear at the right of its header, and the menu it opens. Usable while
    /// the run order is locked.
    fn auto_gear(&mut self, row: &Row<'_>, auto: AutoMenu, rect: Rect, id: Id) {
        let metrics = self.metrics;
        let tr = self.tr;
        let enabled = self.enabled;
        let response = self.ui.interact(
            rect,
            id.with("gear"),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let label = tr.t("auto-gear");
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label.clone()));
        let response = if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        let hot = enabled && (response.hovered() || response.has_focus());
        if hot {
            self.ui.painter().rect_filled(
                rect,
                CornerRadius::same(metrics.radius(kit::RADIUS_SM)),
                kit::CONTROL_BORDER,
            );
        }
        let color = if auto.running {
            kit::ADD_FILL
        } else if hot {
            kit::TEXT
        } else {
            kit::MUTED
        };
        let angle = if auto.running {
            let time = self.ui.input(|input| input.time) as f32;
            self.ui.ctx().request_repaint();
            time * kit::RUN_GEAR_TURN
        } else {
            0.0
        };
        gear(
            self.ui.painter(),
            rect.center(),
            rect.width() * kit::RUN_GEAR_SIZE,
            angle,
            Stroke::new(metrics.px(1.4).max(1.0), color),
        );
        if !enabled {
            return;
        }
        let mut picked: Vec<Intent> = Vec::new();
        let rid = row.id;
        egui::Popup::menu(&response)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                picked = auto_menu(ui, metrics, tr, rid, auto);
            });
        self.intents.extend(picked);
    }

    /// The green "Publicar" of an announcement's row, or the red "Parar" while it is on air.
    /// Returns its rectangle.
    fn publish_button(&mut self, row: &Row<'_>, face: Rect) -> Rect {
        let metrics = self.metrics;
        let width = metrics.px(kit::RUN_PUBLISH_W);
        let rect = Rect::from_min_size(
            Pos2::new(
                face.right() - metrics.px(2.0) - width,
                face.center().y - metrics.px(kit::RUN_PUBLISH_H) * 0.5,
            ),
            Vec2::new(width, metrics.px(kit::RUN_PUBLISH_H)),
        );
        let (label, role) = match row.air {
            Some(_) => (self.tr.t("run-announce-stop"), kit::ButtonRole::Close),
            None => (self.tr.t("run-announce-publish"), kit::ButtonRole::Save),
        };
        let mut child = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("run-publish", row.id))
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let pressed = kit::role_button_h(
            &mut child,
            metrics,
            ("run-publish-button", row.id),
            kit::RoleButton {
                label: &label,
                role,
                enabled: self.enabled,
                width: kit::RUN_PUBLISH_W,
            },
            kit::RUN_PUBLISH_H,
        );
        if pressed.intent == Some(kit::RoleIntent::Press) {
            self.intents.push(match row.air {
                Some(key) => Intent::StopAnnouncement(key),
                None => Intent::PublishAnnouncement(row.id),
            });
        }
        rect
    }

    fn control(
        &mut self,
        rect: Rect,
        id: Id,
        glyph: ControlGlyph,
        usable: bool,
        label_id: &str,
        on_click: impl FnOnce(&mut Self),
    ) -> bool {
        let metrics = self.metrics;
        let label = self.tr.t(label_id);
        let response = self.ui.interact(
            rect,
            id,
            if usable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, usable, label.clone()));
        let response = if usable {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        let hot = usable && (response.hovered() || response.has_focus());
        if hot {
            self.ui.painter().rect_filled(
                rect,
                CornerRadius::same(metrics.radius(kit::RADIUS_SM)),
                kit::CONTROL_BORDER,
            );
        }
        if response.has_focus() {
            self.ui.painter().rect_stroke(
                rect,
                CornerRadius::same(metrics.radius(kit::RADIUS_SM)),
                Stroke::new(1.0, kit::ACCENT),
                StrokeKind::Inside,
            );
        }
        let color = if !usable {
            kit::DIM
        } else if matches!(glyph, ControlGlyph::Remove) && hot {
            kit::CLOSE_FILL_HOVER
        } else {
            kit::TEXT
        };
        let stroke = Stroke::new(metrics.px(1.4).max(1.0), color);
        let c = rect.center();
        let r = rect.width() * 0.2;
        match glyph {
            ControlGlyph::Up => chevron(self.ui.painter(), c, r, true, stroke),
            ControlGlyph::Down => chevron(self.ui.painter(), c, r, false, stroke),
            ControlGlyph::Remove => cross(self.ui.painter(), c, r * 0.9, stroke),
        }
        if usable && response.clicked() {
            on_click(self);
        }
        response.has_focus()
    }

    fn section_name(&mut self, index: usize, rect: Rect, id: Id, editable: bool) {
        let state = self.state;
        let row = &state.rows[index];
        let metrics = self.metrics;
        let font = kit::semibold(metrics.px(kit::FONT_BODY));
        if !editable {
            kit::paint_text(
                self.ui,
                rect,
                row.title,
                font,
                kit::TEXT,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let key = id.with("name");
        let mut draft: String = self
            .ui
            .data(|data| data.get_temp::<String>(key))
            .unwrap_or_else(|| row.title.to_owned());
        let edit_rect = rect.shrink2(Vec2::new(0.0, metrics.px(3.0)));
        let response = self.ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut draft)
                .id(id.with("name-edit"))
                .font(font)
                .text_color(kit::TEXT)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::symmetric(metrics.px(2.0).round() as i8, 0))
                .align(Align2::LEFT_CENTER)
                .desired_width(rect.width()),
        );
        response.widget_info(|| {
            egui::WidgetInfo::text_edit(
                true,
                row.title,
                draft.clone(),
                self.tr.t("run-section-name"),
            )
        });
        if response.has_focus() {
            *self.next_expanded = Some(index);
            let escape = self.ui.input(|input| input.key_pressed(Key::Escape));
            if escape {
                self.ui.data_mut(|data| data.remove::<String>(key));
                response.surrender_focus();
                return;
            }
        }
        if response.lost_focus() {
            let name = draft.trim().to_owned();
            if !name.is_empty() && name != row.title {
                self.intents.push(Intent::Rename { id: row.id, name });
            }
            self.ui.data_mut(|data| data.remove::<String>(key));
        } else if response.has_focus() || draft != row.title {
            self.ui.data_mut(|data| data.insert_temp(key, draft));
        } else {
            self.ui.data_mut(|data| data.remove::<String>(key));
        }
    }

    /// The row has the focus: Delete removes it and Alt with an arrow moves it.
    fn keyboard(&mut self, index: usize, response: &egui::Response) {
        if !response.has_focus() || self.state.locked {
            return;
        }
        let state = self.state;
        let row = &state.rows[index];
        let len = state.rows.len();
        let (delete, up, down) = self.ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Delete),
                input.consume_key(Modifiers::ALT, Key::ArrowUp),
                input.consume_key(Modifiers::ALT, Key::ArrowDown),
            )
        });
        if delete {
            self.intents.push(Intent::Remove(row.id));
        }
        if up && let Some(to) = step_index(len, index, true) {
            self.intents.push(Intent::MoveTo { id: row.id, to });
        }
        if down && let Some(to) = step_index(len, index, false) {
            self.intents.push(Intent::MoveTo { id: row.id, to });
        }
    }

    /// Right-click (or the Menu key on a focused row).
    fn menu(&mut self, index: usize, response: &egui::Response) {
        let state = self.state;
        let row = &state.rows[index];
        let list = entries(row.kind, &row.menu);
        if list.is_empty() {
            return;
        }
        let open = if response.secondary_clicked()
            || (response.has_focus() && self.ui.input(|input| input.key_pressed(Key::Menu)))
        {
            Some(egui::SetOpenCommand::Bool(true))
        } else if response.clicked() {
            Some(egui::SetOpenCommand::Bool(false))
        } else {
            None
        };
        let metrics = self.metrics;
        let tr = self.tr;
        let id = row.id;
        let mut picked: Vec<Intent> = Vec::new();
        egui::Popup::context_menu(response)
            .open_memory(open)
            .show(|ui| {
                ui.set_min_width(metrics.px(kit::RUN_MENU_W));
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (position, entry) in list.iter().enumerate() {
                    let label = match entry.text {
                        Text::Id(key) => tr.t(key),
                        Text::Raw(text) => text.to_owned(),
                        Text::Model(name) => {
                            tr.t_args("run-template-item", &[("name", name.to_owned())])
                        }
                    };
                    let Some(action) = entry.action else {
                        menu_heading(ui, metrics, &label);
                        continue;
                    };
                    let pressed = kit::menu_item(
                        ui,
                        metrics,
                        position,
                        kit::MenuItem {
                            label: &label,
                            check: entry.check,
                            enabled: true,
                            width: kit::RUN_MENU_W,
                            separator: false,
                        },
                    )
                    .intent
                    .is_some();
                    if pressed {
                        picked.push(action.intent(id));
                        ui.close();
                    }
                }
            });
        self.intents.extend(picked);
    }

    fn add_buttons(&mut self, rect: Rect, section: Option<i64>, dashed: bool) {
        let metrics = self.metrics;
        let gap = metrics.px(kit::CHOICE_GAP);
        let width = (rect.width() - gap * 2.0) / 3.0;
        for (slot, (library, key)) in [
            (Library::Songs, "run-add-song"),
            (Library::Media, "run-add-media"),
            (Library::Slides, "run-add-slide"),
        ]
        .into_iter()
        .enumerate()
        {
            let button = Rect::from_min_size(
                Pos2::new(rect.left() + (width + gap) * slot as f32, rect.top()),
                Vec2::new(width, rect.height()),
            );
            let label = self.tr.t(key);
            let id = self.ui.scope_id().with(("run-add", section, key));
            let response = self.ui.interact(
                button,
                id,
                if self.enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, self.enabled, label.clone())
            });
            let response = if self.enabled {
                response.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                response
            };
            let hot = self.enabled && (response.hovered() || response.has_focus());
            let radius = CornerRadius::same(metrics.radius(kit::RADIUS));
            let painter = self.ui.painter();
            painter.rect_filled(button, radius, if hot { kit::HOVER } else { kit::CONTROL });
            let stroke = Stroke::new(
                1.0,
                if response.has_focus() {
                    kit::ACCENT
                } else {
                    kit::CONTROL_BORDER
                },
            );
            if dashed && !response.has_focus() {
                for edge in [
                    [button.left_top(), button.right_top()],
                    [button.right_top(), button.right_bottom()],
                    [button.right_bottom(), button.left_bottom()],
                    [button.left_bottom(), button.left_top()],
                ] {
                    painter.extend(Shape::dashed_line(
                        &edge,
                        stroke,
                        metrics.px(3.0),
                        metrics.px(2.0),
                    ));
                }
            } else {
                painter.rect_stroke(button, radius, stroke, StrokeKind::Inside);
            }
            kit::paint_text(
                self.ui,
                button.shrink2(Vec2::new(metrics.px(2.0), 0.0)),
                &label,
                kit::semibold(metrics.px(kit::FONT_SMALL)),
                if self.enabled {
                    kit::TEXT_SOFT
                } else {
                    kit::DIM
                },
                Align2::CENTER_CENTER,
            );
            if self.enabled && response.clicked() {
                self.intents.push(Intent::Add { section, library });
            }
            if let Some(section) = section
                && response.has_focus()
                && let Some(index) = self.state.rows.iter().position(|row| row.id == section)
            {
                *self.next_expanded = Some(index);
            }
        }
    }

    /// While a row is dragged: a line where it would land, or an outline on the section it
    /// would enter. The list scrolls when the pointer is near its edge.
    fn drag_feedback(&mut self, from: i64, pointer: Option<Pos2>) {
        let Some(pos) = pointer else { return };
        let Some(index) = self.state.rows.iter().position(|row| row.id == from) else {
            *self.next_drag = None;
            return;
        };
        let metrics = self.metrics;
        let dragged_section = self.sections[index];
        let at = drop_at(&self.placement.rows, self.sections, dragged_section, pos);
        let moves = drop_index(self.sections, index, at).is_some();
        let stroke = Stroke::new(2.0, if moves { kit::ACCENT } else { kit::DIM });
        match at {
            DropAt::Into(header) => {
                let rect = self.placement.rows[header].row;
                self.ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(metrics.radius(kit::RADIUS_LG)),
                    stroke,
                    StrokeKind::Inside,
                );
            }
            DropAt::Before(target) => {
                let row = self.placement.rows[target].row;
                let y = row.top() - metrics.px(kit::RUN_ROW_GAP) * 0.5;
                self.ui.painter().line_segment(
                    [Pos2::new(row.left(), y), Pos2::new(row.right(), y)],
                    stroke,
                );
            }
            DropAt::End => {
                if let Some(last) = self.placement.rows.last() {
                    let y =
                        last.add.unwrap_or(last.row).bottom() + metrics.px(kit::RUN_ROW_GAP) * 0.5;
                    self.ui.painter().line_segment(
                        [
                            Pos2::new(last.row.left(), y),
                            Pos2::new(last.row.right(), y),
                        ],
                        stroke,
                    );
                }
            }
        }
        let edge = metrics.px(kit::RUN_DRAG_SCROLL_EDGE);
        let clip = self.ui.clip_rect();
        let speed = metrics.px(12.0);
        if pos.y < clip.top() + edge {
            self.ui.scroll_with_delta(Vec2::new(0.0, speed));
        } else if pos.y > clip.bottom() - edge {
            self.ui.scroll_with_delta(Vec2::new(0.0, -speed));
        }
        self.ui.ctx().request_repaint();
    }
}

/// A gear: a ring with eight teeth, turned by `angle` radians.
fn gear(painter: &egui::Painter, center: Pos2, radius: f32, angle: f32, stroke: Stroke) {
    painter.circle_stroke(center, radius * 0.62, stroke);
    painter.circle_stroke(center, radius * 0.22, stroke);
    for tooth in 0..8 {
        let a = angle + tooth as f32 * std::f32::consts::TAU / 8.0;
        let dir = Vec2::new(a.cos(), a.sin());
        painter.line_segment(
            [center + dir * (radius * 0.62), center + dir * radius],
            Stroke::new(stroke.width * 1.6, stroke.color),
        );
    }
}

/// What the gear's menu holds. Returns what the operator chose.
fn auto_menu(ui: &mut egui::Ui, metrics: Metrics, tr: &Tr, id: i64, auto: AutoMenu) -> Vec<Intent> {
    let mut intents = Vec::new();
    ui.set_min_width(metrics.px(kit::RUN_AUTO_MENU_W));
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let gap = metrics.px(kit::PAD);
    let label = |ui: &mut egui::Ui, key: &str| {
        ui.add_space(gap * 0.5);
        ui.label(
            egui::RichText::new(tr.t(key))
                .font(kit::regular(metrics.px(kit::FONT_SMALL)))
                .color(kit::MUTED),
        );
        ui.add_space(gap * 0.25);
    };
    ui.add_space(gap * 0.5);
    ui.label(
        egui::RichText::new(tr.t("auto-title"))
            .font(kit::semibold(metrics.px(kit::FONT_BODY)))
            .color(kit::TEXT),
    );
    ui.label(
        egui::RichText::new(tr.t_args("auto-count", &[("n", auto.steps.to_string())]))
            .font(kit::regular(metrics.px(kit::FONT_SMALL)))
            .color(kit::MUTED),
    );

    label(ui, "auto-secs");
    let presets = AUTO_SECS_PRESETS;
    let labels: Vec<String> = presets
        .iter()
        .map(|secs| tr.t_args("auto-secs-value", &[("seconds", secs.to_string())]))
        .collect();
    let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let chosen = presets.iter().position(|secs| *secs == auto.secs);
    let width = kit::RUN_AUTO_MENU_W - kit::RUN_AUTO_NUMBER_W - kit::CHOICE_GAP;
    let mut custom_intent = None;
    ui.horizontal(|ui| {
        let grid = kit::choice_grid(
            ui,
            metrics,
            ("auto-secs", id),
            kit::ChoiceGrid {
                labels: &label_refs,
                selected: chosen,
                columns: label_refs.len(),
                enabled: true,
                width,
            },
        );
        if let Some(kit::ChoiceIntent::Choose(index)) = grid.intent {
            intents.push(Intent::AutoSecs {
                id,
                secs: presets[index],
            });
        }
        ui.add_space(metrics.px(kit::CHOICE_GAP));
        let key = ui.scope_id().with(("auto-secs-text", id));
        let mut text: String = ui
            .data(|data| data.get_temp(key))
            .unwrap_or_else(|| auto.secs.to_string());
        let field = kit::text_field(
            ui,
            metrics,
            ("auto-secs-number", id),
            kit::TextField {
                text: &mut text,
                hint: "",
                enabled: true,
                on: chosen.is_none(),
                width: kit::RUN_AUTO_NUMBER_W,
                password: false,
            },
        );
        match field.intent {
            Some(kit::TextIntent::Changed) => {
                ui.data_mut(|data| data.insert_temp(key, text));
            }
            Some(kit::TextIntent::Committed) => {
                custom_intent = super::announcements::parse_secs(&text);
                ui.data_mut(|data| data.remove::<String>(key));
            }
            None => {}
        }
    });
    if let Some(secs) = custom_intent {
        intents.push(Intent::AutoSecs { id, secs });
    }

    label(ui, "auto-end");
    let ends = [tr.t("auto-once"), tr.t("auto-loop")];
    let end_refs: Vec<&str> = ends.iter().map(String::as_str).collect();
    let grid = kit::choice_grid(
        ui,
        metrics,
        ("auto-end", id),
        kit::ChoiceGrid {
            labels: &end_refs,
            selected: Some(usize::from(auto.looping)),
            columns: 2,
            enabled: true,
            width: kit::RUN_AUTO_MENU_W,
        },
    );
    if let Some(kit::ChoiceIntent::Choose(index)) = grid.intent {
        intents.push(Intent::AutoLoop {
            id,
            looping: index == 1,
        });
    }

    label(ui, "auto-transition");
    let kinds = [
        AutoTransition::Cut,
        AutoTransition::Fade,
        AutoTransition::Slide,
    ];
    let names = [
        tr.t("auto-tr-cut"),
        tr.t("auto-tr-fade"),
        tr.t("auto-tr-slide"),
    ];
    let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let grid = kit::choice_grid(
        ui,
        metrics,
        ("auto-transition", id),
        kit::ChoiceGrid {
            labels: &name_refs,
            selected: kinds.iter().position(|kind| *kind == auto.transition),
            columns: 3,
            enabled: true,
            width: kit::RUN_AUTO_MENU_W,
        },
    );
    if let Some(kit::ChoiceIntent::Choose(index)) = grid.intent {
        intents.push(Intent::AutoTransition {
            id,
            transition: kinds[index],
        });
    }
    if auto.transition == AutoTransition::Slide {
        ui.add_space(gap * 0.25);
        ui.label(
            egui::RichText::new(tr.t("auto-slide-note"))
                .font(kit::regular(metrics.px(kit::FONT_SMALL)))
                .color(kit::MUTED),
        );
    }

    ui.add_space(gap);
    let (text, role, enabled) = if auto.running {
        (tr.t("auto-stop"), kit::ButtonRole::Close, true)
    } else {
        (tr.t("auto-start"), kit::ButtonRole::Save, auto.steps > 0)
    };
    let button = kit::role_button(
        ui,
        metrics,
        ("auto-go", id),
        kit::RoleButton {
            label: &text,
            role,
            enabled,
            width: kit::RUN_AUTO_MENU_W,
        },
    );
    if button.intent == Some(kit::RoleIntent::Press) {
        intents.push(if auto.running {
            Intent::AutoStop
        } else {
            Intent::AutoStart(id)
        });
        ui.close();
    }
    if !auto.running && auto.steps == 0 {
        ui.add_space(gap * 0.25);
        ui.label(
            egui::RichText::new(tr.t("auto-section-empty"))
                .font(kit::regular(metrics.px(kit::FONT_SMALL)))
                .color(kit::MUTED),
        );
    }
    ui.add_space(gap * 0.5);
    intents
}

#[derive(Clone, Copy)]
enum ControlGlyph {
    Up,
    Down,
    Remove,
}

fn menu_heading(ui: &mut egui::Ui, metrics: Metrics, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(metrics.px(kit::RUN_MENU_W), metrics.px(kit::MENU_ITEM_H)),
        Sense::hover(),
    );
    kit::paint_text(
        ui,
        rect.shrink2(Vec2::new(metrics.px(kit::PAD), 0.0)),
        text,
        kit::semibold(metrics.px(kit::FONT_SMALL)),
        kit::MUTED,
        Align2::LEFT_CENTER,
    );
}

/// The confirmation, over a dimmed window. Esc answers no.
fn dialog(
    ctx: &egui::Context,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    confirm: Confirm,
    intents: &mut Vec<Intent>,
) {
    let screen = ctx.content_rect();
    let (title, body, yes) = match confirm {
        Confirm::Overwrite => (
            tr.t("run-overwrite-title"),
            tr.t_args(
                "run-overwrite-body",
                &[("name", state.template.unwrap_or_default().to_owned())],
            ),
            tr.t("run-overwrite-yes"),
        ),
        Confirm::RemoveLive => (
            tr.t("run-remove-live-title"),
            tr.t("run-remove-live-body"),
            tr.t("run-remove-live-yes"),
        ),
    };
    if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
        intents.push(Intent::ConfirmNo);
    }
    egui::Area::new(Id::NULL.with("run-order-confirm"))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let backdrop = ui.interact(
                screen,
                Id::NULL.with("run-order-confirm-backdrop"),
                Sense::click_and_drag(),
            );
            ui.painter()
                .rect_filled(backdrop.rect, CornerRadius::ZERO, kit::BACKDROP);
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(screen));
            let ui = &mut inner;
            let shown = kit::confirm_dialog(
                ui,
                metrics,
                "run-order-confirm",
                kit::ConfirmDialog {
                    title: &title,
                    body: &body,
                    confirm_label: &yes,
                    cancel_label: &tr.t("run-confirm-no"),
                    enabled: true,
                    confirm_on: true,
                },
            );
            match shown.intent {
                Some(kit::ConfirmIntent::Confirm) => intents.push(Intent::ConfirmYes),
                Some(kit::ConfirmIntent::Cancel) => intents.push(Intent::ConfirmNo),
                None => {}
            }
        });
}

mod checklist;

#[cfg(test)]
mod tests;
