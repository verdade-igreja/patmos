//! Video controls of the viewer: play or pause, restart, the seek bar with the clock, what the
//! video does at its end, and its own volume.
//!
//! The controls take the bottom of the viewer, in two or three lines, so pt-BR and English both
//! fit in the narrowest centre. Widths come from the labels. A dimmed control keeps its place and
//! returns no intent. The global mute and the output device are in Configurações > Som.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;
use patmos_library::{ItemId, VideoEnd};

use crate::i18n::Tr;
use crate::media;
use patmos_kit::{self, Metrics};

use super::shell::Busy;

/// What the operator is looking at, for choosing the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Selected {
    None,
    Song,
    Deck,
    Video(ItemId),
}

/// The selected video wins. A song, a deck, or nothing leaves the live video, when there is one.
pub(crate) fn target_id(selected: Selected, live_video: Option<ItemId>) -> Option<ItemId> {
    match selected {
        Selected::Video(id) => Some(id),
        Selected::None | Selected::Song | Selected::Deck => live_video,
    }
}

/// One video the controls can drive.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Target {
    pub item: ItemId,
    pub live: bool,
    pub paused: bool,
    pub ready: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub end: VideoEnd,
    /// The video's own level, 0 to 100.
    pub volume: u8,
}

/// What the controls draw. `busy` is any centre but idle. `recording` is that centre or a session
/// that is already recording before the centre flag exists.
#[derive(Clone, Copy, Debug)]
pub(crate) struct State {
    pub target: Option<Target>,
    pub busy: Busy,
    pub recording: bool,
}

impl State {
    #[cfg(test)]
    pub(super) fn idle() -> Self {
        Self {
            target: None,
            busy: Busy::None,
            recording: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Intent {
    /// "Tocar" on a video that is not live.
    GoLive(ItemId),
    /// "Tocar" on a paused live video, or "Pausar".
    PlayPause,
    Restart,
    /// 0 to 1 across the seek bar.
    Seek(f32),
    /// 0 to 1 across the volume slider, for this video's own level.
    Volume {
        item: ItemId,
        fraction: f32,
    },
    End {
        item: ItemId,
        end: VideoEnd,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Enables {
    play: bool,
    pause: bool,
    restart: bool,
    seek: bool,
    end: bool,
    volume: bool,
}

/// "Tocar" on a video that is not live is off while the centre is busy. The live video's
/// transport stays on during an edit and turns off while recording.
fn enables(target: Option<Target>, busy: Busy, recording: bool) -> Enables {
    let Some(target) = target else {
        return Enables {
            play: false,
            pause: false,
            restart: false,
            seek: false,
            end: false,
            volume: false,
        };
    };
    let recording = recording || matches!(busy, Busy::Recording);
    let busy = recording || !matches!(busy, Busy::None);
    let play = if target.live {
        !recording && target.ready && target.paused
    } else {
        !busy
    };
    // The end action and the volume are saved on the run item, so they stay available when that
    // item is not the one on the output. Recording still blocks the live item's controls.
    let saved = !recording || !target.live;
    Enables {
        play,
        pause: !recording && target.live && target.ready && !target.paused,
        restart: !recording && target.ready,
        seek: !recording && target.ready && target.duration_ms > 0,
        end: saved,
        volume: saved,
    }
}

/// The one button shows "Pausar" while the live video plays, and "Tocar" otherwise.
fn shows_pause(target: Option<Target>) -> bool {
    target.is_some_and(|target| target.live && target.ready && !target.paused)
}

const ENDS: [VideoEnd; 3] = [VideoEnd::Background, VideoEnd::Loop, VideoEnd::Hold];
const VOLUME_W: f32 = 150.0;
const TIME_SAMPLE: &str = "000:00 / 000:00";
const PERCENT_SAMPLE: &str = "100%";

struct Labels {
    play: String,
    pause: String,
    restart: String,
    end: String,
    volume: String,
    seek: String,
    ends: [String; 3],
}

/// Widths at scale 1.
struct Widths {
    play: f32,
    restart: f32,
    time: f32,
    end_label: f32,
    end: f32,
    volume_label: f32,
    volume: f32,
    percent: f32,
}

#[derive(Clone, Copy, Debug)]
struct Places {
    play: Rect,
    restart: Rect,
    seek: Rect,
    time: Rect,
    end_label: Rect,
    end: Rect,
    volume_label: Rect,
    volume: Rect,
    percent: Rect,
    /// Of the whole controls area.
    height: f32,
}

pub(super) struct Out {
    pub intents: Vec<Intent>,
    /// Read by the headless tests that click a control.
    #[cfg(test)]
    places: Places,
}

fn labels(tr: &Tr) -> Labels {
    Labels {
        play: tr.t("video-bar-play"),
        pause: tr.t("video-pause"),
        restart: tr.t("video-restart"),
        end: tr.t("video-end"),
        volume: tr.t("viewer-volume"),
        seek: tr.t("video-seek"),
        ends: [
            tr.t("video-end-background"),
            tr.t("video-end-loop"),
            tr.t("video-end-hold"),
        ],
    }
}

fn button_width(text: f32) -> f32 {
    text + patmos_kit::space::MD * 2.0 + 2.0
}

fn layout_widths(
    measure_body: impl Fn(&str) -> f32,
    measure_small: impl Fn(&str) -> f32,
    labels: &Labels,
) -> Widths {
    let widest_end = labels
        .ends
        .iter()
        .map(|label| measure_small(label))
        .fold(0.0, f32::max);
    Widths {
        play: button_width(measure_body(&labels.play).max(measure_body(&labels.pause))),
        restart: button_width(measure_body(&labels.restart)),
        time: measure_body(TIME_SAMPLE) + 4.0,
        end_label: measure_body(&labels.end) + 4.0,
        // The segmented control splits its width in three. Each slice has 4 px of padding
        // on both sides, plus 2 px so the longest label is not ellipsized.
        end: 3.0 * (widest_end + 8.0 + 2.0),
        volume_label: measure_body(&labels.volume) + 4.0,
        volume: VOLUME_W,
        percent: measure_body(PERCENT_SAMPLE) + 4.0,
    }
}

/// The controls inside `area`, from its top. Row one is the transport. Row two is the end
/// behaviour and the volume; the volume goes to a third row when the two do not share one.
fn places(area: Rect, metrics: Metrics, widths: &Widths) -> Places {
    let gap = metrics.px(patmos_kit::space::SM);
    let height = metrics.px(patmos_kit::size::CONTROL);
    let slot = |x: &mut f32, y: f32, design: f32| {
        let width = metrics.px(design).max(0.0);
        let rect = Rect::from_min_size(Pos2::new(*x, y), Vec2::new(width, height));
        *x += width + gap;
        rect
    };
    let left = area.left();
    let mut y = area.top();
    let mut x = left;
    let play = slot(&mut x, y, widths.play);
    let restart = slot(&mut x, y, widths.restart);
    let time_w = metrics.px(widths.time);
    let seek_right = (area.right() - time_w - gap).max(x);
    let seek = Rect::from_min_max(Pos2::new(x, y), Pos2::new(seek_right, y + height));
    x = seek.right() + gap;
    let time = slot(&mut x, y, widths.time);

    y += height + gap;
    x = left;
    let end_label = slot(&mut x, y, widths.end_label);
    let end = slot(&mut x, y, widths.end);
    let volume_need = metrics.px(widths.volume_label + widths.volume + widths.percent) + gap * 2.0;
    let mut rows = 2.0;
    if x + volume_need > area.right() + 0.5 {
        y += height + gap;
        x = left;
        rows = 3.0;
    }
    let volume_label = slot(&mut x, y, widths.volume_label);
    let volume = slot(&mut x, y, widths.volume);
    let percent = slot(&mut x, y, widths.percent);
    Places {
        play,
        restart,
        seek,
        time,
        end_label,
        end,
        volume_label,
        volume,
        percent,
        height: rows * height + (rows - 1.0) * gap,
    }
}

fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.theme().text.primary)
        .size()
        .x
}

fn measured(ui: &egui::Ui, tr: &Tr) -> (Labels, Widths) {
    let labels = labels(tr);
    let body = |text: &str| {
        text_width(
            ui,
            text,
            patmos_kit::regular(patmos_kit::TextRole::Body.size()),
        )
    };
    let small = |text: &str| {
        text_width(
            ui,
            text,
            patmos_kit::regular(patmos_kit::TextRole::Small.size()),
        )
    };
    let widths = layout_widths(body, small, &labels);
    (labels, widths)
}

/// Height the controls need when they are `width` points wide.
pub(super) fn height(ui: &egui::Ui, metrics: Metrics, tr: &Tr, width: f32) -> f32 {
    let (_, widths) = measured(ui, tr);
    let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 0.0));
    places(area, metrics, &widths).height
}

fn fraction(position: u64, duration: u64) -> f32 {
    if duration == 0 {
        0.0
    } else {
        (position as f32 / duration as f32).clamp(0.0, 1.0)
    }
}

fn clock(position: u64, duration: u64) -> String {
    let shown = if duration == 0 {
        0
    } else {
        position.min(duration)
    };
    format!(
        "{} / {}",
        media::format_duration(shown),
        media::format_duration(duration)
    )
}

fn end_index(end: VideoEnd) -> usize {
    ENDS.iter().position(|choice| *choice == end).unwrap_or(0)
}

/// Draws the controls in `rect`, from its top.
pub(super) fn show(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, state: &State) -> Out {
    let (labels, widths) = measured(ui, tr);
    let placed = places(rect, metrics, &widths);
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Out {
            intents: Vec::new(),
            #[cfg(test)]
            places: placed,
        };
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("video-controls")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    let _ = child.allocate_rect(rect, egui::Sense::hover());

    let flags = enables(state.target, state.busy, state.recording);
    let pause = shows_pause(state.target);
    let mut intents = Vec::new();

    let toggle = place_button(
        &mut child,
        placed.play,
        metrics,
        "video-play",
        if pause { &labels.pause } else { &labels.play },
        if pause { flags.pause } else { flags.play },
    );
    if toggle.intent.is_some()
        && let Some(target) = state.target
    {
        if pause {
            if flags.pause {
                intents.push(Intent::PlayPause);
            }
        } else if flags.play {
            intents.push(if target.live {
                Intent::PlayPause
            } else {
                Intent::GoLive(target.item)
            });
        }
    }
    let restart = place_button(
        &mut child,
        placed.restart,
        metrics,
        "video-restart",
        &labels.restart,
        flags.restart,
    );
    if flags.restart && restart.intent.is_some() {
        intents.push(Intent::Restart);
    }

    let (position, duration) = state
        .target
        .map(|target| (target.position_ms, target.duration_ms))
        .unwrap_or((0, 0));
    let seek = place_slider(
        &mut child,
        placed.seek,
        metrics,
        "video-seek",
        &labels.seek,
        fraction(position, duration),
        flags.seek,
    );
    if flags.seek
        && let Some(patmos_kit::SliderIntent::Set(value)) = seek.intent
    {
        intents.push(Intent::Seek(value));
    }
    let time_color = if state.target.is_some() && !state.recording {
        ui.theme().text.muted
    } else {
        ui.theme().text.disabled
    };
    patmos_kit::paint_text(
        &child,
        placed.time,
        &clock(position, duration),
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        time_color,
        Align2::CENTER_CENTER,
    );

    let label_color = if state.target.is_some() {
        ui.theme().text.soft
    } else {
        ui.theme().text.disabled
    };
    patmos_kit::paint_text(
        &child,
        placed.end_label,
        &labels.end,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        label_color,
        Align2::LEFT_CENTER,
    );
    let end_labels = [
        labels.ends[0].as_str(),
        labels.ends[1].as_str(),
        labels.ends[2].as_str(),
    ];
    let selected = state
        .target
        .map(|target| end_index(target.end))
        .unwrap_or(0);
    let end = place_end(
        &mut child,
        placed.end,
        metrics,
        &end_labels,
        selected,
        flags.end,
    );
    if flags.end
        && let Some(patmos_kit::SegmentIntent::Select(index)) = end.intent
        && let Some(target) = state.target
        && let Some(choice) = ENDS.get(index)
        && *choice != target.end
    {
        intents.push(Intent::End {
            item: target.item,
            end: *choice,
        });
    }

    patmos_kit::paint_text(
        &child,
        placed.volume_label,
        &labels.volume,
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        label_color,
        Align2::LEFT_CENTER,
    );
    let level = state.target.map_or(0, |target| target.volume.min(100));
    let volume = place_slider(
        &mut child,
        placed.volume,
        metrics,
        "video-volume",
        &labels.volume,
        f32::from(level) / 100.0,
        flags.volume,
    );
    if flags.volume
        && let Some(patmos_kit::SliderIntent::Set(value)) = volume.intent
        && let Some(target) = state.target
    {
        intents.push(Intent::Volume {
            item: target.item,
            fraction: value,
        });
    }
    patmos_kit::paint_text(
        &child,
        placed.percent,
        &format!("{level}%"),
        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
        label_color,
        Align2::RIGHT_CENTER,
    );

    Out {
        intents,
        #[cfg(test)]
        places: placed,
    }
}

fn place_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    salt: &str,
    label: &str,
    enabled: bool,
) -> patmos_kit::Response<patmos_kit::ButtonIntent> {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    patmos_kit::Button::new(label)
        .width(patmos_kit::Width::Fixed(rect.width() / metrics.scale))
        .enabled(enabled)
        .show(&mut child, metrics, salt)
}

fn place_slider(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    salt: &str,
    label: &str,
    value: f32,
    enabled: bool,
) -> patmos_kit::Response<patmos_kit::SliderIntent> {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    patmos_kit::slider(
        &mut child,
        metrics,
        salt,
        patmos_kit::Slider {
            label,
            value,
            enabled,
            width: rect.width() / metrics.scale,
        },
    )
}

fn place_end(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    labels: &[&str],
    selected: usize,
    enabled: bool,
) -> patmos_kit::Response<patmos_kit::SegmentIntent> {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("video-end")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    patmos_kit::segmented(
        &mut child,
        metrics,
        "video-end",
        patmos_kit::Segmented {
            labels,
            selected,
            enabled,
            width: rect.width() / metrics.scale,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The centre at 1280 wide, with the run order and the monitors open, is about 724 wide.
    const CENTRE_W: f32 = 724.0;

    fn area(width: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 120.0))
    }

    fn parked(live: bool) -> State {
        State {
            target: Some(Target {
                item: ItemId(4),
                live,
                paused: !live,
                ready: live,
                position_ms: 1_000,
                duration_ms: 10_000,
                end: VideoEnd::Background,
                volume: 80,
            }),
            busy: Busy::None,
            recording: false,
        }
    }

    #[test]
    fn target_is_the_selected_video_or_else_the_live_one() {
        let selected = ItemId(1);
        let live = ItemId(2);
        assert_eq!(
            target_id(Selected::Video(selected), Some(live)),
            Some(selected)
        );
        assert_eq!(target_id(Selected::Video(selected), None), Some(selected));
        assert_eq!(target_id(Selected::Song, Some(live)), Some(live));
        assert_eq!(target_id(Selected::Deck, Some(live)), Some(live));
        // Nothing selected still shows the live video, matching `video_controls`.
        assert_eq!(target_id(Selected::None, Some(live)), Some(live));
        assert_eq!(target_id(Selected::Song, None), None);
        assert_eq!(target_id(Selected::Deck, None), None);
        assert_eq!(target_id(Selected::None, None), None);
    }

    #[test]
    fn controls_fit_the_narrowest_centre_in_both_languages() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                ..Default::default()
            },
            |ui| {
                for lang in ["pt-BR", "en"] {
                    let tr = Tr::new(lang);
                    let status = super::super::top_bar::status_room_at(ui, &tr, 1280.0);
                    assert!(
                        status >= 48.0,
                        "{lang}: top bar status room {status} is under 48"
                    );
                    let (labels, widths) = measured(ui, &tr);
                    let body = |text: &str| {
                        text_width(
                            ui,
                            text,
                            patmos_kit::regular(patmos_kit::TextRole::Body.size()),
                        )
                    };
                    let small = |text: &str| {
                        text_width(
                            ui,
                            text,
                            patmos_kit::regular(patmos_kit::TextRole::Small.size()),
                        )
                    };
                    for width in [CENTRE_W, 560.0] {
                        let placed = places(area(width), Metrics::new(1.0), &widths);
                        assert!(
                            placed.seek.width() >= 80.0,
                            "{lang} {width}: seek {} is under 80",
                            placed.seek.width()
                        );
                        let all = [
                            placed.play,
                            placed.restart,
                            placed.seek,
                            placed.time,
                            placed.end_label,
                            placed.end,
                            placed.volume_label,
                            placed.volume,
                            placed.percent,
                        ];
                        for rect in all {
                            assert!(
                                rect.right() <= width + 0.5 && rect.left() >= -0.5,
                                "{lang} {width}: {rect:?} leaves the controls"
                            );
                            assert!(rect.bottom() <= placed.height + 0.5);
                        }
                        // Row one, then the end row, then the volume row, never overlapping.
                        for pair in [
                            [placed.play, placed.restart],
                            [placed.restart, placed.seek],
                            [placed.seek, placed.time],
                            [placed.end_label, placed.end],
                            [placed.volume_label, placed.volume],
                            [placed.volume, placed.percent],
                        ] {
                            assert!(
                                pair[1].left() + 0.5 >= pair[0].right(),
                                "{lang} {width}: {:?} overlaps {:?}",
                                pair[0],
                                pair[1]
                            );
                        }
                        assert!(
                            placed.volume.top() >= placed.end.top() - 0.5,
                            "the volume never sits above the end control"
                        );
                    }
                    assert!(body(&labels.play) <= widths.play - patmos_kit::space::MD * 2.0 + 0.5);
                    assert!(body(&labels.pause) <= widths.play - patmos_kit::space::MD * 2.0 + 0.5);
                    assert!(
                        body(&labels.restart) <= widths.restart - patmos_kit::space::MD * 2.0 + 0.5
                    );
                    let slice = widths.end / 3.0;
                    for label in &labels.ends {
                        let text = small(label);
                        assert!(
                            text <= slice - 8.0 + 0.5,
                            "{lang} '{label}' is {text} in a {slice} slice"
                        );
                    }
                }
            },
        )
        .drop_without_applying_deltas();
    }

    fn show_at(state: &State, aim: impl Fn(&Places) -> Option<Pos2>) -> Out {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let paint = |ui: &mut egui::Ui| {
            show(
                ui,
                area(CENTRE_W),
                Metrics::new(1.0),
                &Tr::new("pt-BR"),
                state,
            )
        };
        let input = |events: Vec<egui::Event>| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                    events,
                    ..Default::default()
                },
                |ui| out = Some(paint(ui)),
            )
            .drop_without_applying_deltas();
            out.expect("transport")
        };
        let first = input(Vec::new());
        let Some(pos) = aim(&first.places) else {
            return first;
        };
        input(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ])
    }

    fn segment_center(rect: Rect, index: usize) -> Pos2 {
        let slice = rect.width() / 3.0;
        Pos2::new(rect.left() + slice * (index as f32 + 0.5), rect.center().y)
    }

    #[test]
    fn with_no_target_nothing_works() {
        let state = State::idle();
        for aim in [
            |places: &Places| places.play.center(),
            |places: &Places| places.restart.center(),
            |places: &Places| places.seek.center(),
            |places: &Places| segment_center(places.end, 2),
            |places: &Places| places.volume.center(),
        ] {
            let blocked = show_at(&state, |places| Some(aim(places)));
            assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
        }
    }

    #[test]
    fn play_on_a_video_that_is_not_live_sends_it_live_and_is_dimmed_when_busy() {
        let idle = parked(false);
        let sent = show_at(&idle, |places| Some(places.play.center()));
        assert_eq!(sent.intents, vec![Intent::GoLive(ItemId(4))]);

        let mut live = parked(true);
        live.target.as_mut().expect("target").paused = true;
        let still = show_at(&live, |places| Some(places.play.center()));
        assert_eq!(still.intents, vec![Intent::PlayPause]);

        let mut recording = live;
        recording.recording = true;
        recording.busy = Busy::Recording;
        let blocked = show_at(&recording, |places| Some(places.play.center()));
        assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
    }

    #[test]
    fn the_one_button_pauses_a_playing_live_video_and_restart_seek_reach_it() {
        let playing = parked(true);
        assert!(shows_pause(playing.target));
        assert!(!shows_pause(parked(false).target));
        let paused = show_at(&playing, |places| Some(places.play.center()));
        assert_eq!(paused.intents, vec![Intent::PlayPause]);
        let restarted = show_at(&playing, |places| Some(places.restart.center()));
        assert_eq!(restarted.intents, vec![Intent::Restart]);
        let sought = show_at(&playing, |places| Some(places.seek.center()));
        match sought.intents.as_slice() {
            [Intent::Seek(value)] => assert!((*value - 0.5).abs() < 0.08, "seek at {value}"),
            other => panic!("seek click: {other:?}"),
        }
        // A video that is not live has no handle to seek or restart.
        let parked_video = parked(false);
        let none = show_at(&parked_video, |places| Some(places.restart.center()));
        assert!(none.intents.is_empty(), "{:?}", none.intents);
        let none = show_at(&parked_video, |places| Some(places.seek.center()));
        assert!(none.intents.is_empty(), "{:?}", none.intents);
    }

    #[test]
    fn the_end_control_names_the_run_item() {
        let state = parked(false);
        let same = show_at(&state, |places| Some(segment_center(places.end, 0)));
        assert!(
            same.intents.is_empty(),
            "the current end is not written again: {:?}",
            same.intents
        );
        let held = show_at(&state, |places| Some(segment_center(places.end, 2)));
        assert_eq!(
            held.intents,
            vec![Intent::End {
                item: ItemId(4),
                end: VideoEnd::Hold,
            }]
        );
        let repeat = show_at(&state, |places| Some(segment_center(places.end, 1)));
        assert_eq!(
            repeat.intents,
            vec![Intent::End {
                item: ItemId(4),
                end: VideoEnd::Loop,
            }]
        );
    }

    #[test]
    fn the_volume_is_the_videos_own_and_works_when_it_is_not_live() {
        let state = parked(false);
        let set = show_at(&state, |places| Some(places.volume.center()));
        match set.intents.as_slice() {
            [Intent::Volume { item, fraction }] => {
                assert_eq!(*item, ItemId(4));
                assert!((*fraction - 0.5).abs() < 0.08, "volume at {fraction}");
            }
            other => panic!("volume click: {other:?}"),
        }
        let mut recording = parked(true);
        recording.recording = true;
        let blocked = show_at(&recording, |places| Some(places.volume.center()));
        assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
        // Recording does not stop the end action or the volume of a video that is not live.
        let mut other = parked(false);
        other.recording = true;
        let allowed = show_at(&other, |places| Some(segment_center(places.end, 2)));
        assert_eq!(allowed.intents.len(), 1);
    }
}
