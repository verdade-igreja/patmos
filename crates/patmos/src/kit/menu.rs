//! [`Menu`]: the popup frame and the rows of every menu, and [`select`], the drop-down that
//! replaces the stock combo box.
//!
//! A menu owns its frame ([`Elevation::Raised`] with [`MENU_PAD`] inside), so the menu bar, a
//! right-click menu and a select list look alike. Entries are fixed-height rows: a row's rectangle
//! never depends on its check, key or state (the Still rule). A [`select`] has one fixed rectangle
//! whatever option it shows.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{self, Align, Align2, Id, Layout, Rect, Sense, Vec2};

use super::button::{ItemIntent, MenuItem, menu_item};
use super::buttons::Width;
use super::draw;
use super::tokens::{
    self, CARET_SIZE, CARET_W, Elevation, MENU_ITEM_H, MENU_PAD, PAD, RADIUS, TextRole, size,
};
use super::{Metrics, Response};

/// A menu popup: its frame and the width of its rows.
#[derive(Clone, Copy, Debug)]
pub struct Menu {
    width: f32,
}

impl Menu {
    /// `width` is the width of a row at scale 1, not counting the frame's padding.
    pub fn new(width: f32) -> Self {
        Self { width }
    }

    /// The frame of every menu.
    pub fn frame(metrics: Metrics) -> egui::Frame {
        let margin = metrics.px(MENU_PAD).round().clamp(0.0, 127.0) as i8;
        Elevation::Raised
            .frame(metrics)
            .inner_margin(egui::Margin::same(margin))
    }

    /// Shows `popup` as a menu and fills it through the [`MenuBody`].
    pub fn show<'a, R>(
        self,
        popup: egui::Popup<'a>,
        metrics: Metrics,
        add: impl FnOnce(&mut MenuBody<'_>) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        popup
            .kind(egui::PopupKind::Menu)
            .layout(Layout::top_down(Align::Min))
            .frame(Self::frame(metrics))
            .show(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let id = ui.scope_id();
                add(&mut MenuBody {
                    ui,
                    metrics,
                    width: self.width,
                    id,
                    next: 0,
                })
            })
    }
}

/// The inside of an open menu.
pub struct MenuBody<'u> {
    ui: &'u mut egui::Ui,
    metrics: Metrics,
    width: f32,
    id: Id,
    next: usize,
}

impl<'u> MenuBody<'u> {
    /// An entry. Chain `key`, `check`, `enabled` and `separator`, then `show`.
    pub fn item<'b>(&'b mut self, label: &'b str) -> MenuEntry<'b, 'u> {
        MenuEntry {
            body: self,
            label,
            key: None,
            check: None,
            enabled: true,
            separator: false,
        }
    }

    /// A caption row that does nothing.
    pub fn heading(&mut self, text: &str) {
        let (rect, _) = self.ui.allocate_exact_size(
            Vec2::new(self.metrics.px(self.width), self.metrics.px(MENU_ITEM_H)),
            Sense::hover(),
        );
        draw::paint_text(
            self.ui,
            rect.shrink2(Vec2::new(self.metrics.px(PAD), 0.0)),
            text,
            self.metrics.font(TextRole::Caption),
            tokens::MUTED,
            Align2::LEFT_CENTER,
        );
    }

    /// Anything else, inside the same frame.
    #[allow(dead_code, reason = "no menu holds a custom row yet")]
    pub fn custom<R>(&mut self, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        add(self.ui)
    }

    /// Closes the popup after a pick.
    pub fn close(&mut self) {
        self.ui.close();
    }
}

/// One entry of a [`MenuBody`], built in a chain.
pub struct MenuEntry<'b, 'u> {
    body: &'b mut MenuBody<'u>,
    label: &'b str,
    key: Option<&'b str>,
    check: Option<bool>,
    enabled: bool,
    separator: bool,
}

impl<'b> MenuEntry<'b, '_> {
    /// A shortcut hint, right-aligned.
    #[allow(dead_code, reason = "no menu entry carries a shortcut yet")]
    pub fn key(mut self, key: &'b str) -> Self {
        self.key = Some(key);
        self
    }

    /// Reserves the tick column; `Some(true)` draws the tick.
    pub fn check(mut self, check: Option<bool>) -> Self {
        self.check = check;
        self
    }

    #[allow(dead_code, reason = "no menu entry is disabled yet")]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A hairline above the entry starts a new group.
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }

    pub fn show(self) -> Response<ItemIntent> {
        let index = self.body.next;
        self.body.next += 1;
        menu_item(
            self.body.ui,
            self.body.metrics,
            (self.body.id, index),
            MenuItem {
                label: self.label,
                key: self.key,
                check: self.check,
                enabled: self.enabled,
                width: self.body.width,
                separator: self.separator,
            },
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectIntent {
    /// The option at this index was picked.
    Pick(usize),
}

/// A drop-down. `shown` is the text on the closed control (it may name something that is not in
/// `options`); `selected` ticks one option.
#[derive(Clone, Copy, Debug)]
pub struct Select<'a> {
    shown: &'a str,
    options: &'a [String],
    selected: Option<usize>,
    enabled: bool,
    width: Width,
}

impl<'a> Select<'a> {
    pub fn new(shown: &'a str, options: &'a [String]) -> Self {
        Self {
            shown,
            options,
            selected: None,
            enabled: true,
            width: Width::Fill,
        }
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    #[allow(dead_code, reason = "no menu entry is disabled yet")]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// `Fixed` in design pixels, or `Fill` (also for `Fit`) the room the layout has left.
    pub fn width(mut self, width: Width) -> Self {
        self.width = width;
        self
    }
}

/// Rows of the list that show before it scrolls.
const SELECT_ROWS: f32 = 8.0;

/// The drop-down. Its rectangle comes from its width and [`size::CONTROL`] alone.
pub fn select(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    select: Select<'_>,
) -> Response<SelectIntent> {
    draw::in_id(ui, id, |ui| {
        let width = match select.width {
            Width::Fixed(design) => metrics.px(design),
            Width::Fill | Width::Fit => draw::width_of(ui),
        };
        let height = metrics.px(size::CONTROL);
        let (rect, state) =
            draw::allocate_interact(ui, Vec2::new(width, height), select.enabled, select.shown);
        let popup_id = state.response.id;
        let open = select.enabled && egui::Popup::is_id_open(ui.ctx(), popup_id);
        let face = draw::face_state(select.enabled, false, false, &state);
        draw::paint_state(ui, metrics, rect, metrics.radius(RADIUS), &face, &state);
        let pad = metrics.px(PAD);
        let caret_w = metrics.px(CARET_W);
        draw::paint_text(
            ui,
            Rect::from_min_max(
                rect.left_top() + Vec2::new(pad, 0.0),
                rect.right_bottom() - Vec2::new(pad + caret_w, 0.0),
            ),
            select.shown,
            metrics.font(TextRole::Body),
            face.text,
            Align2::LEFT_CENTER,
        );
        draw::caret_mark(
            ui.painter(),
            egui::Pos2::new(rect.right() - pad - caret_w * 0.5, rect.center().y),
            metrics.px(CARET_SIZE),
            open,
            face.mark,
        );
        let mut intent = None;
        if select.enabled {
            let chrome = MENU_PAD * 2.0 + 2.0;
            let row_w = (width / metrics.scale - chrome).max(0.0);
            let popup = egui::Popup::from_toggle_button_response(&state.response)
                .align(egui::RectAlign::BOTTOM_START)
                .width(width);
            Menu::new(row_w).show(popup, metrics, |body| {
                body.ui.set_min_width(metrics.px(row_w));
                egui::ScrollArea::vertical()
                    .max_height(metrics.px(MENU_ITEM_H) * SELECT_ROWS)
                    .auto_shrink([false, true])
                    .show(body.ui, |ui| {
                        let mut inner = MenuBody {
                            ui,
                            metrics,
                            width: row_w,
                            id: popup_id,
                            next: 0,
                        };
                        for (index, option) in select.options.iter().enumerate() {
                            let tick = Some(select.selected == Some(index));
                            let picked = inner.item(option).check(tick).show().intent.is_some();
                            if picked {
                                intent = Some(SelectIntent::Pick(index));
                                inner.close();
                            }
                        }
                    });
            });
        }
        Response { rect, intent }
    })
}
