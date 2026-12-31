//! Ticket 46 as built: "Do Emet" on the real Roteiros page, and the Emet page that is left
//! with the connection.

use eframe::egui;

use super::super::Screen;
use super::super::today_panels::{Over, orders_page, paint, topic, with_live};
use super::pen::FRAMES;
use crate::app::view::{
    self, Busy, EmetCard, EmetRow, EventTab, SettingsPage, SetupPage, SetupStart, Topic,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-emet-built",
    states: &[
        "not-connected",
        "row",
        "chosen",
        "brought",
        "plan",
        "working",
        "report",
        "offline",
        "loading",
        "settings",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let over = if state == "settings" {
        Over {
            settings: Some(SettingsPage::Emet(view::EmetIn {
                connection: view::EmetConnection::Yes {
                    church: "Igreja Central".to_owned(),
                    host: "emet.example.org".to_owned(),
                },
                status: view::EmetLine::None,
            })),
            ..Over::default()
        }
    } else {
        let mut page = orders_page(&tr, SetupStart::Template(1), Some(1), "");
        if let SetupPage::Orders(orders) = &mut page
            && state != "not-connected"
        {
            orders.emet = Some(row(state, lang == "en"));
            if orders
                .emet
                .as_ref()
                .is_some_and(|emet| emet.chosen.is_some())
            {
                orders.time = Some(0);
                orders.name = if lang == "en" {
                    "Sunday morning".to_owned()
                } else {
                    "Domingo de manhã".to_owned()
                };
            }
        }
        Over {
            setup: Some(page),
            ..Over::default()
        }
    };
    let which = if state == "settings" {
        Topic::Emet
    } else {
        Topic::Event(EventTab::New)
    };
    with_live(&tr, |base| {
        paint(ui, &tr, base, Busy::None, topic(which), over);
    });
}

fn row(state: &str, en: bool) -> EmetRow {
    let tr = Tr::new(if en { "en" } else { "pt-BR" });
    let card = |name: (&str, &str), when: (&str, &str), brought| EmetCard {
        name: if en { name.1 } else { name.0 }.to_owned(),
        when: if en { when.1 } else { when.0 }.to_owned(),
        brought,
    };
    let cards = vec![
        card(
            ("Domingo de manhã", "Sunday morning"),
            ("dom 3 jan · 09:00", "Sun 3 Jan · 09:00"),
            false,
        ),
        card(
            ("Domingo à noite", "Sunday night"),
            ("dom 3 jan · 18:00", "Sun 3 Jan · 18:00"),
            true,
        ),
        card(
            ("Quarta de oração", "Wednesday prayer"),
            ("qua 6 jan · 19:30", "Wed 6 Jan · 19:30"),
            false,
        ),
        card(
            ("Domingo de manhã", "Sunday morning"),
            ("dom 10 jan · 09:00", "Sun 10 Jan · 09:00"),
            false,
        ),
    ];
    let mut row = EmetRow {
        cards: if state == "loading" {
            Vec::new()
        } else {
            cards
        },
        chosen: match state {
            "chosen" | "working" => Some(0),
            "brought" | "plan" => Some(1),
            _ => None,
        },
        offline: (state == "offline").then(|| tr.t("emet-offline")),
        loading: state == "loading",
        busy: state == "working",
        line: view::EmetLine::None,
        plan: None,
        compare: Vec::new(),
    };
    let names = |pt: &str, english: &str| [("names", if en { english } else { pt }.to_owned())];
    match state {
        "plan" => {
            row.plan = Some(vec![
                tr.t_args("emet-plan-add", &names("Santo, Bondade", "Holy, Goodness")),
                tr.t_args(
                    "emet-plan-lyrics",
                    &names("Grande é o Senhor", "Great Is the Lord"),
                ),
                tr.t_count("emet-plan-media", 2),
            ]);
        }
        "working" => {
            row.line = view::EmetLine::Working(
                tr.t_numbers("emet-step-media", &[("n", 2), ("total", 3)]),
                0.5,
            );
        }
        "report" => {
            let kept = tr.t_count("emet-kept-both", 1);
            let done = tr.t_numbers(
                "emet-use-done",
                &[("items", 4), ("lyrics", 4), ("media", 2), ("failed", 0)],
            );
            let song = if en {
                "Great Is the Lord"
            } else {
                "Grande é o Senhor"
            };
            row.line = view::EmetLine::Done(format!("{done} {kept}: {song}."));
            row.compare = vec![song.to_owned()];
        }
        _ => {}
    }
    row
}
