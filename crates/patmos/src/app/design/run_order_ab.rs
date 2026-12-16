//! Part 02, Run order: the two variants, five columns each, drawn by the draft view
//! (`view/run_order_design.rs`). Each column is the run order at its shell width.
//!
//! - `run-order-a`: two modes. Open (Montar) shows every row's grip and "⋯", the add rows and
//!   the checklist. Locked (Rodar) shows none of them.
//! - `run-order-b`: one mode. The controls show on the hovered row only, and the add rows and
//!   the checklist stay until the run order is locked.

use eframe::egui::{self, Align2, Rect, Vec2};
use patmos_kit::{TextRole, ThemeExt};

use super::super::view::run_order_design::{Controls, Draft, EventMenu, Labels, Line, show};
use super::super::view::{RunKind, window_metrics};
use super::{Frame, Screen};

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

pub(super) const SCREEN_A: Screen = Screen {
    name: "run-order-a",
    states: &["states"],
    frames: FRAMES,
    draw: draw_a,
};

pub(super) const SCREEN_B: Screen = Screen {
    name: "run-order-b",
    states: &["states"],
    frames: FRAMES,
    draw: draw_b,
};

const CAPTION_H: f32 = 48.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    A,
    B,
}

/// A text in both languages.
type Two = (&'static str, &'static str);

fn pick(two: Two, en: bool) -> &'static str {
    if en { two.1 } else { two.0 }
}

#[derive(Clone, Copy)]
enum Spec {
    Section {
        name: Two,
        folded: bool,
        holds_live: bool,
        auto: Option<bool>,
    },
    Item {
        kind: RunKind,
        title: Two,
        live: bool,
        selected: bool,
        hovered: bool,
    },
}

fn section(name: Two, auto: Option<bool>) -> Spec {
    Spec::Section {
        name,
        folded: false,
        holds_live: false,
        auto,
    }
}

fn item(kind: RunKind, title: Two) -> Spec {
    Spec::Item {
        kind,
        title,
        live: false,
        selected: false,
        hovered: false,
    }
}

fn with(spec: Spec, live: bool, selected: bool, hovered: bool) -> Spec {
    match spec {
        Spec::Item { kind, title, .. } => Spec::Item {
            kind,
            title,
            live,
            selected,
            hovered,
        },
        other => other,
    }
}

const LOUVOR: Two = ("Louvor", "Worship");
const PALAVRA: Two = ("Palavra", "Word");
const AVISOS: Two = ("Avisos", "Announcements");
const SONG_1: Two = ("Grande é o Senhor", "Great is the Lord");
const SONG_2: Two = ("Quão grande é o meu Deus", "How great is our God");
const SONG_3: Two = ("Tu és fiel, Senhor", "Great is thy faithfulness");
const DECK: Two = ("Sermão: Romanos 8", "Sermon: Romans 8");
const VIDEO: Two = ("Vinheta da série", "Series bumper");
const IMAGE: Two = ("Versículo do dia", "Verse of the day");
const NOTICE_1: Two = ("Retiro de jovens", "Youth retreat");
const NOTICE_2: Two = ("Ceia no domingo", "Communion on Sunday");

/// A Sunday service. `live` and `selected` name an item by its index in the list.
fn service(live: Option<usize>, selected: Option<usize>, hovered: Option<usize>) -> Vec<Spec> {
    let rows = vec![
        section(LOUVOR, Some(false)),
        item(RunKind::Song, SONG_1),
        item(RunKind::Song, SONG_2),
        item(RunKind::Song, SONG_3),
        section(PALAVRA, Some(false)),
        item(RunKind::Deck, DECK),
        item(RunKind::Video, VIDEO),
        item(RunKind::Image, IMAGE),
        section(AVISOS, None),
        item(RunKind::Announcement, NOTICE_1),
        item(RunKind::Announcement, NOTICE_2),
    ];
    rows.into_iter()
        .enumerate()
        .map(|(index, spec)| {
            with(
                spec,
                live == Some(index),
                selected == Some(index),
                hovered == Some(index),
            )
        })
        .collect()
}

/// Running: the second song live, the video selected, the Palavra autoplay on.
fn running() -> Vec<Spec> {
    let mut rows = service(Some(2), Some(6), None);
    rows[4] = section(PALAVRA, Some(true));
    rows
}

/// Running with the Louvor folded over the live song, and long titles.
fn folded_long() -> Vec<Spec> {
    vec![
        Spec::Section {
            name: LOUVOR,
            folded: true,
            holds_live: true,
            auto: Some(false),
        },
        with(item(RunKind::Song, SONG_2), true, false, false),
        section(
            (
                "Palavra e testemunho da família Oliveira",
                "Word and the Oliveira family's testimony",
            ),
            Some(false),
        ),
        with(
            item(
                RunKind::Video,
                (
                    "Testemunho da família Oliveira, gravado em novembro",
                    "The Oliveira family's testimony, recorded in November",
                ),
            ),
            false,
            true,
            false,
        ),
        item(
            RunKind::Deck,
            (
                "Sermão: Romanos 8, nenhuma condenação há",
                "Sermon: Romans 8, there is now no condemnation",
            ),
        ),
        section(AVISOS, None),
        with(item(RunKind::Announcement, NOTICE_2), true, false, false),
    ]
}

fn free() -> Vec<Spec> {
    vec![
        item(RunKind::Song, SONG_1),
        with(item(RunKind::Video, VIDEO), false, true, false),
        item(RunKind::Image, IMAGE),
    ]
}

struct Column {
    caption: Two,
    heading: Two,
    rows: Vec<Spec>,
    locked: bool,
    checks: Option<(usize, usize)>,
    menu: bool,
}

fn columns(variant: Variant) -> Vec<Column> {
    let sunday = ("Culto de domingo", "Sunday service");
    let hovered_row = match variant {
        Variant::A => None,
        Variant::B => Some(6),
    };
    vec![
        Column {
            caption: match variant {
                Variant::A => ("1 · Montar: tudo à vista", "1 · Build: everything in sight"),
                Variant::B => (
                    "1 · Aberto, mouse no vídeo",
                    "1 · Open, pointer on the video",
                ),
            },
            heading: sunday,
            rows: service(None, Some(5), hovered_row),
            locked: false,
            checks: Some((2, 4)),
            menu: false,
        },
        Column {
            caption: (
                "2 · Rodar: ao vivo ≠ selecionado, auto",
                "2 · Run: live ≠ selected, auto",
            ),
            heading: sunday,
            rows: running(),
            locked: true,
            checks: (variant == Variant::B).then_some((4, 4)),
            menu: false,
        },
        Column {
            caption: (
                "3 · Rodar: seção dobrada, títulos longos",
                "3 · Run: folded section, long titles",
            ),
            heading: (
                "Culto de celebração dos 50 anos da igreja",
                "Celebration service for the church's 50th year",
            ),
            rows: folded_long(),
            locked: true,
            checks: (variant == Variant::B).then_some((4, 4)),
            menu: false,
        },
        Column {
            caption: ("4 · Roteiro livre", "4 · Free run order"),
            heading: ("Roteiro livre", "Free run order"),
            rows: free(),
            locked: false,
            checks: None,
            menu: false,
        },
        Column {
            caption: (
                "5 · Evento vazio, menu do evento aberto",
                "5 · Empty event, event menu open",
            ),
            heading: sunday,
            rows: Vec::new(),
            locked: false,
            checks: Some((0, 4)),
            menu: true,
        },
    ]
}

fn labels(en: bool) -> Labels<'static> {
    Labels {
        add: pick(("Adicionar", "Add"), en),
        auto: pick(("AUTO", "AUTO"), en),
        checklist: pick(("Checklist", "Checklist"), en),
        lock: pick(("Travar para rodar", "Lock to run"), en),
        unlock: pick(("Destravar para montar", "Unlock to build"), en),
        event: pick(("Evento", "Event"), en),
        row: pick(("Item", "Item"), en),
        autoplay: pick(("Autoplay", "Autoplay"), en),
        empty: pick(
            (
                "Nenhum item ainda. Adicione o primeiro.",
                "No items yet. Add the first.",
            ),
            en,
        ),
    }
}

fn draw_a(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, Variant::A);
}

fn draw_b(ui: &mut egui::Ui, state: &str, lang: &str) {
    draw(ui, state, lang, Variant::B);
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str, variant: Variant) {
    assert_eq!(
        state, "states",
        "design screen run-order has no state {state}"
    );
    let en = lang == "en";
    let screen = ui.max_rect();
    let metrics = window_metrics(screen.size());
    let theme = ui.theme();
    ui.painter().rect_filled(screen, 0, theme.surface.bg);
    let width = if screen.width() >= 1920.0 {
        320.0
    } else {
        252.0
    };
    let gap = (screen.width() - 5.0 * width) / 6.0;
    let menu_entries: Vec<&str> = [
        ("Nova seção", "New section"),
        ("Salvar como modelo", "Save as template"),
        ("Sobrescrever modelo", "Overwrite template"),
    ]
    .into_iter()
    .map(|two| pick(two, en))
    .collect();
    for (index, column) in columns(variant).iter().enumerate() {
        let left = screen.left() + gap + index as f32 * (width + gap);
        let caption =
            Rect::from_min_size(egui::pos2(left, screen.top()), Vec2::new(width, CAPTION_H));
        patmos_kit::paint_text(
            ui,
            caption,
            pick(column.caption, en),
            metrics.strong(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let rect = Rect::from_min_max(
            egui::pos2(left, caption.bottom()),
            egui::pos2(left + width, screen.bottom()),
        );
        let lines: Vec<Line<'static>> = column.rows.iter().map(|spec| line(*spec, en)).collect();
        let controls = match (column.locked, variant) {
            (true, _) => Controls::None,
            (false, Variant::A) => Controls::Always,
            (false, Variant::B) => Controls::Hover,
        };
        let count = column
            .rows
            .iter()
            .filter(|spec| matches!(spec, Spec::Item { .. }))
            .count();
        let count_text = if en {
            format!("{count} items")
        } else {
            format!("{count} itens")
        };
        let draft = Draft {
            heading: pick(column.heading, en),
            lines: &lines,
            locked: column.locked,
            controls,
            checks: column
                .checks
                .filter(|_| variant == Variant::B || !column.locked),
            menu: column.menu.then(|| EventMenu {
                date: pick(
                    (
                        "Domingo, 21 de dezembro · 19h",
                        "Sunday, 21 December · 7 pm",
                    ),
                    en,
                ),
                count: &count_text,
                entries: &menu_entries,
                close: pick(("Fechar evento", "Close the event"), en),
            }),
            labels: labels(en),
        };
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt(("run-order-draft", index))
                .max_rect(rect),
            |ui| show(ui, rect, metrics, &draft),
        );
    }
}

fn line(spec: Spec, en: bool) -> Line<'static> {
    match spec {
        Spec::Section {
            name,
            folded,
            holds_live,
            auto,
        } => Line::Section {
            name: pick(name, en),
            folded,
            holds_live,
            auto,
        },
        Spec::Item {
            kind,
            title,
            live,
            selected,
            hovered,
        } => Line::Item {
            kind,
            title: pick(title, en),
            live,
            selected,
            hovered,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_variants_have_five_columns_that_fit() {
        for variant in [Variant::A, Variant::B] {
            assert_eq!(columns(variant).len(), 5);
        }
        for (w, col) in [(1920.0_f32, 320.0_f32), (1280.0, 252.0)] {
            assert!((w - 5.0 * col) / 6.0 >= 0.0);
        }
    }
}
