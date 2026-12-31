//! "Comparar": two lyrics side by side, the lines that differ marked, and "Usar esta" under
//! each.

use eframe::egui::{self, Align2, Rect, Vec2};
use patmos_kit::{Button, Cut, Metrics, TextRole, ThemeExt, Variant, Width, place, size, space};

use super::song_page::caption;
use crate::i18n::Tr;

const USE_W: f32 = 200.0;
const LINE_H: f32 = 24.0;
const BAR_W: f32 = 3.0;

/// One line of each side; `None` where that side has no line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub left: Option<String>,
    pub right: Option<String>,
    pub changed: bool,
}

pub(crate) struct State<'a> {
    pub song: &'a str,
    pub rows: &'a [Row],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    UsePatmos,
    UseEmet,
}

#[derive(Default)]
pub(crate) struct Out {
    pub intents: Vec<Intent>,
}

fn halves(rect: Rect, gap: f32) -> [Rect; 2] {
    let width = ((rect.width() - gap) * 0.5).max(0.0);
    [
        Rect::from_min_size(rect.min, Vec2::new(width, rect.height())),
        Rect::from_min_size(
            egui::pos2(rect.right() - width, rect.top()),
            Vec2::new(width, rect.height()),
        ),
    ]
}

pub(super) fn show(
    ui: &mut egui::Ui,
    parts: super::page::Parts,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::default();
    let gap = m.space(space::LG);
    let body = parts.body.shrink(m.space(space::LG));
    if body.width() <= 0.0 || body.height() <= 0.0 {
        return out;
    }
    let mut cut = Cut::new(body);
    let heads = halves(cut.top(m.px(size::CAPTION_H)), gap);
    caption(ui, heads[0], m, &tr.t("compare-patmos"));
    caption(ui, heads[1], m, &tr.t("compare-emet"));
    let _ = cut.top(m.space(space::XS));
    let changed = state.rows.iter().filter(|row| row.changed).count();
    let note = if changed == 0 {
        tr.t("compare-same")
    } else {
        tr.t_count("compare-changed", changed)
    };
    let theme = ui.theme();
    patmos_kit::paint_text(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        &note,
        m.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    let _ = cut.top(m.space(space::SM));
    let list = cut.rest();
    let line_h = m.px(LINE_H);
    let mut child = place(ui, list, "compare-lines");
    child.set_clip_rect(list);
    // The lyrics scroll together, so a line stays across from its pair.
    let _ = egui::ScrollArea::vertical()
        .id_salt("compare-scroll")
        .auto_shrink([false, false])
        .show_rows(&mut child, line_h, state.rows.len(), |ui, seen| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for row in &state.rows[seen] {
                let (area, _) =
                    ui.allocate_exact_size(Vec2::new(list.width(), line_h), egui::Sense::hover());
                let sides = halves(area, gap);
                for (rect, line) in sides.into_iter().zip([&row.left, &row.right]) {
                    // Only what differs is filled, with a bar at its left.
                    if row.changed {
                        ui.painter().rect_filled(rect, 0, theme.accent.bg);
                        let bar =
                            Rect::from_min_size(rect.min, Vec2::new(m.px(BAR_W), rect.height()));
                        ui.painter().rect_filled(bar, 0, theme.accent.base);
                    }
                    let Some(line) = line else {
                        continue;
                    };
                    let text = rect.shrink2(Vec2::new(m.space(space::SM), 0.0));
                    let font = if row.changed {
                        m.strong(TextRole::Body)
                    } else {
                        m.font(TextRole::Body)
                    };
                    let line = patmos_kit::ellipsize(ui, line, font.clone(), text.width());
                    patmos_kit::paint_text(
                        ui,
                        text,
                        &line,
                        font,
                        theme.text.primary,
                        Align2::LEFT_CENTER,
                    );
                }
            }
        });

    let foot = parts.foot.shrink2(Vec2::new(m.space(space::LG), 0.0));
    if foot.width() > 0.0 && foot.height() > 0.0 {
        let control = m.px(size::CONTROL);
        for (half, id, key, intent) in [
            (
                0,
                "compare-use-patmos",
                "compare-use-patmos",
                Intent::UsePatmos,
            ),
            (1, "compare-use-emet", "compare-use-emet", Intent::UseEmet),
        ] {
            let side = halves(foot, gap)[half];
            let rect = Rect::from_center_size(side.center(), Vec2::new(m.px(USE_W), control));
            let label = tr.t(key);
            let mut at = place(ui, rect, id);
            if Button::new(&label)
                .variant(Variant::Secondary)
                .width(Width::Fixed(USE_W))
                .show(&mut at, m, id)
                .intent
                .is_some()
            {
                out.intents.push(intent);
            }
        }
    }
    out
}

/// The whole page in `rect`, frame included: for the design screens.
#[cfg(feature = "design")]
pub(crate) fn design(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>) {
    let framed = super::page::frame(ui, rect, m, tr, super::page::Page::Compare, state.song);
    let _ = show(ui, framed.parts, m, tr, state);
}
