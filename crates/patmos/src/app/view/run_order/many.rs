//! Several rows of the run order at once: what moving them does to the order of the whole list.
//!
//! The order is always the whole list's ids, so one write puts every row in its place and one
//! undo takes it back.

use super::{DropAt, Kind, Row, step_visible};

/// Every row of `chosen` one step up or down, as Subir and Descer move one. A row stops at an
/// end of the list and against a chosen row that stopped. `None` when nothing moves.
pub(crate) fn stepped(ids: &[i64], visible: &[bool], chosen: &[i64], up: bool) -> Option<Vec<i64>> {
    let mut rows: Vec<(i64, bool)> = ids.iter().copied().zip(visible.iter().copied()).collect();
    let mut order: Vec<i64> = ids
        .iter()
        .copied()
        .filter(|id| chosen.contains(id))
        .collect();
    // The row in front goes first, so it is out of the way of the next one.
    if !up {
        order.reverse();
    }
    for id in order {
        let shown: Vec<bool> = rows.iter().map(|(_, shown)| *shown).collect();
        let Some(from) = rows.iter().position(|(row, _)| *row == id) else {
            continue;
        };
        let Some(to) = step_visible(&shown, from, up) else {
            continue;
        };
        if chosen.contains(&rows[to].0) {
            continue;
        }
        let row = rows.remove(from);
        rows.insert(to, row);
    }
    let moved: Vec<i64> = rows.into_iter().map(|(id, _)| id).collect();
    (moved != ids).then_some(moved)
}

/// `chosen`, with the items of every fixed section among them: a fixed section moves whole.
pub(crate) fn whole(rows: &[Row<'_>], chosen: &[i64]) -> Vec<i64> {
    let mut whole = chosen.to_vec();
    let mut taking = false;
    for row in rows {
        if row.kind == Kind::Section {
            taking = row.fixed && chosen.contains(&row.id);
        } else if taking && !whole.contains(&row.id) {
            whole.push(row.id);
        }
    }
    whole
}

/// The rows of `chosen` together where one of them was dropped, in the order they had. `None`
/// when nothing moves. With a header among them a drop on a header goes before it, as for one.
pub(crate) fn dropped(
    ids: &[i64],
    sections: &[bool],
    chosen: &[i64],
    at: DropAt,
) -> Option<Vec<i64>> {
    let has_header = ids
        .iter()
        .zip(sections)
        .any(|(id, section)| *section && chosen.contains(id));
    let target = match at {
        DropAt::End => ids.len(),
        DropAt::Before(index) => index,
        DropAt::Into(index) if has_header => index,
        DropAt::Into(index) => index + 1,
    };
    let split = target.min(ids.len());
    let stays = |id: &&i64| !chosen.contains(id);
    let mut order: Vec<i64> = ids[..split].iter().filter(stays).copied().collect();
    order.extend(ids.iter().filter(|id| chosen.contains(id)));
    order.extend(ids[split..].iter().filter(stays));
    (order != ids).then_some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOWN: [bool; 5] = [true; 5];

    #[test]
    fn rows_apart_each_take_a_step_and_stop_at_the_ends() {
        let ids = [1, 2, 3, 4, 5];
        assert_eq!(
            stepped(&ids, &SHOWN, &[2, 5], true),
            Some(vec![2, 1, 3, 5, 4])
        );
        assert_eq!(
            stepped(&ids, &SHOWN, &[1, 2, 4], true),
            Some(vec![1, 2, 4, 3, 5]),
            "the first two are at the top already"
        );
        assert_eq!(stepped(&ids, &SHOWN, &[1, 2], true), None);
        assert_eq!(
            stepped(&ids, &SHOWN, &[2, 3], false),
            Some(vec![1, 4, 2, 3, 5])
        );
        assert_eq!(stepped(&ids, &SHOWN, &[4, 5], false), None);
    }

    #[test]
    fn a_step_goes_past_the_rows_a_fold_hides() {
        // 2 is a folded header with 3 and 4 under it.
        let shown = [true, true, false, false, true, true];
        assert_eq!(
            stepped(&[1, 2, 3, 4, 5, 6], &shown, &[5, 6], true),
            Some(vec![1, 5, 6, 2, 3, 4])
        );
    }

    #[test]
    fn dropped_rows_land_together_in_the_order_they_had() {
        let ids = [10, 1, 2, 20, 3];
        let sections = [true, false, false, true, false];
        let drop = |chosen: &[i64], at| dropped(&ids, &sections, chosen, at);
        assert_eq!(
            drop(&[3, 1], DropAt::Before(2)),
            Some(vec![10, 1, 3, 2, 20])
        );
        assert_eq!(
            drop(&[1, 2], DropAt::Into(3)),
            Some(vec![10, 20, 1, 2, 3]),
            "first inside the section"
        );
        assert_eq!(
            drop(&[20, 3], DropAt::Into(0)),
            Some(vec![20, 3, 10, 1, 2]),
            "sections do not nest"
        );
        assert_eq!(drop(&[1, 10], DropAt::End), Some(vec![2, 20, 3, 10, 1]));
        assert_eq!(drop(&[1, 2], DropAt::Before(1)), None);
        assert_eq!(drop(&[1, 2], DropAt::Before(3)), None);
    }
}
