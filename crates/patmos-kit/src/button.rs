//! Menu-bar root, menu entry, shortcut button and choice grid.
//!
//! Each allocates a rectangle from [`Metrics`] and the caller's width. The label is ellipsized,
//! so idle, on, disabled and a long label share one rectangle.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Color32, Pos2, Rect, Vec2};

use super::buttons;
use super::buttons::KEY_W;
use super::draw::{self, ClickKind};
use super::tokens::{TextRole, radius, size, space};
use super::{Metrics, Response};

pub const MARK_W: f32 = 14.0;

pub const CARET_SIZE: f32 = 7.0;
pub const MENU_ITEM_H: f32 = 30.0;
/// An entry with an icon and a line under its name.
pub const MENU_DETAIL_H: f32 = 48.0;
pub const MENU_SEPARATOR_GAP: f32 = super::space::XS;
/// A menu's two-line header, above its hairline.
pub const MENU_HEADER_H: f32 = 44.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootIntent {
    Press,
}

/// A root item of the menu bar: flat text and optionally a caret, with a soft pill on hover and
/// while open.
#[derive(Clone, Copy, Debug)]
pub struct MenuRoot<'a> {
    pub label: &'a str,
    /// Its menu or panel is open: the caret points up when [`Self::caret`] is true.
    pub open: bool,
    /// Soft blue: chosen, open, or "nothing picked yet".
    pub on: bool,
    /// When true, a caret is centred with the label (the gallery). When false, only the label
    /// is drawn, left-aligned (the in-window menu strip).
    pub caret: bool,
    /// Width and height at scale 1.
    pub width: f32,
    pub height: f32,
    pub radius: u8,
}

pub fn menu_root(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    root: MenuRoot<'_>,
) -> Response<RootIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(root.width), metrics.px(root.height));
        let (rect, state) = draw::allocate_interact(ui, size, true, root.label);
        let mut colors = buttons::lit_state(true, root.on, false, &state);
        // Flat: no border. A soft pill under the pointer, and a tinted one while open or chosen.
        let pill = if root.on {
            Some(colors.fill)
        } else if state.hover_t > 0.0 {
            Some(ui.theme().surface.hover.gamma_multiply(state.hover_t))
        } else {
            None
        };
        let pill_rect = if root.radius == 0 {
            rect
        } else {
            rect.shrink2(Vec2::new(0.0, metrics.space(space::XXS)))
        };
        if let Some(fill) = pill {
            ui.painter()
                .rect_filled(pill_rect, metrics.radius(root.radius), fill);
        }
        draw::focus_ring(ui, metrics, pill_rect, metrics.radius(root.radius), &state);
        if !root.on {
            colors.mark = ui.theme().text.step;
        }
        let font = metrics.font(TextRole::Body);
        let caret_w = if root.caret {
            metrics.px(size::ICON_SM)
        } else {
            0.0
        };
        let inner = rect.shrink2(Vec2::new(metrics.px(space::SM), metrics.space(space::XS)));
        let room = (inner.width() - caret_w).max(0.0);
        let text_w = ui
            .painter()
            .layout_no_wrap(root.label.to_owned(), font.clone(), colors.text)
            .size()
            .x
            .min(room);
        let left = if root.caret {
            // The label and its caret sit together in the middle.
            inner.center().x - (text_w + caret_w) * 0.5
        } else {
            inner.left()
        };
        draw::paint_text(
            ui,
            Rect::from_min_size(
                Pos2::new(left, inner.top()),
                Vec2::new(text_w, inner.height()),
            ),
            root.label,
            font,
            colors.text,
            Align2::LEFT_CENTER,
        );
        if root.caret {
            draw::caret_mark(
                ui.painter(),
                Pos2::new(left + text_w + caret_w * 0.5, inner.center().y),
                metrics.px(CARET_SIZE),
                root.open,
                colors.mark,
            );
        }
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(RootIntent::Press),
            },
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemIntent {
    Press,
}

/// One entry of a menu. Left-aligned. `check` reserves a column for a tick (a view toggle).
/// A value and a caret sit on the right, inside the same rectangle.
#[derive(Clone, Copy, Debug)]
pub struct MenuItem<'a> {
    pub label: &'a str,
    /// A shortcut hint on the right, small and muted.
    pub key: Option<&'a str>,
    /// The current choice, muted, to the left of the caret. A long one ellipsizes.
    pub value: Option<&'a str>,
    pub check: Option<bool>,
    pub enabled: bool,
    /// Width at scale 1. Height is [`MENU_ITEM_H`].
    pub width: f32,
    /// A hairline above the entry starts a new group.
    pub separator: bool,
    /// Draws the label in the danger red: closing or deleting something. Red is for nothing else.
    pub danger: bool,
    /// A caret on the right: the entry opens a submenu.
    pub caret: bool,
}

/// A menu's header: what the menu acts on (`title`, strong) and a detail under it (muted), then
/// a hairline. It does nothing when pressed. Its rectangle never depends on the text.
pub fn menu_header(ui: &mut egui::Ui, metrics: Metrics, width: f32, title: &str, detail: &str) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(metrics.px(width), metrics.px(MENU_HEADER_H)),
        egui::Sense::hover(),
    );
    let text = rect.shrink2(Vec2::new(metrics.px(space::MD), 0.0));
    let (top, bottom) = text.split_top_bottom_at_fraction(0.5);
    let theme = ui.theme();
    draw::paint_text(
        ui,
        top,
        title,
        metrics.strong(TextRole::Small),
        theme.text.primary,
        Align2::LEFT_BOTTOM,
    );
    draw::paint_text(
        ui,
        bottom,
        detail,
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_TOP,
    );
    menu_separator(ui, metrics, width);
}

/// The hairline that starts a new group of menu entries, with its gap above and below.
pub fn menu_separator(ui: &mut egui::Ui, metrics: Metrics, width: f32) {
    let gap = metrics.px(MENU_SEPARATOR_GAP);
    let (line, _) = ui.allocate_exact_size(
        Vec2::new(metrics.px(width), gap * 2.0 + 1.0),
        egui::Sense::hover(),
    );
    ui.painter().hline(
        line.x_range().shrink(metrics.px(space::MD)),
        line.center().y,
        egui::Stroke::new(1.0, ui.theme().border.subtle),
    );
}

pub fn menu_item(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    item: MenuItem<'_>,
) -> Response<ItemIntent> {
    draw::in_id(ui, id, |ui| {
        if item.separator {
            menu_separator(ui, metrics, item.width);
        }
        let size = Vec2::new(metrics.px(item.width), metrics.px(MENU_ITEM_H));
        let (rect, state) = draw::allocate_interact(ui, size, item.enabled, item.label);
        let colors = buttons::lit_state(item.enabled, false, false, &state);
        if item.enabled && state.hover_t > 0.0 {
            ui.painter().rect_filled(
                rect,
                metrics.radius(radius::MD),
                colors.fill.gamma_multiply(state.hover_t),
            );
        }
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::MD), &state);
        let mut text = rect.shrink2(Vec2::new(metrics.px(space::MD), 0.0));
        if let Some(on) = item.check {
            let mark_w = metrics.px(MARK_W);
            if on {
                draw::paint_text(
                    ui,
                    Rect::from_min_size(text.left_top(), Vec2::new(mark_w, text.height())),
                    "✓",
                    metrics.font(TextRole::Caption),
                    ui.theme().accent.base,
                    Align2::CENTER_CENTER,
                );
            }
            text.min.x += mark_w + metrics.px(space::SM);
        }
        // From the right: caret, then the value, then the shortcut. A row with only a shortcut
        // keeps the layout it had before the value and the caret existed.
        if item.caret {
            let caret_w = super::icon::icon_size(metrics);
            super::icon::paint_icon(
                ui,
                Rect::from_min_max(Pos2::new(text.right() - caret_w, text.top()), text.max),
                super::icon::Icon::CaretRight,
                metrics,
                if item.enabled {
                    ui.theme().text.soft
                } else {
                    colors.text
                },
            );
            text.max.x -= caret_w + metrics.px(space::XS);
        }
        if let Some(value) = item.value.filter(|value| !value.is_empty()) {
            let font = metrics.font(TextRole::Small);
            let max_w = (text.width() * 0.5).max(0.0);
            let value_w = ui
                .painter()
                .layout_no_wrap(value.to_owned(), font.clone(), ui.theme().text.muted)
                .size()
                .x
                .min(max_w);
            let color = if item.enabled {
                ui.theme().text.muted
            } else {
                colors.text
            };
            draw::paint_text(
                ui,
                Rect::from_min_max(Pos2::new(text.right() - value_w, text.top()), text.max),
                value,
                font,
                color,
                Align2::RIGHT_CENTER,
            );
            text.max.x -= value_w + metrics.px(space::SM);
        }
        if let Some(key) = item.key {
            let font = metrics.font(TextRole::Small);
            let key_w = ui
                .painter()
                .layout_no_wrap(key.to_owned(), font.clone(), colors.text)
                .size()
                .x
                .min(text.width() * 0.5);
            draw::paint_text(
                ui,
                Rect::from_min_max(Pos2::new(text.right() - key_w, text.top()), text.max),
                key,
                font,
                if item.enabled {
                    ui.theme().text.muted
                } else {
                    colors.text
                },
                Align2::RIGHT_CENTER,
            );
            text.max.x -= key_w + metrics.px(space::SM);
        }
        let label = if item.enabled && item.danger {
            ui.theme().tones.danger.fill
        } else {
            colors.text
        };
        draw::paint_text(
            ui,
            text,
            item.label,
            metrics.font(TextRole::Body),
            label,
            Align2::LEFT_CENTER,
        );
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(ItemIntent::Press),
            },
        }
    })
}

/// A menu entry that says what it makes: an icon, the name and a muted line under it.
pub fn menu_detail_item(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    icon: super::icon::Icon,
    label: &str,
    detail: &str,
    width: f32,
) -> Response<ItemIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(width), metrics.px(MENU_DETAIL_H));
        let (rect, state) = draw::allocate_interact(ui, size, true, label);
        let colors = buttons::lit_state(true, false, false, &state);
        if state.hover_t > 0.0 {
            ui.painter().rect_filled(
                rect,
                metrics.radius(radius::MD),
                colors.fill.gamma_multiply(state.hover_t),
            );
        }
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::MD), &state);
        let mut text = rect.shrink2(Vec2::new(metrics.px(space::MD), metrics.px(space::XS)));
        let side = super::icon::icon_size(metrics);
        super::icon::paint_icon(
            ui,
            Rect::from_min_size(text.min, Vec2::new(side, text.height())),
            icon,
            metrics,
            ui.theme().text.soft,
        );
        text.min.x += side + metrics.px(space::MD);
        let (above, below) = text.split_top_bottom_at_fraction(0.55);
        draw::paint_text(
            ui,
            above,
            label,
            metrics.strong(TextRole::Body),
            colors.text,
            Align2::LEFT_CENTER,
        );
        let muted = ui.theme().text.muted;
        draw::paint_text(
            ui,
            below,
            detail,
            metrics.font(TextRole::Small),
            muted,
            Align2::LEFT_CENTER,
        );
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(ItemIntent::Press),
            },
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutIntent {
    Press,
}

/// A system shortcut of the menu bar. The key is small above its label. The side inset
/// matches the corner, so the words stay inside the round.
#[derive(Clone, Copy, Debug)]
pub struct ShortcutButton<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Warm colours while on, for "yellow while something is on air".
    pub warm: bool,
    /// Width at scale 1. Height is [`size::CONTROL`].
    pub width: f32,
    /// The one weighted most (Auto): keeps its outline at rest.
    pub strong: bool,
}

pub fn shortcut_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    button: ShortcutButton<'_>,
) -> Response<ShortcutIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(button.width), metrics.px(size::CONTROL));
        let label_text = format!("{} {}", button.key, button.label);
        let (rect, state) = draw::allocate_interact(ui, size, button.enabled, &label_text);
        let colors = buttons::lit_state(button.enabled, button.on, button.warm, &state);
        // Flat at rest, so the row reads as a tray; Auto keeps its outline, a lit one its fill.
        // The corner and the side inset are the same small step, so the label stays inside the round.
        let resting = button.enabled && !button.on && state.hover_t <= 0.0;
        if resting && !button.strong {
            // nothing under it
        } else if resting {
            draw::paint_control(
                ui,
                rect,
                metrics.radius(radius::SM),
                ui.theme().surface.control,
                ui.theme().border.control,
            );
        } else if button.on || button.strong {
            draw::paint_control(
                ui,
                rect,
                metrics.radius(radius::SM),
                colors.fill,
                colors.border,
            );
        } else {
            // Flat at rest: the hover fill fades in from nothing.
            draw::paint_control(
                ui,
                rect,
                metrics.radius(radius::SM),
                colors.fill.gamma_multiply(state.hover_t),
                colors.border.gamma_multiply(state.hover_t),
            );
        }
        draw::focus_ring(ui, metrics, rect, metrics.radius(radius::SM), &state);
        let inner = rect.shrink2(Vec2::new(metrics.px(space::XS), metrics.space(space::XS)));
        let key_h = inner.height() * 0.4;
        let key = Rect::from_min_size(inner.min, Vec2::new(inner.width(), key_h));
        let label = Rect::from_min_max(Pos2::new(inner.left(), key.bottom()), inner.max);
        // The key sits on a small cap.
        let cap_w = metrics.px(KEY_W).min(inner.width());
        let cap = Rect::from_center_size(key.center(), Vec2::new(cap_w, key.height()));
        ui.painter().rect_filled(
            cap,
            metrics.radius(radius::SM),
            if button.enabled {
                ui.theme().surface.keycap
            } else {
                ui.theme().surface.keycap_dim
            },
        );
        draw::paint_text(
            ui,
            key,
            button.key,
            metrics.font(TextRole::Key),
            colors.mark,
            Align2::CENTER_CENTER,
        );
        draw::paint_text(
            ui,
            label,
            button.label,
            metrics.font(TextRole::Small),
            colors.text,
            Align2::CENTER_CENTER,
        );
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(ShortcutIntent::Press),
            },
        }
    })
}

/// A command of the bottom bar: a key cap, then its word. Flat; hover fades a fill in under the
/// whole command. The rectangle is `widest`'s width, so a second label ("Descongelar") moves
/// nothing.
#[derive(Clone, Copy, Debug)]
pub struct CommandKey<'a> {
    pub key: &'a str,
    pub word: &'a str,
    /// The widest word this command ever shows. Sets the width.
    pub widest: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Warm colours while on, for "yellow while something is on air".
    pub warm: bool,
    /// Height at scale 1: the bar's, so the whole height is the click target.
    pub height: f32,
    /// One line: what the command does, or why it is dimmed. Empty shows nothing.
    pub tip: &'a str,
    /// Ink of the word while the command is enabled. `None` keeps the usual grey.
    pub word_ink: Option<Color32>,
}

/// The key cap of a [`CommandKey`], at scale 1. A longer key text widens it.
pub const COMMAND_CAP_W: f32 = 24.0;
pub const COMMAND_CAP_H: f32 = 18.0;

fn command_cap_w(ui: &egui::Ui, metrics: Metrics, key: &str) -> f32 {
    if key.is_empty() {
        return 0.0;
    }
    let text = ui
        .painter()
        .layout_no_wrap(key.to_owned(), metrics.font(TextRole::Key), Color32::WHITE)
        .size()
        .x;
    metrics
        .px(COMMAND_CAP_W)
        .max(text + metrics.space(space::SM) * 2.0)
}

/// Width in points a [`CommandKey`] takes.
pub fn command_key_width(ui: &egui::Ui, metrics: Metrics, command: &CommandKey<'_>) -> f32 {
    let word = ui
        .painter()
        .layout_no_wrap(
            command.widest.to_owned(),
            metrics.font(TextRole::Small),
            Color32::WHITE,
        )
        .size()
        .x;
    let cap = command_cap_w(ui, metrics, command.key);
    let gap = if command.key.is_empty() || command.widest.is_empty() {
        0.0
    } else {
        metrics.space(space::SM)
    };
    (cap + gap + word + metrics.space(space::SM) * 2.0).ceil()
}

pub fn command_key(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    command: CommandKey<'_>,
) -> Response<ShortcutIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(
            command_key_width(ui, metrics, &command),
            metrics.px(command.height),
        );
        let label_text = if command.key.is_empty() {
            command.word.to_owned()
        } else {
            format!("{} {}", command.key, command.word)
        };
        let tip = Some(command.tip);
        let (rect, state) = draw::allocate_explained(ui, size, command.enabled, &label_text, tip);
        let theme = ui.theme();
        let colors = buttons::lit_state(command.enabled, command.on, command.warm, &state);
        // The hover fill, inset so it reads as a soft key under the pointer.
        let hover = rect.shrink2(Vec2::new(0.0, metrics.space(space::XS)));
        if command.enabled && state.hover_t > 0.0 {
            ui.painter().rect_filled(
                hover,
                metrics.radius(radius::SM),
                theme.surface.hover.gamma_multiply(state.hover_t),
            );
        }
        draw::focus_ring(ui, metrics, hover, metrics.radius(radius::SM), &state);
        let cap_w = command_cap_w(ui, metrics, command.key);
        let cap = Rect::from_min_size(
            Pos2::new(
                rect.left() + metrics.space(space::SM),
                rect.center().y - metrics.px(COMMAND_CAP_H) * 0.5,
            ),
            Vec2::new(cap_w, metrics.px(COMMAND_CAP_H)),
        );
        let word_left = if command.key.is_empty() {
            rect.left() + metrics.space(space::SM)
        } else {
            cap.right() + metrics.space(space::SM)
        };
        let (fill, border, key_ink, word_ink) = if !command.enabled {
            (
                theme.surface.keycap_dim,
                theme.border.subtle,
                theme.text.disabled,
                theme.text.disabled,
            )
        } else if command.on && command.warm {
            (colors.fill, colors.border, colors.mark, theme.text.primary)
        } else if command.on {
            (
                theme.accent.base,
                theme.accent.base,
                theme.accent.on,
                theme.text.primary,
            )
        } else {
            (
                theme.surface.keycap,
                theme.border.control,
                theme.text.soft,
                command.word_ink.unwrap_or(theme.text.soft),
            )
        };
        if !command.key.is_empty() {
            draw::paint_control(ui, cap, metrics.radius(radius::SM), fill, border);
            draw::paint_text(
                ui,
                cap,
                command.key,
                metrics.font(TextRole::Key),
                key_ink,
                Align2::CENTER_CENTER,
            );
        }
        let word = Rect::from_min_max(Pos2::new(word_left, rect.top()), rect.max);
        draw::paint_text(
            ui,
            word,
            command.word,
            metrics.font(TextRole::Small),
            word_ink,
            Align2::LEFT_CENTER,
        );
        Response {
            rect,
            intent: match state.click() {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(ShortcutIntent::Press),
            },
        }
    })
}

/// Equal pick-one buttons. `columns` is the caller's column count (at least one).
/// A click reports that index; the caller decides whether choosing it again clears it.
#[derive(Clone, Copy, Debug)]
pub struct ChoiceGrid<'a> {
    pub labels: &'a [&'a str],
    /// `None` when nothing is chosen. An index past the end paints every button off.
    pub selected: Option<usize>,
    pub columns: usize,
    pub enabled: bool,
    /// Per cell. Empty means every cell follows [`Self::enabled`]. A shorter slice
    /// treats a missing cell as [`Self::enabled`]. A dimmed cell keeps its rectangle.
    pub item_enabled: &'a [bool],
    /// Total width at scale 1. Buttons share it; a short last row does not stretch.
    pub width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceIntent {
    Choose(usize),
}

pub fn choice_grid(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    grid: ChoiceGrid<'_>,
) -> Response<ChoiceIntent> {
    choices(ui, metrics, id, grid, false)
}

/// A [`choice_grid`] that is a list of things, such as songs: the arrow keys go from one to the
/// next, stay inside it and scroll to it ([`crate::arrows`]).
pub fn choice_list(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    grid: ChoiceGrid<'_>,
) -> Response<ChoiceIntent> {
    choices(ui, metrics, id, grid, true)
}

fn choices(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    grid: ChoiceGrid<'_>,
    list: bool,
) -> Response<ChoiceIntent> {
    draw::in_id(ui, id, |ui| {
        let columns = grid.columns.max(1);
        let cell_id = ui.scope_id();
        let moved = list
            .then(|| {
                crate::arrows::moved(ui, cell_id, grid.labels.len(), columns, |index| {
                    cell_id.with(("choice-cell", index))
                })
            })
            .flatten();
        let count = grid.labels.len();
        let button_h = metrics.px(size::CONTROL);
        let rows = count.div_ceil(columns);
        let button_w = (metrics.px(grid.width) / columns as f32).max(0.0);
        let total_h = button_h * rows as f32;
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(metrics.px(grid.width), total_h),
            egui::Sense::hover(),
        );
        // One joined well, as the wireframes draw a pick-one: the chosen cell is a soft accent
        // fill with an accent outline, the others are plain text on the well.
        let theme = ui.theme();
        if count > 0 {
            draw::paint_control(
                ui,
                rect,
                metrics.radius(radius::MD),
                theme.surface.control,
                theme.border.control,
            );
        }
        let inset = metrics.px(2.0);
        let mut intent = None;
        for (index, label) in grid.labels.iter().enumerate() {
            let column = index % columns;
            let row = index / columns;
            let cell = Rect::from_min_size(
                Pos2::new(
                    rect.left() + column as f32 * button_w,
                    rect.top() + row as f32 * button_h,
                ),
                Vec2::new(button_w, button_h),
            );
            let on = grid.selected == Some(index);
            let cell_on = grid.enabled && grid.item_enabled.get(index).copied().unwrap_or(true);
            let state = draw::interact(
                ui,
                cell,
                ui.scope_id().with(("choice-cell", index)),
                cell_on,
                label,
            );
            if list {
                crate::arrows::row(cell_id, index, columns, &state.response);
                if moved.is_some_and(|moved| moved.to == index) {
                    crate::arrows::reveal(ui, cell);
                }
            }
            let face = cell.shrink(inset);
            let corner = metrics.radius(radius::SM);
            if on {
                let fill = if cell_on {
                    theme.accent.bg
                } else {
                    theme.surface.control
                };
                let border = if cell_on {
                    theme.accent.base
                } else {
                    theme.border.control
                };
                draw::paint_control(ui, face, corner, fill, border);
            } else if state.hover_t > 0.0 {
                let hover = Color32::TRANSPARENT.lerp_to_gamma(theme.surface.hover, state.hover_t);
                ui.painter().rect_filled(face, corner, hover);
            }
            draw::focus_ring(ui, metrics, face, corner, &state);
            let ink = if !cell_on {
                theme.text.disabled
            } else if on {
                theme.text.primary
            } else {
                theme.text.soft
            };
            let size = metrics.px(TextRole::Body.size());
            let font = if on {
                super::tokens::semibold(size)
            } else {
                super::tokens::regular(size)
            };
            let text = draw::ellipsize(
                ui,
                label,
                font.clone(),
                (face.width() - inset * 4.0).max(0.0),
            );
            draw::paint_text(ui, face, &text, font, ink, Align2::CENTER_CENTER);
            if intent.is_none() && !matches!(state.click(), ClickKind::None) {
                intent = Some(ChoiceIntent::Choose(index));
            }
        }
        Response { rect, intent }
    })
}
