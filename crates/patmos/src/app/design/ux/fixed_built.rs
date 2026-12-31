//! Ticket 73 as built: the real run order in the window of the draft `ux-fixed`.

use eframe::egui::{self, Rect};

use super::super::Screen;
use super::fixed::around;
use super::pen::{DESIGN, Pen, say, window};
use crate::app::view::{
    RunAutoMenu, RunAutoTransition, RunConfirm, RunKind, RunMenu, RunRow, RunShownMenu, RunState,
    run_order_fold, run_order_show, run_order_shown_menu,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fixed-built",
    states: &["menu", "fixed", "remove", "add"],
    frames: DESIGN,
    draw,
};

// Apart from the ids of the window's own fixture under the column.
const WELCOME: i64 = 101;
const SINGING: i64 = 104;

fn row(id: i64, kind: RunKind, title: &str) -> RunRow<'_> {
    RunRow {
        id,
        kind,
        title,
        live: false,
        selected: false,
        swatch: None,
        menu: RunMenu::default(),
        air: None,
        special: false,
        fixed: false,
        auto: None,
    }
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let (parts, metrics) = window(ui, lang, true);
    around(&mut Pen { ui, m: metrics }, &parts, lang);
    let welcome = say(lang, "Boas-vindas", "Welcome");
    let mut header = row(WELCOME, RunKind::Section, welcome);
    header.fixed = state != "menu";
    header.auto = Some(RunAutoMenu {
        secs: 10,
        looping: false,
        transition: RunAutoTransition::Fade,
        running: false,
        steps: 0,
    });
    let mut song = row(
        105,
        RunKind::Song,
        say(lang, "Grande é o Senhor", "Great is the Lord"),
    );
    song.selected = true;
    song.live = true;
    let mut rows = vec![
        header,
        row(102, RunKind::Video, say(lang, "Abertura", "Opening loop")),
        row(
            103,
            RunKind::Deck,
            say(lang, "Wi-Fi e ofertas", "Wi-Fi and offering"),
        ),
        row(SINGING, RunKind::Section, say(lang, "Louvor", "Singing")),
        song,
        row(
            106,
            RunKind::Song,
            say(lang, "Quão grande é o meu Deus", "How great is our God"),
        ),
    ];
    let missing = if state == "add" {
        rows.drain(..3);
        vec![(WELCOME, welcome.to_owned())]
    } else {
        Vec::new()
    };
    let count = tr.t_args("run-meta-count", &[("count", "4".to_owned())]);
    let run = RunState {
        rows: &rows,
        heading: say(lang, "Culto de domingo", "Sunday service"),
        date: say(lang, "Dom, 7 dez", "Sun, 7 Dec"),
        count: &count,
        template: None,
        locked: false,
        can_close: true,
        confirm: (state == "remove").then_some(RunConfirm::RemoveFixed {
            id: WELCOME,
            items: 2,
            live: false,
        }),
        checks: &[],
        name_edit: None,
        ready: Default::default(),
        projection: true,
        pick: &crate::app::view::RUN_NO_PICK,
        one_open: false,
        missing: &missing,
    };
    // The window is kept from state to state: a menu of the last one is closed.
    if matches!(state, "fixed" | "remove") {
        egui::Popup::close_all(ui.ctx());
    }
    run_order_shown_menu(
        ui.ctx(),
        match state {
            "menu" => Some(RunShownMenu::Row(WELCOME)),
            "add" => Some(RunShownMenu::Add(SINGING)),
            _ => None,
        },
    );
    let bar = Rect::from_min_max(
        egui::pos2(parts.left.left(), parts.bottom.top()),
        egui::pos2(parts.left.right(), parts.bottom.bottom()),
    );
    // Over the window's own column, under its own ids.
    let over = egui::UiBuilder::new()
        .id_salt("ux-fixed-built")
        .max_rect(parts.window);
    ui.scope_builder(over, |ui| {
        let panel = patmos_kit::ThemeExt::theme(ui).surface.panel;
        ui.painter().rect_filled(parts.left, 0, panel);
        for section in [WELCOME, SINGING] {
            run_order_fold(ui, section, false);
        }
        let _ = run_order_show(ui, parts.left, bar, metrics, true, &tr, &run);
    });
}
