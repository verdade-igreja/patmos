//! A snapshot of one run order, for undo. Not stored on disk.

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::sqlite;
use crate::{EventCheck, EventId, Library, LibraryError};

/// One run order as stored: every item column, deck images, item timings and the checklist,
/// with the rows of the fixed sections. A capture for a change of which run orders hold them
/// also has those other run orders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunCapture {
    items: Vec<CapturedItem>,
    fixed: Vec<CapturedItem>,
    others: Vec<(i64, Vec<CapturedItem>)>,
    checks: Vec<EventCheck>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CapturedItem {
    id: i64,
    fixed_id: Option<i64>,
    position: i64,
    kind: String,
    song_id: Option<i64>,
    media_id: Option<i64>,
    video_end: String,
    arrangement: Option<String>,
    background_media: Option<i64>,
    template_id: Option<i64>,
    deck_name: Option<String>,
    deck_interval_ms: Option<i64>,
    deck_loop: i64,
    deck_id: Option<i64>,
    version_id: Option<i64>,
    section_name: Option<String>,
    section_auto: Option<String>,
    announcement_id: Option<i64>,
    section_special: i64,
    video_volume: i64,
    timing: Option<(i64, String)>,
}

impl RunCapture {
    /// Whether this snapshot still has `item` after rows whose song, media, announcement or
    /// deck is gone are left out. Used to refuse an undo that would take the live item out.
    pub fn keeps(&self, library: &Library, item: crate::ItemId) -> Result<bool, LibraryError> {
        for row in &self.items {
            if row.id == item.0 && row_kept(&library.conn, row)? {
                return Ok(true);
            }
        }
        for row in &self.fixed {
            let section = row.fixed_id.unwrap_or(row.id);
            let placed = self
                .items
                .iter()
                .any(|place| place.kind == "fixed" && place.fixed_id == Some(section));
            if row.id == item.0 && placed && row_kept(&library.conn, row)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The rows of one fixed section, header first.
    fn section(&self, header: i64) -> Vec<&CapturedItem> {
        self.fixed
            .iter()
            .filter(|row| row.id == header || row.fixed_id == Some(header))
            .collect()
    }
}

impl Library {
    /// The open run order as it is stored now.
    pub fn capture_run(&self, event: EventId) -> Result<RunCapture, LibraryError> {
        self.event(event)?;
        let items = capture_items(&self.conn, Some(event.0))?;
        let fixed = capture_items(&self.conn, None)?;
        let checks = self.event_checks(event)?;
        Ok(RunCapture {
            items,
            fixed,
            others: Vec::new(),
            checks,
        })
    }

    /// [`Library::capture_run`] with every other run order, for a change that reaches them:
    /// fixing a section, or taking it out of all of them. Call
    /// [`Library::keep_changed_runs`] after the change.
    pub fn capture_runs(&self, event: EventId) -> Result<RunCapture, LibraryError> {
        let mut capture = self.capture_run(event)?;
        let others: Vec<i64> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id FROM events WHERE id <> ?1 ORDER BY id")
                .map_err(sqlite)?;
            stmt.query_map([event.0], |row| row.get(0))
                .map_err(sqlite)?
                .collect::<Result<_, _>>()
                .map_err(sqlite)?
        };
        for other in others {
            capture
                .others
                .push((other, capture_items(&self.conn, Some(other))?));
        }
        Ok(capture)
    }

    /// Drops from `capture` the other run orders the change left as they were, so that undo
    /// does not rewrite them.
    pub fn keep_changed_runs(&self, capture: &mut RunCapture) -> Result<(), LibraryError> {
        let mut changed = Vec::new();
        for (event, rows) in capture.others.drain(..) {
            if capture_items(&self.conn, Some(event))? != rows {
                changed.push((event, rows));
            }
        }
        capture.others = changed;
        Ok(())
    }

    /// The fixed sections that are not as `before` has them: renamed, with other items or
    /// settings, new or gone.
    pub fn changed_fixed(&self, before: &RunCapture) -> Result<Vec<crate::ItemId>, LibraryError> {
        let now = RunCapture {
            items: Vec::new(),
            fixed: capture_items(&self.conn, None)?,
            others: Vec::new(),
            checks: Vec::new(),
        };
        let mut headers: Vec<i64> = before
            .fixed
            .iter()
            .chain(&now.fixed)
            .filter(|row| row.kind == "section")
            .map(|row| row.id)
            .collect();
        headers.sort_unstable();
        headers.dedup();
        headers.retain(|header| before.section(*header) != now.section(*header));
        Ok(headers.into_iter().map(crate::ItemId).collect())
    }

    /// Puts `event` back to `capture`. A locked run order is [`LibraryError::EventLocked`].
    /// Item ids are restored, so timings stay attached. A row whose song, media, announcement
    /// or deck is gone is left out. A missing version, template or background becomes none.
    pub fn restore_run(
        &mut self,
        event: EventId,
        capture: &RunCapture,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        crate::require_event(&tx, event)?;
        crate::require_unlocked(&tx, event)?;
        let mut runs = vec![(event.0, &capture.items)];
        for (other, rows) in &capture.others {
            if kept_id(&tx, "events", Some(*other))?.is_some() {
                runs.push((*other, rows));
            }
        }
        for (run, _) in &runs {
            tx.execute("DELETE FROM items WHERE event_id = ?1", [run])
                .map_err(sqlite)?;
        }
        tx.execute("DELETE FROM items WHERE event_id IS NULL", [])
            .map_err(sqlite)?;
        for item in &capture.fixed {
            if row_kept(&tx, item)? {
                insert_row(&tx, None, item.position, item)?;
            }
        }
        for (run, rows) in runs {
            let mut position = 0i64;
            for item in rows {
                if !row_kept(&tx, item)? {
                    continue;
                }
                insert_row(&tx, Some(run), position, item)?;
                position += 1;
            }
        }
        tx.execute("DELETE FROM event_checks WHERE event_id = ?1", [event.0])
            .map_err(sqlite)?;
        for check in &capture.checks {
            tx.execute(
                "INSERT INTO event_checks (event_id, position, label, done)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    event.0,
                    check.position as i64,
                    check.label,
                    i64::from(check.done)
                ],
            )
            .map_err(sqlite)?;
        }
        tx.commit().map_err(sqlite)?;
        Ok(())
    }
}

fn insert_row(
    conn: &Connection,
    event: Option<i64>,
    position: i64,
    item: &CapturedItem,
) -> Result<(), LibraryError> {
    let version = kept_id(conn, "song_versions", item.version_id)?;
    let template = kept_id(conn, "templates", item.template_id)?;
    let background = kept_id(conn, "media", item.background_media)?;
    conn.execute(
        "INSERT INTO items (
            id, event_id, position, kind, song_id, media_id, video_end, arrangement,
            background_media, template_id, deck_name, deck_interval_ms, deck_loop,
            version_id, section_name, section_auto, announcement_id, section_special,
            video_volume, deck_id, fixed_id
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
            ?18, ?19, ?20, ?21
         )",
        params![
            item.id,
            event,
            position,
            item.kind,
            item.song_id,
            item.media_id,
            item.video_end,
            item.arrangement,
            background,
            template,
            item.deck_name,
            item.deck_interval_ms,
            item.deck_loop,
            version,
            item.section_name,
            item.section_auto,
            item.announcement_id,
            item.section_special,
            item.video_volume,
            item.deck_id,
            item.fixed_id,
        ],
    )
    .map_err(sqlite)?;
    if let Some((song, data)) = &item.timing
        && kept_id(conn, "songs", Some(*song))?.is_some()
    {
        conn.execute(
            "INSERT INTO timings (song_id, item_id, data) VALUES (?1, ?2, ?3)",
            params![song, item.id, data],
        )
        .map_err(sqlite)?;
    }
    Ok(())
}

/// The rows of one run order, or with `None` those of the fixed sections.
fn capture_items(conn: &Connection, event: Option<i64>) -> Result<Vec<CapturedItem>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, position, kind, song_id, media_id, video_end, arrangement,
                    background_media, template_id, deck_name, deck_interval_ms, deck_loop,
                    version_id, section_name, section_auto, announcement_id, section_special,
                    video_volume, deck_id, fixed_id
             FROM items WHERE event_id IS ?1 ORDER BY position ASC, id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([event], |row| {
            Ok(CapturedItem {
                id: row.get(0)?,
                position: row.get(1)?,
                kind: row.get(2)?,
                song_id: row.get(3)?,
                media_id: row.get(4)?,
                video_end: row.get(5)?,
                arrangement: row.get(6)?,
                background_media: row.get(7)?,
                template_id: row.get(8)?,
                deck_name: row.get(9)?,
                deck_interval_ms: row.get(10)?,
                deck_loop: row.get(11)?,
                version_id: row.get(12)?,
                section_name: row.get(13)?,
                section_auto: row.get(14)?,
                announcement_id: row.get(15)?,
                section_special: row.get(16)?,
                video_volume: row.get(17)?,
                deck_id: row.get(18)?,
                fixed_id: row.get(19)?,
                timing: None,
            })
        })
        .map_err(sqlite)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(sqlite)?);
    }
    drop(stmt);
    for item in &mut items {
        item.timing = item_timing(conn, item.id)?;
    }
    Ok(items)
}

fn row_kept(conn: &Connection, item: &CapturedItem) -> Result<bool, LibraryError> {
    if item.song_id.is_some() && kept_id(conn, "songs", item.song_id)?.is_none() {
        return Ok(false);
    }
    if item.media_id.is_some() && kept_id(conn, "media", item.media_id)?.is_none() {
        return Ok(false);
    }
    if item.deck_id.is_some() && kept_id(conn, "decks", item.deck_id)?.is_none() {
        return Ok(false);
    }
    if item.kind == "announcement"
        && kept_id(conn, "announcements", item.announcement_id)?.is_none()
    {
        return Ok(false);
    }
    Ok(true)
}

fn kept_id(conn: &Connection, table: &str, id: Option<i64>) -> Result<Option<i64>, LibraryError> {
    let Some(id) = id else {
        return Ok(None);
    };
    let found: Option<i64> = conn
        .query_row(
            &format!("SELECT id FROM {table} WHERE id = ?1"),
            [id],
            |row| row.get(0),
        )
        .optional()
        .map_err(sqlite)?;
    Ok(found)
}

fn item_timing(conn: &Connection, item: i64) -> Result<Option<(i64, String)>, LibraryError> {
    let mut stmt = conn
        .prepare("SELECT song_id, data FROM timings WHERE item_id = ?1")
        .map_err(sqlite)?;
    let mut rows = stmt.query([item]).map_err(sqlite)?;
    match rows.next().map_err(sqlite)? {
        Some(row) => Ok(Some((
            row.get(0).map_err(sqlite)?,
            row.get(1).map_err(sqlite)?,
        ))),
        None => Ok(None),
    }
}
