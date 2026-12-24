//! The shell's two bars (01-shell/06-bars, built): the real frame, whose thin top bar keeps the
//! brand, the menus and what is live, and whose bottom bar holds the run order's checklist and
//! the F-key commands. Auto is hidden. This screen is the frame as it is, for the look check
//! against `docs/design/01-shell/reference/bars-*`.
//!
//! [`in_frame`] lends the frame to other drafts: they paint a page over the centre column. The
//! keys that move the live song while a page is open (part 05) are still draft and painted here.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{Metrics, TextRole, ThemeExt, radius, space};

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
const KEY_CAP_W: f32 = 24.0;
const KEY_CAP_H: f32 = 18.0;
/// The run order column at 1280 and at 1920 (`clamp(252 + (w − 1280) / 8, 252, 320)`).
const PANEL_MIN: f32 = 252.0;
const PANEL_MAX: f32 = 320.0;
/// The monitors column at 1280 and at 1920.
const RIGHT_MIN: f32 = 304.0;
const RIGHT_MAX: f32 = 384.0;

fn l<'s>(en: bool, pt: &'s str, english: &'s str) -> &'s str {
    if en { english } else { pt }
}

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

/// Draws the real frame, then `page` over the middle column. With `page_open`, the draft keys
/// for the live song go at the bottom bar's right end.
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
            page: false,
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
        if page_open {
            live_keys(ui, bottom, metrics, &tr);
        }
    });
}

/// While a page covers the centre, the live song still moves from the keyboard, even while
/// typing: Alt + ↓ / Alt + ↑ (⌥ on a Mac), at the bottom bar's right end. Alt + ← / → would
/// clash with the Mac's word jump in the lyrics box. Draft until part 05's ticket 05 builds it.
fn live_keys(ui: &egui::Ui, bar: Rect, metrics: Metrics, tr: &Tr) {
    let en = tr.lang() == "en";
    let live = Command {
        key: "Alt ↓",
        word: l(en, "Próximo slide", "Next slide").to_owned(),
        enabled: true,
        lit: false,
    };
    let back = Command {
        key: "Alt ↑",
        word: l(en, "Anterior", "Previous").to_owned(),
        enabled: true,
        lit: false,
    };
    let w = command_width(ui, metrics, &back)
        + metrics.space(space::XL)
        + command_width(ui, metrics, &live);
    let x = bar.right() - metrics.space(space::LG) - w;
    let x = paint_command(ui, bar, x, metrics, &back) + metrics.space(space::XL);
    let _ = paint_command(ui, bar, x, metrics, &live);
}

/// One command: a key cap and its word. `lit` is a command that is on (F5 while frozen).
struct Command<'a> {
    key: &'a str,
    word: String,
    enabled: bool,
    lit: bool,
}

fn command_width(ui: &egui::Ui, metrics: Metrics, command: &Command<'_>) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        command.word.clone(),
        metrics.font(TextRole::Small),
        ui.theme().text.soft,
    );
    cap_width(ui, metrics, command.key) + metrics.space(space::SM) + galley.size().x
}

/// A cap is [`KEY_CAP_W`] wide, wider for a long key such as PgDn.
fn cap_width(ui: &egui::Ui, metrics: Metrics, key: &str) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            key.to_owned(),
            metrics.font(TextRole::Key),
            ui.theme().text.soft,
        )
        .size()
        .x;
    metrics
        .px(KEY_CAP_W)
        .max(text + metrics.space(space::SM) * 2.0)
}

/// Paints one command from `x` and returns where it ends.
fn paint_command(ui: &egui::Ui, bar: Rect, x: f32, metrics: Metrics, command: &Command<'_>) -> f32 {
    let theme = ui.theme();
    let painter = ui.painter().with_clip_rect(bar);
    let cap = Rect::from_min_size(
        Pos2::new(x, bar.center().y - metrics.px(KEY_CAP_H) / 2.0),
        Vec2::new(cap_width(ui, metrics, command.key), metrics.px(KEY_CAP_H)),
    );
    let (fill, border, key_ink, word_ink) = if command.lit {
        (
            theme.accent.base,
            theme.accent.base,
            theme.accent.on,
            theme.text.primary,
        )
    } else if command.enabled {
        (
            theme.surface.keycap,
            theme.border.control,
            theme.text.soft,
            theme.text.soft,
        )
    } else {
        (
            theme.surface.keycap_dim,
            theme.border.subtle,
            theme.text.disabled,
            theme.text.disabled,
        )
    };
    painter.rect(
        cap,
        metrics.radius(radius::SM),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(
        ui,
        cap,
        command.key,
        metrics.font(TextRole::Key),
        key_ink,
        Align2::CENTER_CENTER,
    );
    let end = x + command_width(ui, metrics, command);
    let word = Rect::from_min_max(
        Pos2::new(cap.right() + metrics.space(space::SM), bar.top()),
        Pos2::new(end + 1.0, bar.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        word,
        &command.word,
        metrics.font(TextRole::Small),
        word_ink,
        Align2::LEFT_CENTER,
    );
    end
}
