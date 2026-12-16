//! The centre header: kind tile, title, the one-click switch, the hint and "⋯".
//!
//! The rectangles are the draft's (`centre_design::header`). Only colours change with state.
//! "⋯" lists [`super::super::run_order::entries`] for the selected row, the same list as that
//! row's own "⋯".

use eframe::egui::{self, Align2, CornerRadius, Id, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Icon, IconButton, Metrics, Switch, TextRole, ThemeExt, Variant, radius, size, space,
};

use super::super::RUN_MENU_W;
use super::super::run_order::{self, OpenRow, entry_label, kind_icon};
use crate::i18n::Tr;

pub(crate) const HEADER_H: f32 = 46.0;
pub(crate) const TILE: f32 = 22.0;
/// The "Publicar com um clique" switch: track and its label, in either language.
pub(crate) const CLICK_W: f32 = 180.0;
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
    pub hint: Rect,
    pub dots: Rect,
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
    let mode = Rect::from_min_size(
        Pos2::new(
            hint.left() - metrics.space(space::XS) - metrics.px(CLICK_W),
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
    Slots {
        tile,
        title,
        mode,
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
    pub menu: Vec<run_order::Intent>,
    pub hint: Option<HintBubble>,
    #[cfg(test)]
    pub one_click: bool,
    #[cfg(test)]
    pub dots_enabled: bool,
    #[cfg(test)]
    pub slots: Slots,
}

/// Kind tile, title, then from the right: "⋯", the hint icon and the one-click switch.
/// The bubble is returned so the caller can paint it over the body.
pub(crate) fn show(
    ui: &mut egui::Ui,
    bar: Rect,
    metrics: Metrics,
    enabled: bool,
    tr: &Tr,
    preview_mode: bool,
    item: Option<&OpenRow<'_>>,
) -> Out {
    let one_click = one_click_on(preview_mode);
    let placed = slots(bar, metrics);
    let mut out = Out {
        toggle_preview: false,
        menu: Vec::new(),
        hint: None,
        #[cfg(test)]
        one_click,
        #[cfg(test)]
        dots_enabled: item.is_some() && enabled,
        #[cfg(test)]
        slots: Slots {
            tile: placed.tile,
            title: placed.title,
            mode: placed.mode,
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
    let has_item = item.is_some();
    let dots_on = place(ui, placed.dots, "dots", |child| {
        IconButton::new(Icon::Dots, &tr.t("centre-item-menu"))
            .variant(Variant::Ghost)
            .on(open_menu)
            .enabled(has_item && enabled)
            .show(child, metrics, "dots")
            .intent
            .is_some()
    });
    if has_item && enabled && dots_on {
        egui::Popup::toggle_id(ui.ctx(), menu_id());
    }
    if !has_item || !enabled {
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
            .show(child, metrics, "hint")
            .intent
            .is_some()
    });
    if enabled && hint_on {
        hint_open = !hint_open;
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

    match item.map(|item| (item.kind, item.title)) {
        Some((kind, title)) => {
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
    if hint_open {
        out.hint = Some(HintBubble {
            icon: placed.hint,
            text: hint_tip,
        });
    }

    if egui::Popup::is_id_open(ui.ctx(), menu_id())
        && let Some(item) = item
    {
        out.menu = show_menu(ui, placed.dots, metrics, tr, item);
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
pub(crate) fn paint_hint(ui: &egui::Ui, hint: &HintBubble, metrics: Metrics) {
    let rect = bubble_rect(ui, hint.icon, metrics, &hint.text);
    let theme = ui.theme();
    let pad = metrics.space(space::MD);
    ui.painter().rect(
        rect,
        CornerRadius::same(metrics.radius(radius::MD)),
        theme.surface.card,
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Inside,
    );
    let galley = ui.painter().layout(
        hint.text.clone(),
        metrics.font(TextRole::Body),
        theme.text.primary,
        metrics.px(HINT_W),
    );
    ui.painter()
        .galley(rect.min + Vec2::splat(pad), galley, theme.text.primary);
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
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    patmos_kit::Menu::new(RUN_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        for entry in &item.entries {
            let label = entry_label(tr, entry.text);
            let Some(action) = entry.action else {
                body.heading(&label);
                continue;
            };
            let pressed = body
                .item(&label)
                .check(entry.check)
                .enabled(entry.enabled)
                .separator(entry.separator)
                .danger(entry.danger)
                .show();
            if pressed.intent.is_some() {
                picked = Some(action);
                body.close();
            }
        }
    });
    picked
        .and_then(|action| action.intent(item.id))
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use eframe::egui::{self, Pos2, Rect, Vec2};

    use super::super::super::run_order::{
        DeckMenu, Kind, Menu, Moves, OpenRow, Row, State, entries, open_row,
    };
    use super::super::super::shell::{Busy, Centre, OpenItem, Visibility, frame, regions};
    use super::super::super::window_metrics::window_metrics;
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
            preview: false,
        }
    }

    fn bar_at(w: f32, h: f32) -> (Rect, Metrics) {
        let window = window(w, h);
        let metrics = window_metrics(window.size());
        let laid = regions(
            window,
            shown(),
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: false,
            },
        );
        (laid.header, metrics)
    }

    fn draw(preview_mode: bool, item: Option<&OpenRow<'_>>, w: f32, h: f32, lang: &str) -> Out {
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
                out = Some(show(ui, bar, metrics, true, &tr, preview_mode, item));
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
            auto: None,
        }
    }

    #[test]
    fn the_switch_is_preview_mode_turned_round_and_a_click_asks_to_toggle_it() {
        let item = OpenRow {
            id: 1,
            kind: Kind::Song,
            title: "Manhã no monte",
            entries: Vec::new(),
        };
        let off = draw(true, Some(&item), 1280.0, 680.0, "pt-BR");
        assert!(!off.one_click);
        assert_eq!(off.one_click, !true);
        let on = draw(false, Some(&item), 1280.0, 680.0, "en");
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
                    let out = show(ui, bar, metrics, true, &tr, true, Some(&item));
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
        }
    }

    #[test]
    fn dots_are_disabled_with_nothing_open() {
        let none = draw(true, None, 1280.0, 680.0, "pt-BR");
        assert!(!none.dots_enabled);
        let item = OpenRow {
            id: 4,
            kind: Kind::Image,
            title: "Versículo",
            entries: Vec::new(),
        };
        let some = draw(true, Some(&item), 1280.0, 680.0, "en");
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
                    title: &title,
                    entries: Vec::new(),
                };
                let out = draw(false, Some(&item), w, h, lang);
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
        let metrics = window_metrics(screen.size());
        let laid = regions(
            screen,
            shown(),
            metrics,
            Centre {
                open: OpenItem::Nothing,
                busy: Busy::None,
                page: false,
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

    fn empty_frame() -> super::super::super::shell::FrameIn<'static> {
        use super::super::super::shell::FrameIn;
        FrameIn {
            bar: super::super::super::top_bar::BarState {
                kind: super::super::super::top_bar::Kind::Nothing,
                motion: super::super::super::top_bar::Motion {
                    previous: false,
                    next: false,
                },
                auto_running: false,
                auto_mark: super::super::super::top_bar::AutoMark::Off,
                recording: false,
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
                run_order: true,
                frozen: false,
                announcing: false,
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
            monitors: super::super::super::monitors::State {
                live_heading: "Programa",
                live_badge: None,
                frozen: None,
                auto_mark: super::super::super::top_bar::AutoMark::Off,
                waiting: "",
                output_aspect: 16.0 / 9.0,
            },
            next_heading: "Próximo",
            viewer: None,
            floating: super::super::super::floating::Floating::default(),
            settings: None,
            announcements: None,
            setup: None,
            editor: None,
            text_models: None,
            library: None,
            detail: None,
            song_editor: None,
            arrangement: None,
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
            },
            song: None,
            backgrounds: super::super::super::backgrounds::State {
                playlists: &[],
                playlist: 0,
                tab: super::super::super::backgrounds::Tab::Images,
                tiles: &[],
                chosen: None,
                enabled: true,
                encaixe: None,
            },
            bg_preview: None,
            recording: None,
        }
    }
}
