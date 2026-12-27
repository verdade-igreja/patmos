//! Finding a word in the lyrics being written: Ctrl/Cmd+F on the song page and on Nova música.
//!
//! What is typed there is about what is on screen, not about the song, so it lives with the
//! context, as the focus and the scroll do, and is gone when the page is.

use eframe::egui::{self, Rect};
use patmos_kit::{Found, Metrics, space};

use super::find_bar;
use super::page::Page;
use crate::i18n::Tr;

#[derive(Clone)]
struct Find {
    page: Page,
    query: String,
    /// The one it is on.
    at: usize,
    focus: bool,
    reveal: bool,
    /// The pass it was last drawn in: a page that was left has no search when it opens again.
    drawn: u64,
}

fn id() -> egui::Id {
    egui::Id::unique("text-find")
}

fn load(ctx: &egui::Context, page: Page) -> Option<Find> {
    ctx.data(|data| data.get_temp::<Find>(id()))
        .filter(|find| find.page == page && ctx.cumulative_pass_nr() <= find.drawn + 2)
}

/// Opens the bar on `page`, or gives it the keyboard again with its text selected. Whether the
/// page has lyrics to find in.
pub(crate) fn open(ctx: &egui::Context, page: Option<Page>) -> bool {
    let Some(page @ (Page::Song | Page::NewSong)) = page else {
        return false;
    };
    let mut find = load(ctx, page).unwrap_or(Find {
        page,
        query: String::new(),
        at: 0,
        focus: false,
        reveal: false,
        drawn: 0,
    });
    find.focus = true;
    find.drawn = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| data.insert_temp(id(), find));
    true
}

/// Closes the bar of `page`. `false` when there was none.
pub(crate) fn close(ctx: &egui::Context, page: Option<Page>) -> bool {
    let open = page.is_some_and(|page| load(ctx, page).is_some());
    ctx.data_mut(|data| data.remove::<Find>(id()));
    open
}

/// The song page with `query` in its search, for the design screens.
#[cfg(feature = "design")]
pub(crate) fn design(ctx: &egui::Context, query: &str) {
    let drawn = ctx.cumulative_pass_nr();
    let find = Find {
        page: Page::Song,
        query: query.to_owned(),
        at: 1,
        focus: false,
        reveal: false,
        drawn,
    };
    ctx.data_mut(|data| data.insert_temp(id(), find));
}

/// The bar over `area`, when it is open, and the text drawn by `draw` with what it found.
pub(super) fn show<R>(
    ui: &mut egui::Ui,
    page: Page,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    text: &str,
    draw: impl FnOnce(&mut egui::Ui, Found<'_>) -> R,
) -> R {
    let Some(mut find) = load(ui.ctx(), page) else {
        return draw(ui, Found::default());
    };
    let found = patmos_library::find_in(text, &find.query);
    let last = found.len().saturating_sub(1);
    find.at = find.at.min(last);
    let drawn = draw(
        ui,
        Found {
            ranges: &found,
            current: (!found.is_empty()).then_some(find.at),
            reveal: std::mem::take(&mut find.reveal),
            room_below: find_bar::height(metrics) + 2.0 * metrics.space(space::LG),
        },
    );
    let shown = find_bar::show(
        ui,
        area,
        metrics,
        tr,
        find_bar::Bar {
            id: egui::Id::unique("text-find-bar"),
            query: &find.query,
            focus: std::mem::take(&mut find.focus),
            place: Some(find.at),
            found: found.len(),
            below: true,
        },
    );
    if let Some(typed) = shown.typed {
        find.query = typed;
        find.at = 0;
        find.reveal = true;
    } else if let Some(forward) = shown.step.filter(|_| !found.is_empty()) {
        find.at = match (forward, find.at) {
            (true, at) if at == last => 0,
            (true, at) => at + 1,
            (false, 0) => last,
            (false, at) => at - 1,
        };
        find.reveal = true;
    }
    if find.reveal {
        ui.ctx().request_repaint();
    }
    find.drawn = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|data| data.insert_temp(id(), find));
    drawn
}
