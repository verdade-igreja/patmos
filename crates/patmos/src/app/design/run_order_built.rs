//! Part 02, Run order: the real view (`view/run_order.rs`) drawn with the part 02 fixture, for
//! the look checks. Same five columns as `run-order` (`design/run_order.rs`), so each PNG
//! compares one-to-one with the frozen references in `docs/design/02-run-order/reference/`.

use eframe::egui;

use super::super::view::{
    RunAutoMenu, RunAutoTransition, RunCheck, RunConfirm, RunDeckMenu, RunKind, RunMenu, RunRow,
    RunState, SizeChoice, run_order_event_menu, run_order_fold, run_order_show, window_metrics,
};
use super::Screen;
use super::run_order::{CHECKS, Column, DATE, FRAMES, Spec, each_column, pick};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "run-order-built",
    states: &["states", "chosen", "remove-section", "remove-many"],
    frames: FRAMES,
    draw,
};

/// The key of the announcement on air, the only one in the fixture.
const AIR_KEY: u64 = 7;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let shown = state;
    let tr = Tr::new(lang);
    let en = lang == "en";
    let metrics = window_metrics(ui.max_rect().size(), SizeChoice::Auto);
    let presets = vec![(5_000, "5 s".to_owned()), (10_000, "10 s".to_owned())];
    // Several rows chosen in every open column, from the second row on: the open item, others and
    // the one on air.
    let several = patmos_core::Pick {
        ids: vec![2, 3, 4],
        anchor: Some(2),
    };
    // One event menu is open at a time: closed here, opened again for the column that shows it.
    run_order_event_menu(ui.ctx(), false);
    each_column(ui, en, |ui, index, column, rect| {
        let rows: Vec<RunRow<'_>> = column
            .rows
            .iter()
            .enumerate()
            .map(|(at, spec)| row(at as i64 + 1, *spec, en, &presets))
            .collect();
        let checks = checks(column, en);
        let count = column.count(en);
        let sunday = pick(("Culto de domingo", "Sunday service"), en);
        let state = RunState {
            rows: &rows,
            heading: pick(column.heading, en),
            date: pick(DATE, en),
            count: &count,
            template: (!column.free()).then_some(sunday),
            locked: column.locked,
            can_close: !column.free(),
            // One question at a time: the first column that can ask.
            confirm: match shown {
                "remove-section" if index == 0 => Some(RunConfirm::RemoveSection {
                    id: 1,
                    items: 6,
                    live: true,
                }),
                "remove-many" if index == 0 => Some(RunConfirm::RemoveManyLive(3)),
                _ => None,
            },
            checks: &checks,
            name_edit: None,
            ready: Default::default(),
            projection: true,
            pick: if shown == "states" || column.locked {
                &crate::app::view::RUN_NO_PICK
            } else {
                &several
            },
            one_open: true,
            missing: &[],
        };
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt(("run-order-built", index))
                .max_rect(rect),
            |ui| {
                for (at, spec) in column.rows.iter().enumerate() {
                    if let Spec::Section { folded, .. } = spec {
                        run_order_fold(ui, at as i64 + 1, *folded);
                    }
                }
                if column.menu && shown == "states" {
                    run_order_event_menu(ui.ctx(), true);
                }
                // The checklist now sits in the bottom bar, under the column (01-shell/06-bars).
                let bar_h = metrics.px(32.0).min(rect.height());
                let column_rect = egui::Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.right(), rect.bottom() - bar_h),
                );
                let bar = egui::Rect::from_min_max(
                    egui::pos2(rect.left(), column_rect.bottom()),
                    rect.max,
                );
                ui.painter()
                    .rect_filled(bar, 0, patmos_kit::ThemeExt::theme(ui).surface.panel);
                let _ = run_order_show(ui, column_rect, bar, metrics, true, &tr, &state);
            },
        );
    });
}

fn checks(column: &Column, en: bool) -> Vec<RunCheck<'static>> {
    let Some((done, total)) = column.checks else {
        return Vec::new();
    };
    CHECKS
        .iter()
        .take(total)
        .enumerate()
        .map(|(at, two)| RunCheck {
            label: pick(*two, en),
            done: at < done,
        })
        .collect()
}

/// A fixture row as the real view takes it. A live announcement is one on air. The fold and the
/// live dot are not data: the view keeps the fold and works out the dot.
fn row(id: i64, spec: Spec, en: bool, presets: &[(u32, String)]) -> RunRow<'_> {
    let (kind, title, live, selected, auto) = match spec {
        Spec::Section { name, auto, .. } => (RunKind::Section, name, false, false, auto),
        Spec::Item {
            kind,
            title,
            live,
            selected,
        } => (kind, title, live, selected, None),
    };
    let on_air = kind == RunKind::Announcement && live;
    RunRow {
        id,
        kind,
        title: pick(title, en),
        live: live && !on_air,
        selected,
        swatch: None,
        menu: RunMenu {
            record: kind == RunKind::Song,
            show_file: matches!(kind, RunKind::Video | RunKind::Deck | RunKind::Image),
            deck: (kind == RunKind::Deck).then_some(RunDeckMenu {
                interval_ms: None,
                looping: false,
                presets,
            }),
            ..RunMenu::default()
        },
        air: on_air.then_some(AIR_KEY),
        special: kind == RunKind::Section && auto.is_none(),
        fixed: false,
        auto: auto.map(|running| RunAutoMenu {
            secs: 10,
            looping: false,
            transition: RunAutoTransition::Fade,
            running,
            steps: 0,
        }),
    }
}
