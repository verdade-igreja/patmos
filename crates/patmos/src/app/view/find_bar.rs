//! The small bar that finds a word in what is open: over the slides of a song, and over the text of
//! a song being written. It floats at the right, so nothing under it moves.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{Icon, Metrics, TextRole, ThemeExt, radius, size, space};

use crate::i18n::Tr;

const WIDTH: f32 = 380.0;
const COUNT_W: f32 = 56.0;

pub(super) struct Bar<'a> {
    pub id: egui::Id,
    pub query: &'a str,
    /// Take the keyboard now, with the text selected.
    pub focus: bool,
    /// Where the search is in what it found, from 0, and how many it found.
    pub place: Option<usize>,
    pub found: usize,
    /// Over the bottom of the rectangle, where the first lines of a text stay in sight.
    pub below: bool,
}

pub(super) struct Shown {
    pub rect: Rect,
    pub previous: Rect,
    pub next: Rect,
    pub typed: Option<String>,
    /// To the next one found (`true`) or the one before.
    pub step: Option<bool>,
    pub has_focus: bool,
}

/// The height of the bar.
pub(super) fn height(metrics: Metrics) -> f32 {
    metrics.px(size::CONTROL) + metrics.space(space::MD) * 2.0
}

/// The bar over the right of `rect`, at its top or its bottom.
pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    bar: Bar<'_>,
) -> Shown {
    let margin = metrics.space(space::LG);
    let pad = metrics.space(space::MD);
    let size = Vec2::new(
        metrics
            .px(WIDTH)
            .min((rect.width() - margin * 2.0).max(0.0)),
        height(metrics),
    );
    let at = Rect::from_min_size(
        Pos2::new(
            rect.right() - margin - size.x,
            if bar.below {
                rect.bottom() - margin - size.y
            } else {
                rect.top() + metrics.space(space::XS)
            },
        ),
        size,
    );
    egui::Area::new(bar.id)
        .order(egui::Order::Middle)
        .fixed_pos(at.min)
        .constrain(false)
        .show(ui.ctx(), |ui| {
            let (_, ground) = ui.allocate_exact_size(at.size(), Sense::click_and_drag());
            patmos_kit::not_a_control(&ground);
            let theme = ui.theme();
            let corner = CornerRadius::same(metrics.radius(radius::MD));
            ui.painter().add(
                patmos_kit::Elevation::Raised
                    .shadow(metrics)
                    .as_shape(at, corner),
            );
            ui.painter().rect(
                at,
                corner,
                theme.surface.card,
                Stroke::new(1.0, theme.border.control),
                StrokeKind::Inside,
            );
            fields(ui, at, at.shrink(pad), metrics, tr, bar)
        })
        .inner
}

fn fields(
    ui: &mut egui::Ui,
    rect: Rect,
    inner: Rect,
    metrics: Metrics,
    tr: &Tr,
    bar: Bar<'_>,
) -> Shown {
    let gap = metrics.space(space::XS);
    let button_w = metrics.px(size::CONTROL);
    let count_w = metrics.px(COUNT_W);
    let next = Rect::from_min_size(
        Pos2::new(inner.right() - button_w, inner.top()),
        Vec2::splat(button_w),
    );
    let previous = next.translate(Vec2::new(-(button_w + gap), 0.0));
    let count = Rect::from_min_size(
        Pos2::new(previous.left() - gap - count_w, inner.top()),
        Vec2::new(count_w, inner.height()),
    );
    let field = Rect::from_min_max(
        inner.min,
        Pos2::new((count.left() - gap).max(inner.left()), inner.bottom()),
    );
    let mut query = bar.query.to_owned();
    let hint = tr.t("find-in-lyrics");
    let (_, response) = patmos_kit::edit_raw(
        ui,
        metrics,
        field,
        patmos_kit::TextInput {
            text: &mut query,
            hint: &hint,
            enabled: true,
            on: false,
            width: field.width() / metrics.scale,
            password: false,
            number: false,
            focus: bar.focus,
            select_all: bar.focus,
            invalid: false,
        },
    );
    let mut step = None;
    let enter = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if enter {
        response.request_focus();
        step = Some(!ui.input(|input| input.modifiers.shift));
    }
    let has_focus = response.has_focus() || bar.focus || enter;
    let count_text = match bar.place {
        _ if bar.query.trim().is_empty() => String::new(),
        _ if bar.found == 0 => tr.t("song-search-none"),
        Some(place) => format!("{} / {}", place + 1, bar.found),
        None => bar.found.to_string(),
    };
    patmos_kit::paint_text(
        ui,
        count,
        &count_text,
        metrics.font(TextRole::Small),
        ui.theme().text.muted,
        Align2::CENTER_CENTER,
    );
    for (rect, icon, forward, key) in [
        (previous, Icon::ArrowUp, false, "song-search-prev"),
        (next, Icon::ArrowDown, true, "song-search-next"),
    ] {
        let mut child = patmos_kit::place(ui, rect, key);
        let pressed = patmos_kit::IconButton::new(icon, &tr.t(key))
            .variant(patmos_kit::Variant::Ghost)
            .enabled(bar.found > 0)
            .show(&mut child, metrics, key);
        if pressed.intent.is_some() {
            step = Some(forward);
        }
    }
    Shown {
        rect,
        previous,
        next,
        typed: response.changed().then_some(query),
        step,
        has_focus,
    }
}
