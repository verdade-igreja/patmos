//! Ticket 84 as built: the real window with Programa in each of its places. The picture is a
//! stand-in: black with the live lines.

use eframe::egui::{self, Align2, Color32};

use super::super::Screen;
use super::super::main_screen::with_fixture;
use super::pen::{FRAMES, say};
use crate::app::view::{
    Busy, Centre, LiveRowsState, OpenItem, Programa, ProgramaPlace, VideoNow, Visibility, frame,
    show_programa, window_metrics,
};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-programa-built",
    states: &[
        "open",
        "place-menu",
        "float",
        "right-min",
        "both-min",
        "under-roteiro",
        "off-air",
        "video-under",
        "video-float",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    let on_air = state != "off-air";
    let visibility = Visibility {
        panel: !matches!(state, "both-min" | "off-air"),
        live_monitor: !matches!(state, "right-min" | "both-min" | "off-air"),
        strip: true,
        graph: false,
        fundos: false,
        fundos_rows: 1,
        preview: false,
    };
    let place = match state {
        "float" | "video-float" => ProgramaPlace::Float,
        "under-roteiro" | "video-under" => ProgramaPlace::Under,
        _ => ProgramaPlace::Panel,
    };
    let id = egui::Id::unique("programa-places");
    if state == "place-menu" {
        egui::Popup::open_id(ui.ctx(), id);
    } else {
        egui::Popup::close_id(ui.ctx(), id);
    }
    with_fixture(&tr, on_air, |input| {
        let mut input = input;
        input.programa = Programa {
            place,
            ..Programa::default()
        };
        if state.starts_with("video") {
            input.live_rows = Some(LiveRowsState {
                title: say(lang, "Recado", "Message").to_owned(),
                rows: Vec::new(),
                live: None,
                next: None,
                end: None,
                clickable: false,
                video: Some(VideoNow {
                    paused: false,
                    ready: true,
                    played: 400,
                    time: say(lang, "faltam 2:47", "2:47 left").to_owned(),
                    closing: false,
                    end: say(
                        lang,
                        "Ao terminar: volta ao fundo",
                        "At the end: back to the background",
                    )
                    .to_owned(),
                    play_label: say(lang, "Pausar", "Pause").to_owned(),
                }),
            });
        }
        let centre = Centre {
            open: if on_air {
                OpenItem::Song
            } else {
                OpenItem::Nothing
            },
            busy: Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let out = frame(ui, visibility, centre, &tr, &input);
        let mut picture = out.live_picture;
        if let Some(at) = out.floating_programa {
            let metrics = window_metrics(ui.max_rect().size(), Default::default());
            picture = show_programa(ui, &at, None, metrics, &tr, &input.monitors).picture;
        }
        if let Some(picture) = picture {
            ui.painter().rect_filled(picture, 0, Color32::BLACK);
            if on_air {
                let text = say(
                    lang,
                    "Canta, canta, toda a terra\num cântico de alegria",
                    "Sing, sing, all the earth\na song of joy",
                );
                ui.painter().text(
                    picture.center(),
                    Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional(picture.width() / 20.0),
                    Color32::WHITE,
                );
            }
        }
    });
}
