//! A line of words that narrows what is shown: the one shown has a soft plate under it. For words
//! too different in length for [`super::segmented`]. No line and no count.
//!
//! Every word keeps its place: the choice and a dim word change only colours.

use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Vec2};

use super::ThemeExt;
use super::draw::{self, ClickKind};
use super::tokens::{self, TextRole, radius, size, space};
use super::{Metrics, Response};

/// Above this width, at scale 1, the words have more room around them.
const WIDE: f32 = 640.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindsIntent {
    Choose(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Kinds<'a> {
    pub labels: &'a [&'a str],
    pub selected: usize,
    /// The words that have nothing to show, drawn dim; they can still be chosen. Missing entries
    /// are not dim.
    pub empty: &'a [bool],
    /// The width there is for the line, at scale 1.
    pub width: f32,
}

/// The line, and the rectangle of each word.
/// How much of a line `width` wide the words take. More than `width` means the last is cut.
pub fn kinds_width(ui: &egui::Ui, metrics: Metrics, labels: &[&str], width: f32) -> f32 {
    let font = tokens::regular(metrics.px(TextRole::Body.size()));
    let pad = metrics.px(if width > WIDE { space::LG } else { space::MD });
    let words: f32 = labels
        .iter()
        .map(|label| {
            let word = ui.painter().layout_no_wrap(
                (*label).to_owned(),
                font.clone(),
                ui.theme().text.primary,
            );
            word.size().x + pad * 2.0
        })
        .sum();
    words + metrics.px(space::XXS) * labels.len().saturating_sub(1) as f32
}

pub fn kinds(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    control: Kinds<'_>,
) -> (Response<KindsIntent>, Vec<Rect>) {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(control.width), metrics.px(size::CONTROL));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let font = tokens::regular(metrics.px(TextRole::Body.size()));
        let pad = metrics.px(if control.width > WIDE {
            space::LG
        } else {
            space::MD
        });
        let theme = ui.theme();
        let mut left = rect.left();
        let mut intent = None;
        let mut places = Vec::with_capacity(control.labels.len());
        for (index, label) in control.labels.iter().enumerate() {
            let wide = ui
                .painter()
                .layout_no_wrap((*label).to_owned(), font.clone(), theme.text.primary)
                .size()
                .x;
            let at = Rect::from_min_size(
                Pos2::new(left, rect.top()),
                Vec2::new(wide + pad * 2.0, rect.height()),
            );
            left = at.right() + metrics.px(space::XXS);
            places.push(at);
            let state = draw::interact_as(
                ui,
                at,
                ui.scope_id().with(index),
                true,
                label,
                egui::Sense::click(),
                egui::Role::Button,
            );
            let on = index == control.selected;
            ui.ctx()
                .accesskit_node_builder(state.response.id, |node| node.set_selected(on));
            if on {
                ui.painter()
                    .rect_filled(at, metrics.radius(radius::MD), theme.surface.control);
            }
            let ink = if on || state.response.hovered() {
                theme.text.primary
            } else if control.empty.get(index) == Some(&true) {
                theme.text.disabled
            } else {
                theme.text.soft
            };
            draw::paint_text(ui, at, label, font.clone(), ink, Align2::CENTER_CENTER);
            draw::focus_ring(ui, metrics, at, metrics.radius(radius::MD), &state);
            if !matches!(state.click(), ClickKind::None) {
                intent = Some(KindsIntent::Choose(index));
            }
        }
        (Response { rect, intent }, places)
    })
}
