//! The shell's two bars (01-shell/06-bars, built): the real frame, whose thin top bar keeps the
//! brand, the menus and what is live, and whose bottom bar holds the run order's checklist and
//! the F-key commands. Auto is hidden. This screen is the frame as it is, for the look check
//! against `docs/design/01-shell/reference/bars-*`.
//!
//! [`in_frame`] lends the frame to other drafts: they paint a page over the centre column.

use eframe::egui::{self, Pos2, Rect};
use patmos_kit::Metrics;

use super::super::view::{Busy, Centre, OpenItem, SizeChoice, Visibility, frame, window_metrics};
use super::Screen;
use super::centre_today::FRAMES;
use super::main_screen::with_fixture;
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "bars",
    states: &["live", "frozen", "nothing-open"],
    frames: FRAMES,
    draw,
};

/// The frame's top and bottom bars (`view/shell.rs`).
const TOP_H: f32 = 36.0;
const BOTTOM_H: f32 = 32.0;
/// The run order column at 1280 and at 1920 (`clamp(252 + (w − 1280) / 8, 252, 320)`).
const PANEL_MIN: f32 = 252.0;
const PANEL_MAX: f32 = 320.0;
/// The monitors column at 1280 and at 1920.
const RIGHT_MIN: f32 = 304.0;
const RIGHT_MAX: f32 = 384.0;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (live, frozen) = match state {
        "live" => (true, false),
        "frozen" => (true, true),
        "nothing-open" => (false, false),
        other => panic!("design screen bars has no state {other}"),
    };
    in_frame(ui, lang, live, frozen, false, |_, _, _| {});
}

/// The room between the run order and the monitors, under the top bar and over the bottom bar.
#[derive(Clone, Copy, Debug)]
pub(super) struct Middle {
    pub rect: Rect,
    /// The window's scale, which the page follows.
    pub metrics: Metrics,
    /// The monitors column, and the scale the frame drew it at.
    pub side: Rect,
    pub inner: Metrics,
}

/// Draws the real frame, then `page` over the middle column. With `page_open`, the frame is told
/// a page covers the centre, so the bottom bar shows the keys that work there.
pub(super) fn in_frame(
    ui: &mut egui::Ui,
    lang: &str,
    live: bool,
    frozen: bool,
    page_open: bool,
    page: impl FnOnce(&mut egui::Ui, Middle, &Tr),
) {
    let tr = Tr::new(lang);
    let window = ui.max_rect();
    let metrics = window_metrics(window.size(), SizeChoice::Auto);
    with_fixture(&tr, live, |mut input| {
        input.bar.frozen = frozen;
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: if live {
                OpenItem::Song
            } else {
                OpenItem::Nothing
            },
            busy: Busy::None,
            page: page_open,
            fundos_expanded: false,
        };
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("bars-frame")
                .max_rect(window),
        );
        let _ = frame(&mut child, visibility, centre, &tr, &input);
        let column = |min: f32, max: f32| {
            metrics.px((min + (window.width() / metrics.scale - 1280.0) / 8.0).clamp(min, max))
        };
        let panel_w = column(PANEL_MIN, PANEL_MAX);
        let monitor_w = column(RIGHT_MIN, RIGHT_MAX);
        let top = window.top() + metrics.px(TOP_H);
        let bottom = Rect::from_min_max(
            Pos2::new(window.left(), window.bottom() - metrics.px(BOTTOM_H)),
            window.max,
        );
        let middle = Rect::from_min_max(
            Pos2::new(window.left() + panel_w, top),
            Pos2::new(window.right() - monitor_w, bottom.top()),
        );
        let side = Rect::from_min_max(
            Pos2::new(middle.right(), top),
            Pos2::new(window.right(), bottom.top()),
        );
        page(
            ui,
            Middle {
                rect: middle,
                metrics,
                side,
                inner: metrics,
            },
            &tr,
        );
    });
}
