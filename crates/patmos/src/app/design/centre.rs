//! Part 03, Centre: variants A and B of the new centre, drawn by the draft view
//! (`view/centre_design.rs`) over today's window (the `centre-today` fixture).
//!
//! Both follow the session's answers (`docs/design/03-centre/session.md`): no preview, Rápido
//! for every kind, the graph hidden, item settings in the item menu, "Publicar" the one button
//! that goes on air and "AO VIVO" a badge. They differ in where "Publicar" sits:
//! - A: in the centre header, always drawn, dimmed in Rápido.
//! - B: on the selected card, in Normal only.

use eframe::egui;

use super::super::view::centre_design::{Body, Draft, Entry, Labels, Slide, Variant2, show};
use super::super::view::{
    Busy, Centre, OpenItem, RunKind, Visibility, centre_rect, window_metrics,
};
use super::{Frame, Screen, centre_today};
use crate::i18n::Tr;

const FRAMES: &[Frame] = &[
    Frame {
        w: 1920.0,
        h: 1080.0,
        tag: "1080",
    },
    Frame {
        w: 1280.0,
        h: 680.0,
        tag: "680",
    },
];

const STATES: &[&str] = &[
    "nothing",
    "song-quick",
    "song-normal",
    "deck",
    "deck-menu",
    "video",
    "image",
    "announcement",
];

pub(super) const SCREEN_A: Screen = Screen {
    name: "centre-a",
    states: STATES,
    frames: FRAMES,
    draw: draw_a,
};

pub(super) const SCREEN_B: Screen = Screen {
    name: "centre-b",
    states: STATES,
    frames: FRAMES,
    draw: draw_b,
};

fn draw_a(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, Variant2::Header);
}

fn draw_b(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, Variant2::OnCard);
}

const LIVE_SLIDE: usize = 1;
const CHOSEN_SLIDE: usize = 3;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str, variant: Variant2) {
    let en = lang == "en";
    let pick = |pt: &'static str, en_text: &'static str| if en { en_text } else { pt };
    // Today's window around the centre: the run order, the top bar, the monitors.
    let today = match state {
        "song-quick" | "song-normal" => "song-quick",
        "deck-menu" => "deck",
        other => other,
    };
    centre_today::draw(ui, today, lang);

    let open = match state {
        "nothing" => OpenItem::Nothing,
        "song-quick" | "song-normal" => OpenItem::Song,
        "deck" | "deck-menu" => OpenItem::Deck,
        "video" => OpenItem::Video,
        "image" => OpenItem::Image,
        _ => OpenItem::Announcement,
    };
    let window = ui.max_rect();
    let visibility = Visibility {
        panel: true,
        live_monitor: true,
        strip: true,
        graph: false,
        fundos: true,
        preview: false,
    };
    let rect = centre_rect(
        window,
        visibility,
        Centre {
            open,
            busy: Busy::None,
            page: false,
        },
    );
    let metrics = window_metrics(window.size());

    let tr = Tr::new(lang);
    let song = centre_today::song(en);
    let cards = centre_today::cards(&tr, &song, Some(LIVE_SLIDE));
    let quick = state != "song-normal";
    let slides: Vec<Slide<'_>> = cards
        .iter()
        .enumerate()
        .map(|(index, card)| Slide {
            heading: &card.heading,
            text: &card.text,
            live: index == LIVE_SLIDE,
            selected: if quick {
                index == LIVE_SLIDE
            } else {
                index == CHOSEN_SLIDE
            },
        })
        .collect();

    let deck_menu = [
        Entry::Item(
            pick("Encaixe do arquivo", "File's fit"),
            Some(pick("Ajustar", "Fit")),
            true,
        ),
        Entry::Item(
            pick("Tempo por imagem", "Time per image"),
            Some("10 s"),
            true,
        ),
        Entry::Check(pick("Repetir no fim", "Repeat at the end"), true),
        Entry::Separator,
        Entry::Item(pick("Renomear…", "Rename…"), None, false),
        Entry::Item(pick("Abrir no Montar", "Open in Montar"), None, false),
        Entry::Separator,
        Entry::Danger(pick("Remover do roteiro", "Remove from the run order")),
    ];

    let (kind, title, body) = match state {
        "nothing" => (None, "", Body::Nothing),
        "song-quick" | "song-normal" => (
            Some(RunKind::Song),
            centre_today::title(en),
            Body::Song(&slides),
        ),
        "deck" | "deck-menu" => (
            Some(RunKind::Deck),
            pick("Sermão: Salmo 23", "Sermon: Psalm 23"),
            Body::Deck {
                count: 9,
                live: Some(2),
                selected: Some(2),
            },
        ),
        "video" => (
            Some(RunKind::Video),
            pick("Vinheta da série", "Series bumper"),
            Body::Video {
                live: true,
                paused: false,
                played: 83.0 / 250.0,
                time: "1:23 / 4:10",
                end: pick(
                    "Ao terminar: volta ao fundo",
                    "At the end: back to the background",
                ),
                volume: 0.8,
            },
        ),
        "image" => (
            Some(RunKind::Image),
            pick("Versículo do dia", "Verse of the day"),
            Body::Image {
                live: false,
                selected: true,
                aspect: 1080.0 / 1350.0,
            },
        ),
        _ => (
            Some(RunKind::Announcement),
            pick("Retiro de jovens", "Youth retreat"),
            Body::Announcement {
                text: pick(
                    "Retiro de jovens de 10 a 12 de janeiro, no sítio da igreja. Inscrições na \
                     recepção até domingo; vagas limitadas.",
                    "Youth retreat on 10–12 January, at the church's farm. Sign up at the \
                     welcome desk by Sunday; places are limited.",
                ),
                live: false,
                selected: true,
            },
        ),
    };
    // Rápido opens the image and the announcement without putting them on air; Normal is shown
    // for them so the Publicar placement is visible.
    let quick = !matches!(state, "image" | "announcement" | "song-normal");
    let draft = Draft {
        variant,
        kind,
        title,
        quick,
        body,
        menu: (state == "deck-menu").then_some(&deck_menu[..]),
        labels: Labels {
            publish: pick("Publicar", "Publish"),
            live: pick("AO VIVO", "LIVE"),
            quick: pick("Rápido", "Quick"),
            normal: "Normal",
            more: pick("Opções do item", "Item options"),
            nothing: pick("Nada aberto", "Nothing open"),
            nothing_hint: pick(
                "Clique em um item do roteiro para abri-lo aqui.",
                "Click an item in the run order to open it here.",
            ),
            add_images: pick("Adicionar imagens", "Add images"),
            volume: pick("Volume", "Volume"),
        },
    };
    show(ui, rect, metrics, &draft);
}
