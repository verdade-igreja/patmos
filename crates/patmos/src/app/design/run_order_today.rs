//! Part 02, Run order: today's column in five states side by side, for the critique.
//! Each column is the run order at its shell width (320 at 1080, 252 at 680), full height
//! under a 48-point caption where the top bar would be. Not a design: the starting point.

use eframe::egui::{self, Align2, Rect, Vec2};
use patmos_kit::{TextRole, ThemeExt};

use super::super::view::{
    RunAutoMenu, RunAutoTransition, RunCheck, RunDeckMenu, RunKind, RunMenu, RunRow, RunState,
    run_order_show, window_metrics,
};
use super::{Frame, Screen};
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

pub(super) const SCREEN: Screen = Screen {
    name: "run-order-today",
    states: &["states"],
    frames: FRAMES,
    draw,
};

const CAPTION_H: f32 = 48.0;

/// One row of a fixture column: kind, title, and the flags the view reads.
#[derive(Clone, Copy, Default)]
struct Spec {
    section: bool,
    special: bool,
    kind: Option<RunKind>,
    pt: &'static str,
    en: &'static str,
    live: bool,
    selected: bool,
    on_air: bool,
    auto_running: bool,
    auto_steps: usize,
}

fn section(pt: &'static str, en: &'static str, steps: usize) -> Spec {
    Spec {
        section: true,
        kind: Some(RunKind::Section),
        pt,
        en,
        auto_steps: steps,
        ..Spec::default()
    }
}

fn item(kind: RunKind, pt: &'static str, en: &'static str) -> Spec {
    Spec {
        kind: Some(kind),
        pt,
        en,
        ..Spec::default()
    }
}

/// A Sunday service: three sections, every kind of item, one announcement on air.
fn service() -> Vec<Spec> {
    vec![
        section("Louvor", "Worship", 0),
        Spec {
            live: true,
            selected: true,
            ..item(RunKind::Song, "Grande é o Senhor", "Great is the Lord")
        },
        item(
            RunKind::Song,
            "Quão grande é o meu Deus",
            "How great is our God",
        ),
        item(
            RunKind::Song,
            "Tu és fiel, Senhor",
            "Great is thy faithfulness",
        ),
        section("Palavra", "Word", 2),
        item(RunKind::Deck, "Sermão: Romanos 8", "Sermon: Romans 8"),
        item(RunKind::Video, "Vinheta da série", "Series bumper"),
        item(RunKind::Image, "Versículo do dia", "Verse of the day"),
        Spec {
            special: true,
            ..section("Anúncios", "Announcements", 0)
        },
        item(RunKind::Announcement, "Retiro de jovens", "Youth retreat"),
        Spec {
            on_air: true,
            ..item(
                RunKind::Announcement,
                "Ceia no domingo",
                "Communion on Sunday",
            )
        },
    ]
}

/// The service with the live song in one section and a video selected in another, and the
/// Palavra autoplay running.
fn moved_on() -> Vec<Spec> {
    let mut rows = service();
    rows[1].live = false;
    rows[1].selected = false;
    rows[2].live = true;
    rows[6].selected = true;
    rows[4].auto_running = true;
    rows
}

/// Locked, with titles longer than the column.
fn locked_long() -> Vec<Spec> {
    vec![
        section(
            "Louvor de abertura com a banda e o coral",
            "Opening worship with the band and the choir",
            0,
        ),
        Spec {
            live: true,
            selected: true,
            ..item(
                RunKind::Song,
                "Porque Ele vive (versão ao vivo com o coral)",
                "Because He lives (live version with the choir)",
            )
        },
        item(
            RunKind::Song,
            "Santo, santo, santo, Deus onipotente",
            "Holy, holy, holy, Lord God Almighty",
        ),
        item(
            RunKind::Video,
            "Testemunho da família Oliveira, gravado em novembro",
            "The Oliveira family's testimony, recorded in November",
        ),
    ]
}

/// The free run order: loose items, no sections, nothing live.
fn free() -> Vec<Spec> {
    vec![
        item(RunKind::Song, "Grande é o Senhor", "Great is the Lord"),
        Spec {
            selected: true,
            ..item(RunKind::Video, "Vinheta da série", "Series bumper")
        },
        item(RunKind::Image, "Versículo do dia", "Verse of the day"),
    ]
}

struct Column {
    caption_pt: &'static str,
    caption_en: &'static str,
    heading_pt: &'static str,
    heading_en: &'static str,
    rows: Vec<Spec>,
    locked: bool,
    free: bool,
    checks: &'static [(&'static str, &'static str, bool)],
}

const CHECKS: &[(&str, &str, bool)] = &[
    ("Projetor ligado", "Projector on", true),
    ("Som testado", "Sound checked", true),
    ("Letras revisadas", "Lyrics proofread", false),
    ("Fundos escolhidos", "Backgrounds chosen", false),
];

const ALL_DONE: &[(&str, &str, bool)] = &[
    ("Projetor ligado", "Projector on", true),
    ("Som testado", "Sound checked", true),
];

fn columns() -> Vec<Column> {
    vec![
        Column {
            caption_pt: "1 · Culto, 1ª música ao vivo",
            caption_en: "1 · Service, first song live",
            heading_pt: "Culto de domingo",
            heading_en: "Sunday service",
            rows: service(),
            locked: false,
            free: false,
            checks: CHECKS,
        },
        Column {
            caption_pt: "2 · Ao vivo ≠ selecionado, autoplay",
            caption_en: "2 · Live ≠ selected, autoplay on",
            heading_pt: "Culto de domingo",
            heading_en: "Sunday service",
            rows: moved_on(),
            locked: false,
            free: false,
            checks: CHECKS,
        },
        Column {
            caption_pt: "3 · Travado, títulos longos",
            caption_en: "3 · Locked, long titles",
            heading_pt: "Culto de celebração dos 50 anos da igreja",
            heading_en: "Celebration service for the church's 50th year",
            rows: locked_long(),
            locked: true,
            free: false,
            checks: ALL_DONE,
        },
        Column {
            caption_pt: "4 · Roteiro livre",
            caption_en: "4 · Free run order",
            heading_pt: "Roteiro livre",
            heading_en: "Free run order",
            rows: free(),
            locked: false,
            free: true,
            checks: &[],
        },
        Column {
            caption_pt: "5 · Evento vazio",
            caption_en: "5 · Empty event",
            heading_pt: "Culto de domingo",
            heading_en: "Sunday service",
            rows: Vec::new(),
            locked: false,
            free: false,
            checks: &[],
        },
    ]
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    assert_eq!(
        state, "states",
        "design screen run-order-today has no state {state}"
    );
    let tr = Tr::new(lang);
    let en = lang == "en";
    let screen = ui.max_rect();
    let metrics = window_metrics(screen.size());
    let theme = ui.theme();
    ui.painter().rect_filled(screen, 0, theme.surface.panel);
    let width = if screen.width() >= 1920.0 {
        320.0
    } else {
        252.0
    };
    // What is left after five columns, shared by the six gaps around them.
    let gap = (screen.width() - 5.0 * width) / 6.0;
    let presets = vec![(5_000, "5 s".to_owned()), (10_000, "10 s".to_owned())];
    for (index, column) in columns().iter().enumerate() {
        let left = screen.left() + gap + index as f32 * (width + gap);
        let caption =
            Rect::from_min_size(egui::pos2(left, screen.top()), Vec2::new(width, CAPTION_H));
        patmos_kit::paint_text(
            ui,
            caption,
            if en {
                column.caption_en
            } else {
                column.caption_pt
            },
            metrics.strong(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let rect = Rect::from_min_max(
            egui::pos2(left, caption.bottom()),
            egui::pos2(left + width, screen.bottom()),
        );
        let rows: Vec<RunRow<'_>> = column
            .rows
            .iter()
            .enumerate()
            .map(|(id, spec)| row(id as i64 + 1, spec, en, &presets))
            .collect();
        let checks: Vec<RunCheck<'_>> = column
            .checks
            .iter()
            .map(|(pt, english, done)| RunCheck {
                label: if en { english } else { pt },
                done: *done,
            })
            .collect();
        let state = RunState {
            rows: &rows,
            heading: if en {
                column.heading_en
            } else {
                column.heading_pt
            },
            meta: "",
            template: (!column.free).then_some(if en {
                "Sunday service"
            } else {
                "Culto de domingo"
            }),
            locked: column.locked,
            can_close: !column.free,
            confirm: None,
            checks: &checks,
            name_edit: None,
        };
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt(("run-order-today", index))
                .max_rect(rect),
            |ui| {
                let _ = run_order_show(ui, rect, metrics, true, &tr, &state);
            },
        );
    }
}

fn row<'a>(id: i64, spec: &Spec, en: bool, presets: &'a [(u32, String)]) -> RunRow<'a> {
    let kind = spec.kind.unwrap_or(RunKind::Song);
    RunRow {
        id,
        kind,
        title: if en { spec.en } else { spec.pt },
        live: spec.live,
        selected: spec.selected,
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
        air: spec.on_air.then_some(7),
        special: spec.special,
        auto: (spec.section && !spec.special).then_some(RunAutoMenu {
            secs: 10,
            looping: false,
            transition: RunAutoTransition::Fade,
            running: spec.auto_running,
            steps: spec.auto_steps,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_columns_fit_both_frames() {
        assert_eq!(columns().len(), 5);
        for (w, col) in [(1920.0_f32, 320.0_f32), (1280.0, 252.0)] {
            assert!((w - 5.0 * col) / 6.0 >= 0.0);
        }
    }
}
