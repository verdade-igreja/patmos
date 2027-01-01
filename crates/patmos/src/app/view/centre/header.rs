//! The centre header: kind tile, title, the one-click switch, the hint and "⋯".
//!
//! The rectangles are the draft's (`centre_design::header`). Only colours change with state.
//! "⋯" lists [`super::super::run_order::entries`] for the open item, the same list as that
//! row's own "⋯", and only when that item is the selected run-order row. Otherwise it is dimmed.

use eframe::egui::{self, Align2, CornerRadius, Id, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Icon, IconButton, Metrics, Switch, TextRole, ThemeExt, Variant, Width, radius, size,
    space,
};

use super::super::deck_fit;
use super::super::run_order::ITEM_MENU_W;
use super::super::run_order::{self, Kind, OpenRow, kind_icon};
use super::super::viewer;
use crate::i18n::Tr;

pub(crate) const HEADER_H: f32 = 46.0;
pub(crate) const TILE: f32 = 22.0;
/// The "Publicar com um clique" switch: track and its label, in either language.
pub(crate) const CLICK_W: f32 = 180.0;
/// Wide enough for "Adicionar em" and a section's name, which ellipsizes past it. A narrow
/// centre gives it less, down to [`ADD_MIN_W`], and the title keeps [`TITLE_MIN_W`].
const ADD_W: f32 = 210.0;
const ADD_MIN_W: f32 = 100.0;
const TITLE_MIN_W: f32 = 130.0;
/// Room for the hint bubble's text.
pub(crate) const HINT_W: f32 = 300.0;

/// The switch is on when a single click publishes. That is preview mode turned round.
pub(crate) fn one_click_on(preview_mode: bool) -> bool {
    !preview_mode
}

fn hint_id() -> Id {
    Id::unique("centre-hint")
}

fn menu_id() -> Id {
    Id::unique("centre-item-menu")
}

/// Opens or closes the hint bubble. The design screen uses it to draw the bubble open.
#[cfg(feature = "design")]
pub(crate) fn set_hint_open(ctx: &egui::Context, open: bool) {
    ctx.data_mut(|data| data.insert_temp(hint_id(), open));
}

/// Opens or closes the header's "⋯". The design screen uses it to draw the item menu open.
#[cfg(feature = "design")]
pub(crate) fn set_item_menu(ctx: &egui::Context, open: bool) {
    if open {
        egui::Popup::open_id(ctx, menu_id());
    } else {
        egui::Popup::close_id(ctx, menu_id());
    }
}

/// Where the header's controls sit. The title takes what is left before the switch.
pub(crate) struct Slots {
    pub tile: Rect,
    pub title: Rect,
    pub mode: Rect,
    /// "Ajustar", drawn for a deck only. Its place is the end of the title for anything else.
    pub fit: Rect,
    /// The slide search, drawn for a song only.
    pub find: Rect,
    pub hint: Rect,
    pub dots: Rect,
}

impl Default for Slots {
    fn default() -> Self {
        Self {
            tile: Rect::NOTHING,
            title: Rect::NOTHING,
            mode: Rect::NOTHING,
            fit: Rect::NOTHING,
            find: Rect::NOTHING,
            hint: Rect::NOTHING,
            dots: Rect::NOTHING,
        }
    }
}

pub(crate) fn slots(bar: Rect, metrics: Metrics) -> Slots {
    let pad = metrics.space(space::LG);
    let side = metrics.px(size::CONTROL);
    let gap = metrics.space(space::SM);
    let dots = Rect::from_min_size(
        Pos2::new(bar.right() - pad - side, bar.center().y - side * 0.5),
        Vec2::splat(side),
    );
    let hint = Rect::from_min_size(
        Pos2::new(dots.left() - gap - side, dots.top()),
        Vec2::splat(side),
    );
    let find = Rect::from_min_size(
        Pos2::new(hint.left() - gap - side, dots.top()),
        Vec2::splat(side),
    );
    let mode = Rect::from_min_size(
        Pos2::new(
            find.left() - metrics.space(space::XS) - metrics.px(CLICK_W),
            dots.top(),
        ),
        Vec2::new(metrics.px(CLICK_W), side),
    );
    let tile = Rect::from_min_size(
        Pos2::new(bar.left() + pad, bar.center().y - metrics.px(TILE) * 0.5),
        Vec2::splat(metrics.px(TILE)),
    );
    let title = Rect::from_min_max(
        Pos2::new(tile.right() + metrics.space(space::MD), bar.top()),
        Pos2::new(mode.left() - metrics.space(space::LG), bar.bottom()),
    );
    let fit = Rect::from_min_size(
        Pos2::new(title.right() - metrics.px(deck_fit::BUTTON_W), dots.top()),
        Vec2::new(metrics.px(deck_fit::BUTTON_W), side),
    );
    Slots {
        tile,
        title,
        mode,
        fit,
        find,
        hint,
        dots,
    }
}

pub(crate) struct HintBubble {
    pub icon: Rect,
    pub text: String,
}

pub(crate) struct Out {
    pub toggle_preview: bool,
    pub toggle_find: bool,
    /// "Adicionar em <seção>" was clicked.
    pub add: bool,
    /// "Ajustar" of the open deck.
    pub fit: Option<viewer::Intent>,
    pub menu: Vec<run_order::Intent>,
    pub hint: Option<HintBubble>,
    #[cfg(test)]
    pub one_click: bool,
    #[cfg(test)]
    pub dots_enabled: bool,
    #[cfg(test)]
    pub slots: Slots,
}

impl Out {
    pub(crate) fn empty() -> Self {
        Self {
            toggle_preview: false,
            toggle_find: false,
            add: false,
            fit: None,
            menu: Vec::new(),
            hint: None,
            #[cfg(test)]
            one_click: false,
            #[cfg(test)]
            dots_enabled: false,
            #[cfg(test)]
            slots: Slots::default(),
        }
    }
}

/// What the centre has open. The title is the song's or the viewer's, not the run-order row's.
pub(crate) struct Heading<'a> {
    pub kind: Kind,
    pub title: &'a str,
}

/// The open item, and the run-order row when that item is one.
pub(crate) struct Shown<'a> {
    pub heading: Option<Heading<'a>>,
    pub row: Option<&'a OpenRow<'a>>,
    /// Whether the slide search is open. `None` when the open item has none.
    pub find: Option<bool>,
    /// The open deck.
    pub deck: Option<&'a viewer::DeckIn<'a>>,
    /// "Adicionar em <seção>", when what is open is outside the run order.
    pub add: Option<AddIn<'a>>,
}

pub(crate) struct AddIn<'a> {
    pub label: &'a str,
    /// Off while the run order is locked.
    pub enabled: bool,
}

/// Kind tile, title, then from the right: "⋯", the hint icon and the one-click switch.
/// `row` is set only when the open item is that selected run-order row. Its entries are the
/// "⋯" menu. With no row the button stays in place, dimmed.
/// The bubble is returned so the caller can paint it over the body, in a foreground area.
pub(crate) fn show(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    preview_mode: bool,
    shown: Shown<'_>,
) -> Out {
    let one_click = one_click_on(preview_mode);
    let mut placed = slots(bar, metrics);
    if shown.deck.is_some() {
        placed.title.max.x = placed.fit.left() - metrics.space(space::MD);
    }
    let add_rect = shown.add.as_ref().map(|_| {
        let spare = placed.title.width() / metrics.scale - TITLE_MIN_W;
        let width = metrics.px(spare.clamp(ADD_MIN_W, ADD_W));
        let rect = Rect::from_min_size(
            Pos2::new(placed.title.right() - width, placed.dots.top()),
            Vec2::new(width, placed.dots.height()),
        );
        placed.title.max.x = rect.left() - metrics.space(space::MD);
        rect
    });
    let mut out = Out {
        toggle_preview: false,
        toggle_find: false,
        add: false,
        fit: None,
        menu: Vec::new(),
        hint: None,
        #[cfg(test)]
        one_click,
        #[cfg(test)]
        dots_enabled: shown.row.is_some() && enabled,
        #[cfg(test)]
        slots: Slots {
            tile: placed.tile,
            title: placed.title,
            mode: placed.mode,
            fit: placed.fit,
            find: placed.find,
            hint: placed.hint,
            dots: placed.dots,
        },
    };
    if bar.width() <= 0.0 || bar.height() <= 0.0 {
        return out;
    }
    let theme = ui.theme();
    ui.painter()
        .rect_filled(bar, CornerRadius::ZERO, theme.surface.bg);
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(bar.left(), bar.bottom() - 1.0),
            Vec2::new(bar.width(), 1.0),
        ),
        CornerRadius::ZERO,
        theme.border.subtle,
    );

    let open_menu = egui::Popup::is_id_open(ui.ctx(), menu_id());
    let has_row = shown.row.is_some();
    let busy = tr.t("why-busy");
    let no_row = tr.t("why-nothing-open");
    let dots_on = place(ui, placed.dots, "dots", |child| {
        IconButton::new(Icon::Dots, &tr.t("centre-item-menu"))
            .variant(Variant::Ghost)
            .on(open_menu)
            .enabled(has_row && enabled)
            .why(if enabled { &no_row } else { &busy })
            .show(child, metrics, "dots")
            .intent
            .is_some()
    });
    if has_row && enabled && dots_on {
        egui::Popup::toggle_id(ui.ctx(), menu_id());
    }
    if !has_row || !enabled {
        egui::Popup::close_id(ui.ctx(), menu_id());
    }

    let mut hint_open = ui
        .data(|data| data.get_temp::<bool>(hint_id()))
        .unwrap_or(false);
    let hint_tip = hint_text(tr, preview_mode);
    let hint_on = place(ui, placed.hint, "hint", |child| {
        IconButton::new(Icon::Info, &hint_tip)
            .variant(Variant::Ghost)
            .on(hint_open)
            .enabled(enabled)
            .why(&busy)
            .show(child, metrics, "hint")
            .intent
            .is_some()
    });
    if enabled && hint_on {
        hint_open = !hint_open;
    }

    if let Some(open) = shown.find {
        out.toggle_find = place(ui, placed.find, "find", |child| {
            IconButton::new(
                Icon::Search,
                &tr.t_args("song-search-slides", &[("key", FIND_KEY.to_owned())]),
            )
            .variant(Variant::Ghost)
            .on(open)
            .enabled(enabled)
            .why(&busy)
            .show(child, metrics, "find")
            .intent
            .is_some()
        });
    }

    if let Some((add, rect)) = shown.add.as_ref().zip(add_rect) {
        out.add = place(ui, rect, "add-in", |child| {
            Button::new(add.label)
                .enabled(add.enabled && enabled)
                .width(Width::Fixed(rect.width() / metrics.scale))
                .show(child, metrics, "add-in")
                .intent
                .is_some()
        });
    }

    if let Some(deck) = shown.deck {
        out.fit = deck_fit::show(ui, placed.fit, metrics, enabled, tr, deck);
    }

    let label = tr.t("centre-one-click");
    let switched = place(ui, placed.mode, "click", |child| {
        patmos_kit::switch(
            child,
            metrics,
            "click",
            Switch {
                label: &label,
                on: one_click,
                enabled,
                width: CLICK_W,
            },
        )
        .intent
        .is_some()
    });
    if enabled && switched {
        out.toggle_preview = true;
    }

    match shown.heading.as_ref() {
        Some(Heading { kind, title }) => {
            let kind = *kind;
            ui.painter().rect_filled(
                placed.tile,
                CornerRadius::same(metrics.radius(radius::SM)),
                theme.surface.control,
            );
            kind_icon(ui.painter(), placed.tile, kind, theme.text.soft, metrics);
            patmos_kit::paint_text(
                ui,
                placed.title,
                title,
                metrics.strong(TextRole::Title),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
        }
        None => {
            ui.painter().rect_stroke(
                placed.tile,
                CornerRadius::same(metrics.radius(radius::SM)),
                Stroke::new(1.0, theme.border.subtle),
                StrokeKind::Inside,
            );
            patmos_kit::paint_text(
                ui,
                placed.title,
                &tr.t("centre-nothing"),
                metrics.strong(TextRole::Title),
                theme.text.muted,
                Align2::LEFT_CENTER,
            );
        }
    }

    let bubble = hint_open.then(|| bubble_rect(ui, placed.hint, metrics, &hint_tip));
    let press = ui.input(|input| {
        input
            .pointer
            .any_pressed()
            .then(|| input.pointer.interact_pos())
            .flatten()
    });
    if let Some(pos) = press
        && hint_open
        && !placed.hint.contains(pos)
        && bubble.is_none_or(|rect| !rect.contains(pos))
    {
        hint_open = false;
    }
    ui.data_mut(|data| data.insert_temp(hint_id(), hint_open));
    if hint_open && enabled {
        out.hint = Some(HintBubble {
            icon: placed.hint,
            text: hint_tip,
        });
    }

    if egui::Popup::is_id_open(ui.ctx(), menu_id())
        && let Some(row) = shown.row
    {
        out.menu = show_menu(ui, placed.dots, metrics, tr, row);
    }
    out
}

fn hint_text(tr: &Tr, preview_mode: bool) -> String {
    tr.t(if preview_mode {
        "centre-hint-double"
    } else {
        "centre-hint-single"
    })
}

fn place<T>(ui: &mut egui::Ui, rect: Rect, id: &str, add: impl FnOnce(&mut egui::Ui) -> T) -> T {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("centre-header", id))
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    add(&mut child)
}

/// The hint icon's bubble, under it and right-aligned with it.
///
/// A foreground area owns the bubble's rectangle, so a click on the text does not reach the
/// slide list or the viewer under it. A click outside the rectangle is not sensed here, and
/// still reaches whatever it landed on.
pub(crate) fn paint_hint(ui: &egui::Ui, hint: &HintBubble, metrics: Metrics) {
    let rect = bubble_rect(ui, hint.icon, metrics, &hint.text);
    let text = hint.text.clone();
    egui::Area::new(Id::unique("centre-hint-bubble"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ui.ctx(), |area| {
            let (rect, response) =
                area.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
            patmos_kit::not_a_control(&response);
            let theme = area.theme();
            let pad = metrics.space(space::MD);
            area.painter().rect(
                rect,
                CornerRadius::same(metrics.radius(radius::MD)),
                theme.surface.card,
                Stroke::new(1.0, theme.border.control),
                StrokeKind::Inside,
            );
            let galley = area.painter().layout(
                text,
                metrics.font(TextRole::Body),
                theme.text.primary,
                metrics.px(HINT_W),
            );
            area.painter()
                .galley(rect.min + Vec2::splat(pad), galley, theme.text.primary);
            // Sensing the rectangle is what keeps the click off the controls underneath.
            let _ = response;
        });
}

fn bubble_rect(ui: &egui::Ui, icon: Rect, metrics: Metrics, text: &str) -> Rect {
    let pad = metrics.space(space::MD);
    let galley = ui.painter().layout(
        text.to_owned(),
        metrics.font(TextRole::Body),
        ui.theme().text.primary,
        metrics.px(HINT_W),
    );
    let size = galley.size() + Vec2::splat(pad * 2.0);
    Rect::from_min_size(
        Pos2::new(
            icon.right() - size.x,
            icon.bottom() + metrics.space(space::XS),
        ),
        size,
    )
}

fn show_menu(
    ui: &mut egui::Ui,
    dots: Rect,
    metrics: Metrics,
    tr: &Tr,
    item: &OpenRow<'_>,
) -> Vec<run_order::Intent> {
    let popup = egui::Popup::new(menu_id(), ui.ctx().clone(), dots, ui.layer_id())
        .gap(metrics.space(space::XXS))
        .align(egui::RectAlign::BOTTOM_END)
        .open_memory(None)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    patmos_kit::Menu::new(ITEM_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        let mut placed = Vec::new();
        picked = run_order::show_entries(body, tr, &item.entries, &mut placed);
    });
    picked
        .and_then(|action| action.intent(item.id))
        .into_iter()
        .collect()
}

/// Ctrl/Cmd+F, as this system writes it.
const FIND_KEY: &str = if cfg!(target_os = "macos") {
    "⌘F"
} else {
    "Ctrl+F"
};

#[cfg(test)]
mod tests {
    use eframe::egui::{self, Pos2, Rect, Vec2};

    use super::super::super::run_order::{
        Confirm, DeckMenu, Kind, Menu, Moves, OpenRow, Row, State, entries, open_row,
    };
    use super::super::super::shell::{Busy, Centre, OpenItem, Visibility, frame, regions};
    use super::super::super::window_metrics::{SizeChoice, window_metrics};
    use super::super::{SongCard, SongIn};
    use super::*;

    fn window(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    fn shown() -> Visibility {
        Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        }
    }

    fn bar_at(w: f32, h: f32) -> (Rect, Metrics) {
        let window = window(w, h);
        let metrics = window_metrics(window.size(), SizeChoice::Auto);
        let laid = regions(
            window,
            shown(),
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
                fundos_expanded: false,
            },
        );
        (laid.header, metrics)
    }

    fn draw(
        preview_mode: bool,
        heading: Option<(Kind, &str)>,
        row: Option<&OpenRow<'_>>,
        w: f32,
        h: f32,
        lang: &str,
    ) -> Out {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new(lang);
        let (bar, metrics) = bar_at(w, h);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(window(w, h)),
                ..Default::default()
            },
            |ui| {
                let heading = heading.map(|(kind, title)| Heading { kind, title });
                out = Some(show(
                    ui,
                    bar,
                    metrics,
                    true,
                    &tr,
                    preview_mode,
                    Shown {
                        heading,
                        row,
                        find: Some(false),
                        deck: None,
                        add: None,
                    },
                ));
            },
        )
        .drop_without_applying_deltas();
        out.expect("header")
    }

    fn row<'a>(kind: Kind, title: &'a str, menu: Menu<'a>) -> Row<'a> {
        Row {
            id: 1,
            kind,
            title,
            live: false,
            selected: true,
            swatch: None,
            menu,
            air: None,
            special: false,
            fixed: false,
            auto: None,
        }
    }

    #[test]
    fn the_switch_is_preview_mode_turned_round_and_a_click_asks_to_toggle_it() {
        let item = OpenRow {
            id: 1,
            kind: Kind::Song,
            entries: Vec::new(),
        };
        let off = draw(
            true,
            Some((Kind::Song, "Manhã no monte")),
            Some(&item),
            1280.0,
            680.0,
            "pt-BR",
        );
        assert!(!off.one_click);
        assert_eq!(off.one_click, !true);
        let on = draw(
            false,
            Some((Kind::Song, "Manhã no monte")),
            Some(&item),
            1280.0,
            680.0,
            "en",
        );
        assert!(on.one_click);
        assert_eq!(on.one_click, !false);

        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let (bar, metrics) = bar_at(1280.0, 680.0);
        let pos = slots(bar, metrics).mode.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut toggled = false;
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(window(1280.0, 680.0)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let heading = Heading {
                        kind: item.kind,
                        title: "Manhã no monte",
                    };
                    let out = show(
                        ui,
                        bar,
                        metrics,
                        true,
                        &tr,
                        true,
                        Shown {
                            heading: Some(heading),
                            row: Some(&item),
                            find: Some(false),
                            deck: None,
                            add: None,
                        },
                    );
                    toggled |= out.toggle_preview;
                    assert!(!out.one_click);
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(
            toggled,
            "the switch click asks the app to toggle preview mode"
        );
    }

    #[test]
    fn the_header_menu_matches_the_row_menu_for_each_kind() {
        let options = vec![(1_i64, "Padrão".to_owned())];
        let presets = vec![(5_000_u32, "5 s".to_owned()), (10_000, "10 s".to_owned())];
        let kinds = [
            Kind::Song,
            Kind::Deck,
            Kind::Video,
            Kind::Image,
            Kind::Announcement,
        ];
        let ctx = egui::Context::default();
        for kind in kinds {
            let alone = [row(kind, "Item", menu_of(&options, &presets))];
            let state = State {
                rows: &alone,
                heading: "Culto",
                date: "",
                count: "",
                template: None,
                locked: false,
                can_close: true,
                confirm: None,
                checks: &[],
                name_edit: None,
                ready: Default::default(),
                projection: true,
                pick: &super::super::super::run_order::NO_PICK,
                one_open: true,
                missing: &[],
            };
            let mut got = None;
            ctx.run_ui(Default::default(), |ui| {
                got = open_row(ui, &state).map(|open| open.entries);
            })
            .drop_without_applying_deltas();
            let menu = menu_of(&options, &presets);
            let expect = entries(
                kind,
                &menu,
                Some(Moves {
                    up: None,
                    down: None,
                }),
            );
            assert_eq!(got.expect("a selected item"), expect, "{kind:?}");
        }

        let pair = [
            row(Kind::Song, "A", menu_of(&options, &presets)),
            row(Kind::Video, "B", menu_of(&options, &presets)),
        ];
        // Only the first is the open item. Down steps onto the video.
        let mut pair = pair;
        pair[1].selected = false;
        let state = State {
            rows: &pair,
            heading: "Culto",
            date: "",
            count: "",
            template: None,
            locked: false,
            can_close: true,
            confirm: None,
            checks: &[],
            name_edit: None,
            ready: Default::default(),
            projection: true,
            pick: &super::super::super::run_order::NO_PICK,
            one_open: true,
            missing: &[],
        };
        let mut got = None;
        ctx.run_ui(Default::default(), |ui| {
            got = open_row(ui, &state).map(|open| open.entries);
        })
        .drop_without_applying_deltas();
        let menu = menu_of(&options, &presets);
        assert_eq!(
            got.expect("the song"),
            entries(
                Kind::Song,
                &menu,
                Some(Moves {
                    up: None,
                    down: Some(1),
                }),
            )
        );

        let locked_rows = [row(Kind::Deck, "Deck", menu_of(&options, &presets))];
        let locked = State {
            rows: &locked_rows,
            heading: "Culto",
            date: "",
            count: "",
            template: None,
            locked: true,
            can_close: true,
            confirm: None,
            checks: &[],
            name_edit: None,
            ready: Default::default(),
            projection: true,
            pick: &super::super::super::run_order::NO_PICK,
            one_open: true,
            missing: &[],
        };
        let mut got = None;
        ctx.run_ui(Default::default(), |ui| {
            got = open_row(ui, &locked).map(|open| open.entries);
        })
        .drop_without_applying_deltas();
        let menu = menu_of(&options, &presets);
        assert_eq!(got.expect("rodar"), entries(Kind::Deck, &menu, None));
    }

    fn menu_of<'a>(options: &'a [(i64, String)], presets: &'a [(u32, String)]) -> Menu<'a> {
        Menu {
            template_label: Some("Padrão"),
            options,
            assigned: Some(1),
            record: true,
            deck: Some(DeckMenu {
                interval_ms: Some(10_000),
                looping: true,
                presets,
            }),
            own_background: true,
            show_file: true,
            encaixe: Some(patmos_core::Encaixe::Fit),
            video_end: Some(patmos_library::VideoEnd::Loop),
        }
    }

    #[test]
    fn dots_are_disabled_with_nothing_open() {
        let none = draw(true, None, None, 1280.0, 680.0, "pt-BR");
        assert!(!none.dots_enabled);
        let item = OpenRow {
            id: 4,
            kind: Kind::Image,
            entries: Vec::new(),
        };
        let some = draw(
            true,
            Some((Kind::Image, "Versículo")),
            Some(&item),
            1280.0,
            680.0,
            "en",
        );
        assert!(some.dots_enabled);
    }

    #[test]
    fn a_long_title_ellipsizes_before_the_switch_and_nothing_overlaps() {
        let title = "Manhã no monte ".repeat(24);
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            for lang in ["pt-BR", "en"] {
                let item = OpenRow {
                    id: 1,
                    kind: Kind::Song,
                    entries: Vec::new(),
                };
                let out = draw(
                    false,
                    Some((Kind::Song, title.as_str())),
                    Some(&item),
                    w,
                    h,
                    lang,
                );
                let slots = &out.slots;
                assert!(slots.title.width() > 8.0, "{w}x{h} {lang}");
                assert!(slots.title.right() <= slots.mode.left() + 0.5);
                let order = [slots.tile, slots.title, slots.mode, slots.hint, slots.dots];
                for (index, rect) in order.iter().enumerate() {
                    assert!(rect.width() > 0.0 && rect.height() > 0.0, "{rect:?}");
                    for other in order.iter().skip(index + 1) {
                        let hit = rect.intersect(*other);
                        assert!(
                            hit.width() <= 0.5 || hit.height() <= 0.5,
                            "{rect:?} overlaps {other:?} at {w}x{h} {lang}"
                        );
                    }
                }
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let (bar, metrics) = bar_at(w, h);
                let mut wider = false;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(window(w, h)),
                        ..Default::default()
                    },
                    |ui| {
                        let font = metrics.strong(TextRole::Title);
                        let full = ui
                            .painter()
                            .layout_no_wrap(title.clone(), font, ui.theme().text.primary)
                            .size()
                            .x;
                        wider = full > slots.title.width() + 1.0;
                    },
                )
                .drop_without_applying_deltas();
                assert!(
                    wider,
                    "the title is wider than its slot, so it ellipsizes, at {w}x{h} {lang}"
                );
                let _ = bar;
            }
        }
    }

    #[test]
    fn the_frame_forwards_the_switch_as_preview() {
        // The header test above checks the switch. This one checks the shell hands that
        // toggle to the top bar's Preview intent, which the app maps to toggle_preview.
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let screen = window(1280.0, 680.0);
        let metrics = window_metrics(screen.size(), SizeChoice::Auto);
        let laid = regions(
            screen,
            shown(),
            metrics,
            Centre {
                open: OpenItem::Nothing,
                busy: Busy::None,
                page: false,
                fundos_expanded: false,
            },
        );
        let pos = slots(laid.header, metrics).mode.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut saw = false;
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let input = empty_frame();
                    let out = frame(
                        ui,
                        shown(),
                        Centre {
                            open: OpenItem::Nothing,
                            busy: Busy::None,
                            page: false,
                            fundos_expanded: false,
                        },
                        &tr,
                        &input,
                    );
                    saw |= out
                        .intents
                        .contains(&super::super::super::top_bar::Intent::Preview);
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(saw);
    }

    fn one_card() -> SongCard {
        SongCard {
            heading: "Verso 1".to_owned(),
            text: "Luz da manhã".to_owned(),
            note: false,
            timing: None,
            next: false,
            live: true,
            waiting: false,
        }
    }

    fn song_in<'a>(title: &'a str, cards: &'a [SongCard]) -> SongIn<'a> {
        SongIn {
            title,
            cards,
            chosen: Some(0),
            edit: None,
            search: "",
            find: None,
            found: None,
            sections: &[],
            quick: false,
            models: &[],
            model: None,
            graph: None,
            projection: true,
        }
    }

    fn plain<'a>(kind: Kind, title: &'a str, selected: bool) -> Row<'a> {
        Row {
            id: 1,
            kind,
            title,
            live: false,
            selected,
            swatch: None,
            menu: Menu::default(),
            air: None,
            special: false,
            fixed: false,
            auto: None,
        }
    }

    fn centre_song() -> Centre {
        Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        }
    }

    fn pointer(pos: Pos2) -> [Vec<egui::Event>; 4] {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        [
            Vec::new(),
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ]
    }

    #[test]
    fn a_click_inside_the_hint_bubble_reaches_nothing_under_it_and_leaves_it_open() {
        let cards = [one_card()];
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let screen = window(1280.0, 680.0);
        let metrics = window_metrics(screen.size(), SizeChoice::Auto);
        let laid = regions(screen, shown(), metrics, centre_song());
        let mut bubble = Rect::NOTHING;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                bubble = bubble_rect(
                    ui,
                    slots(laid.header, metrics).hint,
                    metrics,
                    &tr.t("centre-hint-double"),
                );
            },
        )
        .drop_without_applying_deltas();
        // The bubble hangs over the slide grid. A press there must not open a card.
        let pos = bubble.center();
        assert!(bubble.contains(pos), "the click lands on the bubble");
        ctx.data_mut(|data| data.insert_temp(hint_id(), true));
        let mut song_intents = Vec::new();
        let mut viewer_intents = Vec::new();
        let mut open = false;
        for events in pointer(pos) {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let song = song_in("Manhã no monte", &cards);
                    let mut input = empty_frame();
                    input.song = Some(song);
                    input.bar.preview = true;
                    let out = frame(ui, shown(), centre_song(), &tr, &input);
                    song_intents.extend(out.song);
                    viewer_intents.extend(out.viewer);
                    open = ui
                        .data(|data| data.get_temp::<bool>(hint_id()))
                        .unwrap_or(false);
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(song_intents.is_empty());
        assert!(viewer_intents.is_empty());
        assert!(open, "a click on the bubble keeps it open");

        // A click outside still closes the bubble, and still reaches the switch.
        let switch = slots(laid.header, metrics).mode.center();
        assert!(!bubble.contains(switch));
        let mut saw_preview = false;
        for events in pointer(switch) {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let song = song_in("Manhã no monte", &cards);
                    let mut input = empty_frame();
                    input.song = Some(song);
                    input.bar.preview = true;
                    let out = frame(ui, shown(), centre_song(), &tr, &input);
                    saw_preview |= out
                        .intents
                        .contains(&super::super::super::top_bar::Intent::Preview);
                    open = ui
                        .data(|data| data.get_temp::<bool>(hint_id()))
                        .unwrap_or(false);
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(saw_preview, "the closing click still toggles the switch");
        assert!(!open, "a click outside the bubble closes it");
    }

    #[test]
    fn the_header_follows_what_is_open_and_a_library_song_has_no_menu() {
        let cards = [one_card()];
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let screen = window(1280.0, 680.0);
        let mut library = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                let song = song_in("Hino da biblioteca", &cards);
                let mut input = empty_frame();
                input.song = Some(song);
                library = Some(frame(ui, shown(), centre_song(), &tr, &input));
            },
        )
        .drop_without_applying_deltas();
        let library = library.expect("frame");
        assert_eq!(
            library.centre_heading,
            Some((Kind::Song, "Hino da biblioteca".to_owned()))
        );
        assert!(!library.centre_dots);

        let deck = [plain(Kind::Deck, "Sermão: Salmo 23", true)];
        let mut other = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                let song = song_in("Hino da biblioteca", &cards);
                let mut input = empty_frame();
                input.song = Some(song);
                input.run_order.rows = &deck;
                other = Some(frame(ui, shown(), centre_song(), &tr, &input));
            },
        )
        .drop_without_applying_deltas();
        let other = other.expect("frame");
        assert_eq!(
            other.centre_heading,
            Some((Kind::Song, "Hino da biblioteca".to_owned())),
            "a selected deck does not rename the open song"
        );
        assert!(!other.centre_dots);

        let selected = [plain(Kind::Song, "Manhã no monte", true)];
        let mut nothing = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                let mut input = empty_frame();
                input.run_order.rows = &selected;
                nothing = Some(frame(
                    ui,
                    shown(),
                    Centre {
                        open: OpenItem::Nothing,
                        busy: Busy::None,
                        page: false,
                        fundos_expanded: false,
                    },
                    &tr,
                    &input,
                ));
            },
        )
        .drop_without_applying_deltas();
        let nothing = nothing.expect("frame");
        assert_eq!(nothing.centre_heading, None);
        assert!(!nothing.centre_dots);
    }

    #[test]
    fn dots_stay_dimmed_when_the_open_item_is_not_the_selected_row() {
        let cards = [one_card()];
        let selected = [plain(Kind::Song, "Manhã no monte", true)];
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let screen = window(1280.0, 680.0);
        let metrics = window_metrics(screen.size(), SizeChoice::Auto);
        let laid = regions(screen, shown(), metrics, centre_song());
        let dots = slots(laid.header, metrics).dots;
        assert!(dots.width() > 0.0 && dots.height() > 0.0);

        let paint = |ctx: &egui::Context, open_item: Option<i64>, events: Vec<egui::Event>| {
            let mut out = None;
            let mut menu_open = false;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let song = song_in("Hino da biblioteca", &cards);
                    let mut input = empty_frame();
                    input.song = Some(song);
                    input.run_order.rows = &selected;
                    input.open_item = open_item;
                    out = Some(frame(ui, shown(), centre_song(), &tr, &input));
                    menu_open = egui::Popup::is_id_open(ui.ctx(), menu_id());
                },
            )
            .drop_without_applying_deltas();
            (out.expect("frame"), menu_open)
        };

        let (library, menu_open) = paint(&ctx, None, Vec::new());
        assert_eq!(
            library.centre_heading,
            Some((Kind::Song, "Hino da biblioteca".to_owned())),
            "the header names the open song, not the selected row"
        );
        assert!(
            !library.centre_dots,
            "a library song leaves ⋯ dimmed while a run-order song is selected"
        );
        assert!(!menu_open);

        let mut opened = false;
        for events in pointer(dots.center()) {
            let (out, menu_open) = paint(&ctx, None, events);
            assert!(!out.centre_dots);
            assert!(out.run_order.is_empty());
            opened |= menu_open;
        }
        assert!(!opened, "a dimmed ⋯ does not open the selected row's menu");

        let (same, _) = paint(&ctx, Some(selected[0].id), Vec::new());
        assert!(
            same.centre_dots,
            "⋯ is enabled when the open item is that selected row"
        );

        let (other, _) = paint(&ctx, Some(selected[0].id + 1), Vec::new());
        assert!(
            !other.centre_dots,
            "⋯ stays dimmed when a different row is open"
        );
    }

    #[test]
    fn the_header_is_disabled_while_a_run_order_confirm_is_up() {
        let cards = [one_card()];
        let rows = [plain(Kind::Song, "Manhã no monte", true)];
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let tr = Tr::new("pt-BR");
        let screen = window(1280.0, 680.0);
        let metrics = window_metrics(screen.size(), SizeChoice::Auto);
        let laid = regions(screen, shown(), metrics, centre_song());
        let mut preview = false;
        let mut dots = true;
        let mut opened = false;
        for events in pointer(slots(laid.header, metrics).mode.center())
            .into_iter()
            .chain(pointer(slots(laid.header, metrics).hint.center()))
            .chain(pointer(slots(laid.header, metrics).dots.center()))
        {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let song = song_in("Manhã no monte", &cards);
                    let mut input = empty_frame();
                    input.song = Some(song);
                    input.run_order.rows = &rows;
                    input.open_item = Some(rows[0].id);
                    input.run_order.confirm = Some(Confirm::RemoveLive);
                    let out = frame(ui, shown(), centre_song(), &tr, &input);
                    preview |= out
                        .intents
                        .contains(&super::super::super::top_bar::Intent::Preview);
                    dots = out.centre_dots;
                    opened |= ui
                        .data(|data| data.get_temp::<bool>(hint_id()))
                        .unwrap_or(false);
                    assert!(out.song.is_empty());
                },
            )
            .drop_without_applying_deltas();
        }
        assert!(!preview, "the switch does not toggle during the confirm");
        assert!(!dots, "⋯ is disabled during the confirm");
        assert!(!opened, "the hint does not open during the confirm");
    }

    fn empty_frame<'a>() -> super::super::super::shell::FrameIn<'a> {
        use super::super::super::shell::FrameIn;
        FrameIn {
            find_any: None,
            bar: super::super::super::top_bar::BarState {
                kind: super::super::super::top_bar::Kind::Nothing,
                motion: super::super::super::top_bar::Motion {
                    previous: false,
                    next: false,
                },
                auto_running: false,
                auto_mark: super::super::super::top_bar::AutoMark::Off,
                recording: false,
                next_item: false,
                black: false,
                hide_text: false,
                hide_background: false,
                title: None,
                place: None,
                panel: true,
                live_monitor: true,
                preview: true,
                graph: false,
                projection: true,
                projection_hidden: false,
                projector_gone: false,
                run_order: true,
                frozen: false,
                announcements: 0,
                on_output: false,
                wired: super::super::super::top_bar::Wired {
                    auto: false,
                    freeze: false,
                    announce: false,
                },
                floating: super::super::super::floating::Floating::default(),
                marks: super::super::super::settings::Marks::default(),
                native_menu: false,
                window_drag: false,
                left_inset: 0.0,
                captions: false,
            },
            notice: None,
            notice_warning: false,
            notice_count: None,
            add_in: None,
            fundo_side: None,
            programa: Default::default(),
            progress: None,
            notice_action: None,
            monitors: super::super::super::monitors::State {
                live_heading: "Programa",
                live_badge: None,
                frozen: None,
                background: None,
                auto_mark: super::super::super::top_bar::AutoMark::Off,
                auto_label: "",
                waiting: "",
                output_aspect: 16.0 / 9.0,
            },
            live_rows: None,
            viewer: None,
            floating: super::super::super::floating::Floating::default(),
            settings: None,
            settings_nav: None,
            settings_can_undo: false,
            size_choice: SizeChoice::Auto,
            setup: None,
            fundo: None,
            text_models: None,
            library: None,
            page: None,
            song_page: None,
            new_song: None,
            compare: None,
            edit_file: None,
            edit_deck: None,
            edit_fundo: None,
            dialog: false,
            run_order: State {
                rows: &[],
                heading: "",
                date: "",
                count: "",
                template: None,
                locked: true,
                can_close: false,
                confirm: None,
                checks: &[],
                name_edit: None,
                ready: Default::default(),
                projection: true,
                pick: &super::super::super::run_order::NO_PICK,
                one_open: true,
                missing: &[],
            },
            open_item: None,
            song: None,
            backgrounds: super::super::super::backgrounds::State {
                playlists: &[],
                playlist: 0,
                filter: None,
                sort: Default::default(),
                order: &[],
                tiles: &[],
                chosen: None,
                scope: super::super::super::backgrounds::Scope::default(),
                hidden: false,
                selected: &[],
                enabled: true,
                encaixe: None,
                looks: &[],
                rows: 1,
                search: "",
                colour_on: false,
                expanded: false,
            },
            bg_preview: None,
            start: None,
            recording: None,
        }
    }

    #[test]
    fn the_item_menu_fits_the_short_window_and_a_long_value_ellipsizes() {
        let long = "Modelo de letra com um nome longo demais para caber na coluna do menu";
        let options = [(7_i64, "Outro".to_owned())];
        let presets = [(5_000_u32, "5 s".to_owned()), (10_000, "10 s".to_owned())];
        for lang in ["pt-BR", "en"] {
            let song = Menu {
                template_label: Some(long),
                options: &options,
                assigned: None,
                record: true,
                encaixe: None,
                video_end: None,
                ..Menu::default()
            };
            let song_row = OpenRow {
                id: 1,
                kind: Kind::Song,
                entries: entries(Kind::Song, &song, None),
            };
            let (rect, _, texts) = painted_menu(lang, &song_row, None);
            let screen = window(960.0, 510.0);
            assert!(
                screen.contains_rect(rect),
                "{lang}: menu {rect:?} leaves {screen:?}"
            );
            assert!(
                texts.iter().any(|text| text.ends_with('…')),
                "{lang}: the long model name is not ellipsized in {texts:?}"
            );
            assert!(texts.iter().all(|text| text != long));

            let deck = Menu {
                deck: Some(DeckMenu {
                    interval_ms: Some(10_000),
                    looping: true,
                    presets: &presets,
                }),
                encaixe: Some(patmos_core::Encaixe::Fit),
                ..Menu::default()
            };
            let deck_row = OpenRow {
                id: 2,
                kind: Kind::Deck,
                entries: entries(
                    Kind::Deck,
                    &deck,
                    Some(Moves {
                        up: Some(0),
                        down: Some(2),
                    }),
                ),
            };
            let (rect, _, _) = painted_menu(lang, &deck_row, None);
            assert!(
                screen.contains_rect(rect),
                "{lang}: deck menu {rect:?} leaves {screen:?}"
            );
            let hover = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.12);
            let (_, sub, _) = painted_menu(lang, &deck_row, Some(hover));
            let sub = sub.expect("the first row opens its submenu");
            assert!(
                screen.contains_rect(sub),
                "{lang}: submenu {sub:?} leaves {screen:?}"
            );
        }
    }

    /// Opens the header menu at 960×510. `hover`, when set, is where the pointer rests on the
    /// settled frame, so a submenu can open. Returns the menu rectangle, the submenu's when one
    /// opened, and the painted text.
    fn painted_menu(
        lang: &str,
        row: &OpenRow<'_>,
        hover: Option<Pos2>,
    ) -> (Rect, Option<Rect>, Vec<String>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let screen = window(960.0, 510.0);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |_| {},
        )
        .drop_without_applying_deltas();
        egui::Popup::open_id(&ctx, menu_id());
        let (bar, metrics) = bar_at(960.0, 510.0);
        let tr = Tr::new(lang);
        let show_once = |events: Vec<egui::Event>| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let _ = show(
                        ui,
                        bar,
                        metrics,
                        true,
                        &tr,
                        true,
                        Shown {
                            heading: Some(Heading {
                                kind: row.kind,
                                title: "Item",
                            }),
                            row: Some(row),
                            find: Some(false),
                            deck: None,
                            add: None,
                        },
                    );
                },
            )
        };
        // The first open frame only measures. The second places the menu from that size, so its
        // rectangle and its rows disagree. The third frame is where a hover can hit a row.
        show_once(Vec::new()).drop_without_applying_deltas();
        show_once(Vec::new()).drop_without_applying_deltas();
        let moved = hover
            .map(|pos| vec![egui::Event::PointerMoved(pos)])
            .unwrap_or_default();
        let full = show_once(moved);
        let menu = ctx
            .read_response(menu_id())
            .map(|response| response.rect)
            .expect("the menu is open");
        let sub = ctx.data(|data| data.get_temp::<Rect>(egui::Id::unique("patmos-kit-submenu")));
        let texts = full
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect();
        full.drop_without_applying_deltas();
        (menu, sub, texts)
    }
}
