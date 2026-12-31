//! Sections that are in every roteiro ("fixed").
//!
//! A fixed section is stored once. Its header (`event_id` NULL, `kind` section) and its items
//! (`event_id` NULL, `fixed_id` = the header) belong to no run order. A run order holds it
//! through a row of `kind` fixed, which only keeps its place there. [`flat_ids`] puts the two
//! together into the list the operator sees, and [`store_flat`] takes that list apart again: a
//! row under a fixed header belongs to the section, so it is in every run order.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::sqlite;
use crate::{
    EventId, ItemId, Library, LibraryError, next_position, require_event, require_unlocked,
    validate_date,
};

/// One fixed section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedSection {
    pub id: ItemId,
    pub name: String,
}

/// The rows of a run order as the operator sees them: each fixed section's header and items
/// where the run order places it.
pub(crate) fn flat_ids(conn: &Connection, event: EventId) -> Result<Vec<i64>, LibraryError> {
    let mut stmt = conn
        .prepare_cached(
            "SELECT id, kind, fixed_id FROM items WHERE event_id = ?1
             ORDER BY position ASC, id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([event.0], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<i64>>(2)?,
            ))
        })
        .map_err(sqlite)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite)?;
    let mut ids = Vec::new();
    for (id, kind, fixed) in rows {
        match fixed {
            Some(section) if kind == "fixed" => {
                if is_fixed(conn, section)? {
                    ids.push(section);
                    ids.extend(members(conn, section)?);
                }
            }
            _ => ids.push(id),
        }
    }
    Ok(ids)
}

/// The items of a fixed section, in order.
fn members(conn: &Connection, section: i64) -> Result<Vec<i64>, LibraryError> {
    let mut stmt = conn
        .prepare_cached(
            "SELECT id FROM items WHERE event_id IS NULL AND fixed_id = ?1
             ORDER BY position ASC, id ASC",
        )
        .map_err(sqlite)?;
    stmt.query_map([section], |row| row.get(0))
        .map_err(sqlite)?
        .collect::<Result<_, _>>()
        .map_err(sqlite)
}

/// Whether `id` is the header of a fixed section.
fn is_fixed(conn: &Connection, id: i64) -> Result<bool, LibraryError> {
    conn.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM items
         WHERE id = ?1 AND event_id IS NULL AND kind = 'section')",
    )
    .and_then(|mut stmt| stmt.query_row([id], |row| row.get(0)))
    .map_err(sqlite)
}

fn is_header(conn: &Connection, id: i64) -> Result<bool, LibraryError> {
    conn.prepare_cached("SELECT EXISTS (SELECT 1 FROM items WHERE id = ?1 AND kind = 'section')")
        .and_then(|mut stmt| stmt.query_row([id], |row| row.get(0)))
        .map_err(sqlite)
}

/// Writes `ids`, the list the operator sees, as the run order of `event`. A row under a fixed
/// header goes into that section; a row taken out from under one becomes the run order's own.
pub(crate) fn store_flat(
    conn: &Connection,
    event: EventId,
    ids: &[i64],
) -> Result<(), LibraryError> {
    let mut owner = None;
    let mut position = 0i64;
    let mut member = 0i64;
    for &id in ids {
        let header = is_header(conn, id)?;
        if header && is_fixed(conn, id)? {
            owner = Some(id);
            member = 0;
            let changed = conn
                .execute(
                    "UPDATE items SET position = ?1
                     WHERE event_id = ?2 AND kind = 'fixed' AND fixed_id = ?3",
                    params![position, event.0, id],
                )
                .map_err(sqlite)?;
            if changed == 0 {
                conn.execute(
                    "INSERT INTO items (event_id, position, kind, fixed_id)
                     VALUES (?1, ?2, 'fixed', ?3)",
                    params![event.0, position, id],
                )
                .map_err(sqlite)?;
            }
            position += 1;
            continue;
        }
        if header {
            owner = None;
        }
        if let Some(section) = owner {
            conn.execute(
                "UPDATE items SET event_id = NULL, fixed_id = ?1, position = ?2 WHERE id = ?3",
                params![section, member, id],
            )
            .map_err(sqlite)?;
            member += 1;
        } else {
            conn.execute(
                "UPDATE items SET event_id = ?1, fixed_id = NULL, position = ?2 WHERE id = ?3",
                params![event.0, position, id],
            )
            .map_err(sqlite)?;
            position += 1;
        }
    }
    Ok(())
}

/// The fixed section each row of `order` falls under, `None` for headers and ordinary rows.
pub(crate) fn owners(
    conn: &Connection,
    order: &[i64],
) -> Result<HashMap<i64, Option<i64>>, LibraryError> {
    let mut owner = None;
    let mut found = HashMap::new();
    for &id in order {
        if is_header(conn, id)? {
            owner = is_fixed(conn, id)?.then_some(id);
            found.insert(id, None);
        } else {
            found.insert(id, owner);
        }
    }
    Ok(found)
}

/// `order` with every row back on its side of the fixed sections: a header that moved or left
/// neither takes rows out of a fixed section nor puts rows into one.
pub(crate) fn keep_fixed(
    conn: &Connection,
    before: &HashMap<i64, Option<i64>>,
    mut order: Vec<i64>,
) -> Result<Vec<i64>, LibraryError> {
    let now = owners(conn, &order)?;
    let changed: Vec<i64> = order
        .iter()
        .copied()
        .filter(|id| before.get(id).is_some_and(|was| *was != now[id]))
        .collect();
    if changed.is_empty() {
        return Ok(order);
    }
    order.retain(|id| !changed.contains(id));
    // The rows that had no fixed section go before the one that took them.
    for &id in changed.iter().filter(|id| before[id].is_none()) {
        let Some(section) = now[&id] else {
            continue;
        };
        let Some(mut at) = order.iter().position(|row| *row == section) else {
            continue;
        };
        // Before the fixed sections that stand right before it, too.
        while let Some(previous) = order[..at]
            .iter()
            .rposition(|row| is_header(conn, *row).unwrap_or(false))
        {
            if !is_fixed(conn, order[previous])? {
                break;
            }
            at = previous;
        }
        order.insert(at, id);
    }
    // The rows of a fixed section go back to its end.
    for &id in &changed {
        let Some(section) = before[&id] else {
            continue;
        };
        let Some(head) = order.iter().position(|row| *row == section) else {
            continue;
        };
        let mut at = head + 1;
        while at < order.len() && before.get(&order[at]) == Some(&Some(section)) {
            at += 1;
        }
        order.insert(at, id);
    }
    Ok(order)
}

/// Where the fixed sections that close `order` start: its length when it ends otherwise.
fn closing_start(conn: &Connection, order: &[i64]) -> Result<usize, LibraryError> {
    let mut start = order.len();
    for (index, &id) in order.iter().enumerate().rev() {
        if !is_header(conn, id)? {
            continue;
        }
        if !is_fixed(conn, id)? {
            break;
        }
        start = index;
    }
    Ok(start)
}

/// A row just appended to `event` must not land in a fixed section by falling at the end: it
/// goes before the fixed sections that close the run order.
pub(crate) fn settle_appended(
    conn: &Connection,
    event: EventId,
    id: i64,
) -> Result<(), LibraryError> {
    // The new row is the run order's own, so it follows the last section's items in the list.
    let mut order = flat_ids(conn, event)?;
    order.retain(|row| *row != id);
    let at = closing_start(conn, &order)?;
    order.insert(at, id);
    store_flat(conn, event, &order)
}

/// The list with `id` moved to `to`. A fixed section moves whole, and only to the edge of
/// another section; an ordinary header changes no fixed section.
pub(crate) fn moved(
    conn: &Connection,
    ids: &[i64],
    from: usize,
    to: usize,
) -> Result<Vec<i64>, LibraryError> {
    let id = ids[from];
    let before = owners(conn, ids)?;
    if !is_fixed(conn, id)? {
        let mut order = ids.to_vec();
        order.remove(from);
        order.insert(to.min(order.len()), id);
        return if is_header(conn, id)? {
            keep_fixed(conn, &before, order)
        } else {
            Ok(order)
        };
    }
    let end = from
        + 1
        + ids[from + 1..]
            .iter()
            .take_while(|row| before[row] == Some(id))
            .count();
    // `to` counts without the dragged row: the same spot in the whole list.
    let spot = if to > from { to + 1 } else { to };
    let mut edges = Vec::new();
    for (index, &row) in ids.iter().enumerate() {
        if row != id && is_header(conn, row)? {
            edges.push(index);
        }
    }
    edges.push(ids.len());
    let target = if spot > from {
        edges
            .iter()
            .copied()
            .find(|edge| *edge >= spot && *edge > end)
    } else {
        edges.iter().copied().rfind(|edge| *edge <= spot)
    };
    let Some(target) = target else {
        return Ok(ids.to_vec());
    };
    let block = &ids[from..end];
    let mut order: Vec<i64> = ids[..target]
        .iter()
        .copied()
        .filter(|row| !block.contains(row))
        .collect();
    order.extend_from_slice(block);
    order.extend(
        ids[target..]
            .iter()
            .copied()
            .filter(|row| !block.contains(row)),
    );
    Ok(order)
}

/// Takes `items` out of `event`. A fixed header leaves this run order only, whole, whatever
/// else of its section is listed. An item of a fixed section leaves every run order.
pub(crate) fn remove(
    conn: &Connection,
    event: EventId,
    items: &[ItemId],
) -> Result<(), LibraryError> {
    let order = flat_ids(conn, event)?;
    let before = owners(conn, &order)?;
    let mut here_only = HashSet::new();
    for item in items {
        if !before.contains_key(&item.0) {
            return Err(LibraryError::NotFound);
        }
        if is_fixed(conn, item.0)? {
            here_only.insert(item.0);
        }
    }
    let mut left = HashSet::new();
    for item in items {
        if before[&item.0].is_some_and(|section| here_only.contains(&section)) {
            left.insert(item.0);
            continue;
        }
        if here_only.contains(&item.0) {
            conn.execute(
                "DELETE FROM items WHERE event_id = ?1 AND kind = 'fixed' AND fixed_id = ?2",
                params![event.0, item.0],
            )
            .map_err(sqlite)?;
        } else {
            conn.execute("DELETE FROM items WHERE id = ?1", [item.0])
                .map_err(sqlite)?;
        }
        left.insert(item.0);
    }
    let rest: Vec<i64> = order
        .into_iter()
        .filter(|id| {
            !left.contains(id) && !before[id].is_some_and(|section| here_only.contains(&section))
        })
        .collect();
    let rest = keep_fixed(conn, &before, rest)?;
    store_flat(conn, event, &rest)
}

/// What makes two items show the same thing.
fn content(conn: &Connection, id: i64) -> Result<String, LibraryError> {
    conn.query_row(
        "SELECT quote(kind) || quote(song_id) || quote(version_id) || quote(media_id)
             || quote(deck_id) || quote(announcement_id)
         FROM items WHERE id = ?1",
        [id],
        |row| row.get(0),
    )
    .map_err(sqlite)
}

fn name_of(conn: &Connection, header: i64) -> Result<String, LibraryError> {
    conn.query_row(
        "SELECT section_name FROM items WHERE id = ?1",
        [header],
        |row| row.get(0),
    )
    .map_err(sqlite)
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The headers of `order` with their index and name.
fn headers(conn: &Connection, order: &[i64]) -> Result<Vec<(usize, i64, String)>, LibraryError> {
    let mut found = Vec::new();
    for (index, &id) in order.iter().enumerate() {
        if is_header(conn, id)? {
            found.push((index, id, name_of(conn, id)?));
        }
    }
    Ok(found)
}

/// Puts the fixed section in `event` where it is in `reference`: first, last, or beside the
/// sections it has there as neighbours. An ordinary section of the same name that holds nothing
/// the fixed one lacks is replaced by it.
fn place(
    conn: &Connection,
    event: EventId,
    section: i64,
    reference: Option<EventId>,
) -> Result<(), LibraryError> {
    let mut order = flat_ids(conn, event)?;
    if order.contains(&section) {
        return Ok(());
    }
    let name = name_of(conn, section)?;
    let here = headers(conn, &order)?;
    let held: Vec<String> = members(conn, section)?
        .into_iter()
        .map(|id| content(conn, id))
        .collect::<Result<_, _>>()?;
    let mut twin = None;
    for (at, id, other) in &here {
        if is_fixed(conn, *id)? || !same_name(&name, other) {
            continue;
        }
        let items: Vec<i64> = order[at + 1..]
            .iter()
            .copied()
            .take_while(|row| !is_header(conn, *row).unwrap_or(true))
            .collect();
        let mut nothing_new = true;
        for item in &items {
            nothing_new &= held.contains(&content(conn, *item)?);
        }
        if nothing_new {
            twin = Some((*at, *id, items));
            break;
        }
    }
    let at = if let Some((at, header, items)) = twin {
        for id in items.iter().copied().chain([header]) {
            conn.execute("DELETE FROM items WHERE id = ?1", [id])
                .map_err(sqlite)?;
            order.retain(|row| *row != id);
        }
        at
    } else {
        where_it_was(conn, &order, section, reference)?
    };
    order.insert(at, section);
    store_flat(conn, event, &order)
}

/// The index in `order` where the section goes: always before a header, or at the end.
fn where_it_was(
    conn: &Connection,
    order: &[i64],
    section: i64,
    reference: Option<EventId>,
) -> Result<usize, LibraryError> {
    let here = headers(conn, order)?;
    let first = here.first().map_or(order.len(), |(at, _, _)| *at);
    let Some(reference) = reference else {
        return Ok(order.len());
    };
    let there = headers(conn, &flat_ids(conn, reference)?)?;
    let Some(k) = there.iter().position(|(_, id, _)| *id == section) else {
        return Ok(order.len());
    };
    if k == 0 {
        return Ok(first);
    }
    if k + 1 == there.len() {
        return Ok(order.len());
    }
    let find = |id: i64, name: &str| {
        here.iter()
            .position(|(_, other, label)| *other == id || same_name(label, name))
    };
    for (_, id, name) in there[..k].iter().rev() {
        if let Some(found) = find(*id, name) {
            return Ok(here.get(found + 1).map_or(order.len(), |(at, _, _)| *at));
        }
    }
    for (_, id, name) in &there[k + 1..] {
        if let Some(found) = find(*id, name) {
            return Ok(here[found].0);
        }
    }
    Ok(order.len())
}

/// The newest run order other than `event` that holds the section.
fn last_holder(
    conn: &Connection,
    section: i64,
    event: EventId,
) -> Result<Option<EventId>, LibraryError> {
    conn.query_row(
        "SELECT events.id FROM items JOIN events ON events.id = items.event_id
         WHERE items.kind = 'fixed' AND items.fixed_id = ?1 AND events.id <> ?2
           AND events.deleted = 0
         ORDER BY events.id DESC LIMIT 1",
        params![section, event.0],
        |row| row.get(0).map(EventId),
    )
    .optional()
    .map_err(sqlite)
}

fn all_fixed(conn: &Connection) -> Result<Vec<FixedSection>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, section_name FROM items WHERE event_id IS NULL AND kind = 'section'
             ORDER BY id ASC",
        )
        .map_err(sqlite)?;
    stmt.query_map([], |row| {
        Ok(FixedSection {
            id: ItemId(row.get(0)?),
            name: row.get(1)?,
        })
    })
    .map_err(sqlite)?
    .collect::<Result<_, _>>()
    .map_err(sqlite)
}

/// Gives a new run order every fixed section, each where the last run order that holds it has
/// it.
pub(crate) fn add_all(conn: &Connection, event: EventId) -> Result<(), LibraryError> {
    let mut sections = Vec::new();
    for section in all_fixed(conn)? {
        let reference = last_holder(conn, section.id.0, event)?;
        let at = match reference {
            Some(reference) => flat_ids(conn, reference)?
                .iter()
                .position(|id| *id == section.id.0),
            None => None,
        };
        sections.push((at.unwrap_or(usize::MAX), section.id.0, reference));
    }
    sections.sort_by_key(|(at, id, _)| (*at, *id));
    for (_, section, reference) in sections {
        place(conn, event, section, reference)?;
    }
    Ok(())
}

fn require_fixed(conn: &Connection, section: ItemId) -> Result<(), LibraryError> {
    if is_fixed(conn, section.0)? {
        Ok(())
    } else {
        Err(LibraryError::NotFound)
    }
}

impl Library {
    /// The run order the operator has open. An edit of a fixed section's row is checked against
    /// its lock.
    pub fn set_open_run(&self, event: EventId) -> Result<(), LibraryError> {
        self.conn
            .execute_batch("DELETE FROM temp.open_run")
            .map_err(sqlite)?;
        self.conn
            .execute(
                "INSERT INTO temp.open_run (event_id) VALUES (?1)",
                [event.0],
            )
            .map_err(sqlite)?;
        Ok(())
    }

    /// Every fixed section, oldest first.
    pub fn fixed_sections(&self) -> Result<Vec<FixedSection>, LibraryError> {
        all_fixed(&self.conn)
    }

    /// The fixed sections `event` does not hold.
    pub fn missing_fixed(&self, event: EventId) -> Result<Vec<FixedSection>, LibraryError> {
        let held = flat_ids(&self.conn, event)?;
        let mut sections = all_fixed(&self.conn)?;
        sections.retain(|section| !held.contains(&section.id.0));
        Ok(sections)
    }

    /// Fixes a section of `event`, with the items under it, in every run order: this one, and
    /// those of `today` (`YYYY-MM-DD`) on that are not locked. Past ones stay as they were.
    pub fn fix_section(
        &mut self,
        event: EventId,
        section: ItemId,
        today: &str,
    ) -> Result<(), LibraryError> {
        validate_date(today)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_unlocked(&tx, event)?;
        let order = flat_ids(&tx, event)?;
        if !order.contains(&section.0) || !is_header(&tx, section.0)? {
            return Err(LibraryError::NotFound);
        }
        if !is_fixed(&tx, section.0)? {
            tx.execute(
                "UPDATE items SET event_id = NULL, position = 0 WHERE id = ?1",
                [section.0],
            )
            .map_err(sqlite)?;
            store_flat(&tx, event, &order)?;
            let others: Vec<i64> = {
                let mut stmt = tx
                    .prepare(
                        "SELECT id FROM events WHERE deleted = 0 AND locked = 0 AND id <> ?1
                           AND (date >= ?2 OR trim(name) = '')",
                    )
                    .map_err(sqlite)?;
                stmt.query_map(params![event.0, today], |row| row.get(0))
                    .map_err(sqlite)?
                    .collect::<Result<_, _>>()
                    .map_err(sqlite)?
            };
            for other in others {
                place(&tx, EventId(other), section.0, Some(event))?;
            }
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Makes a fixed section an ordinary one of `event`, and takes it out of the others.
    pub fn unfix_section(&mut self, event: EventId, section: ItemId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_unlocked(&tx, event)?;
        require_fixed(&tx, section)?;
        let mut order = flat_ids(&tx, event)?;
        if !order.contains(&section.0) {
            order.push(section.0);
            order.extend(members(&tx, section.0)?);
        }
        tx.execute(
            "DELETE FROM items WHERE kind = 'fixed' AND fixed_id = ?1",
            [section.0],
        )
        .map_err(sqlite)?;
        let position = next_position(&tx, event)?;
        tx.execute(
            "UPDATE items SET event_id = ?1, position = ?2 WHERE id = ?3",
            params![event.0, position, section.0],
        )
        .map_err(sqlite)?;
        store_flat(&tx, event, &order)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Removes a fixed section and its items from every run order, locked ones too. The songs,
    /// decks and media stay in the library. `event` is the open run order, which must not be
    /// locked.
    pub fn delete_fixed_section(
        &mut self,
        event: EventId,
        section: ItemId,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_unlocked(&tx, event)?;
        require_fixed(&tx, section)?;
        tx.execute(
            "DELETE FROM items WHERE id = ?1 OR fixed_id = ?1",
            [section.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Puts back a fixed section `event` does not hold.
    pub fn place_fixed_section(
        &mut self,
        event: EventId,
        section: ItemId,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        require_unlocked(&tx, event)?;
        require_fixed(&tx, section)?;
        let reference = last_holder(&tx, section.0, event)?;
        place(&tx, event, section.0, reference)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// The names (or, without one, the dates) of the locked run orders other than `except` that
    /// hold the fixed section.
    pub fn locked_holding(
        &self,
        section: ItemId,
        except: EventId,
    ) -> Result<Vec<String>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT CASE WHEN trim(events.name) = '' THEN events.date ELSE events.name END
                 FROM items JOIN events ON events.id = items.event_id
                 WHERE items.kind = 'fixed' AND items.fixed_id = ?1 AND events.id <> ?2
                   AND events.locked = 1 AND events.deleted = 0
                 ORDER BY events.date ASC, events.id ASC",
            )
            .map_err(sqlite)?;
        stmt.query_map(params![section.0, except.0], |row| row.get(0))
            .map_err(sqlite)?
            .collect::<Result<_, _>>()
            .map_err(sqlite)
    }
}

#[cfg(test)]
mod tests;
