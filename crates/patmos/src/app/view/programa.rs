//! Where Programa goes: the right panel, a mini window over Patmos, or under the roteiro. The
//! picture is the same one everywhere, painted once by the caller.

use eframe::egui::{self, Align2, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Icon, IconButton, Menu, Metrics, Size, TextRole, ThemeExt, TooltipExt, Variant, radius, space,
};

use super::monitors;
use super::shell::{Regions, Visibility};
use crate::i18n::Tr;

/// The window's width, at scale 1: as it opens, and its limits.
const DEFAULT_W: f32 = 320.0;
const MIN_W: f32 = 200.0;
const MAX_W: f32 = 720.0;
/// The side of the corner that resizes.
const GRIP: f32 = 14.0;
const MENU_W: f32 = 180.0;

/// The place the operator chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Place {
    #[default]
    Panel,
    Float,
    Under,
}

impl Place {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Float => "float",
            Self::Under => "under",
        }
    }

    pub(crate) fn parse(text: &str) -> Self {
        match text {
            "float" => Self::Float,
            "under" => Self::Under,
            _ => Self::Panel,
        }
    }
}

/// Where Programa is now, which follows the chosen place and the minimized panels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Shown {
    #[default]
    Panel,
    Float,
    Under,
    Hidden,
}

/// The window's left, top and width, in design units from the top left of the room it has.
pub(crate) type Saved = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Programa {
    pub place: Place,
    pub window: Option<Saved>,
    /// The floating window was closed while its panel is minimized. Not saved.
    pub closed: bool,
}

pub(crate) fn window_text(window: Saved) -> String {
    format!("{:.0} {:.0} {:.0}", window[0], window[1], window[2])
}

pub(crate) fn parse_window(text: &str) -> Option<Saved> {
    let mut parts = text.split(' ').map(|part| part.parse::<f32>().ok());
    let window = [parts.next()??, parts.next()??, parts.next()??];
    window
        .iter()
        .all(|value| value.is_finite())
        .then_some(window)
}

impl Programa {
    pub(crate) fn shown(&self, visibility: Visibility) -> Shown {
        let home_open = match self.place {
            Place::Panel => visibility.live_monitor,
            Place::Under => visibility.panel,
            Place::Float => false,
        };
        match self.place {
            Place::Panel if home_open => Shown::Panel,
            Place::Under if home_open => Shown::Under,
            _ if self.closed => Shown::Hidden,
            _ => Shown::Float,
        }
    }

    /// Applies one of the operator's actions.
    pub(crate) fn apply(&mut self, intent: Intent, visibility: Visibility) {
        match intent {
            Intent::Place(place) => {
                self.place = place;
                self.closed = false;
            }
            Intent::Close => {
                if visibility.live_monitor {
                    self.place = Place::Panel;
                } else {
                    self.closed = true;
                }
            }
            Intent::Window(window) => self.window = Some(window),
            Intent::Released => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Intent {
    Place(Place),
    Close,
    /// The window was moved or resized this frame.
    Window(Saved),
    /// The drag ended: time to save.
    Released,
}

/// Moves the regions for where Programa is. Returns the right panel's header row when the
/// panel is open without Programa in it.
pub(super) fn arrange(
    laid: &mut Regions,
    shown: Shown,
    visibility: Visibility,
    metrics: Metrics,
) -> Option<Rect> {
    if shown == Shown::Panel {
        return None;
    }
    let right_open = visibility.live_monitor;
    let header = right_open.then(|| {
        let bottom = monitors::minimize_rect(laid.monitors, metrics).bottom();
        let bottom = (bottom + metrics.space(space::SM)).min(laid.monitors.bottom());
        Rect::from_min_max(laid.monitors.min, Pos2::new(laid.monitors.right(), bottom))
    });
    laid.live_monitor = Rect::from_min_size(laid.monitors.min, Vec2::ZERO);
    if let Some(header) = header {
        laid.live_rows = Rect::from_min_max(header.left_bottom(), laid.monitors.max);
    }
    if shown == Shown::Under {
        let height =
            monitors::live_slot_height(laid.panel.width(), metrics).min(laid.run_order.height());
        let top = laid.run_order.bottom() - height;
        laid.live_monitor =
            Rect::from_min_max(Pos2::new(laid.run_order.left(), top), laid.run_order.max);
        laid.run_order.max.y = top;
    }
    header
}

/// The button at `index` from the right end of a Programa header.
fn head_button(slot: Rect, metrics: Metrics, index: usize) -> Rect {
    let last = monitors::minimize_rect(slot, metrics);
    let step = last.width() + metrics.space(space::XS);
    last.translate(Vec2::new(-step * index as f32, 0.0))
}

/// The amber edge while the church sees something, else a hairline, around the picture.
pub(super) fn outline(ui: &egui::Ui, picture: Rect, live: bool) {
    let theme = ui.theme();
    let (outlined, stroke) = if live {
        (
            picture.expand(1.0),
            Stroke::new(monitors::LIVE_STROKE, theme.emphasis),
        )
    } else {
        (picture, Stroke::new(1.0, theme.border.control))
    };
    ui.painter()
        .rect_stroke(outlined, 0, stroke, StrokeKind::Outside);
}

/// True when the header button was clicked.
fn icon_at(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, icon: Icon, tip: &str) -> bool {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("programa-button", icon))
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    IconButton::new(icon, tip)
        .size(Size::Sm)
        .variant(Variant::Ghost)
        .show(&mut child, metrics, ("programa", icon))
        .intent
        .is_some()
}

/// The header button that lists the three places.
pub(super) fn place_button(
    ui: &mut egui::Ui,
    slot: Rect,
    metrics: Metrics,
    tr: &Tr,
    index: usize,
    shown: Shown,
) -> Option<Intent> {
    let rect = head_button(slot, metrics, index);
    let tip = tr.t("programa-place");
    let pressed = icon_at(ui, rect, metrics, Icon::PictureInPicture, &tip);
    let popup = egui::Popup::new(
        Id::unique("programa-places"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(metrics.space(space::XS))
    .open_memory(pressed.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    let _ = Menu::new(MENU_W).show(popup, metrics, &ui.theme(), |body| {
        for (place, here, id) in [
            (Place::Panel, Shown::Panel, "programa-in-panel"),
            (Place::Float, Shown::Float, "programa-floating"),
            (Place::Under, Shown::Under, "programa-under"),
        ] {
            let label = tr.t(id);
            let item = body.item(&label).check(Some(shown == here)).show();
            #[cfg(test)]
            body.custom(|ui| {
                ui.data_mut(|data| data.insert_temp(Id::unique(id), item.rect));
            });
            if item.intent.is_some() {
                picked = Some(Intent::Place(place));
                body.close();
            }
        }
    });
    picked
}

/// The room the floating window has, and the panels it can be dropped on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Floating {
    pub room: Rect,
    /// Where it opens: the bottom right corner of this.
    pub home: Rect,
    pub right: Option<Rect>,
    pub left: Option<Rect>,
    /// The church sees something.
    pub live: bool,
}

/// The window's rectangle. It is 16:9 plus Programa's header and info row, never leaves
/// `room`, and a smaller Patmos pushes it back in without forgetting where it was.
pub(crate) fn window_rect(at: &Floating, saved: Option<Saved>, metrics: Metrics) -> Rect {
    let room = at.room;
    let chrome = monitors::live_slot_height(0.0, metrics);
    let pad = metrics.space(space::MD) * 2.0;
    let tallest = (room.height() - chrome).max(0.0) * 16.0 / 9.0 + pad;
    let widest = metrics.px(MAX_W).min(room.width()).min(tallest);
    let narrowest = metrics.px(MIN_W).min(widest);
    let width = saved
        .map_or(metrics.px(DEFAULT_W), |[_, _, w]| metrics.px(w))
        .clamp(narrowest, widest);
    let size = Vec2::new(width, monitors::live_slot_height(width, metrics));
    let min = match saved {
        Some([x, y, _]) => room.min + Vec2::new(metrics.px(x), metrics.px(y)),
        None => at.home.max - size - Vec2::splat(metrics.space(space::LG)),
    };
    let most = (room.max - size).max(room.min);
    Rect::from_min_size(min.clamp(room.min, most), size)
}

/// The floating window: what it drew, and what was asked.
pub(crate) struct Window {
    /// Where the caller paints the live picture.
    pub picture: Option<Rect>,
    pub intents: Vec<Intent>,
}

/// Draws the mini window. Call it after everything else on the window, so it is on top.
pub(crate) fn show(
    ui: &mut egui::Ui,
    at: &Floating,
    saved: Option<Saved>,
    metrics: Metrics,
    tr: &Tr,
    state: &monitors::State<'_>,
) -> Window {
    let rect = window_rect(at, saved, metrics);
    let mut intents = Vec::new();
    // Nothing under the window takes its clicks.
    patmos_kit::not_a_control(&ui.interact(
        rect,
        Id::unique("programa-window"),
        Sense::click_and_drag(),
    ));
    let picture = monitors::show(ui, rect, metrics, state, "programa-floating");
    let theme = ui.theme();
    ui.painter().rect_stroke(
        rect,
        metrics.radius(radius::MD),
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Outside,
    );
    let buttons = head_button(rect, metrics, 1);
    let head = Rect::from_min_max(rect.min, Pos2::new(buttons.left(), buttons.bottom()));
    let drag = ui
        .interact(head, Id::unique("programa-head"), Sense::drag())
        .on_hover_cursor(egui::CursorIcon::Grab);
    let grip = Rect::from_min_size(
        rect.max - Vec2::splat(metrics.px(GRIP)),
        Vec2::splat(metrics.px(GRIP)),
    );
    let resize = ui
        .interact(grip, Id::unique("programa-grip"), Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeNwSe)
        .tooltip(tr.t("programa-resize"));
    for step in [0.35, 0.7] {
        let inset = grip.width() * step;
        ui.painter().line_segment(
            [
                Pos2::new(grip.left() + inset, grip.bottom() - 2.0),
                Pos2::new(grip.right() - 2.0, grip.top() + inset),
            ],
            Stroke::new(1.0, theme.text.muted),
        );
    }
    let units = |rect: Rect| {
        let from = rect.min - at.room.min;
        [
            from.x / metrics.scale,
            from.y / metrics.scale,
            rect.width() / metrics.scale,
        ]
    };
    if drag.dragged() {
        let moved = rect.translate(drag.drag_delta());
        intents.push(Intent::Window(units(window_rect(
            at,
            Some(units(moved)),
            metrics,
        ))));
    }
    if resize.dragged() {
        let delta = resize.drag_delta();
        let [x, y, w] = units(rect);
        let grow = (delta.x + delta.y * 16.0 / 9.0) / 2.0 / metrics.scale;
        intents.push(Intent::Window(units(window_rect(
            at,
            Some([x, y, w + grow]),
            metrics,
        ))));
    }
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let target =
        |panel: Option<Rect>| panel.filter(|panel| pointer.is_some_and(|pos| panel.contains(pos)));
    let over = target(at.right)
        .map(|panel| (panel, Place::Panel))
        .or_else(|| target(at.left).map(|panel| (panel, Place::Under)));
    if drag.dragged()
        && let Some((panel, _)) = over
    {
        ui.painter()
            .rect_filled(panel, 0, theme.accent.light.gamma_multiply(0.12));
        ui.painter().rect_stroke(
            panel,
            0,
            Stroke::new(2.0, theme.accent.light),
            StrokeKind::Inside,
        );
        let line = Rect::from_center_size(
            panel.center(),
            Vec2::new(panel.width(), metrics.px(patmos_kit::size::CONTROL)),
        );
        patmos_kit::paint_text(
            ui,
            line,
            &tr.t("programa-drop"),
            metrics.strong(TextRole::Body),
            theme.text.primary,
            Align2::CENTER_CENTER,
        );
    }
    if drag.drag_stopped() {
        if let Some((_, place)) = over {
            intents.push(Intent::Place(place));
        }
        intents.push(Intent::Released);
    }
    if resize.drag_stopped() {
        intents.push(Intent::Released);
    }
    intents.extend(place_button(ui, rect, metrics, tr, 1, Shown::Float));
    let close = head_button(rect, metrics, 0);
    if icon_at(ui, close, metrics, Icon::Close, &tr.t("programa-close")) {
        intents.push(Intent::Close);
    }
    if let Some(picture) = picture {
        outline(ui, picture, at.live);
    }
    Window { picture, intents }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visibility_with(panel: bool, live_monitor: bool) -> Visibility {
        Visibility {
            panel,
            live_monitor,
            strip: true,
            graph: false,
            fundos: true,
            fundos_rows: 1,
            preview: false,
        }
    }

    const ROOM: Rect = Rect::from_min_max(Pos2::new(0.0, 36.0), Pos2::new(1280.0, 636.0));

    fn floating() -> Floating {
        Floating {
            room: ROOM,
            home: Rect::from_min_max(Pos2::new(252.0, 36.0), Pos2::new(976.0, 588.0)),
            right: Some(Rect::from_min_max(Pos2::new(976.0, 36.0), ROOM.max)),
            left: Some(Rect::from_min_max(ROOM.min, Pos2::new(252.0, 636.0))),
            live: true,
        }
    }

    #[test]
    fn programa_floats_while_its_panel_is_minimized_and_goes_back() {
        let both = visibility_with(true, true);
        let no_right = visibility_with(true, false);
        let no_left = visibility_with(false, true);
        let mut programa = Programa::default();
        assert_eq!(programa.shown(both), Shown::Panel);
        assert_eq!(programa.shown(no_right), Shown::Float);
        programa.apply(Intent::Close, no_right);
        assert_eq!(programa.shown(no_right), Shown::Hidden);
        assert_eq!(programa.place, Place::Panel, "the place is kept");

        programa = Programa::default();
        programa.apply(Intent::Place(Place::Under), both);
        assert_eq!(programa.shown(both), Shown::Under);
        assert_eq!(programa.shown(no_right), Shown::Under);
        assert_eq!(programa.shown(no_left), Shown::Float);

        programa.apply(Intent::Place(Place::Float), both);
        assert_eq!(programa.shown(both), Shown::Float);
        programa.apply(Intent::Close, both);
        assert_eq!(programa.shown(both), Shown::Panel, "closing puts it back");
    }

    /// Ticket 45: the live video's controls sit under Programa's place in the right panel,
    /// and stay there when Programa is elsewhere.
    #[test]
    fn the_live_rows_keep_the_right_panel_when_programa_floats_or_docks_left() {
        let metrics = Metrics::new(1.0);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0));
        let visibility = visibility_with(true, true);
        let centre = super::super::shell::Centre {
            open: super::super::shell::OpenItem::Song,
            busy: super::super::shell::Busy::None,
            page: false,
            fundos_expanded: false,
        };
        let plain = super::super::shell::regions(window, visibility, metrics, centre);
        for shown in [Shown::Float, Shown::Under] {
            let mut laid = super::super::shell::regions(window, visibility, metrics, centre);
            let header = arrange(&mut laid, shown, visibility, metrics).expect("right panel open");
            assert_eq!(laid.live_rows.top(), header.bottom());
            assert_eq!(laid.live_rows.bottom(), plain.live_rows.bottom());
            assert_eq!(laid.live_rows.x_range(), plain.live_rows.x_range());
            assert!(laid.live_rows.height() > plain.live_rows.height());
            if shown == Shown::Under {
                assert!(laid.panel.contains_rect(laid.live_monitor));
                assert_eq!(laid.run_order.bottom(), laid.live_monitor.top());
            }
        }
    }

    #[test]
    fn the_window_is_16_by_9_stays_inside_and_keeps_its_saved_place() {
        let metrics = Metrics::new(1.0);
        let at = floating();
        let opened = window_rect(&at, None, metrics);
        assert_eq!(opened.width(), DEFAULT_W);
        assert!(opened.center().x > at.home.center().x && opened.center().y > at.home.center().y);
        assert!(at.home.contains_rect(opened));
        assert_eq!(
            opened.height(),
            monitors::live_slot_height(opened.width(), metrics)
        );
        for saved in [[-500.0, -500.0, 10.0], [5000.0, 5000.0, 5000.0]] {
            let got = window_rect(&at, Some(saved), metrics);
            assert!(ROOM.contains_rect(got), "{got:?}");
            assert!(got.width() >= MIN_W && got.width() <= MAX_W);
        }
        let saved = Some([900.0, 300.0, 320.0]);
        let small = Floating {
            room: Rect::from_min_size(ROOM.min, Vec2::new(700.0, 400.0)),
            ..at
        };
        assert!(
            small
                .room
                .contains_rect(window_rect(&small, saved, metrics))
        );
        assert_eq!(
            window_rect(&at, saved, metrics).min,
            Pos2::new(900.0, 336.0)
        );
    }

    #[test]
    fn the_saved_text_reads_back() {
        let window = [900.0, 300.0, 320.0];
        assert_eq!(parse_window(&window_text(window)), Some(window));
        assert_eq!(parse_window("1 2"), None);
        assert_eq!(parse_window("a b c"), None);
        for place in [Place::Panel, Place::Float, Place::Under] {
            assert_eq!(Place::parse(place.key()), place);
        }
    }

    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<Intent> {
        let at = floating();
        let tr = Tr::new("pt-BR");
        let state = monitors::State {
            live_heading: "Programa",
            live_badge: None,
            frozen: None,
            background: None,
            auto_mark: super::super::AutoMark::Off,
            auto_label: "",
            waiting: "",
            output_aspect: 16.0 / 9.0,
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))),
            events,
            ..Default::default()
        };
        let mut intents = Vec::new();
        let mut output = ctx.run_ui(input, |ui| {
            intents = show(ui, &at, None, Metrics::new(1.0), &tr, &state).intents;
        });
        output.textures_delta.clear();
        intents
    }

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let _ = frame(&ctx, Vec::new());
        let _ = frame(&ctx, Vec::new());
        ctx
    }

    fn press(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Every intent of a drag from `from` to `to`.
    fn drag(from: Pos2, to: Pos2) -> Vec<Intent> {
        let ctx = fresh();
        let mut asked = frame(
            &ctx,
            vec![egui::Event::PointerMoved(from), press(from, true)],
        );
        asked.extend(frame(&ctx, vec![egui::Event::PointerMoved(to)]));
        asked.extend(frame(&ctx, vec![press(to, false)]));
        asked
    }

    fn last_window(asked: &[Intent]) -> Saved {
        asked
            .iter()
            .rev()
            .find_map(|intent| match intent {
                Intent::Window(window) => Some(*window),
                _ => None,
            })
            .expect("the window moved")
    }

    fn opened() -> Rect {
        window_rect(&floating(), None, Metrics::new(1.0))
    }

    #[test]
    fn dragging_the_header_moves_the_window_and_a_panel_takes_it() {
        let head = opened().min + Vec2::new(30.0, 16.0);
        let moved = drag(head, head - Vec2::new(100.0, 80.0));
        let [x, y, w] = last_window(&moved);
        assert_eq!(
            (x, y, w),
            (
                opened().left() - 100.0,
                opened().top() - 80.0 - ROOM.top(),
                DEFAULT_W
            )
        );
        assert_eq!(moved.last(), Some(&Intent::Released));
        let right = drag(head, Pos2::new(1100.0, 200.0));
        assert!(right.contains(&Intent::Place(Place::Panel)), "{right:?}");
        let left = drag(head, Pos2::new(100.0, 500.0));
        assert!(left.contains(&Intent::Place(Place::Under)), "{left:?}");
    }

    #[test]
    fn dragging_the_corner_resizes_the_window() {
        let corner = opened().max - Vec2::splat(4.0);
        let asked = drag(corner, corner - Vec2::new(80.0, 45.0));
        let [_, _, width] = last_window(&asked);
        assert!((width - (DEFAULT_W - 80.0)).abs() < 0.5, "{width}");
    }

    #[test]
    fn the_header_buttons_close_the_window_and_move_it() {
        let metrics = Metrics::new(1.0);
        let click = |ctx: &egui::Context, pos: Pos2| {
            frame(
                ctx,
                vec![
                    egui::Event::PointerMoved(pos),
                    press(pos, true),
                    press(pos, false),
                ],
            )
        };
        let ctx = fresh();
        let close = head_button(opened(), metrics, 0).center();
        assert!(click(&ctx, close).contains(&Intent::Close));
        for (id, place) in [
            ("programa-in-panel", Place::Panel),
            ("programa-under", Place::Under),
            ("programa-floating", Place::Float),
        ] {
            let ctx = fresh();
            let _ = click(&ctx, head_button(opened(), metrics, 1).center());
            let _ = frame(&ctx, Vec::new());
            let item: Rect = ctx
                .data(|data| data.get_temp(Id::unique(id)))
                .expect("the menu is open");
            assert!(click(&ctx, item.center()).contains(&Intent::Place(place)));
        }
    }
}
