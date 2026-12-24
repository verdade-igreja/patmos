//! Part 03, Centre: the new centre, drawn by the draft view (`view/centre_design.rs`) over
//! today's window (the `centre-today` fixture).
//!
//! It follows the session's answers (`docs/design/03-centre/session.md`): no preview, the graph
//! hidden, item settings in the item menu, "AO VIVO" a badge, and no "Publicar" button. The
//! header's "Publicar com um clique" switch says whether a slide goes on air by a double click (the
//! default) or a single click; Enter follows it (twice, or once).

use eframe::egui;

use super::super::view::centre_design::{Body, Draft, Entry, Labels, Slide, show};
use super::super::view::{
    Busy, Centre, OpenItem, RunKind, SizeChoice, Visibility, centre_rect, window_metrics,
};
use super::{Frame, Screen, centre_today};
use crate::i18n::Tr;

pub(super) const FRAMES: &[Frame] = &[Frame {
    w: 1920.0,
    h: 1080.0,
    tag: "1080",
}];

pub(super) const STATES: &[&str] = &[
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

/// What both centre screens share: which today's window to draw, and the centre's own state.
pub(super) struct Scene {
    pub today: &'static str,
    /// The header switch is on: a single click publishes (`preview_mode` is off).
    pub single_click: bool,
    pub hint: bool,
    pub menu: bool,
}

pub(super) fn scene(state: &str) -> Scene {
    Scene {
        today: match state {
            s if s.starts_with("song") => "song-quick",
            "deck" | "deck-menu" => "deck",
            "video" => "video",
            "image" => "image",
            "announcement" => "announcement",
            _ => "nothing",
        },
        single_click: state.starts_with("song-single"),
        hint: state.ends_with("hint"),
        menu: state == "deck-menu",
    }
}

/// The slides, deck, video, image and announcement both screens are given. The design screen
/// paints them with the draft; `centre-built` paints the same items through the real view.
pub(super) struct Fixture {
    pub en: bool,
    pub title: &'static str,
    pub slides: Vec<(String, String, bool, bool)>,
    pub deck_count: usize,
    pub deck_at: usize,
    pub video_time: &'static str,
    pub video_end: &'static str,
    pub image_aspect: f32,
    pub announcement: &'static str,
    pub video_played: f32,
    pub video_volume: f32,
    pub menu: Vec<MenuRow>,
}

/// One row of the deck's "⋯", shared so both screens list the same settings.
pub(super) enum MenuRow {
    Item(&'static str, Option<&'static str>, bool),
    Check(&'static str),
    Separator,
    Danger(&'static str),
}

pub(super) fn fixture(state: &str, lang: &str) -> Fixture {
    let en = lang == "en";
    let pick = |pt: &'static str, en_text: &'static str| if en { en_text } else { pt };
    let shown = scene(state);
    let tr = Tr::new(lang);
    let song = centre_today::song(en);
    let cards = centre_today::cards(&tr, &song, Some(LIVE_SLIDE));
    let slides = cards
        .iter()
        .enumerate()
        .map(|(index, card)| {
            (
                card.heading.clone(),
                card.text.clone(),
                index == LIVE_SLIDE,
                if shown.single_click {
                    index == LIVE_SLIDE
                } else {
                    index == CHOSEN_SLIDE
                },
            )
        })
        .collect();
    Fixture {
        en,
        title: match state {
            "nothing" => "",
            s if s.starts_with("song") => centre_today::title(en),
            "deck" | "deck-menu" => pick("Sermão: Salmo 23", "Sermon: Psalm 23"),
            "video" => pick("Vinheta da série", "Series bumper"),
            "image" => pick("Versículo do dia", "Verse of the day"),
            _ => pick("Retiro de jovens", "Youth retreat"),
        },
        slides,
        deck_count: 9,
        deck_at: 2,
        video_time: "1:23 / 4:10",
        video_end: pick(
            "Ao terminar: volta ao fundo",
            "At the end: back to the background",
        ),
        image_aspect: 1080.0 / 1350.0,
        announcement: pick(
            "Retiro de jovens de 10 a 12 de janeiro, no sítio da igreja. Inscrições na \
             recepção até domingo; vagas limitadas.",
            "Youth retreat on 10–12 January, at the church's farm. Sign up at the \
             welcome desk by Sunday; places are limited.",
        ),
        video_played: 83.0 / 250.0,
        video_volume: 0.8,
        menu: vec![
            MenuRow::Item(
                pick("Encaixe do arquivo", "File's fit"),
                Some(pick("Ajustar", "Fit")),
                true,
            ),
            MenuRow::Item(
                pick("Tempo por imagem", "Time per image"),
                Some("10 s"),
                true,
            ),
            MenuRow::Check(pick("Repetir no fim", "Repeat at the end")),
            MenuRow::Separator,
            MenuRow::Item(pick("Renomear…", "Rename…"), None, false),
            MenuRow::Item(pick("Abrir no Montar", "Open in Montar"), None, false),
            MenuRow::Separator,
            MenuRow::Danger(pick("Remover do roteiro", "Remove from the run order")),
        ],
    }
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let shown = scene(state);
    let fix = fixture(state, lang);
    let en = fix.en;
    let pick = |pt: &'static str, en_text: &'static str| if en { en_text } else { pt };
    // Today's window around the centre: the run order, the top bar, the monitors.
    centre_today::draw(ui, shown.today, lang);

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
        fundos_rows: 1,
        preview: false,
    };
    let rect = centre_rect(
        window,
        visibility,
        Centre {
            open,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        },
    );
    let metrics = window_metrics(window.size(), SizeChoice::Auto);

    let slides: Vec<Slide<'_>> = fix
        .slides
        .iter()
        .map(|(heading, text, live, selected)| Slide {
            heading,
            text,
            live: *live,
            selected: *selected,
        })
        .collect();
    let deck_menu: Vec<Entry<'_>> = fix
        .menu
        .iter()
        .map(|row| match row {
            MenuRow::Item(label, value, submenu) => Entry::Item(label, *value, *submenu),
            MenuRow::Check(label) => Entry::Check(label, true),
            MenuRow::Separator => Entry::Separator,
            MenuRow::Danger(label) => Entry::Danger(label),
        })
        .collect();

    let (kind, body) = match state {
        "nothing" => (None, Body::Nothing),
        s if s.starts_with("song") => (Some(RunKind::Song), Body::Song(&slides)),
        "deck" | "deck-menu" => (
            Some(RunKind::Deck),
            Body::Deck {
                count: fix.deck_count,
                live: Some(fix.deck_at),
                selected: Some(fix.deck_at),
            },
        ),
        "video" => (
            Some(RunKind::Video),
            Body::Video {
                live: true,
                paused: false,
                played: fix.video_played,
                time: fix.video_time,
                end: fix.video_end,
                volume: fix.video_volume,
            },
        ),
        "image" => (
            Some(RunKind::Image),
            Body::Image {
                live: false,
                selected: true,
                aspect: fix.image_aspect,
            },
        ),
        _ => (
            Some(RunKind::Announcement),
            Body::Announcement {
                text: fix.announcement,
                live: false,
                selected: true,
            },
        ),
    };
    let draft = Draft {
        kind,
        title: fix.title,
        single_click: shown.single_click,
        hint: shown.hint,
        body,
        menu: shown.menu.then_some(deck_menu.as_slice()),
        labels: Labels {
            live: pick("AO VIVO", "LIVE"),
            single_click: pick("Publicar com um clique", "Publish on one click"),
            enter_hint: if shown.single_click {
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
