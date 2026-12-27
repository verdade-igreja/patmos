//! The song's sections over the slide grid, with the number key that jumps to each (15-ux/11).
//!
//! A click does what the key does. The row keeps its height with one section or none, so the
//! grid under it never moves.

use eframe::egui::{self, Pos2, Rect, Vec2};
use patmos_kit::{Metrics, Size, Width, size, space};

use super::song::{Intent, Out};

/// The row's height, at scale 1.
pub(crate) const SECTIONS_H: f32 = 40.0;
/// Sections with a number key.
const KEYS: usize = 9;
/// Narrower than this a button says nothing, so the ones after it are left out.
const MIN_W: f32 = 48.0;

/// One section with slides of the open song.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionKey {
    /// Its place in the song, which is also its number key, less one.
    pub section: usize,
    pub name: String,
    /// The section on air.
    pub current: bool,
}

/// The widths that fit `room` with `gap` between them: each its own, and when they do not fit the
/// widest ones are cut first, to one common width.
pub(crate) fn widths(own: &[f32], room: f32, gap: f32) -> Vec<f32> {
    let gaps = gap * own.len().saturating_sub(1) as f32;
    let room = (room - gaps).max(0.0);
    if own.iter().sum::<f32>() <= room {
        return own.to_vec();
    }
    let mut sorted = own.to_vec();
    sorted.sort_by(f32::total_cmp);
    let mut left = room;
    let mut limit = 0.0;
    for (index, width) in sorted.iter().enumerate() {
        limit = left / (sorted.len() - index) as f32;
        if *width > limit {
            break;
        }
        left -= width;
    }
    own.iter().map(|width| width.min(limit)).collect()
}

pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    keys: &[SectionKey],
    out: &mut Out,
) {
    if keys.len() < 2 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let height = metrics.px(size::CONTROL_SM);
    let row = Rect::from_min_size(
        Pos2::new(
            rect.left() + metrics.space(space::LG),
            rect.center().y - height * 0.5,
        ),
        Vec2::new(
            (rect.width() - metrics.space(space::LG) * 2.0).max(0.0),
            height,
        ),
    );
    let gap = metrics.space(space::SM);
    let numbers: Vec<Option<String>> = keys
        .iter()
        .map(|key| (key.section < KEYS).then(|| (key.section + 1).to_string()))
        .collect();
    let button = |index: usize| {
        let key: &SectionKey = &keys[index];
        let button = patmos_kit::Button::new(&key.name)
            .size(Size::Sm)
            .on(key.current)
            .warm(key.current);
        match &numbers[index] {
            Some(number) => button.key_first(number),
            None => button,
        }
    };
    let own: Vec<f32> = (0..keys.len())
        .map(|index| button(index).fit_width(ui, metrics))
        .collect();
    // With many sections the row keeps the first ones that can still be read.
    let most = ((row.width() + gap) / (metrics.px(MIN_W) + gap)).floor() as usize;
    let shown = own.len().min(most);
    let mut left = row.left();
    for (index, width) in widths(&own[..shown], row.width(), gap)
        .into_iter()
        .enumerate()
    {
        let at = Rect::from_min_size(Pos2::new(left, row.top()), Vec2::new(width, height));
        let mut child = patmos_kit::place(ui, at, ("song-section", index));
        let pressed = button(index)
            .width(Width::Fixed(width / metrics.scale))
            .show(&mut child, metrics, "key");
        out.places.sections.push(at);
        if pressed.intent.is_some() {
            out.intents.push(Intent::Section(keys[index].section));
        }
        left = at.right() + gap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_widest_names_are_cut_first() {
        assert_eq!(widths(&[50.0, 60.0], 200.0, 10.0), vec![50.0, 60.0]);
        assert_eq!(
            widths(&[50.0, 200.0, 100.0], 270.0, 10.0),
            vec![50.0, 100.0, 100.0]
        );
        assert_eq!(widths(&[90.0, 90.0], 110.0, 10.0), vec![50.0, 50.0]);
        assert!(widths(&[], 100.0, 10.0).is_empty());
    }
}
