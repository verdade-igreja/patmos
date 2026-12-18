//! Draft for the shell's two bars (owner, 2026-12-17): the F-key commands leave the top bar
//! for a thin bottom bar, with the run order's checklist folded into it. The top bar keeps the
//! brand, the menu and what is live, and gets thinner. Auto is hidden: no button.
//!
//! The real frame is drawn between the two draft bars: shifted up so its own top bar sits
//! under the draft one, and clipped to the room between the bars. Only the bars are draft.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{Metrics, TextRole, ThemeExt, radius, space};

use super::super::view::{
    BarState, Busy, Centre, OpenItem, Visibility, frame, on_air_text, window_metrics,
};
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

/// Today's top bar, which the real frame still lays out.
const OLD_TOP_H: f32 = 48.0;
/// The draft top bar: brand, menu, live.
const TOP_H: f32 = 36.0;
/// The draft bottom bar: checklist, then the commands.
const BOTTOM_H: f32 = 32.0;
/// Today's checklist bar at the foot of the run order, covered by the draft.
const CHECK_BAR_H: f32 = 30.0;
const BRAND_W: f32 = 88.0;
/// Under this width the menus fold into "Menu", as today.
const MENUS_FOLD_W: f32 = 1600.0;
const KEY_CAP_W: f32 = 24.0;
const KEY_CAP_H: f32 = 18.0;
const CHECK_TRACK_W: f32 = 72.0;
const CHECK_TRACK_H: f32 = 4.0;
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

/// Draws the real frame between the draft bars, then `page` over the middle column.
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
    let _ = ui.allocate_rect(window, egui::Sense::hover());
    let metrics = window_metrics(window.size());
    let top = Rect::from_min_size(window.min, Vec2::new(window.width(), metrics.px(TOP_H)));
    let bottom = Rect::from_min_max(
        Pos2::new(window.left(), window.bottom() - metrics.px(BOTTOM_H)),
        window.max,
    );
    let shifted = Rect::from_min_max(
        Pos2::new(window.left(), top.bottom() - metrics.px(OLD_TOP_H)),
        Pos2::new(window.right(), bottom.top()),
    );
    let between = Rect::from_min_max(top.left_bottom(), bottom.right_top());
    with_fixture(&tr, live, |mut input| {
        input.bar.frozen = frozen;
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("bars-frame")
                .max_rect(shifted),
        );
        child.set_clip_rect(between);
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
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
        };
        let _ = frame(&mut child, visibility, centre, &tr, &input);
        // The frame takes its scale from the room it is given, a little under the window's.
        let inner = window_metrics(shifted.size());
        let column = |min: f32, max: f32| {
            inner.px((min + (window.width() / inner.scale - 1280.0) / 8.0).clamp(min, max))
        };
        let panel_w = column(PANEL_MIN, PANEL_MAX);
        let monitor_w = column(RIGHT_MIN, RIGHT_MAX);
        // The run order's own checklist bar moves to the bottom bar.
        let footer = Rect::from_min_max(
            Pos2::new(window.left() + 1.0, bottom.top() - metrics.px(CHECK_BAR_H)),
            Pos2::new(window.left() + panel_w - 1.0, bottom.top()),
        );
        ui.painter().rect_filled(footer, 0, ui.theme().surface.bg);
        // The list's outline now runs down to the bottom bar.
        let edge = Stroke::new(1.0, ui.theme().border.subtle);
        for x in [window.left() + 0.5, window.left() + panel_w - 0.5] {
            ui.painter()
                .vline(x, footer.top() - 1.0..=bottom.top(), edge);
        }
        let middle = Rect::from_min_max(
            Pos2::new(window.left() + panel_w, top.bottom()),
            Pos2::new(window.right() - monitor_w, bottom.top()),
        );
        let side = Rect::from_min_max(
            Pos2::new(middle.right(), top.bottom()),
            Pos2::new(window.right(), bottom.top()),
        );
        page(
            ui,
            Middle {
                rect: middle,
                metrics,
                side,
                inner,
            },
            &tr,
        );
        top_bar(ui, top, metrics, &tr, &input.bar);
        bottom_bar(ui, bottom, panel_w, metrics, &tr, &input.bar, page_open);
    });
}

fn top_bar(ui: &egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, state: &BarState<'_>) {
    let theme = ui.theme();
    let en = tr.lang() == "en";
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0, theme.surface.panel);
    let pad = metrics.space(space::LG);
    let mut x = rect.left() + pad;
    let cell =
        |x: f32, w: f32| Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(w, rect.height()));
    patmos_kit::paint_text(
        ui,
        cell(x, metrics.px(BRAND_W)),
        "Patmos",
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    x += metrics.px(BRAND_W);
    let roots: Vec<&str> = if rect.width() / metrics.scale < MENUS_FOLD_W {
        vec!["Menu"]
    } else {
        vec![
            l(en, "Roteiro", "Run order"),
            l(en, "Biblioteca", "Library"),
            l(en, "Configurações", "Settings"),
            l(en, "Ver", "View"),
        ]
    };
    let font = metrics.font(TextRole::Body);
    for root in roots {
        let w = ui
            .painter()
            .layout_no_wrap(root.to_owned(), font.clone(), theme.text.soft)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            cell(x, w),
            root,
            font.clone(),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        x += w + metrics.space(space::XL);
    }
    x += metrics.space(space::XL);
    let Some((pill, item)) = on_air_text(tr, state.title, state.place) else {
        return;
    };
    let pill_font = metrics.strong(TextRole::Small);
    let galley = painter.layout_no_wrap(pill, pill_font, theme.surface.bg);
    let pill_pad = metrics.space(space::SM);
    let pill_rect = Rect::from_min_size(
        Pos2::new(x, rect.center().y - (galley.size().y + pill_pad) / 2.0),
        Vec2::new(galley.size().x + pill_pad * 2.0, galley.size().y + pill_pad),
    );
    painter.rect_filled(pill_rect, metrics.radius(radius::SM), theme.emphasis);
    painter.galley(
        pill_rect.center() - galley.size() / 2.0,
        galley,
        theme.surface.bg,
    );
    let title = Rect::from_min_max(
        Pos2::new(pill_rect.right() + metrics.space(space::MD), rect.top()),
        rect.max,
    );
    patmos_kit::paint_text(
        ui,
        title,
        &item,
        metrics.strong(TextRole::Body),
        theme.emphasis,
        Align2::LEFT_CENTER,
    );
}

/// One command: a key cap and its word. `lit` is a command that is on (F5 while frozen).
struct Command<'a> {
    key: &'a str,
    word: String,
    enabled: bool,
    lit: bool,
}

fn bottom_bar(
    ui: &egui::Ui,
    rect: Rect,
    panel_w: f32,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
    page_open: bool,
) {
    let theme = ui.theme();
    let en = tr.lang() == "en";
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0, theme.surface.panel);
    let pad = metrics.space(space::LG);

    // The checklist, under the run order.
    let check = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top()),
        Pos2::new(rect.left() + panel_w - pad, rect.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        check,
        "Checklist",
        metrics.font(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let track = Rect::from_min_size(
        Pos2::new(
            check.center().x - metrics.px(CHECK_TRACK_W) / 2.0 + metrics.px(12.0),
            check.center().y - metrics.px(CHECK_TRACK_H) / 2.0,
        ),
        Vec2::new(metrics.px(CHECK_TRACK_W), metrics.px(CHECK_TRACK_H)),
    );
    painter.rect_filled(track, metrics.radius(radius::FULL), theme.surface.control);
    let done = Rect::from_min_size(track.min, Vec2::new(track.width() * 0.4, track.height()));
    painter.rect_filled(done, metrics.radius(radius::FULL), theme.status.good);
    patmos_kit::paint_text(
        ui,
        check,
        l(en, "2 de 5", "2 of 5"),
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::RIGHT_CENTER,
    );

    // The commands, from the centre column's edge. Auto is hidden (owner, 2026-12-17).
    let has = state.title.is_some();
    let word = |id: &str| tr.t(id);
    let commands = [
        Command {
            key: "F1",
            word: word("shortcut-reset"),
            enabled: has,
            lit: false,
        },
        Command {
            key: "F2",
            word: word("shortcut-hide-text"),
            enabled: has,
            lit: false,
        },
        Command {
            key: "F3",
            word: word("shortcut-hide-all"),
            enabled: true,
            lit: false,
        },
        Command {
            key: "F4",
            word: word("shortcut-clear-bg"),
            enabled: true,
            lit: false,
        },
        Command {
            key: "F5",
            word: if state.frozen {
                word("shortcut-unfreeze")
            } else {
                word("shortcut-freeze")
            },
            enabled: true,
            lit: state.frozen,
        },
        Command {
            key: "F6",
            word: word("shortcut-stop-ann"),
            enabled: true,
            lit: false,
        },
    ];
    let mut x = rect.left() + panel_w + pad;
    for command in &commands {
        x = paint_command(ui, rect, x, metrics, command) + metrics.space(space::XL);
    }
    // While a page covers the centre, the live song still moves from the keyboard, even
    // while typing: Alt + ↓ / Alt + ↑ (⌥ on a Mac), at the right end. Alt + ← / → would
    // clash with the Mac's word jump in the lyrics box.
    if page_open {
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
        let x = rect.right() - pad - w;
        let x = paint_command(ui, rect, x, metrics, &back) + metrics.space(space::XL);
        let _ = paint_command(ui, rect, x, metrics, &live);
    }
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
