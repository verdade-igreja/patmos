//! Ticket 40 as built: the real window in the states of the draft `ux-ready`.

use eframe::egui;

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::FRAMES;
use crate::app::view::{
    Busy, Centre, OpenItem, Ready, ReadyFix, ReadyProblem, ReadyTone, Visibility, frame,
    set_ready_open,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-ready-built",
    states: &["good", "problems", "list", "locked", "good-list"],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    with_fixture(&tr, true, |input| {
        // Shortened, so it can borrow the problems of this screen.
        let mut input = input;
        let rows: Vec<(i64, &str)> = input
            .run_order
            .rows
            .iter()
            .map(|row| (row.id, row.title))
            .collect();
        let file = if lang == "en" {
            "message.mp4"
        } else {
            "recado.mp4"
        };
        let missing = tr.t_args("ready-video-missing", &[("file", file.to_owned())]);
        let pictures = tr.t_args(
            "ready-pictures",
            &[("bad", "2".to_owned()), ("total", "8".to_owned())],
        );
        let problems: Vec<ReadyProblem<'_>> = rows
            .iter()
            .rev()
            .take(2)
            .rev()
            .zip([
                (missing.as_str(), ReadyFix::ChooseFile(1)),
                (pictures.as_str(), ReadyFix::OpenItem(1)),
            ])
            .map(|((id, name), (reason, fix))| ReadyProblem {
                row: Some(*id),
                name,
                reason,
                fix,
            })
            .collect();
        input.run_order.locked = state == "locked";
        input.run_order.ready = if state.starts_with("good") {
            Ready {
                tone: ReadyTone::Good,
                problems: &[],
            }
        } else {
            Ready {
                tone: ReadyTone::Problems,
                problems: &problems,
            }
        };
        set_ready_open(ui.ctx(), state.ends_with("list"));
        let visibility = Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: false,
            fundos_rows: 1,
            preview: false,
        };
        let centre = Centre {
            open: OpenItem::Song,
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let _ = frame(ui, visibility, centre, &tr, &input);
    });
}
