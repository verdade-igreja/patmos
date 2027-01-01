//! Part 14, the fundo animado editor: the built view (`view/fundo.rs`) in the Fundo sheet,
//! over the live fixture window, with the design fixture of ticket 04.
//!
//! Every name and colour is invented. Look names in pt-BR are the movement and the colour
//! scheme, as proposed in ticket 04. Export stays on the draft view until 13.

use eframe::egui::{self, Color32};
use patmos_kit::{SheetSpec, ThemeExt, sheet};

use super::super::view::fundo_editor_design::{self, Draft, Labels, Modelo, Movement, Scheme, Tab};
use super::super::view::{self, Busy, Floating};
use super::Screen;
use super::centre_today::FRAMES;
use super::today_panels::{Over, paint, with_live};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "fundo-editor",
    states: &[
        "basico",
        "cores",
        "camadas-1",
        "camadas-3",
        "modelos",
        "picker",
        "export",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    if state == "export" {
        draw_draft(ui, state, lang);
        return;
    }
    let tr = Tr::new(lang);
    let page = built(&tr, state);
    with_live(&tr, |base| {
        paint(
            ui,
            &tr,
            base,
            Busy::None,
            sheet_open(),
            Over {
                fundo: Some(page),
                ..Over::default()
            },
        );
    });
}

fn sheet_open() -> Floating {
    let mut floating = Floating::default();
    floating.open_sheet(view::Sheet::Fundo);
    floating
}

/// The design fixture on the built editor: Básico, Cores or Camadas.
fn built(tr: &Tr, state: &str) -> view::PluginsIn {
    let en = tr.lang() == "en";
    let name = if en { "Light rays" } else { "Raios de luz" }.to_owned();
    let tab = match state {
        "cores" | "picker" => 1,
        "camadas-1" | "camadas-3" => 2,
        _ => 0,
    };
    let movements = if state == "camadas-3" {
        vec![4, 0, 5]
    } else {
        vec![4]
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
        patmos_backdrop::Family::ALL
            .iter()
            .map(|family| tr.t(family_key(*family))),
    );
    view::PluginsIn {
        on: true,
        live_name: Some(name.clone()),
        filter: 0,
        filters,
        tiles: Vec::new(),
        preview: view::FundoPicture::Stand {
            field: view::fundo_color("#001b37"),
            light: view::fundo_color("#d48c64"),
        },
        quick: view::FundoQuick {
            title: name.clone(),
            field: None,
            light: None,
            changed: false,
            live_unchanged: false,
        },
        editor: Some(view::FundoEditor {
            featured: Vec::new(),
            sets: Vec::new(),
            locks: [false; 3],
            saved: true,
            title: name.clone(),
            scenes: (0..patmos_backdrop::SCENES.len())
                .map(|index| tr.t(&format!("plugins-scene-{index}")))
                .collect(),
            movements,
            chosen_movement: if state == "camadas-3" { 1 } else { 0 },
            amount: if state == "camadas-3" { 0.45 } else { 1.0 },
            zoom: 1.0,
            seed: 0.0,
            hue: 0.0,
            sat: 1.0,
            layer_speed: 1,
            brightness: 0.70,
            loop_seconds: 16.0,
            bpm: String::new(),
            beats: String::new(),
            vignette: 0.35,
            grain: 1.5,
            tab,
            lyrics: state == "basico",
            output_size: None,
            template: patmos_core::Template::standard(),
            name: name.clone(),
            live: true,
            can_overwrite: true,
            can_undo: false,
            starts: Vec::new(),
            name_edit: None,
            colours: ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"].map(view::fundo_color),
            colour_name: String::new(),
            style_name: String::new(),
        }),
        modelos: (state == "modelos").then(|| view::FundoModelos {
            looks: looks(en)
                .into_iter()
                .enumerate()
                .map(|(index, look)| view::FundoModelo {
                    index,
                    name: look.name.to_owned(),
                    picture: view::FundoPicture::Stand {
                        field: look.field,
                        light: look.light,
                    },
                })
                .collect(),
            search: String::new(),
            keep_colours: false,
        }),
        in_sheet: true,
        fields,
        field_names,
        lights,
        light_names,
        scheme: patmos_backdrop::PALETTES
            .iter()
            .position(|palette| palette.colors == ["#001b37", "#d48c64", "#ec9c6c", "#74c4dc"]),
        export: view::ExportNote::Idle,
        export_card: (state == "export").then_some(view::FundoExportCard {
            size: 0,
            fps: 0,
            format: 0,
            projector: false,
        }),
        other: None,
        picker: (state == "picker").then(|| view::FundoPicker {
            slot: crate::backdrop::Slot::Light,
            colour: [0xd4, 0x8c, 0x64],
            hex: "#d48c64".to_owned(),
        }),
        delete: None,
        menu: None,
    }
}

fn family_key(family: patmos_backdrop::Family) -> &'static str {
    match family {
        patmos_backdrop::Family::Navy => "plugins-family-navy",
        patmos_backdrop::Family::Blue => "plugins-family-blue",
        patmos_backdrop::Family::Gold => "plugins-family-gold",
        patmos_backdrop::Family::Green => "plugins-family-green",
        patmos_backdrop::Family::Violet => "plugins-family-violet",
        patmos_backdrop::Family::Neutral => "plugins-family-neutral",
    }
}

/// Export: still the draft, until ticket 13.
fn draw_draft(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let en = lang == "en";
    with_live(&tr, |base| {
        paint(
            ui,
            &tr,
            base,
            Busy::None,
            Floating::default(),
            Over::default(),
        );
    });
    let window = ui.max_rect();
    let metrics = view::window_metrics(window.size(), view::SizeChoice::Auto);
    ui.painter()
        .rect_filled(window, 0.0, ui.theme().surface.backdrop);
    let rect = view::sheet_rect(window, metrics);
    let title = labels(en).title;
    let close = labels(en).close;
    let fill = ui.theme().surface.control;
    let scenes = scenes(en);
    let field_names = field_names(en);
    let light_names = light_names(en);
    let fields = colours(&patmos_backdrop::FIELDS);
    let lights = colours(&patmos_backdrop::LIGHTS);
    let schemes = schemes(en);
    let looks = looks(en);
    let sizes = sizes(en);
    let rates = ["24", "30", "60"];
    let formats = formats();
    let movements_1 = [Movement {
        scene: scene_name(en, 4),
    }];
    let movements_3 = [
        Movement {
            scene: scene_name(en, 4),
        },
        Movement {
            scene: scene_name(en, 0),
        },
        Movement {
            scene: scene_name(en, 5),
        },
    ];
    let name = if en { "Light rays" } else { "Raios de luz" };
    let draft = draft_for(
        state,
        en,
        name,
        &scenes,
        &schemes,
        &fields,
        &field_names,
        &lights,
        &light_names,
        &looks,
        &movements_1,
        &movements_3,
        &sizes,
        &rates,
        &formats,
    );
    let _ = sheet(
        ui,
        metrics,
        rect,
        "fundo-editor",
        SheetSpec {
            title,
            close_label: close,
            fill,
        },
        |child, body| {
            fundo_editor_design::show(child, metrics, labels(en), &draft, body);
        },
    );
}

fn labels(en: bool) -> Labels<'static> {
    if en {
        Labels {
            title: "All settings: Light rays",
            close: "Close",
            tab_basic: "Basic",
            tab_colours: "Colours",
            tab_layers: "Layers",
            modelos: "Looks…",
            sortear: "Random",
            lock_move: "Lock movement",
            lock_colours: "Lock colours",
            lock_settings: "Lock settings",
            movement: "Movement",
            prev: "Previous movement",
            next: "Next movement",
            brightness: "Brightness",
            speed: "Speed",
            bpm: "BPM",
            beats: "Beats",
            tap: "Tap = 1",
            vignette: "Dark edges",
            dither: "Smoothing",
            name: "Name",
            schemes: "Colour schemes",
            field: "Field colour",
            light: "Light colour",
            light2: "Light 2",
            light3: "Light 3",
            other: "Other…",
            strength: "Strength",
            zoom: "Zoom",
            variation: "Variation",
            hue: "Hue",
            saturation: "Saturation",
            layer_speed: "Speed ×",
            add: "Add movement",
            remove: "Remove movement",
            lyrics: "Show sample lyrics",
            caption_live: "Preview. The projector keeps the earlier version until you click Use now.",
            search: "Search looks",
            keep_colours: "Keep my colours",
            picker_title: "Light colour",
            hex: "Hex",
            export_title: "Export video",
            export_size: "Size",
            export_fps: "Frames per second",
            export_format: "Format",
            export_go: "Export…",
            cancel: "Cancel",
            save: "Save",
            save_new: "Save as new",
            export: "Export video…",
            use_now: "Use now",
            sample: "Great is the Lord and most worthy of praise",
        }
    } else {
        Labels {
            title: "Todos os ajustes: Raios de luz",
            close: "Fechar",
            tab_basic: "Básico",
            tab_colours: "Cores",
            tab_layers: "Camadas",
            modelos: "Modelos…",
            sortear: "Sortear",
            lock_move: "Travar movimento",
            lock_colours: "Travar cores",
            lock_settings: "Travar ajustes",
            movement: "Movimento",
            prev: "Movimento anterior",
            next: "Próximo movimento",
            brightness: "Brilho",
            speed: "Velocidade",
            bpm: "BPM",
            beats: "Tempos",
            tap: "Tap = 1",
            vignette: "Bordas escuras",
            dither: "Suavizar faixas",
            name: "Nome",
            schemes: "Esquemas de cor",
            field: "Cor do fundo",
            light: "Cor da luz",
            light2: "Luz 2",
            light3: "Luz 3",
            other: "Outra…",
            strength: "Força",
            zoom: "Zoom",
            variation: "Variação",
            hue: "Matiz",
            saturation: "Saturação",
            layer_speed: "Velocidade ×",
            add: "Adicionar movimento",
            remove: "Remover movimento",
            lyrics: "Mostrar letra de exemplo",
            caption_live: "Prévia. O projetor mostra a versão de antes até você clicar em Usar agora.",
            search: "Buscar modelos",
            keep_colours: "Manter minhas cores",
            picker_title: "Cor da luz",
            hex: "Código",
            export_title: "Exportar vídeo",
            export_size: "Tamanho",
            export_fps: "Quadros por segundo",
            export_format: "Formato",
            export_go: "Exportar…",
            cancel: "Cancelar",
            save: "Salvar",
            save_new: "Salvar como novo",
            export: "Exportar vídeo…",
            use_now: "Usar agora",
            sample: "Grande é o Senhor e muito digno de louvor",
        }
    }
}

fn scenes(en: bool) -> Vec<String> {
    (0..20).map(|i| scene_name(en, i).to_owned()).collect()
}

fn scene_name(en: bool, index: usize) -> &'static str {
    const PT: [&str; 20] = [
        "Aurora",
        "Nuvens",
        "Bokeh",
        "Ondas",
        "Raios de luz",
        "Campo de estrelas",
        "Horizonte",
        "Brasas",
        "Neve",
        "Seda",
        "Lava",
        "Malha",
        "Cáusticas",
        "Mandala",
        "Vazamentos de luz",
        "Nebulosa",
        "Contornos",
        "Constelação",
        "Vitral",
        "Ondulações",
    ];
    const EN: [&str; 20] = [
        "Aurora",
        "Clouds",
        "Bokeh",
        "Waves",
        "Light rays",
        "Starfield",
        "Horizon",
        "Embers",
        "Snowfall",
        "Silk",
        "Lava lamp",
        "Mesh gradient",
        "Caustics",
        "Mandala",
        "Light leaks",
        "Nebula",
        "Contours",
        "Constellation",
        "Stained glass",
        "Ripples",
    ];
    if en { EN[index] } else { PT[index] }
}

fn field_names(en: bool) -> Vec<&'static str> {
    patmos_backdrop::FIELDS
        .iter()
        .map(|s| if en { s.en } else { s.pt })
        .collect()
}

fn light_names(en: bool) -> Vec<&'static str> {
    patmos_backdrop::LIGHTS
        .iter()
        .map(|s| if en { s.en } else { s.pt })
        .collect()
}

fn colours(list: &[patmos_backdrop::Swatch]) -> Vec<Color32> {
    list.iter()
        .map(|s| fundo_editor_design::rgb(s.hex))
        .collect()
}

fn schemes(en: bool) -> Vec<Scheme<'static>> {
    SCHEMES
        .iter()
        .map(|row| Scheme {
            name: if en { row.1 } else { row.0 },
            colors: [
                fundo_editor_design::rgb(row.2[0]),
                fundo_editor_design::rgb(row.2[1]),
                fundo_editor_design::rgb(row.2[2]),
                fundo_editor_design::rgb(row.2[3]),
            ],
        })
        .collect()
}

fn looks(en: bool) -> Vec<Modelo<'static>> {
    LOOKS
        .iter()
        .map(|row| Modelo {
            name: if en { row.1 } else { row.0 },
            field: fundo_editor_design::rgb(row.2),
            light: fundo_editor_design::rgb(row.3),
        })
        .collect()
}

fn sizes(en: bool) -> [&'static str; 4] {
    if en {
        ["Full HD", "4K", "HD", "Projector"]
    } else {
        ["Full HD", "4K", "HD", "Projetor"]
    }
}

fn formats() -> [&'static str; 2] {
    ["H.264", "ProRes"]
}

#[allow(clippy::too_many_arguments)]
fn draft_for<'a>(
    state: &str,
    _en: bool,
    name: &'a str,
    scenes: &'a [String],
    schemes: &'a [Scheme<'a>],
    fields: &'a [Color32],
    field_names: &'a [&'a str],
    lights: &'a [Color32],
    light_names: &'a [&'a str],
    looks: &'a [Modelo<'a>],
    movements_1: &'a [Movement<'a>],
    movements_3: &'a [Movement<'a>],
    sizes: &'a [&'a str],
    rates: &'a [&'a str],
    formats: &'a [&'a str],
) -> Draft<'a> {
    let tab = match state {
        "cores" | "picker" => Tab::Cores,
        "camadas-1" | "camadas-3" => Tab::Camadas,
        _ => Tab::Basico,
    };
    let movements = if state == "camadas-3" {
        movements_3
    } else {
        movements_1
    };
    Draft {
        tab,
        modelos: state == "modelos",
        picker: state == "picker",
        export: state == "export",
        lyrics: state == "basico",
        can_overwrite: true,
        field: fundo_editor_design::rgb("#001b37"),
        light: fundo_editor_design::rgb("#d48c64"),
        scenes,
        scene: 4,
        brightness: 0.70,
        speed: 0.24,
        speed_text: "16 s",
        bpm: "",
        beats: "",
        vignette: 0.35,
        dither: 0.19,
        dither_text: "1,5",
        name,
        schemes,
        scheme: Some(0),
        fields,
        field_names,
        field_pick: None,
        lights,
        light_names,
        light_picks: [None, None, None],
        movements,
        chosen_movement: if state == "camadas-3" { 1 } else { 0 },
        amount: if state == "camadas-3" { 0.45 } else { 1.0 },
        zoom: 0.5,
        zoom_text: "100 %",
        seed: 0.0,
        seed_text: "0",
        hue: 0.5,
        hue_text: "0 °",
        sat: 0.5,
        sat_text: "100 %",
        layer_speed: 0.0,
        layer_speed_text: "×1",
        looks,
        search: "",
        keep_colours: false,
        lock_move: false,
        lock_colours: true,
        lock_settings: false,
        picker_hex: "#d48c64",
        picker_hue: 0.06,
        picker_sat: 0.55,
        picker_val: 0.83,
        export_size: 0,
        export_fps: 0,
        export_format: 0,
        sizes,
        rates,
        formats,
    }
}

/// pt-BR name, English name, four hex colours. pt-BR names are the colour scheme.
const SCHEMES: [(&str, &str, [&str; 4]); 16] = [
    (
        "Arte completa",
        "Full art",
        ["#001b37", "#1d5f8a", "#74c4dc", "#ec9c6c"],
    ),
    (
        "Marinho e gelo",
        "Navy & Ice",
        ["#001b37", "#1d5f8a", "#74c4dc", "#dcd4d4"],
    ),
    (
        "Marinho e pôr do sol",
        "Navy & Sunset",
        ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"],
    ),
    (
        "Névoa",
        "Mist",
        ["#043454", "#74949c", "#dcd4d4", "#74c4dc"],
    ),
    (
        "Ouro do amanhecer",
        "Sunrise Gold",
        ["#2a0f1e", "#ff9f43", "#ffd36e", "#ff6f61"],
    ),
    (
        "Dia de sol",
        "Sunny Day",
        ["#0b2a5b", "#ffc93c", "#ffe9a8", "#4fc3f7"],
    ),
    (
        "Prado",
        "Spring Meadow",
        ["#06301f", "#7bd88f", "#d9f99d", "#fde68a"],
    ),
    (
        "Recife",
        "Coral Reef",
        ["#0a2a43", "#ff7f6e", "#ffb88c", "#2ec4b6"],
    ),
    (
        "Flor de pêssego",
        "Peach Blossom",
        ["#3a1030", "#ff9aa2", "#ffd1a9", "#ffe9c7"],
    ),
    (
        "Tropical",
        "Tropical",
        ["#002b36", "#00d2a8", "#ffd23f", "#ff6b6b"],
    ),
    (
        "Celebração",
        "Celebration",
        ["#1a0b3d", "#ff4fa3", "#ffcf3f", "#3ec9ff"],
    ),
    (
        "Céu azul",
        "Sky Blue",
        ["#0a3d8f", "#5ec8ff", "#cfeeff", "#ffe27a"],
    ),
    (
        "Lavanda",
        "Lavender Joy",
        ["#1c1247", "#b794f6", "#f9a8d4", "#fde68a"],
    ),
    (
        "Menta",
        "Fresh Mint",
        ["#053b3f", "#5eead4", "#a7f3d0", "#fef3c7"],
    ),
    (
        "Brilho quente",
        "Warm Glow",
        ["#3b1305", "#ff8a3d", "#ffc15e", "#fff1c1"],
    ),
    (
        "Ouro real",
        "Royal Gold",
        ["#0d1033", "#4a5be0", "#ffd166", "#fff3c4"],
    ),
];

/// pt-BR name (movement · scheme), English name, field, light.
const LOOKS: [(&str, &str, &str, &str); 18] = [
    (
        "Raios de luz · Marinho e pôr do sol",
        "Light rays · Navy & Sunset",
        "#001b37",
        "#d48c64",
    ),
    (
        "Nuvens · Marinho e gelo",
        "Clouds · Navy & Ice",
        "#001b37",
        "#1d5f8a",
    ),
    (
        "Aurora · Arte completa",
        "Aurora · Full art",
        "#001b37",
        "#1d5f8a",
    ),
    (
        "Malha · Marinho e gelo",
        "Mesh · Navy & Ice",
        "#001b37",
        "#043454",
    ),
    (
        "Brasas · Brilho quente",
        "Embers · Warm Glow",
        "#3b1305",
        "#ff8a3d",
    ),
    (
        "Seda · Lavanda",
        "Silk · Lavender Joy",
        "#1c1247",
        "#b794f6",
    ),
    ("Ondas · Céu azul", "Waves · Sky Blue", "#0a3d8f", "#5ec8ff"),
    (
        "Campo de estrelas · Ouro real",
        "Starfield · Royal Gold",
        "#0d1033",
        "#4a5be0",
    ),
    (
        "Horizonte · Dia de sol",
        "Horizon · Sunny Day",
        "#0b2a5b",
        "#ffc93c",
    ),
    ("Neve · Névoa", "Snowfall · Mist", "#043454", "#74949c"),
    (
        "Lava · Recife",
        "Lava lamp · Coral Reef",
        "#0a2a43",
        "#ff7f6e",
    ),
    (
        "Cáusticas · Tropical",
        "Caustics · Tropical",
        "#002b36",
        "#00d2a8",
    ),
    (
        "Mandala · Celebração",
        "Mandala · Celebration",
        "#1a0b3d",
        "#ff4fa3",
    ),
    (
        "Vazamentos de luz · Ouro do amanhecer",
        "Light leaks · Sunrise Gold",
        "#2a0f1e",
        "#ff9f43",
    ),
    (
        "Nebulosa · Flor de pêssego",
        "Nebula · Peach Blossom",
        "#3a1030",
        "#ff9aa2",
    ),
    (
        "Contornos · Prado",
        "Contours · Spring Meadow",
        "#06301f",
        "#7bd88f",
    ),
    (
        "Constelação · Menta",
        "Constellation · Fresh Mint",
        "#053b3f",
        "#5eead4",
    ),
    (
        "Vitral · Arte completa",
        "Stained glass · Full art",
        "#001b37",
        "#1d5f8a",
    ),
];
