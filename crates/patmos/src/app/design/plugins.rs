//! Part 11, the Emet page and the Fundo animado page: the draft view
//! (`view/settings_design.rs`) in the topic panel, over the live fixture window.
//!
//! Every name, address, date and colour is invented.

use eframe::egui::{self, Color32};

use super::super::view::settings_design::{
    Connection, Draft, EditDraft, EmetDraft, FundoDraft, Look, Service, Status,
};
use super::super::view::{self, Busy};
use super::Screen;
use super::centre_today::FRAMES;
use super::today_panels::{Over, paint, topic, with_live};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "plugins",
    states: &[
        "emet-new",
        "emet-connecting",
        "emet-refused",
        "emet",
        "emet-working",
        "emet-done",
        "emet-offline",
        "emet-empty",
        "fundo",
        "fundo-changed",
        "fundo-off",
        "fundo-menu",
        "fundo-favorites",
        "fundo-edit",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let en = lang == "en";
    let (which, draft) = if let Some(rest) = state.strip_prefix("emet") {
        (view::Topic::Emet, Draft::Emet(emet(rest, en)))
    } else if state == "fundo-edit" {
        (view::Topic::Plugins, Draft::Edit(edit(en)))
    } else {
        (view::Topic::Plugins, Draft::Fundo(fundo(state, en)))
    };
    with_live(&tr, |base| {
        paint(
            ui,
            &tr,
            base,
            Busy::None,
            topic(which),
            Over {
                settings: Some(view::SettingsPage::Draft(draft)),
                ..Over::default()
            },
        );
    });
}

pub(super) fn emet(state: &str, en: bool) -> EmetDraft {
    let l = |pt: &str, e: &str| if en { e.to_owned() } else { pt.to_owned() };
    let address = "https://emet.example.org".to_owned();
    let connection = match state {
        "-new" => Connection::Not {
            address: String::new(),
            key: false,
            busy: false,
        },
        "-connecting" | "-refused" => Connection::Not {
            address,
            key: true,
            busy: state == "-connecting",
        },
        _ => Connection::Yes {
            church: l("Igreja Central", "Central Church"),
            host: "emet.example.org".to_owned(),
        },
    };
    let services = if matches!(state, "-new" | "-connecting" | "-refused" | "-empty") {
        Vec::new()
    } else {
        vec![
            Service {
                name: l("Culto da noite", "Evening service"),
                when: l("dom 20 dez · 19:00", "Sun 20 Dec · 19:00"),
                next: true,
            },
            Service {
                name: l("Culto da manhã", "Morning service"),
                when: l("dom 20 dez · 09:30", "Sun 20 Dec · 09:30"),
                next: false,
            },
            Service {
                name: l("Véspera de Natal", "Christmas Eve"),
                when: l("qui 24 dez · 20:00", "Thu 24 Dec · 20:00"),
                next: false,
            },
            Service {
                name: l("Culto da noite", "Evening service"),
                when: l("dom 27 dez · 19:00", "Sun 27 Dec · 19:00"),
                next: false,
            },
        ]
    };
    let status = match state {
        "-connecting" => Status::Working(l("Conectando…", "Connecting…"), 0.3),
        "-refused" => Status::Failed(l(
            "O Emet não aceitou esta chave. Peça uma nova a quem cuida do Emet.",
            "Emet did not accept this key. Ask whoever looks after Emet for a new one.",
        )),
        "" => Status::Quiet(l(
            "Última vez: hoje às 14:02.",
            "Last time: today at 14:02.",
        )),
        "-working" => Status::Working(
            l("Baixando a mídia… 2 de 3", "Downloading the media… 2 of 3"),
            0.66,
        ),
        "-done" => Status::Done(l(
            "Pronto: 6 músicas no roteiro do culto, 8 letras e 3 arquivos de mídia na Biblioteca.",
            "Done: 6 items in the run order, 8 lyrics and 3 media files.",
        )),
        "-offline" => Status::Failed(l(
            "Sem conexão com o Emet. Confira a internet e tente de novo.",
            "No connection to Emet. Check the internet and try again.",
        )),
        _ => Status::None,
    };
    EmetDraft {
        chosen: (!services.is_empty()).then_some(0),
        connection,
        services,
        status,
    }
}

/// Portuguese name, English name, field colour, light colour, favourite.
pub(super) type LookRow = (&'static str, &'static str, [u8; 3], [u8; 3], bool);

pub(super) const LOOKS: [LookRow; 9] = [
    (
        "Raios de luz",
        "Light rays",
        [5, 8, 26],
        [59, 108, 255],
        true,
    ),
    ("Aurora", "Aurora", [3, 16, 20], [47, 208, 200], false),
    ("Brasas", "Embers", [20, 6, 4], [255, 122, 47], true),
    ("Seda", "Silk", [13, 7, 24], [138, 77, 255], false),
    ("Nuvens", "Clouds", [10, 15, 26], [159, 180, 216], false),
    ("Trigo", "Wheat", [20, 15, 4], [224, 184, 74], true),
    ("Mar calmo", "Calm sea", [2, 16, 24], [47, 159, 208], false),
    ("Estrelas", "Stars", [2, 3, 10], [200, 212, 255], false),
    ("Horizonte", "Horizon", [18, 10, 20], [255, 159, 107], false),
];

pub(super) fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    patmos_kit::color_from_rgba([r, g, b, 255])
}

fn looks(en: bool) -> Vec<Look> {
    LOOKS
        .iter()
        .map(|(pt, e, field, accent, favorite)| Look {
            name: (if en { *e } else { *pt }).to_owned(),
            field: rgb(*field),
            accent: rgb(*accent),
            favorite: *favorite,
        })
        .collect()
}

/// The field colours offered, darkest first. The first is the light-rays field.
fn fields() -> Vec<Color32> {
    [
        [5, 8, 26],
        [2, 16, 24],
        [3, 16, 20],
        [13, 7, 24],
        [20, 6, 4],
        [20, 15, 4],
        [12, 12, 12],
    ]
    .into_iter()
    .map(rgb)
    .collect()
}

/// The light colours offered. The first is the light-rays accent; the fourth is purple.
fn accents() -> Vec<Color32> {
    [
        [59, 108, 255],
        [47, 208, 200],
        [74, 208, 138],
        [138, 77, 255],
        [255, 122, 47],
        [224, 184, 74],
        [220, 220, 230],
    ]
    .into_iter()
    .map(rgb)
    .collect()
}

fn fundo(state: &str, en: bool) -> FundoDraft {
    let changed = state == "fundo-changed";
    FundoDraft {
        looks: looks(en),
        live: (state != "fundo-off").then_some(0),
        filter: usize::from(state == "fundo-favorites"),
        menu: (state == "fundo-menu").then_some(2),
        // The live tile is selected when the page opens; "changed" has picked purple light.
        selected: 0,
        fields: fields(),
        field: 0,
        accents: accents(),
        accent: if changed { 3 } else { 0 },
        changed,
    }
}

fn edit(en: bool) -> EditDraft {
    let mut look = looks(en).swap_remove(0);
    look.accent = rgb([138, 77, 255]);
    EditDraft {
        look,
        scene: (if en { "Light rays" } else { "Raios de luz" }).to_owned(),
        fields: fields(),
        field: 0,
        accents: accents(),
        accent: 3,
        brightness: 0.65,
        motion: 0.4,
        live: true,
    }
}
