//! Part 03, Centre: the new centre, drawn by the draft view (`view/centre_design.rs`) over
//! today's window (the `centre-today` fixture).
//!
//! It follows the session's answers (`docs/design/03-centre/session.md`): no preview, the graph
//! hidden, item settings in the item menu, "AO VIVO" a badge, and no "Publicar" button. The
//! header's "Publicar com" toggle says whether a slide goes on air by a double click (the
//! default) or a single click; Enter follows it (twice, or once).

use eframe::egui;

use super::super::view::centre_design::{Body, Draft, Entry, Labels, Slide, show};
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
    "song",
    "song-single",
    "song-hint",
    "song-single-hint",
    "deck",
    "deck-menu",
    "video",
    "image",
    "announcement",
];

pub(super) const SCREEN: Screen = Screen {
    name: "centre",
    states: STATES,
    frames: FRAMES,
    draw,
};

const LIVE_SLIDE: usize = 1;
const CHOSEN_SLIDE: usize = 3;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let en = lang == "en";
    let pick = |pt: &'static str, en_text: &'static str| if en { en_text } else { pt };
    // Today's window around the centre: the run order, the top bar, the monitors.
    let today = match state {
        s if s.starts_with("song") => "song-quick",
        "deck-menu" => "deck",
        other => other,
    };
    centre_today::draw(ui, today, lang);

    let open = match state {
        "nothing" => OpenItem::Nothing,
        s if s.starts_with("song") => OpenItem::Song,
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
    // Single click: the click put it on air, so the selection is the live slide. Double click:
    // one click selected a slide that is not on air yet.
    let single_click = state.starts_with("song-single");
    let slides: Vec<Slide<'_>> = cards
        .iter()
        .enumerate()
        .map(|(index, card)| Slide {
            heading: &card.heading,
            text: &card.text,
            live: index == LIVE_SLIDE,
            selected: if single_click {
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
        s if s.starts_with("song") => (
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
    let draft = Draft {
        kind,
        title,
        single_click,
        hint: state.ends_with("hint"),
        body,
        menu: (state == "deck-menu").then_some(&deck_menu[..]),
        labels: Labels {
            publish_with: pick("Publicar com", "Publish with"),
            live: pick("AO VIVO", "LIVE"),
            double_click: pick("Duplo clique", "Double click"),
            single_click: pick("Clique único", "Single click"),
            enter_hint: if single_click {
                pick(
                    "Um clique ou Enter põe no ar.",
                    "One click or Enter puts it on air.",
                )
            } else {
                pick(
                    "Dois cliques põem no ar. Com o teclado: o primeiro Enter seleciona, o \
                     segundo põe no ar.",
                    "A double click puts it on air. With the keyboard: the first Enter \
                     selects, the second puts it on air.",
                )
            },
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
