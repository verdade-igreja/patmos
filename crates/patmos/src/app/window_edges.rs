//! Resize edges for a window without a system frame (Windows, Linux).
//!
//! Eight thin strips along the window's border, on top of everything. A press on one starts the
//! system's own resize, so snapping and the platform's cursor rules still apply. Off while the
//! window is maximised or fullscreen, where there is nothing to resize.

use eframe::egui::{self, CursorIcon, Id, Rect, ResizeDirection, Sense, Vec2, ViewportCommand};

/// Width of the grab strip, in points.
const EDGE: f32 = 6.0;
/// Corners are a little bigger than the edges: easier to hit.
const CORNER: f32 = 12.0;

pub(super) fn show(ctx: &egui::Context) {
    let (maximised, fullscreen, screen) = ctx.input(|input| {
        let viewport = input.viewport();
        (
            viewport.maximized.unwrap_or(false),
            viewport.fullscreen.unwrap_or(false),
            input.content_rect(),
        )
    });
    if maximised || fullscreen {
        return;
    }
    for (index, (rect, direction, cursor)) in strips(screen).into_iter().enumerate() {
        let response = egui::Area::new(Id::unique(("window-edge", index)))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .constrain(false)
            .sense(Sense::hover())
            .show(ctx, |ui| {
                let response = ui.allocate_rect(rect, Sense::click_and_drag());
                patmos_kit::not_a_control(&response);
                response
            })
            .inner;
        if response.hovered() || response.dragged() {
            ctx.set_cursor_icon(cursor);
        }
        if response.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

/// The eight strips, corners last so they win where they overlap the edges.
fn strips(screen: Rect) -> [(Rect, ResizeDirection, CursorIcon); 8] {
    let (w, h) = (screen.width(), screen.height());
    let at = |x: f32, y: f32, width: f32, height: f32| {
        Rect::from_min_size(screen.min + Vec2::new(x, y), Vec2::new(width, height))
    };
    [
        (
            at(CORNER, 0.0, w - 2.0 * CORNER, EDGE),
            ResizeDirection::North,
            CursorIcon::ResizeNorth,
        ),
        (
            at(CORNER, h - EDGE, w - 2.0 * CORNER, EDGE),
            ResizeDirection::South,
            CursorIcon::ResizeSouth,
        ),
        (
            at(0.0, CORNER, EDGE, h - 2.0 * CORNER),
            ResizeDirection::West,
            CursorIcon::ResizeWest,
        ),
        (
            at(w - EDGE, CORNER, EDGE, h - 2.0 * CORNER),
            ResizeDirection::East,
            CursorIcon::ResizeEast,
        ),
        (
            at(0.0, 0.0, CORNER, CORNER),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNorthWest,
        ),
        (
            at(w - CORNER, 0.0, CORNER, CORNER),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNorthEast,
        ),
        (
            at(0.0, h - CORNER, CORNER, CORNER),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeSouthWest,
        ),
        (
            at(w - CORNER, h - CORNER, CORNER, CORNER),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeSouthEast,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strips_stay_inside_the_window_and_leave_its_middle_alone() {
        let screen = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(960.0, 510.0));
        for (rect, _, _) in strips(screen) {
            assert!(screen.contains_rect(rect), "{rect:?} leaves the window");
            assert!(!rect.contains(screen.center()));
        }
    }
}
