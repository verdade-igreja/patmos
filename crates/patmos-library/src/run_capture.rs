//! A snapshot of one run order, for undo. Not stored on disk.

use rusqlite::{Connection, params};

use crate::error::sqlite;
use crate::{EventCheck, EventId, Library, LibraryError};

/// One run order as stored: every item column, deck images, item timings and the checklist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunCapture {
    items: Vec<CapturedItem>,
    checks: Vec<EventCheck>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CapturedItem {
    id: i64,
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
    version_id: Option<i64>,
    section_name: Option<String>,
    section_auto: Option<String>,
    announcement_id: Option<i64>,
    section_special: i64,
    video_volume: i64,
    deck_images: Vec<(i64, i64)>,
    timing: Option<(i64, String)>,
}

impl Library {
    /// The open run order as it is stored now.
    pub fn capture_run(&self, event: EventId) -> Result<RunCapture, LibraryError> {
        self.event(event)?;
        let items = capture_items(&self.conn, event)?;
        let checks = self.event_checks(event)?;
        Ok(RunCapture { items, checks })
    }

    /// Puts `event` back to `capture`. A locked run order is [`LibraryError::EventLocked`].
    /// Item ids are restored, so timings stay attached.
    pub fn restore_run(
        &mut self,
        event: EventId,
        capture: &RunCapture,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        crate::require_event(&tx, event)?;
        crate::require_unlocked(&tx, event)?;
        tx.execute("DELETE FROM items WHERE event_id = ?1", [event.0])
            .map_err(sqlite)?;
        for item in &capture.items {
            tx.execute(
                "INSERT INTO items (
                    id, event_id, position, kind, song_id, media_id, video_end, arrangement,
                    background_media, template_id, deck_name, deck_interval_ms, deck_loop,
                    version_id, section_name, section_auto, announcement_id, section_special,
                    video_volume
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                    ?18, ?19
                 )",
                params![
                    item.id,
                    event.0,
                    item.position,
                    item.kind,
                    item.song_id,
                    item.media_id,
                    item.video_end,
                    item.arrangement,
                    item.background_media,
                    item.template_id,
                    item.deck_name,
                    item.deck_interval_ms,
                    item.deck_loop,
                    item.version_id,
                    item.section_name,
                    item.section_auto,
                    item.announcement_id,
                    item.section_special,
                    item.video_volume,
                ],
            )
            .map_err(sqlite)?;
            for (position, media) in &item.deck_images {
                tx.execute(
                    "INSERT INTO deck_images (item_id, position, media_id) VALUES (?1, ?2, ?3)",
                    params![item.id, position, media],
                )
                .map_err(sqlite)?;
            }
            if let Some((song, data)) = &item.timing {
                tx.execute(
                    "INSERT INTO timings (song_id, item_id, data) VALUES (?1, ?2, ?3)",
                    params![song, item.id, data],
                )
                .map_err(sqlite)?;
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

fn capture_items(conn: &Connection, event: EventId) -> Result<Vec<CapturedItem>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, position, kind, song_id, media_id, video_end, arrangement,
                    background_media, template_id, deck_name, deck_interval_ms, deck_loop,
                    version_id, section_name, section_auto, announcement_id, section_special,
                    video_volume
             FROM items WHERE event_id = ?1 ORDER BY position ASC, id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([event.0], |row| {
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
                deck_images: Vec::new(),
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
        item.deck_images = deck_images(conn, item.id)?;
        item.timing = item_timing(conn, item.id)?;
    }
    Ok(items)
}

fn deck_images(conn: &Connection, item: i64) -> Result<Vec<(i64, i64)>, LibraryError> {
    let mut stmt = conn
        .prepare(
            "SELECT position, media_id FROM deck_images WHERE item_id = ?1
             ORDER BY position ASC, media_id ASC",
        )
        .map_err(sqlite)?;
    let rows = stmt
        .query_map([item], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(sqlite)?;
    let mut images = Vec::new();
    for row in rows {
        images.push(row.map_err(sqlite)?);
    }
    Ok(images)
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
