//! The arrow keys in a list or a grid (docs/design/15-ux/tickets/82).
//!
//! ↑ and ↓ go to the row above and below, and never to a button inside a row. ← and → go from
//! tile to tile only in a grid that ↑, ↓ or Tab entered; until then they are the app's.
//!
//! Each frame: the app calls [`take`] before it reads its own keys; a list calls [`moved`] before
//! it draws its rows and [`row`] for each row it draws. The row with the keyboard is always drawn,
//! also when it is scrolled out of sight ([`at`]).

use egui::{Event, Id, Key, Modifiers, PointerButton, Rect};

use crate::{Metrics, size};

/// The row that has the keyboard.
#[derive(Clone, Copy, Debug)]
struct Here {
    list: Id,
    at: usize,
    row: Id,
    /// ↑, ↓ or Tab brought the keyboard here, not the mouse.
    entered: bool,
    /// More than one row across.
    grid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// The arrows pressed this frame, for one list.
#[derive(Clone, Debug)]
struct Pressed {
    list: Id,
    steps: Vec<Way>,
    extend: bool,
}

/// Where the arrows went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    pub to: usize,
    /// With Shift: the rows on the way are chosen too.
    pub extend: bool,
}

fn here_id() -> Id {
    Id::unique("patmos-arrows-here")
}

fn pressed_id() -> Id {
    Id::unique("patmos-arrows-pressed")
}

fn here(ctx: &egui::Context) -> Option<Here> {
    let here = ctx.data(|data| data.get_temp::<Here>(here_id()))?;
    ctx.memory(|memory| memory.has_focus(here.row))
        .then_some(here)
}

/// Takes the arrows that belong to the list with the keyboard, and keeps egui from moving the
/// focus with them. Call it before anything else reads the keys, and not under a menu or a dialog.
pub fn take(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<Pressed>(pressed_id()));
    let Some(now) = here(ctx) else {
        return;
    };
    let entered = now.entered || by_tab(ctx);
    let mut steps = Vec::new();
    let mut extend = false;
    let mut left_grid = false;
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            if !modifiers.is_none() && *modifiers != Modifiers::SHIFT {
                return true;
            }
            let way = match key {
                Key::ArrowUp => Way::Up,
                Key::ArrowDown => Way::Down,
                Key::ArrowLeft if entered && now.grid => Way::Left,
                Key::ArrowRight if entered && now.grid => Way::Right,
                Key::ArrowLeft | Key::ArrowRight => {
                    left_grid |= now.grid && modifiers.is_none();
                    return true;
                }
                _ => return true,
            };
            extend |= modifiers.shift;
            steps.push(way);
            false
        });
    });
    if !steps.is_empty() {
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        ctx.data_mut(|data| {
            data.insert_temp(
                pressed_id(),
                Pressed {
                    list: now.list,
                    steps,
                    extend,
                },
            );
        });
    } else if left_grid {
        // The key is the slides': they are what is used now, so Enter is theirs again too.
        ctx.memory_mut(|memory| {
            memory.move_focus(egui::FocusDirection::None);
            memory.surrender_focus(now.row);
        });
    }
}

/// Puts the keyboard on the first row of `list` at the next [`moved`], from its search field.
pub fn enter(ctx: &egui::Context, list: Id) {
    ctx.data_mut(|data| {
        data.insert_temp(
            pressed_id(),
            Pressed {
                list,
                steps: Vec::new(),
                extend: false,
            },
        );
    });
}

fn by_tab(ctx: &egui::Context) -> bool {
    use egui::FocusDirection::{Next, Previous};
    matches!(
        ctx.memory(|memory| memory.focused_via()),
        Some(Next | Previous)
    )
}

/// The row of `list` that has the keyboard, among `total`.
pub fn at(ctx: &egui::Context, list: Id, total: usize) -> Option<usize> {
    here(ctx)
        .filter(|here| here.list == list && here.at < total)
        .map(|here| here.at)
}

/// Moves the keyboard in `list`, which has `total` rows, `columns` across. `row` is the id of the
/// widget of a row. `None` when no arrow was pressed or the keyboard was at the end already.
pub fn moved(
    ui: &egui::Ui,
    list: Id,
    total: usize,
    columns: usize,
    row: impl FnOnce(usize) -> Id,
) -> Option<Moved> {
    let ctx = ui.ctx();
    let pressed = ctx
        .data(|data| data.get_temp::<Pressed>(pressed_id()))
        .filter(|pressed| pressed.list == list)?;
    ctx.data_mut(|data| data.remove::<Pressed>(pressed_id()));
    let last = total.checked_sub(1)?;
    let columns = columns.max(1);
    let from = here(ctx)
        .filter(|here| here.list == list)
        .map(|here| here.at.min(last));
    let to = pressed
        .steps
        .iter()
        .fold(from.unwrap_or(0), |at, way| step(at, last, columns, *way));
    let id = row(to);
    ctx.memory_mut(|memory| memory.request_focus(id));
    ctx.data_mut(|data| {
        data.insert_temp(
            here_id(),
            Here {
                list,
                at: to,
                row: id,
                entered: true,
                grid: columns > 1,
            },
        );
    });
    (from != Some(to)).then_some(Moved {
        to,
        extend: pressed.extend,
    })
}

fn step(at: usize, last: usize, columns: usize, way: Way) -> usize {
    match way {
        Way::Up => at.checked_sub(columns).unwrap_or(at),
        // Over the gap of a last line that is not full: its last tile.
        Way::Down if at / columns < last / columns => (at + columns).min(last),
        Way::Down => at,
        Way::Left => at.saturating_sub(1),
        Way::Right => (at + 1).min(last),
    }
}

/// Row `at` of `list` was drawn: a click puts the keyboard on it. `columns` as in [`moved`].
pub fn row(list: Id, at: usize, columns: usize, response: &egui::Response) {
    let mouse = response.clicked_by(PointerButton::Primary) || response.secondary_clicked();
    if mouse {
        response.request_focus();
    }
    if !response.has_focus() {
        return;
    }
    let ctx = &response.ctx;
    let entered = !mouse && (here(ctx).is_some_and(|here| here.entered) || by_tab(ctx));
    ctx.data_mut(|data| {
        data.insert_temp(
            here_id(),
            Here {
                list,
                at,
                row: response.id,
                entered,
                grid: columns > 1,
            },
        );
    });
}

/// Enter was pressed on this row. Not its repeats: a key held down does the row's action once.
pub fn enter_pressed(response: &egui::Response) -> bool {
    response.has_focus()
        && response.ctx.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } if modifiers.is_none()
                )
            })
        })
}

/// Scrolls to the row the arrows went to, at once: a held key would outrun an animation.
pub fn reveal(ui: &egui::Ui, rect: Rect) {
    ui.scroll_to_rect_animation(rect, None, egui::style::ScrollAnimation::none());
}

/// The focus ring of a row, inside `rect` so nothing moves.
pub fn ring(ui: &egui::Ui, rect: Rect, metrics: Metrics, radius: u8, response: &egui::Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(radius),
            egui::Stroke::new(
                metrics.px(size::FOCUS_RING),
                crate::ThemeExt::theme(ui).border.focus,
            ),
            egui::StrokeKind::Inside,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_stay_inside_the_list_and_reach_a_last_line_that_is_not_full() {
        // Eight tiles, three across: 0 1 2 / 3 4 5 / 6 7.
        let go = |at, way| step(at, 7, 3, way);
        assert_eq!(go(1, Way::Up), 1);
        assert_eq!(go(4, Way::Up), 1);
        assert_eq!(go(4, Way::Down), 7);
        assert_eq!(go(5, Way::Down), 7, "no tile right below: the last one");
        assert_eq!(go(6, Way::Down), 6);
        assert_eq!(go(0, Way::Left), 0);
        assert_eq!(go(2, Way::Right), 3);
        assert_eq!(go(7, Way::Right), 7);
        // One column.
        assert_eq!(step(0, 2, 1, Way::Up), 0);
        assert_eq!(step(1, 2, 1, Way::Down), 2);
        assert_eq!(step(2, 2, 1, Way::Down), 2);
    }

    fn press(key: Key, modifiers: Modifiers) -> Vec<Event> {
        vec![Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }]
    }

    /// Five thousand rows in a list 400 high that draws only those in sight, a button beside
    /// each. Returns where the arrows went and the arrows left for the app.
    fn frame(ctx: &egui::Context, columns: usize, events: Vec<Event>) -> (Option<Moved>, usize) {
        let list = Id::unique("test-list");
        let total = 5_000;
        let mut moved = None;
        let mut left = 0;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(300.0, 400.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            take(ui.ctx());
            left = ui.input(|input| {
                input
                    .events
                    .iter()
                    .filter(|event| matches!(event, Event::Key { .. }))
                    .count()
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                let lines = total / columns;
                let size = egui::vec2(300.0, 20.0 * lines as f32);
                let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let rect = |index: usize| {
                    let at = egui::vec2(
                        100.0 * (index % columns) as f32,
                        20.0 * (index / columns) as f32,
                    );
                    Rect::from_min_size(area.min + at, egui::vec2(90.0, 20.0))
                };
                let id = |index: usize| Id::unique(("test-row", index));
                moved = super::moved(ui, list, total, columns, id);
                if let Some(moved) = moved {
                    reveal(ui, rect(moved.to));
                }
                let kept = at(ui.ctx(), list, total);
                for index in 0..total {
                    let seen = ui.clip_rect().intersects(rect(index));
                    if !seen && kept != Some(index) {
                        continue;
                    }
                    let response = ui.interact(rect(index), id(index), egui::Sense::click());
                    row(list, index, columns, &response);
                    let dots = Rect::from_min_size(rect(index).right_top(), egui::vec2(8.0, 20.0));
                    ui.interact(dots, id(index).with("dots"), egui::Sense::click());
                }
            });
        })
        .drop_without_applying_deltas();
        (moved, left)
    }

    fn click(ctx: &egui::Context, columns: usize, pos: egui::Pos2) {
        for pressed in [true, false] {
            let button = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(ctx, columns, vec![Event::PointerMoved(pos), button]);
        }
    }

    fn now(ctx: &egui::Context) -> Option<usize> {
        at(ctx, Id::unique("test-list"), 5_000)
    }

    #[test]
    fn a_held_arrow_goes_down_a_long_list_and_never_to_a_button() {
        let ctx = egui::Context::default();
        frame(&ctx, 1, Vec::new());
        // Nothing has the keyboard: the arrow is not the list's.
        assert_eq!(
            frame(&ctx, 1, press(Key::ArrowDown, Modifiers::NONE)).0,
            None
        );
        click(&ctx, 1, egui::pos2(20.0, 10.0));
        assert_eq!(now(&ctx), Some(0));
        for to in 1..200 {
            let (moved, left) = frame(&ctx, 1, press(Key::ArrowDown, Modifiers::NONE));
            assert_eq!(moved, Some(Moved { to, extend: false }));
            assert_eq!(left, 0);
        }
        let shift = frame(&ctx, 1, press(Key::ArrowUp, Modifiers::SHIFT)).0;
        assert_eq!(
            shift,
            Some(Moved {
                to: 198,
                extend: true
            })
        );
        frame(&ctx, 1, Vec::new());
        assert_eq!(now(&ctx), Some(198), "it is still there without a key");
        // Ctrl/Cmd and Alt with an arrow are other commands.
        for other in [Modifiers::COMMAND, Modifiers::ALT] {
            let (moved, left) = frame(&ctx, 1, press(Key::ArrowDown, other));
            assert_eq!((moved, left), (None, 1));
        }
        // Several repeats that came in one slow frame all count.
        let mut many = press(Key::ArrowUp, Modifiers::NONE);
        many.extend(press(Key::ArrowUp, Modifiers::NONE));
        assert_eq!(frame(&ctx, 1, many).0.map(|moved| moved.to), Some(196));
    }

    #[test]
    fn left_and_right_are_the_grids_only_after_the_keyboard_entered_it() {
        let ctx = egui::Context::default();
        frame(&ctx, 3, Vec::new());
        click(&ctx, 3, egui::pos2(20.0, 10.0));
        assert_eq!(now(&ctx), Some(0));
        let (moved, left) = frame(&ctx, 3, press(Key::ArrowRight, Modifiers::NONE));
        assert_eq!((moved, left), (None, 1), "after a click it is the app's");
        assert_eq!(now(&ctx), None, "and so is Enter, from then on");
        click(&ctx, 3, egui::pos2(20.0, 10.0));
        let go = |key| {
            frame(&ctx, 3, press(key, Modifiers::NONE))
                .0
                .map(|moved| moved.to)
        };
        assert_eq!(go(Key::ArrowDown), Some(3));
        assert_eq!(go(Key::ArrowRight), Some(4));
        assert_eq!(go(Key::ArrowLeft), Some(3));
        // A click gives them back.
        click(&ctx, 3, egui::pos2(120.0, 10.0));
        assert_eq!(now(&ctx), Some(1));
        assert_eq!(frame(&ctx, 3, press(Key::ArrowLeft, Modifiers::NONE)).1, 1);
        // So does Esc.
        click(&ctx, 3, egui::pos2(20.0, 10.0));
        assert_eq!(go(Key::ArrowDown), Some(3));
        frame(&ctx, 3, press(Key::Escape, Modifiers::NONE));
        assert_eq!(frame(&ctx, 3, press(Key::ArrowRight, Modifiers::NONE)).1, 1);
    }
}
