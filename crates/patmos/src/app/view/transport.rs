//! Video transport of the centre card: Tocar and Pausar, restart, the clock, the seek track,
//! the volume, and what the video does at its end as a read-only caption.
//!
//! The rows never wrap. A control that cannot be used is dimmed in place and returns no intent.
//! The whole transport is dimmed until this video is on air. The global mute and the output
//! device are in Configurações > Som.

use eframe::egui::{self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Vec2};
use patmos_kit::ThemeExt;
use patmos_library::{ItemId, VideoEnd};

use crate::i18n::Tr;
use crate::media;
use patmos_kit::{self, Icon, IconButton, Metrics, TextRole, Variant, radius, size, space};

use super::centre::LINE_H;
use super::shell::Busy;

/// The seek track, at scale 1.
pub(crate) const TRACK_H: f32 = 6.0;
/// The seek knob's radius, at scale 1.
pub(crate) const KNOB_R: f32 = 6.0;
/// "Volume", at scale 1. Wide enough for either language.
pub(crate) const VOLUME_LABEL_W: f32 = 64.0;
/// The volume track, at scale 1. It shrinks when the row is narrower.
pub(crate) const VOLUME_W: f32 = 160.0;
/// The volume track's height, at scale 1.
pub(crate) const VOLUME_H: f32 = 4.0;
/// The volume knob's radius, at scale 1.
pub(crate) const VOLUME_KNOB_R: f32 = 5.0;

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
    /// Sends this video on air from the start. The card does that; the transport does not.
    /// Kept so a caller can still ask for it.
    #[allow(dead_code)]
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
    /// The item menu sends this (ticket 06). The transport no longer does.
    #[allow(dead_code)]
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
    volume: bool,
}

/// Tocar is on only while this live video is paused, and Pausar only while it plays.
/// Nothing in the transport works until the video is on air, nor while a recording is open.
fn enables(target: Option<Target>, busy: Busy, recording: bool) -> Enables {
    let off = Enables {
        play: false,
        pause: false,
        restart: false,
        seek: false,
        volume: false,
    };
    let Some(target) = target else {
        return off;
    };
    let recording = recording || matches!(busy, Busy::Recording);
    if recording || !target.live {
        return off;
    }
    Enables {
        play: target.ready && target.paused,
        pause: target.ready && !target.paused,
        restart: target.ready,
        seek: target.ready && target.duration_ms > 0,
        volume: true,
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Places {
    pub play: Rect,
    pub pause: Rect,
    pub restart: Rect,
    /// The seek hit, taller than the painted track so a click lands.
    pub seek: Rect,
    pub time: Rect,
    pub volume_label: Rect,
    pub volume: Rect,
    pub caption: Rect,
    /// Painted track, inside [`Self::seek`].
    track: Rect,
    /// Painted volume track, inside [`Self::volume`].
    level: Rect,
}

impl Places {
    pub(super) fn empty() -> Self {
        let none = Rect::ZERO;
        Self {
            play: none,
            pause: none,
            restart: none,
            seek: none,
            time: none,
            volume_label: none,
            volume: none,
            caption: none,
            track: none,
            level: none,
        }
    }

    /// A click here belongs to a control, not to the card that holds the transport.
    pub(super) fn covers(&self, pos: Pos2) -> bool {
        self.play.contains(pos)
            || self.pause.contains(pos)
            || self.restart.contains(pos)
            || self.seek.contains(pos)
            || self.volume.contains(pos)
    }
}

pub(super) struct Out {
    pub intents: Vec<Intent>,
    pub places: Places,
}

struct Labels {
    play: String,
    pause: String,
    restart: String,
    volume: String,
    seek: String,
    caption: String,
}

fn labels(tr: &Tr, end: Option<VideoEnd>) -> Labels {
    let end = end.unwrap_or(VideoEnd::Background);
    Labels {
        play: tr.t("video-bar-play"),
        pause: tr.t("video-pause"),
        restart: tr.t("video-restart"),
        volume: tr.t("viewer-volume"),
        seek: tr.t("video-seek"),
        caption: tr.t(match end {
            VideoEnd::Background => "video-end-line-background",
            VideoEnd::Loop => "video-end-line-loop",
            VideoEnd::Hold => "video-end-line-hold",
        }),
    }
}

/// Height of the four rows. They never wrap, so the height does not depend on the width.
pub(super) fn rows_height(metrics: Metrics) -> f32 {
    let side = metrics.px(size::CONTROL);
    side + metrics.space(space::LG)
        + metrics.px(TRACK_H)
        + metrics.space(space::LG)
        + side
        + metrics.space(space::SM)
        + metrics.px(LINE_H)
}

/// The four rows inside `area`, from its top. The seek hit is taller than the painted track.
pub(super) fn places(area: Rect, metrics: Metrics) -> Places {
    let side = metrics.px(size::CONTROL);
    let gap = metrics.space(space::XS);
    let left = area.left();
    let right = area.right().max(left);
    let mut y = area.top();
    let play = Rect::from_min_size(Pos2::new(left, y), Vec2::splat(side));
    let pause = play.translate(Vec2::new(side + gap, 0.0));
    let restart = pause.translate(Vec2::new(side + gap, 0.0));
    let time = Rect::from_min_max(
        Pos2::new((restart.right() + metrics.space(space::MD)).min(right), y),
        Pos2::new(right, y + side),
    );
    y += side + metrics.space(space::LG);
    let track = Rect::from_min_max(
        Pos2::new(left, y),
        Pos2::new(right, y + metrics.px(TRACK_H)),
    );
    let seek = track.expand2(Vec2::new(0.0, metrics.space(space::SM)));
    y += metrics.px(TRACK_H) + metrics.space(space::LG);
    let label_w = metrics.px(VOLUME_LABEL_W).min(right - left);
    let volume_label = Rect::from_min_size(Pos2::new(left, y), Vec2::new(label_w.max(0.0), side));
    let vol_w = metrics
        .px(VOLUME_W)
        .min((right - volume_label.right()).max(0.0));
    let volume = Rect::from_min_size(Pos2::new(volume_label.right(), y), Vec2::new(vol_w, side));
    let level = Rect::from_center_size(
        volume.center(),
        Vec2::new(volume.width(), metrics.px(VOLUME_H)),
    );
    y += side + metrics.space(space::SM);
    let caption = Rect::from_min_max(Pos2::new(left, y), Pos2::new(right, y + metrics.px(LINE_H)));
    Places {
        play,
        pause,
        restart,
        seek,
        time,
        volume_label,
        volume,
        caption,
        track,
        level,
    }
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

fn end_line(end: VideoEnd) -> &'static str {
    match end {
        VideoEnd::Background => "video-end-line-background",
        VideoEnd::Loop => "video-end-line-loop",
        VideoEnd::Hold => "video-end-line-hold",
    }
}

/// Draws the transport in `rect`, from its top. A dimmed control keeps its rectangle.
pub(super) fn show(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, state: &State) -> Out {
    let placed = places(rect, metrics);
    let end = state.target.map(|target| target.end);
    let words = labels(tr, end);
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Out {
            intents: Vec::new(),
            places: placed,
        };
    }
    let flags = enables(state.target, state.busy, state.recording);
    let theme = ui.theme();
    let mut intents = Vec::new();
    let on = state.target.is_some_and(|target| target.live)
        && !state.recording
        && !matches!(state.busy, Busy::Recording);

    if place_icon(
        ui,
        placed.play,
        metrics,
        Icon::Play,
        &words.play,
        flags.play,
        Variant::Secondary,
        "video-play",
    ) && flags.play
    {
        intents.push(Intent::PlayPause);
    }
    if place_icon(
        ui,
        placed.pause,
        metrics,
        Icon::Pause,
        &words.pause,
        flags.pause,
        Variant::Secondary,
        "video-pause",
    ) && flags.pause
    {
        intents.push(Intent::PlayPause);
    }
    if place_icon(
        ui,
        placed.restart,
        metrics,
        Icon::ArrowClockwise,
        &words.restart,
        flags.restart,
        Variant::Ghost,
        "video-restart",
    ) && flags.restart
    {
        intents.push(Intent::Restart);
    }

    let (position, duration) = state
        .target
        .map(|target| (target.position_ms, target.duration_ms))
        .unwrap_or((0, 0));
    let mut shown = clock(position, duration);
    if duration > 0 && state.target.is_some_and(|target| target.live) {
        let left = duration.saturating_sub(position).div_ceil(1000) * 1000;
        let args = [("time", crate::media::format_duration(left))];
        shown = format!("{shown} · {}", tr.t_args("video-left", &args));
    }
    patmos_kit::paint_text(
        ui,
        placed.time,
        &shown,
        FontId::monospace(metrics.px(TextRole::Body.size())),
        if on {
            theme.text.soft
        } else {
            theme.text.disabled
        },
        Align2::LEFT_CENTER,
    );

    let played = fraction(position, duration);
    if let Some(value) = slide(ui, placed.seek, &words.seek, flags.seek, "video-seek") {
        intents.push(Intent::Seek(value));
    }
    paint_track(
        ui,
        placed.track,
        metrics,
        played,
        metrics.px(KNOB_R),
        if on {
            theme.emphasis
        } else {
            theme.text.disabled
        },
        if on {
            theme.text.primary
        } else {
            theme.text.disabled
        },
    );

    patmos_kit::paint_text(
        ui,
        placed.volume_label,
        &words.volume,
        metrics.font(TextRole::Small),
        if on {
            theme.text.soft
        } else {
            theme.text.disabled
        },
        Align2::LEFT_CENTER,
    );
    let level = state
        .target
        .map(|target| f32::from(target.volume.min(100)) / 100.0)
        .unwrap_or(0.0);
    if let Some(value) = slide(
        ui,
        placed.volume,
        &words.volume,
        flags.volume,
        "video-volume",
    ) && let Some(target) = state.target
    {
        intents.push(Intent::Volume {
            item: target.item,
            fraction: value,
        });
    }
    paint_track(
        ui,
        placed.level,
        metrics,
        level,
        metrics.px(VOLUME_KNOB_R),
        if on {
            theme.text.soft
        } else {
            theme.text.disabled
        },
        if on {
            theme.text.primary
        } else {
            theme.text.disabled
        },
    );

    let caption = end.map(|end| tr.t(end_line(end))).unwrap_or(words.caption);
    patmos_kit::paint_text(
        ui,
        placed.caption,
        &caption,
        metrics.font(TextRole::Small),
        if on {
            theme.text.muted
        } else {
            theme.text.disabled
        },
        Align2::LEFT_CENTER,
    );

    Out {
        intents,
        places: placed,
    }
}

#[allow(clippy::too_many_arguments)]
fn place_icon(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    icon: Icon,
    tip: &str,
    enabled: bool,
    variant: Variant,
    salt: &str,
) -> bool {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    IconButton::new(icon, tip)
        .variant(variant)
        .enabled(enabled)
        .show(&mut child, metrics, salt)
        .intent
        .is_some()
}

/// Click or drag along `hit`. The value is 0 at the left and 1 at the right.
fn slide(ui: &mut egui::Ui, hit: Rect, label: &str, enabled: bool, salt: &str) -> Option<f32> {
    let response = ui.interact(hit, ui.scope_id().with(salt), Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, enabled, label));
    if !enabled || !(response.clicked() || response.dragged()) {
        return None;
    }
    let width = hit.width();
    if width <= 0.0 {
        return None;
    }
    response
        .interact_pointer_pos()
        .map(|pos| ((pos.x - hit.left()) / width).clamp(0.0, 1.0))
}

fn paint_track(
    ui: &egui::Ui,
    track: Rect,
    metrics: Metrics,
    value: f32,
    knob: f32,
    fill: egui::Color32,
    knob_color: egui::Color32,
) {
    if track.width() <= 0.0 || track.height() <= 0.0 {
        return;
    }
    let corner = CornerRadius::same(metrics.radius(radius::FULL));
    ui.painter()
        .rect_filled(track, corner, ui.theme().surface.control);
    let value = value.clamp(0.0, 1.0);
    let played = Rect::from_min_size(track.min, Vec2::new(track.width() * value, track.height()));
    ui.painter().rect_filled(played, corner, fill);
    ui.painter().circle_filled(
        Pos2::new(played.right(), track.center().y),
        knob,
        knob_color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The transport column beside a 320-wide picture in the narrow centre.
    const COLUMN_W: f32 = 360.0;

    fn area(width: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 200.0))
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

    fn show_at(state: &State, aim: impl Fn(&Places) -> Option<Pos2>) -> Out {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let paint = |ui: &mut egui::Ui| {
            show(
                ui,
                area(COLUMN_W),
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
        assert_eq!(target_id(Selected::None, Some(live)), Some(live));
        assert_eq!(target_id(Selected::Song, None), None);
        assert_eq!(target_id(Selected::Deck, None), None);
        assert_eq!(target_id(Selected::None, None), None);
    }

    #[test]
    fn the_rows_stay_stacked_in_both_languages() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let state = parked(true);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
                ..Default::default()
            },
            |ui| {
                let mut rows = Vec::new();
                for (scale, lang) in [(1.0, "pt-BR"), (1.0, "en"), (0.75, "pt-BR"), (0.75, "en")] {
                    let tr = Tr::new(lang);
                    let metrics = Metrics::new(scale);
                    let placed = places(area(COLUMN_W * scale), metrics);
                    let stack = [
                        placed.play,
                        placed.pause,
                        placed.restart,
                        placed.seek,
                        placed.volume,
                        placed.caption,
                    ];
                    for rect in stack {
                        assert!(
                            rect.right() <= COLUMN_W * scale + 0.5 && rect.left() >= -0.5,
                            "{lang} {scale}: {rect:?} leaves the column"
                        );
                    }
                    assert!((placed.play.top() - placed.pause.top()).abs() < 0.5);
                    assert!((placed.pause.top() - placed.restart.top()).abs() < 0.5);
                    assert!(placed.seek.top() >= placed.play.bottom() - 0.5);
                    assert!(placed.volume.top() >= placed.seek.bottom() - 0.5);
                    assert!(placed.caption.top() >= placed.volume.bottom() - 0.5);
                    assert!(!placed.play.intersects(placed.pause));
                    assert!(!placed.pause.intersects(placed.restart));
                    assert!(!placed.seek.intersects(placed.volume));
                    assert!(!placed.volume.intersects(placed.caption));
                    let shown = show(ui, area(COLUMN_W * scale), metrics, &tr, &state);
                    assert!(shown.intents.is_empty());
                    rows.push((placed.play.top(), placed.caption.bottom()));
                }
                assert_eq!(rows[0], rows[1], "pt-BR and en share the rows");
                assert_eq!(rows[2], rows[3], "pt-BR and en share the rows at 0.75");
            },
        )
        .drop_without_applying_deltas();
    }

    #[test]
    fn with_no_target_nothing_works() {
        let state = State::idle();
        for aim in [
            |places: &Places| places.play.center(),
            |places: &Places| places.pause.center(),
            |places: &Places| places.restart.center(),
            |places: &Places| places.seek.center(),
            |places: &Places| places.volume.center(),
        ] {
            let blocked = show_at(&state, |places| Some(aim(places)));
            assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
        }
    }

    #[test]
    fn tocar_is_only_on_while_paused_and_pausar_only_while_playing() {
        let playing = parked(true);
        let paused_click = show_at(&playing, |places| Some(places.pause.center()));
        assert_eq!(paused_click.intents, vec![Intent::PlayPause]);
        let play_while_playing = show_at(&playing, |places| Some(places.play.center()));
        assert!(
            play_while_playing.intents.is_empty(),
            "{:?}",
            play_while_playing.intents
        );

        let mut paused = parked(true);
        paused.target.as_mut().expect("target").paused = true;
        let play = show_at(&paused, |places| Some(places.play.center()));
        assert_eq!(play.intents, vec![Intent::PlayPause]);
        let pause_while_paused = show_at(&paused, |places| Some(places.pause.center()));
        assert!(
            pause_while_paused.intents.is_empty(),
            "{:?}",
            pause_while_paused.intents
        );
    }

    #[test]
    fn the_transport_is_dimmed_until_the_video_is_on_air() {
        let idle = parked(false);
        for aim in [
            |places: &Places| places.play.center(),
            |places: &Places| places.pause.center(),
            |places: &Places| places.restart.center(),
            |places: &Places| places.seek.center(),
            |places: &Places| places.volume.center(),
        ] {
            let blocked = show_at(&idle, |places| Some(aim(places)));
            assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
        }

        let playing = parked(true);
        let restarted = show_at(&playing, |places| Some(places.restart.center()));
        assert_eq!(restarted.intents, vec![Intent::Restart]);
        let sought = show_at(&playing, |places| Some(places.seek.center()));
        match sought.intents.as_slice() {
            [Intent::Seek(value)] => assert!((*value - 0.5).abs() < 0.08, "seek at {value}"),
            other => panic!("seek click: {other:?}"),
        }
        let set = show_at(&playing, |places| Some(places.volume.center()));
        match set.intents.as_slice() {
            [Intent::Volume { item, fraction }] => {
                assert_eq!(*item, ItemId(4));
                assert!((*fraction - 0.5).abs() < 0.08, "volume at {fraction}");
            }
            other => panic!("volume click: {other:?}"),
        }

        let mut recording = playing;
        recording.recording = true;
        recording.busy = Busy::Recording;
        let blocked = show_at(&recording, |places| Some(places.pause.center()));
        assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
        let blocked = show_at(&recording, |places| Some(places.volume.center()));
        assert!(blocked.intents.is_empty(), "{:?}", blocked.intents);
    }
}
