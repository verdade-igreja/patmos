//! The rectangle a drop paints: the slot the item will land in.
//!
//! Hit-testing stays with the caller. This only measures the highlight.

use eframe::egui::{Pos2, Rect, Vec2};

/// The painted highlight for one landing.
pub(crate) enum Slot {
    /// The new item row appended to a section. `last_item` is absent when the section is empty
    /// or folded, and the row then sits under the header. `below` is the next header. When that
    /// header starts one gap under this section, the free space is only that gap, so the
    /// highlight is an insertion line there, indented like an item. The rows stay where they are.
    SectionAppend {
        header: Rect,
        last_item: Option<Rect>,
        /// The next section header, when this section is not the last.
        below: Option<Rect>,
        indent: f32,
        row_h: f32,
        gap: f32,
        /// The list viewport. The slot is cut to it.
        list: Rect,
    },
    /// The insertion line when the list has no ordinary section. A special header wins: the line
    /// sits in the gap above it. Otherwise the line sits under `after`, or at `origin` when the
    /// list is empty.
    Root {
        before: Option<Rect>,
        after: Option<Rect>,
        origin: Pos2,
        width: f32,
        gap: f32,
        list: Rect,
    },
    /// The card `card_rects` would give at index `count` (one past the cards already placed).
    DeckCard {
        origin: Pos2,
        columns: usize,
        card: Vec2,
        gap: f32,
        count: usize,
    },
    /// The tile one past the fundos already in the grid.
    FundosTile {
        origin: Pos2,
        columns: usize,
        tile: Vec2,
        gap: f32,
        count: usize,
    },
    /// The insertion line under a section header, indented to the item rows.
    IntoHeader { header: Rect, indent: f32, gap: f32 },
}

/// The cell after `count` items, in a grid of `columns` that steps by `size` plus `gap`.
fn next_cell(origin: Pos2, columns: usize, size: Vec2, gap: f32, count: usize) -> Rect {
    let columns = columns.max(1);
    let x = origin.x + (count % columns) as f32 * (size.x + gap);
    let y = origin.y + (count / columns) as f32 * (size.y + gap);
    Rect::from_min_size(Pos2::new(x, y), size)
}

fn clip_to(rect: Rect, bounds: Rect) -> Rect {
    let hit = rect.intersect(bounds);
    if hit.width() > 0.0 && hit.height() > 0.0 {
        hit
    } else {
        Rect::from_min_size(Pos2::ZERO, Vec2::ZERO)
    }
}

/// The highlight rectangle for `slot`.
pub(crate) fn landing_rect(slot: Slot) -> Rect {
    match slot {
        Slot::SectionAppend {
            header,
            last_item,
            below,
            indent,
            row_h,
            gap,
            list,
        } => {
            let (x, anchor_bottom, width) = match last_item {
                Some(item) => (item.left(), item.bottom(), item.width()),
                None => (
                    header.left() + indent,
                    header.bottom(),
                    (header.width() - indent).max(0.0),
                ),
            };
            let row =
                Rect::from_min_size(Pos2::new(x, anchor_bottom + gap), Vec2::new(width, row_h));
            // A full row would run through the next header. The gap above that header is the
            // landing line, and it keeps a height even when the header starts on the gap.
            let drawn = match below {
                Some(next) if next.top() < row.bottom() => {
                    let between = next.top() - anchor_bottom;
                    let h = if between > 0.0 { between } else { gap.max(1.0) };
                    Rect::from_min_size(Pos2::new(x, next.top() - h), Vec2::new(width, h))
                }
                _ => row,
            };
            clip_to(drawn, list)
        }
        Slot::Root {
            before,
            after,
            origin,
            width,
            gap,
            list,
        } => {
            let line = if let Some(header) = before {
                Rect::from_min_size(
                    Pos2::new(header.left(), header.top() - gap),
                    Vec2::new(header.width(), gap),
                )
            } else if let Some(row) = after {
                Rect::from_min_size(
                    Pos2::new(row.left(), row.bottom()),
                    Vec2::new(row.width(), gap),
                )
            } else {
                Rect::from_min_size(origin, Vec2::new(width, gap))
            };
            clip_to(line, list)
        }
        Slot::DeckCard {
            origin,
            columns,
            card,
            gap,
            count,
        } => next_cell(origin, columns, card, gap, count),
        Slot::FundosTile {
            origin,
            columns,
            tile,
            gap,
            count,
        } => next_cell(origin, columns, tile, gap, count),
        Slot::IntoHeader {
            header,
            indent,
            gap,
        } => {
            let y = header.bottom() + gap * 0.5;
            let left = (header.left() + indent).min(header.right());
            Rect::from_min_max(Pos2::new(left, y), Pos2::new(header.right(), y))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_drop_lands_on_the_row_after_its_last_item() {
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 28.0));
        let last = Rect::from_min_size(Pos2::new(24.0, 51.0), Vec2::new(186.0, 32.0));
        let list = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let slot = landing_rect(Slot::SectionAppend {
            header,
            last_item: Some(last),
            below: None,
            indent: 14.0,
            row_h: 32.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            slot,
            Rect::from_min_size(Pos2::new(24.0, 86.0), Vec2::new(186.0, 32.0))
        );
    }

    #[test]
    fn an_empty_or_folded_section_lands_on_the_row_under_its_header() {
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 28.0));
        let list = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let slot = landing_rect(Slot::SectionAppend {
            header,
            last_item: None,
            below: None,
            indent: 14.0,
            row_h: 32.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            slot,
            Rect::from_min_size(Pos2::new(24.0, 51.0), Vec2::new(186.0, 32.0))
        );
    }

    #[test]
    fn the_section_slot_is_clipped_to_the_list() {
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 28.0));
        let last = Rect::from_min_size(Pos2::new(24.0, 48.0), Vec2::new(186.0, 32.0));
        let list = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 100.0));
        let slot = landing_rect(Slot::SectionAppend {
            header,
            last_item: Some(last),
            below: None,
            indent: 14.0,
            row_h: 32.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            slot,
            Rect::from_min_max(Pos2::new(24.0, 83.0), Pos2::new(210.0, 100.0))
        );
    }

    #[test]
    fn a_packed_section_paints_an_insertion_line_in_the_gap() {
        let list = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 28.0));
        let last = Rect::from_min_size(Pos2::new(24.0, 51.0), Vec2::new(186.0, 32.0));
        // The next header starts one gap (3) under the last item: 83 + 3 = 86.
        let next = Rect::from_min_size(Pos2::new(10.0, 86.0), Vec2::new(200.0, 28.0));
        let open = landing_rect(Slot::SectionAppend {
            header,
            last_item: Some(last),
            below: Some(next),
            indent: 14.0,
            row_h: 32.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            open,
            Rect::from_min_size(Pos2::new(24.0, 83.0), Vec2::new(186.0, 3.0))
        );

        // Folded: nothing shows under the header, and the next header is one gap below it.
        let folded_next = Rect::from_min_size(Pos2::new(10.0, 51.0), Vec2::new(200.0, 28.0));
        let folded = landing_rect(Slot::SectionAppend {
            header,
            last_item: None,
            below: Some(folded_next),
            indent: 14.0,
            row_h: 32.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            folded,
            Rect::from_min_size(Pos2::new(24.0, 48.0), Vec2::new(186.0, 3.0))
        );
    }

    #[test]
    fn the_root_slot_is_the_insertion_line() {
        let list = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let header = Rect::from_min_size(Pos2::new(10.0, 40.0), Vec2::new(200.0, 28.0));
        let below = Rect::from_min_size(Pos2::new(10.0, 80.0), Vec2::new(180.0, 32.0));
        let before_header = landing_rect(Slot::Root {
            before: Some(header),
            after: Some(below),
            origin: Pos2::new(10.0, 20.0),
            width: 180.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            before_header,
            Rect::from_min_size(Pos2::new(10.0, 37.0), Vec2::new(200.0, 3.0))
        );

        let empty = landing_rect(Slot::Root {
            before: None,
            after: None,
            origin: Pos2::new(10.0, 20.0),
            width: 180.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            empty,
            Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(180.0, 3.0))
        );

        let after_loose = landing_rect(Slot::Root {
            before: None,
            after: Some(below),
            origin: Pos2::new(10.0, 20.0),
            width: 180.0,
            gap: 3.0,
            list,
        });
        assert_eq!(
            after_loose,
            Rect::from_min_size(Pos2::new(10.0, 112.0), Vec2::new(180.0, 3.0))
        );
    }

    #[test]
    fn the_next_deck_card_is_the_slot_after_the_last() {
        let slot = landing_rect(Slot::DeckCard {
            origin: Pos2::new(10.0, 20.0),
            columns: 3,
            card: Vec2::new(100.0, 70.0),
            gap: 6.0,
            count: 7,
        });
        assert_eq!(
            slot,
            Rect::from_min_size(Pos2::new(116.0, 172.0), Vec2::new(100.0, 70.0))
        );
    }

    #[test]
    fn the_next_fundos_tile_is_the_slot_after_the_last() {
        let slot = landing_rect(Slot::FundosTile {
            origin: Pos2::new(8.0, 100.0),
            columns: 2,
            tile: Vec2::new(120.0, 90.0),
            gap: 4.0,
            count: 3,
        });
        assert_eq!(
            slot,
            Rect::from_min_size(Pos2::new(132.0, 194.0), Vec2::new(120.0, 90.0))
        );
    }

    #[test]
    fn a_row_dragged_into_a_header_lands_on_the_line_under_it() {
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 28.0));
        let line = landing_rect(Slot::IntoHeader {
            header,
            indent: 14.0,
            gap: 3.0,
        });
        assert_eq!(
            line,
            Rect::from_min_max(Pos2::new(24.0, 49.5), Pos2::new(210.0, 49.5))
        );
    }
}
