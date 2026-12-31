//! Run-order templates ("modelos de roteiro"): a name, the sections a run order starts with,
//! the times it is held at, and a checklist. Not to be confused with [`crate::TemplateId`], the
//! text template ("modelo de letra"). A template has no weekday and holds no items.
//!
//! A run order made from a template starts with the template's sections as section rows and
//! its checklist unticked, and is linked to it (`events.run_template_id`). That column has no
//! foreign key, so [`Library::delete_run_template`] unlinks the run orders itself.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::error::sqlite;
use crate::{EventId, Library, LibraryError, require_event, row_err, validate_date};

/// Row id of a run-order template.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunTemplateId(pub i64);

/// A run-order template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunTemplate {
    pub id: RunTemplateId,
    pub name: String,
    /// The section names, in order.
    pub sections: Vec<String>,
    /// Times written `HH:MM`, earliest first, without repeats.
    pub times: Vec<String>,
    /// The checklist labels, in order.
    pub checks: Vec<String>,
}

/// The date a template held at `time` (`HH:MM`) is next due, seen from `now`: today while the
/// time has not passed (a time equal to `now` to the minute counts as today), else tomorrow.
/// A malformed time is [`LibraryError::BadTime`].
pub fn next_occurrence(time: &str, now: NaiveDateTime) -> Result<NaiveDate, LibraryError> {
    let at = parse_time(time)?;
    let now_minute = NaiveTime::from_hms_opt(
        chrono::Timelike::hour(&now),
        chrono::Timelike::minute(&now),
        0,
    )
    .unwrap_or(NaiveTime::MIN);
    let today = now.date();
    Ok(if at >= now_minute {
        today
    } else {
        today + Duration::days(1)
    })
}

pub(crate) fn parse_time(time: &str) -> Result<NaiveTime, LibraryError> {
    let shape = time.len() == 5 && time.as_bytes()[2] == b':';
    if shape && let Ok(parsed) = NaiveTime::parse_from_str(time, "%H:%M") {
        return Ok(parsed);
    }
    Err(LibraryError::BadTime(time.to_owned()))
}

impl Library {
    /// Every template, oldest first.
    pub fn run_templates(&self) -> Result<Vec<RunTemplate>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM run_templates ORDER BY id ASC")
            .map_err(sqlite)?;
        let ids = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        ids.into_iter()
            .map(|id| read_template(&self.conn, RunTemplateId(id)))
            .collect()
    }

    /// One template. A missing id is [`LibraryError::NotFound`].
    pub fn run_template(&self, id: RunTemplateId) -> Result<RunTemplate, LibraryError> {
        read_template(&self.conn, id)
    }

    /// Stores a new template. The name is trimmed: empty is [`LibraryError::EmptyName`], one
    /// already stored is [`LibraryError::Duplicate`]. Section names must not be empty
    /// ([`LibraryError::EmptyName`]), times must be `HH:MM` ([`LibraryError::BadTime`]) and
    /// checklist labels must not be empty ([`LibraryError::EmptyLabel`]).
    pub fn add_run_template(
        &mut self,
        name: &str,
        sections: &[String],
        times: &[String],
        checks: &[String],
    ) -> Result<RunTemplateId, LibraryError> {
        let parts = Parts::check(name, sections, times, checks)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        if named(&tx, &parts.name)?.is_some() {
            return Err(LibraryError::Duplicate(parts.name));
        }
        tx.execute(
            "INSERT INTO run_templates (name) VALUES (?1)",
            [&parts.name],
        )
        .map_err(sqlite)?;
        let id = RunTemplateId(tx.last_insert_rowid());
        write_parts(&tx, id, &parts)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Replaces a template's name, sections, times and checklist. Same checks as
    /// [`Library::add_run_template`]; a name held by another template is
    /// [`LibraryError::Duplicate`], a missing id is [`LibraryError::NotFound`]. Run orders made
    /// from it are not changed.
    pub fn update_run_template(
        &mut self,
        id: RunTemplateId,
        name: &str,
        sections: &[String],
        times: &[String],
        checks: &[String],
    ) -> Result<(), LibraryError> {
        let parts = Parts::check(name, sections, times, checks)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_template(&tx, id)?;
        if let Some(owner) = named(&tx, &parts.name)?
            && owner != id.0
        {
            return Err(LibraryError::Duplicate(parts.name));
        }
        tx.execute(
            "UPDATE run_templates SET name = ?1 WHERE id = ?2",
            params![parts.name, id.0],
        )
        .map_err(sqlite)?;
        clear_parts(&tx, id)?;
        write_parts(&tx, id, &parts)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Deletes the template and unlinks the run orders made from it. A missing id is
    /// [`LibraryError::NotFound`].
    pub fn delete_run_template(&mut self, id: RunTemplateId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_template(&tx, id)?;
        tx.execute(
            "UPDATE events SET run_template_id = NULL WHERE run_template_id = ?1",
            [id.0],
        )
        .map_err(sqlite)?;
        tx.execute("DELETE FROM run_templates WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Makes a run order from a template and one of its times. The date is
    /// [`next_occurrence`] of `time` seen from `now`, the name is the template's, its sections
    /// become section rows, its checklist is unticked, and the run order is linked to the
    /// template. A `time` the template does not hold is [`LibraryError::BadTime`].
    pub fn create_event_from_run_template(
        &mut self,
        template: RunTemplateId,
        time: &str,
        now: NaiveDateTime,
    ) -> Result<EventId, LibraryError> {
        let date = next_occurrence(time, now)?.format("%Y-%m-%d").to_string();
        let found = read_template(&self.conn, template)?;
        if !found.times.iter().any(|held| held == time) {
            return Err(LibraryError::BadTime(time.to_owned()));
        }
        self.create_event_on_run_template(template, &date, time, &found.name)
    }

    /// Makes a run order from a template on a given day, time and name: the template's
    /// sections become section rows, its checklist is unticked, and the run order is linked to
    /// the template. `time` is `HH:MM` or empty. A bad date is [`LibraryError::BadDate`], a bad
    /// time [`LibraryError::BadTime`].
    pub fn create_event_on_run_template(
        &mut self,
        template: RunTemplateId,
        date: &str,
        time: &str,
        name: &str,
    ) -> Result<EventId, LibraryError> {
        validate_date(date)?;
        if !time.is_empty() {
            parse_time(time)?;
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        let found = read_template(&tx, template)?;
        tx.execute(
            "INSERT INTO events (date, time, name, run_template_id) VALUES (?1, ?2, ?3, ?4)",
            params![date, time, name, template.0],
        )
        .map_err(sqlite)?;
        let event = EventId(tx.last_insert_rowid());
        for (position, section) in found.sections.iter().enumerate() {
            tx.execute(
                "INSERT INTO items (event_id, position, kind, section_name)
                 VALUES (?1, ?2, 'section', ?3)",
                params![event.0, position as i64, section],
            )
            .map_err(sqlite)?;
        }
        for (position, label) in found.checks.iter().enumerate() {
            insert_check(&tx, event, position, label)?;
        }
        crate::fixed::add_all(&tx, event)?;
        tx.commit().map_err(sqlite)?;
        Ok(event)
    }

    /// Copies a run order under a new date and name: every row in order (sections with their
    /// autoplay settings included) with its own data (arrangement, version, background, text
    /// template, video end, deck images, timing), the run order's own background and text
    /// template, the checklist unticked, and the template link. The copy is unlocked. A missing
    /// event is [`LibraryError::NotFound`], a bad date [`LibraryError::BadDate`].
    pub fn copy_event(
        &mut self,
        source: EventId,
        date: &str,
        name: &str,
    ) -> Result<EventId, LibraryError> {
        validate_date(date)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, source)?;
        tx.execute(
            "INSERT INTO events (date, name, background_media, template_id, run_template_id)
             SELECT ?1, ?2, background_media, template_id, run_template_id
             FROM events WHERE id = ?3",
            params![date, name, source.0],
        )
        .map_err(sqlite)?;
        let copy = EventId(tx.last_insert_rowid());
        let old_ids: Vec<i64> = {
            let mut stmt = tx
                .prepare("SELECT id FROM items WHERE event_id = ?1 ORDER BY position ASC, id ASC")
                .map_err(sqlite)?;
            stmt.query_map([source.0], |row| row.get(0))
                .map_err(sqlite)?
                .collect::<Result<_, _>>()
                .map_err(sqlite)?
        };
        for (position, old) in old_ids.into_iter().enumerate() {
            tx.execute(
                "INSERT INTO items (
                   event_id, position, kind, song_id, media_id, video_end, arrangement,
                   background_media, template_id, deck_name, deck_interval_ms, deck_loop,
                   version_id, section_name, section_auto, announcement_id, section_special, video_volume,
                   deck_id, fixed_id)
                 SELECT ?1, ?2, kind, song_id, media_id, video_end, arrangement,
                   background_media, template_id, deck_name, deck_interval_ms, deck_loop,
                   version_id, section_name, section_auto, announcement_id, section_special, video_volume,
                   deck_id, fixed_id
                 FROM items WHERE id = ?3",
                params![copy.0, position as i64, old],
            )
            .map_err(sqlite)?;
            let new = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO timings (song_id, item_id, data)
                 SELECT song_id, ?1, data FROM timings WHERE item_id = ?2",
                params![new, old],
            )
            .map_err(sqlite)?;
        }
        tx.execute(
            "INSERT INTO event_checks (event_id, position, label, done)
             SELECT ?1, position, label, 0 FROM event_checks WHERE event_id = ?2",
            params![copy.0, source.0],
        )
        .map_err(sqlite)?;
        crate::fixed::add_all(&tx, copy)?;
        tx.commit().map_err(sqlite)?;
        Ok(copy)
    }

    /// Stores the run order's structure as a new template and links the run order to it. The
    /// template takes the section rows' names and the checklist labels, in order; it has no
    /// times and no items. Name checks as in [`Library::add_run_template`]. Works on a locked
    /// run order (it changes no row).
    pub fn save_event_as_run_template(
        &mut self,
        event: EventId,
        name: &str,
    ) -> Result<RunTemplateId, LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_event(&tx, event)?;
        if named(&tx, name)?.is_some() {
            return Err(LibraryError::Duplicate(name.to_owned()));
        }
        tx.execute("INSERT INTO run_templates (name) VALUES (?1)", [name])
            .map_err(sqlite)?;
        let id = RunTemplateId(tx.last_insert_rowid());
        copy_structure(&tx, event, id)?;
        tx.execute(
            "UPDATE events SET run_template_id = ?1 WHERE id = ?2",
            params![id.0, event.0],
        )
        .map_err(sqlite)?;
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Replaces the sections and the checklist of the template the run order is linked to with
    /// the run order's own. The template's name and times stay. A run order with no template
    /// (or whose template is gone) is [`LibraryError::NotFound`].
    pub fn overwrite_run_template(&mut self, event: EventId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let linked: Option<i64> = tx
            .query_row(
                "SELECT run_template_id FROM events WHERE id = ?1",
                [event.0],
                |row| row.get(0),
            )
            .map_err(row_err)?;
        let id = RunTemplateId(linked.ok_or(LibraryError::NotFound)?);
        require_template(&tx, id)?;
        clear_slots_and_checks(&tx, id)?;
        copy_structure(&tx, event, id)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }
}

/// A template's fields once checked.
struct Parts {
    name: String,
    sections: Vec<String>,
    times: Vec<String>,
    checks: Vec<String>,
}

impl Parts {
    fn check(
        name: &str,
        sections: &[String],
        times: &[String],
        checks: &[String],
    ) -> Result<Parts, LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::EmptyName);
        }
        let mut clean_sections = Vec::new();
        for section in sections {
            let section = section.trim();
            if section.is_empty() {
                return Err(LibraryError::EmptyName);
            }
            clean_sections.push(section.to_owned());
        }
        let mut clean_times = Vec::new();
        for time in times {
            parse_time(time)?;
            if !clean_times.contains(time) {
                clean_times.push(time.clone());
            }
        }
        clean_times.sort();
        let mut clean_checks = Vec::new();
        for label in checks {
            let label = label.trim();
            if label.is_empty() {
                return Err(LibraryError::EmptyLabel);
            }
            clean_checks.push(label.to_owned());
        }
        Ok(Parts {
            name: name.to_owned(),
            sections: clean_sections,
            times: clean_times,
            checks: clean_checks,
        })
    }
}

fn named(conn: &Connection, name: &str) -> Result<Option<i64>, LibraryError> {
    conn.query_row(
        "SELECT id FROM run_templates WHERE name = ?1",
        [name],
        |row| row.get(0),
    )
    .optional()
    .map_err(sqlite)
}

fn require_template(conn: &Connection, id: RunTemplateId) -> Result<(), LibraryError> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT id FROM run_templates WHERE id = ?1",
            [id.0],
            |row| row.get(0),
        )
        .optional()
        .map_err(sqlite)?;
    found.map(|_| ()).ok_or(LibraryError::NotFound)
}

fn read_template(conn: &Connection, id: RunTemplateId) -> Result<RunTemplate, LibraryError> {
    let name: String = conn
        .query_row(
            "SELECT name FROM run_templates WHERE id = ?1",
            [id.0],
            |row| row.get(0),
        )
        .map_err(row_err)?;
    let strings = |sql: &str| -> Result<Vec<String>, LibraryError> {
        let mut stmt = conn.prepare(sql).map_err(sqlite)?;
        stmt.query_map([id.0], |row| row.get(0))
            .map_err(sqlite)?
            .collect::<Result<_, _>>()
            .map_err(sqlite)
    };
    Ok(RunTemplate {
        id,
        name,
        sections: strings(
            "SELECT name FROM run_template_slots WHERE template_id = ?1 ORDER BY position ASC",
        )?,
        times: strings(
            "SELECT time FROM run_template_times WHERE template_id = ?1 ORDER BY time ASC",
        )?,
        checks: strings(
            "SELECT label FROM run_template_checks WHERE template_id = ?1 ORDER BY position ASC",
        )?,
    })
}

fn clear_slots_and_checks(tx: &Transaction, id: RunTemplateId) -> Result<(), LibraryError> {
    for table in ["run_template_slots", "run_template_checks"] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE template_id = ?1"),
            [id.0],
        )
        .map_err(sqlite)?;
    }
    Ok(())
}

fn clear_parts(tx: &Transaction, id: RunTemplateId) -> Result<(), LibraryError> {
    clear_slots_and_checks(tx, id)?;
    tx.execute(
        "DELETE FROM run_template_times WHERE template_id = ?1",
        [id.0],
    )
    .map_err(sqlite)?;
    Ok(())
}

fn write_parts(tx: &Transaction, id: RunTemplateId, parts: &Parts) -> Result<(), LibraryError> {
    for (position, name) in parts.sections.iter().enumerate() {
        tx.execute(
            "INSERT INTO run_template_slots (template_id, position, name) VALUES (?1, ?2, ?3)",
            params![id.0, position as i64, name],
        )
        .map_err(sqlite)?;
    }
    for time in &parts.times {
        tx.execute(
            "INSERT INTO run_template_times (template_id, time) VALUES (?1, ?2)",
            params![id.0, time],
        )
        .map_err(sqlite)?;
    }
    for (position, label) in parts.checks.iter().enumerate() {
        tx.execute(
            "INSERT INTO run_template_checks (template_id, position, label) VALUES (?1, ?2, ?3)",
            params![id.0, position as i64, label],
        )
        .map_err(sqlite)?;
    }
    Ok(())
}

/// Writes the run order's section names and checklist labels into the template's (empty) slots
/// and checks.
fn copy_structure(tx: &Transaction, event: EventId, id: RunTemplateId) -> Result<(), LibraryError> {
    // The fixed sections are named too, so a run order made from the template keeps their
    // place among the others.
    let sections: Vec<String> = {
        let mut stmt = tx
            .prepare(
                "SELECT section_name FROM items
                 WHERE id = ?1 AND kind = 'section' AND section_special = 0",
            )
            .map_err(sqlite)?;
        let mut names = Vec::new();
        for id in crate::fixed::flat_ids(tx, event)? {
            names.extend(
                stmt.query_row([id], |row| row.get::<_, String>(0))
                    .optional()
                    .map_err(sqlite)?,
            );
        }
        names
    };
    for (position, name) in sections.iter().enumerate() {
        tx.execute(
            "INSERT INTO run_template_slots (template_id, position, name) VALUES (?1, ?2, ?3)",
            params![id.0, position as i64, name],
        )
        .map_err(sqlite)?;
    }
    tx.execute(
        "INSERT INTO run_template_checks (template_id, position, label)
         SELECT ?1, position, label FROM event_checks WHERE event_id = ?2",
        params![id.0, event.0],
    )
    .map_err(sqlite)?;
    Ok(())
}

fn insert_check(
    tx: &Transaction,
    event: EventId,
    position: usize,
    label: &str,
) -> Result<(), LibraryError> {
    tx.execute(
        "INSERT INTO event_checks (event_id, position, label, done) VALUES (?1, ?2, ?3, 0)",
        params![event.0, position as i64, label],
    )
    .map_err(sqlite)?;
    Ok(())
}
