//! Command button, view toggle, rail button, section button, chip, menu button and role button.
//!
//! Each allocates a rectangle from [`Metrics`] and the caller's width. The label is ellipsized,
//! so idle, on, disabled and a long label share one rectangle.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::draw::{self, ClickKind};
use super::tokens::{
    self, CARET_SIZE, CARET_W, CHIP_H, COMMAND_H, GAP, KEY_H, KEY_W, MARK_W, MENU_ITEM_H,
    MENU_SEPARATOR_GAP, MENU_SIDE, PAD, RADIUS, SHORTCUT_PAD, TextRole, radius, space, surface,
};
use super::{Metrics, Response};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandIntent {
    Press,
}

#[derive(Clone, Copy, Debug)]
pub struct CommandButton<'a> {
    pub label: &'a str,
    pub key: Option<&'a str>,
    pub on: bool,
    pub enabled: bool,
    /// Warm colours while on, for "Preto".
    pub warm: bool,
    /// Reserves the on/off mark. Previous and next leave this false.
    pub toggle: bool,
    /// Width at scale 1. Height is [`COMMAND_H`].
    pub width: f32,
}

pub fn command_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    button: CommandButton<'_>,
) -> Response<CommandIntent> {
    let (rect, kind) = press(
        ui,
        metrics,
        id,
        Press {
            label: button.label,
            key: button.key,
            on: button.on,
            enabled: button.enabled,
            warm: button.warm,
            mark: button.toggle,
            width: button.width,
            height: COMMAND_H,
            font: TextRole::Body,
            radius: RADIUS,
        },
    );
    Response {
        rect,
        intent: match kind {
            ClickKind::None => None,
            ClickKind::Single | ClickKind::Double => Some(CommandIntent::Press),
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleIntent {
    Press,
}

#[derive(Clone, Copy, Debug)]
pub struct ViewToggle<'a> {
    pub label: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Width at scale 1.
    pub width: f32,
}

pub fn view_toggle(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    toggle: ViewToggle<'_>,
) -> Response<ToggleIntent> {
    let (rect, kind) = press(
        ui,
        metrics,
        id,
        Press {
            label: toggle.label,
            key: None,
            on: toggle.on,
            enabled: toggle.enabled,
            warm: false,
            mark: true,
            width: toggle.width,
            height: COMMAND_H,
            font: TextRole::Body,
            radius: RADIUS,
        },
    );
    Response {
        rect,
        intent: match kind {
            ClickKind::None => None,
            ClickKind::Single | ClickKind::Double => Some(ToggleIntent::Press),
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipIntent {
    Press,
}

#[derive(Clone, Copy, Debug)]
pub struct Chip<'a> {
    pub label: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Width at scale 1.
    pub width: f32,
}

pub fn chip(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    chip: Chip<'_>,
) -> Response<ChipIntent> {
    let (rect, kind) = press(
        ui,
        metrics,
        id,
        Press {
            label: chip.label,
            key: None,
            on: chip.on,
            enabled: chip.enabled,
            warm: false,
            mark: false,
            width: chip.width,
            height: CHIP_H,
            font: TextRole::Small,
            radius: 14,
        },
    );
    Response {
        rect,
        intent: match kind {
            ClickKind::None => None,
            ClickKind::Single | ClickKind::Double => Some(ChipIntent::Press),
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuIntent {
    Press,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuButton {
    pub enabled: bool,
    pub on: bool,
}

pub fn menu_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    button: MenuButton,
) -> Response<MenuIntent> {
    draw::in_id(ui, id, |ui| {
        let side = metrics.px(MENU_SIDE);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::splat(side), draw::sense(button.enabled));
        let response = draw::hand(button.enabled, response);
        let colors = draw::face(button.enabled, button.on, false, response.hovered());
        draw::paint_control(ui, rect, metrics.radius(RADIUS), colors.fill, colors.border);
        draw::menu_mark(ui.painter(), rect, colors.mark);
        Response {
            rect,
            intent: match draw::click_kind(button.enabled, &response) {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(MenuIntent::Press),
            },
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootIntent {
    Press,
}

/// A root item of the menu bar: flat text and a caret, with a soft pill on hover and while open.
#[derive(Clone, Copy, Debug)]
pub struct MenuRoot<'a> {
    pub label: &'a str,
    /// Its menu or panel is open: the caret points up.
    pub open: bool,
    /// Soft blue: chosen, open, or "nothing picked yet".
    pub on: bool,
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
        let (rect, response) = ui.allocate_exact_size(size, draw::sense(true));
        let response = draw::hand(true, response);
        let mut colors = draw::face(true, root.on, false, response.hovered());
        // Flat: no border. A soft pill under the pointer, and a tinted one while open or chosen.
        let pill = if root.on {
            Some(colors.fill)
        } else if response.hovered() {
            Some(tokens::HOVER)
        } else {
            None
        };
        if let Some(fill) = pill {
            let pill_rect = if root.radius == 0 {
                rect
            } else {
                rect.shrink2(Vec2::new(0.0, metrics.space(space::XXS)))
            };
            ui.painter()
                .rect_filled(pill_rect, metrics.radius(root.radius), fill);
        }
        if !root.on {
            colors.mark = tokens::STEP;
        }
        let font = metrics.font(TextRole::Body);
        let caret_w = metrics.px(CARET_W);
        let inner = rect.shrink2(Vec2::new(
            metrics.px(SHORTCUT_PAD),
            metrics.space(space::XS),
        ));
        let room = (inner.width() - caret_w).max(0.0);
        let text_w = ui
            .painter()
            .layout_no_wrap(root.label.to_owned(), font.clone(), colors.text)
            .size()
            .x
            .min(room);
        // The label and its caret sit together in the middle.
        let left = inner.center().x - (text_w + caret_w) * 0.5;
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
        draw::caret_mark(
            ui.painter(),
            Pos2::new(left + text_w + caret_w * 0.5, inner.center().y),
            metrics.px(CARET_SIZE),
            root.open,
            colors.mark,
        );
        Response {
            rect,
            intent: match draw::click_kind(true, &response) {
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
#[derive(Clone, Copy, Debug)]
pub struct MenuItem<'a> {
    pub label: &'a str,
    pub check: Option<bool>,
    pub enabled: bool,
    /// Width at scale 1. Height is [`MENU_ITEM_H`].
    pub width: f32,
    /// A hairline above the entry starts a new group.
    pub separator: bool,
}

pub fn menu_item(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    item: MenuItem<'_>,
) -> Response<ItemIntent> {
    draw::in_id(ui, id, |ui| {
        if item.separator {
            let gap = metrics.px(MENU_SEPARATOR_GAP);
            let (line, _) = ui.allocate_exact_size(
                Vec2::new(metrics.px(item.width), gap * 2.0 + 1.0),
                egui::Sense::hover(),
            );
            ui.painter().hline(
                line.x_range().shrink(metrics.px(PAD)),
                line.center().y,
                egui::Stroke::new(1.0, tokens::BORDER),
            );
        }
        let size = Vec2::new(metrics.px(item.width), metrics.px(MENU_ITEM_H));
        let (rect, response) = ui.allocate_exact_size(size, draw::sense(item.enabled));
        let response = draw::hand(item.enabled, response);
        let colors = draw::face(item.enabled, false, false, response.hovered());
        if item.enabled && response.hovered() {
            ui.painter()
                .rect_filled(rect, metrics.radius(RADIUS), colors.fill);
        }
        let mut text = rect.shrink2(Vec2::new(metrics.px(PAD), 0.0));
        if let Some(on) = item.check {
            let mark_w = metrics.px(MARK_W);
            if on {
                draw::paint_text(
                    ui,
                    Rect::from_min_size(text.left_top(), Vec2::new(mark_w, text.height())),
                    "✓",
                    metrics.font(TextRole::Caption),
                    tokens::ACCENT,
                    Align2::CENTER_CENTER,
                );
            }
            text.min.x += mark_w + metrics.px(GAP);
        }
        draw::paint_text(
            ui,
            text,
            item.label,
            metrics.font(TextRole::Body),
            colors.text,
            Align2::LEFT_CENTER,
        );
        Response {
            rect,
            intent: match draw::click_kind(item.enabled, &response) {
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

/// A system shortcut of the menu bar. The key is small above its label, so six of them and the
/// menu items share one bar at the design width.
#[derive(Clone, Copy, Debug)]
pub struct ShortcutButton<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub on: bool,
    pub enabled: bool,
    /// Warm colours while on, for "yellow while something is on air".
    pub warm: bool,
    /// Width at scale 1. Height is [`COMMAND_H`].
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
        let size = Vec2::new(metrics.px(button.width), metrics.px(COMMAND_H));
        let (rect, response) = ui.allocate_exact_size(size, draw::sense(button.enabled));
        let response = draw::hand(button.enabled, response);
        let colors = draw::face(button.enabled, button.on, button.warm, response.hovered());
        // Flat at rest, so six of them read as a tray; Auto keeps its outline, a lit one its fill.
        let resting = button.enabled && !button.on && !response.hovered();
        if resting && !button.strong {
            // nothing under it
        } else if resting {
            draw::paint_control(
                ui,
                rect,
                metrics.radius(RADIUS),
                tokens::CONTROL,
                tokens::CONTROL_BORDER,
            );
        } else {
            draw::paint_control(ui, rect, metrics.radius(RADIUS), colors.fill, colors.border);
        }
        let inner = rect.shrink2(Vec2::new(
            metrics.px(SHORTCUT_PAD),
            metrics.space(space::XS),
        ));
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
                surface::KEYCAP
            } else {
                surface::KEYCAP_DIM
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
            intent: match draw::click_kind(button.enabled, &response) {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(ShortcutIntent::Press),
            },
        }
    })
}

struct Press<'a> {
    label: &'a str,
    key: Option<&'a str>,
    on: bool,
    enabled: bool,
    warm: bool,
    mark: bool,
    width: f32,
    height: f32,
    font: TextRole,
    radius: u8,
}

fn press(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    press: Press<'_>,
) -> (Rect, ClickKind) {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(press.width), metrics.px(press.height));
        let (rect, response) = ui.allocate_exact_size(size, draw::sense(press.enabled));
        let response = draw::hand(press.enabled, response);
        let colors = draw::face(press.enabled, press.on, press.warm, response.hovered());
        draw::paint_control(
            ui,
            rect,
            metrics.radius(press.radius),
            colors.fill,
            colors.border,
        );
        let pad = metrics.px(PAD);
        let mut text = rect.shrink2(Vec2::new(pad, metrics.space(space::XS)));
        if press.mark {
            let mark_w = metrics.px(MARK_W);
            let mark = Rect::from_min_size(text.left_top(), Vec2::new(mark_w, text.height()));
            if press.on {
                draw::paint_text(
                    ui,
                    mark,
                    "✓",
                    metrics.font(TextRole::Caption),
                    colors.mark,
                    Align2::CENTER_CENTER,
                );
            }
            text.min.x += mark_w;
        }
        if let Some(key) = press.key {
            let key_w = metrics.px(KEY_W);
            let key_h = metrics.px(KEY_H);
            let cap = Rect::from_min_size(
                Pos2::new(text.right() - key_w, rect.center().y - key_h * 0.5),
                Vec2::new(key_w, key_h),
            );
            draw::paint_control(
                ui,
                cap,
                metrics.radius(radius::SM),
                surface::KEYCAP_PRESS,
                colors.border,
            );
            draw::paint_text(
                ui,
                cap,
                key,
                metrics.font(TextRole::Key),
                colors.mark,
                Align2::CENTER_CENTER,
            );
            text.max.x -= key_w + metrics.px(GAP);
        }
        draw::paint_text(
            ui,
            text,
            press.label,
            metrics.font(press.font),
            colors.text,
            Align2::CENTER_CENTER,
        );
        (rect, draw::click_kind(press.enabled, &response))
    })
}

/// Solid role of a button: close, pick-one, save, or add.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonRole {
    /// Solid red, white text.
    Close,
    /// Outlined until `on`, then solid blue. Hover does not lighten the chosen fill.
    Choice { on: bool },
    /// Solid green.
    Save,
    /// Yellow, semibold. Same height as the other roles.
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleIntent {
    Press,
}

#[derive(Clone, Copy, Debug)]
pub struct RoleButton<'a> {
    pub label: &'a str,
    pub role: ButtonRole,
    pub enabled: bool,
    /// Width at scale 1. Height is [`COMMAND_H`], so a mixed row lines up.
    pub width: f32,
}

pub fn role_button(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    button: RoleButton<'_>,
) -> Response<RoleIntent> {
    role_button_h(ui, metrics, id, button, COMMAND_H)
}

/// A role button of its own height (at scale 1), for a control that sits inside a row.
pub fn role_button_h(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    button: RoleButton<'_>,
    height: f32,
) -> Response<RoleIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(button.width), metrics.px(height));
        let (rect, response) = ui.allocate_exact_size(size, draw::sense(button.enabled));
        let response = draw::hand(button.enabled, response);
        paint_role(
            ui,
            metrics,
            rect,
            button.label,
            button.role,
            button.enabled,
            response.hovered(),
        );
        Response {
            rect,
            intent: match draw::click_kind(button.enabled, &response) {
                ClickKind::None => None,
                ClickKind::Single | ClickKind::Double => Some(RoleIntent::Press),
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
    draw::in_id(ui, id, |ui| {
        let columns = grid.columns.max(1);
        let count = grid.labels.len();
        let gap = metrics.px(tokens::CHOICE_GAP);
        let button_h = metrics.px(COMMAND_H);
        let rows = count.div_ceil(columns);
        let gaps = gap * (columns - 1) as f32;
        let button_w = ((metrics.px(grid.width) - gaps) / columns as f32).max(0.0);
        let total_h = if rows == 0 {
            0.0
        } else {
            button_h * rows as f32 + gap * (rows - 1) as f32
        };
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(metrics.px(grid.width), total_h),
            egui::Sense::hover(),
        );
        let mut intent = None;
        for (index, label) in grid.labels.iter().enumerate() {
            let column = index % columns;
            let row = index / columns;
            let cell = Rect::from_min_size(
                Pos2::new(
                    rect.left() + column as f32 * (button_w + gap),
                    rect.top() + row as f32 * (button_h + gap),
                ),
                Vec2::new(button_w, button_h),
            );
            let response = ui.interact(cell, ui.scope_id().with(index), draw::sense(grid.enabled));
            let response = draw::hand(grid.enabled, response);
            let on = grid.selected == Some(index);
            paint_role(
                ui,
                metrics,
                cell,
                label,
                ButtonRole::Choice { on },
                grid.enabled,
                response.hovered(),
            );
            if intent.is_none() {
                intent = match draw::click_kind(grid.enabled, &response) {
                    ClickKind::None => None,
                    ClickKind::Single | ClickKind::Double => Some(ChoiceIntent::Choose(index)),
                };
            }
        }
        Response { rect, intent }
    })
}

struct RoleColors {
    fill: egui::Color32,
    border: egui::Color32,
    text: egui::Color32,
}

fn role_colors(role: ButtonRole, enabled: bool, hovered: bool) -> RoleColors {
    if !enabled {
        return RoleColors {
            fill: tokens::CONTROL,
            border: tokens::CONTROL_BORDER,
            text: tokens::DIM,
        };
    }
    match role {
        ButtonRole::Close => {
            let fill = if hovered {
                tokens::CLOSE_FILL_HOVER
            } else {
                tokens::CLOSE_FILL
            };
            RoleColors {
                fill,
                border: fill,
                text: tokens::CLOSE_TEXT,
            }
        }
        ButtonRole::Choice { on: true } => RoleColors {
            fill: tokens::CHOICE_FILL,
            border: tokens::CHOICE_BORDER,
            text: tokens::CHOICE_TEXT,
        },
        ButtonRole::Choice { on: false } => {
            let face = draw::face(true, false, false, hovered);
            RoleColors {
                fill: face.fill,
                border: face.border,
                text: face.text,
            }
        }
        ButtonRole::Save => RoleColors {
            fill: if hovered {
                tokens::SAVE_FILL_HOVER
            } else {
                tokens::SAVE_FILL
            },
            border: tokens::SAVE_BORDER,
            text: tokens::SAVE_TEXT,
        },
        ButtonRole::Add => {
            let fill = if hovered {
                tokens::ADD_FILL_HOVER
            } else {
                tokens::ADD_FILL
            };
            RoleColors {
                fill,
                border: fill,
                text: tokens::ADD_TEXT,
            }
        }
    }
}

fn paint_role(
    ui: &egui::Ui,
    metrics: Metrics,
    rect: Rect,
    label: &str,
    role: ButtonRole,
    enabled: bool,
    hovered: bool,
) {
    let colors = role_colors(role, enabled, hovered);
    draw::paint_control(ui, rect, metrics.radius(RADIUS), colors.fill, colors.border);
    let font = if matches!(role, ButtonRole::Add) {
        metrics.strong(TextRole::Body)
    } else {
        metrics.font(TextRole::Body)
    };
    draw::paint_text(
        ui,
        rect.shrink2(Vec2::new(metrics.px(PAD), metrics.space(space::XS))),
        label,
        font,
        colors.text,
        Align2::CENTER_CENTER,
    );
}
