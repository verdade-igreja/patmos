//! Part 11 as built: the real Emet page (`view/emet.rs`) and Fundo animado page
//! (`view/fundo.rs`) drawn with the `plugins` fixture, the same states and frames. Each
//! ticket's look check compares this screen with the references.
//!
//! The tiles and previews are the gradient stand-ins the references use; the app paints still
//! frames and the moving backdrop in the same rectangles.

use eframe::egui;

use super::super::view::settings_design::{Connection, Status};
use super::super::view::{self, Busy};
use super::Screen;
use super::centre_today::FRAMES;
use super::plugins::{LOOKS, emet, rgb};
use super::today_panels::{Over, paint, topic, with_live};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "plugins-built",
    states: super::plugins::SCREEN.states,
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    // A menu held open by the "fundo-menu" state must not stay open in the next state.
    if state != "fundo-menu" {
        egui::Popup::close_all(ui.ctx());
    }
    let (which, page) = if let Some(rest) = state.strip_prefix("emet") {
        (
            view::Topic::Emet,
            view::SettingsPage::Emet(emet_page(rest, lang == "en")),
        )
    } else {
        (
            view::Topic::Plugins,
            view::SettingsPage::Plugins(Box::new(fundo(&tr, state))),
        )
    };
    with_live(&tr, |base| {
        paint(
            ui,
            &tr,
            base,
            Busy::None,
            topic(which),
            Over {
                settings: Some(page),
                ..Over::default()
            },
        );
    });
}

/// The Emet page in `state` ("-new", "-connecting", …), from the draft's fixture. A key in
/// the field is invented, and only ever drawn as dots.
pub(super) fn emet_page(state: &str, en: bool) -> view::EmetIn {
    let draft = emet(state, en);
    view::EmetIn {
        compare: Vec::new(),
        connection: match draft.connection {
            Connection::Not { address, key, busy } => view::EmetConnection::Not {
                address,
                key: if key {
                    "invented-key-0000".to_owned()
                } else {
                    String::new()
                },
                busy,
            },
            Connection::Yes { church, host } => view::EmetConnection::Yes { church, host },
        },
        services: draft
            .services
            .into_iter()
            .map(|service| view::EmetService {
                name: service.name,
                when: service.when,
                next: service.next,
            })
            .collect(),
        chosen: draft.chosen,
        status: match draft.status {
            Status::None => view::EmetLine::None,
            Status::Quiet(text) => view::EmetLine::Quiet(text),
            Status::Working(text, done) => view::EmetLine::Working(text, done),
            Status::Done(text) => view::EmetLine::Done(text),
            Status::Failed(text) => view::EmetLine::Failed(text),
        },
    }
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// The Fundo animado page in `state`: "fundo", "fundo-changed", "fundo-off", "fundo-menu",
/// "fundo-favorites" or "fundo-edit". Raios de luz is live and selected; "changed" has picked
/// purple light.
pub(super) fn fundo(tr: &Tr, state: &str) -> view::PluginsIn {
    let en = tr.lang() == "en";
    let on = state != "fundo-off";
    let changed = matches!(state, "fundo-changed" | "fundo-edit");
    let favorites = state == "fundo-favorites";
    let name =
        |row: &(&str, &str, [u8; 3], [u8; 3], bool)| (if en { row.1 } else { row.0 }).to_owned();
    let tiles = LOOKS
        .iter()
        .enumerate()
        .filter(|(_, row)| !favorites || row.4)
        .map(|(index, row)| view::FundoTile {
            id: index as u64 + 1,
            name: name(row),
            favorite: row.4,
            live: on && index == 0,
            selected: index == 0,
            picture: view::FundoPicture::Stand {
                field: rgb(row.2),
                light: rgb(row.3),
            },
        })
        .collect();
    let purple = patmos_backdrop::LIGHTS[3];
    let light = if changed { 3 } else { 0 };
    let base = name(&LOOKS[0]);
    let title = if changed {
        format!("{base} · {}", if en { purple.en } else { purple.pt })
    } else {
        base
    };
    let swatches = |list: &[patmos_backdrop::Swatch]| {
        (
            list.iter().map(|s| view::fundo_color(s.hex)).collect(),
            list.iter()
                .map(|s| (if en { s.en } else { s.pt }).to_owned())
                .collect(),
        )
    };
    let (fields, field_names) = swatches(&patmos_backdrop::FIELDS);
    let (lights, light_names) = swatches(&patmos_backdrop::LIGHTS);
    let mut filters = vec![tr.t("fundo-all"), tr.t("plugins-favorites")];
    filters.extend(
        [
            "plugins-family-navy",
            "plugins-family-blue",
            "plugins-family-gold",
            "plugins-family-green",
            "plugins-family-violet",
            "plugins-family-neutral",
        ]
        .into_iter()
        .map(|key| tr.t(key)),
    );
    let editor = (state == "fundo-edit").then(|| view::FundoEditor {
        title: title.clone(),
        scenes: (0..patmos_backdrop::SCENES.len())
            .map(|index| tr.t(&format!("plugins-scene-{index}")))
            .collect(),
        movements: vec![4, 0, 5],
        chosen_movement: 0,
        amount: 1.0,
        zoom: 1.0,
        seed: 0.0,
        hue: 0.0,
        sat: 1.0,
        layer_speed: 1,
        brightness: 0.65,
        loop_seconds: 16.0,
        bpm: String::new(),
        beats: String::new(),
        vignette: 0.35,
        grain: 1.5,
        tab: 0,
        lyrics: false,
        output_size: None,
        template: patmos_core::Template::standard(),
        name: title.clone(),
        live: true,
        can_overwrite: true,
        can_undo: false,
        starts: (0..6)
            .map(|scene| view::FundoStyle {
                scene,
                name: tr.t(&format!("plugins-scene-{scene}")),
                on: scene == 4,
                picture: view::FundoPicture::Stand {
                    field: view::fundo_color("#001b37"),
                    light: view::fundo_color("#d48c64"),
                },
            })
            .collect(),
        name_edit: None,
        colours: ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"].map(view::fundo_color),
        colour_name: tr.t("fundo-custom-colours"),
        style_name: tr.t("plugins-scene-4"),
    });
    view::PluginsIn {
        on,
        live_name: on.then(|| name(&LOOKS[0])),
        filter: usize::from(favorites),
        filters,
        tiles,
        preview: view::FundoPicture::Stand {
            field: view::fundo_color(&hex(LOOKS[0].2)),
            light: view::fundo_color(patmos_backdrop::LIGHTS[light].hex),
        },
        quick: view::FundoQuick {
            title,
            field: Some(0),
            light: Some(light),
            changed,
            live_unchanged: on && !changed,
        },
        editor,
        modelos: None,
        in_sheet: false,
        fields,
        field_names,
        lights,
        light_names,
        scheme: None,
        export: view::ExportNote::Idle,
        export_card: None,
        other: None,
        picker: None,
        delete: None,
        menu: (state == "fundo-menu").then_some(3),
    }
}
